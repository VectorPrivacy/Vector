//! The tree into boxes, following The TeXbook's appendix G with the maths font's own
//! constants. Box coordinates are in em of the surrounding text, `y` up from the baseline.

use crate::font::{self, Glyph, Metrics, Stretch};
use crate::parse::{Align, Grid, Level, Node};
use crate::symbols::Class;
use crate::{Formula, Op, Piece};

const MAX_OPS: usize = 6000;
/// Nothing legitimate is wider or taller than this many em.
const MAX_EXTENT: f32 = 160.;
/// Extender repeats in one assembled delimiter.
const MAX_REPEATS: usize = 160;
const RULE: f32 = 0.04;

#[derive(Clone, Copy)]
struct Style {
    level: Level,
    cramped: bool,
    color: Option<u32>,
}

impl Style {
    fn scale(self, m: &Metrics) -> f32 {
        match self.level {
            Level::Display | Level::Text => 1.,
            Level::Script => m.c.script_percent,
            Level::ScriptScript => m.c.script_script_percent,
        }
    }

    fn display(self) -> bool {
        self.level == Level::Display
    }

    fn tight(self) -> bool {
        matches!(self.level, Level::Script | Level::ScriptScript)
    }

    fn cramp(self) -> Self {
        Self { cramped: true, ..self }
    }

    fn sup(self) -> Self {
        let level = match self.level {
            Level::Display | Level::Text => Level::Script,
            _ => Level::ScriptScript,
        };
        Self { level, ..self }
    }

    fn sub(self) -> Self {
        self.sup().cramp()
    }

    fn numerator(self) -> Self {
        let level = match self.level {
            Level::Display => Level::Text,
            Level::Text => Level::Script,
            _ => Level::ScriptScript,
        };
        Self { level, ..self }
    }
}

#[derive(Default)]
struct Boxed {
    width: f32,
    ascent: f32,
    descent: f32,
    italic: f32,
    /// Where an accent sits, for a lone glyph.
    attach: Option<f32>,
    ops: Vec<Op>,
}

impl Boxed {
    fn empty() -> Self {
        Self::default()
    }

    fn kern(width: f32) -> Self {
        Self { width, ..Self::default() }
    }

    fn height(&self) -> f32 {
        self.ascent + self.descent
    }

    /// Draws `child` at (`x`, `y`) and grows to hold it vertically.
    fn place(&mut self, mut child: Boxed, x: f32, y: f32) {
        for op in &mut child.ops {
            shift(op, x, y);
        }
        if self.ops.is_empty() {
            self.ops = child.ops;
        } else {
            self.ops.append(&mut child.ops);
        }
        self.ascent = self.ascent.max(child.ascent + y);
        self.descent = self.descent.max(child.descent - y);
    }

    fn append(&mut self, child: Boxed) {
        let (x, w) = (self.width, child.width);
        self.place(child, x, 0.);
        self.width += w;
    }

    fn rule(&mut self, x: f32, y: f32, w: f32, h: f32, color: Option<u32>) {
        self.ops.push(Op::Rect { x, y, w, h, color });
        self.ascent = self.ascent.max(y + h);
        self.descent = self.descent.max(-y);
    }
}

fn shift(op: &mut Op, dx: f32, dy: f32) {
    match op {
        Op::Glyph { x, y, .. } | Op::Rect { x, y, .. } => {
            *x += dx;
            *y += dy;
        }
        Op::Line { x0, y0, x1, y1, .. } => {
            *x0 += dx;
            *x1 += dx;
            *y0 += dy;
            *y1 += dy;
        }
    }
}

enum Item {
    Atom(Class, Boxed),
    Kern(f32),
    /// `\middle`, sized once its fence's height is known.
    Middle(Option<char>),
}

struct Setter {
    m: &'static Metrics,
    ops: usize,
}

/// Inter-atom spacing in mu; negative where TeX leaves it out of script styles.
#[rustfmt::skip]
const SPACING: [[i8; 8]; 8] = [
    //        Ord Op  Bin Rel Open Close Punct Inner
    /*Ord*/  [0,  3,  -4, -5, 0,   0,    0,    -3],
    /*Op*/   [3,  3,  0,  -5, 0,   0,    0,    -3],
    /*Bin*/  [-4, -4, 0,  0,  -4,  0,    0,    -4],
    /*Rel*/  [-5, -5, 0,  0,  -5,  0,    0,    -5],
    /*Open*/ [0,  0,  0,  0,  0,   0,    0,    0],
    /*Close*/[0,  3,  -4, -5, 0,   0,    0,    -3],
    /*Punct*/[-3, -3, 0,  -3, -3,  -3,   -3,   -3],
    /*Inner*/[-3, 3,  -4, -5, -3,  0,    -3,   -3],
];

