//! The game as Rust sees it during one tick: what JS put in the snapshot.
//! Nothing here outlives the tick: strings borrow the snapshot's string table.
//!
//! Every section and field of the game is already listed. A field written as a
//! comment (`// pub fatigue: u32,`) is not sent, and a section that is off in
//! js_src/protocol.js stays empty: docs/examples/eng/05-new-section.md shows how
//! to turn them on.

mod lists;

pub use lists::*;

use crate::intent::ObjRef;

/// A position, like the game's `RoomPosition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Pos<'a> {
    pub x: u32,
    pub y: u32,
    pub room: &'a str,
}

impl<'a> Pos<'a> {
    pub const fn new(x: u32, y: u32, room: &'a str) -> Self {
        Self { x, y, room }
    }

    /// Like `RoomPosition.getRangeTo`: Chebyshev distance in the same room,
    /// `u32::MAX` across rooms (the game returns `Infinity`).
    pub fn range_to(&self, other: &Pos<'_>) -> u32 {
        if self.room != other.room {
            return u32::MAX;
        }
        self.x.abs_diff(other.x).max(self.y.abs_diff(other.y))
    }

    /// Like `RoomPosition.inRangeTo`.
    pub fn in_range_to(&self, other: &Pos<'_>, range: u32) -> bool {
        self.range_to(other) <= range
    }

    /// Like `RoomPosition.isNearTo`.
    pub fn is_near_to(&self, other: &Pos<'_>) -> bool {
        self.in_range_to(other, 1)
    }
}

// One struct per kind of object. The fields in comments are not sent: to get one,
// uncomment its two lines here (description and field), its line in `Decode`
// (src/protocol.rs) and its line in `write` (js_src/protocol.js).
// Numbers the game does not give (no reservation, say) are 0, strings are "".

/// One of your creeps (`Game.creeps`), spawning ones included.
#[derive(Debug, Clone, Default)]
pub struct Creep<'a> {
    pub name: &'a str,
    pub pos: Pos<'a>,
    /// Energy it carries.
    pub energy_used: u32,
    /// Room for more energy.
    pub energy_free: u32,
    /// Still being built by a spawn: it exists but cannot act.
    pub spawning: bool,
    // /// Its id, for `ObjRef::id`.
    // pub id: &'a str,
    // /// The body parts, with hits and boosts: see `Body`.
    // pub body: Body<'a>,
    // /// It can move only at 0.
    // pub fatigue: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// What it said last tick with `say`, "" if nothing.
    // pub saying: &'a str,
    // /// What it holds, every resource: see `Store`.
    // pub store: Store<'a>,
    // /// How much it holds in total.
    // pub store_capacity: u32,
    // /// Ticks before it dies, 0 while spawning.
    // pub ticks_to_live: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your spawns (`Game.spawns`).
#[derive(Debug, Clone, Default)]
pub struct Spawn<'a> {
    pub name: &'a str,
    pub pos: Pos<'a>,
    /// `room.energyAvailable` of the spawn's room.
    pub energy_available: u32,
    /// `room.energyCapacityAvailable` of the spawn's room.
    pub energy_capacity: u32,
    /// It is spawning a creep.
    pub spawning: bool,
    // /// Its id, for `ObjRef::id`.
    // pub id: &'a str,
    // /// Energy in this spawn only.
    // pub store_energy: u32,
    // /// The most energy this spawn holds.
    // pub store_energy_capacity: u32,
    // /// The creep being spawned, "" if none.
    // pub spawning_name: &'a str,
    // /// Ticks needed in total, 0 if none.
    // pub spawning_need_time: u32,
    // /// Ticks still to go, 0 if none.
    // pub spawning_remaining_time: u32,
    // /// Where the new creep may step: see `Directions`.
    // pub spawning_directions: Directions<'a>,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A source in a visible room.
