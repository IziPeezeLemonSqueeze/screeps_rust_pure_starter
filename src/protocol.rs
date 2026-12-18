//! Snapshot format, shared with js_src/bridge.js and js_src/protocol.js.
//!
//! The snapshot is a `Uint32Array` plus a string table (entries joined by '\0'):
//!
//! ```text
//! [Game.time, cpu.limit, cpu.tickLimit, cpu.bucket, cpu.getUsed() in µs]
//! [key, len, n, record × n]   // one block per section, in `Section` order
//! ```
//!
//! `key` is the section name (a string), `len` the number of values per record
//! (JS counts it on the first record, so it is 0 when `n` is 0).
//! A string field holds an index into the string table. A section switched off
//! in js_src/protocol.js arrives with `n` = 0.
//!
//! Every tick `decode` checks that JS and Rust agree: section keys and order,
//! values per record, string indexes. Any mismatch panics with a message that
//! says what differs and where to fix it.

use std::fmt::Display;

use crate::{
    intent::{Encoder, Intent},
    world::*,
};

/// Sequential reader over the snapshot. Panics with a readable message on bad data.
pub struct Reader<'b, 'a> {
    buf: &'b [u32],
    at: usize,
    /// Reads stop here: the end of the current record, or of the buffer.
    limit: usize,
    strings: &'b [&'a str],
    sections_read: usize,
    /// Section being read, `None` outside sections.
    section: Option<Section>,
    record: usize,
    record_len: usize,
    /// `true` while a `Decode` reads a record: reading past `limit` then means
    /// that `Decode` reads more values than `write` writes.
    in_record: bool,
}

impl<'b, 'a> Reader<'b, 'a> {
    pub fn new(buf: &'b [u32], strings: &'b [&'a str]) -> Self {
        Self {
            buf,
            at: 0,
            limit: buf.len(),
            strings,
            sections_read: 0,
            section: None,
            record: 0,
            record_len: 0,
            in_record: false,
        }
    }

    // #[track_caller] here and on the readers: the panic points to the line of
    // `decode` or `Decode` that read the wrong data, not to this function.
    #[track_caller]
    fn fail(&self, problem: impl Display) -> ! {
        let place = match self.section {
            Some(s) => format!(" (section \"{}\", record {})", s.key(), self.record),
            None => String::new(),
        };
        panic!("snapshot error{place}: {problem}")
    }

    #[track_caller]
    pub fn u32(&mut self) -> u32 {
        if self.at >= self.limit {
            if self.in_record {
                self.fail(format_args!(
                    "Rust reads more than the {} values that JS writes per record. \
                     `write` in js_src/protocol.js and `Decode` in src/protocol.rs must read the same fields",
                    self.record_len
                ));
            }
            self.fail("the snapshot ended too early");
        }
        let v = self.buf[self.at];
        self.at += 1;
        v
    }

    #[track_caller]
    pub fn bool(&mut self) -> bool {
        match self.u32() {
            0 => false,
            1 => true,
            v => self.fail(format_args!("expected a boolean (0 or 1), got {v}")),
        }
    }

    #[track_caller]
    pub fn str(&mut self) -> &'a str {
        let i = self.u32();
        match self.strings.get(i as usize) {
            Some(s) => s,
            None => self.fail(format_args!(
                "string index {i} is outside the string table ({} strings)",
                self.strings.len()
            )),
        }
    }

