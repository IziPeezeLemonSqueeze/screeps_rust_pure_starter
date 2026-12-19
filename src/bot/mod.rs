//! Your bot: one `System` per file in this folder, listed in `ALL`.
//! What it remembers between ticks is in state.rs. Complete examples are in docs/examples.

pub mod state;

use crate::prelude::*;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[];

/// The systems to run this tick, in order. The engine calls it every tick, before them.
/// By default all of `ALL`. Change it to choose them with some logic, for example towers and
/// defenders only when there are enemies (example 04).
pub fn systems(_state: &BotState, _world: &World) -> Vec<&'static dyn System> {
    ALL.to_vec()
}

// ---- The game's memory: docs/reference.md, "Memory segments" and "The game's Memory".

/// The memory segment that holds `BotState`, from 0 to 99. It is always loaded, and it is not
/// in `ctx.segments`. If you change it, the bot starts with an empty state (the old one stays
/// in the old segment): choose a segment you use for nothing else.
pub const STATE_SEGMENT: u8 = 0;

/// `true`: `ctx.memory.read()` gives the game's `Memory`. It costs CPU on every tick that
/// `Memory` changes, more with a bigger `Memory`. `ctx.memory.save()` works either way.
pub const LOAD_MEMORY: bool = false;

/// The memory segments to load, besides `STATE_SEGMENT`, which is always loaded. The engine
/// calls it every tick, after `ALL`: a segment you add is in `ctx.segments` from the next tick
/// on, one you take out leaves it. At most 9 ids, from 0 to 99. Each loaded segment costs CPU
/// on the ticks its content changes.
pub fn load_segments(_state: &BotState, _world: &World) -> Vec<u8> {
    vec![]
}
