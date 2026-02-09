use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_with::{serde_as, DefaultOnError};

use crate::clob::constants::ZERO_ADDRESS;

/// Order side (BUY or SELL)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderSide {
    BUY,
    SELL,
}

impl std::fmt::Display for OrderSide {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderSide::BUY => write!(f, "BUY"),
            OrderSide::SELL => write!(f, "SELL"),
        }
    }
}

/// Signature type for order signing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignatureType {
    /// Externally Owned Account (EOA)
    #[serde(rename = "0")]
    Eoa = 0,
    /// Polymarket Proxy
    #[serde(rename = "1")]
    PolyProxy = 1,
    /// Polymarket Gnosis Safe
    #[serde(rename = "2")]
    PolyGnosisSafe = 2,
}

/// Order types supported by the CLOB
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderType {
    /// Good Till Cancel - remains active until filled or cancelled
    GTC,
    /// Fill Or Kill - must be filled immediately and completely or cancelled
    FOK,
    /// Good Till Date - active until a specified expiration time
    GTD,
    /// Fill And Kill - fills as much as possible immediately, cancels remainder
    FAK,
}

/// Order status returned when placing an order
///
/// Per Polymarket API docs, the status field provides additional information
/// about the order's state after placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OrderStatus {
    /// Order placed and matched with an existing resting order
    Matched,
    /// Order placed and resting on the book
    Live,
    /// Order marketable, but subject to matching delay
    Delayed,
    /// Order marketable, but failure delaying, placement successful
    Unmatched,
}

impl Default for OrderType {
    fn default() -> Self {
        Self::GTC
    }
}

/// Asset types for balance/allowance queries
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AssetType {
    Collateral,
    Conditional,
}

/// Tick size options for order pricing
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TickSize {
    #[serde(rename = "0.1")]
    ZeroPointOne,
    #[serde(rename = "0.01")]
    ZeroPointZeroOne,
    #[serde(rename = "0.001")]
    ZeroPointZeroZeroOne,
    #[serde(rename = "0.0001")]
    ZeroPointZeroZeroZeroOne,
}

impl TickSize {
    pub fn as_f64(&self) -> f64 {
        match self {
            TickSize::ZeroPointOne => 0.1,
            TickSize::ZeroPointZeroOne => 0.01,
            TickSize::ZeroPointZeroZeroOne => 0.001,
            TickSize::ZeroPointZeroZeroZeroOne => 0.0001,
        }
    }

    pub fn as_decimal(&self) -> Decimal {
        match self {
            TickSize::ZeroPointOne => Decimal::new(1, 1),           // 0.1
            TickSize::ZeroPointZeroOne => Decimal::new(1, 2),       // 0.01
            TickSize::ZeroPointZeroZeroOne => Decimal::new(1, 3),   // 0.001
            TickSize::ZeroPointZeroZeroZeroOne => Decimal::new(1, 4), // 0.0001
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            TickSize::ZeroPointOne => "0.1",
            TickSize::ZeroPointZeroOne => "0.01",
            TickSize::ZeroPointZeroZeroOne => "0.001",
            TickSize::ZeroPointZeroZeroZeroOne => "0.0001",
        }
    }
}

/// API credentials for L2 authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiCreds {
    #[serde(rename = "apiKey", alias = "api_key")]
    pub api_key: String,
    #[serde(rename = "secret", alias = "api_secret")]
    pub api_secret: String,
    #[serde(rename = "passphrase", alias = "api_passphrase")]
    pub api_passphrase: String,
}

/// Request arguments for internal HTTP helpers
#[derive(Debug, Clone)]
pub struct RequestArgs {
    pub method: String,
    pub request_path: String,
    /// Body as a JSON string (already serialized with Python-compatible format)
    /// IMPORTANT: This must be the exact string used for both HMAC and HTTP body
    pub body: Option<String>,
}

/// Parameters for order book queries
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookParams {
    pub token_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
}

/// Arguments for creating a limit order
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderArgs {
    /// TokenID of the Conditional token asset being traded
    pub token_id: String,

    /// Price used to create the order
    pub price: f64,

    /// Size in terms of the ConditionalToken
    pub size: f64,

    /// Side of the order ("BUY" or "SELL")
    pub side: String,

    /// Fee rate, in basis points, charged to the order maker
    #[serde(default)]
    pub fee_rate_bps: u32,

    /// Nonce used for onchain cancellations
    #[serde(default)]
    pub nonce: u64,

    /// Timestamp after which the order is expired (0 = no expiration)
    #[serde(default)]
    pub expiration: u64,

    /// Address of the order taker (ZERO_ADDRESS for public orders)
    #[serde(default = "default_taker")]
    pub taker: String,
}

fn default_taker() -> String {
    ZERO_ADDRESS.to_string()
}

impl Default for OrderArgs {
    fn default() -> Self {
        Self {
            token_id: String::new(),
            price: 0.0,
            size: 0.0,
            side: String::new(),
            fee_rate_bps: 0,
            nonce: 0,
            expiration: 0,
            taker: ZERO_ADDRESS.to_string(),
        }
    }
}

