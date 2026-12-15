//! WASM entry points. This is the only file that knows about `wasm_bindgen`.
//!
//! Every tick JS calls `tick`, then `tickStrings` and `takeLog`.
//! After a global reset it calls `init` once; every few ticks it calls `save`.

#[macro_use]
pub mod log;

pub mod api;
pub mod engine;
pub mod intent;
pub mod protocol;
pub mod state;
pub mod systems;
pub mod world;

use std::cell::RefCell;

use wasm_bindgen::prelude::*;

use state::BotState;

thread_local! {
    // Lives in the WASM heap: kept between ticks, lost on global reset.
    static STATE: RefCell<BotState> = RefCell::new(BotState::default());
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

/// One game tick: snapshot in, intents out. Call `tickStrings` right after.
#[wasm_bindgen]
pub fn tick(snapshot: &[u32], strings: &str) -> Vec<u32> {
    let strings: Vec<&str> = strings.split('\0').collect();
    let world = protocol::decode(snapshot, &strings);
    let intents = STATE.with(|s| engine::run(systems::ALL, &world, &mut s.borrow_mut()));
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
    use crate::{protocol::testing::SnapshotBuilder, world::Section};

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
    fn log_lines_reach_js() {
        log::take();
        log!("hello {}", 42);
        assert_eq!(take_log(), "hello 42");
        assert_eq!(take_log(), "");
    }
}