#[derive(Debug, Clone, Default)]
pub struct Source<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Energy left.
    // pub energy: u32,
    // /// Energy after it refills.
    // pub energy_capacity: u32,
    // /// Ticks before it refills.
    // pub ticks_to_regeneration: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A room controller: yours in `controllers`, the others in `other_controllers`.
#[derive(Debug, Clone, Default)]
pub struct Controller<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// The room level, 0 to 8.
    // pub level: u32,
    // /// Upgrade progress toward the next level.
    // pub progress: u32,
    // /// Progress needed for the next level, 0 at level 8.
    // pub progress_total: u32,
    // /// Ticks before it loses a level.
    // pub ticks_to_downgrade: u32,
    // /// Ticks before it can be upgraded again, 0 if it can.
    // pub upgrade_blocked: u32,
    // /// Ticks of safe mode left, 0 if off.
    // pub safe_mode: u32,
    // /// Safe mode activations available.
    // pub safe_mode_available: u32,
    // /// Ticks before safe mode can be activated, 0 if it can.
    // pub safe_mode_cooldown: u32,
    // /// Power creeps can use powers in this room.
    // pub is_power_enabled: bool,
    // /// Who reserved it, "" if nobody.
    // pub reservation_username: &'a str,
    // /// Ticks of reservation left.
    // pub reservation_ticks_to_end: u32,
    // /// Who signed it, "" if nobody.
    // pub sign_username: &'a str,
    // /// The text of the sign.
    // pub sign_text: &'a str,
    // /// The game tick of the sign.
    // pub sign_time: u32,
    // /// The real date of the sign, in seconds since 1970.
    // pub sign_datetime: u32,
    // /// It is yours.
    // pub my: bool,
    // /// The player who owns it, "" if none.
    // pub owner: &'a str,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your towers.
#[derive(Debug, Clone, Default)]
pub struct Tower<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    /// Energy inside.
    pub energy: u32,
    // /// The most energy it holds.
    // pub energy_capacity: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A hostile creep in a visible room.
#[derive(Debug, Clone, Default)]
pub struct Hostile<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    /// Hit points.
    pub hits: u32,
    // /// Its name.
    // pub name: &'a str,
    // /// The player who owns it, "" if none.
    // pub owner: &'a str,
    // /// The body parts, with hits and boosts: see `Body`.
    // pub body: Body<'a>,
    // /// It can move only at 0.
    // pub fatigue: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Still being spawned.
    // pub spawning: bool,
    // /// What it said last tick with `say`, "" if nothing.
    // pub saying: &'a str,
    // /// What it holds, every resource: see `Store`.
    // pub store: Store<'a>,
    // /// How much it holds in total.
    // pub store_capacity: u32,
    // /// Ticks before it dies, 0 while spawning.
    // pub ticks_to_live: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your extensions.
#[derive(Debug, Clone, Default)]
pub struct Extension<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Energy inside.
    // pub energy: u32,
    // /// The most energy it holds.
    // pub energy_capacity: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your storages.
#[derive(Debug, Clone, Default)]
pub struct Storage<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// What it holds, every resource: see `Store`.
    // pub store: Store<'a>,
    // /// How much it holds in total.
    // pub store_capacity: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your links.
#[derive(Debug, Clone, Default)]
pub struct Link<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Energy inside.
    // pub energy: u32,
    // /// The most energy it holds.
    // pub energy_capacity: u32,
    // /// Ticks before it can send again.
    // pub cooldown: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your labs.
#[derive(Debug, Clone, Default)]
pub struct Lab<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Energy inside.
    // pub energy: u32,
    // /// The most energy it holds.
    // pub energy_capacity: u32,
    // /// The mineral or compound inside, "" if none.
    // pub mineral_type: &'a str,
    // /// How much of it.
    // pub mineral_amount: u32,
    // /// The most mineral it holds.
    // pub mineral_capacity: u32,
    // /// Ticks before it can react again.
    // pub cooldown: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your terminals.
