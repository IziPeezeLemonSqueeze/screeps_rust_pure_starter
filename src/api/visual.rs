//! Drawing, visible only to you: room visuals (<https://docs.screeps.com/api/#RoomVisual>)
//! and, in `map`, map visuals (<https://docs.screeps.com/api/#Game-map-visual>).
//!
//! - A drawing lasts one tick: draw it again every tick you want to see it.
//! - The game adds no CPU cost besides serializing the shapes, but it takes at most
//!   500 KB per room and 1000 KB on the map per tick.
//! - Room visuals go to `Game.rooms[room].visual`, so the room must be visible. The game can
//!   also draw in rooms you cannot see (`new RoomVisual(name)`), but an intent cannot call a
//!   constructor: for those rooms, draw on the map.
//! - Room coordinates are tile centers: (10, 10) is the middle of tile x 10, y 10. They take
//!   whole numbers (`c.pos.x`) and fractions (`f64::from(c.pos.y) - 0.6`).
//! - `style` is an `Opts` with the keys listed on each function, for example
//!   `Opts::new().set("stroke", "#ff0000").set("lineStyle", "dashed")`.
//!   `lineStyle` is `"dashed"` or `"dotted"`; left out, the line is solid.
//!
//! Not here: `getSize`, `export` and `import`, which read (their result cannot reach Rust).

use crate::intent::{Arg, Intent, ObjRef, Opts};

fn num(v: impl Into<f64>) -> Arg {
    Arg::Num(v.into())
}

/// `room.visual.line(x1, y1, x2, y2, [style])`: draw a line.
/// `style` keys: `width` (0.1), `color` (`"#ffffff"`), `opacity` (0.5), `lineStyle`.
/// <https://docs.screeps.com/api/#RoomVisual.line>
pub fn line(
    room: &str,
    x1: impl Into<f64>,
    y1: impl Into<f64>,
    x2: impl Into<f64>,
    y2: impl Into<f64>,
    style: Option<Opts>,
) -> Intent {
    Intent::new(
        ObjRef::room(room),
        "visual.line",
        vec![num(x1), num(y1), num(x2), num(y2), style.into()],
    )
}

/// `room.visual.circle(x, y, [style])`: draw a circle centered on (x, y).
/// `style` keys: `radius` (0.15), `fill` (`"#ffffff"`), `opacity` (0.5), `stroke` (none),
/// `strokeWidth` (0.1), `lineStyle`. <https://docs.screeps.com/api/#RoomVisual.circle>
pub fn circle(room: &str, x: impl Into<f64>, y: impl Into<f64>, style: Option<Opts>) -> Intent {
    Intent::new(
        ObjRef::room(room),
        "visual.circle",
        vec![num(x), num(y), style.into()],
    )
}

/// `room.visual.rect(x, y, width, height, [style])`: draw a rectangle with its top-left
/// corner at (x, y). To frame one tile, start at `x - 0.5, y - 0.5` with size 1.
/// `style` keys: `fill` (`"#ffffff"`), `opacity` (0.5), `stroke` (none), `strokeWidth` (0.1),
/// `lineStyle`. <https://docs.screeps.com/api/#RoomVisual.rect>
pub fn rect(
    room: &str,
    x: impl Into<f64>,
    y: impl Into<f64>,
    width: impl Into<f64>,
    height: impl Into<f64>,
    style: Option<Opts>,
) -> Intent {
    Intent::new(
        ObjRef::room(room),
        "visual.rect",
        vec![num(x), num(y), num(width), num(height), style.into()],
    )
}

/// `room.visual.poly(points, [style])`: draw a line through `points`, each an `(x, y)` pair.
/// `style` keys: `fill` (none), `opacity` (0.5), `stroke` (`"#ffffff"`), `strokeWidth` (0.1),
/// `lineStyle`. <https://docs.screeps.com/api/#RoomVisual.poly>
pub fn poly(room: &str, points: &[(f64, f64)], style: Option<Opts>) -> Intent {
    let points = points
        .iter()
        .map(|&(x, y)| Arg::List(vec![num(x), num(y)]))
        .collect();
    Intent::new(
        ObjRef::room(room),
        "visual.poly",
        vec![Arg::List(points), style.into()],
    )
}

