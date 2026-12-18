//! The game as Rust sees it during one tick: what JS put in the snapshot.
//! Nothing here outlives the tick: strings borrow the snapshot's string table.
//!
//! - this file: `World` (one vector per section), `Section`, `Pos`, `Cpu`, `closest`;
//! - objects.rs: one struct per kind of object (`Creep`, `Spawn`...), each with its `Decode`;
//! - lists.rs: the lists that travel as text (`Store`, `Body`...).
//!
//! Every kind of game object, with all its fields, is already listed. A field written as a
//! comment (`// pub fatigue: u32,`) is not sent, and a section that is off in
//! js_src/protocol.js stays empty: docs/examples/eng/05-turn-on-game-data.md
//! shows how to turn them on.

mod lists;
mod objects;

pub use lists::*;
pub use objects::*;

use crate::engine_not_touch::{intent::ObjRef, protocol::Reader};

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
    /// Your account (GCL, GPL, shard, credits...): one record, `world.account.first()`.
    /// Off: empty until "account" is enabled in js_src/protocol.js.
    pub account: Vec<Account<'a>>,
    /// Your market orders (`Game.market.orders`).
    /// Off: empty until "market_orders" is enabled in js_src/protocol.js.
    pub market_orders: Vec<MarketOrder<'a>>,
    /// Your last 100 incoming transactions (`Game.market.incomingTransactions`).
    /// Off: empty until "incoming_transactions" is enabled in js_src/protocol.js.
    pub incoming_transactions: Vec<Transaction<'a>>,
    /// Your last 100 outgoing transactions (`Game.market.outgoingTransactions`).
    /// Off: empty until "outgoing_transactions" is enabled in js_src/protocol.js.
    pub outgoing_transactions: Vec<Transaction<'a>>,
}

impl<'a> World<'a> {
    /// Reads the snapshot that JS wrote: the header, then every section in `Section` order.
    /// Called by the engine every tick. A new section needs its line here.
    pub(crate) fn read(r: &mut Reader<'_, 'a>) -> Self {
        // Struct fields are evaluated top to bottom: this IS the section order.
        World {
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
            account: r.section(Section::Account),
            market_orders: r.section(Section::MarketOrders),
            incoming_transactions: r.section(Section::IncomingTransactions),
            outgoing_transactions: r.section(Section::OutgoingTransactions),
        }
    }
}

/// The snapshot sections, in snapshot order: one per `World` vector.
///
/// The order and the keys MUST match `SECTIONS` in js_src/protocol.js and `World::read`.
/// The snapshot carries every key, and the engine checks them each tick.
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
    Account,
    MarketOrders,
    IncomingTransactions,
    OutgoingTransactions,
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
        Section::Account,
        Section::MarketOrders,
        Section::IncomingTransactions,
        Section::OutgoingTransactions,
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
            Section::Account => "account",
            Section::MarketOrders => "market_orders",
            Section::IncomingTransactions => "incoming_transactions",
            Section::OutgoingTransactions => "outgoing_transactions",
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
