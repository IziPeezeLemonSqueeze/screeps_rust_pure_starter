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
//! - `style` is a list of options of the shape's enum, with the keys of the official docs:
//!   `&[CircleOpt::Radius(0.5), CircleOpt::Stroke("#ff0000")]`. `&[]` draws with the defaults.
//! - Colors are text: `"#ff0000"`. In a room any web color works (`"red"` too); on the map
//!   only the `"#rrggbb"` form.
//! - Sizes and opacity are `f64`: write `1.0`, not `1`.
//!
//! Not here: `getSize`, `export` and `import`, which read (their result cannot reach Rust).

use super::{optional, JsOpt};
use crate::engine_not_touch::intent::{Arg, Intent, ObjRef};

fn num(v: impl Into<f64>) -> Arg {
    Arg::Num(v.into())
}

/// The `lineStyle` of a shape's border. Left out, the line is solid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineStyle {
    /// `"dashed"`
    Dashed,
    /// `"dotted"`
    Dotted,
}

impl LineStyle {
    pub fn value(self) -> &'static str {
        match self {
            LineStyle::Dashed => "dashed",
            LineStyle::Dotted => "dotted",
        }
    }
}

/// The `align` of a text, around its x. Left out, the text is centered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// `"center"`
    Center,
    /// `"left"`
    Left,
    /// `"right"`
    Right,
}

impl Align {
    pub fn value(self) -> &'static str {
        match self {
            Align::Center => "center",
            Align::Left => "left",
            Align::Right => "right",
        }
    }
}

/// Style of `line`, in a room and on the map. <https://docs.screeps.com/api/#RoomVisual.line>
#[derive(Debug, Clone, PartialEq)]
pub enum LineOpt<'a> {
    /// `width`: line width. Default 0.1.
    Width(f64),
    /// `color`: line color. Default `"#ffffff"` (white).
    Color(&'a str),
    /// `opacity`: from 0.0 (invisible) to 1.0. Default 0.5.
    Opacity(f64),
    /// `lineStyle`: dashed or dotted. Default solid.
    LineStyle(LineStyle),
}

impl JsOpt for LineOpt<'_> {
    fn entry(&self) -> (&'static str, Arg) {
        match self {
            LineOpt::Width(v) => ("width", num(*v)),
            LineOpt::Color(v) => ("color", (*v).into()),
            LineOpt::Opacity(v) => ("opacity", num(*v)),
            LineOpt::LineStyle(v) => ("lineStyle", v.value().into()),
        }
    }
}

/// Style of `circle`, in a room and on the map. <https://docs.screeps.com/api/#RoomVisual.circle>
#[derive(Debug, Clone, PartialEq)]
pub enum CircleOpt<'a> {
    /// `radius`: default 0.15 in a room, 10 on the map.
    Radius(f64),
    /// `fill`: color inside. Default `"#ffffff"` (white).
    Fill(&'a str),
    /// `opacity`: from 0.0 (invisible) to 1.0. Default 0.5.
    Opacity(f64),
    /// `stroke`: color of the border. Default none.
    Stroke(&'a str),
    /// `strokeWidth`: width of the border. Default 0.1 in a room, 0.5 on the map.
    StrokeWidth(f64),
    /// `lineStyle`: the border dashed or dotted. Default solid.
    LineStyle(LineStyle),
}

impl JsOpt for CircleOpt<'_> {
    fn entry(&self) -> (&'static str, Arg) {
        match self {
            CircleOpt::Radius(v) => ("radius", num(*v)),
            CircleOpt::Fill(v) => ("fill", (*v).into()),
            CircleOpt::Opacity(v) => ("opacity", num(*v)),
            CircleOpt::Stroke(v) => ("stroke", (*v).into()),
            CircleOpt::StrokeWidth(v) => ("strokeWidth", num(*v)),
            CircleOpt::LineStyle(v) => ("lineStyle", v.value().into()),
        }
    }
}

