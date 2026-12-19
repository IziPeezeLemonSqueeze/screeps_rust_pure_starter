//! WASM entry points. This is the only file that knows about `wasm_bindgen`.
//!
//! Every tick JS calls `tick`, then `tickStrings` and `takeLog`.
//! After a global reset it calls `init` once; every few ticks it calls `save`.
//! Around `tick`, js_src/persistence.js moves the memory segments and `Memory`:
//! before it what changed in the game (`segmentIn`, `segmentsLoaded`, `foreignIn`, `memoryIn`),
//! after it what the systems saved (`takeMemory`, `takeSegments`) and `segmentsToLoad`.

use std::cell::RefCell;

use wasm_bindgen::prelude::*;

use super::{log, protocol, storage::Storage, system};
use crate::bot::{self, state::BotState, STATE_SEGMENT};

thread_local! {
    // Lives in the WASM heap: kept between ticks, lost on global reset.
    static STATE: RefCell<BotState> = RefCell::new(BotState::default());
    // Segments and Memory as JS last sent them. Lost on global reset too: JS then sends all again.
    static STORAGE: RefCell<Storage> = RefCell::new(Storage::default());
    // Output string table of the last tick, read once by `tickStrings`.
    static OUT_STRINGS: RefCell<String> = const { RefCell::new(String::new()) };
}

#[wasm_bindgen]
extern "C" {
    // main.js points console.error to its own function (console.log + Game.notify).
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(msg: &str);
}

/// Runs once, when JS instantiates the module: Rust panics become readable
/// messages in the game console. This and `log!` are the only output from Rust.
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| console_error(&log::panic_report(info))));
}

/// Restores the state after a global reset. `blob` is the content of the state segment.
/// Returns an error message when `blob` is not empty and cannot be loaded:
/// the state then starts empty.
#[wasm_bindgen]
pub fn init(blob: &str) -> Option<String> {
    let (state, error) = if blob.is_empty() {
        (BotState::default(), None)
    } else {
        match serde_json::from_str(blob) {
            Ok(state) => (state, None),
            Err(e) => (BotState::default(), Some(e.to_string())),
        }
    };
    STATE.with(|s| *s.borrow_mut() = state);
    error
}

/// The state as JSON, to store in the memory segment.
#[wasm_bindgen]
pub fn save() -> String {
    STATE.with(|s| match serde_json::to_string(&*s.borrow()) {
        Ok(json) => json,
        Err(e) => {
            panic!("BotState cannot be saved as JSON: {e}. Map keys must be strings or numbers.")
        }
    })
}

/// `STATE_SEGMENT` (src/bot/mod.rs): the segment that holds `BotState`.
#[wasm_bindgen(js_name = stateSegment)]
pub fn state_segment() -> u8 {
    STATE_SEGMENT
}

/// `LOAD_MEMORY` (src/bot/mod.rs): whether JS sends `Memory`.
#[wasm_bindgen(js_name = loadMemory)]
pub fn load_memory() -> bool {
    bot::LOAD_MEMORY
}

/// Before `tick`: segment `id` is loaded with `text`, new or changed since the last call.
#[wasm_bindgen(js_name = segmentIn)]
pub fn segment_in(id: u8, text: String) {
    STORAGE.with(|s| s.borrow_mut().segment_in(id, text));
}

/// Before `tick`: the ids of the segments loaded this tick. Rust forgets the others.
#[wasm_bindgen(js_name = segmentsLoaded)]
pub fn segments_loaded(ids: &[u8]) {
    STORAGE.with(|s| s.borrow_mut().segments_loaded(ids));
}

/// Before `tick`: the foreign segment, new or changed. `username` undefined: there is none.
#[wasm_bindgen(js_name = foreignIn)]
pub fn foreign_in(username: Option<String>, id: u8, text: String) {
    let foreign = username.map(|name| (name, id, text));
    STORAGE.with(|s| s.borrow_mut().foreign_in(foreign));
}

/// Before `tick`: `Memory`, new or changed (only with `LOAD_MEMORY`).
#[wasm_bindgen(js_name = memoryIn)]
pub fn memory_in(text: String) {
    STORAGE.with(|s| s.borrow_mut().memory_in(text));
}

/// After `tick`: the new `Memory`, if a system saved it.
#[wasm_bindgen(js_name = takeMemory)]
pub fn take_memory() -> Option<String> {
    STORAGE.with(|s| s.borrow_mut().take_memory_save())
}

