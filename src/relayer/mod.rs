//! Polymarket Gas Relayer
//!
//! The relayer service allows users to submit transactions without paying gas fees directly.
//! The relayer pays the gas and submits transactions to the blockchain.

mod client;
mod types;

pub use client::RelayerClient;
pub use types::*;
