use core::marker::PhantomData;

use super::{pallet_nexis, pallet_mq};
use nexis_types::messaging::{Message, Lottery, BindTopic};
use nexis_pallets::nexis_legacy::OnMessageReceived;

pub struct MessageRouteConfig<T>(PhantomData<T>);

impl<T> pallet_mq::QueueNotifyConfig for MessageRouteConfig<T> where
    T: pallet_nexis::Config,
{
    /// Handles an incoming message
    fn on_message_received(message: &Message) {

        let result = match &message.destination.path()[..] {
            Lottery::TOPIC => T::OnLotteryMessage::on_message_received(message),
            _ => Ok(()),
        };

        if result.is_err() {
            // TODO.kevin. What can we do here?
        }
    }
}
