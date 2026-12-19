//! The crate root: three folders.
//!
//! - `bot` (src/bot/): your bot. Its systems, `ALL`, `systems` and `BotState`.
//! - `world` (src/world/): the game data that Rust reads every tick.
//! - `engine_not_touch` (src/engine_not_touch/): the machinery between JS and Rust.
//!
//! In your files, one line imports everything you need: `use crate::prelude::*;`.

// First: the `log!` macro, declared in the engine, is then usable in `bot` and `world`.
#[macro_use]
pub mod engine_not_touch;

pub mod bot;
pub mod world;

pub use engine_not_touch::prelude;