/// Partial order arguments (before signing)
/// Used internally by order builders
#[derive(Debug, Clone)]
pub struct PartialOrderArgs {
    pub salt: u64,
    pub maker: String,
    pub signer: String,
    pub taker: String,
    pub token_id: String,
    pub maker_amount: String,
    pub taker_amount: String,
    pub side: OrderSide,
    pub fee_rate_bps: u16,
    pub nonce: u64,
    pub signature_type: SignatureType,
    pub expiration: u64,
}

/// Signed order arguments (after signing)
/// Used by order builders to return signed orders
#[derive(Debug, Clone)]
pub struct SignedOrderArgs {
    pub salt: u64,
    pub maker: String,
    pub signer: String,
    pub taker: String,
    pub token_id: String,
    pub maker_amount: String,
    pub taker_amount: String,
    pub side: OrderSide,
    pub fee_rate_bps: u16,
    pub nonce: u64,
    pub signature_type: SignatureType,
    pub expiration: u64,
    pub signature: String,
}

/// Arguments for creating a market order
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketOrderArgs {
    /// TokenID of the Conditional token asset being traded
    pub token_id: String,

    /// BUY orders: $$$ Amount to buy, SELL orders: Shares to sell
    pub amount: f64,

    /// Side of the order ("BUY" or "SELL")
    pub side: String,

    /// Price used to create the order (calculated if 0)
    #[serde(default)]
    pub price: f64,

    /// Fee rate, in basis points, charged to the order maker
    #[serde(default)]
    pub fee_rate_bps: u32,

    /// Nonce used for onchain cancellations
    #[serde(default)]
    pub nonce: u64,

    /// Address of the order taker (ZERO_ADDRESS for public orders)
    #[serde(default = "default_taker")]
    pub taker: String,

    /// Order type for market orders (typically FOK)
    #[serde(default)]
    pub order_type: OrderType,
}

impl Default for MarketOrderArgs {
    fn default() -> Self {
        Self {
            token_id: String::new(),
            amount: 0.0,
            side: String::new(),
            price: 0.0,
            fee_rate_bps: 0,
            nonce: 0,
            taker: ZERO_ADDRESS.to_string(),
            order_type: OrderType::FOK,
        }
    }
}

/// Parameters for trade queries
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub maker_address: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<i64>,
}

/// Parameters for open order queries
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenOrderParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
}

/// Parameters for dropping notifications
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropNotificationParams {
    pub ids: Vec<String>,
}

/// Order summary in orderbook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderSummary {
    #[serde(with = "rust_decimal::serde::str")]
    pub price: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub size: Decimal,
}

/// Complete orderbook summary
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderBookSummary {
    pub market: String,
    pub asset_id: String,
    pub timestamp: String,
    pub bids: Vec<OrderSummary>,
    pub asks: Vec<OrderSummary>,
    #[serde(skip_serializing_if = "Option::is_none", with = "rust_decimal::serde::str_option", default)]
    pub min_order_size: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neg_risk: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", with = "rust_decimal::serde::str_option", default)]
    pub tick_size: Option<Decimal>,
    pub hash: String,
}

/// Parameters for balance/allowance queries
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceAllowanceParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_type: Option<AssetType>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_type: Option<i32>,
}

/// Parameters for order scoring query
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderScoringParams {
    #[serde(rename = "orderId")]
    pub order_id: String,
}

/// Parameters for batch order scoring query
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrdersScoringParams {
    #[serde(rename = "orderIds")]
    pub order_ids: Vec<String>,
}

/// Options for creating an order
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrderOptions {
    pub tick_size: TickSize,
    pub neg_risk: bool,
}

/// Partial options for creating an order (with defaults)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartialCreateOrderOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tick_size: Option<TickSize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub neg_risk: Option<bool>,
}

/// Rounding configuration for order values
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoundConfig {
    pub price: f64,
    pub size: f64,
    pub amount: f64,
}

/// Arguments for batch order posting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostOrderArgs {
    pub order: SignedOrder,

    #[serde(rename = "orderType")]
    #[serde(default)]
    pub order_type: OrderType,
}

/// Signed order (from py-order-utils)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignedOrder {
    pub salt: u64,  // integer - random salt to create unique order
    pub maker: String,
    pub signer: String,
    pub taker: String,
    pub token_id: String,
    pub maker_amount: String,
    pub taker_amount: String,
    pub expiration: String,
    pub nonce: String,
    pub fee_rate_bps: String,
    pub side: String,
    pub signature_type: u8,  // integer - signature type enum index
    pub signature: String,
}

