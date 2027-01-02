//! What each command and character is: its glyph, and the class TeX spaces it by.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Class {
    Ord,
    Op,
    Bin,
    Rel,
    Open,
    Close,
    Punct,
    Inner,
}

use Class::*;

/// `\name` → one glyph. Sorted by name; `symbol` searches it.
static SYMBOLS: &[(&str, char, Class)] = &[
    ("#", '#', Ord), ("$", '$', Ord), ("%", '%', Ord), ("&", '&', Ord), ("AA", 'Å', Ord),
    ("Box", '□', Ord), ("Bumpeq", '≎', Rel), ("Cap", '⋒', Bin), ("Cup", '⋓', Bin), ("Delta", 'Δ', Ord),
    ("Diamond", '◇', Ord), ("Downarrow", '⇓', Rel), ("Finv", 'Ⅎ', Ord), ("Gamma", 'Γ', Ord),
    ("Im", 'ℑ', Ord), ("Join", '⋈', Rel), ("Lambda", 'Λ', Ord), ("Leftarrow", '⇐', Rel),
    ("Leftrightarrow", '⇔', Rel), ("Lleftarrow", '⇚', Rel), ("Longleftarrow", '⟸', Rel),
    ("Longleftrightarrow", '⟺', Rel), ("Longrightarrow", '⟹', Rel), ("Lsh", '↰', Rel),
    ("Omega", 'Ω', Ord), ("P", '¶', Ord), ("Phi", 'Φ', Ord), ("Pi", 'Π', Ord), ("Psi", 'Ψ', Ord),
    ("Re", 'ℜ', Ord), ("Rightarrow", '⇒', Rel), ("Rrightarrow", '⇛', Rel), ("Rsh", '↱', Rel),
    ("S", '§', Ord), ("Sigma", 'Σ', Ord), ("Subset", '⋐', Rel), ("Supset", '⋑', Rel),
    ("Theta", 'Θ', Ord), ("Uparrow", '⇑', Rel), ("Updownarrow", '⇕', Rel), ("Upsilon", 'Υ', Ord),
    ("Vdash", '⊩', Rel), ("Vert", '‖', Ord), ("Vvdash", '⊪', Rel), ("Xi", 'Ξ', Ord),
    ("aleph", 'ℵ', Ord), ("alpha", '𝛼', Ord), ("amalg", '⨿', Bin), ("angle", '∠', Ord),
    ("approx", '≈', Rel), ("approxeq", '≊', Rel), ("ast", '∗', Bin), ("asymp", '≍', Rel),
    ("backepsilon", '϶', Rel), ("backprime", '‵', Ord), ("backsim", '∽', Rel), ("backsimeq", '⋍', Rel),
    ("backslash", '\\', Ord), ("barwedge", '⊼', Bin), ("because", '∵', Rel), ("beta", '𝛽', Ord),
    ("beth", 'ℶ', Ord), ("between", '≬', Rel), ("bigcirc", '◯', Bin), ("bigstar", '★', Ord),
    ("bigtriangledown", '▽', Bin), ("bigtriangleup", '△', Bin), ("blacklozenge", '⧫', Ord),
    ("blacksquare", '■', Ord), ("blacktriangle", '▲', Ord), ("blacktriangledown", '▼', Ord),
    ("blacktriangleleft", '◀', Rel), ("blacktriangleright", '▶', Rel), ("bot", '⊥', Ord),
    ("bowtie", '⋈', Rel), ("boxdot", '⊡', Bin), ("boxminus", '⊟', Bin), ("boxplus", '⊞', Bin),
    ("boxtimes", '⊠', Bin), ("bullet", '∙', Bin), ("bumpeq", '≏', Rel), ("cap", '∩', Bin),
    ("cdot", '⋅', Bin), ("cdotp", '⋅', Punct), ("cdots", '⋯', Inner), ("checkmark", '✓', Ord),
    ("chi", '𝜒', Ord), ("circ", '∘', Bin), ("circeq", '≗', Rel), ("circlearrowleft", '↺', Rel),
    ("circlearrowright", '↻', Rel), ("circledR", '®', Ord), ("circledast", '⊛', Bin),
    ("circledcirc", '⊚', Bin), ("circleddash", '⊝', Bin), ("clubsuit", '♣', Ord), ("colon", ':', Punct),
    ("coloneq", '≔', Rel), ("coloneqq", '≔', Rel), ("complement", '∁', Ord), ("cong", '≅', Rel),
    ("copyright", '©', Ord), ("cup", '∪', Bin), ("curlyeqprec", '⋞', Rel), ("curlyeqsucc", '⋟', Rel),
    ("curlyvee", '⋎', Bin), ("curlywedge", '⋏', Bin), ("curvearrowleft", '↶', Rel),
    ("curvearrowright", '↷', Rel), ("dag", '†', Bin), ("dagger", '†', Bin), ("daleth", 'ℸ', Ord),
    ("dashleftarrow", '⇠', Rel), ("dashrightarrow", '⇢', Rel), ("dashv", '⊣', Rel), ("ddag", '‡', Bin),
    ("ddagger", '‡', Bin), ("ddots", '⋱', Inner), ("degree", '°', Ord), ("delta", '𝛿', Ord),
    ("diagdown", '╲', Ord), ("diagup", '╱', Ord), ("diamond", '⋄', Bin), ("diamondsuit", '♢', Ord),
    ("digamma", 'ϝ', Ord), ("div", '÷', Bin), ("divideontimes", '⋇', Bin), ("doteq", '≐', Rel),
    ("doteqdot", '≑', Rel), ("dotplus", '∔', Bin), ("dots", '…', Inner), ("dotsb", '⋯', Inner),
    ("dotsc", '…', Inner), ("dotsi", '⋯', Inner), ("dotsm", '⋯', Inner), ("dotso", '…', Inner),
    ("doublebarwedge", '⩞', Bin), ("downarrow", '↓', Rel), ("downdownarrows", '⇊', Rel),
    ("downharpoonleft", '⇃', Rel), ("downharpoonright", '⇂', Rel), ("ell", 'ℓ', Ord),
    ("emptyset", '∅', Ord), ("epsilon", '𝜖', Ord), ("eqcirc", '≖', Rel), ("eqcolon", '≕', Rel),
    ("eqqcolon", '≕', Rel), ("eqsim", '≂', Rel), ("eqslantgtr", '⪖', Rel), ("eqslantless", '⪕', Rel),
    ("equiv", '≡', Rel), ("eta", '𝜂', Ord), ("eth", 'ð', Ord), ("exists", '∃', Ord),
    ("fallingdotseq", '≒', Rel), ("flat", '♭', Ord), ("forall", '∀', Ord), ("frown", '⌢', Rel),
    ("gamma", '𝛾', Ord), ("ge", '≥', Rel), ("geq", '≥', Rel), ("geqq", '≧', Rel),
    ("geqslant", '⩾', Rel), ("gets", '←', Rel), ("gg", '≫', Rel), ("ggg", '⋙', Rel), ("gimel", 'ℷ', Ord),
    ("gnapprox", '⪊', Rel), ("gneq", '⪈', Rel), ("gneqq", '≩', Rel), ("gnsim", '⋧', Rel),
    ("gtrapprox", '⪆', Rel), ("gtrdot", '⋗', Bin), ("gtreqless", '⋛', Rel), ("gtreqqless", '⪌', Rel),
    ("gtrless", '≷', Rel), ("gtrsim", '≳', Rel), ("hbar", 'ℏ', Ord), ("heartsuit", '♡', Ord),
    ("hookleftarrow", '↩', Rel), ("hookrightarrow", '↪', Rel), ("hslash", 'ℏ', Ord),
    ("iff", '⟺', Rel), ("imath", '𝚤', Ord), ("impliedby", '⟸', Rel), ("implies", '⟹', Rel),
    ("in", '∈', Rel), ("infty", '∞', Ord), ("intercal", '⊺', Bin), ("iota", '𝜄', Ord),
    ("jmath", '𝚥', Ord), ("kappa", '𝜅', Ord), ("lambda", '𝜆', Ord), ("land", '∧', Bin),
    ("langle", '⟨', Open), ("lbrace", '{', Open), ("lbrack", '[', Open), ("lceil", '⌈', Open),
    ("ldotp", '.', Punct), ("ldots", '…', Inner), ("le", '≤', Rel), ("leadsto", '⇝', Rel),
    ("leftarrow", '←', Rel), ("leftarrowtail", '↢', Rel), ("leftharpoondown", '↽', Rel),
    ("leftharpoonup", '↼', Rel), ("leftleftarrows", '⇇', Rel), ("leftrightarrow", '↔', Rel),
    ("leftrightarrows", '⇆', Rel), ("leftrightharpoons", '⇋', Rel), ("leftrightsquigarrow", '↭', Rel),
    ("leftthreetimes", '⋋', Bin), ("leq", '≤', Rel), ("leqq", '≦', Rel), ("leqslant", '⩽', Rel),
    ("lessapprox", '⪅', Rel), ("lessdot", '⋖', Bin), ("lesseqgtr", '⋚', Rel), ("lesseqqgtr", '⪋', Rel),
    ("lessgtr", '≶', Rel), ("lesssim", '≲', Rel), ("lfloor", '⌊', Open), ("lgroup", '⟮', Open),
    ("lhd", '⊲', Bin), ("ll", '≪', Rel), ("llcorner", '⌞', Open), ("lll", '⋘', Rel),
    ("lmoustache", '⎰', Open), ("lnapprox", '⪉', Rel), ("lneq", '⪇', Rel), ("lneqq", '≨', Rel),
    ("lnot", '¬', Ord), ("lnsim", '⋦', Rel), ("longleftarrow", '⟵', Rel), ("longleftrightarrow", '⟷', Rel),
    ("longmapsto", '⟼', Rel), ("longrightarrow", '⟶', Rel), ("looparrowleft", '↫', Rel),
    ("looparrowright", '↬', Rel), ("lor", '∨', Bin), ("lozenge", '◊', Ord), ("lrcorner", '⌟', Close),
    ("ltimes", '⋉', Bin), ("lvert", '|', Open), ("lVert", '‖', Open), ("maltese", '✠', Ord),
    ("mapsto", '↦', Rel), ("mathdollar", '$', Ord), ("mathsterling", '£', Ord), ("measuredangle", '∡', Ord),
    ("mho", '℧', Ord), ("mid", '∣', Rel), ("models", '⊨', Rel), ("mp", '∓', Bin), ("mu", '𝜇', Ord),
    ("multimap", '⊸', Rel), ("nLeftarrow", '⇍', Rel), ("nLeftrightarrow", '⇎', Rel),
    ("nRightarrow", '⇏', Rel), ("nVDash", '⊯', Rel), ("nVdash", '⊮', Rel), ("nabla", '∇', Ord),
    ("natural", '♮', Ord), ("ncong", '≇', Rel), ("ne", '≠', Rel), ("nearrow", '↗', Rel), ("neg", '¬', Ord),
    ("neq", '≠', Rel), ("nexists", '∄', Ord), ("ngeq", '≱', Rel), ("ngtr", '≯', Rel), ("ni", '∋', Rel),
    ("nleftarrow", '↚', Rel), ("nleftrightarrow", '↮', Rel), ("nleq", '≰', Rel), ("nless", '≮', Rel),
    ("nmid", '∤', Rel), ("notin", '∉', Rel), ("nparallel", '∦', Rel), ("nprec", '⊀', Rel),
    ("nrightarrow", '↛', Rel), ("nsim", '≁', Rel), ("nsubseteq", '⊈', Rel), ("nsucc", '⊁', Rel),
    ("nsupseteq", '⊉', Rel), ("ntriangleleft", '⋪', Rel), ("ntrianglelefteq", '⋬', Rel),
    ("ntriangleright", '⋫', Rel), ("ntrianglerighteq", '⋭', Rel), ("nu", '𝜈', Ord),
    ("nvDash", '⊭', Rel), ("nvdash", '⊬', Rel), ("nwarrow", '↖', Rel), ("odot", '⊙', Bin),
    ("omega", '𝜔', Ord), ("omicron", '𝜊', Ord), ("ominus", '⊖', Bin), ("oplus", '⊕', Bin),
    ("oslash", '⊘', Bin), ("otimes", '⊗', Bin), ("owns", '∋', Rel), ("parallel", '∥', Rel),
    ("partial", '𝜕', Ord), ("perp", '⟂', Rel), ("phi", '𝜙', Ord), ("pi", '𝜋', Ord),
    ("pitchfork", '⋔', Rel), ("pm", '±', Bin), ("pounds", '£', Ord), ("prec", '≺', Rel),
    ("precapprox", '⪷', Rel), ("preccurlyeq", '≼', Rel), ("preceq", '⪯', Rel), ("precnapprox", '⪹', Rel),
    ("precnsim", '⋨', Rel), ("precsim", '≾', Rel), ("prime", '′', Ord), ("propto", '∝', Rel),
    ("psi", '𝜓', Ord), ("rangle", '⟩', Close), ("rbrace", '}', Close), ("rbrack", ']', Close),
    ("rceil", '⌉', Close), ("rfloor", '⌋', Close), ("rgroup", '⟯', Close), ("rhd", '⊳', Bin),
    ("rho", '𝜌', Ord), ("rightarrow", '→', Rel), ("rightarrowtail", '↣', Rel),
    ("rightharpoondown", '⇁', Rel), ("rightharpoonup", '⇀', Rel), ("rightleftarrows", '⇄', Rel),
    ("rightleftharpoons", '⇌', Rel), ("rightrightarrows", '⇉', Rel), ("rightsquigarrow", '⇝', Rel),
    ("rightthreetimes", '⋌', Bin), ("risingdotseq", '≓', Rel), ("rmoustache", '⎱', Close),
    ("rtimes", '⋊', Bin), ("rvert", '|', Close), ("rVert", '‖', Close), ("searrow", '↘', Rel),
    ("setminus", '∖', Bin), ("sharp", '♯', Ord), ("sigma", '𝜎', Ord), ("sim", '∼', Rel),
    ("simeq", '≃', Rel), ("smallfrown", '⌢', Rel), ("smallsetminus", '∖', Bin), ("smallsmile", '⌣', Rel),
    ("smile", '⌣', Rel), ("spadesuit", '♠', Ord), ("sphericalangle", '∢', Ord), ("sqcap", '⊓', Bin),
    ("sqcup", '⊔', Bin), ("sqsubset", '⊏', Rel), ("sqsubseteq", '⊑', Rel), ("sqsupset", '⊐', Rel),
    ("sqsupseteq", '⊒', Rel), ("square", '□', Ord), ("star", '⋆', Bin), ("subset", '⊂', Rel),
    ("subseteq", '⊆', Rel), ("subseteqq", '⫅', Rel), ("subsetneq", '⊊', Rel), ("subsetneqq", '⫋', Rel),
    ("succ", '≻', Rel), ("succapprox", '⪸', Rel), ("succcurlyeq", '≽', Rel), ("succeq", '⪰', Rel),
    ("succnapprox", '⪺', Rel), ("succnsim", '⋩', Rel), ("succsim", '≿', Rel), ("supset", '⊃', Rel),
    ("supseteq", '⊇', Rel), ("supseteqq", '⫆', Rel), ("supsetneq", '⊋', Rel), ("supsetneqq", '⫌', Rel),
    ("surd", '√', Ord), ("swarrow", '↙', Rel), ("tau", '𝜏', Ord), ("therefore", '∴', Rel),
    ("theta", '𝜃', Ord), ("times", '×', Bin), ("to", '→', Rel), ("top", '⊤', Ord), ("triangle", '△', Ord),
    ("triangledown", '▽', Ord), ("triangleleft", '◁', Bin), ("trianglelefteq", '⊴', Rel),
    ("triangleq", '≜', Rel), ("triangleright", '▷', Bin), ("trianglerighteq", '⊵', Rel),
    ("twoheadleftarrow", '↞', Rel), ("twoheadrightarrow", '↠', Rel), ("ulcorner", '⌜', Open),
    ("unlhd", '⊴', Bin), ("unrhd", '⊵', Bin), ("uparrow", '↑', Rel), ("updownarrow", '↕', Rel),
    ("upharpoonleft", '↿', Rel), ("upharpoonright", '↾', Rel), ("uplus", '⊎', Bin),
    ("upsilon", '𝜐', Ord), ("upuparrows", '⇈', Rel), ("urcorner", '⌝', Close), ("vDash", '⊨', Rel),
    ("varDelta", '𝛥', Ord), ("varGamma", '𝛤', Ord), ("varLambda", '𝛬', Ord), ("varOmega", '𝛺', Ord),
    ("varPhi", '𝛷', Ord), ("varPi", '𝛱', Ord), ("varPsi", '𝛹', Ord), ("varSigma", '𝛴', Ord),
    ("varTheta", '𝛩', Ord), ("varUpsilon", '𝛶', Ord), ("varXi", '𝛯', Ord), ("varepsilon", '𝜀', Ord),
    ("varkappa", '𝜘', Ord), ("varnothing", '∅', Ord), ("varphi", '𝜑', Ord), ("varpi", '𝜛', Ord),
    ("varpropto", '∝', Rel), ("varrho", '𝜚', Ord), ("varsigma", '𝜍', Ord), ("vartheta", '𝜗', Ord),
    ("vartriangle", '△', Rel), ("vartriangleleft", '⊲', Rel), ("vartriangleright", '⊳', Rel),
    ("vdash", '⊢', Rel), ("vdots", '⋮', Ord), ("vee", '∨', Bin), ("veebar", '⊻', Bin), ("vert", '|', Ord),
    ("wedge", '∧', Bin), ("wp", '℘', Ord), ("wr", '≀', Bin), ("xi", '𝜉', Ord), ("yen", '¥', Ord),
    ("zeta", '𝜁', Ord), ("{", '{', Open), ("|", '‖', Ord), ("}", '}', Close),
];

