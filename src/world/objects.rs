//! One struct per kind of object in the snapshot, each followed by its `Decode`.
//!
//! The fields in comments are not sent. To get one, uncomment its two lines in the
//! struct (description and field), its line in `Decode` right below, and its line in
//! `write` in js_src/protocol.js: the comment at the end of that line is the field name.
//! Numbers the game does not give (no reservation, say) are 0, strings are "".
//! A list (`Store`, `Body`...) travels as one string: `Store(r.str())`.

use super::*;
use crate::engine_not_touch::protocol::{Decode, Reader};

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

impl<'a> Decode<'a> for Creep<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Creep {
            name: r.str(),
            pos: r.pos(),
            energy_used: r.u32(),
            energy_free: r.u32(),
            spawning: r.bool(),
            // id: r.str(),
            // body: Body(r.str()),
            // fatigue: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // saying: r.str(),
            // store: Store(r.str()),
            // store_capacity: r.u32(),
            // ticks_to_live: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Spawn<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Spawn {
            name: r.str(),
            pos: r.pos(),
            energy_available: r.u32(),
            energy_capacity: r.u32(),
            spawning: r.bool(),
            // id: r.str(),
            // store_energy: r.u32(),
            // store_energy_capacity: r.u32(),
            // spawning_name: r.str(),
            // spawning_need_time: r.u32(),
            // spawning_remaining_time: r.u32(),
            // spawning_directions: Directions(r.str()),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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

impl<'a> Decode<'a> for Source<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Source {
            id: r.str(),
            pos: r.pos(),
            // energy: r.u32(),
            // energy_capacity: r.u32(),
            // ticks_to_regeneration: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for Controller<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Controller {
            id: r.str(),
            pos: r.pos(),
            // level: r.u32(),
            // progress: r.u32(),
            // progress_total: r.u32(),
            // ticks_to_downgrade: r.u32(),
            // upgrade_blocked: r.u32(),
            // safe_mode: r.u32(),
            // safe_mode_available: r.u32(),
            // safe_mode_cooldown: r.u32(),
            // is_power_enabled: r.bool(),
            // reservation_username: r.str(),
            // reservation_ticks_to_end: r.u32(),
            // sign_username: r.str(),
            // sign_text: r.str(),
            // sign_time: r.u32(),
            // sign_datetime: r.u32(),
            // my: r.bool(),
            // owner: r.str(),
            // effects: Effects(r.str()),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Tower<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Tower {
            id: r.str(),
            pos: r.pos(),
            energy: r.u32(),
            // energy_capacity: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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

impl<'a> Decode<'a> for Hostile<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Hostile {
            id: r.str(),
            pos: r.pos(),
            hits: r.u32(),
            // name: r.str(),
            // owner: r.str(),
            // body: Body(r.str()),
            // fatigue: r.u32(),
            // hits_max: r.u32(),
            // spawning: r.bool(),
            // saying: r.str(),
            // store: Store(r.str()),
            // store_capacity: r.u32(),
            // ticks_to_live: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Extension<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Extension {
            id: r.str(),
            pos: r.pos(),
            // energy: r.u32(),
            // energy_capacity: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Storage<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Storage {
            id: r.str(),
            pos: r.pos(),
            // store: Store(r.str()),
            // store_capacity: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Link<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Link {
            id: r.str(),
            pos: r.pos(),
            // energy: r.u32(),
            // energy_capacity: r.u32(),
            // cooldown: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Lab<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Lab {
            id: r.str(),
            pos: r.pos(),
            // energy: r.u32(),
            // energy_capacity: r.u32(),
            // mineral_type: r.str(),
            // mineral_amount: r.u32(),
            // mineral_capacity: r.u32(),
            // cooldown: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Terminal<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Terminal {
            id: r.str(),
            pos: r.pos(),
            // store: Store(r.str()),
            // store_capacity: r.u32(),
            // cooldown: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Factory<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Factory {
            id: r.str(),
            pos: r.pos(),
            // store: Store(r.str()),
            // store_capacity: r.u32(),
            // cooldown: r.u32(),
            // level: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Extractor<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Extractor {
            id: r.str(),
            pos: r.pos(),
            // cooldown: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Observer<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Observer {
            id: r.str(),
            pos: r.pos(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for PowerSpawn<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        PowerSpawn {
            id: r.str(),
            pos: r.pos(),
            // energy: r.u32(),
            // energy_capacity: r.u32(),
            // power: r.u32(),
            // power_capacity: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Nuker<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Nuker {
            id: r.str(),
            pos: r.pos(),
            // energy: r.u32(),
            // energy_capacity: r.u32(),
            // ghodium: r.u32(),
            // ghodium_capacity: r.u32(),
            // cooldown: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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
    // /// It works: false if the room level is too low for it. Costs CPU.
    // pub is_active: bool,
}

impl<'a> Decode<'a> for Rampart<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Rampart {
            id: r.str(),
            pos: r.pos(),
            // is_public: r.bool(),
            // ticks_to_decay: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
            // is_active: r.bool(),
        }
    }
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

impl<'a> Decode<'a> for Container<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Container {
            id: r.str(),
            pos: r.pos(),
            // store: Store(r.str()),
            // store_capacity: r.u32(),
            // ticks_to_decay: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for Road<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Road {
            id: r.str(),
            pos: r.pos(),
            // ticks_to_decay: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for Wall<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Wall {
            id: r.str(),
            pos: r.pos(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for TerminalNode<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        TerminalNode {
            id: r.str(),
            pos: r.pos(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for Portal<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Portal {
            id: r.str(),
            pos: r.pos(),
            // destination_x: r.u32(),
            // destination_y: r.u32(),
            // destination_room: r.str(),
            // destination_shard: r.str(),
            // ticks_to_decay: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for KeeperLair<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        KeeperLair {
            id: r.str(),
            pos: r.pos(),
            // ticks_to_spawn: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for PowerBank<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        PowerBank {
            id: r.str(),
            pos: r.pos(),
            // power: r.u32(),
            // ticks_to_decay: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for InvaderCore<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        InvaderCore {
            id: r.str(),
            pos: r.pos(),
            // level: r.u32(),
            // ticks_to_deploy: r.u32(),
            // spawning: r.bool(),
            // spawning_name: r.str(),
            // spawning_need_time: r.u32(),
            // spawning_remaining_time: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for HostileStructure<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        HostileStructure {
            id: r.str(),
            pos: r.pos(),
            structure_type: r.str(),
            // owner: r.str(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for Mineral<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Mineral {
            id: r.str(),
            pos: r.pos(),
            // mineral_type: r.str(),
            // mineral_amount: r.u32(),
            // density: r.u32(),
            // ticks_to_regeneration: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for Deposit<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Deposit {
            id: r.str(),
            pos: r.pos(),
            // deposit_type: r.str(),
            // cooldown: r.u32(),
            // last_cooldown: r.u32(),
            // ticks_to_decay: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for DroppedResource<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        DroppedResource {
            id: r.str(),
            pos: r.pos(),
            // resource_type: r.str(),
            // amount: r.u32(),
        }
    }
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

impl<'a> Decode<'a> for Tombstone<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Tombstone {
            id: r.str(),
            pos: r.pos(),
            // creep_id: r.str(),
            // creep_name: r.str(),
            // creep_owner: r.str(),
            // death_time: r.u32(),
            // store: Store(r.str()),
            // ticks_to_decay: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for Ruin<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Ruin {
            id: r.str(),
            pos: r.pos(),
            // structure_id: r.str(),
            // structure_type: r.str(),
            // structure_owner: r.str(),
            // destroy_time: r.u32(),
            // store: Store(r.str()),
            // ticks_to_decay: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for ConstructionSite<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        ConstructionSite {
            id: r.str(),
            pos: r.pos(),
            // structure_type: r.str(),
            // progress: r.u32(),
            // progress_total: r.u32(),
            // my: r.bool(),
            // owner: r.str(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for Flag<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Flag {
            name: r.str(),
            pos: r.pos(),
            // color: r.u32(),
            // secondary_color: r.u32(),
        }
    }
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

impl<'a> Decode<'a> for Nuke<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Nuke {
            id: r.str(),
            pos: r.pos(),
            // launch_room_name: r.str(),
            // time_to_land: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for PowerCreep<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        PowerCreep {
            name: r.str(),
            pos: r.pos(),
            // id: r.str(),
            // class_name: r.str(),
            // level: r.u32(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // store: Store(r.str()),
            // store_capacity: r.u32(),
            // powers: Powers(r.str()),
            // saying: r.str(),
            // shard: r.str(),
            // ticks_to_live: r.u32(),
            // delete_time: r.u32(),
            // spawn_cooldown_time: r.u32(),
            // my: r.bool(),
            // owner: r.str(),
            // effects: Effects(r.str()),
        }
    }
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

impl<'a> Decode<'a> for Room<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Room {
            name: r.str(),
            // energy_available: r.u32(),
            // energy_capacity_available: r.u32(),
            // my: r.bool(),
        }
    }
}

/// Your account: `Game.gcl`, `Game.gpl`, `Game.shard`, `Game.market.credits`, `Game.resources`
/// and the CPU unlocks of `Game.cpu`.
#[derive(Debug, Clone, Default)]
pub struct Account<'a> {
    /// The shard where your code runs now.
    pub shard_name: &'a str,
    // /// The shard type, "normal" for now.
    // pub shard_type: &'a str,
    // /// The shard is the test server (PTR).
    // pub shard_ptr: bool,
    // /// You can play on this shard now: always true if it is not restricted.
    // pub shard_access: bool,
    // /// Until when you can play here, in seconds since 1970, 0 if unlimited.
    // pub shard_access_time: u32,
    // /// Your Global Control Level: how many rooms you can claim.
    // pub gcl_level: u32,
    // /// Progress toward the next GCL level.
    // pub gcl_progress: u64,
    // /// Progress needed for the next GCL level.
    // pub gcl_progress_total: u64,
    // /// Your Global Power Level: how many power creep levels you have.
    // pub gpl_level: u32,
    // /// Progress toward the next GPL level.
    // pub gpl_progress: u64,
    // /// Progress needed for the next GPL level.
    // pub gpl_progress_total: u64,
    // /// Your credits in thousandths: 1500 is 1.5 credits.
    // pub credits_milli: u64,
    // /// Account resources (pixel, cpuUnlock, accessKey, token): see `Store`.
    // pub resources: Store<'a>,
    // /// Your CPU is unlocked: full CPU without a subscription.
    // pub cpu_unlocked: bool,
    // /// Until when, in seconds since 1970, 0 if not unlocked or by subscription.
    // pub cpu_unlocked_time: u32,
    // /// The CPU limit of every shard: see `ShardLimits`.
    // pub cpu_shard_limits: ShardLimits<'a>,
}

impl<'a> Decode<'a> for Account<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Account {
            shard_name: r.str(),
            // shard_type: r.str(),
            // shard_ptr: r.bool(),
            // shard_access: r.bool(),
            // shard_access_time: r.u32(),
            // gcl_level: r.u32(),
            // gcl_progress: r.u64(),
            // gcl_progress_total: r.u64(),
            // gpl_level: r.u32(),
            // gpl_progress: r.u64(),
            // gpl_progress_total: r.u64(),
            // credits_milli: r.u64(),
            // resources: Store(r.str()),
            // cpu_unlocked: r.bool(),
            // cpu_unlocked_time: r.u32(),
            // cpu_shard_limits: ShardLimits(r.str()),
        }
    }
}