    #[track_caller]
    pub fn pos(&mut self) -> Pos<'a> {
        Pos {
            x: self.u32(),
            y: self.u32(),
            room: self.str(),
        }
    }

    /// Reads one section: its header (key, len, count), then `count` records.
    #[track_caller]
    pub fn section<T: Decode<'a>>(&mut self, expected: Section) -> Vec<T> {
        let position = self.sections_read;
        assert_eq!(
            expected as usize, position,
            "decode() reads Section::{expected:?} at position {position}: \
             keep `Section` (src/world.rs) in the same order as decode() (src/protocol.rs)"
        );

        if self.at >= self.buf.len() {
            self.fail(format_args!(
                "JS sent {position} sections, but Rust expects section \"{}\" next: \
                 add it to SECTIONS in js_src/protocol.js",
                expected.key()
            ));
        }
        let key = self.str();
        if key != expected.key() {
            self.fail(format_args!(
                "JS sends section \"{key}\" where Rust expects \"{}\". \
                 SECTIONS in js_src/protocol.js and `Section` in src/world.rs must list the same sections in the same order",
                expected.key()
            ));
        }
        self.section = Some(expected);
        let len = self.u32() as usize;
        let count = self.u32() as usize;
        let left = self.buf.len() - self.at;
        if len.checked_mul(count).is_none_or(|n| n > left) {
            self.fail(format_args!(
                "JS announces {count} records of {len} values, but only {left} values are left"
            ));
        }

        self.record_len = len;
        let mut out = Vec::with_capacity(count);
        for record in 0..count {
            self.record = record;
            let start = self.at;
            self.limit = start + len;
            self.in_record = true;
            out.push(T::decode(self));
            self.in_record = false;
            let read = self.at - start;
            if read != len {
                self.fail(format_args!(
                    "JS writes {len} values per record but Rust reads {read}. \
                     `write` in js_src/protocol.js and `Decode` in src/protocol.rs must read the same fields"
                ));
            }
        }
        self.limit = self.buf.len();
        self.section = None;
        self.sections_read += 1;
        out
    }

    /// Fails if JS wrote more than Rust read.
    #[track_caller]
    pub fn finish(self) {
        if self.at == self.buf.len() {
            return;
        }
        match self.strings.get(self.buf[self.at] as usize) {
            Some(key) => self.fail(format_args!(
                "JS sends section \"{key}\" that Rust does not decode: add it to `World`, `Section` and decode(), \
                 or remove it from SECTIONS in js_src/protocol.js"
            )),
            None => self.fail(format_args!("{} values were not read", self.buf.len() - self.at)),
        }
    }
}

/// One record of a section. Fields MUST be read in the order JS writes them.
pub trait Decode<'a>: Sized {
    fn decode(r: &mut Reader<'_, 'a>) -> Self;
}

// The lines in comments read fields that JS does not send yet. Uncomment one together
// with its field in src/world.rs and its `w(...)` line in js_src/protocol.js.
// A list (`Store`, `Body`...) travels as one string: `Store(r.str())`.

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
        }
    }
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
        }
    }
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
        }
    }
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
        }
    }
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
        }
    }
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
        }
    }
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
        }
    }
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
        }
    }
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
        }
    }
}

impl<'a> Decode<'a> for Observer<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Observer {
            id: r.str(),
            pos: r.pos(),
            // hits: r.u32(),
            // hits_max: r.u32(),
            // effects: Effects(r.str()),
        }
    }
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
        }
    }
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
        }
    }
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
        }
    }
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

pub fn decode<'a>(buf: &[u32], strings: &[&'a str]) -> World<'a> {
    let mut r = Reader::new(buf, strings);
    // Struct fields are evaluated top to bottom: this IS the section order.
    let world = World {
        time: r.u32(),
        cpu: Cpu {
            limit: r.u32(),
            tick_limit: r.u32(),
            bucket: r.u32(),
            used: f64::from(r.u32()) / 1000.0, // JS writes microseconds
        },
        creeps: r.section(Section::Creeps),
        spawns: r.section(Section::Spawns),
        sources: r.section(Section::Sources),
        controllers: r.section(Section::Controllers),
        towers: r.section(Section::Towers),
        hostiles: r.section(Section::Hostiles),
        extensions: r.section(Section::Extensions),
        storages: r.section(Section::Storages),
        links: r.section(Section::Links),
        labs: r.section(Section::Labs),
        terminals: r.section(Section::Terminals),
        factories: r.section(Section::Factories),
        extractors: r.section(Section::Extractors),
        observers: r.section(Section::Observers),
        power_spawns: r.section(Section::PowerSpawns),
        nukers: r.section(Section::Nukers),
        ramparts: r.section(Section::Ramparts),
        containers: r.section(Section::Containers),
        roads: r.section(Section::Roads),
        walls: r.section(Section::Walls),
        terminal_nodes: r.section(Section::TerminalNodes),
        portals: r.section(Section::Portals),
        keeper_lairs: r.section(Section::KeeperLairs),
        power_banks: r.section(Section::PowerBanks),
        invader_cores: r.section(Section::InvaderCores),
        hostile_structures: r.section(Section::HostileStructures),
        other_controllers: r.section(Section::OtherControllers),
        minerals: r.section(Section::Minerals),
        deposits: r.section(Section::Deposits),
        dropped_resources: r.section(Section::DroppedResources),
        tombstones: r.section(Section::Tombstones),
        ruins: r.section(Section::Ruins),
        construction_sites: r.section(Section::ConstructionSites),
        hostile_construction_sites: r.section(Section::HostileConstructionSites),
        flags: r.section(Section::Flags),
        nukes: r.section(Section::Nukes),
        power_creeps: r.section(Section::PowerCreeps),
        hostile_power_creeps: r.section(Section::HostilePowerCreeps),
        rooms: r.section(Section::Rooms),
    };
    r.finish();
    world
}

