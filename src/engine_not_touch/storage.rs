//! Memory segments and `Memory`, the way systems see them: `ctx.segments` and `ctx.memory`.
//!
//! Besides `Memory` (2 MB), the game keeps 100 memory segments, ids 0 to 99, of 100 KB each.
//! Both hold text: here it is JSON, which `read` turns into your own type and `save` writes back.
//!
//! Every tick, before the systems, JS sends what changed since it last did (js_src/persistence.js).
//! After the systems, JS writes what they saved, then asks the game for the segments of
//! `load_segments` (src/bot/mod.rs). Rust keeps its copy in the WASM heap; after a global reset
//! both sides start empty and JS sends everything again.

use std::collections::BTreeMap;

use serde::{de::DeserializeOwned, Serialize};

use crate::bot::STATE_SEGMENT;

/// The longest segment, in JS characters: the game refuses longer ones.
pub const SEGMENT_LIMIT: usize = 100 * 1024;
/// The longest `Memory`, in JS characters.
pub const MEMORY_LIMIT: usize = 2 * 1024 * 1024;
/// Segments loaded together, besides the one of `BotState`: the game loads 10 at most.
pub const MAX_LOADED: usize = 9;

// clippy: with the default 0 the check is always true, but STATE_SEGMENT can change
#[allow(clippy::absurd_extreme_comparisons)]
const _: () = assert!(
    STATE_SEGMENT <= 99,
    "STATE_SEGMENT (src/bot/mod.rs) must be from 0 to 99"
);

/// Length in JS characters (UTF-16 units), which is what the game counts.
fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `value` as JSON, or `None` with the reason in the console.
fn to_json<T: Serialize>(value: &T, what: &dyn Fn() -> String, limit: usize) -> Option<String> {
    let json = match serde_json::to_string(value) {
        Ok(json) => json,
        Err(e) => {
            log!("{} not saved: it cannot be written as JSON ({e})", what());
            return None;
        }
    };
    // a UTF-8 text never has more UTF-16 units than bytes: count only when it may be too long
    if json.len() > limit {
        let len = js_len(&json);
        if len > limit {
            log!(
                "{} not saved: {len} characters, the game takes at most {limit}",
                what()
            );
            return None;
        }
    }
    Some(json)
}

/// One memory segment loaded this tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    id: u8,
    text: String,
    saved: bool,
}

impl Segment {
    pub fn id(&self) -> u8 {
        self.id
    }

    /// The content as a `T`: `let stats: Stats = seg.read().unwrap_or_default();`.
    /// `None` when the segment is empty or does not hold a `T`.
    /// Every call decodes the JSON again: read once per tick.
    pub fn read<T: DeserializeOwned>(&self) -> Option<T> {
        serde_json::from_str(&self.text).ok()
    }

    /// Replaces the content with `value`, as JSON. JS writes it at the end of the tick.
    /// Returns `false`, and keeps the old content, when the JSON is longer than 100 KB:
    /// the reason is in the console.
    pub fn save<T: Serialize>(&mut self, value: &T) -> bool {
        let id = self.id;
        match to_json(value, &|| format!("segment {id}"), SEGMENT_LIMIT) {
            Some(json) => {
                self.text = json;
                self.saved = true;
                true
            }
            None => false,
        }
    }
}

/// A public segment of another player, asked for with `raw_memory::set_active_foreign_segment`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignSegment {
    pub username: String,
    pub id: u8,
    text: String,
}

impl ForeignSegment {
    /// The content as a `T`. `None` when it is empty or does not hold a `T`.
    pub fn read<T: DeserializeOwned>(&self) -> Option<T> {
        serde_json::from_str(&self.text).ok()
    }
}

/// The memory segments loaded this tick: `ctx.segments`.
#[derive(Debug, Default)]
pub struct Segments {
    loaded: BTreeMap<u8, Segment>,
    foreign: Option<ForeignSegment>,
}

impl Segments {
    /// Segment `id`, if it is loaded this tick. You choose the segments in `load_segments`
    /// (src/bot/mod.rs): one you add there is here from the next tick on.
    /// The segment of `BotState` is never here.
    pub fn get(&self, id: u8) -> Option<&Segment> {
        self.loaded.get(&id)
    }

    /// Like `get`, to change the segment with `save`:
    ///
    /// ```ignore
    /// if let Some(seg) = ctx.segments.get_mut(7) {
    ///     let mut stats: Stats = seg.read().unwrap_or_default();
    ///     stats.ticks += 1;
    ///     seg.save(&stats);
    /// }
    /// ```
    pub fn get_mut(&mut self, id: u8) -> Option<&mut Segment> {
        self.loaded.get_mut(&id)
    }

    /// The ids of the segments loaded this tick, smallest first.
    pub fn ids(&self) -> impl Iterator<Item = u8> + '_ {
        self.loaded.keys().copied()
    }

    /// The segment of another player, from the tick after `raw_memory::set_active_foreign_segment`.
    pub fn foreign(&self) -> Option<&ForeignSegment> {
        self.foreign.as_ref()
    }
}

