#![cfg_attr(not(feature = "std"), no_std)]

pub mod mq;
pub mod nexis_legacy;
pub mod registry;

// Alicas
pub use mq as pallet_mq;
pub use nexis_legacy as pallet_nexis;
pub use registry as pallet_registry;