/// Style of `rect`, in a room and on the map. <https://docs.screeps.com/api/#RoomVisual.rect>
#[derive(Debug, Clone, PartialEq)]
pub enum RectOpt<'a> {
    /// `fill`: color inside. Default `"#ffffff"` (white).
    Fill(&'a str),
    /// `opacity`: from 0.0 (invisible) to 1.0. Default 0.5.
    Opacity(f64),
    /// `stroke`: color of the border. Default none.
    Stroke(&'a str),
    /// `strokeWidth`: width of the border. Default 0.1 in a room, 0.5 on the map.
    StrokeWidth(f64),
    /// `lineStyle`: the border dashed or dotted. Default solid.
    LineStyle(LineStyle),
}

impl JsOpt for RectOpt<'_> {
    fn entry(&self) -> (&'static str, Arg) {
        match self {
            RectOpt::Fill(v) => ("fill", (*v).into()),
            RectOpt::Opacity(v) => ("opacity", num(*v)),
            RectOpt::Stroke(v) => ("stroke", (*v).into()),
            RectOpt::StrokeWidth(v) => ("strokeWidth", num(*v)),
            RectOpt::LineStyle(v) => ("lineStyle", v.value().into()),
        }
    }
}

/// Style of `poly`, in a room and on the map, and of `MoveToOpt::VisualizePathStyle`.
/// <https://docs.screeps.com/api/#RoomVisual.poly>
#[derive(Debug, Clone, PartialEq)]
pub enum PolyOpt<'a> {
    /// `fill`: color inside the shape. Default none.
    Fill(&'a str),
    /// `opacity`: from 0.0 (invisible) to 1.0. Default 0.5.
    Opacity(f64),
    /// `stroke`: color of the line. Default `"#ffffff"` (white).
    Stroke(&'a str),
    /// `strokeWidth`: width of the line. Default 0.1 in a room, 0.5 on the map.
    StrokeWidth(f64),
    /// `lineStyle`: the line dashed or dotted. Default solid.
    LineStyle(LineStyle),
}

impl JsOpt for PolyOpt<'_> {
    fn entry(&self) -> (&'static str, Arg) {
        match self {
            PolyOpt::Fill(v) => ("fill", (*v).into()),
            PolyOpt::Opacity(v) => ("opacity", num(*v)),
            PolyOpt::Stroke(v) => ("stroke", (*v).into()),
            PolyOpt::StrokeWidth(v) => ("strokeWidth", num(*v)),
            PolyOpt::LineStyle(v) => ("lineStyle", v.value().into()),
        }
    }
}