/// The game's `Memory`: `ctx.memory`.
#[derive(Debug, Default)]
pub struct Memory {
    /// What JS sent: `None` while `LOAD_MEMORY` is false.
    text: Option<String>,
    saved: Option<String>,
}

impl Memory {
    /// All of `Memory` as a `T`: `let mem: MyMemory = ctx.memory.read().unwrap_or_default();`.
    /// `None` when `LOAD_MEMORY` (src/bot/mod.rs) is `false`, or `Memory` does not hold a `T`.
    /// Every call decodes all of `Memory`: read once per tick.
    pub fn read<T: DeserializeOwned>(&self) -> Option<T> {
        serde_json::from_str(self.text.as_deref()?).ok()
    }

    /// Replaces all of `Memory` with `value`, as JSON. JS writes it after the systems, before
    /// the intents run. Returns `false`, and changes nothing, when the JSON is longer than 2 MB:
    /// the reason is in the console.
    ///
    /// The keys that `value` does not have are gone, `Memory.creeps` too, where `moveTo` keeps
    /// its paths. To keep them, read and save a type that holds them all.
    pub fn save<T: Serialize>(&mut self, value: &T) -> bool {
        match to_json(value, &|| "Memory".to_owned(), MEMORY_LIMIT) {
            Some(json) => {
                if self.text.is_some() {
                    self.text = Some(json.clone());
                }
                self.saved = Some(json);
                true
            }
            None => false,
        }
    }
}

/// Segments and `Memory`, kept by the engine between ticks (src/engine_not_touch/wasm.rs).
#[derive(Debug, Default)]
pub struct Storage {
    pub segments: Segments,
    pub memory: Memory,
    to_load: Vec<u8>,
}

impl Storage {
    // ---- From JS, before the systems

    /// Segment `id` is loaded with `text`: new, or changed since JS last sent it.
    pub fn segment_in(&mut self, id: u8, text: String) {
        let segment = Segment {
            id,
            text,
            saved: false,
        };
        self.segments.loaded.insert(id, segment);
    }

    /// The segments loaded this tick: Rust forgets the others.
    pub fn segments_loaded(&mut self, ids: &[u8]) {
        self.segments.loaded.retain(|id, _| ids.contains(id));
    }

    /// The foreign segment, new or changed. `None`: there is none this tick.
    pub fn foreign_in(&mut self, foreign: Option<(String, u8, String)>) {
        self.segments.foreign =
            foreign.map(|(username, id, text)| ForeignSegment { username, id, text });
    }

    /// `Memory`, new or changed (only with `LOAD_MEMORY`).
    pub fn memory_in(&mut self, text: String) {
        self.memory.text = Some(text);
    }

    // ---- To JS, after the systems

    /// The segments to load for the next tick, from `load_segments` (src/bot/mod.rs).
    /// Ids over 99 and ids past the ninth are left out, with a line in the console.
    pub fn set_to_load(&mut self, ids: Vec<u8>) {
        let mut list = Vec::with_capacity(ids.len());
        for id in ids {
            if id > 99 {
                log!("load_segments: segment {id} left out, ids go from 0 to 99");
            } else if id == STATE_SEGMENT || list.contains(&id) {
                // BotState's segment is always loaded; a repeated id changes nothing
            } else if list.len() == MAX_LOADED {
                log!(
                    "load_segments: segment {id} left out, at most {MAX_LOADED} segments \
                     besides the one of BotState"
                );
            } else {
                list.push(id);
            }
        }
        self.to_load = list;
    }

    /// What JS passes to `RawMemory.setActiveSegments`: `BotState`'s segment first.
    pub fn to_load(&self) -> Vec<u8> {
        let mut ids = vec![STATE_SEGMENT];
        ids.extend(&self.to_load);
        ids
    }

    /// The segments saved this tick, as (id, JSON).
    pub fn take_segment_saves(&mut self) -> Vec<(u8, String)> {
        let mut saves = Vec::new();
        for seg in self.segments.loaded.values_mut() {
            if seg.saved {
                seg.saved = false;
                saves.push((seg.id, seg.text.clone()));
            }
        }
        saves
    }

    /// `Memory` saved this tick, as JSON.
    pub fn take_memory_save(&mut self) -> Option<String> {
        self.memory.saved.take()
    }

    // ---- For tests: `run_with(&[&MySystem], &world, &mut state, &mut storage)`

    /// Segment `id` loaded with `json`.
    pub fn with_segment(mut self, id: u8, json: &str) -> Self {
        self.segment_in(id, json.to_owned());
        self
    }