#[derive(Debug, Clone, Default)]
pub struct Terminal<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// What it holds, every resource: see `Store`.
    // pub store: Store<'a>,
    // /// How much it holds in total.
    // pub store_capacity: u32,
    // /// Ticks before it can send or deal again.
    // pub cooldown: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your factories.
#[derive(Debug, Clone, Default)]
pub struct Factory<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// What it holds, every resource: see `Store`.
    // pub store: Store<'a>,
    // /// How much it holds in total.
    // pub store_capacity: u32,
    // /// Ticks before it can produce again.
    // pub cooldown: u32,
    // /// Its level, 0 if none.
    // pub level: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your extractors.
#[derive(Debug, Clone, Default)]
pub struct Extractor<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Ticks before it can be used again.
    // pub cooldown: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your observers.
#[derive(Debug, Clone, Default)]
pub struct Observer<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your power spawns.
#[derive(Debug, Clone, Default)]
pub struct PowerSpawn<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Energy inside.
    // pub energy: u32,
    // /// The most energy it holds.
    // pub energy_capacity: u32,
    // /// Power inside.
    // pub power: u32,
    // /// The most power it holds.
    // pub power_capacity: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your nukers.
#[derive(Debug, Clone, Default)]
pub struct Nuker<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Energy inside.
    // pub energy: u32,
    // /// The most energy it holds.
    // pub energy_capacity: u32,
    // /// Ghodium inside.
    // pub ghodium: u32,
    // /// The most ghodium it holds.
    // pub ghodium_capacity: u32,
    // /// Ticks before it can launch.
    // pub cooldown: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your ramparts.
#[derive(Debug, Clone, Default)]
pub struct Rampart<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Other players' creeps can pass.
    // pub is_public: bool,
    // /// Ticks before it loses hits.
    // pub ticks_to_decay: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A container in a visible room.
#[derive(Debug, Clone, Default)]
pub struct Container<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// What it holds, every resource: see `Store`.
    // pub store: Store<'a>,
    // /// How much it holds in total.
    // pub store_capacity: u32,
    // /// Ticks before it loses hits.
    // pub ticks_to_decay: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A road in a visible room.
#[derive(Debug, Clone, Default)]
pub struct Road<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Ticks before it loses hits.
    // pub ticks_to_decay: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A constructed wall in a visible room. The walls of novice and respawn areas have 0 hits.
#[derive(Debug, Clone, Default)]
pub struct Wall<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A terminal node in a visible room: it connects terminals of distant rooms.
#[derive(Debug, Clone, Default)]
pub struct TerminalNode<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A portal in a visible room.
#[derive(Debug, Clone, Default)]
pub struct Portal<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Where it leads: x (0 to another shard).
    // pub destination_x: u32,
    // /// Where it leads: y (0 to another shard).
    // pub destination_y: u32,
    // /// Where it leads: room.
    // pub destination_room: &'a str,
    // /// Where it leads: shard, "" if this one.
    // pub destination_shard: &'a str,
    // /// Ticks before it disappears, u32::MAX if never.
    // pub ticks_to_decay: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A source keeper lair in a visible room.
#[derive(Debug, Clone, Default)]
pub struct KeeperLair<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Ticks before a new keeper spawns, 0 if not counting.
    // pub ticks_to_spawn: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A power bank in a visible room.
#[derive(Debug, Clone, Default)]
pub struct PowerBank<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Power inside.
    // pub power: u32,
    // /// Ticks before it disappears.
    // pub ticks_to_decay: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// An invader core in a visible room.
#[derive(Debug, Clone, Default)]
pub struct InvaderCore<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// Its level.
    // pub level: u32,
    // /// Ticks before it deploys, 0 if deployed.
    // pub ticks_to_deploy: u32,
    // /// It is spawning a creep.
    // pub spawning: bool,
    // /// The creep being spawned, "" if none.
    // pub spawning_name: &'a str,
    // /// Ticks needed in total, 0 if none.
    // pub spawning_need_time: u32,
    // /// Ticks still to go, 0 if none.
    // pub spawning_remaining_time: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A structure owned by someone else, of any type, in a visible room.
