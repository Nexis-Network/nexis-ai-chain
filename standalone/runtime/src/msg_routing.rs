use super::pallet_mq;
use nexis_pallets::nexis_legacy::OnMessageReceived;
use nexis_types::messaging::{self, BindTopic, Lottery, Message, WorkerReportEvent};
use super::pallet_registry::RegistryEvent;

type BalanceTransfer = messaging::BalanceTransfer<super::AccountId, super::Balance>;
type KittyTransfer = messaging::KittyTransfer<super::AccountId>;

pub struct MessageRouteConfig;

impl pallet_mq::QueueNotifyConfig for MessageRouteConfig {
    /// Handles an incoming message
    fn on_message_received(message: &Message) {
        let result = match &message.destination.path()[..] {
            Lottery::TOPIC => super::BridgeTransfer::on_message_received(message),
            BalanceTransfer::TOPIC => super::Nexis::on_transfer_message_received(message),
            KittyTransfer::TOPIC => super::KittyStorage::on_message_received(message),
            WorkerReportEvent::TOPIC => super::Nexis::on_worker_message_received(message),
            RegistryEvent::TOPIC => super::NexisRegistry::on_message_received(message),
            _ => Ok(()),
        };

        if result.is_err() {
            // TODO.kevin. What can we do here?
        }
    }
}