fn spacing(left: Class, right: Class, style: Style) -> f32 {
    let v = SPACING[left as usize][right as usize];
    if v < 0 && style.tight() { 0. } else { v.unsigned_abs() as f32 / 18. * if style.tight() { 0.7 } else { 1. } }
}

/// A binary operator with nothing to join is an ordinary symbol (rules 5 and 6).
fn settle_bins(items: &mut [Item]) {
    let mut previous: Option<usize> = None;
    for i in 0..items.len() {
        let Item::Atom(class, _) = items[i] else { continue };
        let before = previous.and_then(|p| match &items[p] {
            Item::Atom(c, _) => Some(*c),
            _ => None,
        });
        if class == Class::Bin && matches!(before, None | Some(Class::Bin | Class::Op | Class::Rel | Class::Open | Class::Punct)) {
            if let Item::Atom(c, _) = &mut items[i] {
                *c = Class::Ord;
            }
        }
        if matches!(class, Class::Rel | Class::Close | Class::Punct) && before == Some(Class::Bin) {
            if let Some(Item::Atom(c, _)) = previous.map(|p| &mut items[p]) {
                *c = Class::Ord;
            }
        }
        previous = Some(i);
    }
    if let Some(Item::Atom(c, _)) = previous.map(|p| &mut items[p]) {
        if *c == Class::Bin {
            *c = Class::Ord;
        }
    }
}

/// Joins items into one box with TeX's spacing.
fn join(items: Vec<Item>, style: Style) -> Boxed {
    let mut out = Boxed::empty();
    let mut last: Option<Class> = None;
    let mut italic = 0.;
    let mut lone = None;
    let mut count = 0;
    for item in items {
        match item {
            Item::Kern(w) => out.width += w,
            Item::Atom(class, b) => {
                if let Some(l) = last {
                    out.width += spacing(l, class, style);
                }
                last = Some(class);
                italic = b.italic;
                lone = b.attach;
                count += 1;
                out.append(b);
            }
            Item::Middle(_) => {}
        }
    }
    if count == 1 {
        out.italic = italic;
        out.attach = lone;
    }
    out
}

fn single_symbol(node: Option<&Node>) -> bool {
    match node {
        Some(Node::Symbol { .. }) => true,
        Some(Node::Group(list)) => matches!(list.as_slice(), [Node::Symbol { .. }]),
        _ => false,
    }
}

impl Setter {
    fn charge(&mut self, ops: usize) -> Option<()> {
        self.ops += ops;
        (self.ops <= MAX_OPS).then_some(())
    }

    fn glyph_box(&mut self, id: u16, scale: f32, color: Option<u32>) -> Option<Boxed> {
        self.charge(1)?;
        let g: Glyph = self.m.glyph(id);
        Some(Boxed {
            width: g.advance * scale,
            ascent: g.top * scale,
            descent: -g.bottom * scale,
            italic: g.italic * scale,
            attach: g.attach.map(|a| a * scale),
            ops: vec![Op::Glyph { id, x: 0., y: 0., scale, color }],
        })
    }

    /// The glyph for `c` as `style` draws it.
    fn id(&self, c: char, style: Style) -> Option<u16> {
        let id = self.m.id(c)?;
        Some(match style.level {
            Level::Script => self.m.small(id, 1),
            Level::ScriptScript => self.m.small(id, 2),
            _ => id,
        })
    }

    fn symbol(&mut self, c: char, style: Style) -> Option<Boxed> {
        let id = self.id(c, style)?;
        self.glyph_box(id, style.scale(self.m), style.color)
    }

    fn list(&mut self, nodes: &[Node], style: Style) -> Option<Boxed> {
        let mut items = self.items(nodes, style)?;
        settle_bins(&mut items);
        Some(join(items, style))
    }

    fn items(&mut self, nodes: &[Node], style: Style) -> Option<Vec<Item>> {
        let mut out = Vec::with_capacity(nodes.len());
        let mut style = style;
        for node in nodes {
            self.item(node, &mut style, &mut out)?;
        }
        Some(out)
    }

    fn item(&mut self, node: &Node, style: &mut Style, out: &mut Vec<Item>) -> Option<()> {
        match node {
            Node::Level(level) => style.level = *level,
            Node::Space(w) => out.push(Item::Kern(w * style.scale(self.m))),
            Node::Middle(c) => out.push(Item::Middle(*c)),
            // Colour passes its atoms through, so spacing runs across it.
            Node::Color { color, body } => {
                let inner = Style { color: Some(*color), ..*style };
                out.extend(self.items(body, inner)?);
            }
            node => {
                let (class, b) = self.atom(node, *style)?;
                out.push(Item::Atom(class, b));
            }
        }
        Some(())
    }

