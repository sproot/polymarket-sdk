use crate::clob::{
    config::get_contract_config,
    constants::{L0, L1, L2},
    endpoints,
    error::{ClobError, Result},
    http_client::HttpClient,
    types::{
        ApiCreds, CancelMarketRequest, CancelOrdersResponse, CancelRequest,
        OpenOrder, OrderResponse, OrderType, PostOrder, PostOrderResponse,
        SignatureType, SignedOrder, OrderSide, Trade, TradeParams,
    },
    LimitOrderBuilder, MarketOrderBuilder, Signer,
};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

const INITIAL_CURSOR: &str = "MA==";
const END_CURSOR: &str = "LTE=";

/// Main CLOB client for interacting with the Polymarket CLOB API
///
/// Supports three authentication levels:
/// - L0: Public endpoints (no authentication)
/// - L1: Wallet signature authentication
/// - L2: API key authentication (requires API credentials)
pub struct ClobClient {
    http_client: HttpClient,
    signer: Signer,
    chain_id: u64,
    api_creds: Arc<RwLock<Option<ApiCreds>>>,
    signature_type: SignatureType,
    funder: Option<String>,
}

impl ClobClient {
    /// Create a new ClobClient
    ///
    /// # Arguments
    /// * `host` - The CLOB API host URL (e.g., "https://clob.polymarket.com")
    /// * `private_key` - Private key for signing (hex string without 0x prefix)
    /// * `chain_id` - Chain ID (137 for Polygon mainnet, 80002 for Amoy testnet)
    ///
    /// # Example
    /// ```no_run
    /// use polymarket_sdk::clob::ClobClient;
    ///
    /// let client = ClobClient::new(
    ///     "https://clob.polymarket.com",
    ///     "your_private_key",
    ///     137,
    /// ).unwrap();
    /// ```
    pub fn new(host: impl Into<String>, private_key: &str, chain_id: u64) -> Result<Self> {
        Self::with_config(host, private_key, chain_id, SignatureType::Eoa, None::<String>)
    }

    /// Create a new ClobClient with custom signature type and funder
    ///
    /// # Arguments
    /// * `host` - The CLOB API host URL (e.g., "https://clob.polymarket.com")
    /// * `private_key` - Private key for signing (hex string without 0x prefix)
    /// * `chain_id` - Chain ID (137 for Polygon mainnet, 80002 for Amoy testnet)
    /// * `signature_type` - Signature type (Eoa, PolyProxy, or PolyGnosisSafe)
    /// * `funder` - Optional funder address for proxy wallets
    ///
    /// # Example
    /// ```no_run
    /// use polymarket_sdk::clob::{ClobClient, SignatureType};
    ///
    /// let client = ClobClient::with_config(
    ///     "https://clob.polymarket.com",
    ///     "your_private_key",
    ///     137,
    ///     SignatureType::PolyGnosisSafe,
    ///     Some("0x7C4387568B830342f3914c1B1f931F24bb011550"),
    /// ).unwrap();
    /// ```
    pub fn with_config(
        host: impl Into<String>,
        private_key: &str,
        chain_id: u64,
        signature_type: SignatureType,
        funder: Option<impl Into<String>>,
    ) -> Result<Self> {
        let signer = Signer::new(private_key, chain_id)?;
        let http_client = HttpClient::new(host);

        Ok(Self {
            http_client,
            signer,
            chain_id,
            api_creds: Arc::new(RwLock::new(None)),
            signature_type,
            funder: funder.map(|f| f.into()),
        })
    }

    /// Set API credentials for L2 authentication
    ///
    /// # Arguments
    /// * `creds` - API credentials (api_key, api_secret, api_passphrase)
    pub fn set_api_creds(&self, creds: ApiCreds) {
        let mut api_creds = self.api_creds.write().unwrap();
        *api_creds = Some(creds);
    }

    /// Get current API credentials
    pub fn get_api_creds(&self) -> Option<ApiCreds> {
        self.api_creds.read().unwrap().clone()
    }

    /// Get the collateral token address for the current chain
    ///
    /// # Returns
    /// The collateral token address (USDC), or None if chain ID is invalid
    pub fn get_collateral_address(&self) -> Option<String> {
        get_contract_config(self.chain_id, false).map(|config| config.collateral)
    }