#[derive(Debug, Clone, Default)]
pub struct HostileStructure<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    /// Its type: compare with `StructureType::Tower.value()`.
    pub structure_type: &'a str,
    // /// The player who owns it, "" if none.
    // pub owner: &'a str,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A mineral deposit in a visible room.
#[derive(Debug, Clone, Default)]
pub struct Mineral<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// The mineral: compare with `ResourceType::Hydrogen.value()`.
    // pub mineral_type: &'a str,
    // /// How much is left.
    // pub mineral_amount: u32,
    // /// The density, 1 to 4.
    // pub density: u32,
    // /// Ticks before it refills, 0 if not empty.
    // pub ticks_to_regeneration: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A deposit (commodities) in a visible room.
#[derive(Debug, Clone, Default)]
pub struct Deposit<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// The resource: compare with `ResourceType::Mist.value()`.
    // pub deposit_type: &'a str,
    // /// Ticks before it can be harvested again.
    // pub cooldown: u32,
    // /// The cooldown after the last harvest.
    // pub last_cooldown: u32,
    // /// Ticks before it disappears.
    // pub ticks_to_decay: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A resource on the ground in a visible room.
#[derive(Debug, Clone, Default)]
pub struct DroppedResource<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// The resource: compare with `ResourceType::Energy.value()`.
    // pub resource_type: &'a str,
    // /// How much.
    // pub amount: u32,
}

/// A tombstone: what is left of a dead creep, in a visible room.
#[derive(Debug, Clone, Default)]
pub struct Tombstone<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// The id of the dead creep.
    // pub creep_id: &'a str,
    // /// The name of the dead creep.
    // pub creep_name: &'a str,
    // /// The owner of the dead creep.
    // pub creep_owner: &'a str,
    // /// The tick it died.
    // pub death_time: u32,
    // /// What it holds: see `Store`.
    // pub store: Store<'a>,
    // /// Ticks before it disappears.
    // pub ticks_to_decay: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A ruin: what is left of a destroyed structure, in a visible room.
#[derive(Debug, Clone, Default)]
pub struct Ruin<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// The id of the destroyed structure.
    // pub structure_id: &'a str,
    // /// Its type.
    // pub structure_type: &'a str,
    // /// Its owner, "" if none.
    // pub structure_owner: &'a str,
    // /// The tick it was destroyed.
    // pub destroy_time: u32,
    // /// What it holds: see `Store`.
    // pub store: Store<'a>,
    // /// Ticks before it disappears.
    // pub ticks_to_decay: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A construction site: yours in `construction_sites`, the others in `hostile_construction_sites`.
#[derive(Debug, Clone, Default)]
pub struct ConstructionSite<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// What it builds: compare with `StructureType::Road.value()`.
    // pub structure_type: &'a str,
    // /// Work done.
    // pub progress: u32,
    // /// Work needed in total.
    // pub progress_total: u32,
    // /// It is yours.
    // pub my: bool,
    // /// The player who owns it, "" if none.
    // pub owner: &'a str,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// One of your flags (`Game.flags`).
#[derive(Debug, Clone, Default)]
pub struct Flag<'a> {
    pub name: &'a str,
    pub pos: Pos<'a>,
    // /// Its color: compare with `Color::Red.value()`.
    // pub color: u32,
    // /// Its second color.
    // pub secondary_color: u32,
}

/// A nuke on its way, in a visible room.
#[derive(Debug, Clone, Default)]
pub struct Nuke<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    // /// The room it was launched from.
    // pub launch_room_name: &'a str,
    // /// Ticks before it lands.
    // pub time_to_land: u32,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A power creep: yours in `power_creeps` (`pos.room` is "" if it is not spawned),