    fn atom(&mut self, node: &Node, style: Style) -> Option<(Class, Boxed)> {
        let s = style.scale(self.m);
        Some(match node {
            Node::Symbol { c, class } => {
                let mut b = self.symbol(*c, style)?;
                b.width += b.italic;
                (*class, b)
            }
            Node::Big { c, .. } => {
                let mut b = self.big(*c, style)?;
                b.width += 0.;
                (Class::Op, b)
            }
            Node::Word { text, class, .. } => (*class, self.word(text, style)?),
            Node::Group(list) => {
                let b = self.list(list, style)?;
                (Class::Ord, b)
            }
            Node::Scripts { base, sub, sup, limits } => self.scripts(base.as_deref(), sub.as_deref(), sup.as_deref(), *limits, style)?,
            Node::Fraction { num, den, rule, fences, level } => {
                let mut st = style;
                if let Some(l) = level {
                    st.level = *l;
                }
                (Class::Inner, self.fraction(num, den, *rule, *fences, st)?)
            }
            Node::Root { index, body } => (Class::Ord, self.root(index.as_deref(), body, style)?),
            Node::Fenced { open, close, body } => (Class::Inner, self.fenced(*open, *close, body, style)?),
            Node::Sized { c, size, class } => {
                let target = 1.2 + 0.6 * (*size as f32 - 1.);
                (*class, self.delimiter(*c, target * s, style)?)
            }
            Node::Accent { mark, stretch, body } => (Class::Ord, self.accent(*mark, *stretch, body, style)?),
            Node::Bar { over, body } => (Class::Ord, self.bar(*over, body, style)?),
            Node::Brace { .. } => (Class::Ord, self.scripts(Some(node), None, None, None, style)?.1),
            Node::Arrow { mark, above, below } => (Class::Rel, self.arrow(*mark, above, below, style)?),
            Node::Stack { base, above, below, class } => {
                let base = self.list(base, style)?;
                let above = match above {
                    Some(a) => Some(self.list(a, style.sup())?),
                    None => None,
                };
                let below = match below {
                    Some(b) => Some(self.list(b, style.sub())?),
                    None => None,
                };
                (*class, self.limits(base, above, below, 0., style))
            }
            Node::As { class, body } => (*class, self.list(body, style)?),
            Node::Boxed(body) => {
                let inner = self.list(body, Style { level: Level::Display, ..style })?;
                let (pad, t) = (0.3 * s, RULE * s);
                let (w, a, d) = (inner.width + 2. * (pad + t), inner.ascent + pad, inner.descent + pad);
                let mut b = Boxed { width: w, ..Boxed::empty() };
                b.place(inner, pad + t, 0.);
                b.rule(0., a, w, t, style.color);
                b.rule(0., -d - t, w, t, style.color);
                b.rule(0., -d, t, a + d, style.color);
                b.rule(w - t, -d, t, a + d, style.color);
                (Class::Ord, b)
            }
            Node::Cancel { up, down, body } => {
                let mut b = self.list(body, style)?;
                let (w, a, d, t) = (b.width, b.ascent + 0.08 * s, b.descent + 0.08 * s, RULE * s);
                for (draw, y0, y1) in [(*up, -d, a), (*down, a, -d)] {
                    if draw {
                        self.charge(1)?;
                        b.ops.push(Op::Line { x0: 0., y0, x1: w, y1, thick: t, color: style.color });
                    }
                }
                (Class::Ord, b)
            }
            Node::Phantom { width, height, shown, body } => {
                let mut b = self.list(body, style)?;
                if !shown {
                    b.ops.clear();
                }
                if !width {
                    b.width = 0.;
                }
                if !height {
                    (b.ascent, b.descent) = (0., 0.);
                }
                (Class::Ord, b)
            }
            Node::Grid(grid) => (Class::Ord, self.grid(grid, style)?),
            // Handled by `item`.
            Node::Level(_) | Node::Space(_) | Node::Middle(_) | Node::Color { .. } => (Class::Ord, Boxed::empty()),
        })
    }

    fn word(&mut self, text: &str, style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let mut out = Boxed::empty();
        for c in text.chars() {
            match c {
                ' ' | '\u{a0}' => out.width += s / 3.,
                '\u{2009}' => out.width += s * 3. / 18.,
                c => {
                    let id = self.m.id(c)?;
                    let b = self.glyph_box(id, s, style.color)?;
                    out.append(b);
                }
            }
        }
        Some(out)
    }

    /// A large operator, enlarged in display style and centred on the axis.
    fn big(&mut self, c: char, style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let mut id = self.m.id(c)?;
        if style.display() {
            let min = self.m.c.display_operator_min;
            if let Some(st) = self.m.tall(id) {
                if let Some(&(v, _)) = st.variants.iter().find(|v| v.1 >= min).or(st.variants.last()) {
                    id = v;
                }
            }
        }
        let g = self.glyph_box(id, s, style.color)?;
        let shift = (g.ascent - g.descent) / 2. - self.m.c.axis * s;
        let mut out = Boxed { width: g.width, italic: g.italic, ..Boxed::empty() };
        out.ascent = f32::MIN;
        out.descent = f32::MIN;
        out.place(g, 0., -shift);
        Some(out)
    }

