//! Your bot: one `System` per file in this folder, listed in `ALL`.
//! What it remembers between ticks is in state.rs. Complete examples are in docs/examples.

pub mod state;

use crate::prelude::*;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[];