/// Style of `text` in a room. On the map the text has other options: `map::TextOpt`.
/// <https://docs.screeps.com/api/#RoomVisual.text>
#[derive(Debug, Clone, PartialEq)]
pub enum TextOpt<'a> {
    /// `color`: text color. Default `"#ffffff"` (white).
    Color(&'a str),
    /// `font` as a number: the size, in tiles. For example 0.7.
    FontSize(f64),
    /// `font` as text: size and font together, for example `"0.7 serif"`,
    /// `"bold italic 1.5 Times New Roman"` or `"20px"` (pixels).
    Font(&'a str),
    /// `stroke`: color of the letters' outline. Default none.
    Stroke(&'a str),
    /// `strokeWidth`: width of the outline. Default 0.15.
    StrokeWidth(f64),
    /// `backgroundColor`: color of a box behind the text. Default none. With a box, the text
    /// is centered vertically on y (without, y is its baseline).
    BackgroundColor(&'a str),
    /// `backgroundPadding`: space between the text and the edge of its box. Default 0.3.
    BackgroundPadding(f64),
    /// `align`: the text centered on x, or starting / ending there. Default centered.
    Align(Align),
    /// `opacity`: from 0.0 (invisible) to 1.0. Default 1.0.
    Opacity(f64),
}

impl JsOpt for TextOpt<'_> {
    fn entry(&self) -> (&'static str, Arg) {
        match self {
            TextOpt::Color(v) => ("color", (*v).into()),
            TextOpt::FontSize(v) => ("font", num(*v)),
            TextOpt::Font(v) => ("font", (*v).into()),
            TextOpt::Stroke(v) => ("stroke", (*v).into()),
            TextOpt::StrokeWidth(v) => ("strokeWidth", num(*v)),
            TextOpt::BackgroundColor(v) => ("backgroundColor", (*v).into()),
            TextOpt::BackgroundPadding(v) => ("backgroundPadding", num(*v)),
            TextOpt::Align(v) => ("align", v.value().into()),
            TextOpt::Opacity(v) => ("opacity", num(*v)),
        }
    }
}

/// `room.visual.line(x1, y1, x2, y2, [style])`: draw a line.
/// <https://docs.screeps.com/api/#RoomVisual.line>
pub fn line(
    room: &str,
    x1: impl Into<f64>,
    y1: impl Into<f64>,
    x2: impl Into<f64>,
    y2: impl Into<f64>,
    style: &[LineOpt<'_>],
) -> Intent {
    Intent::new(
        ObjRef::room(room),
        "visual.line",
        vec![num(x1), num(y1), num(x2), num(y2), optional(style)],
    )
}

/// `room.visual.circle(x, y, [style])`: draw a circle centered on (x, y).
/// <https://docs.screeps.com/api/#RoomVisual.circle>
pub fn circle(room: &str, x: impl Into<f64>, y: impl Into<f64>, style: &[CircleOpt<'_>]) -> Intent {
    Intent::new(
        ObjRef::room(room),
        "visual.circle",
        vec![num(x), num(y), optional(style)],
    )
}

/// `room.visual.rect(x, y, width, height, [style])`: draw a rectangle with its top-left
/// corner at (x, y). To frame one tile, start at `x - 0.5, y - 0.5` with size 1.
/// <https://docs.screeps.com/api/#RoomVisual.rect>
pub fn rect(
    room: &str,
    x: impl Into<f64>,
    y: impl Into<f64>,
    width: impl Into<f64>,
    height: impl Into<f64>,
    style: &[RectOpt<'_>],
) -> Intent {
    Intent::new(
        ObjRef::room(room),
        "visual.rect",
        vec![num(x), num(y), num(width), num(height), optional(style)],
    )
}

/// `room.visual.poly(points, [style])`: draw a line through `points`, each an `(x, y)` pair.
/// <https://docs.screeps.com/api/#RoomVisual.poly>
pub fn poly(room: &str, points: &[(f64, f64)], style: &[PolyOpt<'_>]) -> Intent {
    let points = points
        .iter()
        .map(|&(x, y)| Arg::List(vec![num(x), num(y)]))
        .collect();
    Intent::new(
        ObjRef::room(room),
        "visual.poly",
        vec![Arg::List(points), optional(style)],
    )
}

/// `room.visual.text(text, x, y, [style])`: write `text` (emoji too), with its baseline at (x, y).
/// <https://docs.screeps.com/api/#RoomVisual.text>
pub fn text(
    room: &str,
    text: &str,
    x: impl Into<f64>,
    y: impl Into<f64>,
    style: &[TextOpt<'_>],
) -> Intent {
    Intent::new(
        ObjRef::room(room),
        "visual.text",
        vec![text.into(), num(x), num(y), optional(style)],
    )
}

/// `room.visual.clear()`: remove what this tick has drawn in the room so far.
/// <https://docs.screeps.com/api/#RoomVisual.clear>
pub fn clear(room: &str) -> Intent {
    Intent::new(ObjRef::room(room), "visual.clear", vec![])
}

/// `Game.map.visual`: drawing on the world map, in any room, visible or not.
/// Positions are `Pos` (whole tiles). Sizes are in tiles: a room is 50 wide.
/// The styles are those of room drawings, except for text (`TextOpt` here). Colors only in the
/// `"#rrggbb"` form. <https://docs.screeps.com/api/#Game-map-visual>
pub mod map {
    use super::{num, Align, CircleOpt, LineOpt, PolyOpt, RectOpt};
    use crate::{
        engine_not_touch::api::{optional, JsOpt},
        engine_not_touch::intent::{Arg, Intent, ObjRef},
        world::Pos,
    };

    fn visual() -> ObjRef {
        ObjRef::path(&["Game", "map", "visual"])
    }

    /// The `fontStyle` of a text on the map.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum FontStyle {
        /// `"normal"`
        Normal,
        /// `"italic"`
        Italic,
        /// `"oblique"`
        Oblique,
    }

    impl FontStyle {
        pub fn value(self) -> &'static str {
            match self {
                FontStyle::Normal => "normal",
                FontStyle::Italic => "italic",
                FontStyle::Oblique => "oblique",
            }
        }
    }

    /// The `fontVariant` of a text on the map.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum FontVariant {
        /// `"normal"`
        Normal,
        /// `"small-caps"`
        SmallCaps,
    }

    impl FontVariant {
        pub fn value(self) -> &'static str {
            match self {
                FontVariant::Normal => "normal",
                FontVariant::SmallCaps => "small-caps",
            }
        }
    }

    /// Style of `text` on the map. <https://docs.screeps.com/api/#Game.map-visual.text>
    #[derive(Debug, Clone, PartialEq)]
    pub enum TextOpt<'a> {
        /// `color`: text color. Default `"#ffffff"` (white).
        Color(&'a str),
        /// `fontFamily`: the font. Default `"sans-serif"`.
        FontFamily(&'a str),
        /// `fontSize`: the size, in tiles. Default 10.
        FontSize(f64),
        /// `fontStyle`: normal, italic or oblique.
        FontStyle(FontStyle),
        /// `fontVariant`: normal or small caps.
        FontVariant(FontVariant),
        /// `stroke`: color of the letters' outline. Default none.
        Stroke(&'a str),
        /// `strokeWidth`: width of the outline. Default 0.15.
        StrokeWidth(f64),
        /// `backgroundColor`: color of a box behind the text. Default none. With a box, the
        /// text is centered vertically on the position (without, it is its baseline).
        BackgroundColor(&'a str),
        /// `backgroundPadding`: space between the text and the edge of its box. Default 2.
        BackgroundPadding(f64),
        /// `align`: the text centered on the position, or starting / ending there.
        /// Default centered.
        Align(Align),
        /// `opacity`: from 0.0 (invisible) to 1.0. Default 0.5.
        Opacity(f64),
    }

    impl JsOpt for TextOpt<'_> {
        fn entry(&self) -> (&'static str, Arg) {
            match self {
                TextOpt::Color(v) => ("color", (*v).into()),
                TextOpt::FontFamily(v) => ("fontFamily", (*v).into()),
                TextOpt::FontSize(v) => ("fontSize", num(*v)),
                TextOpt::FontStyle(v) => ("fontStyle", v.value().into()),
                TextOpt::FontVariant(v) => ("fontVariant", v.value().into()),
                TextOpt::Stroke(v) => ("stroke", (*v).into()),
                TextOpt::StrokeWidth(v) => ("strokeWidth", num(*v)),
                TextOpt::BackgroundColor(v) => ("backgroundColor", (*v).into()),
                TextOpt::BackgroundPadding(v) => ("backgroundPadding", num(*v)),
                TextOpt::Align(v) => ("align", v.value().into()),
                TextOpt::Opacity(v) => ("opacity", num(*v)),
            }
        }
    }

    /// `Game.map.visual.line(pos1, pos2, [style])`: draw a line.
    /// <https://docs.screeps.com/api/#Game.map-visual.line>
    pub fn line(pos1: Pos<'_>, pos2: Pos<'_>, style: &[LineOpt<'_>]) -> Intent {
        Intent::new(
            visual(),
            "line",
            vec![pos1.into(), pos2.into(), optional(style)],
        )
    }

    /// `Game.map.visual.circle(pos, [style])`: draw a circle centered on `pos`.
    /// <https://docs.screeps.com/api/#Game.map-visual.circle>
    pub fn circle(pos: Pos<'_>, style: &[CircleOpt<'_>]) -> Intent {
        Intent::new(visual(), "circle", vec![pos.into(), optional(style)])
    }

    /// `Game.map.visual.rect(topLeftPos, width, height, [style])`: draw a rectangle.
    /// <https://docs.screeps.com/api/#Game.map-visual.rect>
    pub fn rect(
        top_left: Pos<'_>,
        width: impl Into<f64>,
        height: impl Into<f64>,
        style: &[RectOpt<'_>],
    ) -> Intent {
        Intent::new(
            visual(),
            "rect",
            vec![top_left.into(), num(width), num(height), optional(style)],
        )
    }

    /// `Game.map.visual.poly(points, [style])`: draw a line through `points`.
    /// <https://docs.screeps.com/api/#Game.map-visual.poly>
    pub fn poly(points: &[Pos<'_>], style: &[PolyOpt<'_>]) -> Intent {
        let points = points.iter().map(|&p| p.into()).collect();
        Intent::new(visual(), "poly", vec![Arg::List(points), optional(style)])
    }

    /// `Game.map.visual.text(text, pos, [style])`: write `text` (emoji too), with its baseline at `pos`.
    /// <https://docs.screeps.com/api/#Game.map-visual.text>
    pub fn text(text: &str, pos: Pos<'_>, style: &[TextOpt<'_>]) -> Intent {
        Intent::new(
            visual(),
            "text",
            vec![text.into(), pos.into(), optional(style)],
        )
    }

    /// `Game.map.visual.clear()`: remove what this tick has drawn on the map so far.
    /// <https://docs.screeps.com/api/#Game.map-visual.clear>
    pub fn clear() -> Intent {
        Intent::new(visual(), "clear", vec![])
    }
}
