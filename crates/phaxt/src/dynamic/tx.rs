use parity_scale_codec::Encode;
use nexis_pallets::pallet_registry::Attestation;
use nexis_types::messaging::SignedMessage;
use subxt::{tx::StaticTxPayload, utils::Encoded};

pub fn register_worker(
    pruntime_info: Vec<u8>,
    attestation: Attestation,
) -> StaticTxPayload<Encoded> {
    let args = (Encoded(pruntime_info), attestation).encode();
    StaticTxPayload::new(
        "NexisRegistry",
        "register_worker",
        Encoded(args),
        Default::default(),
    )
    .unvalidated()
}

pub fn update_worker_endpoint(
    signed_endpoint: Vec<u8>,
    signature: Vec<u8>,
) -> StaticTxPayload<Encoded> {
    let args = (Encoded(signed_endpoint), signature).encode();
    StaticTxPayload::new(
        "NexisRegistry",
        "update_worker_endpoint",
        Encoded(args),
        Default::default(),
    )
    .unvalidated()
}

pub fn sync_offchain_message(message: SignedMessage) -> StaticTxPayload<SignedMessage> {
    StaticTxPayload::new(
        "NexisMq",
        "sync_offchain_message",
        message,
        Default::default(),
    )
    .unvalidated()
}