    fn scripts(&mut self, base: Option<&Node>, sub: Option<&[Node]>, sup: Option<&[Node]>, limits: Option<bool>, style: Style) -> Option<(Class, Boxed)> {
        let s = style.scale(self.m);
        let c = &self.m.c;
        let sup_box = |me: &mut Self| match sup {
            Some(n) => me.list(n, style.sup()).map(Some),
            None => Some(None),
        };
        let sub_box = |me: &mut Self| match sub {
            Some(n) => me.list(n, style.sub()).map(Some),
            None => Some(None),
        };
        // Braces label themselves above and below.
        if let Some(Node::Brace { over, mark, body }) = base {
            let braced = self.brace(*over, *mark, body, style)?;
            let (above, below) = (sup_box(self)?, sub_box(self)?);
            return Some((Class::Ord, self.limits(braced, above, below, 0., style)));
        }
        let under = match base {
            Some(Node::Big { under, .. } | Node::Word { under, .. }) => Some(*under),
            _ => None,
        };
        let stacked = limits.unwrap_or(under == Some(true) && style.display());
        let (class, nucleus) = match base {
            Some(node) => self.atom(node, style)?,
            None => (Class::Ord, Boxed::empty()),
        };
        let big = matches!(base, Some(Node::Big { .. }));
        let (above, below) = (sup_box(self)?, sub_box(self)?);
        if stacked {
            let italic = if big { nucleus.italic } else { 0. };
            return Some((class, self.limits(nucleus, above, below, italic, style)));
        }
        let single = single_symbol(base);
        let mut nucleus = nucleus;
        // A symbol's width carries its italic correction, which a subscript tucks under.
        let italic = if single || big { nucleus.italic } else { 0. };
        let advance = if single { nucleus.width - italic } else { nucleus.width };
        let (mut up, mut down) = if single {
            (0., 0.)
        } else {
            let drop = style.sup().scale(self.m);
            (nucleus.ascent - c.sup_baseline_drop_max * drop, nucleus.descent + c.sub_baseline_drop_min * drop)
        };
        if let Some(a) = &above {
            let shift = if style.cramped { c.sup_shift_up_cramped } else { c.sup_shift_up };
            up = up.max(shift * s).max(a.descent + c.sup_bottom_min * s);
        }
        if let Some(b) = &below {
            down = down.max(c.sub_shift_down * s);
            if above.is_none() {
                down = down.max(b.ascent - c.sub_top_max * s);
            }
        }
        if let (Some(a), Some(b)) = (&above, &below) {
            let gap = (up - a.descent) - (b.ascent - down);
            let min = c.sub_sup_gap_min * s;
            if gap < min {
                down += min - gap;
                let raise = c.sup_bottom_max_with_sub * s - (up - a.descent);
                if raise > 0. {
                    up += raise;
                    down -= raise;
                }
            }
        }
        let (sup_x, sub_x) = if big { (advance, advance - italic) } else { (advance + italic, advance) };
        let mut end = nucleus.width;
        nucleus.italic = 0.;
        nucleus.attach = None;
        if let Some(a) = above {
            end = end.max(sup_x + a.width);
            nucleus.place(a, sup_x, up);
        }
        if let Some(b) = below {
            end = end.max(sub_x + b.width);
            nucleus.place(b, sub_x, -down);
        }
        nucleus.width = end + c.space_after_script * s;
        Some((class, nucleus))
    }

    /// Rule 13a: labels centred above and below, leaning by the operator's italic correction.
    fn limits(&mut self, base: Boxed, above: Option<Boxed>, below: Option<Boxed>, italic: f32, style: Style) -> Boxed {
        let c = &self.m.c;
        let s = style.scale(self.m);
        let width = [Some(&base), above.as_ref(), below.as_ref()].iter().flatten().map(|b| b.width).fold(0., f32::max);
        let (ascent, descent, bw) = (base.ascent, base.descent, base.width);
        let mut out = Boxed { width, ascent, descent, ..Boxed::empty() };
        out.place(base, (width - bw) / 2., 0.);
        if let Some(a) = above {
            let gap = (c.upper_limit_gap * s).max(c.upper_limit_rise * s - a.descent);
            let (x, y) = ((width - a.width) / 2. + italic / 2., ascent + gap + a.descent);
            out.place(a, x, y);
        }
        if let Some(b) = below {
            let gap = (c.lower_limit_gap * s).max(c.lower_limit_drop * s - b.ascent);
            let (x, y) = ((width - b.width) / 2. - italic / 2., -(descent + gap + b.ascent));
            out.place(b, x, y);
        }
        out
    }