    /// Get the conditional tokens address for the current chain
    ///
    /// # Returns
    /// The conditional tokens contract address, or None if chain ID is invalid
    pub fn get_conditional_address(&self) -> Option<String> {
        get_contract_config(self.chain_id, false).map(|config| config.conditional_tokens)
    }

    /// Get the exchange address for the current chain
    ///
    /// # Arguments
    /// * `neg_risk` - Whether to get the neg-risk exchange address
    ///
    /// # Returns
    /// The exchange contract address, or None if chain ID is invalid
    pub fn get_exchange_address(&self, neg_risk: bool) -> Option<String> {
        get_contract_config(self.chain_id, neg_risk).map(|config| config.exchange)
    }

    /// Get the signer's address
    ///
    /// # Returns
    /// The public address of the signer (checksummed)
    pub fn get_address(&self) -> String {
        self.signer.address()
    }

    // ============================================================================
    // Authentication Methods
    // ============================================================================

    /// Create API credentials
    ///
    /// # Arguments
    /// * `nonce` - Optional nonce (uses current timestamp if None)
    pub async fn create_api_creds(&self, nonce: Option<u64>) -> Result<ApiCreds> {
        self.http_client
            .post(
                endpoints::CREATE_API_KEY,
                None::<&()>,  // No body
                L1,
                Some(&self.signer),
                None,
                nonce,
            )
            .await
    }

    /// Derive API credentials (alternative authentication method)
    ///
    /// # Arguments
    /// * `nonce` - Optional nonce (uses current timestamp if None)
    pub async fn derive_api_creds(&self, nonce: Option<u64>) -> Result<ApiCreds> {
        // Derive uses GET with authentication headers, not POST
        self.http_client
            .get(
                endpoints::DERIVE_API_KEY,
                None,  // No query parameters
                L1,
                Some(&self.signer),
                None,
                nonce,
            )
            .await
    }

    /// Create or derive API credentials (convenience method)
    ///
    /// Tries to create new credentials first, falls back to derive if creation fails
    pub async fn create_or_derive_api_creds(&self, nonce: Option<u64>) -> Result<ApiCreds> {
        match self.create_api_creds(nonce).await {
            Ok(creds) => Ok(creds),
            Err(_) => self.derive_api_creds(nonce).await,
        }
    }

    // ============================================================================
    // Order Creation Helpers (using builders)
    // ============================================================================

    /// Create a limit order
    ///
    /// # Arguments
    /// * `token_id` - Token ID to trade
    /// * `amount` - Amount to trade
    /// * `price` - Limit price (0.0 to 1.0)
    /// * `side` - BUY or SELL
    /// * `fee_rate_bps` - Optional fee rate in basis points
    /// * `nonce` - Optional nonce
    /// * `neg_risk` - Optional neg_risk flag (determines which exchange contract to sign against)
    ///
    /// # Returns
    /// A SignedOrder ready to be posted
    pub async fn create_limit_order(
        &self,
        token_id: &str,
        amount: Decimal,
        price: Decimal,
        side: OrderSide,
        fee_rate_bps: Option<u16>,
        nonce: Option<u64>,
        neg_risk: Option<bool>,
    ) -> Result<SignedOrder> {
        let mut builder = LimitOrderBuilder::new(token_id, amount, price, side)
            .signature_type(self.signature_type);

        if let Some(ref funder_addr) = self.funder {
            builder = builder.funder(funder_addr);
        }

        if let Some(fee) = fee_rate_bps {
            builder = builder.fee_rate_bps(fee);
        }

        if let Some(n) = nonce {
            builder = builder.nonce(n);
        }

        if let Some(nr) = neg_risk {
            builder = builder.neg_risk(nr);
        }

        let signed_args = builder.build_and_sign(&self.signer).await?;

        // Convert SignedOrderArgs to SignedOrder (API format)
        Ok(SignedOrder {
            salt: signed_args.salt,  // Keep as u64 (integer in JSON)
            maker: signed_args.maker,
            signer: signed_args.signer,
            taker: signed_args.taker,
            token_id: signed_args.token_id,
            maker_amount: signed_args.maker_amount,
            taker_amount: signed_args.taker_amount,
            expiration: signed_args.expiration.to_string(),
            nonce: signed_args.nonce.to_string(),
            fee_rate_bps: signed_args.fee_rate_bps.to_string(),
            side: signed_args.side.to_string(),
            signature_type: signed_args.signature_type as u8,
            signature: signed_args.signature,
        })
    }

