//! Weights on the card: blocks repacked into words a shader can address.

use std::sync::Mutex;

use wgpu::util::DeviceExt;
use wgpu::{Buffer, BufferUsages, WriteOnly};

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

    /// `data` as the file lays it out, repacked for the card into `out`: any table, then each
    /// block's scale (and minimum) as a float's bits and its other bytes. Half floats go as they
    /// are. The shared workers take a run of blocks each.
    fn write(self, data: &[u8], out: WriteOnly<'_, [u8]>) {
        let (_, bytes, words) = self.block();
        // A format kept as it is copies in runs of this many bytes.
        let (from, to) = if words == 0 { (4096, 4096) } else { (bytes, words * 4) };
        let table = self.table();
        let (mut head, mut out) = out.split_at(table.len());
        head.copy_from_slice(&table);
        let pool = crate::pool::shared();
        let each = data.len().div_ceil(from).div_ceil(4 * crate::cpu::cores()).max(1);
        let mut runs = Vec::new();
        for run in data.chunks(each * from) {
            let len = if words == 0 { run.len() } else { run.len() / from * to };
            let (piece, rest) = out.split_at(len);
            runs.push(Mutex::new(Some((run, piece))));
            out = rest;
        }
        pool.run(runs.len(), |i| {
            let Some((run, mut piece)) = runs[i].lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
            if words == 0 {
                return piece.copy_from_slice(run);
            }
            // The widest block, six-bit values', is 53 words.
            let mut packed = [0u8; 212];
            for block in run.chunks_exact(from) {
                let (mut one, rest) = piece.split_at(to);
                self.pack(block, &mut packed[..to]);
                one.copy_from_slice(&packed[..to]);
                piece = rest;
            }
        });
    }

    /// One block's words.
    fn pack(self, block: &[u8], out: &mut [u8]) {
        let float = |at: usize| half(u16::from_le_bytes([block[at], block[at + 1]])).to_le_bytes();
        match self {
            // The file's order: low nibbles, high bits, the small scales, then the scale.
            Format::Q6 => {
                out[..4].copy_from_slice(&float(208));
                out[4..20].copy_from_slice(&block[192..208]);
                out[20..].copy_from_slice(&block[..192]);
            }
            Format::Q4K | Format::Q5K => {
                out[..4].copy_from_slice(&float(0));
                out[4..8].copy_from_slice(&float(2));
                out[8..].copy_from_slice(&block[4..]);
            }
            _ => {
                out[..4].copy_from_slice(&float(0));
                out[4..].copy_from_slice(&block[2..]);
            }
        }
    }
}

pub struct Weight {
    pub buffer: Buffer,
    pub format: Format,
}

pub fn upload(card: &Card, bytes: &[u8]) -> Buffer {
    card.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage: BufferUsages::STORAGE })
}

/// A buffer of `data` in `format`, repacked straight into its mapping.
pub fn packed(card: &Card, format: Format, data: &[u8]) -> Result<Buffer, String> {
    let len = format.card_len(data.len());
    let buffer = card.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (len as u64).next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT),
        usage: BufferUsages::STORAGE,
        mapped_at_creation: true,
    });
    let mut view = buffer.slice(..).get_mapped_range_mut().map_err(|e| e.to_string())?;
    format.write(data, view.slice(..len));
    drop(view);
    buffer.unmap();
    Ok(buffer)
}

/// An upload is held twice until the card takes it, so a model goes across this much at a time.
const STAGED: u64 = 64 << 20;

/// Uploads on their way to the card.
#[derive(Default)]
pub struct Staged {
    waiting: u64,
    sent: Option<wgpu::SubmissionIndex>,
}

impl Staged {
    /// Counts `added`, sending what waits once it adds up to [`STAGED`]. The card takes one batch
    /// while the next is packed.
    pub fn add(&mut self, card: &Card, added: u64) -> Result<(), String> {
        self.waiting += added;
        if self.waiting < STAGED {
            return Ok(());
        }
        self.waiting = 0;
        let before = self.sent.replace(card.queue.submit([]));
        // A browser ignores the wait: its event loop drives the card.
        if let Some(index) = before {
            let wait = wgpu::PollType::Wait { submission_index: Some(index), timeout: None };
            card.device.poll(wait).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
