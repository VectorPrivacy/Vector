//! Weights on the card: blocks repacked into words a shader can address.

use wgpu::util::DeviceExt;
use wgpu::{Buffer, BufferUsages};

use super::{Card, shaders};
use crate::q4::half;

/// How a weight is packed on the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    F16,
    Q8,
    Q5,
    Q4,
    Q6,
}

impl Format {
    pub const COUNT: usize = 5;

    /// The WGSL that reads it.
    pub(super) fn quad(self) -> &'static str {
        match self {
            Format::F16 => shaders::F16,
            Format::Q8 => shaders::Q8,
            Format::Q5 => shaders::Q5,
            Format::Q4 => shaders::Q4,
            Format::Q6 => shaders::Q6,
        }
    }

    /// Its place among the Metal kernels, where they read it.
    pub(super) fn metal(self) -> Option<usize> {
        Some(match self {
            Format::F16 => 0,
            Format::Q8 => 1,
            Format::Q5 => 2,
            Format::Q4 => 3,
            Format::Q6 => return None,
        })
    }

    /// Bytes of a block in the file, and the words it becomes.
    fn block(self) -> (usize, usize) {
        match self {
            Format::F16 => (2, 0),
            Format::Q8 => (34, 9),
            Format::Q5 => (22, 6),
            Format::Q4 => (18, 5),
            Format::Q6 => (210, 53),
        }
    }

    /// `data` as the file lays it out, repacked for the card: the scale as a float's bits, then
    /// the block's other bytes, the sixteen small scales of a six-bit one first. Half floats go
    /// as they are.
    pub fn words(self, data: &[u8]) -> std::borrow::Cow<'_, [u8]> {
        let (bytes, words) = self.block();
        if words == 0 {
            return data.into();
        }
        let mut out = Vec::with_capacity(data.len() / bytes * words * 4);
        for block in data.chunks_exact(bytes) {
            if self == Format::Q6 {
                // The file's order: low nibbles, high bits, the small scales, then the scale.
                let (values, rest) = block.split_at(192);
                out.extend_from_slice(&half(u16::from_le_bytes([rest[16], rest[17]])).to_le_bytes());
                out.extend_from_slice(&rest[..16]);
                out.extend_from_slice(values);
            } else {
                out.extend_from_slice(&half(u16::from_le_bytes([block[0], block[1]])).to_le_bytes());
                out.extend_from_slice(&block[2..]);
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
