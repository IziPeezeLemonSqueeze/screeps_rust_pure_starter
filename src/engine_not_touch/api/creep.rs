//! `Creep` actions: <https://docs.screeps.com/api/#Creep>.
//! The first argument is the creep: `Section::Creeps.at(i)`, `ObjRef::creep(name)`...

use super::{
    constants::{Direction, ResourceType},
    object, optional,
    visual::PolyOpt,
    JsOpt,
};
use crate::{
    engine_not_touch::intent::{Arg, Intent, ObjRef, Place},
    world::Pos,
};

/// `creep.attack(target)`: attack another creep, power creep, or structure in a short-ranged attack.
/// Requires the `ATTACK` body part. <https://docs.screeps.com/api/#Creep.attack>
pub fn attack(creep: ObjRef, target: ObjRef) -> Intent {
    Intent::new(creep, "attack", vec![target.into()])
}

/// `creep.attackController(target)`: decrease the controller's downgrade or reservation timer.
/// Requires the `CLAIM` body part. <https://docs.screeps.com/api/#Creep.attackController>
pub fn attack_controller(creep: ObjRef, controller: ObjRef) -> Intent {
    Intent::new(creep, "attackController", vec![controller.into()])
}

/// `creep.build(target)`: build a structure at the target construction site using carried energy.
/// Requires `WORK` and `CARRY` body parts. <https://docs.screeps.com/api/#Creep.build>
pub fn build(creep: ObjRef, construction_site: ObjRef) -> Intent {
    Intent::new(creep, "build", vec![construction_site.into()])
}

/// `creep.cancelOrder(methodName)`: cancel the order given during the current game tick.
/// <https://docs.screeps.com/api/#Creep.cancelOrder>
pub fn cancel_order(creep: ObjRef, method_name: &str) -> Intent {
    Intent::new(creep, "cancelOrder", vec![method_name.into()])
}

/// `creep.claimController(target)`: claim a neutral controller. Requires the `CLAIM` body part.
/// <https://docs.screeps.com/api/#Creep.claimController>
pub fn claim_controller(creep: ObjRef, controller: ObjRef) -> Intent {
    Intent::new(creep, "claimController", vec![controller.into()])
}

/// `creep.dismantle(target)`: dismantle a structure, returning 50% of the energy spent on its repair.
/// Requires the `WORK` body part. <https://docs.screeps.com/api/#Creep.dismantle>
pub fn dismantle(creep: ObjRef, structure: ObjRef) -> Intent {
    Intent::new(creep, "dismantle", vec![structure.into()])
}

/// `creep.drop(resourceType, [amount])`: drop this resource on the ground.
/// `amount: None` drops all of it. <https://docs.screeps.com/api/#Creep.drop>
pub fn drop(creep: ObjRef, resource: ResourceType, amount: Option<u32>) -> Intent {
    Intent::new(creep, "drop", vec![resource.into(), amount.into()])
}

/// `creep.generateSafeMode(target)`: add one safe mode activation to a room controller,
/// using 1000 ghodium. <https://docs.screeps.com/api/#Creep.generateSafeMode>
pub fn generate_safe_mode(creep: ObjRef, controller: ObjRef) -> Intent {
    Intent::new(creep, "generateSafeMode", vec![controller.into()])
}

/// `creep.harvest(target)`: harvest a source, mineral or deposit. Requires the `WORK` body part.
/// <https://docs.screeps.com/api/#Creep.harvest>
pub fn harvest(creep: ObjRef, target: ObjRef) -> Intent {
    Intent::new(creep, "harvest", vec![target.into()])
}

/// `creep.heal(target)`: heal self or another creep. Requires the `HEAL` body part.
/// <https://docs.screeps.com/api/#Creep.heal>
pub fn heal(creep: ObjRef, target: ObjRef) -> Intent {
    Intent::new(creep, "heal", vec![target.into()])
}

/// `creep.move(direction)`: move one square in the given direction.
/// (`move` is a Rust keyword.) <https://docs.screeps.com/api/#Creep.move>
pub fn move_dir(creep: ObjRef, direction: Direction) -> Intent {
    Intent::new(creep, "move", vec![direction.into()])
}

/// `creep.move(otherCreep)`: move toward a creep nearby, the one that `pull`s this creep.
/// <https://docs.screeps.com/api/#Creep.move>
pub fn move_toward_creep(creep: ObjRef, puller: ObjRef) -> Intent {
    Intent::new(creep, "move", vec![puller.into()])
}