/// One of your market orders (`Game.market.orders`).
#[derive(Debug, Clone, Default)]
pub struct MarketOrder<'a> {
    pub id: &'a str,
    // /// The tick it was created.
    // pub created: u32,
    // /// Other players see it: false until the terminal has the resource.
    // pub active: bool,
    // /// "buy" or "sell": compare with `OrderType::Sell.value()`.
    // pub order_type: &'a str,
    // /// The resource: compare with `ResourceType::Energy.value()`.
    // pub resource_type: &'a str,
    // /// The room of its terminal, "" for account resources such as pixels.
    // pub room_name: &'a str,
    // /// How much can be traded now.
    // pub amount: u32,
    // /// How much is left to trade.
    // pub remaining_amount: u32,
    // /// The amount when it was created.
    // pub total_amount: u32,
    // /// The price in thousandths of a credit: 500 is 0.5.
    // pub price_milli: u64,
}

impl<'a> Decode<'a> for MarketOrder<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        MarketOrder {
            id: r.str(),
            // created: r.u32(),
            // active: r.bool(),
            // order_type: r.str(),
            // resource_type: r.str(),
            // room_name: r.str(),
            // amount: r.u32(),
            // remaining_amount: r.u32(),
            // total_amount: r.u32(),
            // price_milli: r.u64(),
        }
    }
}

