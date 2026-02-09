// Phase 1: Core Infrastructure ✓
mod error;
pub use error::*;

mod config;
pub use config::*;

mod types;
pub use types::*;

// Phase 2: Contracts & Constants ✓
pub mod contracts;
pub use contracts::{get_addresses, Addresses};

// Phase 3: Wallet Layer ✓
pub mod wallet;
pub use wallet::{OnchainClient, OnchainClientBuilder, OnchainProvider, OnchainSigner};

// Phase 4: Token Operations ✓
mod tokens;

// All CTF operations (split, merge, redeem) are handled via proxy methods
pub mod proxy;

// Phase 7: Safe Wallet Support (TODO)
// mod safe;
// pub use safe::*;