/// `creep.moveByPath(path)` with the array form: positions, as `PathFinder.search` returns.
/// <https://docs.screeps.com/api/#Creep.moveByPath>
pub fn move_by_path(creep: ObjRef, path: &[Pos<'_>]) -> Intent {
    let path: Vec<Arg> = path.iter().map(|&p| p.into()).collect();
    Intent::new(creep, "moveByPath", vec![Arg::List(path)])
}

/// `creep.moveByPath(path)` with the serialized form (`Room.serializePath`).
/// <https://docs.screeps.com/api/#Creep.moveByPath>
pub fn move_by_serialized_path(creep: ObjRef, path: &str) -> Intent {
    Intent::new(creep, "moveByPath", vec![path.into()])
}

/// `creep.moveTo(target, [opts])`: find the path to `target` (a position or an object) and move.
/// `opts` is a list of `MoveToOpt`, for example `&[MoveToOpt::Range(1)]`; `&[]` for none.
/// <https://docs.screeps.com/api/#Creep.moveTo>
pub fn move_to(creep: ObjRef, target: impl Place, opts: &[MoveToOpt<'_>]) -> Intent {
    Intent::new(creep, "moveTo", vec![target.into(), optional(opts)])
}

/// One option of `move_to` (the `opts` of `moveTo`): each variant is a key of the official
/// docs, with the type of value it wants. `&[MoveToOpt::Range(1), MoveToOpt::ReusePath(10)]`
/// is `{ range: 1, reusePath: 10 }` in JS.
///
/// The first options are `moveTo`'s own, the others come from `Room.findPath`. Two of those are
/// left out: `costCallback` is a JS function, and with `serialize` the game's `moveTo` gets the
/// path as text and fails. <https://docs.screeps.com/api/#Creep.moveTo>
#[derive(Debug, Clone, PartialEq)]
pub enum MoveToOpt<'a> {
    /// `range`: stop at this distance from the target. 1 is next to it, 3 is within 3 tiles
    /// (for `upgrade_controller`, `build`...). Default 0: on the target itself.
    Range(u32),
    /// `reusePath`: for how many ticks to reuse the path found, before searching it again.
    /// The game keeps it in the creep's `Memory`. 0 searches every tick. Default 5.
    ReusePath(u32),
    /// `serializeMemory`: keep the reused path in `Memory` in the short text form. Default true.
    SerializeMemory(bool),
    /// `noPathFinding`: never search a path. Without a path to reuse, the result is
    /// `ERR_NOT_FOUND`. It saves CPU. Default false.
    NoPathFinding(bool),
    /// `visualizePathStyle`: draw the path in the room, with `RoomVisual.poly`.
    /// `vec![]` draws it in the game's default style: a dashed white line.
    VisualizePathStyle(Vec<PolyOpt<'a>>),
    /// `ignoreCreeps`: the search treats tiles with creeps as free. Default false.
    IgnoreCreeps(bool),
    /// `ignoreDestructibleStructures`: the search treats walls, ramparts, spawns, extensions...
    /// as free. Default false.
    IgnoreDestructibleStructures(bool),
    /// `ignoreRoads`: roads count as normal tiles. The search is faster. Default false.
    IgnoreRoads(bool),
    /// `maxOps`: the most steps of the search. 1 step costs about 0.001 CPU. Default 2000.
    MaxOps(u32),
    /// `heuristicWeight`: weight of the heuristic in the A* formula. Change it only if you know
    /// A*. Default 1.2.
    HeuristicWeight(f64),
    /// `maxRooms`: the most rooms to search. Default and maximum 16.
    MaxRooms(u32),
    /// `plainCost`: cost of walking on a plain tile. Default 1.
    PlainCost(u32),
    /// `swampCost`: cost of walking on a swamp tile. Default 5.
    SwampCost(u32),
}

impl JsOpt for MoveToOpt<'_> {
    fn entry(&self) -> (&'static str, Arg) {
        match self {
            MoveToOpt::Range(v) => ("range", (*v).into()),
            MoveToOpt::ReusePath(v) => ("reusePath", (*v).into()),
            MoveToOpt::SerializeMemory(v) => ("serializeMemory", (*v).into()),
            MoveToOpt::NoPathFinding(v) => ("noPathFinding", (*v).into()),
            MoveToOpt::VisualizePathStyle(style) => ("visualizePathStyle", object(style)),
            MoveToOpt::IgnoreCreeps(v) => ("ignoreCreeps", (*v).into()),
            MoveToOpt::IgnoreDestructibleStructures(v) => {
                ("ignoreDestructibleStructures", (*v).into())
            }
            MoveToOpt::IgnoreRoads(v) => ("ignoreRoads", (*v).into()),
            MoveToOpt::MaxOps(v) => ("maxOps", (*v).into()),
            MoveToOpt::HeuristicWeight(v) => ("heuristicWeight", (*v).into()),
            MoveToOpt::MaxRooms(v) => ("maxRooms", (*v).into()),
            MoveToOpt::PlainCost(v) => ("plainCost", (*v).into()),
            MoveToOpt::SwampCost(v) => ("swampCost", (*v).into()),
        }
    }
}

/// `creep.notifyWhenAttacked(enabled)`: toggle the email notification when the creep is attacked.
/// <https://docs.screeps.com/api/#Creep.notifyWhenAttacked>
pub fn notify_when_attacked(creep: ObjRef, enabled: bool) -> Intent {
    Intent::new(creep, "notifyWhenAttacked", vec![enabled.into()])
}

/// `creep.pickup(target)`: pick up a dropped resource. Requires the `CARRY` body part.
/// <https://docs.screeps.com/api/#Creep.pickup>
pub fn pickup(creep: ObjRef, resource: ObjRef) -> Intent {
    Intent::new(creep, "pickup", vec![resource.into()])
}

/// `creep.pull(target)`: help another creep follow this one. Requires the `MOVE` body part.
/// The target must call `move_toward_creep` on this creep. <https://docs.screeps.com/api/#Creep.pull>
pub fn pull(creep: ObjRef, target: ObjRef) -> Intent {
    Intent::new(creep, "pull", vec![target.into()])
}

/// `creep.rangedAttack(target)`: ranged attack against a creep or structure.
/// Requires the `RANGED_ATTACK` body part. <https://docs.screeps.com/api/#Creep.rangedAttack>
pub fn ranged_attack(creep: ObjRef, target: ObjRef) -> Intent {
    Intent::new(creep, "rangedAttack", vec![target.into()])
}

/// `creep.rangedHeal(target)`: heal another creep at a distance. Requires the `HEAL` body part.
/// <https://docs.screeps.com/api/#Creep.rangedHeal>
pub fn ranged_heal(creep: ObjRef, target: ObjRef) -> Intent {
    Intent::new(creep, "rangedHeal", vec![target.into()])
}

/// `creep.rangedMassAttack()`: attack all hostile creeps and structures within 3 squares.
/// Requires the `RANGED_ATTACK` body part. <https://docs.screeps.com/api/#Creep.rangedMassAttack>
pub fn ranged_mass_attack(creep: ObjRef) -> Intent {
    Intent::new(creep, "rangedMassAttack", vec![])
}

/// `creep.repair(target)`: repair a structure using carried energy.
/// Requires `WORK` and `CARRY` body parts. <https://docs.screeps.com/api/#Creep.repair>
pub fn repair(creep: ObjRef, structure: ObjRef) -> Intent {
    Intent::new(creep, "repair", vec![structure.into()])
}

/// `creep.reserveController(target)`: block a neutral controller from claiming by other players.
/// Requires the `CLAIM` body part. <https://docs.screeps.com/api/#Creep.reserveController>
pub fn reserve_controller(creep: ObjRef, controller: ObjRef) -> Intent {
    Intent::new(creep, "reserveController", vec![controller.into()])
}

/// `creep.say(message, [public])`: show a speech balloon (max 10 characters) for one tick.
/// <https://docs.screeps.com/api/#Creep.say>
pub fn say(creep: ObjRef, message: &str, public: Option<bool>) -> Intent {
    Intent::new(creep, "say", vec![message.into(), public.into()])
}

/// `creep.signController(target, text)`: sign a controller with a text visible to all players.
/// <https://docs.screeps.com/api/#Creep.signController>
pub fn sign_controller(creep: ObjRef, controller: ObjRef, text: &str) -> Intent {
    Intent::new(
        creep,
        "signController",
        vec![controller.into(), text.into()],
    )
}

/// `creep.suicide()`: kill the creep immediately. <https://docs.screeps.com/api/#Creep.suicide>
pub fn suicide(creep: ObjRef) -> Intent {
    Intent::new(creep, "suicide", vec![])
}

/// `creep.transfer(target, resourceType, [amount])`: transfer a resource to an adjacent object.
/// `amount: None` transfers as much as possible. <https://docs.screeps.com/api/#Creep.transfer>
pub fn transfer(
    creep: ObjRef,
    target: ObjRef,
    resource: ResourceType,
    amount: Option<u32>,
) -> Intent {
    Intent::new(
        creep,
        "transfer",
        vec![target.into(), resource.into(), amount.into()],
    )
}

/// `creep.upgradeController(target)`: upgrade your controller using carried energy.
/// Requires `WORK` and `CARRY` body parts. <https://docs.screeps.com/api/#Creep.upgradeController>
pub fn upgrade_controller(creep: ObjRef, controller: ObjRef) -> Intent {
    Intent::new(creep, "upgradeController", vec![controller.into()])
}

/// `creep.withdraw(target, resourceType, [amount])`: take a resource from an adjacent structure,
/// tombstone or ruin. `amount: None` takes as much as possible. <https://docs.screeps.com/api/#Creep.withdraw>
pub fn withdraw(
    creep: ObjRef,
    target: ObjRef,
    resource: ResourceType,
    amount: Option<u32>,
) -> Intent {
    Intent::new(
        creep,
        "withdraw",
        vec![target.into(), resource.into(), amount.into()],
    )
}
