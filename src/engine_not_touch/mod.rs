//! The machinery that connects the game (JS) to your bot (Rust). Your bot does not
//! need to change these files: it uses them through `crate::prelude`.
//!
//! - `wasm`: the functions JS calls every tick.
//! - `protocol`: reads the snapshot into `World` and writes the intents.
//! - `system`: `System`, `Ctx` and the loop that runs the systems of the tick.
//! - `storage`: memory segments and `Memory` (`ctx.segments`, `ctx.memory`).
//! - `intent`: `Intent` and `ObjRef`, the orders for JS.
//! - `api`: one function for every action of the game.
//! - `log`: the `log!` macro.

// First: `log!` is then usable in every module below and in the rest of the crate.
#[macro_use]
pub mod log;

pub mod api;
pub mod intent;
pub mod prelude;
pub mod protocol;
pub mod storage;
pub mod system;
pub mod wasm;