    /// Create a market order (buy/sell at current market price)
    ///
    /// # Arguments
    /// * `token_id` - Token ID to trade
    /// * `amount` - Amount to trade
    /// * `price` - Market price to use
    /// * `side` - BUY or SELL
    /// * `fee_rate_bps` - Optional fee rate in basis points
    /// * `nonce` - Optional nonce
    /// * `neg_risk` - Optional neg_risk flag (determines which exchange contract to sign against)
    ///
    /// # Returns
    /// A SignedOrder ready to be posted
    pub async fn create_market_order(
        &self,
        token_id: &str,
        amount: Decimal,
        price: Decimal,
        side: OrderSide,
        fee_rate_bps: Option<u16>,
        nonce: Option<u64>,
        neg_risk: Option<bool>,
    ) -> Result<SignedOrder> {
        let mut builder = MarketOrderBuilder::new(token_id, amount, side)
            .price(price)
            .signature_type(self.signature_type);

        if let Some(ref funder_addr) = self.funder {
            builder = builder.funder(funder_addr);
        }

        if let Some(fee) = fee_rate_bps {
            builder = builder.fee_rate_bps(fee);
        }

        if let Some(n) = nonce {
            builder = builder.nonce(n);
        }

        if let Some(nr) = neg_risk {
            builder = builder.neg_risk(nr);
        }

        let signed_args = builder.build_and_sign(&self.signer).await?;

        // Convert SignedOrderArgs to SignedOrder (API format)
        Ok(SignedOrder {
            salt: signed_args.salt,  // Keep as u64 (integer in JSON)
            maker: signed_args.maker,
            signer: signed_args.signer,
            taker: signed_args.taker,
            token_id: signed_args.token_id,
            maker_amount: signed_args.maker_amount,
            taker_amount: signed_args.taker_amount,
            expiration: signed_args.expiration.to_string(),
            nonce: signed_args.nonce.to_string(),
            fee_rate_bps: signed_args.fee_rate_bps.to_string(),
            side: signed_args.side.to_string(),
            signature_type: signed_args.signature_type as u8,
            signature: signed_args.signature,
        })
    }

    // ============================================================================
    // Order Posting Methods
    // ============================================================================

    /// Post a single order
    ///
    /// # Arguments
    /// * `order` - Signed order
    /// * `order_type` - Order type (GTC, FOK, GTD, FAK)
    ///
    /// # Returns
    /// Order response with order_id and success status
    pub async fn post_order(
        &self,
        order: SignedOrder,
        order_type: OrderType,
    ) -> Result<PostOrderResponse> {
        let creds = self.get_api_creds().ok_or_else(|| {
            ClobError::AuthError("API credentials not set".to_string())
        })?;

        let request = PostOrder {
            order,
            order_type: order_type.to_string(),
            owner: creds.api_key.clone(),
        };

        self.http_client
            .post(
                endpoints::POST_ORDER,
                Some(&request),
                L2,
                Some(&self.signer),
                Some(&creds),
                None,
            )
            .await
    }

    /// Post multiple orders in a batch
    ///
    /// # Arguments
    /// * `orders` - Vector of (SignedOrder, OrderType) tuples
    ///
    /// # Returns
    /// Vector of post order responses
    pub async fn post_orders(
        &self,
        orders: Vec<(SignedOrder, OrderType)>,
    ) -> Result<Vec<PostOrderResponse>> {
        // Per Polymarket docs, the batch order payload must include:
        // - Direct array (not wrapped in an object)
        // - Each item has: order, orderType, and owner (API key)
        let creds = self.get_api_creds()
            .ok_or_else(|| ClobError::AuthError("API credentials required for post_orders".to_string()))?;

        // Build the request as a direct array with owner field
        let request: Vec<PostOrder> = orders
            .into_iter()
            .map(|(order, order_type)| PostOrder {
                order,
                order_type: order_type.to_string(),
                owner: creds.api_key.clone(),  // Use API key as owner
            })
            .collect();

        self.http_client
            .post(
                endpoints::POST_ORDERS,
                Some(&request),
                L2,
                Some(&self.signer),
                Some(&creds),
                None,
            )
            .await
    }

