//! The game as Rust sees it during one tick: what JS put in the snapshot.
//! Nothing here outlives the tick: strings borrow the snapshot's string table.

use crate::intent::ObjRef;

/// A position, like the game's `RoomPosition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

/// One of your creeps (`Game.creeps`), spawning ones included.
#[derive(Debug, Clone)]
pub struct Creep<'a> {
    pub name: &'a str,
    pub pos: Pos<'a>,
    pub energy_used: u32,
    pub energy_free: u32,
    /// Still being built by a spawn: it exists but cannot act.
    pub spawning: bool,
}

/// One of your spawns (`Game.spawns`).
#[derive(Debug, Clone)]
pub struct Spawn<'a> {
    pub name: &'a str,
    pub pos: Pos<'a>,
    /// `room.energyAvailable` of the spawn's room.
    pub energy_available: u32,
    /// `room.energyCapacityAvailable` of the spawn's room.
    pub energy_capacity: u32,
    pub spawning: bool,
}

/// A source in a visible room.
#[derive(Debug, Clone)]
pub struct Source<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
}

/// The controller of a visible room that you own.
#[derive(Debug, Clone)]
pub struct Controller<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
}

/// One of your towers.
#[derive(Debug, Clone)]
pub struct Tower<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    pub energy: u32,
}

/// A hostile creep in a visible room.
#[derive(Debug, Clone)]
pub struct Hostile<'a> {
    pub id: &'a str,
    pub pos: Pos<'a>,
    pub hits: u32,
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
    pub creeps: Vec<Creep<'a>>,
    pub spawns: Vec<Spawn<'a>>,
    pub sources: Vec<Source<'a>>,
    pub controllers: Vec<Controller<'a>>,
    pub towers: Vec<Tower<'a>>,
    pub hostiles: Vec<Hostile<'a>>,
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
    ($($t:ident),*) => {
        $(impl<'a> HasPos<'a> for $t<'a> {
            fn pos(&self) -> Pos<'a> {
                self.pos
            }
        })*
    };
}
impl_has_pos!(Creep, Spawn, Source, Controller, Tower, Hostile);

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
            id: "s",
            pos: Pos::new(x, 10, room),
        };
        let sources = [src(11, "W2N1"), src(40, "W1N1"), src(20, "W1N1")];
        assert_eq!(closest(Pos::new(10, 10, "W1N1"), &sources), Some(2));
        assert_eq!(closest(Pos::new(10, 10, "W9N9"), &sources), None);
    }
}
