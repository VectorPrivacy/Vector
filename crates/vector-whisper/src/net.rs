//! The network as the transcription rules drive it, and what its engines share.

use crate::Error;
use crate::cpu::Cpu;

/// An input token of a decode.
#[derive(Clone, Copy)]
pub struct Token {
    pub id: u32,
    pub pos: u32,
    pub seq: u32,
    /// Whether its next-token scores are wanted.
    pub output: bool,
}

/// One slot of the decoder's key and value cache.
#[derive(Clone, Copy, Default)]
pub struct Cell {
    pub pos: u32,
    /// Bit per sequence holding it; 0 is free.
    pub seqs: u32,
}

impl Cell {
    /// Whether `token` attends to it.
    pub fn sees(&self, token: &Token) -> bool {
        self.seqs & 1 << token.seq != 0 && self.pos <= token.pos
    }
}

/// Which sequences hold which slots, as every engine's cache is laid out.
#[derive(Default)]
pub struct Cells {
    cells: Vec<Cell>,
    head: usize,
}

impl Cells {
    pub fn all(&self) -> &[Cell] {
        &self.cells
    }

    /// Empties the cache, with room for `sequences` transcripts of `n_text_ctx` tokens.
    pub fn reset(&mut self, n_text_ctx: usize, sequences: usize) {
        let base = n_text_ctx.next_multiple_of(256);
        let cells = base * if sequences > 1 { sequences + 2 } else { 1 };
        if self.cells.len() < cells {
            self.cells.resize(cells, Cell::default());
        }
        self.cells.fill(Cell::default());
        self.head = 0;
    }

    /// Makes `to` hold all that `from` does.
    pub fn copy(&mut self, from: u32, to: u32) {
        for cell in &mut self.cells {
            if cell.seqs & 1 << from != 0 {
                cell.seqs |= 1 << to;
            }
        }
    }

    pub fn drop_sequence(&mut self, seq: u32) {
        for cell in &mut self.cells {
            cell.seqs &= !(1 << seq);
        }
    }

    /// One past the last held slot.
    pub fn used(&self) -> usize {
        self.cells.iter().rposition(|c| c.seqs != 0).map_or(0, |i| i + 1)
    }

    /// Takes a run of free slots for `tokens`, searching on from the last, and gives its start.
    pub fn place(&mut self, tokens: &[Token]) -> Option<usize> {
        let (len, count) = (self.cells.len(), tokens.len());
        if count > len {
            return None;
        }
        let mut head = self.head;
        let mut tried = 0;
        while tried < len {
            if head + count > len {
                tried += len - head;
                head = 0;
                continue;
            }
            match self.cells[head..head + count].iter().position(|c| c.seqs != 0) {
                Some(taken) => {
                    head += taken + 1;
                    tried += taken + 1;
                }
                None => {
                    self.head = head;
                    for (cell, t) in self.cells[head..head + count].iter_mut().zip(tokens) {
                        *cell = Cell { pos: t.pos, seqs: 1 << t.seq };
                    }
                    return Some(head);
                }
            }
        }
        None
    }
}

/// The engine a state runs on.
pub enum Net {
    Cpu(Box<Cpu>),
    #[cfg(feature = "gpu")]
    Gpu(Box<crate::gpu::Engine>),
}

macro_rules! each {
    ($net:expr, $e:ident => $body:expr) => {
        match $net {
            Net::Cpu($e) => $body,
            #[cfg(feature = "gpu")]
            Net::Gpu($e) => $body,
        }
    };
}

impl Net {
    pub fn set_threads(&mut self, threads: usize) {
        match self {
            Net::Cpu(cpu) => cpu.threads = threads,
            #[cfg(feature = "gpu")]
            Net::Gpu(_) => {}
        }
    }

    /// Encodes `n_ctx` frames from `mel`, `[n_mels][2 * n_ctx]`.
    pub async fn encode(&mut self, mel: &[f32], n_ctx: usize, stop: &dyn Fn() -> bool) -> Result<(), Error> {
        match self {
            Net::Cpu(cpu) => cpu.encode(mel, n_ctx, stop),
            #[cfg(feature = "gpu")]
            Net::Gpu(gpu) => gpu.encode(mel, n_ctx, stop).await,
        }
    }

    /// Runs `tokens` through the decoder, writing the scores of each output token's successor to
    /// `logits`. `align` records the alignment heads' attention.
    pub async fn decode(
        &mut self,
        tokens: &[Token],
        logits: &mut Vec<f32>,
        align: Option<&[(usize, usize)]>,
        stop: &dyn Fn() -> bool,
    ) -> Result<(), Error> {
        match self {
            Net::Cpu(cpu) => cpu.decode(tokens, logits, align, stop),
            #[cfg(feature = "gpu")]
            Net::Gpu(gpu) => gpu.decode(tokens, logits, align, stop).await,
        }
    }

    /// Frames of the last encode.
    pub fn frames(&self) -> usize {
        each!(self, e => e.frames())
    }

    /// Room for `sequences` sequences of a transcript, forgetting what was cached.
    pub fn reset_cache(&mut self, sequences: usize) {
        each!(self, e => e.reset_cache(sequences))
    }

    pub fn cells(&mut self) -> &mut Cells {
        each!(self, e => e.cells())
    }

    /// Cross-attention weights of the alignment heads, `[head][token][frame]`.
    pub fn take_alignment(&mut self) -> Vec<Vec<f32>> {
        each!(self, e => std::mem::take(&mut e.alignment))
    }
}