    fn fraction(&mut self, num: &[Node], den: &[Node], rule: bool, fences: Option<(Option<char>, Option<char>)>, style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let c = &self.m.c;
        let display = style.display();
        let n = self.list(num, style.numerator())?;
        let d = self.list(den, style.numerator().cramp())?;
        let pick = |a: f32, b: f32| if display { a * s } else { b * s };
        let axis = c.axis * s;
        let t = c.frac_rule * s;
        let (mut up, mut down);
        if rule {
            up = pick(c.frac_num_up_display, c.frac_num_up);
            down = pick(c.frac_den_down_display, c.frac_den_down);
            let gap_n = pick(c.frac_num_gap_display, c.frac_num_gap);
            let gap_d = pick(c.frac_den_gap_display, c.frac_den_gap);
            up += (gap_n - ((up - n.descent) - (axis + t / 2.))).max(0.);
            down += (gap_d - ((axis - t / 2.) - (d.ascent - down))).max(0.);
        } else {
            up = pick(c.stack_top_up_display, c.stack_top_up);
            down = pick(c.stack_bottom_down_display, c.stack_bottom_down);
            let short = pick(c.stack_gap_display, c.stack_gap) - ((up - n.descent) - (d.ascent - down));
            if short > 0. {
                up += short / 2.;
                down += short / 2.;
            }
        }
        let width = n.width.max(d.width) + 0.08 * s;
        let mut body = Boxed { width, ..Boxed::empty() };
        let (nx, dx) = ((width - n.width) / 2., (width - d.width) / 2.);
        body.place(n, nx, up);
        body.place(d, dx, -down);
        if rule {
            self.charge(1)?;
            body.rule(0., axis - t / 2., width, t, style.color);
        }
        // `\nulldelimiterspace` each side, or the fences.
        let mut out = Boxed::empty();
        match fences {
            Some((open, close)) => {
                let target = pick(2.39, 1.01);
                out.append(self.delimiter(open, target, style)?);
                out.append(body);
                out.append(self.delimiter(close, target, style)?);
            }
            None => {
                out.append(Boxed::kern(0.12 * s));
                out.append(body);
                out.append(Boxed::kern(0.12 * s));
            }
        }
        Some(out)
    }

    fn root(&mut self, index: Option<&[Node]>, body: &[Node], style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let c = &self.m.c;
        let inner = self.list(body, style.cramp())?;
        // An empty radicand still gets a digit's height.
        let (asc, desc) = (inner.ascent.max(0.45 * s), inner.descent.max(0.));
        let t = c.radical_rule * s;
        let mut gap = if style.display() { c.radical_gap_display } else { c.radical_gap } * s;
        let target = asc + desc + gap + t;
        let surd = self.tall_glyph('√', target, style)?;
        if surd.height() > target {
            gap += (surd.height() - target) / 2.;
        }
        let top = asc + gap + t;
        let (surd_w, surd_h, surd_a) = (surd.width, surd.height(), surd.ascent);
        let surd_bottom = top - surd_h;
        let mut out = Boxed::empty();
        let mut x = 0.;
        if let Some(index) = index {
            let i = self.list(index, Style { level: Level::ScriptScript, ..style })?;
            x += c.radical_kern_before * s;
            let raise = surd_bottom + c.radical_raise_percent * surd_h + i.descent;
            let w = i.width;
            out.place(i, x, raise);
            x = (x + w + c.radical_kern_after * s).max(0.);
        }
        out.place(surd, x, top - surd_a);
        x += surd_w;
        let w = inner.width;
        out.place(inner, x, 0.);
        self.charge(1)?;
        out.rule(x, top - t, w, t, style.color);
        out.width = x + w;
        out.ascent = out.ascent.max(top + c.radical_extra * s);
        Some(out)
    }

    fn fenced(&mut self, open: Option<char>, close: Option<char>, body: &[Node], style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let mut items = self.items(body, style)?;
        let (mut asc, mut desc) = (0f32, 0f32);
        for item in &items {
            if let Item::Atom(_, b) = item {
                asc = asc.max(b.ascent);
                desc = desc.max(b.descent);
            }
        }
        let axis = self.m.c.axis * s;
        let half = (asc - axis).max(desc + axis);
        let target = (2. * half * 0.901).max(2. * half - 0.5 * s);
        for item in &mut items {
            if let Item::Middle(c) = item {
                *item = Item::Atom(Class::Ord, self.delimiter(*c, target, style)?);
            }
        }
        settle_bins(&mut items);
        let inner = join(items, style);
        let mut out = Boxed::empty();
        out.append(self.delimiter(open, target, style)?);
        out.append(inner);
        out.append(self.delimiter(close, target, style)?);
        Some(out)
    }

    /// The smallest variant or assembly of `c` at least `target` tall, as the font draws it.
    fn tall_glyph(&mut self, c: char, target: f32, style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let id = self.m.id(c)?;
        let Some(st) = self.m.tall(id) else {
            return self.glyph_box(id, s, style.color);
        };
        if let Some(&(v, _)) = st.variants.iter().find(|v| v.1 * s >= target) {
            return self.glyph_box(v, s, style.color);
        }
        if st.parts.is_empty() {
            let v = st.variants.last().map_or(id, |v| v.0);
            return self.glyph_box(v, s, style.color);
        }
        self.assemble(st, target, s, style.color, true)
    }

