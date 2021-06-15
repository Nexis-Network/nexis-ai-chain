#![cfg_attr(not(feature = "std"), no_std)]

// pub mod mq;
pub mod nexis_legacy;

// pub use mq as pallet_mq;
pub use nexis_legacy as pallet_nexis;
