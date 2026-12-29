//! LaTeX maths, typeset the way TeX does it (The TeXbook, appendix G) with an OpenType maths
//! font: source in, positioned glyphs and rules out. The renderer draws them.
//!
//! Input is untrusted. Source length, nesting, node, cell and output counts are all bounded,
//! and anything unrecognised fails the whole formula, so the caller shows the source instead.

pub mod delimit;
pub mod font;
mod layout;
mod parse;
mod symbols;

/// The longest source typeset, in bytes.
pub const MAX_SOURCE: usize = 4096;

/// One thing to draw. Lengths are in em of the surrounding text; `x` runs right from the
/// piece's left edge and `y` UP from its baseline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    /// Glyph `id` of the maths font at `scale` times the text size, its origin at (`x`, `y`).
    Glyph { id: u16, x: f32, y: f32, scale: f32, color: Option<u32> },
    /// A filled rectangle, (`x`, `y`) its bottom left.
    Rect { x: f32, y: f32, w: f32, h: f32, color: Option<u32> },
    /// A straight stroke.
    Line { x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, color: Option<u32> },
}

/// A run that never breaks across lines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Piece {
    pub width: f32,
    /// Height above the baseline.
    pub ascent: f32,
    /// Depth below it.
    pub descent: f32,
    /// Space before the piece, dropped when it starts a line.
    pub space: f32,
    pub ops: Vec<Op>,
}

/// A formula as the runs a line may break between: after a relation or a binary operator, as
/// TeX breaks inline maths.
#[derive(Clone, Debug, PartialEq)]
pub struct Formula {
    pub pieces: Vec<Piece>,
}

/// Typesets `source` (the text between the dollars). `None` when it isn't maths this
/// understands, or asks for more than the limits allow.
pub fn typeset(source: &str, display: bool) -> Option<Formula> {
    let nodes = parse::parse(source)?;
    layout::layout(&nodes, display)
}