/// the others in `hostile_power_creeps`.
#[derive(Debug, Clone, Default)]
pub struct PowerCreep<'a> {
    pub name: &'a str,
    pub pos: Pos<'a>,
    // /// Its id, for `ObjRef::id`.
    // pub id: &'a str,
    // /// The class: compare with `PowerClass::Operator.value()`.
    // pub class_name: &'a str,
    // /// Its level.
    // pub level: u32,
    // /// Hit points.
    // pub hits: u32,
    // /// The most hit points.
    // pub hits_max: u32,
    // /// What it carries: see `Store`.
    // pub store: Store<'a>,
    // /// How much it carries in total.
    // pub store_capacity: u32,
    // /// Its powers, with level and cooldown: see `Powers`.
    // pub powers: Powers<'a>,
    // /// What it said last tick with `say`, "" if nothing.
    // pub saying: &'a str,
    // /// The shard where it is, "" if not spawned.
    // pub shard: &'a str,
    // /// Ticks before it must renew, 0 if not spawned.
    // pub ticks_to_live: u32,
    // /// When it will be deleted, in seconds since 1970, 0 if not.
    // pub delete_time: u32,
    // /// When it can spawn again, in seconds since 1970, 0 if now.
    // pub spawn_cooldown_time: u32,
    // /// It is yours.
    // pub my: bool,
    // /// The player who owns it, "" if none.
    // pub owner: &'a str,
    // /// Effects on it, such as powers: see `Effects`.
    // pub effects: Effects<'a>,
}

/// A visible room (`Game.rooms`).
#[derive(Debug, Clone, Default)]
pub struct Room<'a> {
    pub name: &'a str,
    // /// Energy in its spawns and extensions.
    // pub energy_available: u32,
    // /// The most energy they hold.
    // pub energy_capacity_available: u32,
    // /// You own its controller.
    // pub my: bool,
}

/// `Game.cpu`, read by JS just before Rust runs (1 CPU = 1 ms).
/// A value the game gives as `Infinity`, or does not give, is `u32::MAX`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cpu {
    /// `Game.cpu.limit`: the CPU per tick of your account.
    pub limit: u32,
    /// `Game.cpu.tickLimit`: the most CPU this tick can use, bucket included.
    pub tick_limit: u32,
    /// `Game.cpu.bucket`: unused CPU saved from earlier ticks.
    pub bucket: u32,
    /// `Game.cpu.getUsed()`, in ms: what this tick had used before Rust started
    /// (JS loading the bot and reading the game).
    pub used: f64,
}

