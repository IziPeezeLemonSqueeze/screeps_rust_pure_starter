//! `Flag` actions: <https://docs.screeps.com/api/#Flag>.
//! The first argument is the flag, usually `ObjRef::flag(name)`.

use super::constants::Color;
use crate::engine_not_touch::intent::{Intent, ObjRef, Place};

/// `flag.remove()`: remove the flag. <https://docs.screeps.com/api/#Flag.remove>
pub fn remove(flag: ObjRef) -> Intent {
    Intent::new(flag, "remove", vec![])
}

/// `flag.setColor(color, [secondaryColor])`: set the flag's colors.
/// <https://docs.screeps.com/api/#Flag.setColor>
pub fn set_color(flag: ObjRef, color: Color, secondary_color: Option<Color>) -> Intent {
    Intent::new(flag, "setColor", vec![color.into(), secondary_color.into()])
}

/// `flag.setPosition(pos)`: move the flag. <https://docs.screeps.com/api/#Flag.setPosition>
pub fn set_position(flag: ObjRef, at: impl Place) -> Intent {
    Intent::new(flag, "setPosition", vec![at.into()])
}
