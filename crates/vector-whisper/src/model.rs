//! A loaded model: the weights as the kernels read them.

use crate::Error;
use crate::file::{File, Hparams, Tensor};
use crate::vocab::Vocab;
use crate::weights::{Weight, floats};

pub struct Linear {
    pub weight: Weight,
    pub bias: Vec<f32>,
}

pub struct Norm {
    pub gain: Vec<f32>,
    pub bias: Vec<f32>,
}

/// One attention's projections; `k` has no bias.
pub struct Attention {
    pub norm: Norm,
    pub q: Linear,
    pub k: Weight,
    pub v: Linear,
    pub out: Linear,
}

pub struct Mlp {
    pub norm: Norm,
    pub up: Linear,
    pub down: Linear,
}

pub struct EncoderLayer {
    pub attn: Attention,
    pub mlp: Mlp,
}

pub struct DecoderLayer {
    pub attn: Attention,
    pub cross: Attention,
    pub mlp: Mlp,
}

pub struct Model {
    pub hparams: Hparams,
    pub vocab: Vocab,
    pub filters: crate::file::Filters,
    /// `[out][in * 3]` for each of the two convolutions.
    pub conv: [Linear; 2],
    pub audio_positions: Vec<f32>,
    pub encoder: Vec<EncoderLayer>,
    pub encoder_norm: Norm,
    pub token_embedding: Weight,
    pub text_positions: Vec<f32>,
    pub decoder: Vec<DecoderLayer>,
    pub decoder_norm: Norm,
}

struct Tensors<'f, 'a>(&'f File<'a>);

impl<'a> Tensors<'_, 'a> {
    fn get(&self, name: &str) -> Result<Tensor<'a>, Error> {
        self.0.tensors.get(name).copied().ok_or(Error::Model("a tensor is missing"))
    }

    fn vector(&self, name: &str, len: usize) -> Result<Vec<f32>, Error> {
        let t = self.get(name)?;
        if t.ne.iter().product::<usize>() != len {
            return Err(Error::Model("a tensor of the wrong size"));
        }
        Ok(floats(&t))
    }

    fn weight(&self, name: &str, rows: usize, cols: usize) -> Result<Weight, Error> {
        Weight::load(&self.get(name)?, rows, cols)
    }

    fn linear(&self, name: &str, rows: usize, cols: usize) -> Result<Linear, Error> {
        Ok(Linear {
            weight: self.weight(&format!("{name}.weight"), rows, cols)?,
            bias: self.vector(&format!("{name}.bias"), rows)?,
        })
    }

    fn norm(&self, name: &str, n: usize) -> Result<Norm, Error> {
        Ok(Norm { gain: self.vector(&format!("{name}.weight"), n)?, bias: self.vector(&format!("{name}.bias"), n)? })
    }

    fn attention(&self, prefix: &str, name: &str, n: usize) -> Result<Attention, Error> {
        Ok(Attention {
            norm: self.norm(&format!("{prefix}.{name}_ln"), n)?,
            q: self.linear(&format!("{prefix}.{name}.query"), n, n)?,
            k: self.weight(&format!("{prefix}.{name}.key.weight"), n, n)?,
            v: self.linear(&format!("{prefix}.{name}.value"), n, n)?,
            out: self.linear(&format!("{prefix}.{name}.out"), n, n)?,
        })
    }

    fn mlp(&self, prefix: &str, n: usize) -> Result<Mlp, Error> {
        Ok(Mlp {
            norm: self.norm(&format!("{prefix}.mlp_ln"), n)?,
            up: self.linear(&format!("{prefix}.mlp.0"), 4 * n, n)?,
            down: self.linear(&format!("{prefix}.mlp.2"), n, 4 * n)?,
        })
    }
}

impl Model {
    pub fn new(file: &File) -> Result<Model, Error> {
        let hp = file.hparams;
        let t = Tensors(file);
        let n = hp.n_audio_state;
        let conv = |name: &str, channels: usize| -> Result<Linear, Error> {
            Ok(Linear {
                weight: t.weight(&format!("{name}.weight"), n, channels * 3)?,
                bias: t.vector(&format!("{name}.bias"), n)?,
            })
        };
        let encoder = (0..hp.n_audio_layer)
            .map(|i| {
                let p = format!("encoder.blocks.{i}");
                Ok(EncoderLayer { attn: t.attention(&p, "attn", n)?, mlp: t.mlp(&p, n)? })
            })
            .collect::<Result<_, Error>>()?;
        let decoder = (0..hp.n_text_layer)
            .map(|i| {
                let p = format!("decoder.blocks.{i}");
                Ok(DecoderLayer { attn: t.attention(&p, "attn", n)?, cross: t.attention(&p, "cross_attn", n)?, mlp: t.mlp(&p, n)? })
            })
            .collect::<Result<_, Error>>()?;
        Ok(Model {
            hparams: hp,
            vocab: Vocab::new(&file.tokens, hp.n_vocab),
            filters: crate::file::Filters {
                n_mel: file.filters.n_mel,
                n_fft: file.filters.n_fft,
                data: file.filters.data.clone(),
            },
            conv: [conv("encoder.conv1", hp.n_mels)?, conv("encoder.conv2", n)?],
            audio_positions: t.vector("encoder.positional_embedding", hp.n_audio_ctx * n)?,
            encoder,
            encoder_norm: t.norm("encoder.ln_post", n)?,
            token_embedding: t.weight("decoder.token_embedding.weight", hp.n_vocab, n)?,
            text_positions: t.vector("decoder.positional_embedding", hp.n_text_ctx * n)?,
            decoder,
            decoder_norm: t.norm("decoder.ln", n)?,
        })
    }
}
