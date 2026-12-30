//! The embedded maths font and the metrics layout reads, both unpacked on first use.

use std::collections::HashMap;
use std::sync::OnceLock;

static FONT_PACKED: &[u8] = include_bytes!("../font/vector-maths.otf.br");
static METRICS_PACKED: &[u8] = include_bytes!("../font/metrics.bin.br");

/// The family name inside the font.
pub const FAMILY: &str = "Vector Maths";

fn unpack(packed: &[u8]) -> Vec<u8> {
    let len = u32::from_le_bytes(packed[..4].try_into().expect("length")) as usize;
    let mut out = Vec::with_capacity(len);
    brotli_decompressor::BrotliDecompress(&mut &packed[4..], &mut out).expect("embedded data");
    out
}

/// The OpenType file, for the renderer to register. Unpacked on each call: the renderer
/// keeps its own copy, so none is kept here.
pub fn file() -> Vec<u8> {
    unpack(FONT_PACKED)
}

/// Design units (1000 to the em), y up.
#[derive(Clone, Copy, Default)]
pub(crate) struct Glyph {
    pub advance: f32,
    pub left: f32,
    pub bottom: f32,
    pub right: f32,
    pub top: f32,
    pub italic: f32,
    pub attach: Option<f32>,
}

pub(crate) struct Part {
    pub glyph: u16,
    pub start: f32,
    pub end: f32,
    pub full: f32,
    pub extender: bool,
}

#[derive(Default)]
pub(crate) struct Stretch {
    pub variants: Vec<(u16, f32)>,
    pub parts: Vec<Part>,
}

macro_rules! constants {
    ($($field:ident)*) => {
        /// The font's MATH constants, in em, read whole so the file's layout stays the table's.
        #[allow(dead_code)]
        #[derive(Default)]
        pub(crate) struct Constants { $(pub $field: f32,)* }
        impl Constants {
            fn read(r: &mut Reader) -> Self {
                Self { $($field: r.i16() / 1000.,)* }
            }
        }
    };
}

constants! {
    script_percent script_script_percent delimited_min display_operator_min axis accent_base
    sub_shift_down sub_top_max sub_baseline_drop_min sup_shift_up sup_shift_up_cramped
    sup_bottom_min sup_baseline_drop_max sub_sup_gap_min sup_bottom_max_with_sub space_after_script
    upper_limit_gap upper_limit_rise lower_limit_gap lower_limit_drop stack_top_up
    stack_top_up_display stack_bottom_down stack_bottom_down_display stack_gap stack_gap_display
    stretch_top_up stretch_bottom_down stretch_gap_above stretch_gap_below frac_num_up
    frac_num_up_display frac_den_down frac_den_down_display frac_num_gap frac_num_gap_display
    frac_rule frac_den_gap frac_den_gap_display overbar_gap overbar_rule overbar_extra
    underbar_gap underbar_rule underbar_extra radical_gap radical_gap_display radical_rule
    radical_extra radical_kern_before radical_kern_after radical_raise_percent
}

pub(crate) struct Metrics {
    pub c: Constants,
    glyphs: Vec<Glyph>,
    cmap: HashMap<u32, u16>,
    ssty: HashMap<u16, (u16, u16)>,
    pub overlap: f32,
    vertical: HashMap<u16, Stretch>,
    horizontal: HashMap<u16, Stretch>,
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (head, rest) = self.0.split_first_chunk::<N>().expect("metrics");
        self.0 = rest;
        *head
    }
    fn u8(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }
    fn i16(&mut self) -> f32 {
        i16::from_le_bytes(self.take()) as f32
    }
    fn units(&mut self) -> f32 {
        self.u16() as f32 / 1000.
    }
}

impl Metrics {
    fn read(data: &[u8]) -> Self {
        let mut r = Reader(data);
        assert_eq!(&r.take::<4>(), b"VMF1");
        let mut c = Constants::read(&mut r);
        // The percentages are whole numbers, not design units.
        c.script_percent *= 10.;
        c.script_script_percent *= 10.;
        c.radical_raise_percent *= 10.;
        let glyphs = (0..r.u16())
            .map(|_| {
                let advance = r.units();
                let (left, bottom, right, top) = (r.i16() / 1000., r.i16() / 1000., r.i16() / 1000., r.i16() / 1000.);
                let italic = r.i16() / 1000.;
                let attach = r.u16();
                let attach = (attach != u16::MAX).then(|| attach as i16 as f32 / 1000.);
                Glyph { advance, left, bottom, right, top, italic, attach }
            })
            .collect();
        let cmap = (0..r.u16()).map(|_| (u32::from_le_bytes(r.take()), r.u16())).collect();
        let ssty = (0..r.u16()).map(|_| (r.u16(), (r.u16(), r.u16()))).collect();
        let overlap = r.units();
        let mut stretches = || {
            (0..r.u16())
                .map(|_| {
                    let glyph = r.u16();
                    let variants = (0..r.u8()).map(|_| (r.u16(), r.units())).collect();
                    let parts = (0..r.u8())
                        .map(|_| Part { glyph: r.u16(), start: r.units(), end: r.units(), full: r.units(), extender: r.u8() != 0 })
                        .collect();
                    (glyph, Stretch { variants, parts })
                })
                .collect::<HashMap<_, _>>()
        };
        let vertical = stretches();
        let horizontal = stretches();
        Metrics { c, glyphs, cmap, ssty, overlap, vertical, horizontal }
    }

    pub fn id(&self, c: char) -> Option<u16> {
        self.cmap.get(&(c as u32)).copied()
    }

    pub fn glyph(&self, id: u16) -> Glyph {
        self.glyphs.get(id as usize).copied().unwrap_or_default()
    }

    /// The variant drawn for script size (`level` 1) or script-script size (2).
    pub fn small(&self, id: u16, level: u8) -> u16 {
        match (self.ssty.get(&id), level) {
            (Some(&(a, _)), 1) => a,
            (Some(&(_, b)), 2) => b,
            _ => id,
        }
    }

    pub fn tall(&self, id: u16) -> Option<&Stretch> {
        self.vertical.get(&id)
    }

    pub fn wide(&self, id: u16) -> Option<&Stretch> {
        self.horizontal.get(&id)
    }
}

pub(crate) fn metrics() -> &'static Metrics {
    static METRICS: OnceLock<Metrics> = OnceLock::new();
    METRICS.get_or_init(|| Metrics::read(&unpack(METRICS_PACKED)))
}
