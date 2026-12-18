//! `Game` actions: <https://docs.screeps.com/api/#Game>.
//! They act on your account, not on an object: no target argument.

use crate::engine_not_touch::intent::{Intent, ObjRef};

/// `Game.notify(message, [groupInterval])`: send a message to your profile email.
/// `group_interval` (minutes) groups messages into one email. <https://docs.screeps.com/api/#Game.notify>
pub fn notify(message: &str, group_interval: Option<u32>) -> Intent {
    Intent::new(
        ObjRef::game(),
        "notify",
        vec![message.into(), group_interval.into()],
    )
}

/// `Game.cpu`: <https://docs.screeps.com/api/#Game.cpu>.
pub mod cpu {
    use crate::engine_not_touch::intent::{Arg, Intent, ObjRef};

    fn cpu() -> ObjRef {
        ObjRef::path(&["Game", "cpu"])
    }

    /// `Game.cpu.generatePixel()`: generate 1 pixel for 10000 CPU from your bucket.
    /// <https://docs.screeps.com/api/#Game.cpu.generatePixel>
    pub fn generate_pixel() -> Intent {
        Intent::new(cpu(), "generatePixel", vec![])
    }

    /// `Game.cpu.setShardLimits(limits)`: CPU limit per shard, e.g. `&[("shard0", 20), ("shard1", 10)]`.
    /// Once every 12 hours. <https://docs.screeps.com/api/#Game.cpu.setShardLimits>
    pub fn set_shard_limits(limits: &[(&str, u32)]) -> Intent {
        let limits = limits
            .iter()
            .map(|&(shard, cpu)| (shard.to_owned(), cpu.into()))
            .collect();
        Intent::new(cpu(), "setShardLimits", vec![Arg::Map(limits)])
    }

    /// `Game.cpu.unlock()`: unlock full CPU for 24 hours, using one CPU unlock.
    /// <https://docs.screeps.com/api/#Game.cpu.unlock>
    pub fn unlock() -> Intent {
        Intent::new(cpu(), "unlock", vec![])
    }
}

/// `Game.market`: <https://docs.screeps.com/api/#Game.market>.
pub mod market {
    use crate::{
        engine_not_touch::api::constants::{OrderType, ResourceType},
        engine_not_touch::intent::{Intent, ObjRef, Opts},
    };

    fn market() -> ObjRef {
        ObjRef::path(&["Game", "market"])
    }

    /// `Game.market.cancelOrder(orderId)`: cancel one of your orders.
    /// <https://docs.screeps.com/api/#Game.market.cancelOrder>
    pub fn cancel_order(order_id: &str) -> Intent {
        Intent::new(market(), "cancelOrder", vec![order_id.into()])
    }

    /// `Game.market.changeOrderPrice(orderId, newPrice)`: change the price of one of your orders.
    /// <https://docs.screeps.com/api/#Game.market.changeOrderPrice>
    pub fn change_order_price(order_id: &str, new_price: f64) -> Intent {
        Intent::new(
            market(),
            "changeOrderPrice",
            vec![order_id.into(), new_price.into()],
        )
    }

    /// `Game.market.createOrder({type, resourceType, price, totalAmount, roomName})`: create an order.
    /// `room_name` is the room of your terminal; not used for account-bound resources.
    /// <https://docs.screeps.com/api/#Game.market.createOrder>
    pub fn create_order(
        order_type: OrderType,
        resource: ResourceType,
        price: f64,
        total_amount: u32,
        room_name: Option<&str>,
    ) -> Intent {
        let mut params = Opts::new()
            .set("type", order_type)
            .set("resourceType", resource)
            .set("price", price)
            .set("totalAmount", total_amount);
        if let Some(room) = room_name {
            params = params.set("roomName", room);
        }
        Intent::new(market(), "createOrder", vec![params.into()])
    }

    /// `Game.market.deal(orderId, amount, [yourRoomName])`: trade using another player's order.
    /// At most 10 deals per tick (`ERR_FULL`). For room resources, the order's room must be
    /// connected to `your_room_name` this tick by the terminal network (`ERR_NO_PATH`).
    /// <https://docs.screeps.com/api/#Game.market.deal>
    pub fn deal(order_id: &str, amount: u32, your_room_name: Option<&str>) -> Intent {
        Intent::new(
            market(),
            "deal",
            vec![order_id.into(), amount.into(), your_room_name.into()],
        )
    }

    /// `Game.market.extendOrder(orderId, addAmount)`: add capacity to one of your orders.
    /// <https://docs.screeps.com/api/#Game.market.extendOrder>
    pub fn extend_order(order_id: &str, add_amount: u32) -> Intent {
        Intent::new(
            market(),
            "extendOrder",
            vec![order_id.into(), add_amount.into()],
        )
    }
}

/// `Game.shard`: <https://docs.screeps.com/api/#Game.shard>.
pub mod shard {
    use crate::engine_not_touch::intent::{Intent, ObjRef};

    /// `Game.shard.activateAccess()`: access the current restricted shard for 30 more days,
    /// using one access key. <https://docs.screeps.com/api/#Game.shard.activateAccess>
    pub fn activate_access() -> Intent {
        Intent::new(ObjRef::path(&["Game", "shard"]), "activateAccess", vec![])
    }
}
