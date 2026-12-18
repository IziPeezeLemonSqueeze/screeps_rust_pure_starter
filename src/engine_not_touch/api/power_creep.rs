//! `PowerCreep` actions: <https://docs.screeps.com/api/#PowerCreep>.
//! The first argument is the power creep, usually `ObjRef::power_creep(name)`.
//!
//! The methods a power creep shares with `Creep` (same JS name and arguments) are
//! re-exported here from `creep`.

use super::constants::{Power, PowerClass};
pub use super::creep::{
    cancel_order, drop, move_by_path, move_by_serialized_path, move_dir, move_to,
    move_toward_creep, notify_when_attacked, pickup, say, suicide, transfer, withdraw,
};
use crate::engine_not_touch::intent::{Intent, ObjRef};

/// `PowerCreep.create(name, className)`: create a new power creep in your account, unspawned.
/// Needs one free Power Level. <https://docs.screeps.com/api/#PowerCreep.create>
pub fn create(name: &str, class: PowerClass) -> Intent {
    Intent::new(
        ObjRef::path(&["PowerCreep"]),
        "create",
        vec![name.into(), class.into()],
    )
}

/// `powerCreep.delete([cancel])`: delete the power creep permanently. It must not be spawned.
/// `cancel: Some(true)` cancels a scheduled deletion. <https://docs.screeps.com/api/#PowerCreep.delete>
pub fn delete(power_creep: ObjRef, cancel: Option<bool>) -> Intent {
    Intent::new(power_creep, "delete", vec![cancel.into()])
}

/// `powerCreep.enableRoom(controller)`: enable powers in this room. The controller must be adjacent.
/// <https://docs.screeps.com/api/#PowerCreep.enableRoom>
pub fn enable_room(power_creep: ObjRef, controller: ObjRef) -> Intent {
    Intent::new(power_creep, "enableRoom", vec![controller.into()])
}

/// `powerCreep.rename(name)`: rename the power creep. It must not be spawned.
/// <https://docs.screeps.com/api/#PowerCreep.rename>
pub fn rename(power_creep: ObjRef, name: &str) -> Intent {
    Intent::new(power_creep, "rename", vec![name.into()])
}

/// `powerCreep.renew(target)`: restore time to live using an adjacent Power Spawn or Power Bank.
/// <https://docs.screeps.com/api/#PowerCreep.renew>
pub fn renew(power_creep: ObjRef, target: ObjRef) -> Intent {
    Intent::new(power_creep, "renew", vec![target.into()])
}

/// `powerCreep.spawn(powerSpawn)`: spawn this power creep in the given Power Spawn.
/// <https://docs.screeps.com/api/#PowerCreep.spawn>
pub fn spawn(power_creep: ObjRef, power_spawn: ObjRef) -> Intent {
    Intent::new(power_creep, "spawn", vec![power_spawn.into()])
}

/// `powerCreep.upgrade(power)`: add a power or raise its level. Needs one free Power Level.
/// <https://docs.screeps.com/api/#PowerCreep.upgrade>
pub fn upgrade(power_creep: ObjRef, power: Power) -> Intent {
    Intent::new(power_creep, "upgrade", vec![power.into()])
}

/// `powerCreep.usePower(power, [target])`: apply one of the creep's powers.
/// <https://docs.screeps.com/api/#PowerCreep.usePower>
pub fn use_power(power_creep: ObjRef, power: Power, target: Option<ObjRef>) -> Intent {
    Intent::new(power_creep, "usePower", vec![power.into(), target.into()])
}
