/// Data API types for user positions, trades, and activity
///
/// Reference: https://docs.polymarket.com/api-reference/core

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Current position for a user
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    /// Proxy wallet address
    #[serde(rename = "proxyWallet")]
    pub proxy_wallet: String,

    /// Asset/token ID
    pub asset: String,

    /// Condition ID
    #[serde(rename = "conditionId")]
    pub condition_id: String,

    /// Current size of the position
    pub size: Decimal,

    /// Average entry price
    #[serde(rename = "avgPrice")]
    pub avg_price: Decimal,

    /// Initial value in USDC
    #[serde(rename = "initialValue")]
    pub initial_value: Decimal,

    /// Current value in USDC
    #[serde(rename = "currentValue")]
    pub current_value: Decimal,

    /// Cash profit/loss
    #[serde(rename = "cashPnl")]
    pub cash_pnl: Decimal,

    /// Percent profit/loss
    #[serde(rename = "percentPnl")]
    pub percent_pnl: Decimal,

    /// Current market price
    #[serde(rename = "curPrice")]
    pub cur_price: Decimal,

    /// Whether this position is redeemable
    pub redeemable: bool,

    /// Whether this position is mergeable
    pub mergeable: bool,

    /// Market title
    pub title: String,

    /// Market slug
    pub slug: String,

    /// Outcome (e.g., "Up", "Down", "Yes", "No")
    pub outcome: String,

    /// Outcome index (0 or 1)
    #[serde(rename = "outcomeIndex")]
    pub outcome_index: u8,

    /// End date
    #[serde(rename = "endDate")]
    pub end_date: String,

    /// Opposite outcome (e.g., if this is "Up", opposite is "Down")
    #[serde(rename = "oppositeOutcome")]
    pub opposite_outcome: Option<String>,

    /// Opposite asset token ID
    #[serde(rename = "oppositeAsset")]
    pub opposite_asset: Option<String>,

    /// Additional fields
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

/// Trade information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    /// Proxy wallet address
    #[serde(rename = "proxyWallet")]
    pub proxy_wallet: String,

    /// Trade side (BUY or SELL)
    pub side: String,

    /// Asset/token ID
    pub asset: String,

    /// Condition ID (market identifier)
    #[serde(rename = "conditionId")]
    pub condition_id: String,

    /// Trade size
    pub size: Decimal,

    /// Execution price
    pub price: Decimal,

    /// Timestamp (Unix timestamp)
    pub timestamp: i64,

    /// Market title
    pub title: String,

    /// Market slug
    pub slug: String,

    /// Market icon URL
    pub icon: Option<String>,

    /// Event slug
    #[serde(rename = "eventSlug")]
    pub event_slug: String,

    /// Outcome (Up/Down/Yes/No)
    pub outcome: String,

    /// Outcome index (0 or 1)
    #[serde(rename = "outcomeIndex")]
    pub outcome_index: u8,

    /// Username
    pub name: Option<String>,

    /// Pseudonym
    pub pseudonym: Option<String>,

    /// Bio
    pub bio: Option<String>,

    /// Profile image URL
    #[serde(rename = "profileImage")]
    pub profile_image: Option<String>,

    /// Transaction hash
    #[serde(rename = "transactionHash")]
    pub transaction_hash: Option<String>,

    /// Fee paid
    pub fee: Option<Decimal>,

    /// Additional fields
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

/// User activity event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Activity {
    /// Event ID
    pub id: String,

    /// Activity type (e.g., "trade", "deposit", "withdrawal")
    #[serde(rename = "type")]
    pub activity_type: String,

    /// Market identifier (if applicable)
    pub market: Option<String>,

    /// Asset/token ID (if applicable)
    pub asset_id: Option<String>,

    /// Amount involved
    pub amount: Option<String>,

    /// Timestamp
    pub timestamp: String,

    /// Additional details
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

/// Closed position information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosedPosition {
    /// Market identifier
    pub market: String,

    /// Asset/token ID
    pub asset_id: String,

    /// Position size
    pub size: String,

    /// Average entry price
    #[serde(rename = "avgEntryPrice")]
    pub avg_entry_price: Option<String>,

    /// Average exit price
    #[serde(rename = "avgExitPrice")]
    pub avg_exit_price: Option<String>,

    /// Realized profit/loss
    pub pnl: Option<String>,

    /// Close timestamp
    #[serde(rename = "closedAt")]
    pub closed_at: Option<String>,

    /// Additional fields
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

/// Total portfolio value response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioValue {
    /// Total value in USDC
    pub total: String,

    /// Breakdown by asset (if available)
    pub positions: Option<Vec<Position>>,

    /// Additional fields
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

/// Total markets count response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketsTraded {
    /// Total number of markets traded
    pub count: u64,

    /// Additional fields
    #[serde(flatten)]
    pub extra: serde_json::Value,
}
