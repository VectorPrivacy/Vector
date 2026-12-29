//! LaTeX maths source into a tree. Every recursion and every node is counted, so hostile input
//! runs into a limit rather than the stack or the heap.

use crate::symbols::{self, Alphabet, Class};

/// Groups, arguments, fences and environments nested deeper than this fail.
const MAX_DEPTH: u32 = 24;
const MAX_NODES: u32 = 2500;
const MAX_CELLS: usize = 400;
const MAX_COLUMNS: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Level {
    Display,
    Text,
    Script,
    ScriptScript,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Align {
    Left,
    Centre,
    Right,
}

#[derive(Debug)]
pub(crate) struct Grid {
    pub rows: Vec<Vec<Vec<Node>>>,
    /// Extra space under each row, from `\\[len]`, in em.
    pub gaps: Vec<f32>,
    pub columns: Vec<Align>,
    /// Space before each column (and after the last), in em.
    pub seps: Vec<f32>,
    /// Columns a vertical rule precedes, the column count meaning the right edge.
    pub vlines: Vec<usize>,
    /// Rows a horizontal rule precedes, the row count meaning the bottom.
    pub hlines: Vec<usize>,
    pub level: Level,
    /// Row height against the usual baseline skip.
    pub stretch: f32,
    /// Extra space between rows (`aligned` and friends).
    pub jot: f32,
}

#[derive(Debug)]
pub(crate) enum Node {
    Symbol { c: char, class: Class },
    /// A large operator; `limits` is set by `\limits` or `\nolimits`, else `under` decides.
    Big { c: char, under: bool },
    /// Upright words: a function name or `\text`.
    Word { text: String, class: Class, under: bool },
    Group(Vec<Node>),
    Scripts { base: Option<Box<Node>>, sub: Option<Vec<Node>>, sup: Option<Vec<Node>>, limits: Option<bool> },
    Fraction { num: Vec<Node>, den: Vec<Node>, rule: bool, fences: Option<(Option<char>, Option<char>)>, level: Option<Level> },
    Root { index: Option<Vec<Node>>, body: Vec<Node> },
    Fenced { open: Option<char>, close: Option<char>, body: Vec<Node> },
    Middle(Option<char>),
    Sized { c: Option<char>, size: u8, class: Class },
    Accent { mark: char, stretch: bool, body: Vec<Node> },
    Bar { over: bool, body: Vec<Node> },
    /// `\overbrace` and `\underbrace`, whose scripts label the brace.
    Brace { over: bool, mark: char, body: Vec<Node> },
    Arrow { mark: char, above: Vec<Node>, below: Vec<Node> },
    Stack { base: Vec<Node>, above: Option<Vec<Node>>, below: Option<Vec<Node>>, class: Class },
    Space(f32),
    Level(Level),
    Color { color: u32, body: Vec<Node> },
    As { class: Class, body: Vec<Node> },
    Boxed(Vec<Node>),
    Cancel { up: bool, down: bool, body: Vec<Node> },
    Phantom { width: bool, height: bool, shown: bool, body: Vec<Node> },
    Grid(Box<Grid>),
}

#[derive(Clone, Debug, PartialEq)]
enum Token<'a> {
    Command(&'a str),
    Char(char),
    Space,
}

#[derive(Clone, Copy, PartialEq)]
enum Until {
    End,
    Brace,
    Bracket,
    Right,
    Cell,
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    depth: u32,
    nodes: u32,
    cells: usize,
    alphabet: Alphabet,
}

pub(crate) fn parse(src: &str) -> Option<Vec<Node>> {
    if src.len() > crate::MAX_SOURCE {
        return None;
    }
    let mut p = Parser { src, pos: 0, depth: 0, nodes: 0, cells: 0, alphabet: Alphabet::Normal };
    let list = p.list(Until::Cell)?;
    if p.peek().is_none() {
        return (!list.is_empty()).then_some(list);
    }
    // `\\` outside any environment stacks centred lines; `&` there means nothing.
    let mut rows = vec![vec![list]];
    let mut gaps = vec![0.];
    while let Some(t) = p.next() {
        if t != Token::Command("\\") {
            return None;
        }
        *gaps.last_mut()? = p.row_gap()?;
        rows.push(vec![p.list(Until::Cell)?]);
        gaps.push(0.);
        p.count_cell()?;
    }
    if rows.last()?.first()?.is_empty() {
        rows.pop();
    }
    let grid = Grid {
        rows,
        gaps,
        columns: vec![Align::Centre],
        seps: vec![0., 0.],
        vlines: Vec::new(),
        hlines: Vec::new(),
        level: Level::Display,
        stretch: 1.,
        jot: 0.3,
    };
    Some(vec![Node::Grid(Box::new(grid))])
}

/// A TeX length such as `2em`, `-3mu` or `4pt`, in em.
fn length(s: &str) -> Option<f32> {
    let s = s.trim();
    let at = s.find(|c: char| c.is_ascii_alphabetic())?;
    let (num, unit) = s.split_at(at);
    let v: f32 = num.trim().parse().ok()?;
    let v = v * match unit.trim() {
        "em" => 1.,
        "ex" => 0.431,
        "mu" => 1. / 18.,
        "pt" => 0.1,
        "px" => 0.075,
        "pc" => 1.2,
        "cm" => 2.845,
        "mm" => 0.2845,
        "in" => 7.227,
        "bp" => 0.1004,
        _ => return None,
    };
    (v.is_finite() && v.abs() <= 50.).then_some(v)
}

fn delimiter_char(c: char) -> Option<Option<char>> {
    Some(match c {
        '.' => None,
        '(' | ')' | '[' | ']' | '|' | '/' | '‖' | '⟨' | '⟩' | '⌊' | '⌋' | '⌈' | '⌉' | '{' | '}' | '↑' | '↓' | '↕' | '⇑' | '⇓' | '⇕' | '⟮' | '⟯' | '⎰' | '⎱' | '\\' => Some(c),
        '<' => Some('⟨'),
        '>' => Some('⟩'),
        _ => return None,
    })
}

impl<'a> Parser<'a> {
    fn lex(&self) -> Option<(Token<'a>, usize)> {
        let rest = &self.src[self.pos..];
        let c = rest.chars().next()?;
        if c == '\\' {
            let tail = &rest[1..];
            let letters = tail.bytes().take_while(u8::is_ascii_alphabetic).count();
            let len = if letters > 0 { letters } else { tail.chars().next().map_or(0, char::len_utf8) };
            return Some((Token::Command(&tail[..len]), 1 + len));
        }
        if c.is_whitespace() {
            let len = rest.len() - rest.trim_start().len();
            return Some((Token::Space, len));
        }
        Some((Token::Char(c), c.len_utf8()))
    }

    /// The next token that isn't space.
    fn peek(&mut self) -> Option<Token<'a>> {
        loop {
            let (t, len) = self.lex()?;
            if t != Token::Space {
                return Some(t);
            }
            self.pos += len;
        }
    }

    fn next(&mut self) -> Option<Token<'a>> {
        self.peek()?;
        let (t, len) = self.lex()?;
        self.pos += len;
        Some(t)
    }

    fn eat(&mut self, c: char) -> bool {
        let found = self.peek() == Some(Token::Char(c));
        if found {
            self.pos += c.len_utf8();
        }
        found
    }

    fn count(&mut self) -> Option<()> {
        self.nodes += 1;
        (self.nodes <= MAX_NODES).then_some(())
    }

    fn count_cell(&mut self) -> Option<()> {
        self.cells += 1;
        (self.cells <= MAX_CELLS).then_some(())
    }

    /// Parses up to what `until` names. A `Cell` list stops before `&`, `\\` and `\end`; the
    /// others consume their closer.
    fn list(&mut self, until: Until) -> Option<Vec<Node>> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return None;
        }
        let alphabet = self.alphabet;
        let list = self.items(until);
        self.alphabet = alphabet;
        self.depth -= 1;
        list
    }

    fn items(&mut self, until: Until) -> Option<Vec<Node>> {
        let mut out: Vec<Node> = Vec::new();
        loop {
            let Some(t) = self.peek() else {
                return matches!(until, Until::End | Until::Cell).then_some(out);
            };
            match t {
                Token::Char('}') => {
                    if until == Until::Brace {
                        self.pos += 1;
                        return Some(out);
                    }
                    return None;
                }
                Token::Char(']') if until == Until::Bracket => {
                    self.pos += 1;
                    return Some(out);
                }
                Token::Command("right") => return (until == Until::Right).then_some(out),
                Token::Char('&') | Token::Command("\\" | "end" | "cr") => return (until == Until::Cell).then_some(out),
                Token::Char(c @ ('^' | '_' | '\'' | '’')) => self.script(&mut out, c)?,
                Token::Command(name @ ("limits" | "nolimits")) => {
                    self.next();
                    let set = Some(name == "limits");
                    match out.pop()? {
                        Node::Scripts { base, sub, sup, .. } => out.push(Node::Scripts { base, sub, sup, limits: set }),
                        base => out.push(Node::Scripts { base: Some(Box::new(base)), sub: None, sup: None, limits: set }),
                    }
                }
                Token::Command(name @ ("over" | "choose" | "atop" | "brace" | "brack")) => {
                    self.next();
                    let den = self.list(until)?;
                    let fences = match name {
                        "choose" => Some((Some('('), Some(')'))),
                        "brace" => Some((Some('{'), Some('}'))),
                        "brack" => Some((Some('['), Some(']'))),
                        _ => None,
                    };
                    self.count()?;
                    return Some(vec![Node::Fraction { num: out, den, rule: name == "over", fences, level: None }]);
                }
                // A switch applies to the rest of its group.
                Token::Command("color") => {
                    self.next();
                    let color = symbols::color(self.raw_group()?.trim())?;
                    let body = self.list(until)?;
                    self.count()?;
                    out.push(Node::Color { color, body });
                    return Some(out);
                }
                Token::Command(name @ ("rm" | "bf" | "it" | "sf" | "tt" | "cal" | "frak")) => {
                    self.next();
                    self.alphabet = symbols::alphabet(name)?;
                }
                _ => {
                    self.count()?;
                    if let Some(node) = self.atom()? {
                        out.push(node);
                    }
                }
            }
        }
    }

    fn script(&mut self, out: &mut Vec<Node>, c: char) -> Option<()> {
        self.count()?;
        let (base, mut sub, mut sup, limits) = match out.pop() {
            Some(Node::Scripts { base, sub, sup, limits }) => (base, sub, sup, limits),
            // Space and style switches take no scripts.
            Some(n @ (Node::Space(_) | Node::Level(_))) => {
                out.push(n);
                (None, None, None, None)
            }
            other => (other.map(Box::new), None, None, None),
        };
        match c {
            '\'' | '’' => {
                if sup.is_some() {
                    return None;
                }
                let mut primes = 0;
                while self.eat('\'') || self.eat('’') {
                    primes += 1;
                    if primes > 8 {
                        return None;
                    }
                }
                // Separate primes: only the single one has a script-size cut.
                let mut list: Vec<Node> = (0..primes).map(|_| Node::Symbol { c: '′', class: Class::Ord }).collect();
                // `f'^2` keeps both in one superscript.
                if self.eat('^') {
                    list.extend(self.argument()?);
                }
                sup = Some(list);
            }
            '^' => {
                self.next();
                if sup.is_some() {
                    return None;
                }
                sup = Some(self.argument()?);
            }
            _ => {
                self.next();
                if sub.is_some() {
                    return None;
                }
                sub = Some(self.argument()?);
            }
        }
        out.push(Node::Scripts { base, sub, sup, limits });
        Some(())
    }

    /// One argument: a braced group, or a single token.
    fn argument(&mut self) -> Option<Vec<Node>> {
        if self.eat('{') {
            return self.list(Until::Brace);
        }
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return None;
        }
        self.count()?;
        let node = match self.peek()? {
            Token::Char('}' | '^' | '_' | '&') | Token::Command("\\" | "end" | "right") => return None,
            // `\frac12` is one digit each.
            Token::Char(c) if c.is_ascii_digit() => {
                self.pos += 1;
                Some(self.symbol(c))
            }
            _ => self.atom()?,
        };
        self.depth -= 1;
        Some(node.into_iter().collect())
    }

    fn symbol(&self, c: char) -> Node {
        let c = match c {
            '-' => '−',
            '*' => '∗',
            _ => c,
        };
        let class = symbols::class_of(c);
        Node::Symbol { c: symbols::styled(c, self.alphabet), class }
    }

    /// The raw text of a `{…}` group, braces balanced.
    fn raw_group(&mut self) -> Option<&'a str> {
        if !self.eat('{') {
            return None;
        }
        let start = self.pos;
        let mut open = 1u32;
        let bytes = self.src.as_bytes();
        while self.pos < bytes.len() {
            match bytes[self.pos] {
                b'\\' => self.pos += 1,
                b'{' => open += 1,
                b'}' => {
                    open -= 1;
                    if open == 0 {
                        let inner = &self.src[start..self.pos];
                        self.pos += 1;
                        return Some(inner);
                    }
                }
                _ => {}
            }
            self.pos += 1;
        }
        None
    }

    fn delimiter(&mut self) -> Option<Option<char>> {
        match self.next()? {
            Token::Char(c) => delimiter_char(c),
            Token::Command(name) => {
                let c = match name {
                    "backslash" => '\\',
                    "{" => '{',
                    "}" => '}',
                    _ => symbols::symbol(name)?.0,
                };
                delimiter_char(c)
            }
            Token::Space => None,
        }
    }

    fn row_gap(&mut self) -> Option<f32> {
        // `\\*` and `\\[2pt]`; a bracket after a space belongs to the next row.
        if self.src[self.pos..].starts_with('*') {
            self.pos += 1;
        }
        if !self.src[self.pos..].starts_with('[') {
            return Some(0.);
        }
        let end = self.src[self.pos..].find(']')?;
        let len = length(&self.src[self.pos + 1..self.pos + end])?;
        self.pos += end + 1;
        Some(len.clamp(0., 4.))
    }

    /// `\text` content: words kept with their spaces, `$…$` switching back to maths.
    fn text(&mut self, raw: &str, alphabet: Alphabet, out: &mut Vec<Node>) -> Option<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return None;
        }
        let mut word = String::new();
        let mut i = 0;
        macro_rules! flush {
            () => {
                if !word.is_empty() {
                    self.count()?;
                    let text = word.chars().map(|c| if c.is_ascii_alphanumeric() { symbols::styled(c, alphabet) } else { c }).collect();
                    word.clear();
                    out.push(Node::Word { text, class: Class::Ord, under: false });
                }
            };
        }
        while i < raw.len() {
            let c = raw[i..].chars().next()?;
            i += c.len_utf8();
            match c {
                '{' | '}' => {}
                '~' => word.push('\u{a0}'),
                '$' => {
                    let end = raw[i..].find('$')?;
                    flush!();
                    let mut inner = Parser { src: &raw[i..i + end], pos: 0, depth: self.depth, nodes: self.nodes, cells: self.cells, alphabet: Alphabet::Normal };
                    let list = inner.list(Until::End)?;
                    (self.nodes, self.cells) = (inner.nodes, inner.cells);
                    out.push(Node::Group(list));
                    i += end + 1;
                }
                '\\' => {
                    let tail = &raw[i..];
                    let letters = tail.bytes().take_while(u8::is_ascii_alphabetic).count();
                    if letters == 0 {
                        let e = tail.chars().next()?;
                        i += e.len_utf8();
                        match e {
                            '{' | '}' | '$' | '%' | '_' | '&' | '#' => word.push(e),
                            ' ' | ',' | ';' | ':' => word.push(' '),
                            _ => return None,
                        }
                        continue;
                    }
                    let name = &tail[..letters];
                    i += letters;
                    let inner_alphabet = match name {
                        "textbf" => Alphabet::Bold,
                        "textit" | "emph" => Alphabet::Italic,
                        "textrm" | "textup" | "textnormal" => Alphabet::Roman,
                        "textsf" => Alphabet::Sans,
                        "texttt" => Alphabet::Mono,
                        _ => return None,
                    };
                    let mut p = Parser { src: &raw[i..], pos: 0, depth: self.depth, nodes: 0, cells: 0, alphabet };
                    let group = p.raw_group()?;
                    i += p.pos;
                    flush!();
                    self.text(group, inner_alphabet, out)?;
                }
                c if c.is_whitespace() => {
                    if !word.ends_with(' ') {
                        word.push(' ');
                    }
                }
                c => word.push(c),
            }
        }
        flush!();
        self.depth -= 1;
        Some(())
    }

    fn atom(&mut self) -> Option<Option<Node>> {
        let node = match self.next()? {
            Token::Char('{') => Node::Group(self.list(Until::Brace)?),
            Token::Char('~') => Node::Space(1. / 3.),
            Token::Char('$' | '#') => return None,
            Token::Char(c) => self.symbol(c),
            Token::Command(name) => return self.command(name),
            Token::Space => return Some(None),
        };
        Some(Some(node))
    }

    fn in_alphabet(&mut self, alphabet: Alphabet) -> Option<Vec<Node>> {
        let was = std::mem::replace(&mut self.alphabet, alphabet);
        let body = self.argument();
        self.alphabet = was;
        body
    }

    fn command(&mut self, name: &'a str) -> Option<Option<Node>> {
        use Node as N;
        // Three spaced dots, as TeX sets them: the font's own ellipses are tighter.
        let dot = match name {
            "ldots" | "dots" | "dotsc" | "dotso" => Some('.'),
            "cdots" | "dotsb" | "dotsm" | "dotsi" => Some('⋅'),
            _ => None,
        };
        if let Some(c) = dot {
            let body = (0..3).map(|_| N::Symbol { c, class: Class::Punct }).collect();
            return Some(Some(N::As { class: Class::Inner, body }));
        }
        if let Some((c, class)) = symbols::symbol(name) {
            let c = if name.starts_with("var") || c.is_ascii() { c } else { symbols::styled(c, self.alphabet) };
            return Some(Some(N::Symbol { c, class }));
        }
        if let Some((c, under)) = symbols::big_operator(name) {
            return Some(Some(N::Big { c, under }));
        }
        if let Some((text, under)) = symbols::function(name) {
            return Some(Some(N::Word { text: text.into(), class: Class::Op, under }));
        }
        if let Some((mark, stretch)) = symbols::accent(name) {
            let body = self.argument()?;
            return Some(Some(N::Accent { mark, stretch, body }));
        }
        if let Some(mark) = symbols::arrow(name) {
            let below = if self.eat('[') { self.list(Until::Bracket)? } else { Vec::new() };
            let above = self.argument()?;
            return Some(Some(N::Arrow { mark, above, below }));
        }
        if let Some(alphabet) = symbols::alphabet(name) {
            let body = self.in_alphabet(alphabet)?;
            return Some(Some(N::Group(body)));
        }
        let node = match name {
            "frac" | "dfrac" | "tfrac" | "cfrac" | "binom" | "dbinom" | "tbinom" => {
                let level = match name {
                    "dfrac" | "cfrac" | "dbinom" => Some(Level::Display),
                    "tfrac" | "tbinom" => Some(Level::Text),
                    _ => None,
                };
                let num = self.argument()?;
                let den = self.argument()?;
                let binom = name.ends_with("binom");
                N::Fraction { num, den, rule: !binom, fences: binom.then_some((Some('('), Some(')'))), level }
            }
            "sqrt" => {
                let index = if self.eat('[') { Some(self.list(Until::Bracket)?) } else { None };
                N::Root { index, body: self.argument()? }
            }
            "left" => {
                let open = self.delimiter()?;
                let body = self.list(Until::Right)?;
                self.next()?;
                let close = self.delimiter()?;
                N::Fenced { open, close, body }
            }
            "middle" => N::Middle(self.delimiter()?),
            "big" | "Big" | "bigg" | "Bigg" | "bigl" | "Bigl" | "biggl" | "Biggl" | "bigr" | "Bigr" | "biggr" | "Biggr" | "bigm" | "Bigm" | "biggm" | "Biggm" => {
                let base = name.trim_end_matches(['l', 'r', 'm']);
                let size = match base {
                    "big" => 1,
                    "Big" => 2,
                    "bigg" => 3,
                    _ => 4,
                };
                let class = match name.as_bytes()[base.len()..].first() {
                    Some(b'l') => Class::Open,
                    Some(b'r') => Class::Close,
                    Some(b'm') => Class::Rel,
                    _ => Class::Ord,
                };
                N::Sized { c: self.delimiter()?, size, class }
            }
            "overline" => N::Bar { over: true, body: self.argument()? },
            "underline" => N::Bar { over: false, body: self.argument()? },
            "overbrace" => N::Brace { over: true, mark: '⏞', body: self.argument()? },
            "underbrace" => N::Brace { over: false, mark: '⏟', body: self.argument()? },
            "overbracket" => N::Brace { over: true, mark: '⎴', body: self.argument()? },
            "underbracket" => N::Brace { over: false, mark: '⎵', body: self.argument()? },
            "overset" | "stackrel" => {
                let above = Some(self.argument()?);
                let base = self.argument()?;
                let class = if name == "stackrel" { Class::Rel } else { class_of_list(&base) };
                N::Stack { base, above, below: None, class }
            }
            "underset" => {
                let below = Some(self.argument()?);
                let base = self.argument()?;
                let class = class_of_list(&base);
                N::Stack { base, above: None, below, class }
            }
            "substack" => {
                if !self.eat('{') {
                    return None;
                }
                let grid = self.rows(vec![Align::Centre], vec![0., 0.], Vec::new(), Level::Script)?;
                if !self.eat('}') {
                    return None;
                }
                N::Grid(Box::new(grid))
            }
            "not" => {
                let base = self.argument()?;
                match base.as_slice() {
                    [N::Symbol { c, class }] => {
                        let negated = match c {
                            '=' => Some('≠'),
                            '∈' => Some('∉'),
                            '∋' => Some('∌'),
                            '≡' => Some('≢'),
                            '<' => Some('≮'),
                            '>' => Some('≯'),
                            '≤' => Some('≰'),
                            '≥' => Some('≱'),
                            '⊂' => Some('⊄'),
                            '⊃' => Some('⊅'),
                            '⊆' => Some('⊈'),
                            '⊇' => Some('⊉'),
                            '∼' => Some('≁'),
                            '≃' => Some('≄'),
                            '≅' => Some('≇'),
                            '≈' => Some('≉'),
                            '∃' => Some('∄'),
                            '∣' => Some('∤'),
                            '∥' => Some('∦'),
                            '→' => Some('↛'),
                            '←' => Some('↚'),
                            '⇒' => Some('⇏'),
                            _ => None,
                        };
                        match negated {
                            Some(c) => N::Symbol { c, class: *class },
                            None => N::Cancel { up: true, down: false, body: base },
                        }
                    }
                    _ => return None,
                }
            }
            "text" | "textrm" | "textnormal" | "textup" | "mbox" | "hbox" | "textbf" | "textit" | "textsf" | "texttt" | "emph" => {
                let alphabet = match name {
                    "textbf" => Alphabet::Bold,
                    "textit" | "emph" => Alphabet::Italic,
                    "textsf" => Alphabet::Sans,
                    "texttt" => Alphabet::Mono,
                    _ => Alphabet::Roman,
                };
                let raw = self.raw_group()?;
                let mut out = Vec::new();
                self.text(raw, alphabet, &mut out)?;
                N::As { class: Class::Ord, body: out }
            }
            "operatorname" | "operatornamewithlimits" => {
                let under = name.ends_with("limits") || self.src[self.pos..].starts_with('*');
                if self.src[self.pos..].starts_with('*') {
                    self.pos += 1;
                }
                let raw = self.raw_group()?;
                let text = raw.replace("\\,", "\u{2009}").replace("\\ ", " ");
                if text.contains(['\\', '{', '$']) {
                    return None;
                }
                N::Word { text: text.trim().into(), class: Class::Op, under }
            }
            "mathop" | "mathrel" | "mathbin" | "mathord" | "mathopen" | "mathclose" | "mathpunct" | "mathinner" => {
                let class = match name {
                    "mathop" => Class::Op,
                    "mathrel" => Class::Rel,
                    "mathbin" => Class::Bin,
                    "mathopen" => Class::Open,
                    "mathclose" => Class::Close,
                    "mathpunct" => Class::Punct,
                    "mathinner" => Class::Inner,
                    _ => Class::Ord,
                };
                N::As { class, body: self.argument()? }
            }
            "textcolor" | "colorbox" => {
                if name == "colorbox" {
                    return None;
                }
                let color = symbols::color(self.raw_group()?.trim())?;
                N::Color { color, body: self.argument()? }
            }
            "boxed" | "fbox" => N::Boxed(self.argument()?),
            "cancel" => N::Cancel { up: true, down: false, body: self.argument()? },
            "bcancel" => N::Cancel { up: false, down: true, body: self.argument()? },
            "xcancel" => N::Cancel { up: true, down: true, body: self.argument()? },
            "phantom" => N::Phantom { width: true, height: true, shown: false, body: self.argument()? },
            "hphantom" => N::Phantom { width: true, height: false, shown: false, body: self.argument()? },
            "vphantom" => N::Phantom { width: false, height: true, shown: false, body: self.argument()? },
            "smash" => N::Phantom { width: true, height: false, shown: true, body: self.argument()? },
            "mathstrut" => N::Phantom { width: false, height: true, shown: false, body: vec![N::Symbol { c: '(', class: Class::Ord }] },
            "displaystyle" => N::Level(Level::Display),
            "textstyle" => N::Level(Level::Text),
            "scriptstyle" => N::Level(Level::Script),
            "scriptscriptstyle" => N::Level(Level::ScriptScript),
            "," | "thinspace" => N::Space(3. / 18.),
            ":" | ">" | "medspace" => N::Space(4. / 18.),
            ";" | "thickspace" => N::Space(5. / 18.),
            "!" | "negthinspace" => N::Space(-3. / 18.),
            "negmedspace" => N::Space(-4. / 18.),
            "negthickspace" => N::Space(-5. / 18.),
            " " | "nobreakspace" | "space" => N::Space(1. / 3.),
            "enspace" | "enskip" => N::Space(0.5),
            "quad" => N::Space(1.),
            "qquad" => N::Space(2.),
            "hspace" | "kern" | "mkern" | "hskip" | "mskip" => {
                if name == "hspace" && self.src[self.pos..].starts_with('*') {
                    self.pos += 1;
                }
                let v = if self.peek() == Some(Token::Char('{')) {
                    length(self.raw_group()?)?
                } else {
                    let rest = &self.src[self.pos..];
                    let num = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | ' ')).len();
                    let end = num + 2;
                    let v = length(rest.get(..end)?)?;
                    self.pos += end;
                    v
                };
                N::Space(v.clamp(-10., 10.))
            }
            "bmod" => N::As { class: Class::Bin, body: vec![N::Word { text: "mod".into(), class: Class::Ord, under: false }] },
            "mod" | "pmod" | "pod" => {
                let body = self.argument()?;
                let mut inner = Vec::new();
                if name != "pod" {
                    inner.push(N::Word { text: "mod".into(), class: Class::Ord, under: false });
                    inner.push(N::Space(1. / 3.));
                }
                inner.extend(body);
                if name != "mod" {
                    inner.insert(0, N::Symbol { c: '(', class: Class::Open });
                    inner.push(N::Symbol { c: ')', class: Class::Close });
                }
                inner.insert(0, N::Space(1.));
                N::Group(inner)
            }
            "tag" => {
                let starred = self.src[self.pos..].starts_with('*');
                if starred {
                    self.pos += 1;
                }
                let raw = self.raw_group()?;
                let mut inner = Vec::new();
                self.text(raw, Alphabet::Roman, &mut inner)?;
                if !starred {
                    inner.insert(0, N::Symbol { c: '(', class: Class::Open });
                    inner.push(N::Symbol { c: ')', class: Class::Close });
                }
                inner.insert(0, N::Space(2.));
                N::Group(inner)
            }
            "label" => {
                self.raw_group()?;
                return Some(None);
            }
            "nonumber" | "notag" | "relax" | "protect" | "allowbreak" | "nobreak" => return Some(None),
            "begin" => self.environment()?,
            _ => return None,
        };
        Some(Some(node))
    }

    /// Rows and cells up to (not including) what ends them.
    fn rows(&mut self, columns: Vec<Align>, seps: Vec<f32>, vlines: Vec<usize>, level: Level) -> Option<Grid> {
        let mut grid = Grid { rows: Vec::new(), gaps: Vec::new(), columns, seps, vlines, hlines: Vec::new(), level, stretch: 1., jot: 0. };
        let mut row = Vec::new();
        loop {
            while row.is_empty() && matches!(self.peek(), Some(Token::Command("hline" | "hdashline"))) {
                self.next();
                if grid.hlines.len() > MAX_CELLS {
                    return None;
                }
                grid.hlines.push(grid.rows.len());
            }
            self.count_cell()?;
            row.push(self.list(Until::Cell)?);
            if row.len() > MAX_COLUMNS {
                return None;
            }
            match self.peek() {
                Some(Token::Char('&')) => {
                    self.next();
                }
                Some(Token::Command("\\" | "cr")) => {
                    self.next();
                    grid.gaps.push(self.row_gap()?);
                    grid.rows.push(std::mem::take(&mut row));
                }
                _ => break,
            }
        }
        // A trailing `\\` leaves one empty row, which isn't one.
        if !(row.len() == 1 && row[0].is_empty() && !grid.rows.is_empty()) {
            grid.rows.push(row);
            grid.gaps.push(0.);
        }
        Some(grid)
    }

    fn environment(&mut self) -> Option<Node> {
        let name = self.raw_group()?;
        let starred = name.ends_with('*');
        let base = name.strip_suffix('*').unwrap_or(name);
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return None;
        }
        let mut fences = None;
        let (mut columns, mut vlines) = (Vec::new(), Vec::new());
        let mut level = Level::Text;
        let (mut stretch, mut jot) = (1., 0.);
        let mut sep = 0.5;
        let mut edges = 0.;
        // Columns that take their alignment from where they fall.
        let mut cycle: Option<fn(usize) -> (Align, f32)> = None;
        let mut fill = Align::Centre;
        match base {
            "matrix" | "pmatrix" | "bmatrix" | "Bmatrix" | "vmatrix" | "Vmatrix" | "smallmatrix" => {
                fences = match base {
                    "pmatrix" => Some(('(', ')')),
                    "bmatrix" => Some(('[', ']')),
                    "Bmatrix" => Some(('{', '}')),
                    "vmatrix" => Some(('|', '|')),
                    "Vmatrix" => Some(('‖', '‖')),
                    _ => None,
                };
                sep = 1.;
                if base == "smallmatrix" {
                    level = Level::Script;
                    sep = 0.278;
                }
                if starred && self.eat('[') {
                    fill = match self.next()? {
                        Token::Char('l') => Align::Left,
                        Token::Char('r') => Align::Right,
                        Token::Char('c') => Align::Centre,
                        _ => return None,
                    };
                    if !self.eat(']') {
                        return None;
                    }
                }
            }
            "cases" | "dcases" | "rcases" | "drcases" => {
                fill = Align::Left;
                sep = 1.;
                stretch = 1.2;
                if base.starts_with('d') {
                    level = Level::Display;
                }
            }
            "aligned" | "align" | "alignat" | "alignedat" | "split" | "flalign" | "eqnarray" => {
                if base.ends_with("at") || base.ends_with("atedat") {
                    self.raw_group()?;
                }
                level = Level::Display;
                jot = 0.3;
                sep = 0.;
                cycle = Some(|i| match i % 2 {
                    0 => (Align::Right, if i == 0 { 0. } else { 1. }),
                    _ => (Align::Left, 0.),
                });
            }
            "gathered" | "gather" | "equation" | "multline" => {
                level = Level::Display;
                jot = 0.3;
                sep = 1.;
            }
            "array" | "darray" | "subarray" => {
                if self.eat('[') {
                    while !self.eat(']') {
                        self.next()?;
                    }
                }
                for c in self.raw_group()?.chars() {
                    match c {
                        'l' => columns.push(Align::Left),
                        'c' => columns.push(Align::Centre),
                        'r' => columns.push(Align::Right),
                        '|' | ':' => vlines.push(columns.len()),
                        c if c.is_whitespace() => {}
                        _ => return None,
                    }
                    if columns.len() > MAX_COLUMNS || vlines.len() > MAX_COLUMNS * 2 {
                        return None;
                    }
                }
                if base == "darray" {
                    level = Level::Display;
                }
                if base == "subarray" {
                    level = Level::Script;
                } else {
                    sep = 1.;
                    edges = 0.5;
                }
            }
            _ => return None,
        }
        let declared = !columns.is_empty();
        let mut grid = self.rows(columns, Vec::new(), vlines, level)?;
        if cycle.is_some() {
            // `{}` opens each right-hand column, so a leading `=` is spaced as a relation.
            for row in &mut grid.rows {
                for cell in row.iter_mut().skip(1).step_by(2) {
                    cell.insert(0, Node::Group(Vec::new()));
                }
            }
        }
        let width = grid.rows.iter().map(Vec::len).max().unwrap_or(0);
        if declared && width > grid.columns.len() {
            return None;
        }
        if !declared {
            grid.columns = (0..width).map(|i| cycle.map_or(fill, |f| f(i).0)).collect();
        }
        grid.seps = (0..=grid.columns.len())
            .map(|i| match i {
                0 => edges,
                i if i == grid.columns.len() => edges,
                i => cycle.map_or(sep, |f| f(i).1),
            })
            .collect();
        grid.stretch = stretch;
        grid.jot = jot;
        if self.next()? != Token::Command("end") || self.raw_group()? != name {
            return None;
        }
        self.depth -= 1;
        let grid = Node::Grid(Box::new(grid));
        Some(match base {
            "cases" | "dcases" => Node::Fenced { open: Some('{'), close: None, body: vec![grid] },
            "rcases" | "drcases" => Node::Fenced { open: None, close: Some('}'), body: vec![grid] },
            _ => match fences {
                Some((a, b)) => Node::Fenced { open: Some(a), close: Some(b), body: vec![grid] },
                None => grid,
            },
        })
    }
}

fn class_of_list(list: &[Node]) -> Class {
    match list {
        [Node::Symbol { class, .. }] => *class,
        [Node::Big { .. }] => Class::Op,
        _ => Class::Ord,
    }
}
