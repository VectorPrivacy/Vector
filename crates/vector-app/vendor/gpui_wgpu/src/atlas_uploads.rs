//! Small atlas tiles, gathered on the CPU and uploaded together with the frame that shows them.
//! `Queue::write_texture` makes and maps a driver buffer per call, which costs a new glyph
//! several times what rasterizing it does.

use gpui::{Bounds, DevicePixels, TileId};

/// Rows share this pitch, the alignment buffer copies need.
const PITCH: usize = 1024;
/// Tiles up to this many bytes a row, and rows, are gathered; larger ones are written directly.
const MAX_ROW: usize = PITCH;
const MAX_ROWS: usize = 256;
/// Gathered bytes past which they go without waiting for a frame.
const HELD: usize = 2 << 20;
/// Capacity kept between frames.
const KEPT: usize = 128 << 10;

#[derive(Default)]
pub(crate) struct Uploads {
    /// The tiles' texels, one tile after another.
    bytes: Vec<u8>,
    copies: Vec<Copy>,
}

struct Copy {
    texture: wgpu::Texture,
    tile: TileId,
    to: Bounds<DevicePixels>,
    from: usize,
    /// Bytes a row.
    row: usize,
}

/// Neighbours in one texture, sent as one copy: a phone's GL driver takes as long over a call as
/// over the texels of a dozen glyphs.
#[derive(Debug, PartialEq)]
struct Strip {
    copies: std::ops::Range<usize>,
    row: usize,
    rows: usize,
    /// Where it lies among the rows of [`PITCH`] bytes.
    at: usize,
}

#[derive(Default, Clone, Copy)]
struct Shelf {
    top: usize,
    rows: usize,
    used: usize,
}

impl Shelf {
    fn place(&mut self, row: usize, rows: usize) -> usize {
        // Copies start on whole texels, and on the four bytes some queues ask for.
        let wide = row.next_multiple_of(4);
        if self.used + wide > PITCH || rows > self.rows.max(1) * 2 {
            *self = Shelf { top: self.top + self.rows, rows: 0, used: 0 };
        }
        let at = self.top * PITCH + self.used;
        self.used += wide;
        self.rows = self.rows.max(rows);
        at
    }

    fn end(&self) -> usize {
        (self.top + self.rows) * PITCH
    }
}

/// Joins `copies`, sorted by texture, row and column, wherever one starts as the last ends. The
/// atlas gives a tile its shelf's whole height, so nothing lives under the shorter of two. Pieces
/// of one tile stay apart: they do have each other underneath.
fn strips(copies: &[Copy]) -> (Vec<Strip>, usize) {
    let mut strips: Vec<Strip> = Vec::new();
    for (i, c) in copies.iter().enumerate() {
        let rows = c.to.size.height.0 as usize;
        if let (Some(strip), Some(last)) = (strips.last_mut(), i.checked_sub(1).map(|i| &copies[i])) {
            let joins = last.to.origin.y == c.to.origin.y
                && last.to.origin.x + last.to.size.width == c.to.origin.x
                && last.tile != c.tile
                && strip.row + c.row <= PITCH
                && last.texture == c.texture;
            if joins {
                strip.copies.end = i + 1;
                strip.row += c.row;
                strip.rows = strip.rows.max(rows);
                continue;
            }
        }
        strips.push(Strip { copies: i..i + 1, row: c.row, rows, at: 0 });
    }
    let mut shelf = Shelf::default();
    for s in &mut strips {
        s.at = shelf.place(s.row, s.rows);
    }
    (strips, shelf.end())
}

impl Uploads {
    pub fn takes(row: usize, rows: usize) -> bool {
        row <= MAX_ROW && rows <= MAX_ROWS && row > 0 && rows > 0
    }

    pub fn is_full(&self) -> bool {
        self.bytes.len() >= HELD
    }

    /// `data` is `to` in tightly packed rows of `row` bytes.
    pub fn push(&mut self, texture: &wgpu::Texture, tile: TileId, to: Bounds<DevicePixels>, data: &[u8], row: usize) {
        let from = self.bytes.len();
        self.bytes.extend_from_slice(&data[..row * to.size.height.0 as usize]);
        self.copies.push(Copy { texture: texture.clone(), tile, to, from, row });
    }

    /// Forgets a tile that was removed: its space may be written again before these go.
    pub fn cancel(&mut self, texture: &wgpu::Texture, tile: TileId) {
        self.copies.retain(|c| c.tile != tile || c.texture != *texture);
    }

    pub fn clear(&mut self) {
        self.bytes.clear();
        self.bytes.shrink_to(KEPT);
        self.copies.clear();
    }

    /// The copies, to submit ahead of whatever samples them.
    pub fn take(&mut self, device: &wgpu::Device) -> Option<wgpu::CommandBuffer> {
        if self.copies.is_empty() {
            self.clear();
            return None;
        }
        self.copies.sort_unstable_by(|a, b| {
            let at = |c: &Copy| (c.to.origin.y.0, c.to.origin.x.0);
            a.texture.cmp(&b.texture).then_with(|| at(a).cmp(&at(b)))
        });
        let (strips, size) = strips(&self.copies);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("atlas_uploads"),
            size: size as u64,
            usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: true,
        });
        match buffer.slice(..).get_mapped_range_mut() {
            Ok(mut mapped) => {
                for s in &strips {
                    let mut at = s.at;
                    for c in &self.copies[s.copies.clone()] {
                        for (y, row) in self.bytes[c.from..].chunks_exact(c.row).take(c.to.size.height.0 as usize).enumerate() {
                            let to = at + y * PITCH;
                            mapped.slice(to..to + c.row).copy_from_slice(row);
                        }
                        at += c.row;
                    }
                }
            }
            Err(e) => {
                // A lost device, which empties the atlas once it is noticed.
                log::error!("atlas uploads: {e}");
                self.clear();
                return None;
            }
        }
        buffer.unmap();
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("atlas_uploads") });
        for s in &strips {
            let first = &self.copies[s.copies.start];
            let texel = first.row / first.to.size.width.0 as usize;
            encoder.copy_buffer_to_texture(
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: s.at as u64,
                        bytes_per_row: Some(PITCH as u32),
                        rows_per_image: None,
                    },
                },
                wgpu::TexelCopyTextureInfo {
                    texture: &first.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: first.to.origin.x.0 as u32, y: first.to.origin.y.0 as u32, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::Extent3d { width: (s.row / texel) as u32, height: s.rows as u32, depth_or_array_layers: 1 },
            );
        }
        self.clear();
        Some(encoder.finish())
    }
}
