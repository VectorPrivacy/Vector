//! A model's tensors on the card.

use std::sync::Arc;

pub use vector_ai::gpu::Weight;
use vector_ai::gpu::{Format, Staged, packed};
use vector_ai::q4::to_half;
use wgpu::Buffer;

use super::{Gpu, Inner};
use crate::Error;
use crate::file::{File, Kind, Tensor};
use crate::model::{Linear, Model, Norm};
use crate::weights::floats;

/// A layer norm's two vectors.
pub struct Scale {
    pub gain: Buffer,
    pub bias: Buffer,
}

/// A loaded model's buffers, shared by every engine made from it.
pub struct Loaded {
    pub gpu: Arc<Inner>,
    pub model: Model<Weight>,
    /// Biases, in the order of the layers' linears.
    pub encoder: Vec<EncoderBiases>,
    pub decoder: Vec<DecoderBiases>,
    pub conv: [Buffer; 2],
    pub audio_positions: Buffer,
    pub text_positions: Buffer,
    pub encoder_norm: Scale,
    pub decoder_norm: Scale,
}

pub struct AttentionBiases {
    pub norm: Scale,
    pub q: Buffer,
    pub v: Buffer,
    pub out: Buffer,
}

pub struct MlpBiases {
    pub norm: Scale,
    pub up: Buffer,
    pub down: Buffer,
}

pub struct EncoderBiases {
    pub attn: AttentionBiases,
    pub mlp: MlpBiases,
}

pub struct DecoderBiases {
    pub attn: AttentionBiases,
    pub cross: AttentionBiases,
    pub mlp: MlpBiases,
}

pub(super) use vector_ai::gpu::upload;

pub(super) fn weight(gpu: &Inner, t: &Tensor, rows: usize, cols: usize) -> Result<Weight, Error> {
    let format = match t.kind {
        Kind::Q8_0 if cols % 32 == 0 => Format::Q8,
        Kind::Q5_0 if cols % 32 == 0 => Format::Q5,
        Kind::Q4_0 if cols % 32 == 0 => Format::Q4,
        _ => Format::F16,
    };
    let buffer = match (format, t.kind) {
        (Format::F16, Kind::F16) => upload(gpu, t.data),
        (Format::F16, _) => {
            let halves: Vec<u16> = floats(t).into_iter().take(rows * cols).map(to_half).collect();
            upload(gpu, bytemuck::cast_slice(&halves))
        }
        _ => packed(gpu, format, t.data).map_err(Error::Gpu)?,
    };
    Ok(Weight { buffer, format })
}

impl Loaded {
    pub fn new(gpu: &Gpu, file: &File, taken: impl Fn(&[u8])) -> Result<Loaded, Error> {
        let inner = gpu.inner.clone();
        let g = &*inner;
        let mut staged = Staged::default();
        let model = Model::new(file, &mut |t: &Tensor, rows, cols| {
            let w = weight(g, t, rows, cols)?;
            staged.add(g, w.buffer.size()).map_err(Error::Gpu)?;
            taken(t.data);
            Ok(w)
        })?;
        let vector = |v: &[f32]| upload(g, bytemuck::cast_slice(v));
        let scale = |n: &Norm| Scale { gain: vector(&n.gain), bias: vector(&n.bias) };
        let bias = |l: &Linear<Weight>| vector(&l.bias);
        let attention = |a: &crate::model::Attention<Weight>| AttentionBiases {
            norm: scale(&a.norm),
            q: bias(&a.q),
            v: bias(&a.v),
            out: bias(&a.out),
        };
        let mlp = |m: &crate::model::Mlp<Weight>| MlpBiases { norm: scale(&m.norm), up: bias(&m.up), down: bias(&m.down) };
        let encoder = model.encoder.iter().map(|l| EncoderBiases { attn: attention(&l.attn), mlp: mlp(&l.mlp) }).collect();
        let decoder = model
            .decoder
            .iter()
            .map(|l| DecoderBiases { attn: attention(&l.attn), cross: attention(&l.cross), mlp: mlp(&l.mlp) })
            .collect();
        let conv = [bias(&model.conv[0]), bias(&model.conv[1])];
        let audio_positions = vector(&model.audio_positions);
        let text_positions = vector(&model.text_positions);
        let encoder_norm = scale(&model.encoder_norm);
        let decoder_norm = scale(&model.decoder_norm);
        inner.check().map_err(Error::Gpu)?;
        Ok(Loaded {
            gpu: inner,
            model,
            encoder,
            decoder,
            conv,
            audio_positions,
            text_positions,
            encoder_norm,
            decoder_norm,
        })
    }
}
