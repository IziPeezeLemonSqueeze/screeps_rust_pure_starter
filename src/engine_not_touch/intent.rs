//! Intents: what Rust asks the game to do, as generic method calls.
//!
//! An intent is "call `method` on `target` with `args`". JS runs it as
//! `target[method](...args)` without knowing what it means, so a new action
//! needs no JS change. Ready-made intents for every action of the official API
//! are in `crate::engine_not_touch::api`.
//!
//! Wire format, one intent after the other (all values are u32):
//!
//! ```text
//! intent:   target (an object argument), method (string), argc, arg × argc
//! argument: tag, payload            (see `tag`)
//! ```
//!
//! Strings are indexes into the output string table, which JS reads with `tickStrings()`.

use std::collections::HashMap;

use crate::world::{Pos, Section};

/// Argument tags. MUST match `TAG` in js_src/protocol.js.
pub mod tag {
    pub const UNDEFINED: u32 = 0; //                             -> undefined
    pub const NUM: u32 = 1; //  f64 bits: low word, high word    -> number
    pub const BOOL: u32 = 2; // 0 | 1                            -> boolean
    pub const STR: u32 = 3; //  string                           -> string
    pub const SNAP: u32 = 4; // section, index                   -> object of this tick's snapshot
    pub const ID: u32 = 5; //   string                           -> Game.getObjectById(id)
    pub const PATH: u32 = 6; // n, string × n                    -> globalThis[k0][k1]...
    pub const POS: u32 = 7; //  x, y, room string                -> new RoomPosition(x, y, room)
    pub const LIST: u32 = 8; // n, arg × n                       -> array
    pub const MAP: u32 = 9; //  n, (key string, arg) × n         -> object
    pub const NULL: u32 = 10; //                                 -> null
}

/// A game object, the way JS will find it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ObjRef {
    /// An object of this tick's snapshot, `World.<section>[index]`. Build it with `Section::at`.
    Snap { section: Section, index: u32 },
    /// `Game.getObjectById(id)`: any object with an id, also outside the snapshot.
    Id(String),
    /// `globalThis[k0][k1]...`, e.g. `["Game", "rooms", "W1N1"]`.
    Path(Vec<String>),
}

impl ObjRef {
    /// `Game.getObjectById(id)`
    pub fn id(id: impl Into<String>) -> Self {
        ObjRef::Id(id.into())
    }

    /// `globalThis[keys[0]][keys[1]]...`
    pub fn path(keys: &[&str]) -> Self {
        ObjRef::Path(keys.iter().map(|k| (*k).to_owned()).collect())
    }

    /// `Game`
    pub fn game() -> Self {
        Self::path(&["Game"])
    }

    /// `Game.rooms[name]` (the room must be visible).
    pub fn room(name: &str) -> Self {
        Self::path(&["Game", "rooms", name])
    }

    /// `Game.creeps[name]`
    pub fn creep(name: &str) -> Self {
        Self::path(&["Game", "creeps", name])
    }

    /// `Game.spawns[name]`
    pub fn spawn(name: &str) -> Self {
        Self::path(&["Game", "spawns", name])
    }

    /// `Game.flags[name]`
    pub fn flag(name: &str) -> Self {
        Self::path(&["Game", "flags", name])
    }

    /// `Game.powerCreeps[name]`
    pub fn power_creep(name: &str) -> Self {
        Self::path(&["Game", "powerCreeps", name])
    }
}

/// One argument of a call.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    /// `undefined`. Trailing `Undefined` arguments are not sent, so an optional
    /// JS parameter left as `None` is really left out.
    Undefined,
    /// `null`, where the game wants it to clear a value, such as
    /// `RawMemory.setActiveForeignSegment(null)`.
    Null,
    Num(f64),
    Bool(bool),
    Str(String),
    Obj(ObjRef),
    /// `new RoomPosition(x, y, room)`
    Pos {
        x: u32,
        y: u32,
        room: String,
    },
    List(Vec<Arg>),
    Map(Vec<(String, Arg)>),
}

