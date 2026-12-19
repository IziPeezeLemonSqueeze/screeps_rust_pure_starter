//! Everything your bot code needs, in one line at the top of each file in src/bot/:
//!
//! ```ignore
//! use crate::prelude::*;
//! ```
//!
//! - the game data: `World`, `Section`, `Pos`, `closest`, `Creep`, `Store`...;
//! - the actions: `creep`, `spawn`, `tower`, `visual`... and their options (`MoveToOpt`...);
//! - the game constants: `Part`, `ResourceType`, `StructureType`, `body_cost`...;
//! - `System`, `Ctx`, `run`, `Intent`, `ObjRef` (with `Arg` and `Opts`) and `BotState`;
//! - memory segments and `Memory`: `Segment`, `Memory`... and `Storage` with `run_with`, for tests.
//!
//! Your own types are not here: import them from their file,
//! such as `use crate::bot::state::Role;`. `log!` needs no import.

pub use super::api::visual::{Align, CircleOpt, LineOpt, LineStyle, PolyOpt, RectOpt, TextOpt};
pub use super::api::*;
pub use super::intent::{Arg, Intent, ObjRef, Opts};
pub use super::storage::{ForeignSegment, Memory, Segment, Segments, Storage};
pub use super::system::{run, run_with, Ctx, System};
pub use crate::bot::state::BotState;
pub use crate::world::*;