/// The snapshot: one vector per section. Indexes into these vectors are what
/// `Section::at` turns into intent targets.
#[derive(Debug, Default)]
pub struct World<'a> {
    /// `Game.time`.
    pub time: u32,
    pub cpu: Cpu,
    /// Your creeps (`Game.creeps`), spawning ones included.
    pub creeps: Vec<Creep<'a>>,
    /// Your spawns (`Game.spawns`).
    pub spawns: Vec<Spawn<'a>>,
    /// The sources of the visible rooms.
    pub sources: Vec<Source<'a>>,
    /// The controllers of the visible rooms that you own.
    pub controllers: Vec<Controller<'a>>,
    /// Your towers.
    pub towers: Vec<Tower<'a>>,
    /// The hostile creeps of the visible rooms.
    pub hostiles: Vec<Hostile<'a>>,
    /// Your extensions.
    /// Off: empty until "extensions" is enabled in js_src/protocol.js.
    pub extensions: Vec<Extension<'a>>,
    /// Your storages.
    /// Off: empty until "storages" is enabled in js_src/protocol.js.
    pub storages: Vec<Storage<'a>>,
    /// Your links.
    /// Off: empty until "links" is enabled in js_src/protocol.js.
    pub links: Vec<Link<'a>>,
    /// Your labs.
    /// Off: empty until "labs" is enabled in js_src/protocol.js.
    pub labs: Vec<Lab<'a>>,
    /// Your terminals.
    /// Off: empty until "terminals" is enabled in js_src/protocol.js.
    pub terminals: Vec<Terminal<'a>>,
    /// Your factories.
    /// Off: empty until "factories" is enabled in js_src/protocol.js.
    pub factories: Vec<Factory<'a>>,
    /// Your extractors.
    /// Off: empty until "extractors" is enabled in js_src/protocol.js.
    pub extractors: Vec<Extractor<'a>>,
    /// Your observers.
    /// Off: empty until "observers" is enabled in js_src/protocol.js.
    pub observers: Vec<Observer<'a>>,
    /// Your power spawns.
    /// Off: empty until "power_spawns" is enabled in js_src/protocol.js.
    pub power_spawns: Vec<PowerSpawn<'a>>,
    /// Your nukers.
    /// Off: empty until "nukers" is enabled in js_src/protocol.js.
    pub nukers: Vec<Nuker<'a>>,
    /// Your ramparts.
    /// Off: empty until "ramparts" is enabled in js_src/protocol.js.
    pub ramparts: Vec<Rampart<'a>>,
    /// The containers of the visible rooms.
    /// Off: empty until "containers" is enabled in js_src/protocol.js.
    pub containers: Vec<Container<'a>>,
    /// The roads of the visible rooms.
    /// Off: empty until "roads" is enabled in js_src/protocol.js.
    pub roads: Vec<Road<'a>>,
    /// The walls of the visible rooms.
    /// Off: empty until "walls" is enabled in js_src/protocol.js.
    pub walls: Vec<Wall<'a>>,
    /// The terminal nodes of the visible rooms.
    /// Off: empty until "terminal_nodes" is enabled in js_src/protocol.js.
    pub terminal_nodes: Vec<TerminalNode<'a>>,
    /// The portals of the visible rooms.
    /// Off: empty until "portals" is enabled in js_src/protocol.js.
    pub portals: Vec<Portal<'a>>,
    /// The keeper lairs of the visible rooms.
    /// Off: empty until "keeper_lairs" is enabled in js_src/protocol.js.
    pub keeper_lairs: Vec<KeeperLair<'a>>,
    /// The power banks of the visible rooms.
    /// Off: empty until "power_banks" is enabled in js_src/protocol.js.
    pub power_banks: Vec<PowerBank<'a>>,
    /// The invader cores of the visible rooms.
    /// Off: empty until "invader_cores" is enabled in js_src/protocol.js.
    pub invader_cores: Vec<InvaderCore<'a>>,
    /// The structures of other players and of the game's NPCs, in the visible rooms.
    /// Off: empty until "hostile_structures" is enabled in js_src/protocol.js.
    pub hostile_structures: Vec<HostileStructure<'a>>,
    /// The controllers of the visible rooms that you do not own.
    /// Off: empty until "other_controllers" is enabled in js_src/protocol.js.
    pub other_controllers: Vec<Controller<'a>>,
    /// The minerals of the visible rooms.
    /// Off: empty until "minerals" is enabled in js_src/protocol.js.
    pub minerals: Vec<Mineral<'a>>,
    /// The deposits of the visible rooms.
    /// Off: empty until "deposits" is enabled in js_src/protocol.js.
    pub deposits: Vec<Deposit<'a>>,
    /// The resources on the ground in the visible rooms.
    /// Off: empty until "dropped_resources" is enabled in js_src/protocol.js.
    pub dropped_resources: Vec<DroppedResource<'a>>,
    /// The tombstones of the visible rooms.
    /// Off: empty until "tombstones" is enabled in js_src/protocol.js.
    pub tombstones: Vec<Tombstone<'a>>,
    /// The ruins of the visible rooms.
    /// Off: empty until "ruins" is enabled in js_src/protocol.js.
    pub ruins: Vec<Ruin<'a>>,
    /// Your construction sites (`Game.constructionSites`), in all rooms.
    /// Off: empty until "construction_sites" is enabled in js_src/protocol.js.
    pub construction_sites: Vec<ConstructionSite<'a>>,
    /// The construction sites of other players in the visible rooms.
    /// Off: empty until "hostile_construction_sites" is enabled in js_src/protocol.js.
    pub hostile_construction_sites: Vec<ConstructionSite<'a>>,
    /// Your flags (`Game.flags`), in all rooms.
    /// Off: empty until "flags" is enabled in js_src/protocol.js.
    pub flags: Vec<Flag<'a>>,
    /// The nukes landing in the visible rooms.
    /// Off: empty until "nukes" is enabled in js_src/protocol.js.
    pub nukes: Vec<Nuke<'a>>,
    /// Your power creeps (`Game.powerCreeps`), spawned or not.
    /// Off: empty until "power_creeps" is enabled in js_src/protocol.js.
    pub power_creeps: Vec<PowerCreep<'a>>,
    /// The power creeps of other players in the visible rooms.
    /// Off: empty until "hostile_power_creeps" is enabled in js_src/protocol.js.
    pub hostile_power_creeps: Vec<PowerCreep<'a>>,
    /// The visible rooms (`Game.rooms`).
    /// Off: empty until "rooms" is enabled in js_src/protocol.js.
    pub rooms: Vec<Room<'a>>,
}

