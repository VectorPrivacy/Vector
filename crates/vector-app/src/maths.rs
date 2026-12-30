//! LaTeX maths in messages: `vector-maths` typesets it, and this draws the pieces as atoms of
//! an `Inline` paragraph. The maths font is unpacked and registered when the first formula is
//! painted, so a session with no maths never pays for it.

use std::borrow::Cow;
use std::rc::Rc;

use gpui::{App, Bounds, FontId, GlyphId, Hsla, PathBuilder, Pixels, Point, SharedString, UnderlineStyle, Window, point, px};
use vector_maths::{Formula, Op, Piece};

use crate::inline::{Atom, Kind, Look};

/// Formulas one message typesets; any past it show as their source.
pub const MAX_PER_MESSAGE: u32 = 64;

/// One run of a formula, which a line never splits.
pub struct Run {
    formula: Rc<Formula>,
    index: usize,
    /// On a line of its own.
    display: bool,
    pub look: Look,
    pub kind: Kind,
    /// The formula's source, on its first run: what copying it gives back.
    pub alt: SharedString,
    /// A colour for each glyph, from a text effect over the formula.
    paint: Option<Rc<[Hsla]>>,
}

impl Run {
    pub fn piece(&self) -> &Piece {
        &self.formula.pieces[self.index]
    }

    pub fn first(&self) -> bool {
        self.index == 0
    }

    /// Whether the formula this run belongs to takes its own line, and this is its end.
    pub fn display(&self) -> (bool, bool) {
        (self.display, self.index + 1 == self.formula.pieces.len())
    }

    pub fn width(&self) -> f32 {
        self.piece().width * self.look.size
    }

    /// The space before this run, dropped when it starts a line.
    pub fn space(&self) -> f32 {
        self.piece().space * self.look.size
    }

    /// How much a run squeezed into `width` is scaled down.
    pub fn fit(&self, width: f32) -> f32 {
        let natural = self.width();
        if natural > width && natural > 0. { width / natural } else { 1. }
    }

    /// Height above and depth below the baseline, at `fit`, with a hair of air.
    pub fn extent(&self, fit: f32) -> (f32, f32) {
        let em = self.look.size * fit;
        // A formula on its own line stands clear of the lines around it.
        let air = if self.display { self.look.size * 0.25 } else { 1.5 };
        (self.piece().ascent * em + air + self.look.rise, self.piece().descent * em + air - self.look.rise)
    }

    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Run>() + self.alt.len() + std::mem::size_of_val(&self.piece().ops[..])
    }

    /// Draws the run with its baseline's left end at `origin`. `color` overrides the look's.
    pub fn paint(&self, origin: Point<Pixels>, fit: f32, color: Option<Hsla>, opacity: f32, window: &mut Window, cx: &mut App) {
        let Some(font) = font(window, cx) else { return };
        let em = self.look.size * fit;
        let base = color.unwrap_or(self.look.color);
        let ink = |own: Option<u32>, painted: Option<Hsla>| {
            let c = own.map(crate::theme::c).or(painted).unwrap_or(base);
            Hsla { a: c.a * base.a.min(1.) * opacity, ..c }
        };
        let origin = origin - point(px(0.), px(self.look.rise));
        let at = |x: f32, y: f32| origin + point(px(x * em), px(-y * em));
        let mut nth = 0;
        for op in &self.piece().ops {
            match *op {
                Op::Glyph { id, x, y, scale, color } => {
                    let painted = self.paint.as_ref().and_then(|p| p.get(nth).copied());
                    nth += 1;
                    let _ = window.paint_glyph(at(x, y), font, GlyphId(id as u32), px(em * scale), ink(color, painted));
                }
                Op::Rect { x, y, w, h, color } => bar(at(x, y + h), w * em, h * em, ink(color, None), window),
                Op::Line { x0, y0, x1, y1, thick, color } => {
                    let mut path = PathBuilder::stroke(px((thick * em).max(1.)));
                    path.move_to(at(x0, y0));
                    path.line_to(at(x1, y1));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, ink(color, None));
                    }
                }
            }
        }
        let line = (em / 14.).max(1.);
        for (on, y) in [(self.look.underline, -(self.piece().descent * em).max(em * 0.12)), (self.look.strike, em * 0.25)] {
            if on {
                bar(origin - point(px(0.), px(y)), self.width() * fit, line, ink(None, None), window);
            }
        }
    }

    /// Where the run is drawn, for hit testing.
    pub fn bounds(&self, origin: Point<Pixels>, fit: f32) -> Bounds<Pixels> {
        let (above, below) = self.extent(fit);
        Bounds::from_corners(origin - point(px(0.), px(above)), origin + point(px(self.width() * fit), px(below)))
    }
}

