//! `RawMemory` actions for public segments: <https://docs.screeps.com/api/#RawMemory>.
//!
//! The rest of `RawMemory` is done by the engine, do not call it yourself:
//! - `setActiveSegments`: JS calls it every tick with `load_segments` (src/bot/mod.rs);
//! - `segments`: read and write them with `ctx.segments`;
//! - `get` / `set`: `Memory`, with `ctx.memory`.

use crate::engine_not_touch::intent::{Arg, Intent, ObjRef};

fn raw_memory() -> ObjRef {
    ObjRef::path(&["RawMemory"])
}

fn ids(ids: &[u8]) -> Arg {
    ids.iter()
        .map(|&id| u32::from(id))
        .collect::<Vec<_>>()
        .into()
}

/// `RawMemory.setActiveForeignSegment(username, [id])`: ask for a public segment of another
/// player. From the next tick it is in `ctx.segments.foreign()`. `id: None` asks for the
/// player's default public segment. One foreign segment at a time.
/// <https://docs.screeps.com/api/#RawMemory.setActiveForeignSegment>
pub fn set_active_foreign_segment(username: &str, id: Option<u8>) -> Intent {
    Intent::new(
        raw_memory(),
        "setActiveForeignSegment",
        vec![username.into(), id.map(u32::from).into()],
    )
}

/// `RawMemory.setActiveForeignSegment(null)`: stop loading the foreign segment.
/// <https://docs.screeps.com/api/#RawMemory.setActiveForeignSegment>
pub fn clear_foreign_segment() -> Intent {
    Intent::new(raw_memory(), "setActiveForeignSegment", vec![Arg::Null])
}

/// `RawMemory.setPublicSegments(ids)`: your segments that other players can read. Replaces the
/// previous list: `&[]` makes them all private again.
/// <https://docs.screeps.com/api/#RawMemory.setPublicSegments>
pub fn set_public_segments(segment_ids: &[u8]) -> Intent {
    Intent::new(raw_memory(), "setPublicSegments", vec![ids(segment_ids)])
}

/// `RawMemory.setDefaultPublicSegment(id)`: the segment other players get when they ask for
/// none in particular. It must also be public (`set_public_segments`). `None` removes it.
/// <https://docs.screeps.com/api/#RawMemory.setDefaultPublicSegment>
pub fn set_default_public_segment(id: Option<u8>) -> Intent {
    let id = id.map_or(Arg::Null, |id| u32::from(id).into());
    Intent::new(raw_memory(), "setDefaultPublicSegment", vec![id])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_where_the_game_wants_it() {
        assert_eq!(clear_foreign_segment().args, vec![Arg::Null]);
        assert_eq!(set_default_public_segment(None).args, vec![Arg::Null]);
        assert_eq!(
            set_default_public_segment(Some(5)).args,
            vec![Arg::Num(5.0)]
        );
        assert_eq!(
            set_active_foreign_segment("Bob", None).args,
            vec![Arg::Str("Bob".into()), Arg::Undefined]
        );
        assert_eq!(
            set_public_segments(&[1, 2]).args,
            vec![Arg::List(vec![Arg::Num(1.0), Arg::Num(2.0)])]
        );
    }
}