pub fn encode(intents: &[Intent]) -> Encoder {
    let mut e = Encoder::default();
    for intent in intents {
        e.intent(intent);
    }
    e
}

/// Writes snapshots the way js_src/bridge.js does. For tests.
#[cfg(test)]
pub mod testing {
    use std::collections::HashMap;

    use super::{Decode, Reader};
    use crate::world::Section;

    /// How many values `T::decode` reads: the `len` that JS writes for a record of `T`.
    pub fn record_len<T: Decode<'static>>() -> usize {
        let zeros = [0; 256];
        let mut r = Reader::new(&zeros, &[""]);
        T::decode(&mut r);
        r.at
    }

    #[derive(Default)]
    pub struct SnapshotBuilder {
        pub buf: Vec<u32>,
        pub strings: Vec<String>,
        index: HashMap<String, u32>,
    }

    impl SnapshotBuilder {
        /// The header: `time`, then `Game.cpu` with limit 20, tickLimit 500,
        /// bucket 10000 and 1.5 ms used.
        pub fn new(time: u32) -> Self {
            let mut b = Self::default();
            b.buf.extend([time, 20, 500, 10_000, 1_500]);
            b
        }

        /// Index of `s` in the string table (interned).
        pub fn s(&mut self, s: &str) -> u32 {
            if let Some(&i) = self.index.get(s) {
                return i;
            }
            let i = self.strings.len() as u32;
            self.strings.push(s.to_owned());
            self.index.insert(s.to_owned(), i);
            i
        }

        pub fn section(&mut self, key: &str, len: u32, records: &[&[u32]]) -> &mut Self {
            let k = self.s(key);
            self.buf.extend([k, len, records.len() as u32]);
            for r in records {
                self.buf.extend_from_slice(r);
            }
            self
        }

        /// A section of `T` records. Each record is its `head` (the first values),
        /// then zeros up to `record_len::<T>()`: the test keeps working when a
        /// field is uncommented in `T` and in its `Decode`.
        pub fn records<T: Decode<'static>>(&mut self, key: &str, heads: &[&[u32]]) -> &mut Self {
            let len = record_len::<T>();
            let k = self.s(key);
            self.buf.extend([k, len as u32, heads.len() as u32]);
            for head in heads {
                assert!(head.len() <= len, "{key}: the head is longer than a record");
                self.buf.extend_from_slice(head);
                self.buf.extend(std::iter::repeat_n(0, len - head.len()));
            }
            self
        }

        /// Every section of `Section::ALL` from `from` on, empty.
        pub fn empty_sections_from(&mut self, from: Section) -> &mut Self {
            for s in &Section::ALL[from as usize..] {
                self.section(s.key(), 0, &[]);
            }
            self
        }

        pub fn strs(&self) -> Vec<&str> {
            self.strings.iter().map(String::as_str).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        testing::{record_len, SnapshotBuilder},
        *,
    };

    /// Decodes and drops the world: for tests that only check the error.
    fn decode_built(b: &SnapshotBuilder) {
        decode(&b.buf, &b.strs());
    }

    // The records give only the fields sent by default: `records` adds zeros for the
    // others, so these tests keep passing when you uncomment more fields.

    #[test]
    fn decodes_every_section() {
        let mut b = SnapshotBuilder::new(1234);
        let [bob, room, spawn1, src, ctrl, tw, enemy] =
            ["Bob", "W1N1", "Spawn1", "src1", "ctrl1", "tw1", "enemy1"].map(|s| b.s(s));
        b.records::<Creep>("creeps", &[&[bob, 10, 10, room, 0, 50, 1]])
            .records::<Spawn>("spawns", &[&[spawn1, 25, 25, room, 300, 550, 0]])
            .records::<Source>("sources", &[&[src, 20, 20, room]])
            .records::<Controller>("controllers", &[&[ctrl, 30, 30, room]])
            .records::<Tower>("towers", &[&[tw, 24, 24, room, 800]])
            .records::<Hostile>("hostiles", &[&[enemy, 40, 40, room, 900]])
            .empty_sections_from(Section::Extensions);
        let strs = b.strs();
        let world = decode(&b.buf, &strs);
        assert_eq!(world.time, 1234);
        let cpu = Cpu {
            limit: 20,
            tick_limit: 500,
            bucket: 10_000,
            used: 1.5,
        };
        assert_eq!(world.cpu, cpu);
        assert_eq!(world.creeps[0].name, "Bob");
        assert_eq!(world.creeps[0].pos, Pos::new(10, 10, "W1N1"));
        assert!(world.creeps[0].spawning);
        assert_eq!(world.spawns[0].name, "Spawn1");
        assert_eq!(world.spawns[0].energy_capacity, 550);
        assert_eq!(world.sources[0].id, "src1");
        assert_eq!(world.controllers[0].id, "ctrl1");
        assert_eq!(world.towers[0].energy, 800);
        assert_eq!(world.hostiles[0].hits, 900);
        assert!(world.rooms.is_empty());
    }

    #[test]
    #[should_panic(expected = "JS sends section \"spawns\" where Rust expects \"creeps\"")]
    fn rejects_sections_in_another_order() {
        let mut b = SnapshotBuilder::new(1);
        b.empty_sections_from(Section::Spawns);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "values per record but Rust reads")]
    fn rejects_records_longer_than_decode() {
        let mut b = SnapshotBuilder::new(1);
        let record = vec![0; record_len::<Creep>() + 1];
        b.section("creeps", record.len() as u32, &[&record])
            .empty_sections_from(Section::Spawns);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "(section \"creeps\", record 0): Rust reads more than the")]
    fn rejects_records_shorter_than_decode() {
        let mut b = SnapshotBuilder::new(1);
        let record = vec![0; record_len::<Creep>() - 1];
        b.section("creeps", record.len() as u32, &[&record])
            .empty_sections_from(Section::Spawns);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "Rust reads more than the 0 values that JS writes per record")]
    fn rejects_short_last_record_of_last_section() {
        // The record ends where the whole snapshot ends: the message must not change.
        let mut b = SnapshotBuilder::new(1);
        let (last, others) = Section::ALL.split_last().unwrap();
        for s in others {
            b.section(s.key(), 0, &[]);
        }
        b.section(last.key(), 0, &[&[]]); // one record with no values
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "sections, but Rust expects section")]
    fn rejects_missing_section() {
        let mut b = SnapshotBuilder::new(1);
        let (_, others) = Section::ALL.split_last().unwrap();
        for s in others {
            b.section(s.key(), 0, &[]);
        }
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "JS sends section \"plants\" that Rust does not decode")]
    fn rejects_extra_section() {
        let mut b = SnapshotBuilder::new(1);
        b.empty_sections_from(Section::Creeps)
            .section("plants", 0, &[]);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "string index 77 is outside the string table")]
    fn rejects_bad_string_index() {
        let mut b = SnapshotBuilder::new(1);
        b.records::<Creep>("creeps", &[&[77]])
            .empty_sections_from(Section::Spawns);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "expected a boolean (0 or 1), got 2")]
    fn rejects_bad_bool() {
        let mut b = SnapshotBuilder::new(1);
        let (bob, room) = (b.s("Bob"), b.s("W1N1"));
        b.records::<Creep>("creeps", &[&[bob, 1, 1, room, 0, 0, 2]])
            .empty_sections_from(Section::Spawns);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "JS announces 1000 records of 7 values")]
    fn rejects_counts_beyond_the_buffer() {
        let mut b = SnapshotBuilder::new(1);
        b.section("creeps", 7, &[]);
        let count_at = b.buf.len() - 1;
        b.buf[count_at] = 1000;
        decode_built(&b);
    }
}
