//! Snapshot format, shared with js_src/bridge.js and js_src/protocol.js.
//!
//! The snapshot is a `Uint32Array` plus a string table (entries joined by '\0'):
//!
//! ```text
//! [Game.time, cpu.limit, cpu.tickLimit, cpu.bucket, cpu.getUsed() in µs]
//! [key, len, n, record × n]   // one block per section, in `Section` order
//! ```
//!
//! `key` is the section name (a string), `len` the number of values per record.
//! A string field holds an index into the string table.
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

impl<'a> Decode<'a> for Creep<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Creep {
            name: r.str(),
            pos: r.pos(),
            energy_used: r.u32(),
            energy_free: r.u32(),
            spawning: r.bool(),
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
        }
    }
}

impl<'a> Decode<'a> for Source<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Source {
            id: r.str(),
            pos: r.pos(),
        }
    }
}

impl<'a> Decode<'a> for Controller<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Controller {
            id: r.str(),
            pos: r.pos(),
        }
    }
}

impl<'a> Decode<'a> for Tower<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Tower {
            id: r.str(),
            pos: r.pos(),
            energy: r.u32(),
        }
    }
}

impl<'a> Decode<'a> for Hostile<'a> {
    fn decode(r: &mut Reader<'_, 'a>) -> Self {
        Hostile {
            id: r.str(),
            pos: r.pos(),
            hits: r.u32(),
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

    use crate::world::Section;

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
    use super::{testing::SnapshotBuilder, *};

    /// Decodes and drops the world: for tests that only check the error.
    fn decode_built(b: &SnapshotBuilder) {
        decode(&b.buf, &b.strs());
    }

    #[test]
    fn decodes_every_section() {
        let mut b = SnapshotBuilder::new(1234);
        let [bob, room, spawn1, src, ctrl, tw, enemy] =
            ["Bob", "W1N1", "Spawn1", "src1", "ctrl1", "tw1", "enemy1"].map(|s| b.s(s));
        b.section("creeps", 7, &[&[bob, 10, 10, room, 0, 50, 1]])
            .section("spawns", 7, &[&[spawn1, 25, 25, room, 300, 550, 0]])
            .section("sources", 4, &[&[src, 20, 20, room]])
            .section("controllers", 4, &[&[ctrl, 30, 30, room]])
            .section("towers", 5, &[&[tw, 24, 24, room, 800]])
            .section("hostiles", 5, &[&[enemy, 40, 40, room, 900]]);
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
    }

    #[test]
    #[should_panic(expected = "JS sends section \"spawns\" where Rust expects \"creeps\"")]
    fn rejects_sections_in_another_order() {
        let mut b = SnapshotBuilder::new(1);
        b.section("spawns", 7, &[])
            .empty_sections_from(Section::Spawns);
        decode_built(&b);
    }

    #[test]
    #[should_panic(
        expected = "section \"creeps\", record 0): JS writes 8 values per record but Rust reads 7"
    )]
    fn rejects_records_longer_than_decode() {
        let mut b = SnapshotBuilder::new(1);
        let (bob, room) = (b.s("Bob"), b.s("W1N1"));
        b.section("creeps", 8, &[&[bob, 1, 1, room, 0, 0, 0, 99]])
            .empty_sections_from(Section::Spawns);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "Rust reads more than the 6 values that JS writes per record")]
    fn rejects_records_shorter_than_decode() {
        let mut b = SnapshotBuilder::new(1);
        let (bob, room) = (b.s("Bob"), b.s("W1N1"));
        b.section("creeps", 6, &[&[bob, 1, 1, room, 0, 0]])
            .empty_sections_from(Section::Spawns);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "Rust reads more than the 4 values that JS writes per record")]
    fn rejects_short_last_record_of_last_section() {
        // The record ends where the whole snapshot ends: the message must not change.
        let mut b = SnapshotBuilder::new(1);
        let (enemy, room) = (b.s("enemy1"), b.s("W1N1"));
        for s in &Section::ALL[..5] {
            b.section(s.key(), 0, &[]);
        }
        b.section("hostiles", 4, &[&[enemy, 40, 40, room]]);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "JS sent 5 sections, but Rust expects section \"hostiles\" next")]
    fn rejects_missing_section() {
        let mut b = SnapshotBuilder::new(1);
        for s in &Section::ALL[..5] {
            b.section(s.key(), 0, &[]);
        }
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "JS sends section \"labs\" that Rust does not decode")]
    fn rejects_extra_section() {
        let mut b = SnapshotBuilder::new(1);
        b.empty_sections_from(Section::Creeps)
            .section("labs", 8, &[]);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "string index 77 is outside the string table")]
    fn rejects_bad_string_index() {
        let mut b = SnapshotBuilder::new(1);
        let room = b.s("W1N1");
        b.section("creeps", 7, &[&[77, 1, 1, room, 0, 0, 0]])
            .empty_sections_from(Section::Spawns);
        decode_built(&b);
    }

    #[test]
    #[should_panic(expected = "expected a boolean (0 or 1), got 2")]
    fn rejects_bad_bool() {
        let mut b = SnapshotBuilder::new(1);
        let (bob, room) = (b.s("Bob"), b.s("W1N1"));
        b.section("creeps", 7, &[&[bob, 1, 1, room, 0, 0, 2]])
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
