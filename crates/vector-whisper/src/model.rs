//! A loaded model: the weights as the kernels read them.

use crate::Error;
use crate::file::{File, Hparams, Tensor};
use crate::vocab::Vocab;
use crate::weights::floats;

pub struct Linear<W> {
    pub weight: W,
    pub bias: Vec<f32>,
}

pub struct Norm {
    pub gain: Vec<f32>,
    pub bias: Vec<f32>,
}

/// One attention's projections; `k` has no bias.
pub struct Attention<W> {
    pub norm: Norm,
    pub q: Linear<W>,
    pub k: W,
    pub v: Linear<W>,
    pub out: Linear<W>,
}

pub struct Mlp<W> {
    pub norm: Norm,
    pub up: Linear<W>,
    pub down: Linear<W>,
}

pub struct EncoderLayer<W> {
    pub attn: Attention<W>,
    pub mlp: Mlp<W>,
}

pub struct DecoderLayer<W> {
    pub attn: Attention<W>,
    pub cross: Attention<W>,
    pub mlp: Mlp<W>,
}

/// What the transcription rules read of a model, apart from its weights.
pub struct Meta {
    pub hparams: Hparams,
    pub vocab: Vocab,
    pub filters: crate::file::Filters,
}

impl Meta {
    pub fn new(file: &File) -> Meta {
        Meta {
            hparams: file.hparams,
            vocab: Vocab::new(&file.tokens, file.hparams.n_vocab),
            filters: crate::file::Filters {
                n_mel: file.filters.n_mel,
                n_fft: file.filters.n_fft,
                data: file.filters.data.clone(),
            },
        }
    }
}

/// The network's weights, in the form the engine that loaded them multiplies by.
pub struct Model<W> {
    pub hparams: Hparams,
    /// `[out][in * 3]` for each of the two convolutions.
    pub conv: [Linear<W>; 2],
    pub audio_positions: Vec<f32>,
    pub encoder: Vec<EncoderLayer<W>>,
    pub encoder_norm: Norm,
    pub token_embedding: W,
    pub text_positions: Vec<f32>,
    pub decoder: Vec<DecoderLayer<W>>,
    pub decoder_norm: Norm,
}

/// Turns a tensor into a `[rows][cols]` weight.
pub type Load<'l, W> = dyn FnMut(&Tensor, usize, usize) -> Result<W, Error> + 'l;

struct Tensors<'f, 'a, 'l, W> {
    file: &'f File<'a>,
    load: &'l mut Load<'l, W>,
}

impl<'a, W> Tensors<'_, 'a, '_, W> {
    fn get(&self, name: &str) -> Result<Tensor<'a>, Error> {
        self.file.tensors.get(name).copied().ok_or(Error::Model("a tensor is missing"))
    }

    fn vector(&self, name: &str, len: usize) -> Result<Vec<f32>, Error> {
        let t = self.get(name)?;
        if t.ne.iter().product::<usize>() != len {
            return Err(Error::Model("a tensor of the wrong size"));
        }
        Ok(floats(&t))
    }

    fn weight(&mut self, name: &str, rows: usize, cols: usize) -> Result<W, Error> {
        let t = self.get(name)?;
        if t.ne.iter().product::<usize>() != rows * cols {
            return Err(Error::Model("a weight of the wrong size"));
        }
        (self.load)(&t, rows, cols)
    }

    fn linear(&mut self, name: &str, rows: usize, cols: usize) -> Result<Linear<W>, Error> {
        Ok(Linear {
            weight: self.weight(&format!("{name}.weight"), rows, cols)?,
            bias: self.vector(&format!("{name}.bias"), rows)?,
        })
    }

    fn norm(&self, name: &str, n: usize) -> Result<Norm, Error> {
        Ok(Norm { gain: self.vector(&format!("{name}.weight"), n)?, bias: self.vector(&format!("{name}.bias"), n)? })
    }

    fn attention(&mut self, prefix: &str, name: &str, n: usize) -> Result<Attention<W>, Error> {
        Ok(Attention {
            norm: self.norm(&format!("{prefix}.{name}_ln"), n)?,
            q: self.linear(&format!("{prefix}.{name}.query"), n, n)?,
            k: self.weight(&format!("{prefix}.{name}.key.weight"), n, n)?,
            v: self.linear(&format!("{prefix}.{name}.value"), n, n)?,
            out: self.linear(&format!("{prefix}.{name}.out"), n, n)?,
        })
    }

    fn mlp(&mut self, prefix: &str, n: usize) -> Result<Mlp<W>, Error> {
        Ok(Mlp {
            norm: self.norm(&format!("{prefix}.mlp_ln"), n)?,
            up: self.linear(&format!("{prefix}.mlp.0"), 4 * n, n)?,
            down: self.linear(&format!("{prefix}.mlp.2"), n, 4 * n)?,
        })
    }
}

impl<W> Model<W> {
    pub fn new<'l>(file: &File, load: &'l mut Load<'l, W>) -> Result<Model<W>, Error> {
        let hp = file.hparams;
        let mut t = Tensors { file, load };
        let n = hp.n_audio_state;
        let mut conv = |name: &str, channels: usize| -> Result<Linear<W>, Error> {
            Ok(Linear {
                weight: t.weight(&format!("{name}.weight"), n, channels * 3)?,
                bias: t.vector(&format!("{name}.bias"), n)?,
            })
        };
        let conv = [conv("encoder.conv1", hp.n_mels)?, conv("encoder.conv2", n)?];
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
            conv,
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