    // ============================================================================
    // Order Cancellation Methods
    // ============================================================================

    /// Cancel a single order
    ///
    /// # Arguments
    /// * `order_id` - Order ID to cancel
    pub async fn cancel_order(&self, order_id: &str) -> Result<CancelOrdersResponse> {
        let request = CancelRequest {
            order_id: order_id.to_string(),
        };

        let creds = self.get_api_creds();

        self.http_client
            .delete(
                endpoints::CANCEL,
                Some(&request),
                L2,
                Some(&self.signer),
                creds.as_ref(),
                None,
            )
            .await
    }

    /// Cancel multiple orders in a batch
    ///
    /// # Arguments
    /// * `order_ids` - Vector of order IDs to cancel
    pub async fn cancel_orders(&self, order_ids: Vec<String>) -> Result<CancelOrdersResponse> {
        // Per Python client: body is just the array of order IDs, not wrapped in an object
        let creds = self.get_api_creds();

        self.http_client
            .delete(
                endpoints::CANCEL_ORDERS,
                Some(&order_ids),
                L2,
                Some(&self.signer),
                creds.as_ref(),
                None,
            )
            .await
    }

    /// Cancel all orders
    pub async fn cancel_all(&self) -> Result<CancelOrdersResponse> {
        let creds = self.get_api_creds();

        self.http_client
            .delete::<CancelOrdersResponse, ()>(
                endpoints::CANCEL_ALL,
                None,
                L2,
                Some(&self.signer),
                creds.as_ref(),
                None,
            )
            .await
    }

    /// Cancel all orders for a specific market and/or asset
    ///
    /// # Arguments
    /// * `market_id` - Optional market ID (condition ID) to cancel orders for
    /// * `asset_id` - Optional asset ID (token ID) to cancel orders for
    ///
    /// At least one parameter must be provided. If both are None, this will return an error.
    /// - If only market_id is provided: cancels all orders for all tokens in that market
    /// - If only asset_id is provided: cancels all orders for that specific token
    /// - If both are provided: cancels orders for that specific token in that market
    pub async fn cancel_market_orders(
        &self,
        market_id: Option<&str>,
        asset_id: Option<&str>,
    ) -> Result<CancelOrdersResponse> {
        // Validate that at least one parameter is provided
        if market_id.is_none() && asset_id.is_none() {
            return Err(ClobError::InvalidOrder(
                "At least one of market_id or asset_id must be provided".to_string()
            ));
        }

        let request = CancelMarketRequest {
            market: market_id.map(|s| s.to_string()),
            asset_id: asset_id.map(|s| s.to_string()),
        };

        let creds = self.get_api_creds();

        self.http_client
            .delete(
                endpoints::CANCEL_MARKET_ORDERS,
                Some(&request),
                L2,
                Some(&self.signer),
                creds.as_ref(),
                None,
            )
            .await
    }

    // ============================================================================
    // Order Query Methods
    // ============================================================================

    /// Get order details by order ID
    ///
    /// # Arguments
    /// * `order_id` - Order ID to query
    pub async fn get_order(&self, order_id: &str) -> Result<OrderResponse> {
        let endpoint = format!("{}{}", endpoints::GET_ORDER, order_id);

        let creds = self.get_api_creds();

        self.http_client
            .get(
                &endpoint,
                None,
                L2,
                Some(&self.signer),
                creds.as_ref(),
                None,
            )
            .await
    }

