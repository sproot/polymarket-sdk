//! Types for the relayer service

use serde::{Deserialize, Serialize};

/// Response from the relay-payload endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelayPayload {
    /// Address of the relayer that will submit the transaction
    pub address: String,
    /// Nonce to use for the transaction
    pub nonce: String,
}

/// Signature parameters for the relayed transaction
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignatureParams {
    /// Gas price (usually "0" since relayer pays)
    pub gas_price: String,
    /// Gas limit for the transaction
    pub gas_limit: String,
    /// Relayer fee (usually "0")
    pub relayer_fee: String,
    /// Relay hub contract address
    pub relay_hub: String,
    /// Relayer address
    pub relay: String,
}

/// Request to submit a transaction via the relayer
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayerSubmitRequest {
    /// The EOA address that owns the proxy wallet
    pub from: String,
    /// The proxy factory contract address
    pub to: String,
    /// The proxy wallet address
    pub proxy_wallet: String,
    /// Encoded transaction data
    pub data: String,
    /// Nonce from relay-payload
    pub nonce: String,
    /// Signature of the transaction
    pub signature: String,
    /// Signature parameters
    pub signature_params: SignatureParams,
    /// Transaction type (always "PROXY" for proxy wallets)
    #[serde(rename = "type")]
    pub tx_type: String,
    /// Optional metadata
    pub metadata: String,
}

/// Response from submitting a transaction
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayerSubmitResponse {
    /// Unique transaction ID
    #[serde(rename = "transactionID")]
    pub transaction_id: String,
    /// Transaction hash
    pub transaction_hash: String,
    /// Current state of the transaction
    pub state: String,
}

/// Transaction status response
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayerTransaction {
    /// Unique transaction ID
    #[serde(rename = "transactionID")]
    pub transaction_id: String,
    /// Transaction hash
    pub transaction_hash: String,
    /// From address (EOA)
    pub from: String,
    /// To address (proxy factory)
    pub to: String,
    /// Proxy wallet address
    #[serde(rename = "proxyAddress")]
    pub proxy_address: String,
    /// Encoded transaction data
    pub data: String,
    /// Nonce
    pub nonce: String,
    /// Value
    #[serde(default)]
    pub value: String,
    /// Signature
    pub signature: String,
    /// Current state (STATE_NEW, STATE_EXECUTED, etc.)
    pub state: String,
    /// Transaction type
    #[serde(rename = "type")]
    pub tx_type: String,
    /// Owner address
    pub owner: String,
    /// Metadata
    pub metadata: String,
    /// Created timestamp
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Updated timestamp
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