/// A transfer between terminals: yours in `incoming_transactions` and `outgoing_transactions`.
#[derive(Debug, Clone, Default)]
pub struct Transaction<'a> {
    pub transaction_id: &'a str,
    // /// The tick of the transaction.
    // pub time: u32,
    // /// Who sent the resource, "" if nobody.
    // pub sender: &'a str,
    // /// Who received it, "" if nobody.
    // pub recipient: &'a str,
    // /// The resource: compare with `ResourceType::Energy.value()`.
    // pub resource_type: &'a str,
    // /// How much.
    // pub amount: u32,
    // /// The room it left from.
    // pub from: &'a str,
    // /// The room it arrived in.
    // pub to: &'a str,
    // /// The text given to `terminal::send`, "" if none.
    // pub description: &'a str,
    // /// The market order it filled, "" if none.
    // pub order_id: &'a str,
    // /// The order type, "buy" or "sell", "" if none.
    // pub order_type: &'a str,
    // /// The order price in thousandths of a credit.
    // pub order_price_milli: u64,
}

impl<'a> Decode<'a> for Transaction<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Transaction {
            transaction_id: r.str(),
            // time: r.u32(),
            // sender: r.str(),
            // recipient: r.str(),
            // resource_type: r.str(),
            // amount: r.u32(),
            // from: r.str(),
            // to: r.str(),
            // description: r.str(),
            // order_id: r.str(),
            // order_type: r.str(),
            // order_price_milli: r.u64(),
        }
    }
}