/// Order response from API
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderResponse {
    #[serde(rename = "orderID")]  // API uses "orderID" not "orderId"
    pub order_id: String,

    pub owner: String,
    pub maker: String,
    pub asset_id: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub amount: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub price: Decimal,
    pub side: String,
    pub order_type: String,
    pub status: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

/// Response from POST /orders endpoint (batch order placement)
#[serde_as]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostOrderResponse {
    pub success: bool,

    #[serde(rename = "errorMsg", default)]
    pub error_msg: String,

    #[serde(rename = "orderID", default)]
    pub order_id: String,

    #[serde(default, with = "rust_decimal::serde::str_option")]
    pub taking_amount: Option<Decimal>,

    #[serde(default, with = "rust_decimal::serde::str_option")]
    pub making_amount: Option<Decimal>,

    /// Order status after placement (live, matched, delayed, unmatched)
    /// Empty string or invalid value from API is deserialized as None using DefaultOnError
    #[serde_as(as = "DefaultOnError")]
    pub status: Option<OrderStatus>,

    #[serde(default)]
    pub transactions_hashes: Vec<String>,
}

impl PostOrderResponse {
    /// Check if the order was successfully placed
    ///
    /// Returns true only if:
    /// - success=true (no server-side error)
    /// - errorMsg is empty (no client-side validation error)
    ///
    /// Per Polymarket API docs:
    /// - success=false → server-side error
    /// - success=true with errorMsg → client-side validation error (rounding, min size, etc.)
    pub fn is_successful(&self) -> bool {
        self.success && self.error_msg.is_empty()
    }
}

/// Response from DELETE /orders endpoint (cancel orders)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CancelOrdersResponse {
    /// List of successfully canceled order IDs
    #[serde(default)]
    pub canceled: Vec<String>,

    /// Map of order_id -> reason for orders that could not be canceled
    /// Empty when all orders were successfully canceled
    #[serde(default)]
    pub not_canceled: std::collections::HashMap<String, String>,
}

/// Batch order response (legacy - may not be used)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchOrderResponse {
    pub success: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_msg: Option<String>,

    #[serde(default)]
    pub order_ids: Vec<String>,
}

/// API key response
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyResponse {
    pub api_key: String,
    pub api_secret: String,
    pub api_passphrase: String,
}

/// Trade status from the CLOB API
///
/// See: https://docs.polymarket.com/#get-trades
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TradeStatus {
    /// Trade has been matched and sent to the executor service
    Matched,
    /// Trade is observed to be mined into the chain, no finality threshold established
    Mined,
    /// Trade has achieved strong probabilistic finality and was successful (terminal)
    Confirmed,
    /// Trade transaction has failed and is being retried/resubmitted
    Retrying,
    /// Trade has failed and is not being retried (terminal)
    Failed,
}

impl TradeStatus {
    /// Returns true if this status is terminal (no further state changes expected)
    pub fn is_terminal(&self) -> bool {
        matches!(self, TradeStatus::Confirmed | TradeStatus::Failed)
    }
}

/// Maker order information included in trade responses
///
/// See: https://docs.polymarket.com/#get-trades
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MakerOrder {
    pub order_id: String,
    pub maker_address: String,
    pub owner: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub matched_amount: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub fee_rate_bps: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub price: Decimal,
    pub asset_id: String,
    pub outcome: String,
    pub side: String,
}

/// Trade response from /data/trades endpoint
///
/// See: https://docs.polymarket.com/#get-trades
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: String,
    pub taker_order_id: String,
    pub market: String,
    pub asset_id: String,
    pub side: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub size: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub fee_rate_bps: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub price: Decimal,
    pub status: TradeStatus,
    pub match_time: String,
    pub last_update: String,
    pub outcome: String,
    pub maker_address: String,
    pub owner: String,
    pub transaction_hash: String,
    pub bucket_index: i64,
    pub maker_orders: Vec<MakerOrder>,
    pub trader_side: String,
}

/// Market information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Market {
    pub condition_id: String,
    pub question_id: String,
    pub question: String,
    pub description: String,
    pub end_date_iso: String,
    pub outcomes: Vec<String>,
    pub outcome_prices: Vec<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub liquidity: Option<String>,
}

// ============================================================================
// Internal Request/Response Types
// ============================================================================

/// Order posting structure used for both single and batch order submissions
///
/// This type is used in:
/// - Single order posting: POST /order with PostOrder as the body
/// - Batch order posting: POST /orders with Vec<PostOrder> as the body
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostOrder {
    pub order: SignedOrder,
    #[serde(rename = "orderType")]
    pub order_type: String,
    pub owner: String,
}

/// Request body for cancelling a single order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelRequest {
    #[serde(rename = "orderID")]
    pub order_id: String,
}

/// Request body for cancelling market orders
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelMarketRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
}

/// OpenOrder format from Polymarket CLOB API
///
/// Returned by:
/// - GET /data/orders (list of orders)
/// - GET /data/order/<order_hash> (single order)
///
/// Reference: https://docs.polymarket.com/developers/CLOB/orders/get-order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenOrder {
    #[serde(default)]
    pub associate_trades: Vec<String>,
    pub id: String,
    pub status: String,
    pub owner: String,
    pub maker_address: String,
    pub market: String,
    pub asset_id: String,
    pub side: String,

    // Numeric fields are returned as strings by the API
    #[serde(with = "rust_decimal::serde::str")]
    pub original_size: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub size_matched: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub price: Decimal,
    pub outcome: String,
    pub expiration: String,

    pub order_type: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
}
