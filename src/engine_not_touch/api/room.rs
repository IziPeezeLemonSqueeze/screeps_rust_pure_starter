//! `Room` actions: <https://docs.screeps.com/api/#Room>.
//! The first argument is the room, usually `ObjRef::room(name)` (it must be visible).
//!
//! `RoomPosition.createConstructionSite` and `RoomPosition.createFlag` are the same
//! calls: use these functions with a position.

use super::constants::{Color, StructureType};
use crate::engine_not_touch::intent::{Intent, ObjRef, Place};

/// `room.createConstructionSite(pos, structureType, [name])`: create a construction site.
/// `name` is only for spawns. <https://docs.screeps.com/api/#Room.createConstructionSite>
pub fn create_construction_site(
    room: ObjRef,
    at: impl Place,
    structure_type: StructureType,
    name: Option<&str>,
) -> Intent {
    Intent::new(
        room,
        "createConstructionSite",
        vec![at.into(), structure_type.into(), name.into()],
    )
}

/// `room.createFlag(pos, [name], [color], [secondaryColor])`: create a flag.
/// `name: None` gets a random name. <https://docs.screeps.com/api/#Room.createFlag>
pub fn create_flag(
    room: ObjRef,
    at: impl Place,
    name: Option<&str>,
    color: Option<Color>,
    secondary_color: Option<Color>,
) -> Intent {
    Intent::new(
        room,
        "createFlag",
        vec![at.into(), name.into(), color.into(), secondary_color.into()],
    )
}
