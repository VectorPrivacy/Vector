//! whisper.cpp's model files: a header, the mel filterbank, the vocabulary and the tensors, plus
//! the client's aligned copy of the same, where each tensor's data starts on a boundary.

use crate::Error;

const MAGIC: u32 = 0x6767_6d6c;
const ALIGNED_MAGIC: u32 = 0x4c41_5756;

/// ggml's tensor types a Whisper file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    F32,
    F16,
    Q4_0,
    Q4_1,
    Q5_0,
    Q5_1,
    Q8_0,
}

impl Kind {
    fn from_id(id: i32) -> Option<Kind> {
        Some(match id {
            0 => Kind::F32,
            1 => Kind::F16,
            2 => Kind::Q4_0,
            3 => Kind::Q4_1,
            6 => Kind::Q5_0,
            7 => Kind::Q5_1,
            8 => Kind::Q8_0,
            _ => return None,
        })
    }

    /// Values in a block, and its bytes.
    pub fn block(self) -> (usize, usize) {
        match self {
            Kind::F32 => (1, 4),
            Kind::F16 => (1, 2),
            Kind::Q4_0 => (32, 18),
            Kind::Q4_1 => (32, 20),
            Kind::Q5_0 => (32, 22),
            Kind::Q5_1 => (32, 24),
            Kind::Q8_0 => (32, 34),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Hparams {
    pub n_vocab: usize,
    pub n_audio_ctx: usize,
    pub n_audio_state: usize,
    pub n_audio_head: usize,
    pub n_audio_layer: usize,
    pub n_text_ctx: usize,
    pub n_text_state: usize,
    pub n_text_head: usize,
    pub n_text_layer: usize,
    pub n_mels: usize,
}

pub struct Filters {
    pub n_mel: usize,
    pub n_fft: usize,
    /// `[n_mel][n_fft]`.
    pub data: Vec<f32>,
}

#[derive(Clone, Copy)]
pub struct Tensor<'a> {
    pub kind: Kind,
    /// ggml's order, fastest first; unused ones are 1.
    pub ne: [usize; 3],
    pub data: &'a [u8],
}

pub struct File<'a> {
    pub hparams: Hparams,
    pub filters: Filters,
    pub tokens: Vec<&'a [u8]>,
    pub tensors: std::collections::HashMap<&'a str, Tensor<'a>>,
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.data.len()).ok_or(Error::Model("truncated file"))?;
        let out = &self.data[self.at..end];
        self.at = end;
        Ok(out)
    }

    fn i32(&mut self) -> Result<i32, Error> {
        Ok(i32::from_le_bytes(self.bytes(4)?.try_into().expect("4 bytes")))
    }

    fn size(&mut self, max: usize) -> Result<usize, Error> {
        usize::try_from(self.i32()?).ok().filter(|&v| v <= max).ok_or(Error::Model("a size out of range"))
    }
}

impl<'a> File<'a> {
    pub fn parse(data: &'a [u8]) -> Result<File<'a>, Error> {
        let mut r = Reader { data, at: 0 };
        let mut magic = r.i32()? as u32;
        let mut align = 1usize;
        if magic == ALIGNED_MAGIC {
            let version = r.i32()?;
            align = r.size(1 << 16)?;
            r.bytes(8 + 8 + 32)?;
            magic = r.i32()? as u32;
            if version != 1 || align < 32 || !align.is_power_of_two() {
                return Err(Error::Model("unsupported aligned copy"));
            }
        }
        if magic != MAGIC {
            return Err(Error::Model("not a Whisper model"));
        }
        let mut h = [0usize; 10];
        for slot in &mut h {
            *slot = r.size(1 << 20)?;
        }
        let _ftype = r.i32()?;
        let hparams = Hparams {
            n_vocab: h[0],
            n_audio_ctx: h[1],
            n_audio_state: h[2],
            n_audio_head: h[3],
            n_audio_layer: h[4],
            n_text_ctx: h[5],
            n_text_state: h[6],
            n_text_head: h[7],
            n_text_layer: h[8],
            n_mels: h[9],
        };
        let sane = |state: usize, head: usize, layers: usize| head > 0 && state % head == 0 && state % 32 == 0 && state <= 4096 && layers <= 64;
        if !sane(hparams.n_audio_state, hparams.n_audio_head, hparams.n_audio_layer)
            || !sane(hparams.n_text_state, hparams.n_text_head, hparams.n_text_layer)
            || hparams.n_text_state != hparams.n_audio_state
            || hparams.n_audio_ctx == 0
            || hparams.n_audio_ctx > 1 << 14
            || hparams.n_text_ctx == 0
            || hparams.n_text_ctx > 1 << 14
            || hparams.n_mels == 0
            || hparams.n_mels > 256
            || hparams.n_vocab < 50000
            || hparams.n_vocab > 60000
        {
            return Err(Error::Model("unsupported model shape"));
        }

        let (n_mel, n_fft) = (r.size(256)?, r.size(1024)?);
        let filters = Filters {
            n_mel,
            n_fft,
            data: r.bytes(n_mel * n_fft * 4)?.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().expect("4 bytes"))).collect(),
        };

        let n = r.size(hparams.n_vocab)?;
        let mut tokens = Vec::with_capacity(n);
        for _ in 0..n {
            let len = r.size(1024)?;
            tokens.push(r.bytes(len)?);
        }

        let mut tensors = std::collections::HashMap::new();
        while r.at < data.len() {
            let n_dims = r.size(3)?;
            let length = r.size(128)?;
            let kind = Kind::from_id(r.i32()?).ok_or(Error::Model("a tensor of an unsupported type"))?;
            let mut ne = [1usize; 3];
            for slot in ne.iter_mut().take(n_dims) {
                *slot = r.size(1 << 20)?;
            }
            let name = std::str::from_utf8(r.bytes(length)?).map_err(|_| Error::Model("a bad tensor name"))?;
            let (per, bytes) = kind.block();
            if ne[0] % per != 0 {
                return Err(Error::Model("a tensor's row doesn't fill its blocks"));
            }
            let len = (ne[0] / per)
                .checked_mul(ne[1])
                .and_then(|v| v.checked_mul(ne[2]))
                .and_then(|v| v.checked_mul(bytes))
                .ok_or(Error::Model("a tensor too large"))?;
            r.at = r.at.next_multiple_of(align);
            let data = r.bytes(len)?;
            tensors.insert(name, Tensor { kind, ne, data });
        }
        Ok(File { hparams, filters, tokens, tensors })
    }
}