    /// Get all orders for the current user
    ///
    /// Returns orders in the OpenOrder format which includes all fields like
    /// market, size_matched, outcome, etc.
    ///
    /// This method automatically handles pagination and returns all orders.
    ///
    /// Reference: https://docs.polymarket.com/developers/CLOB/orders/get-order
    pub async fn get_orders(&self) -> Result<Vec<OpenOrder>> {
        let creds = self.get_api_creds();
        let mut all_orders = Vec::new();
        let mut next_cursor = INITIAL_CURSOR.to_string();

        // Loop through all pages
        while next_cursor != END_CURSOR {
            // Build query params with next_cursor
            let mut query_params = std::collections::HashMap::new();
            query_params.insert("next_cursor".to_string(), next_cursor.clone());

            // The API returns a paginated response: {"data": [...], "next_cursor": "...", "limit": 500, "count": 4}
            let response: serde_json::Value = self.http_client
                .get(
                    endpoints::ORDERS,
                    Some(&query_params),
                    L2,
                    Some(&self.signer),
                    creds.as_ref(),
                    None,
                )
                .await?;

            // Extract next_cursor for pagination
            next_cursor = response.get("next_cursor")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ClobError::InvalidOrder("Response missing 'next_cursor' field".to_string()))?
                .to_string();

            // Extract the "data" field
            let data = response.get("data")
                .ok_or_else(|| ClobError::InvalidOrder("Response missing 'data' field".to_string()))?;

            // Parse the API response using OpenOrder from types module
            let page_orders: Vec<OpenOrder> = serde_json::from_value(data.clone()).map_err(|e| {
                ClobError::InvalidOrder(format!("Failed to parse orders from data field: {}", e))
            })?;

            all_orders.extend(page_orders);
        }