/// After `tick`: the segments saved this tick, as "id\0json\0id\0json".
/// The JSON of `serde_json` never contains a '\0' character: it writes it as "\u0000".
#[wasm_bindgen(js_name = takeSegments)]
pub fn take_segments() -> String {
    let saves = STORAGE.with(|s| s.borrow_mut().take_segment_saves());
    let parts: Vec<String> = saves
        .into_iter()
        .flat_map(|(id, json)| [id.to_string(), json])
        .collect();
    parts.join("\0")
}

/// After `tick`: the segments for `RawMemory.setActiveSegments`, `STATE_SEGMENT` first.
#[wasm_bindgen(js_name = segmentsToLoad)]
pub fn segments_to_load() -> Vec<u8> {
    STORAGE.with(|s| s.borrow().to_load())
}

/// One game tick: snapshot in, intents out. Call `tickStrings` right after.
#[wasm_bindgen]
pub fn tick(snapshot: &[u32], strings: &str) -> Vec<u32> {
    let strings: Vec<&str> = strings.split('\0').collect();
    let world = protocol::decode(snapshot, &strings);
    let intents = STATE.with(|s| {
        STORAGE.with(|st| {
            let (state, storage) = (&mut *s.borrow_mut(), &mut *st.borrow_mut());
            let systems = bot::systems(state, &world);
            let intents = system::run_with(&systems, &world, state, storage);
            storage.set_to_load(bot::load_segments(state, &world));
            intents
        })
    });
    let out = protocol::encode(&intents);
    OUT_STRINGS.with(|o| *o.borrow_mut() = out.strings.join("\0"));
    out.buf
}

/// Strings referenced by the intents of the last `tick`, joined by '\0'.
#[wasm_bindgen(js_name = tickStrings)]
pub fn tick_strings() -> String {
    OUT_STRINGS.with(|o| std::mem::take(&mut *o.borrow_mut()))
}

/// Lines written with `log!` since the last call, joined by '\n'.
#[wasm_bindgen(js_name = takeLog)]
pub fn take_log() -> String {
    log::take().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{engine_not_touch::protocol::testing::SnapshotBuilder, world::Section};

    #[test]
    fn state_loads_saves_and_reports_bad_data() {
        let empty = serde_json::to_string(&BotState::default()).unwrap();
        assert_eq!(init(""), None);
        assert_eq!(save(), empty);
        assert_eq!(init(r#"{"unknown_field": 1}"#), None); // old fields are ignored
        assert_eq!(save(), empty);

        let error = init("not json").expect("bad data is reported");
        assert!(error.contains("expected"), "{error}");
        assert_eq!(save(), empty, "bad data leaves an empty state");
    }

    #[test]
    fn full_tick_through_buffers() {
        init("");
        let mut b = SnapshotBuilder::new(100);
        b.empty_sections_from(Section::Creeps);
        let out = tick(&b.buf, &b.strings.join("\0"));
        assert!(out.is_empty(), "the starter has no systems: no intents");
        assert_eq!(tick_strings(), "");
    }

    #[test]
    fn segments_and_memory_through_the_entry_points() {
        init("");
        segment_in(7, "{}".into());
        segment_in(8, "{}".into());
        segments_loaded(&[7]);
        STORAGE.with(|s| {
            let mut s = s.borrow_mut();
            assert_eq!(s.segments.ids().collect::<Vec<_>>(), [7]);
            s.segments.get_mut(7).unwrap().save(&[1, 2]);
            s.memory.save(&"m");
        });
        assert_eq!(take_segments(), "7\0[1,2]");
        assert_eq!(take_segments(), "");
        assert_eq!(take_memory().as_deref(), Some("\"m\""));
        assert_eq!(take_memory(), None);

        let mut b = SnapshotBuilder::new(100);
        b.empty_sections_from(Section::Creeps);
        tick(&b.buf, &b.strings.join("\0"));
        // the state segment first, then those of load_segments (src/bot/mod.rs), whatever they are
        assert_eq!(segments_to_load()[0], STATE_SEGMENT);
    }

    #[test]
    fn log_lines_reach_js() {
        log::take();
        log!("hello {}", 42);
        assert_eq!(take_log(), "hello 42");
        assert_eq!(take_log(), "");
    }
}