impl From<u32> for Arg {
    fn from(v: u32) -> Self {
        Arg::Num(v as f64)
    }
}

impl From<i32> for Arg {
    fn from(v: i32) -> Self {
        Arg::Num(v as f64)
    }
}

impl From<f64> for Arg {
    fn from(v: f64) -> Self {
        Arg::Num(v)
    }
}

impl From<bool> for Arg {
    fn from(v: bool) -> Self {
        Arg::Bool(v)
    }
}

impl From<&str> for Arg {
    fn from(v: &str) -> Self {
        Arg::Str(v.to_owned())
    }
}

impl From<String> for Arg {
    fn from(v: String) -> Self {
        Arg::Str(v)
    }
}

impl From<ObjRef> for Arg {
    fn from(v: ObjRef) -> Self {
        Arg::Obj(v)
    }
}

impl From<Pos<'_>> for Arg {
    fn from(p: Pos<'_>) -> Self {
        Arg::Pos {
            x: p.x,
            y: p.y,
            room: p.room.to_owned(),
        }
    }
}

impl From<Opts> for Arg {
    fn from(o: Opts) -> Self {
        Arg::Map(o.0)
    }
}

impl<T: Into<Arg>> From<Vec<T>> for Arg {
    fn from(v: Vec<T>) -> Self {
        Arg::List(v.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Arg>> From<Option<T>> for Arg {
    fn from(v: Option<T>) -> Self {
        v.map_or(Arg::Undefined, Into::into)
    }
}

/// Where the game accepts "a RoomPosition or any object containing a RoomPosition".
pub trait Place: Into<Arg> {}
impl Place for ObjRef {}
impl Place for Pos<'_> {}

/// A JS object with free keys, for calls you build yourself with `Intent::new`.
/// The `api` functions take typed options instead (`MoveToOpt`, `SpawnOpt`...).
/// Keys are the names in the official docs:
///
/// ```ignore
/// Opts::new().set("range", 1).set("reusePath", 10) // { range: 1, reusePath: 10 }
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Opts(Vec<(String, Arg)>);

impl Opts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(mut self, key: &str, value: impl Into<Arg>) -> Self {
        self.0.push((key.to_owned(), value.into()));
        self
    }
}

/// A call to run in JS: `target[method](...args)`.
/// `method` may contain dots: `"spawning.cancel"` calls `target.spawning.cancel()`.
#[derive(Debug, Clone, PartialEq)]
pub struct Intent {
    pub target: ObjRef,
    pub method: &'static str,
    pub args: Vec<Arg>,
}

impl Intent {
    pub fn new(target: ObjRef, method: &'static str, args: Vec<Arg>) -> Self {
        Self {
            target,
            method,
            args,
        }
    }
}

/// Output of one tick: intent values plus the strings they refer to.
#[derive(Debug, Default)]
pub struct Encoder {
    pub buf: Vec<u32>,
    pub strings: Vec<String>,
    index: HashMap<String, u32>,
}

impl Encoder {
    /// Interned: the same string is stored once.
    fn str(&mut self, s: &str) -> u32 {
        if let Some(&i) = self.index.get(s) {
            return i;
        }
        let i = self.strings.len() as u32;
        self.strings.push(s.to_owned());
        self.index.insert(s.to_owned(), i);
        i
    }

    fn obj(&mut self, r: &ObjRef) {
        match r {
            ObjRef::Snap { section, index } => {
                self.buf.extend([tag::SNAP, *section as u32, *index])
            }
            ObjRef::Id(id) => {
                let s = self.str(id);
                self.buf.extend([tag::ID, s]);
            }
            ObjRef::Path(keys) => {
                self.buf.extend([tag::PATH, keys.len() as u32]);
                for k in keys {
                    let s = self.str(k);
                    self.buf.push(s);
                }
            }
        }
    }

    fn arg(&mut self, a: &Arg) {
        match a {
            Arg::Undefined => self.buf.push(tag::UNDEFINED),
            Arg::Null => self.buf.push(tag::NULL),
            Arg::Num(n) => {
                let bits = n.to_bits();
                self.buf
                    .extend([tag::NUM, bits as u32, (bits >> 32) as u32]);
            }
            Arg::Bool(b) => self.buf.extend([tag::BOOL, *b as u32]),
            Arg::Str(s) => {
                let s = self.str(s);
                self.buf.extend([tag::STR, s]);
            }
            Arg::Obj(r) => self.obj(r),
            Arg::Pos { x, y, room } => {
                let room = self.str(room);
                self.buf.extend([tag::POS, *x, *y, room]);
            }
            Arg::List(items) => {
                self.buf.extend([tag::LIST, items.len() as u32]);
                for item in items {
                    self.arg(item);
                }
            }
            Arg::Map(entries) => {
                self.buf.extend([tag::MAP, entries.len() as u32]);
                for (key, value) in entries {
                    let k = self.str(key);
                    self.buf.push(k);
                    self.arg(value);
                }
            }
        }
    }

    pub fn intent(&mut self, i: &Intent) {
        self.obj(&i.target);
        let method = self.str(i.method);
        // trailing undefined arguments are left out, as if not passed
        let argc = i
            .args
            .iter()
            .rposition(|a| *a != Arg::Undefined)
            .map_or(0, |last| last + 1);
        self.buf.extend([method, argc as u32]);
        for a in &i.args[..argc] {
            self.arg(a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine_not_touch::protocol::encode;

    #[test]
    fn encodes_every_kind_of_argument() {
        let e = encode(&[Intent::new(
            Section::Spawns.at(1),
            "spawnCreep",
            vec![
                vec!["work", "move"].into(),
                "w-1".into(),
                Opts::new().set("dryRun", true).set("price", -1.5).into(),
            ],
        )]);
        let bits = (-1.5f64).to_bits();
        #[rustfmt::skip]
        let expected = vec![
            tag::SNAP, 1, 1,                      // spawns[1]
            0, 3,                                 // .spawnCreep(  3 args
            tag::LIST, 2, tag::STR, 1, tag::STR, 2,
            tag::STR, 3,
            tag::MAP, 2,
                4, tag::BOOL, 1,
                5, tag::NUM, bits as u32, (bits >> 32) as u32,
        ];
        assert_eq!(e.buf, expected);
        assert_eq!(
            e.strings,
            ["spawnCreep", "work", "move", "w-1", "dryRun", "price"]
        );
    }

    #[test]
    fn encodes_targets_and_positions() {
        let e = encode(&[
            Intent::new(
                ObjRef::room("W1N1"),
                "createFlag",
                vec![Pos::new(5, 6, "W1N1").into()],
            ),
            Intent::new(ObjRef::id("abc"), "remove", vec![]),
        ]);
        #[rustfmt::skip]
        let expected = vec![
            tag::PATH, 3, 0, 1, 2,   3, 1,   tag::POS, 5, 6, 2,   // Game.rooms.W1N1.createFlag(pos)
            tag::ID, 4,              5, 0,                         // getObjectById("abc").remove()
        ];
        assert_eq!(e.buf, expected);
        assert_eq!(
            e.strings,
            ["Game", "rooms", "W1N1", "createFlag", "abc", "remove"]
        );
    }

    #[test]
    fn trailing_undefined_arguments_are_left_out() {
        let none: Option<u32> = None;
        let e = encode(&[Intent::new(
            ObjRef::game(),
            "notify",
            vec!["hi".into(), none.into()],
        )]);
        assert_eq!(e.buf[3..5], [1, 1]); // method "notify", argc 1
        let e = encode(&[Intent::new(
            ObjRef::game(),
            "f",
            vec![Arg::Undefined, 7u32.into()],
        )]);
        assert_eq!(e.buf[3..6], [1, 2, tag::UNDEFINED]); // a gap in the middle is kept
    }

    #[test]
    fn null_is_sent_also_at_the_end() {
        let e = encode(&[Intent::new(ObjRef::game(), "f", vec![Arg::Null])]);
        assert_eq!(e.buf[3..6], [1, 1, tag::NULL]);
    }
}