        Ok(all_orders)
    }

    /// Get trade history for the current user
    ///
    /// Fetches all trades for the authenticated user with optional filters.
    /// This method automatically handles pagination and returns all trades.
    ///
    /// # Arguments
    /// * `params` - Optional filters (market, asset_id, maker_address, time range, trade id)
    ///
    /// # Returns
    /// Vector of trades matching the filter criteria
    ///
    /// # Example
    /// ```no_run
    /// use polymarket_sdk::clob::{ClobClient, TradeParams};
    ///
    /// // Get all trades for a specific market
    /// let trades = client.get_trades(Some(TradeParams {
    ///     market: Some("condition_id".to_string()),
    ///     ..Default::default()
    /// })).await?;
    ///
    /// // Get all trades (no filter)
    /// let all_trades = client.get_trades(None).await?;
    /// ```
    ///
    /// Reference: https://docs.polymarket.com/developers/CLOB/data/get-trades
    pub async fn get_trades(&self, params: Option<TradeParams>) -> Result<Vec<Trade>> {
        let creds = self
            .get_api_creds()
            .ok_or_else(|| ClobError::AuthError("API credentials required for get_trades".to_string()))?;

        let mut all_trades = Vec::new();
        let mut next_cursor = INITIAL_CURSOR.to_string();

        // Loop through all pages
        while next_cursor != END_CURSOR {
            // Build query params
            let mut query_params = std::collections::HashMap::new();
            query_params.insert("next_cursor".to_string(), next_cursor.clone());

            // Add optional filter parameters
            if let Some(ref p) = params {
                if let Some(ref market) = p.market {
                    query_params.insert("market".to_string(), market.clone());
                }
                if let Some(ref asset_id) = p.asset_id {
                    query_params.insert("asset_id".to_string(), asset_id.clone());
                }
                if let Some(ref maker_address) = p.maker_address {
                    query_params.insert("maker_address".to_string(), maker_address.clone());
                }
                if let Some(ref id) = p.id {
                    query_params.insert("id".to_string(), id.clone());
                }
                if let Some(before) = p.before {
                    query_params.insert("before".to_string(), before.to_string());
                }
                if let Some(after) = p.after {
                    query_params.insert("after".to_string(), after.to_string());
                }
            }

            // The API returns a paginated response: {"data": [...], "next_cursor": "...", "limit": 500, "count": 4}
            let response: serde_json::Value = self
                .http_client
                .get(
                    endpoints::TRADES,
                    Some(&query_params),
                    L2,
                    Some(&self.signer),
                    Some(&creds),
                    None,
                )
                .await?;

            // Extract next_cursor for pagination
            next_cursor = response
                .get("next_cursor")
                .and_then(|v| v.as_str())
                .ok_or_else(|| {
                    ClobError::InvalidOrder("Response missing 'next_cursor' field".to_string())
                })?
                .to_string();

            // Extract the "data" field
            let data = response.get("data").ok_or_else(|| {
                ClobError::InvalidOrder("Response missing 'data' field".to_string())
            })?;

            // Parse the API response using Trade from types module
            let page_trades: Vec<Trade> = serde_json::from_value(data.clone()).map_err(|e| {
                ClobError::InvalidOrder(format!("Failed to parse trades from data field: {}", e))
            })?;

            all_trades.extend(page_trades);
        }

        Ok(all_trades)
    }

    // ============================================================================
    // Market Data Methods (Public - L0)
    // ============================================================================

    /// Get order book for a token
    ///
    /// # Arguments
    /// * `token_id` - Token ID to get orderbook for
    pub async fn get_order_book(&self, token_id: &str) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("token_id".to_string(), token_id.to_string());

        self.http_client
            .get(endpoints::GET_ORDER_BOOK, Some(&params), L0, None, None, None)
            .await
    }

    /// Get order books for multiple tokens in batch
    ///
    /// # Arguments
    /// * `token_ids` - Vector of token IDs
    pub async fn get_order_books(&self, token_ids: Vec<String>) -> Result<Vec<serde_json::Value>> {
        let body: Vec<HashMap<String, String>> = token_ids
            .into_iter()
            .map(|token_id| {
                let mut map = HashMap::new();
                map.insert("token_id".to_string(), token_id);
                map
            })
            .collect();

        self.http_client
            .post(endpoints::GET_ORDER_BOOKS, Some(&body), L0, None, None, None)
            .await
    }

    /// Get midpoint price for a token
    ///
    /// # Arguments
    /// * `token_id` - Token ID
    pub async fn get_midpoint(&self, token_id: &str) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("token_id".to_string(), token_id.to_string());

        self.http_client
            .get(endpoints::MID_POINT, Some(&params), L0, None, None, None)
            .await
    }

    /// Get midpoints for multiple tokens in batch
    ///
    /// # Arguments
    /// * `token_ids` - Vector of token IDs
    pub async fn get_midpoints(&self, token_ids: Vec<String>) -> Result<serde_json::Value> {
        let body: Vec<HashMap<String, String>> = token_ids
            .into_iter()
            .map(|token_id| {
                let mut map = HashMap::new();
                map.insert("token_id".to_string(), token_id);
                map
            })
            .collect();

        self.http_client
            .post(endpoints::MID_POINTS, Some(&body), L0, None, None, None)
            .await
    }

    /// Get market price for a token and side
    ///
    /// # Arguments
    /// * `token_id` - Token ID
    /// * `side` - BUY or SELL
    pub async fn get_price(&self, token_id: &str, side: OrderSide) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("token_id".to_string(), token_id.to_string());
        params.insert("side".to_string(), side.to_string());

        self.http_client
            .get(endpoints::PRICE, Some(&params), L0, None, None, None)
            .await
    }

    /// Get prices for multiple tokens in batch
    ///
    /// # Arguments
    /// * `params` - Vector of (token_id, side) tuples
    pub async fn get_prices(&self, params: Vec<(String, OrderSide)>) -> Result<serde_json::Value> {
        let body: Vec<HashMap<String, String>> = params
            .into_iter()
            .map(|(token_id, side)| {
                let mut map = HashMap::new();
                map.insert("token_id".to_string(), token_id);
                map.insert("side".to_string(), side.to_string());
                map
            })
            .collect();

        self.http_client
            .post(endpoints::GET_PRICES, Some(&body), L0, None, None, None)
            .await
    }

    /// Get spread for a token
    ///
    /// # Arguments
    /// * `token_id` - Token ID
    pub async fn get_spread(&self, token_id: &str) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("token_id".to_string(), token_id.to_string());

        self.http_client
            .get(endpoints::GET_SPREAD, Some(&params), L0, None, None, None)
            .await
    }

    /// Get spreads for multiple tokens in batch
    ///
    /// # Arguments
    /// * `token_ids` - Vector of token IDs
    pub async fn get_spreads(&self, token_ids: Vec<String>) -> Result<serde_json::Value> {
        let body: Vec<HashMap<String, String>> = token_ids
            .into_iter()
            .map(|token_id| {
                let mut map = HashMap::new();
                map.insert("token_id".to_string(), token_id);
                map
            })
            .collect();

        self.http_client
            .post(endpoints::GET_SPREADS, Some(&body), L0, None, None, None)
            .await
    }

    /// Get fee rate for a token
    ///
    /// # Arguments
    /// * `token_id` - Token ID
    pub async fn get_fee_rate(&self, token_id: &str) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("token_id".to_string(), token_id.to_string());

        self.http_client
            .get(endpoints::GET_FEE_RATE, Some(&params), L0, None, None, None)
            .await
    }

    /// Get tick size for a token
    ///
    /// # Arguments
    /// * `token_id` - Token ID
    pub async fn get_tick_size(&self, token_id: &str) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("token_id".to_string(), token_id.to_string());

        self.http_client
            .get(endpoints::GET_TICK_SIZE, Some(&params), L0, None, None, None)
            .await
    }

    /// Get neg risk flag for a token
    ///
    /// # Arguments
    /// * `token_id` - Token ID
    pub async fn get_neg_risk(&self, token_id: &str) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("token_id".to_string(), token_id.to_string());

        self.http_client
            .get(endpoints::GET_NEG_RISK, Some(&params), L0, None, None, None)
            .await
    }

    /// Get last trade price for a token
    ///
    /// # Arguments
    /// * `token_id` - Token ID
    pub async fn get_last_trade_price(&self, token_id: &str) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("token_id".to_string(), token_id.to_string());

        self.http_client
            .get(endpoints::GET_LAST_TRADE_PRICE, Some(&params), L0, None, None, None)
            .await
    }

    /// Get last trade prices for multiple tokens in batch
    ///
    /// # Arguments
    /// * `token_ids` - Vector of token IDs
    pub async fn get_last_trade_prices(&self, token_ids: Vec<String>) -> Result<serde_json::Value> {
        let body: Vec<HashMap<String, String>> = token_ids
            .into_iter()
            .map(|token_id| {
                let mut map = HashMap::new();
                map.insert("token_id".to_string(), token_id);
                map
            })
            .collect();

        self.http_client
            .post(endpoints::GET_LAST_TRADES_PRICES, Some(&body), L0, None, None, None)
            .await
    }

    // ============================================================================
    // Markets Methods (Public - L0)
    // ============================================================================

    /// Get sampling markets (markets used for sampling)
    ///
    /// # Arguments
    /// * `next_cursor` - Optional cursor for pagination (defaults to "MA==")
    pub async fn get_sampling_markets(&self, next_cursor: Option<&str>) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("next_cursor".to_string(), next_cursor.unwrap_or("MA==").to_string());

        self.http_client
            .get(endpoints::GET_SAMPLING_MARKETS, Some(&params), L0, None, None, None)
            .await
    }

    /// Get sampling simplified markets
    ///
    /// # Arguments
    /// * `next_cursor` - Optional cursor for pagination (defaults to "MA==")
    pub async fn get_sampling_simplified_markets(&self, next_cursor: Option<&str>) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("next_cursor".to_string(), next_cursor.unwrap_or("MA==").to_string());

        self.http_client
            .get(endpoints::GET_SAMPLING_SIMPLIFIED_MARKETS, Some(&params), L0, None, None, None)
            .await
    }

    /// Get all markets
    ///
    /// # Arguments
    /// * `next_cursor` - Optional cursor for pagination (defaults to "MA==")
    pub async fn get_markets(&self, next_cursor: Option<&str>) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("next_cursor".to_string(), next_cursor.unwrap_or("MA==").to_string());

        self.http_client
            .get(endpoints::GET_MARKETS, Some(&params), L0, None, None, None)
            .await
    }

    /// Get simplified markets
    ///
    /// # Arguments
    /// * `next_cursor` - Optional cursor for pagination (defaults to "MA==")
    pub async fn get_simplified_markets(&self, next_cursor: Option<&str>) -> Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("next_cursor".to_string(), next_cursor.unwrap_or("MA==").to_string());

        self.http_client
            .get(endpoints::GET_SIMPLIFIED_MARKETS, Some(&params), L0, None, None, None)
            .await
    }

    /// Get a specific market by condition ID
    ///
    /// # Arguments
    /// * `condition_id` - Condition ID of the market
    pub async fn get_market(&self, condition_id: &str) -> Result<serde_json::Value> {
        let endpoint = format!("{}{}", endpoints::GET_MARKET, condition_id);

        self.http_client
            .get(&endpoint, None, L0, None, None, None)
            .await
    }

    /// Get market trades events by condition ID
    ///
    /// # Arguments
    /// * `condition_id` - Condition ID of the market
    pub async fn get_market_trades_events(&self, condition_id: &str) -> Result<serde_json::Value> {
        let endpoint = format!("{}{}", endpoints::GET_MARKET_TRADES_EVENTS, condition_id);

        self.http_client
            .get(&endpoint, None, L0, None, None, None)
            .await
    }

    /// Get current server time (useful for testing connectivity)
    pub async fn get_server_time(&self) -> Result<serde_json::Value> {
        self.http_client
            .get(endpoints::TIME, None, L0, None, None, None)
            .await
    }
}