fn sorted() -> &'static [(&'static str, char, Class)] {
    static SORTED: std::sync::OnceLock<Vec<(&str, char, Class)>> = std::sync::OnceLock::new();
    SORTED.get_or_init(|| {
        let mut v = SYMBOLS.to_vec();
        v.sort_unstable_by_key(|s| s.0);
        v
    })
}

pub(crate) fn symbol(name: &str) -> Option<(char, Class)> {
    let s = sorted();
    s.binary_search_by_key(&name, |e| e.0).ok().map(|i| (s[i].1, s[i].2))
}

/// The class of a character typed as itself.
pub(crate) fn class_of(c: char) -> Class {
    match c {
        '+' | '−' | '∗' => Bin,
        '=' | '<' | '>' | ':' => Rel,
        '(' | '[' => Open,
        ')' | ']' | '!' | '?' => Close,
        ',' | ';' => Punct,
        _ if c.is_ascii() => Ord,
        _ => SYMBOLS.iter().find(|s| s.1 == c && !s.0.starts_with("dot")).map_or_else(
            || match big(c) {
                Some(_) => Op,
                None => Ord,
            },
            |s| s.2,
        ),
    }
}

/// Large operators; whether their scripts sit above and below in display style.
pub(crate) fn big_operator(name: &str) -> Option<(char, bool)> {
    Some(match name {
        "sum" => ('∑', true),
        "prod" => ('∏', true),
        "coprod" => ('∐', true),
        "bigcup" => ('⋃', true),
        "bigcap" => ('⋂', true),
        "bigvee" => ('⋁', true),
        "bigwedge" => ('⋀', true),
        "bigsqcup" => ('⨆', true),
        "biguplus" => ('⨄', true),
        "bigoplus" => ('⨁', true),
        "bigotimes" => ('⨂', true),
        "bigodot" => ('⨀', true),
        "int" | "intop" => ('∫', false),
        "iint" => ('∬', false),
        "iiint" => ('∭', false),
        "iiiint" => ('⨌', false),
        "oint" => ('∮', false),
        "oiint" => ('∯', false),
        "oiiint" => ('∰', false),
        "smallint" => ('∫', false),
        _ => return None,
    })
}