/// The snapshot sections, in snapshot order: one per `World` vector.
///
/// The order and the keys MUST match `SECTIONS` in js_src/protocol.js.
/// The snapshot carries every key, and `protocol::decode` checks them each tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Section {
    Creeps,
    Spawns,
    Sources,
    Controllers,
    Towers,
    Hostiles,
    Extensions,
    Storages,
    Links,
    Labs,
    Terminals,
    Factories,
    Extractors,
    Observers,
    PowerSpawns,
    Nukers,
    Ramparts,
    Containers,
    Roads,
    Walls,
    TerminalNodes,
    Portals,
    KeeperLairs,
    PowerBanks,
    InvaderCores,
    HostileStructures,
    OtherControllers,
    Minerals,
    Deposits,
    DroppedResources,
    Tombstones,
    Ruins,
    ConstructionSites,
    HostileConstructionSites,
    Flags,
    Nukes,
    PowerCreeps,
    HostilePowerCreeps,
    Rooms,
}

impl Section {
    /// Every section, in snapshot order.
    pub const ALL: &[Section] = &[
        Section::Creeps,
        Section::Spawns,
        Section::Sources,
        Section::Controllers,
        Section::Towers,
        Section::Hostiles,
        Section::Extensions,
        Section::Storages,
        Section::Links,
        Section::Labs,
        Section::Terminals,
        Section::Factories,
        Section::Extractors,
        Section::Observers,
        Section::PowerSpawns,
        Section::Nukers,
        Section::Ramparts,
        Section::Containers,
        Section::Roads,
        Section::Walls,
        Section::TerminalNodes,
        Section::Portals,
        Section::KeeperLairs,
        Section::PowerBanks,
        Section::InvaderCores,
        Section::HostileStructures,
        Section::OtherControllers,
        Section::Minerals,
        Section::Deposits,
        Section::DroppedResources,
        Section::Tombstones,
        Section::Ruins,
        Section::ConstructionSites,
        Section::HostileConstructionSites,
        Section::Flags,
        Section::Nukes,
        Section::PowerCreeps,
        Section::HostilePowerCreeps,
        Section::Rooms,
    ];