impl std::fmt::Display for OrderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderType::GTC => write!(f, "GTC"),
            OrderType::FOK => write!(f, "FOK"),
            OrderType::GTD => write!(f, "GTD"),
            OrderType::FAK => write!(f, "FAK"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        // Test with dummy private key (32 bytes of 0x01)
        let private_key = "0101010101010101010101010101010101010101010101010101010101010101";
        let client = ClobClient::new("https://clob.polymarket.com", private_key, 137);

        assert!(client.is_ok());
    }

    #[test]
    fn test_api_creds_setting() {
        let private_key = "0101010101010101010101010101010101010101010101010101010101010101";
        let client = ClobClient::new("https://clob.polymarket.com", private_key, 137).unwrap();

        assert!(client.get_api_creds().is_none());

        let creds = ApiCreds {
            api_key: "test_key".to_string(),
            api_secret: "test_secret".to_string(),
            api_passphrase: "test_passphrase".to_string(),
        };

        client.set_api_creds(creds.clone());

        let stored_creds = client.get_api_creds();
        assert!(stored_creds.is_some());
        assert_eq!(stored_creds.unwrap().api_key, "test_key");
    }

    #[test]
    fn test_contract_address_helpers() {
        let private_key = "0101010101010101010101010101010101010101010101010101010101010101";

        // Test Polygon mainnet (chain ID 137)
        let client = ClobClient::new("https://clob.polymarket.com", private_key, 137).unwrap();

        // Test collateral address
        let collateral = client.get_collateral_address();
        assert!(collateral.is_some());
        assert_eq!(collateral.unwrap(), "0x2791Bca1f2de4661ED88A30C99A7a9449Aa84174");

        // Test conditional tokens address
        let conditional = client.get_conditional_address();
        assert!(conditional.is_some());
        assert_eq!(conditional.unwrap(), "0x4D97DCd97eC945f40cF65F87097ACe5EA0476045");

        // Test exchange address (regular)
        let exchange = client.get_exchange_address(false);
        assert!(exchange.is_some());
        assert_eq!(exchange.unwrap(), "0x4bFb41d5B3570DeFd03C39a9A4D8dE6Bd8B8982E");

        // Test exchange address (neg-risk)
        let neg_risk_exchange = client.get_exchange_address(true);
        assert!(neg_risk_exchange.is_some());
        assert_eq!(neg_risk_exchange.unwrap(), "0xC5d563A36AE78145C45a50134d48A1215220f80a");

        // Test invalid chain ID
        let invalid_client = ClobClient::new("https://clob.polymarket.com", private_key, 999).unwrap();
        assert!(invalid_client.get_collateral_address().is_none());
        assert!(invalid_client.get_conditional_address().is_none());
        assert!(invalid_client.get_exchange_address(false).is_none());
    }
}
