//! Your bot logic: one `System` per file, listed in `ALL`.
//! Complete examples are in docs/examples.

use crate::engine::System;

/// Execution order for every tick. Earlier systems push their intents first.
pub const ALL: &[&dyn System] = &[];
