use alloy::primitives::{FixedBytes, U256};

/// Transaction hash type
pub type TxHash = FixedBytes<32>;

/// Condition ID - unique identifier for a market condition
pub type ConditionId = FixedBytes<32>;

/// Collection ID - used in position calculation
pub type CollectionId = FixedBytes<32>;

/// Position ID - unique identifier for a token position
pub type PositionId = U256;

/// Wallet type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalletType {
    /// Standard EOA wallet with private key
    PrivateKey,
    /// Proxy wallet (email/Magic accounts)
    Proxy,
    /// Safe (Gnosis Safe) wallet
    Safe,
}

/// Transaction options for onchain operations
#[derive(Debug, Clone, Default)]
pub struct TransactionOptions {
    /// Gas price in wei (None = auto)
    pub gas_price: Option<U256>,

    /// Gas limit (None = auto estimate)
    pub gas_limit: Option<U256>,

    /// Wait for transaction confirmation
    pub wait_for_confirmation: bool,

    /// Number of confirmations to wait for
    pub confirmations: Option<u64>,

    /// Timeout for transaction confirmation (default: 5 minutes)
    pub timeout: Option<std::time::Duration>,
}

impl TransactionOptions {
    /// Create default options
    pub fn new() -> Self {
        Self {
            gas_price: None,
            gas_limit: None,
            wait_for_confirmation: true,
            confirmations: Some(1),
            timeout: Some(std::time::Duration::from_secs(300)), // 5 minutes default
        }
    }

    /// Set gas price
    pub fn with_gas_price(mut self, gas_price: U256) -> Self {
        self.gas_price = Some(gas_price);
        self
    }

    /// Set gas limit
    pub fn with_gas_limit(mut self, gas_limit: U256) -> Self {
        self.gas_limit = Some(gas_limit);
        self
    }

    /// Don't wait for confirmation
    pub fn no_wait(mut self) -> Self {
        self.wait_for_confirmation = false;
        self
    }

    /// Set number of confirmations
    pub fn with_confirmations(mut self, confirmations: u64) -> Self {
        self.confirmations = Some(confirmations);
        self
    }

    /// Set timeout for transaction confirmation
    pub fn with_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }
}

/// Options for split operations
#[derive(Debug, Clone)]
pub struct SplitOptions {
    /// Whether this is a negative risk market
    pub neg_risk: bool,

    /// Transaction options
    pub tx_options: TransactionOptions,
}

impl SplitOptions {
    /// Create new split options
    pub fn new(neg_risk: bool) -> Self {
        Self {
            neg_risk,
            tx_options: TransactionOptions::new(),
        }
    }

    /// Set transaction options
    pub fn with_tx_options(mut self, tx_options: TransactionOptions) -> Self {
        self.tx_options = tx_options;
        self
    }
}

impl Default for SplitOptions {
    fn default() -> Self {
        Self::new(false)
    }
}

/// Options for merge operations
#[derive(Debug, Clone)]
pub struct MergeOptions {
    /// Whether this is a negative risk market
    pub neg_risk: bool,

    /// Transaction options
    pub tx_options: TransactionOptions,
}

impl MergeOptions {
    /// Create new merge options
    pub fn new(neg_risk: bool) -> Self {
        Self {
            neg_risk,
            tx_options: TransactionOptions::new(),
        }
    }

    /// Set transaction options
    pub fn with_tx_options(mut self, tx_options: TransactionOptions) -> Self {
        self.tx_options = tx_options;
        self
    }
}

impl Default for MergeOptions {
    fn default() -> Self {
        Self::new(false)
    }
}

/// Options for redeem operations
#[derive(Debug, Clone, Default)]
pub struct RedeemOptions {
    /// Transaction options
    pub tx_options: TransactionOptions,
}

impl RedeemOptions {
    /// Create new redeem options
    pub fn new() -> Self {
        Self {
            tx_options: TransactionOptions::new(),
        }
    }

    /// Set transaction options
    pub fn with_tx_options(mut self, tx_options: TransactionOptions) -> Self {
        self.tx_options = tx_options;
        self
    }
}

/// Token balance information
#[derive(Debug, Clone)]
pub struct TokenBalance {
    /// Token address (or position ID for ERC1155)
    pub token: String,

    /// Balance amount
    pub balance: U256,

    /// Human-readable formatted balance
    pub formatted: String,
}

/// Binary outcome index (0 for NO, 1 for YES in binary markets)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutcomeIndex {
    /// NO outcome (index 0)
    No = 0,
    /// YES outcome (index 1)
    Yes = 1,
}

impl From<OutcomeIndex> for U256 {
    fn from(outcome: OutcomeIndex) -> Self {
        U256::from(outcome as u8)
    }
}

/// Standard partition for binary markets [1, 2]
pub const BINARY_PARTITION: [u8; 2] = [1, 2];

/// Convert binary partition to U256 vec
pub fn binary_partition() -> Vec<U256> {
    BINARY_PARTITION
        .iter()
        .map(|&x| U256::from(x))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transaction_options_builder() {
        let opts = TransactionOptions::new()
            .with_gas_price(U256::from(100))
            .with_confirmations(2);

        assert_eq!(opts.gas_price, Some(U256::from(100)));
        assert_eq!(opts.confirmations, Some(2));
        assert!(opts.wait_for_confirmation);
    }

    #[test]
    fn test_split_options_default() {
        let opts = SplitOptions::default();
        assert!(!opts.neg_risk);
        assert!(opts.tx_options.wait_for_confirmation);
    }

    #[test]
    fn test_split_options_neg_risk() {
        let opts = SplitOptions::new(true);
        assert!(opts.neg_risk);
    }

    #[test]
    fn test_outcome_index_conversion() {
        let no: U256 = OutcomeIndex::No.into();
        let yes: U256 = OutcomeIndex::Yes.into();
        assert_eq!(no, U256::from(0));
        assert_eq!(yes, U256::from(1));
    }

    #[test]
    fn test_binary_partition() {
        let partition = binary_partition();
        assert_eq!(partition.len(), 2);
        assert_eq!(partition[0], U256::from(1));
        assert_eq!(partition[1], U256::from(2));
    }

    #[test]
    fn test_wallet_type() {
        assert_eq!(WalletType::PrivateKey, WalletType::PrivateKey);
        assert_ne!(WalletType::PrivateKey, WalletType::Proxy);
    }
}
