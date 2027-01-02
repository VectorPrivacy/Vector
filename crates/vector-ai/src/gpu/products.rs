//! The matrix products' pipelines for the formats a model uses.

use wgpu::ComputePipeline;

use super::{Card, Format, shaders};

const METAL: &str = include_str!("products.metal");
const METAL_PRODUCTS: [&str; Format::COUNT] = [
    "product_f16", "product_q8", "product_q5", "product_q4", "product_q6", "product_q4k", "product_q5k", "product_iq2s", "product_iq3s", "product_iq3xxs",
];
const METAL_MATVECS: [&str; Format::COUNT] = [
    "matvec_f16", "matvec_q8", "matvec_q5", "matvec_q4", "matvec_q6", "matvec_q4k", "matvec_q5k", "matvec_iq2s", "matvec_iq3s", "matvec_iq3xxs",
];

struct Portable {
    mul: ComputePipeline,
    embed: ComputePipeline,
    matvec: ComputePipeline,
    long: ComputePipeline,
    unpacked: ComputePipeline,
}

/// Pipelines for each format asked for.
pub struct Products {
    portable: [Option<Portable>; Format::COUNT],
    metal: [Option<(ComputePipeline, ComputePipeline)>; Format::COUNT],
    tiled: Option<ComputePipeline>,
}

impl Products {
    pub fn new(card: &Card, formats: &[Format]) -> Products {
        let half = card.half();
        let mut portable: [Option<Portable>; Format::COUNT] = Default::default();
        for &format in formats {
            let enable = if half { "enable f16;\n" } else { "" };
            let product = shaders::product(half);
            let source = [enable, shaders::COMMON, shaders::BINDINGS, shaders::WEIGHTED, &product, format.quad()].concat();
            // SAFETY: the shaders keep to the sizes their numbers say.
            let module = unsafe { card.module(source) };
            let pipeline = |entry| card.pipeline(&module, entry);
            portable[format as usize] = Some(Portable {
                mul: pipeline("mul"),
                embed: pipeline("embed"),
                matvec: pipeline("matvec"),
                long: pipeline("long"),
                unpacked: pipeline("unpacked"),
            });
        }
        let mut metal: [Option<(ComputePipeline, ComputePipeline)>; Format::COUNT] = Default::default();
        if card.metal {
            let entries = METAL_PRODUCTS.into_iter().map(|name| (name, 128)).chain(METAL_MATVECS.into_iter().map(|name| (name, 32))).collect();
            // SAFETY: the source is ours, and its bindings are the layout's.
            let module = unsafe { card.metal_module(METAL.into(), entries) };
            for &format in formats {
                let at = format as usize;
                metal[at] = Some((card.pipeline(&module, METAL_PRODUCTS[at]), card.pipeline(&module, METAL_MATVECS[at])));
            }
        }
        // SAFETY: as above.
        let tiled = card.tiles.then(|| card.pipeline(&unsafe { card.module(shaders::coop_product()) }, "product"));
        Products { portable, metal, tiled }
    }

    fn portable(&self, format: Format) -> &Portable {
        self.portable[format as usize].as_ref().expect("a format asked for at the start")
    }

    /// Blocks of rows of `x` by blocks of rows of the weights.
    pub fn mul(&self, format: Format) -> &ComputePipeline {
        &self.portable(format).mul
    }

    pub fn embed(&self, format: Format) -> &ComputePipeline {
        &self.portable(format).embed
    }

    /// A workgroup to each output.
    pub fn matvec(&self, format: Format) -> &ComputePipeline {
        &self.portable(format).matvec
    }

    /// A thread to each output.
    pub fn long(&self, format: Format) -> &ComputePipeline {
        &self.portable(format).long
    }

    /// A weight written out as half floats.
    pub fn unpacked(&self, format: Format) -> &ComputePipeline {
        &self.portable(format).unpacked
    }

    /// The grid of Metal's product of a few rows: a group to each output, folded where a side
    /// of the grid would be too long.
    pub fn metal_few(rows: usize, m: usize) -> [u32; 3] {
        [rows.min(32768) as u32, m as u32, rows.div_ceil(32768) as u32]
    }

    /// Metal's tiled product and its product of a few rows.
    pub fn metal(&self, format: Format) -> Option<(&ComputePipeline, &ComputePipeline)> {
        self.metal[format as usize].as_ref().map(|(a, b)| (a, b))
    }

    /// The product on the card's matrix units, both sides half floats.
    pub fn tiled(&self) -> Option<&ComputePipeline> {
        self.tiled.as_ref()
    }
}
