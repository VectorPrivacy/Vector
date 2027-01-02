//! Weights on the card: blocks repacked into words a shader can address.

use wgpu::util::DeviceExt;
use wgpu::{Buffer, BufferUsages};

use super::{Card, grids, shaders};
use crate::q4::half;

/// How a weight is packed on the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    F16,
    Q8,
    Q5,
    Q4,
    Q6,
    Q4K,
    Q5K,
    Iq2S,
    Iq3S,
    Iq3Xxs,
}

impl Format {
    pub const COUNT: usize = 10;

    /// The one ggml's type number `kind` is, among those of a quantised matrix.
    pub fn of(kind: u32) -> Option<Format> {
        Some(match kind {
            1 => Format::F16,
            2 => Format::Q4,
            6 => Format::Q5,
            8 => Format::Q8,
            12 => Format::Q4K,
            13 => Format::Q5K,
            14 => Format::Q6,
            18 => Format::Iq3Xxs,
            21 => Format::Iq3S,
            22 => Format::Iq2S,
            _ => return None,
        })
    }

    /// The WGSL that reads it.
    pub(super) fn quad(self) -> &'static str {
        match self {
            Format::F16 => shaders::F16,
            Format::Q8 => shaders::Q8,
            Format::Q5 => shaders::Q5,
            Format::Q4 => shaders::Q4,
            Format::Q6 => shaders::Q6,
            Format::Q4K => shaders::Q4K,
            Format::Q5K => shaders::Q5K,
            Format::Iq2S => shaders::IQ2S,
            Format::Iq3S => shaders::IQ3S,
            Format::Iq3Xxs => shaders::IQ3XXS,
        }
    }

    /// Its place among the Metal kernels, where they read it.
    pub(super) fn metal(self) -> Option<usize> {
        Some(match self {
            Format::F16 => 0,
            Format::Q8 => 1,
            Format::Q5 => 2,
            Format::Q4 => 3,
            _ => return None,
        })
    }

    /// Values in a block, its bytes in the file, and the words it becomes.
    fn block(self) -> (usize, usize, usize) {
        match self {
            Format::F16 => (1, 2, 0),
            Format::Q8 => (32, 34, 9),
            Format::Q5 => (32, 22, 6),
            Format::Q4 => (32, 18, 5),
            Format::Q6 => (256, 210, 53),
            Format::Q4K => (256, 144, 37),
            Format::Q5K => (256, 176, 45),
            Format::Iq2S => (256, 82, 21),
            Format::Iq3S => (256, 110, 28),
            Format::Iq3Xxs => (256, 98, 25),
        }
    }

    /// Bytes a matrix of `rows` by `cols` takes in the file, where `cols` is whole blocks.
    pub fn file_len(self, cols: usize, rows: usize) -> Option<usize> {
        let (values, bytes, _) = self.block();
        (cols > 0 && cols % values == 0).then(|| (cols / values).checked_mul(bytes)?.checked_mul(rows)).flatten()
    }

    /// Bytes its words take on the card, for `len` bytes of the file.
    pub fn card_len(self, len: usize) -> usize {
        let (_, bytes, words) = self.block();
        match words {
            0 => len,
            _ => self.table().len() + len / bytes * words * 4,
        }
    }

    /// The lookup table an imatrix format's values index, which its words follow.
    fn table(self) -> Vec<u8> {
        match self {
            Format::Iq2S => grids::IQ2S.iter().flat_map(|v| v.to_le_bytes()).collect(),
            Format::Iq3S => grids::IQ3S.iter().flat_map(|v| v.to_le_bytes()).collect(),
            Format::Iq3Xxs => grids::IQ3XXS.iter().flat_map(|v| v.to_le_bytes()).collect(),
            _ => Vec::new(),
        }
    }

    /// `data` as the file lays it out, repacked for the card: any table, then each block's scale
    /// (and minimum) as a float's bits and its other bytes. Half floats go as they are.
    pub fn words(self, data: &[u8]) -> std::borrow::Cow<'_, [u8]> {
        let (_, bytes, words) = self.block();
        if words == 0 {
            return data.into();
        }
        let mut out = self.table();
        out.reserve_exact(data.len() / bytes * words * 4);
        let float = |b: &[u8]| half(u16::from_le_bytes([b[0], b[1]])).to_le_bytes();
        for block in data.chunks_exact(bytes) {
            match self {
                // The file's order: low nibbles, high bits, the small scales, then the scale.
                Format::Q6 => {
                    let (values, rest) = block.split_at(192);
                    out.extend_from_slice(&float(&rest[16..]));
                    out.extend_from_slice(&rest[..16]);
                    out.extend_from_slice(values);
                }
                Format::Q4K | Format::Q5K => {
                    out.extend_from_slice(&float(block));
                    out.extend_from_slice(&float(&block[2..]));
                    out.extend_from_slice(&block[4..]);
                }
                _ => {
                    out.extend_from_slice(&float(block));
                    out.extend_from_slice(&block[2..]);
                }
            }
        }
        out.into()
    }
}

pub struct Weight {
    pub buffer: Buffer,
    pub format: Format,
}

pub fn upload(card: &Card, bytes: &[u8]) -> Buffer {
    card.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage: BufferUsages::STORAGE })
}

/// An upload is held twice until the card takes it, so a model goes across this much at a time.
const STAGED: u64 = 64 << 20;

/// Sends the uploads waiting once they add up to [`STAGED`].
pub fn flush(card: &Card, staged: &mut u64, added: u64) -> Result<(), String> {
    *staged += added;
    if *staged >= STAGED {
        *staged = 0;
        card.queue.submit([]);
        // A browser drives this from its event loop.
        #[cfg(not(target_family = "wasm"))]
        card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
    }
    Ok(())
}
