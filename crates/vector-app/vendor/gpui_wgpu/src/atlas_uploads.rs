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
    /// Shelves of tiles side by side.
    bytes: Vec<u8>,
    copies: Vec<Copy>,
    shelf: Shelf,
}

#[derive(Default, Clone, Copy)]
struct Shelf {
    top: usize,
    rows: usize,
    used: usize,
}

struct Copy {
    texture: wgpu::Texture,
    tile: TileId,
    to: Bounds<DevicePixels>,
    from: usize,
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
        let from = self.place(row, data.len() / row);
        for (i, src) in data.chunks_exact(row).enumerate() {
            self.bytes[from + i * PITCH..][..row].copy_from_slice(src);
        }
        self.copies.push(Copy { texture: texture.clone(), tile, to, from });
    }

    fn place(&mut self, row: usize, rows: usize) -> usize {
        // Copies start on whole texels, and on the four bytes some queues ask for.
        let wide = row.next_multiple_of(4);
        let s = &mut self.shelf;
        if s.used + wide > PITCH || rows > s.rows.max(1) * 2 {
            *s = Shelf { top: s.top + s.rows, rows: 0, used: 0 };
        }
        let from = s.top * PITCH + s.used;
        s.used += wide;
        s.rows = s.rows.max(rows);
        let end = (s.top + s.rows) * PITCH;
        if self.bytes.len() < end {
            self.bytes.resize(end, 0);
        }
        from
    }

    /// Forgets a tile that was removed: its space may be written again before these go.
    pub fn cancel(&mut self, texture: &wgpu::Texture, tile: TileId) {
        self.copies.retain(|c| c.tile != tile || c.texture != *texture);
    }

    pub fn clear(&mut self) {
        self.bytes.clear();
        self.bytes.shrink_to(KEPT);
        self.copies.clear();
        self.shelf = Shelf::default();
    }

    /// The copies, to submit ahead of whatever samples them.
    pub fn take(&mut self, device: &wgpu::Device) -> Option<wgpu::CommandBuffer> {
        if self.copies.is_empty() {
            self.clear();
            return None;
        }
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("atlas_uploads"),
            size: self.bytes.len() as u64,
            usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: true,
        });
        match buffer.slice(..).get_mapped_range_mut() {
            Ok(mut mapped) => mapped.copy_from_slice(&self.bytes),
            Err(e) => {
                // A lost device, which empties the atlas once it is noticed.
                log::error!("atlas uploads: {e}");
                self.clear();
                return None;
            }
        }
        buffer.unmap();
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("atlas_uploads") });
        for c in &self.copies {
            encoder.copy_buffer_to_texture(
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: c.from as u64,
                        bytes_per_row: Some(PITCH as u32),
                        rows_per_image: None,
                    },
                },
                wgpu::TexelCopyTextureInfo {
                    texture: &c.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: c.to.origin.x.0 as u32, y: c.to.origin.y.0 as u32, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::Extent3d {
                    width: c.to.size.width.0 as u32,
                    height: c.to.size.height.0 as u32,
                    depth_or_array_layers: 1,
                },
            );
        }
        self.clear();
        Some(encoder.finish())
    }
}
