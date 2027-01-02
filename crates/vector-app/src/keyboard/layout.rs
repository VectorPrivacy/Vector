//! Which keys there are and where they sit. Drawing, clicks and both sticks read the same
//! rectangles, so what is lit is always what gets typed.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Char(char),
    Space,
    Back,
    Enter,
    Shift,
    Symbols,
    Emoji,
    Paste,
    Hide,
    Shuffle,
    /// The nth suggested word.
    Word(u8),
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn mid(&self) -> [f32; 2] {
        [self.x + self.w / 2., self.y + self.h / 2.]
    }

    /// How far `p` is outside, 0 within.
    pub fn away(&self, p: [f32; 2]) -> f32 {
        let dx = (self.x - p[0]).max(p[0] - self.x - self.w).max(0.);
        let dy = (self.y - p[1]).max(p[1] - self.y - self.h).max(0.);
        dx.hypot(dy)
    }

    /// How far `p` is from its middle in sizes of itself: under a half within, whatever its shape.
    pub fn off(&self, p: [f32; 2]) -> f32 {
        let m = self.mid();
        ((p[0] - m[0]).abs() / self.w).max((p[1] - m[1]).abs() / self.h)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cap {
    pub key: Key,
    pub at: Rect,
    /// Its row, the suggestions being none.
    pub row: Option<u8>,
    /// The digit a hold types, printed small in the corner.
    pub hint: Option<char>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    Text,
    /// A password: no suggestions, no accents, nothing lit in colour.
    Secret,
    /// Digits only.
    Pin,
}

/// Where the letters go on a language's own keyboards.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Letters {
    #[default]
    Qwerty,
    Qwertz,
    Azerty,
}

impl Letters {
    pub fn of(lang: &str) -> Self {
        match lang.split(['-', '_']).next().unwrap_or_default() {
            "de" | "cs" | "sk" | "hu" | "sl" | "hr" | "sq" => Letters::Qwertz,
            "fr" => Letters::Azerty,
            _ => Letters::Qwerty,
        }
    }

    fn rows(self) -> [&'static str; 3] {
        match self {
            Letters::Qwerty => ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
            Letters::Qwertz => ["qwertzuiop", "asdfghjkl", "yxcvbnm"],
            Letters::Azerty => ["azertyuiop", "qsdfghjklm", "wxcvbn"],
        }
    }
}

/// Everything that decides the rectangles.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spec {
    pub mode: Mode,
    pub letters: Letters,
    pub symbols: bool,
    /// A gap down the middle, for thumbs at a tablet's edges.
    pub split: bool,
    pub width: f32,
    pub key_h: f32,
    pub gap: f32,
}

const SYMBOLS: [&str; 3] = ["1234567890", "@#$%&*-+(", "\"':;/?!"];

pub const BAR: f32 = 34.;
/// A row's inset where it holds one key fewer than the widest.
const INSET: f32 = 0.046;
const SIDE: f32 = 0.38;

pub struct Laid {
    pub caps: Vec<Cap>,
    pub width: f32,
    pub height: f32,
}

/// The characters the shuffle deals out, in the order the rows take them.
pub fn dealt(spec: &Spec) -> Vec<char> {
    match spec.mode {
        Mode::Pin => "1234567890".chars().collect(),
        _ if spec.symbols => SYMBOLS.concat().chars().collect(),
        _ => spec.letters.rows().concat().chars().collect(),
    }
}

