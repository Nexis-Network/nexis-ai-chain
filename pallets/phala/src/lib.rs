#![cfg_attr(not(feature = "std"), no_std)]

//! Nexis Pallets
//!
//! This is the central crate of Nexis tightly-coupled pallets.
//!
//! - `nexis_legacy`: The legacy `pallet-nexis`; will be retired gradually
//! - `mq`: The message queue to connect components in the network
//! - `registry`: Manages the public key of offchain components (i.e. workers and contracts)
//! - `mining`: Manages mining lifecycle, reward and slashes
//! - `stakepool`: Pool for collaboratively mining staking

pub(crate) mod accumulator;
pub(crate) mod attestation;
pub(crate) mod balance_convert;
pub mod constants;
pub(crate) mod fixed_point;

pub mod mining;
pub mod mq;
pub mod registry;
pub mod stakepool;

// Alias
pub use mining as pallet_mining;
pub use mq as pallet_mq;
pub use registry as pallet_registry;
pub use stakepool as pallet_stakepool;

#[cfg(feature = "native")]
use sp_core::hashing;

#[cfg(not(feature = "native"))]
use sp_io::hashing;

#[cfg(test)]
mod mock;
