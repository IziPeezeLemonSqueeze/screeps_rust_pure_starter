//! State that survives across ticks and global resets.
//! It is saved as JSON in a memory segment every few ticks (js_src/persistence.js).
//!
//! Rules:
//! - key it by stable identities (creep name, object id), never by snapshot indexes;
//! - every field needs a default (`#[serde(default)]` below), so a state saved by
//!   an older version of the bot still loads;
//! - keep it small: a memory segment holds 100 KB.
//!
//! Example:
//!
//! ```ignore
//! pub struct BotState {
//!     pub creeps: HashMap<String, CreepMem>,
//! }
//! ```

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BotState {}