    /// A delimiter `target` tall, centred on the axis; `None` is `.`.
    fn delimiter(&mut self, c: Option<char>, target: f32, style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let Some(c) = c else {
            return Some(Boxed::kern(0.12 * s));
        };
        // The ASCII bar and backslash stretch as their mathematical twins.
        let c = match c {
            '\\' => '∖',
            '|' => '∣',
            c => c,
        };
        let c = if self.m.id(c).and_then(|id| self.m.tall(id)).is_none() && c == '∣' { '|' } else { c };
        let g = self.tall_glyph(c, target, style)?;
        let shift = (g.ascent - g.descent) / 2. - self.m.c.axis * s;
        let mut out = Boxed { width: g.width, ascent: f32::MIN, descent: f32::MIN, ..Boxed::empty() };
        out.place(g, 0., -shift);
        Some(out)
    }

    /// Parts overlapped to reach `target`, bottom to top or left to right.
    fn assemble(&mut self, st: &Stretch, target: f32, s: f32, color: Option<u32>, vertical: bool) -> Option<Boxed> {
        let min = self.m.overlap * s;
        let target = target.min(MAX_EXTENT);
        let mut repeats = 0;
        let pieces = loop {
            let list: Vec<&crate::font::Part> = st.parts.iter().flat_map(|p| std::iter::repeat_n(p, if p.extender { repeats } else { 1 })).collect();
            let longest = list.iter().map(|p| p.full * s).sum::<f32>() - min * list.len().saturating_sub(1) as f32;
            if (longest >= target && !list.is_empty()) || repeats >= MAX_REPEATS || !st.parts.iter().any(|p| p.extender) {
                break list;
            }
            repeats += 1;
        };
        let joints = pieces.len().saturating_sub(1);
        let full: f32 = pieces.iter().map(|p| p.full * s).sum();
        // How far each joint may overlap, bounded by the shorter connector meeting there.
        let room = pieces.windows(2).map(|w| (w[0].end.min(w[1].start)) * s).fold(f32::MAX, f32::min);
        let overlap = if joints == 0 { 0. } else { ((full - target) / joints as f32).clamp(min, room.max(min)) };
        let mut out = Boxed { ascent: f32::MIN, descent: f32::MIN, ..Boxed::empty() };
        let mut at = 0.;
        for p in pieces {
            let g = self.m.glyph(p.glyph);
            let b = self.glyph_box(p.glyph, s, color)?;
            if vertical {
                out.width = out.width.max(b.width);
                out.place(b, 0., at - g.bottom * s);
            } else {
                out.place(b, at, 0.);
            }
            at += p.full * s - overlap;
        }
        if !vertical {
            out.width = at + overlap;
        }
        Some(out)
    }

    /// `c` stretched sideways to `target`: a variant, an assembly, or the glyph as it is.
    fn wide_glyph(&mut self, c: char, target: f32, style: Style, at_least: bool) -> Option<Boxed> {
        let s = style.scale(self.m);
        let id = self.m.id(c)?;
        let Some(st) = self.m.wide(id) else {
            return self.glyph_box(id, s, style.color);
        };
        let ink = |v: u16| {
            let g = self.m.glyph(v);
            (g.right - g.left) * s
        };
        let chosen = if at_least {
            st.variants.iter().find(|v| ink(v.0) >= target)
        } else {
            // An accent no wider than what it covers.
            match st.variants.iter().rev().find(|v| ink(v.0) <= target) {
                Some(v) if st.parts.is_empty() || st.variants.last().is_some_and(|l| l.0 != v.0) || ink(v.0) >= target * 0.9 => Some(v),
                Some(_) => None,
                None => st.variants.first(),
            }
        };
        if let Some(&(v, _)) = chosen {
            return self.glyph_box(v, s, style.color);
        }
        if st.parts.is_empty() {
            let v = st.variants.last().map_or(id, |v| v.0);
            return self.glyph_box(v, s, style.color);
        }
        self.assemble(st, target, s, style.color, false)
    }

    /// The left and right ink edges of a row of glyphs.
    fn ink(&self, b: &Boxed) -> (f32, f32) {
        let mut edges = (f32::MAX, f32::MIN);
        for op in &b.ops {
            if let Op::Glyph { id, x, scale, .. } = *op {
                let g = self.m.glyph(id);
                edges = (edges.0.min(x + g.left * scale), edges.1.max(x + g.right * scale));
            }
        }
        if edges.0 > edges.1 { (0., b.width) } else { edges }
    }

