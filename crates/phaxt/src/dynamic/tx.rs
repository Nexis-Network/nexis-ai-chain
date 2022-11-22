use parity_scale_codec::Encode;
use nexis_types::messaging::SignedMessage;
use subxt::{tx::StaticTxPayload, utils::Encoded};

pub fn register_worker(
    pruntime_info: Vec<u8>,
    attestation: Vec<u8>,
    v2: bool,
) -> StaticTxPayload<Encoded> {
    let args = (Encoded(pruntime_info), Encoded(attestation)).encode();
    let call_name = if v2 {
        "register_worker_v2"
    } else {
        "register_worker"
    };
    StaticTxPayload::new(
        "NexisRegistry",
        call_name,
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