/// A rule, filled as ink so that a theme shades it with the glyphs beside it.
fn bar(origin: Point<Pixels>, width: f32, height: f32, color: Hsla, window: &mut Window) {
    window.paint_underline(origin, px(width), &UnderlineStyle { thickness: px(height), color: Some(color), wavy: false });
}

struct MathsFont(FontId);
impl gpui::Global for MathsFont {}

fn font(window: &Window, cx: &mut App) -> Option<FontId> {
    if let Some(f) = cx.try_global::<MathsFont>() {
        return Some(f.0);
    }
    window.text_system().add_fonts(vec![Cow::Owned(vector_maths::font::file())]).ok()?;
    let id = window.text_system().resolve_font(&gpui::font(vector_maths::font::FAMILY));
    cx.set_global(MathsFont(id));
    Some(id)
}

/// Maths reads small beside the message face at the same size.
const SCALE: f32 = 1.2;

/// A typeset formula, ready to become atoms.
#[derive(Clone)]
pub struct Typeset {
    formula: Rc<Formula>,
    display: bool,
}

impl Typeset {
    pub fn new(body: &str, display: bool) -> Option<Typeset> {
        vector_maths::typeset(body, display).map(|f| Typeset { formula: Rc::new(f), display })
    }

    pub fn glyphs(&self) -> usize {
        self.formula.pieces.iter().map(glyphs).sum()
    }

    /// The atoms, `colors` naming a colour for each glyph of the formula in order.
    pub fn atoms(self, source: &str, look: &Look, kind: &Kind, colors: Option<&[Hsla]>) -> impl Iterator<Item = Atom> {
        let mut used = 0;
        let look = Look { size: look.size * SCALE, ..look.clone() };
        (0..self.formula.pieces.len()).map(move |index| {
            let n = glyphs(&self.formula.pieces[index]);
            let paint = colors.and_then(|c| c.get(used..used + n)).map(Rc::from);
            used += n;
            Atom::Maths(Rc::new(Run {
                formula: self.formula.clone(),
                index,
                display: self.display,
                look: look.clone(),
                kind: kind.clone(),
                alt: if index == 0 { source.to_string().into() } else { SharedString::default() },
                paint,
            }))
        })
    }
}