pub(crate) fn big(c: char) -> Option<bool> {
    Some(match c {
        '∑' | '∏' | '∐' | '⋃' | '⋂' | '⋁' | '⋀' | '⨆' | '⨄' | '⨁' | '⨂' | '⨀' => true,
        '∫' | '∬' | '∭' | '⨌' | '∮' | '∯' | '∰' => false,
        _ => return None,
    })
}

/// Named functions, upright; whether their scripts sit above and below in display style.
pub(crate) fn function(name: &str) -> Option<(&'static str, bool)> {
    const PLAIN: &[&str] = &[
        "arccos", "arcsin", "arctan", "arctg", "arcctg", "arg", "ch", "cos", "cosec", "cosh", "cot",
        "cotg", "coth", "csc", "ctg", "cth", "deg", "dim", "exp", "hom", "ker", "lg", "ln", "log",
        "sec", "sin", "sinh", "sh", "tan", "tanh", "tg", "th",
    ];
    const LIMITS: &[(&str, &str)] = &[
        ("det", "det"), ("gcd", "gcd"), ("inf", "inf"), ("lim", "lim"), ("liminf", "lim\u{2009}inf"),
        ("limsup", "lim\u{2009}sup"), ("max", "max"), ("min", "min"), ("Pr", "Pr"), ("sup", "sup"),
        ("argmax", "arg\u{2009}max"), ("argmin", "arg\u{2009}min"), ("injlim", "inj\u{2009}lim"),
        ("projlim", "proj\u{2009}lim"),
    ];
    if let Some(n) = PLAIN.iter().find(|n| **n == name) {
        return Some((n, false));
    }
    LIMITS.iter().find(|n| n.0 == name).map(|n| (n.1, true))
}