    fn accent(&mut self, mark: char, stretch: bool, body: &[Node], style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let mut inner = self.list(body, style.cramp())?;
        let lone = matches!(body, [Node::Symbol { .. }]);
        let width = inner.width;
        let target = if lone { width - inner.italic } else { width };
        let (accent, at) = if stretch {
            let a = self.wide_glyph(mark, target, style, false)?;
            let (l, r) = self.ink(&a);
            let skew = if lone { inner.attach.map_or(0., |x| x - target / 2.) } else { 0. };
            let at = target / 2. + skew - (l + r) / 2.;
            (a, at)
        } else {
            let id = self.id(mark, style)?;
            let a = self.glyph_box(id, s, style.color)?;
            let over = if lone { inner.attach.unwrap_or(target / 2.) } else { width / 2. };
            let own = match a.attach {
                Some(x) => x,
                None => {
                    let (l, r) = self.ink(&a);
                    (l + r) / 2.
                }
            };
            (a, over - own)
        };
        let raise = (inner.ascent - self.m.c.accent_base * s).max(0.);
        inner.italic = 0.;
        inner.place(accent, at, raise);
        inner.width = width;
        Some(inner)
    }

    fn bar(&mut self, over: bool, body: &[Node], style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let c = &self.m.c;
        let mut inner = self.list(body, if over { style.cramp() } else { style })?;
        let w = inner.width;
        self.charge(1)?;
        if over {
            let (y, t) = (inner.ascent + c.overbar_gap * s, c.overbar_rule * s);
            inner.rule(0., y, w, t, style.color);
            inner.ascent += c.overbar_extra * s;
        } else {
            let (y, t) = (-inner.descent - c.underbar_gap * s, c.underbar_rule * s);
            inner.rule(0., y - t, w, t, style.color);
            inner.descent += c.underbar_extra * s;
        }
        inner.italic = 0.;
        inner.attach = None;
        Some(inner)
    }

    fn brace(&mut self, over: bool, mark: char, body: &[Node], style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let inner = self.list(body, Style { level: if style.tight() { style.level } else { Level::Display }, ..style })?;
        let target = inner.width.max(0.4 * s);
        let brace = self.wide_glyph(mark, target, style, true)?;
        let (l, r) = self.ink(&brace);
        let width = inner.width.max(r - l);
        let (asc, desc, w) = (inner.ascent, inner.descent, inner.width);
        let mut out = Boxed { width, ascent: asc, descent: desc, ..Boxed::empty() };
        out.place(inner, (width - w) / 2., 0.);
        let x = (width - (r - l)) / 2. - l;
        let gap = self.m.c.stretch_gap_above * s;
        let y = if over { asc + gap + brace.descent } else { -(desc + gap + brace.ascent) };
        out.place(brace, x, y);
        Some(out)
    }

    fn arrow(&mut self, mark: char, above: &[Node], below: &[Node], style: Style) -> Option<Boxed> {
        let s = style.scale(self.m);
        let above = if above.is_empty() { None } else { Some(self.list(above, style.sup())?) };
        let below = if below.is_empty() { None } else { Some(self.list(below, style.sub())?) };
        let label = above.iter().chain(below.iter()).map(|b| b.width).fold(0f32, f32::max);
        let target = (label + 0.9 * s).max(1.4 * s);
        let arrow = self.wide_glyph(mark, target, style, true)?;
        let (l, r) = self.ink(&arrow);
        let width = (r - l).max(label) + 0.2 * s;
        let (top, bottom) = (arrow.ascent, arrow.descent);
        let mut out = Boxed { width, ascent: top, descent: bottom, ..Boxed::empty() };
        out.place(arrow, (width - (r - l)) / 2. - l, 0.);
        if let Some(a) = above {
            let (x, y) = ((width - a.width) / 2., top + 0.11 * s + a.descent);
            out.place(a, x, y);
        }
        if let Some(b) = below {
            let (x, y) = ((width - b.width) / 2., -(bottom + 0.11 * s + b.ascent));
            out.place(b, x, y);
        }
        Some(out)
    }