/// `room.visual.text(text, x, y, [style])`: write `text` (emoji too), with its baseline at (x, y).
/// `style` keys: `color` (`"#ffffff"`), `font` (a size such as `0.7`, or a string such as
/// `"bold 0.7 serif"`), `stroke` (none), `strokeWidth` (0.15), `backgroundColor` (none),
/// `backgroundPadding` (0.3), `align` (`"center"`, `"left"` or `"right"`), `opacity` (1).
/// <https://docs.screeps.com/api/#RoomVisual.text>
pub fn text(
    room: &str,
    text: &str,
    x: impl Into<f64>,
    y: impl Into<f64>,
    style: Option<Opts>,
) -> Intent {
    Intent::new(
        ObjRef::room(room),
        "visual.text",
        vec![text.into(), num(x), num(y), style.into()],
    )
}

/// `room.visual.clear()`: remove what this tick has drawn in the room so far.
/// <https://docs.screeps.com/api/#RoomVisual.clear>
pub fn clear(room: &str) -> Intent {
    Intent::new(ObjRef::room(room), "visual.clear", vec![])
}

/// `Game.map.visual`: drawing on the world map, in any room, visible or not.
/// Positions are `Pos` (whole tiles). Sizes are in tiles: a room is 50 wide.
/// <https://docs.screeps.com/api/#Game-map-visual>
pub mod map {
    use super::num;
    use crate::{
        intent::{Arg, Intent, ObjRef, Opts},
        world::Pos,
    };

    fn visual() -> ObjRef {
        ObjRef::path(&["Game", "map", "visual"])
    }

    /// `Game.map.visual.line(pos1, pos2, [style])`: draw a line.
    /// `style` keys: `width` (0.1), `color` (`"#ffffff"`), `opacity` (0.5), `lineStyle`.
    /// <https://docs.screeps.com/api/#Game.map-visual.line>
    pub fn line(pos1: Pos<'_>, pos2: Pos<'_>, style: Option<Opts>) -> Intent {
        Intent::new(
            visual(),
            "line",
            vec![pos1.into(), pos2.into(), style.into()],
        )
    }

    /// `Game.map.visual.circle(pos, [style])`: draw a circle centered on `pos`.
    /// `style` keys: `radius` (10), `fill` (`"#ffffff"`), `opacity` (0.5), `stroke` (none),
    /// `strokeWidth` (0.5), `lineStyle`. <https://docs.screeps.com/api/#Game.map-visual.circle>
    pub fn circle(pos: Pos<'_>, style: Option<Opts>) -> Intent {
        Intent::new(visual(), "circle", vec![pos.into(), style.into()])
    }

    /// `Game.map.visual.rect(topLeftPos, width, height, [style])`: draw a rectangle.
    /// `style` keys: `fill` (`"#ffffff"`), `opacity` (0.5), `stroke` (none), `strokeWidth` (0.5),
    /// `lineStyle`. <https://docs.screeps.com/api/#Game.map-visual.rect>
    pub fn rect(
        top_left: Pos<'_>,
        width: impl Into<f64>,
        height: impl Into<f64>,
        style: Option<Opts>,
    ) -> Intent {
        Intent::new(
            visual(),
            "rect",
            vec![top_left.into(), num(width), num(height), style.into()],
        )
    }

    /// `Game.map.visual.poly(points, [style])`: draw a line through `points`.
    /// `style` keys: `fill` (none), `opacity` (0.5), `stroke` (`"#ffffff"`), `strokeWidth` (0.5),
    /// `lineStyle`. <https://docs.screeps.com/api/#Game.map-visual.poly>
    pub fn poly(points: &[Pos<'_>], style: Option<Opts>) -> Intent {
        let points = points.iter().map(|&p| p.into()).collect();
        Intent::new(visual(), "poly", vec![Arg::List(points), style.into()])
    }

    /// `Game.map.visual.text(text, pos, [style])`: write `text` (emoji too), with its baseline at `pos`.
    /// `style` keys: `color` (`"#ffffff"`), `fontFamily` (`"sans-serif"`), `fontSize` (10),
    /// `fontStyle`, `fontVariant`, `stroke` (none), `strokeWidth` (0.15), `backgroundColor` (none),
    /// `backgroundPadding` (2), `align` (`"center"`, `"left"` or `"right"`), `opacity` (0.5).
    /// <https://docs.screeps.com/api/#Game.map-visual.text>
    pub fn text(text: &str, pos: Pos<'_>, style: Option<Opts>) -> Intent {
        Intent::new(
            visual(),
            "text",
            vec![text.into(), pos.into(), style.into()],
        )
    }

    /// `Game.map.visual.clear()`: remove what this tick has drawn on the map so far.
    /// <https://docs.screeps.com/api/#Game.map-visual.clear>
    pub fn clear() -> Intent {
        Intent::new(visual(), "clear", vec![])
    }
}