/// Accent commands: the combining mark, and whether it stretches with its base.
pub(crate) fn accent(name: &str) -> Option<(char, bool)> {
    Some(match name {
        "hat" => ('\u{302}', false),
        "widehat" => ('\u{302}', true),
        "check" => ('\u{30c}', false),
        "widecheck" => ('\u{30c}', true),
        "tilde" => ('\u{303}', false),
        "widetilde" => ('\u{303}', true),
        "acute" => ('\u{301}', false),
        "grave" => ('\u{300}', false),
        "dot" => ('\u{307}', false),
        "ddot" => ('\u{308}', false),
        "dddot" => ('\u{20db}', false),
        "breve" => ('\u{306}', false),
        "bar" => ('\u{304}', false),
        "vec" => ('\u{20d7}', false),
        "mathring" => ('\u{30a}', false),
        "overrightarrow" => ('\u{20d7}', true),
        "overleftarrow" => ('\u{20d6}', true),
        "overleftrightarrow" => ('\u{20e1}', true),
        "overrightharpoon" => ('\u{20d1}', true),
        "overleftharpoon" => ('\u{20d0}', true),
        _ => return None,
    })
}

/// Stretchy arrows that carry labels.
pub(crate) fn arrow(name: &str) -> Option<char> {
    Some(match name {
        "xrightarrow" => '→',
        "xleftarrow" => '←',
        "xleftrightarrow" => '↔',
        "xRightarrow" => '⇒',
        "xLeftarrow" => '⇐',
        "xLeftrightarrow" => '⇔',
        "xmapsto" => '↦',
        "xhookrightarrow" => '↪',
        "xhookleftarrow" => '↩',
        "xtwoheadrightarrow" => '↠',
        "xtwoheadleftarrow" => '↞',
        "xrightharpoonup" => '⇀',
        "xrightleftharpoons" => '⇌',
        "xleftrightharpoons" => '⇋',
        "xlongequal" => '=',
        _ => return None,
    })
}