/// `deal` replaces the letters or digits in reading order; empty leaves them where they belong.
pub fn lay(spec: &Spec, deal: &[char]) -> Laid {
    let Spec { mode, letters, symbols, split, width, key_h, gap } = *spec;
    let pad = gap + 3.;
    let mut caps = Vec::with_capacity(44);
    let inner = width - 2. * gap;
    let mut y = pad;
    if mode != Mode::Pin {
        if mode == Mode::Text {
            let w = (inner - 2. * gap) / 3.;
            for i in 0..3u8 {
                let at = Rect { x: gap + i as f32 * (w + gap), y, w, h: BAR };
                caps.push(Cap { key: Key::Word(i), at, row: None, hint: None });
            }
        } else {
            caps.push(Cap { key: Key::Shuffle, at: Rect { x: width - gap - 112., y, w: 112., h: BAR }, row: None, hint: None });
        }
        y += BAR + gap;
    }
    let mut put = |row: u8, keys: &[(Key, f32)], from: f32, room: f32| {
        let flex: f32 = keys.iter().map(|k| k.1).sum();
        let unit = (room - gap * (keys.len() - 1) as f32) / flex;
        let mut x = from;
        for &(key, f) in keys {
            let hint = match key {
                Key::Char(c) if row == 0 && mode == Mode::Text && !symbols => {
                    letters.rows()[0].chars().position(|l| l == c).and_then(|i| "1234567890".chars().nth(i))
                }
                _ => None,
            };
            caps.push(Cap { key, at: Rect { x, y: y + row as f32 * (key_h + gap), w: unit * f, h: key_h }, row: Some(row), hint });
            x += unit * f + gap;
        }
    };
    let mut deal = deal.iter().copied();
    let mut chars = |row: &str| -> Vec<(Key, f32)> { row.chars().map(|c| (Key::Char(deal.next().unwrap_or(c)), 1.)).collect() };
    if mode == Mode::Pin {
        for (row, digits) in ["123", "456", "789"].into_iter().enumerate() {
            put(row as u8, &chars(digits), gap, inner);
        }
        let zero = chars("0");
        put(3, &[(Key::Shuffle, 1.), zero[0], (Key::Back, 1.)], gap, inner);
    } else {
        let set = if symbols { SYMBOLS } else { letters.rows() };
        let rows = set.map(&mut chars);
        let end = if split { 1.3 } else { 1.5 };
        let mut third = vec![(Key::Shift, end)];
        third.extend(&rows[2]);
        third.push((Key::Back, end));
        let secret = mode == Mode::Secret;
        let mut left = vec![(Key::Symbols, 1.5)];
        if secret {
            left.push((Key::Char('.'), 1.));
        } else {
            left.push((Key::Emoji, 1.2));
        }
        left.push((Key::Paste, 1.2));
        let right = [(Key::Hide, 1.2), (Key::Enter, 1.8)];
        if split {
            let side = inner * SIDE;
            let far = gap + inner - side;
            for (row, keys) in [&rows[0], &rows[1], &third].into_iter().enumerate() {
                let (a, b) = keys.split_at(keys.len().div_ceil(2));
                put(row as u8, a, gap, side);
                put(row as u8, b, far, side);
            }
            left.push((Key::Space, 3.));
            put(3, &left, gap, side);
            put(3, &[(Key::Space, 3.), right[0], right[1]], far, side);
        } else {
            put(0, &rows[0], gap, inner);
            let inset = if rows[1].len() < rows[0].len() { width * INSET } else { 0. };
            put(1, &rows[1], gap + inset, inner - 2. * inset);
            put(2, &third, gap, inner);
            if !secret {
                left.push((Key::Char(','), 1.));
            }
            left.push((Key::Space, 3.6));
            if !secret {
                left.push((Key::Char('.'), 1.));
            }
            left.extend(right);
            put(3, &left, gap, inner);
        }
    }
    Laid { caps, width, height: y + 4. * key_h + 3. * gap + pad }
}

/// What holding `c` offers besides it, the likeliest first.
pub fn alternates(c: char, hint: Option<char>) -> Vec<char> {
    let more = match c {
        'e' => "éèêëęė",
        't' => "þť",
        'y' => "ýÿ",
        'u' => "úùûüůū",
        'i' => "íìîïıī",
        'o' => "óòôöøõœ",
        'a' => "áàâäãåąæ",
        's' => "ßśš",
        'd' => "ðď",
        'g' => "ğ",
        'c' => "çćč",
        'n' => "ñńň",
        'l' => "ł",
        'r' => "řŕ",
        'z' => "žżź",
        '.' => "…!?",
        ',' => ";:",
        '-' => "–_",
        '(' => ")[]{}",
        '"' => "“”«»",
        '\'' => "‘’`",
        '/' => "\\|",
        '$' => "€£¥₿",
        '+' => "=±×÷",
        '*' => "•°",
        '?' => "¿",
        '!' => "¡",
        '&' => "§",
        '#' => "~^<>",
        _ => "",
    };
    hint.into_iter().chain(more.chars()).collect()
}

/// The key an accented letter is typed from.
pub fn base(c: char) -> char {
    if c.is_ascii() { c } else { ('a'..='z').find(|&k| alternates(k, None).contains(&c)).unwrap_or(c) }
}

/// `c` shifted; ß stays, as it has no single capital people type.
pub fn upper(c: char, turkic: bool) -> char {
    match c {
        'i' if turkic => 'İ',
        'ı' => 'I',
        _ => {
            let mut up = c.to_uppercase();
            match (up.next(), up.next()) {
                (Some(u), None) => u,
                _ => c,
            }
        }
    }
}