    /// `Memory` loaded with `json`, as with `LOAD_MEMORY = true`.
    pub fn with_memory(mut self, json: &str) -> Self {
        self.memory_in(json.to_owned());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine_not_touch::log;
    use serde::Deserialize;

    #[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
    struct Stats {
        ticks: u32,
    }

    #[test]
    fn segments_are_read_and_saved_as_json() {
        let mut storage = Storage::default().with_segment(7, r#"{"ticks":4}"#);
        let seg = storage.segments.get_mut(7).unwrap();
        let mut stats: Stats = seg.read().unwrap();
        assert_eq!(stats.ticks, 4);
        stats.ticks += 1;
        assert!(seg.save(&stats));
        assert_eq!(
            seg.read::<Stats>().unwrap().ticks,
            5,
            "read after save sees the new value"
        );
        assert_eq!(
            storage.take_segment_saves(),
            vec![(7, r#"{"ticks":5}"#.to_owned())]
        );
        assert!(storage.take_segment_saves().is_empty(), "written once");
    }

    #[test]
    fn empty_or_other_content_reads_as_none() {
        let storage = Storage::default()
            .with_segment(1, "")
            .with_segment(2, "not json");
        assert_eq!(storage.segments.get(1).unwrap().read::<Stats>(), None);
        assert_eq!(storage.segments.get(2).unwrap().read::<Stats>(), None);
        assert!(storage.segments.get(3).is_none(), "not loaded");
    }

    #[test]
    fn segments_not_loaded_anymore_are_dropped() {
        let mut storage = Storage::default()
            .with_segment(3, "{}")
            .with_segment(7, "{}");
        storage.segments_loaded(&[7]);
        assert_eq!(storage.segments.ids().collect::<Vec<_>>(), [7]);
    }

    #[test]
    fn a_segment_over_100_kb_is_not_saved() {
        log::take();
        let mut storage = Storage::default().with_segment(7, "{}");
        let seg = storage.segments.get_mut(7).unwrap();
        assert!(
            !seg.save(&"x".repeat(SEGMENT_LIMIT)),
            "with the quotes it is 2 too long"
        );
        assert_eq!(
            seg.read::<serde_json::Value>().unwrap(),
            serde_json::json!({})
        );
        assert!(storage.take_segment_saves().is_empty());
        assert!(log::take()[0].starts_with("segment 7 not saved: 102402 characters"));
    }

    #[test]
    fn js_length_counts_utf16_units() {
        let long = "è".repeat(SEGMENT_LIMIT); // 2 bytes, 1 unit each
        assert_eq!(js_len(&long), SEGMENT_LIMIT);
        let emoji = "🙂".repeat(SEGMENT_LIMIT / 2 + 1); // 4 bytes, 2 units each
        assert_eq!(js_len(&emoji), SEGMENT_LIMIT + 2);
    }

    #[test]
    fn segments_to_load_are_checked() {
        log::take();
        let free: Vec<u8> = (0..=99).filter(|&id| id != STATE_SEGMENT).collect();
        let mut storage = Storage::default();
        let mut ids = vec![STATE_SEGMENT, 120, free[0], free[0]];
        ids.extend(&free[1..12]); // 11 more: 8 fit
        storage.set_to_load(ids);
        let mut expected = vec![STATE_SEGMENT, free[0]];
        expected.extend(&free[1..9]);
        assert_eq!(
            storage.to_load(),
            expected,
            "BotState's segment first, then 9 at most"
        );
        let lines = log::take();
        assert_eq!(lines.len(), 4, "{lines:?}"); // 120 and the last 3
        assert!(lines[0].contains("segment 120 left out"));
    }

    #[test]
    fn memory_is_read_and_saved_whole() {
        let mut storage = Storage::default().with_memory(r#"{"ticks":1,"creeps":{}}"#);
        let mut stats: Stats = storage.memory.read().unwrap();
        stats.ticks += 1;
        assert!(storage.memory.save(&stats));
        assert_eq!(storage.memory.read::<Stats>().unwrap().ticks, 2);
        assert_eq!(
            storage.take_memory_save().as_deref(),
            Some(r#"{"ticks":2}"#)
        );
        assert_eq!(storage.take_memory_save(), None);
    }

    #[test]
    fn memory_is_not_read_when_off_but_can_be_saved() {
        let mut storage = Storage::default();
        assert_eq!(storage.memory.read::<Stats>(), None);
        assert!(storage.memory.save(&Stats { ticks: 9 }));
        assert_eq!(storage.memory.read::<Stats>(), None, "still not read");
        assert_eq!(
            storage.take_memory_save().as_deref(),
            Some(r#"{"ticks":9}"#)
        );
    }

    #[test]
    fn foreign_segment_comes_and_goes() {
        let mut storage = Storage::default();
        storage.foreign_in(Some(("Bob".into(), 4, r#"{"ticks":3}"#.into())));
        let f = storage.segments.foreign().unwrap();
        assert_eq!((f.username.as_str(), f.id), ("Bob", 4));
        assert_eq!(f.read::<Stats>().unwrap().ticks, 3);
        storage.foreign_in(None);
        assert!(storage.segments.foreign().is_none());
    }
}