    /// The section's `key` in js_src/protocol.js.
    pub const fn key(self) -> &'static str {
        match self {
            Section::Creeps => "creeps",
            Section::Spawns => "spawns",
            Section::Sources => "sources",
            Section::Controllers => "controllers",
            Section::Towers => "towers",
            Section::Hostiles => "hostiles",
            Section::Extensions => "extensions",
            Section::Storages => "storages",
            Section::Links => "links",
            Section::Labs => "labs",
            Section::Terminals => "terminals",
            Section::Factories => "factories",
            Section::Extractors => "extractors",
            Section::Observers => "observers",
            Section::PowerSpawns => "power_spawns",
            Section::Nukers => "nukers",
            Section::Ramparts => "ramparts",
            Section::Containers => "containers",
            Section::Roads => "roads",
            Section::Walls => "walls",
            Section::TerminalNodes => "terminal_nodes",
            Section::Portals => "portals",
            Section::KeeperLairs => "keeper_lairs",
            Section::PowerBanks => "power_banks",
            Section::InvaderCores => "invader_cores",
            Section::HostileStructures => "hostile_structures",
            Section::OtherControllers => "other_controllers",
            Section::Minerals => "minerals",
            Section::Deposits => "deposits",
            Section::DroppedResources => "dropped_resources",
            Section::Tombstones => "tombstones",
            Section::Ruins => "ruins",
            Section::ConstructionSites => "construction_sites",
            Section::HostileConstructionSites => "hostile_construction_sites",
            Section::Flags => "flags",
            Section::Nukes => "nukes",
            Section::PowerCreeps => "power_creeps",
            Section::HostilePowerCreeps => "hostile_power_creeps",
            Section::Rooms => "rooms",
        }
    }

    /// The object `World.<section>[index]`, as an intent target or argument.
    /// Valid only during this tick.
    pub fn at(self, index: usize) -> ObjRef {
        ObjRef::Snap {
            section: self,
            index: index as u32,
        }
    }
}

/// Anything with a position. Lets helpers such as `closest` work on every section.
pub trait HasPos<'a> {
    fn pos(&self) -> Pos<'a>;
}

macro_rules! impl_has_pos {
    ($($t:ident),* $(,)?) => {
        $(impl<'a> HasPos<'a> for $t<'a> {
            fn pos(&self) -> Pos<'a> {
                self.pos
            }
        })*
    };
}
impl_has_pos!(
    Creep,
    Spawn,
    Source,
    Controller,
    Tower,
    Hostile,
    Extension,
    Storage,
    Link,
    Lab,
    Terminal,
    Factory,
    Extractor,
    Observer,
    PowerSpawn,
    Nuker,
    Rampart,
    Container,
    Road,
    Wall,
    TerminalNode,
    Portal,
    KeeperLair,
    PowerBank,
    InvaderCore,
    HostileStructure,
    Mineral,
    Deposit,
    DroppedResource,
    Tombstone,
    Ruin,
    ConstructionSite,
    Flag,
    Nuke,
    PowerCreep,
);

/// Index of the item closest to `from`, among those in the same room.
pub fn closest<'a, T: HasPos<'a>>(from: Pos<'_>, items: &[T]) -> Option<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, t)| t.pos().room == from.room)
        .min_by_key(|(_, t)| from.range_to(&t.pos()))
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_is_infinite_across_rooms() {
        let a = Pos::new(10, 10, "W1N1");
        assert_eq!(a.range_to(&Pos::new(13, 11, "W1N1")), 3);
        assert_eq!(a.range_to(&Pos::new(10, 10, "W2N1")), u32::MAX);
        assert!(a.is_near_to(&Pos::new(11, 11, "W1N1")));
        assert!(!a.is_near_to(&Pos::new(11, 11, "W2N1")));
    }

    #[test]
    fn closest_ignores_other_rooms() {
        let src = |x, room| Source {
            pos: Pos::new(x, 10, room),
            ..Default::default()
        };
        let sources = [src(11, "W2N1"), src(40, "W1N1"), src(20, "W1N1")];
        assert_eq!(closest(Pos::new(10, 10, "W1N1"), &sources), Some(2));
        assert_eq!(closest(Pos::new(10, 10, "W9N9"), &sources), None);
    }
}