fn glyphs(p: &Piece) -> usize {
    p.ops.iter().filter(|op| matches!(op, Op::Glyph { .. })).count()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::inline::{Atom, Kind, Look};
    use crate::markdown::{self, Block};

    fn parse(src: &str) -> Vec<Block> {
        let revealed = HashSet::new();
        let base = Look::new("Rubik", 15., 21., gpui::white()); // i18n-exempt: font name
        let ctx = markdown::Ctx { base, revealed: &revealed, custom: None, now: 1_700_000_000., mention: None, tags: &[], mask: None, colors: &[], go: None };
        markdown::parse(src, &ctx)
    }

    fn atoms(blocks: &[Block], out: &mut Vec<Atom>) {
        for b in blocks {
            match b {
                Block::Para(p) => out.extend(p.atoms.iter().cloned()),
                Block::Quote(inner) => atoms(inner, out),
                Block::List { items, .. } => items.iter().for_each(|i| atoms(i, out)),
                Block::Table { head, rows, .. } => head.iter().chain(rows.iter().flatten()).for_each(|p| out.extend(p.atoms.iter().cloned())),
                Block::Code { text, .. } => out.push(Atom::Text { text: text.clone(), look: Look::new("Rubik", 15., 21., gpui::white()), kind: Kind::Code }), // i18n-exempt: font name
                Block::Rule => {}
            }
        }
    }

    /// The formulas a message shows, by their sources, and the plain text it copies as.
    fn read(src: &str) -> (Vec<String>, String) {
        let mut all = Vec::new();
        atoms(&parse(src), &mut all);
        let formulas = all.iter().filter_map(|a| matches!(a, Atom::Maths(m) if m.first()).then(|| match a { Atom::Maths(m) => m.alt.to_string(), _ => unreachable!() })).collect();
        (formulas, crate::inline::plain(&all))
    }

    #[test]
    fn formulas_are_found_and_copy_as_written() {
        for (src, formula) in [
            ("$x+y$", "$x+y$"),
            ("Right: $x+y$, see?", "$x+y$"),
            ("$$\\sum_{i=0}^{n}$$", "$$\\sum_{i=0}^{n}$$"),
            ("**$a_1 + a_2$** and *more*", "$a_1 + a_2$"),
            ("# Title $\\alpha$", "$\\alpha$"),
            ("> quoted $x*y*z$", "$x*y*z$"),
            ("- item $|x|$", "$|x|$"),
            ("| a |\n|---|\n| $x^2$ |", "$x^2$"),
            ("\\(a_b\\) too", "\\(a_b\\)"),
            ("[$\\pi$](https://example.com)", "$\\pi$"),
            ("~~$x$~~ -# no", "$x$"),
            ("-# small $x$", "$x$"),
            ("$$\nx = 1\n$$", "$$\nx = 1\n$$"),
            ("> $$\n> y^2\n> $$", "$$\n y^2\n $$"),
        ] {
            let (found, plain) = read(src);
            assert_eq!(found, [formula], "{src:?}");
            assert!(plain.contains(formula), "{src:?} copies as {plain:?}");
        }
    }

    #[test]
    fn prose_and_code_are_left_alone() {
        for src in [
            "It's $5, not $10.",
            "`$x$` and ``$$y$$``",
            "```\n$x$\n```",
            "text\n\n    $x_1$ indented code",
            "`a\n$x$ b`",
            "echo $HOME:$PATH",
            "\\$x$ escaped",
            "https://example.com/?q=$a$&b",
            "US$5 and 10$, ok",
            "$$\n\nnot closed $$",
        ] {
            let (found, plain) = read(src);
            assert!(found.is_empty(), "{src:?}: {found:?}");
            assert!(!plain.chars().any(|c| (c as u32) >= 0xF0000), "{src:?} leaked a marker: {plain:?}");
        }
        assert!(read("text\n\n    $x_1$ indented code").1.contains("$x_1$"));
        assert!(read("`a\n$x$ b`").1.contains("$x$"));
    }

    #[test]
    fn what_cannot_typeset_shows_as_written() {
        let (found, plain) = read("so $a_1 + \\nonsense b_2$ then");
        assert!(found.is_empty());
        assert_eq!(plain, "so $a_1 + \\nonsense b_2$ then");
    }

    #[test]
    fn a_spoiler_covers_its_formulas() {
        let mut all = Vec::new();
        atoms(&parse("||the answer is $|x| = 2$ ok|| and $y$"), &mut all);
        let kinds: Vec<bool> = all.iter().filter_map(|a| match a { Atom::Maths(m) if m.first() => Some(matches!(m.kind, Kind::Spoiler { .. })), _ => None }).collect();
        assert_eq!(kinds, [true, false]);
    }

    #[test]
    fn a_colour_span_paints_each_glyph_of_a_formula() {
        for src in ["a $x+y$ b", "a ||$x+y$|| b", "$x+y$"] {
            let spans = [vector_core::text_color::ColorSpan { from: 0, to: src.len() as u32, effect: vector_core::text_color::Effect::Rainbow, colors: Vec::new() }];
            let (marked, _) = crate::textcolor::mark(src, &spans, &[]).expect(src);
            let revealed = HashSet::new();
            let base = Look::new("Rubik", 15., 21., gpui::white()); // i18n-exempt: font name
            let ctx = markdown::Ctx { base, revealed: &revealed, custom: None, now: 0., mention: None, tags: &[], mask: None, colors: &spans, go: None };
            let mut all = Vec::new();
            atoms(&markdown::parse(&marked, &ctx), &mut all);
            let run = all.iter().find_map(|a| match a { Atom::Maths(m) => Some(m), _ => None }).expect(src);
            assert_eq!(run.alt.as_ref(), "$x+y$", "{src}");
            // A spoiler keeps its own look, as its words do.
            assert_eq!(run.paint.is_some(), !src.contains("||"), "{src}");
        }
    }

    #[test]
    fn the_composer_and_reply_line_leave_formulas_alone() {
        let src = "**so** $a_1*b_2*c$ holds";
        assert_eq!(crate::markdown::flatten(src), "so $a_1*b_2*c$ holds");
        let styled = crate::decorate::tokenize(src, &[]);
        assert!(styled.iter().all(|(r, _)| r.end <= src.find('$').unwrap()), "{styled:?}");
    }

    // The maths font arrives mid-session, which empties gpui's line cache under kept drawings.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_font_added_mid_session_leaves_replay_safe() {
        use gpui::{Context, IntoElement, ParentElement as _, Render, StyleRefinement, Styled as _, Window, div, keyed, px};
        struct Rows(u64);
        impl Render for Rows {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let style = || StyleRefinement::default().w(px(200.)).h(px(100.));
                div().p(px(50.)).child(
                    keyed("outer", self.0, style(), move |_, _| {
                        let inner = keyed("inner", 0, style(), |_, _| {
                            div().child("kept").into_any_element()
                        })
                        .pure();
                        div().child("row").child(inner).into_any_element()
                    })
                    .pure(),
                )
            }
        }
        let rubik = || vec![std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Rubik-Regular.ttf").as_slice())];
        let ts: std::sync::Arc<dyn gpui::PlatformTextSystem> = std::sync::Arc::new(gpui_wgpu::CosmicTextSystem::new("Rubik")); // i18n-exempt: font name
        ts.add_fonts(rubik()).unwrap();
        let mut cx = gpui::TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, ts);
        let (view, cx) = cx.add_window_view(|_, _| Rows(0));
        let draw = |cx: &mut gpui::VisualTestContext, key: u64| {
            view.update(cx, |v, cx| {
                v.0 = key;
                cx.notify();
            });
            cx.run_until_parked();
        };
        draw(cx, 0);
        cx.update(|window, _| window.text_system().add_fonts(rubik()).unwrap());
        // The outer drawing is replayed, then rebuilt around the replayed inner one.
        draw(cx, 0);
        draw(cx, 1);
        draw(cx, 1);
    }

    #[test]
    fn a_message_of_formulas_is_bounded() {
        let many = "$x$ ".repeat(500);
        assert_eq!(read(&many).0.len(), super::MAX_PER_MESSAGE as usize);
        let spoiled = format!("||{many}||");
        assert!(read(&spoiled).0.len() <= super::MAX_PER_MESSAGE as usize);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn layout_keeps_display_apart_and_fits_the_width() {
        let ts: std::sync::Arc<dyn gpui::PlatformTextSystem> = std::sync::Arc::new(gpui_wgpu::CosmicTextSystem::new("Rubik")); // i18n-exempt: font name
        ts.add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Rubik-Regular.ttf"))]).unwrap();
        let mut cx = gpui::TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, ts);
        let win = cx.add_empty_window();
        let lay = |src: &str, width: f32, cx: &mut gpui::VisualTestContext| {
            let blocks = parse(src);
            let Block::Para(p) = &blocks[0] else { panic!("{src}") };
            cx.update(|window, _| {
                let laid = crate::inline::layout(&p.atoms, &p.base, width, true, window);
                let n = crate::inline::plain(&p.atoms).len();
                let _ = crate::inline::rects(&p.atoms, &laid, 0..n, window);
                (f32::from(laid.size().width), f32::from(laid.size().height))
            })
        };
        let one = lay("before $x$ after", 600., win).1;
        let display = lay("before $$x$$ after", 600., win).1;
        assert!(display > one * 2.5, "{display} {one}");
        let tall = lay("$$\\frac{\\frac{a}{b}}{\\frac{c}{d}}$$", 600., win).1;
        assert!(tall > one * 2.);
        // Wider than the line: an inline formula wraps at its operators, a single run shrinks.
        let long = format!("$x{}$", "+x".repeat(60));
        let wrapped = lay(&long, 200., win);
        assert!(wrapped.0 <= 201. && wrapped.1 > one * 2., "{wrapped:?}");
        let matrix = format!("$$\\begin{{matrix}}{}a\\end{{matrix}}$$", "abcdefgh & ".repeat(20));
        let shrunk = lay(&matrix, 200., win);
        assert!(shrunk.0 <= 201., "{shrunk:?}");
        for w in [0., 1., 41., f32::INFINITY] {
            lay(&long, w, win);
            lay(&matrix, w, win);
        }
    }
}
