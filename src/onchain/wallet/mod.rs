//! Wallet layer for interacting with Polygon blockchain
//!
//! This module provides the core `OnchainClient` for managing wallets,
//! signing transactions, and interacting with smart contracts.

mod provider;
pub use provider::OnchainProvider;

mod signer;
pub use signer::OnchainSigner;

mod builder;
pub use builder::OnchainClientBuilder;

mod client;
pub use client::OnchainClient;