    fn grid(&mut self, g: &Grid, style: Style) -> Option<Boxed> {
        let cell_style = Style { level: g.level, cramped: style.cramped, color: style.color };
        let s = cell_style.scale(self.m);
        let columns = g.columns.len().max(1);
        let mut widths = vec![0f32; columns];
        let mut rows = Vec::with_capacity(g.rows.len());
        for row in &g.rows {
            let (mut asc, mut desc) = (0.84 * g.stretch * s, 0.36 * g.stretch * s);
            let mut cells = Vec::with_capacity(row.len());
            for (i, cell) in row.iter().enumerate() {
                let b = self.list(cell, cell_style)?;
                asc = asc.max(b.ascent);
                desc = desc.max(b.descent);
                if let Some(w) = widths.get_mut(i) {
                    *w = w.max(b.width);
                }
                cells.push(b);
            }
            rows.push((asc, desc, cells));
        }
        let sep = |i: usize| g.seps.get(i).copied().unwrap_or(0.) * s;
        let width: f32 = widths.iter().sum::<f32>() + (0..=columns).map(sep).sum::<f32>();
        let jot = g.jot * s;
        let between: f32 = (0..rows.len()).map(|i| g.gaps.get(i).copied().unwrap_or(0.) * s).sum::<f32>() + jot * rows.len().saturating_sub(1) as f32;
        let height: f32 = rows.iter().map(|r| r.0 + r.1).sum::<f32>() + between;
        let axis = self.m.c.axis * style.scale(self.m);
        let top = height / 2. + axis;
        let t = RULE * s;
        let mut out = Boxed { width, ascent: top, descent: height - top, ..Boxed::empty() };
        let mut y = top;
        let count = rows.len();
        let hline = |out: &mut Boxed, at: usize, y: f32| {
            for _ in g.hlines.iter().filter(|&&h| h == at).take(2) {
                out.rule(0., y - t / 2., width, t, style.color);
            }
        };
        for (r, (asc, desc, cells)) in rows.into_iter().enumerate() {
            self.charge(1)?;
            hline(&mut out, r, y);
            let base = y - asc;
            let mut x = sep(0);
            for (i, cell) in cells.into_iter().enumerate().take(columns) {
                let free = widths[i] - cell.width;
                let lead = match g.columns.get(i).copied().unwrap_or(Align::Centre) {
                    Align::Left => 0.,
                    Align::Centre => free / 2.,
                    Align::Right => free,
                };
                out.place(cell, x + lead, base);
                x += widths[i] + sep(i + 1);
            }
            y = base - desc - g.gaps.get(r).copied().unwrap_or(0.) * s;
            if r + 1 < count {
                y -= jot;
            }
        }
        hline(&mut out, count, y);
        let mut x = 0.;
        for i in 0..=columns {
            let line = x + sep(i) / 2.;
            for _ in g.vlines.iter().filter(|&&v| v == i).take(2) {
                self.charge(1)?;
                out.rule(line - t / 2., top - height, t, height, style.color);
            }
            x += sep(i) + widths.get(i).copied().unwrap_or(0.);
        }
        Some(out)
    }
}

fn piece(b: Boxed, space: f32) -> Option<Piece> {
    let p = Piece { width: b.width, ascent: b.ascent.max(0.), descent: b.descent.max(0.), space, ops: b.ops };
    let fine = [p.width, p.ascent, p.descent, p.space].iter().all(|v| v.is_finite() && v.abs() <= MAX_EXTENT)
        && p.ops.iter().all(|op| match *op {
            Op::Glyph { x, y, .. } => x.abs() <= MAX_EXTENT * 2. && y.abs() <= MAX_EXTENT * 2.,
            Op::Rect { x, y, w, h, .. } => [x, y, w, h].iter().all(|v| v.abs() <= MAX_EXTENT * 2.),
            Op::Line { x0, y0, x1, y1, .. } => [x0, y0, x1, y1].iter().all(|v| v.abs() <= MAX_EXTENT * 2.),
        });
    fine.then_some(p)
}

pub(crate) fn layout(nodes: &[Node], display: bool) -> Option<Formula> {
    let mut setter = Setter { m: font::metrics(), ops: 0 };
    let style = Style { level: if display { Level::Display } else { Level::Text }, cramped: false, color: None };
    let mut items = setter.items(nodes, style)?;
    settle_bins(&mut items);
    // Break after a relation or binary operator, never between two relations.
    let mut pieces = Vec::new();
    let mut run: Vec<Item> = Vec::new();
    let mut last: Option<Class> = None;
    let mut space = 0.;
    let mut lead = 0.;
    for item in items {
        match item {
            Item::Atom(class, b) => {
                let gap = last.map_or(0., |l| spacing(l, class, style));
                let breaks = matches!(last, Some(Class::Rel | Class::Bin)) && class != Class::Rel && !run.is_empty();
                if breaks {
                    pieces.push(piece(join(std::mem::take(&mut run), style), space)?);
                    space = gap + lead;
                    lead = 0.;
                } else if gap != 0. {
                    run.push(Item::Kern(gap));
                }
                last = Some(class);
                // Spaced above, so it goes in as an ordinary atom, which `join` sets flush.
                run.push(Item::Atom(Class::Ord, b));
            }
            Item::Kern(w) => run.push(Item::Kern(w)),
            Item::Middle(_) => {}
        }
    }
    if !run.is_empty() {
        pieces.push(piece(join(run, style), space)?);
    }
    pieces.retain(|p| p.width != 0. || !p.ops.is_empty());
    let total: f32 = pieces.iter().map(|p| p.width + p.space).sum();
    (!pieces.is_empty() && pieces.iter().any(|p| !p.ops.is_empty()) && total <= MAX_EXTENT * 2.).then_some(Formula { pieces })
}