pub(crate) fn color(name: &str) -> Option<u32> {
    if let Some(hex) = name.strip_prefix('#') {
        let v = u32::from_str_radix(hex, 16).ok()?;
        return match hex.len() {
            6 => Some(v),
            3 => Some(((v & 0xf00) * 0x1100) | ((v & 0xf0) * 0x110) | ((v & 0xf) * 0x11)),
            _ => None,
        };
    }
    // Picked to read on dark and light backgrounds alike.
    Some(match name.to_ascii_lowercase().as_str() {
        "red" => 0xe5484d,
        "blue" => 0x4a90e2,
        "green" => 0x2eac68,
        "orange" => 0xf08c28,
        "purple" | "violet" => 0x9b6ce0,
        "pink" | "magenta" => 0xe0609a,
        "teal" | "cyan" => 0x23a8b8,
        "yellow" => 0xd4a514,
        "brown" => 0xa8775a,
        "gray" | "grey" => 0x8b8d94,
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Alphabet {
    #[default]
    Normal,
    Roman,
    Bold,
    BoldItalic,
    Italic,
    Blackboard,
    Script,
    Fraktur,
    Sans,
    Mono,
}

pub(crate) fn alphabet(name: &str) -> Option<Alphabet> {
    use Alphabet as A;
    Some(match name {
        "mathrm" | "mathup" | "rm" | "mathnormalup" => A::Roman,
        "mathbf" | "bf" => A::Bold,
        "boldsymbol" | "bm" | "pmb" => A::BoldItalic,
        "mathit" | "it" => A::Italic,
        "mathnormal" => A::Normal,
        "mathbb" | "Bbb" => A::Blackboard,
        "mathcal" | "mathscr" | "cal" => A::Script,
        "mathfrak" | "frak" => A::Fraktur,
        "mathsf" | "sf" => A::Sans,
        "mathtt" | "tt" => A::Mono,
        _ => return None,
    })
}

/// The Mathematical Alphanumeric Symbol for `c`, holes filled from Letterlike Symbols.
pub(crate) fn styled(c: char, a: Alphabet) -> char {
    use Alphabet as A;
    let at = |base: u32, from: char| char::from_u32(base + (c as u32 - from as u32)).unwrap_or(c);
    let letter = |upper: u32, lower: u32| if c.is_ascii_uppercase() { at(upper, 'A') } else { at(lower, 'a') };
    match c {
        'a'..='z' | 'A'..='Z' => match a {
            A::Roman => c,
            A::Normal | A::Italic => {
                if c == 'h' {
                    'ℎ'
                } else {
                    letter(0x1d434, 0x1d44e)
                }
            }
            A::Bold => letter(0x1d400, 0x1d41a),
            A::BoldItalic => letter(0x1d468, 0x1d482),
            A::Blackboard => match c {
                'C' => 'ℂ',
                'H' => 'ℍ',
                'N' => 'ℕ',
                'P' => 'ℙ',
                'Q' => 'ℚ',
                'R' => 'ℝ',
                'Z' => 'ℤ',
                _ => letter(0x1d538, 0x1d552),
            },
            A::Script => match c {
                'B' => 'ℬ',
                'E' => 'ℰ',
                'F' => 'ℱ',
                'H' => 'ℋ',
                'I' => 'ℐ',
                'L' => 'ℒ',
                'M' => 'ℳ',
                'R' => 'ℛ',
                'e' => 'ℯ',
                'g' => 'ℊ',
                'o' => 'ℴ',
                _ => letter(0x1d49c, 0x1d4b6),
            },
            A::Fraktur => match c {
                'C' => 'ℭ',
                'H' => 'ℌ',
                'I' => 'ℑ',
                'R' => 'ℜ',
                'Z' => 'ℨ',
                _ => letter(0x1d504, 0x1d51e),
            },
            A::Sans => letter(0x1d5a0, 0x1d5ba),
            A::Mono => letter(0x1d670, 0x1d68a),
        },
        '0'..='9' => match a {
            A::Bold | A::BoldItalic => at(0x1d7ce, '0'),
            A::Blackboard => at(0x1d7d8, '0'),
            A::Sans => at(0x1d7e2, '0'),
            A::Mono => at(0x1d7f6, '0'),
            _ => c,
        },
        'Α'..='Ω' => match a {
            A::Bold | A::BoldItalic => at(0x1d6a8, 'Α'),
            A::Italic => at(0x1d6e2, 'Α'),
            _ => c,
        },
        'α'..='ω' => match a {
            A::Normal | A::Italic => at(0x1d6fc, 'α'),
            A::Bold => at(0x1d6c2, 'α'),
            A::BoldItalic => at(0x1d736, 'α'),
            _ => c,
        },
        // A Greek command arrives already italic.
        '𝛼'..='𝜔' => match a {
            A::Roman => at('α' as u32, '𝛼'),
            A::Bold => at(0x1d6c2, '𝛼'),
            A::BoldItalic => at(0x1d736, '𝛼'),
            _ => c,
        },
        _ => c,
    }
}
