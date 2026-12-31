use anyhow::{Context as _, Result};
use etagere::{BucketedAtlasAllocator, size2};
use gpui::{
    AtlasBackend, AtlasKey, AtlasMoves, AtlasState, AtlasTextureId, AtlasTextureKind, AtlasTextureList,
    AtlasTile, Bounds, DevicePixels, PlatformAtlas, Point, Size, edge_padded_into, padded_size,
    write_edge_padded,
    texel_bytes,
};
use parking_lot::Mutex;
use std::{borrow::Cow, ops, sync::Arc};

use crate::{WgpuContext, atlas_uploads::Uploads};

fn device_size_to_etagere(size: Size<DevicePixels>) -> etagere::Size {
    size2(size.width.0, size.height.0)
}

fn etagere_point_to_device(point: etagere::Point) -> Point<DevicePixels> {
    Point {
        x: DevicePixels(point.x),
        y: DevicePixels(point.y),
    }
}

pub struct WgpuAtlas(Mutex<AtlasState<WgpuAtlasTextures>>);

struct WgpuAtlasTextures {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    max_texture_size: u32,
    color_texture_format: wgpu::TextureFormat,
    storage: WgpuAtlasStorage,
    /// A page that emptied, for the next one wanted: making 4 MB afresh can cost a frame.
    /// Given back at rest.
    spare: Option<WgpuAtlasTexture>,
    /// Border columns of a padded tile, gathered between writes.
    scratch: Vec<u8>,
    uploads: Uploads,
    next_texture_generation: u64,
    /// The tiles last written, newest last, and how many were ever written.
    writes: std::collections::VecDeque<(AtlasTextureId, gpui::TileId)>,
    written: u64,
}

const DEFAULT_ATLAS_SIZE: Size<DevicePixels> = Size { width: DevicePixels(1024), height: DevicePixels(1024) };

/// Writes remembered for a renderer to learn which sprites changed under it.
const WRITES_KEPT: usize = 1024;

pub struct WgpuTextureInfo {
    pub view: wgpu::TextureView,
    /// Distinguishes new textures that reuse an [`AtlasTextureId`].
    pub generation: u64,
}

impl WgpuAtlas {
    pub fn new(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        color_texture_format: wgpu::TextureFormat,
    ) -> Self {
        let max_texture_size = device.limits().max_texture_dimension_2d;
        WgpuAtlas(Mutex::new(AtlasState::new(WgpuAtlasTextures {
            device,
            queue,
            max_texture_size,
            color_texture_format,
            storage: WgpuAtlasStorage::default(),
            spare: None,
            scratch: Vec::new(),
            uploads: Uploads::default(),
            next_texture_generation: 0,
            writes: Default::default(),
            written: 0,
        })))
    }

    pub fn from_context(context: &WgpuContext) -> Self {
        Self::new(
            context.device.clone(),
            context.queue.clone(),
            context.color_texture_format(),
        )
    }

    /// Returns the view backing `id`, or `None` once every tile in it has been
    /// removed. A scene can still reference such a texture when a cached view
    /// replays a paint from before the image was dropped, so callers must skip
    /// those sprites rather than assume the texture exists.
    pub fn get_texture_info(&self, id: AtlasTextureId) -> Option<WgpuTextureInfo> {
        let lock = self.0.lock();
        let texture = lock.backend.storage.get(id)?;
        Some(WgpuTextureInfo {
            view: texture.view.clone(),
            generation: texture.generation,
        })
    }

    /// The tiles written since the last call, to submit ahead of the frame that samples them.
    pub(crate) fn take_uploads(&self) -> Option<wgpu::CommandBuffer> {
        let mut lock = self.0.lock();
        let t = &mut lock.backend;
        t.uploads.take(&t.device)
    }

    /// Clears all cached textures and tiles, forcing them to be recreated.
    /// Use this for incremental recovery when the device is still valid.
    pub fn clear(&self) {
        self.0.lock().clear(|textures| {
            textures.storage = WgpuAtlasStorage::default();
            textures.spare = None;
            textures.uploads.clear();
            textures.forget_writes();
        });
    }

    /// Handles device lost by clearing all textures and cached tiles.
    /// The atlas will lazily recreate textures as needed on subsequent frames.
    pub fn handle_device_lost(&self, context: &WgpuContext) {
        self.0.lock().clear(|textures| {
            textures.device = context.device.clone();
            textures.queue = context.queue.clone();
            textures.color_texture_format = context.color_texture_format();
            textures.storage = WgpuAtlasStorage::default();
            textures.spare = None;
            textures.uploads.clear();
            textures.forget_writes();
        });
    }
}

impl PlatformAtlas for WgpuAtlas {
    fn get_or_insert_with<'a>(
        &self,
        key: AtlasKey,
        build: &mut dyn FnMut() -> Result<Option<(Size<DevicePixels>, Cow<'a, [u8]>)>>,
    ) -> Result<Option<AtlasTile>> {
        self.0.lock().get_or_insert_with(key, build)
    }

    fn get_or_insert_padded_with<'a>(
        &self,
        key: AtlasKey,
        build: &mut dyn FnMut() -> Result<Option<(Size<DevicePixels>, Cow<'a, [u8]>)>>,
    ) -> Result<Option<AtlasTile>> {
        self.0.lock().get_or_insert_padded_with(key, build)
    }

    fn remove(&self, key: &AtlasKey) {
        self.0.lock().remove(key);
    }

    fn pack(&self) -> AtlasMoves {
        self.0.lock().backend.spare = None;
        AtlasMoves::default()
    }
}

impl crate::damage::Writes for WgpuAtlas {
    fn writes_since(&self, since: u64) -> (Option<Vec<(AtlasTextureId, gpui::TileId)>>, u64) {
        let lock = self.0.lock();
        let t = &lock.backend;
        let n = t.written.wrapping_sub(since);
        let tiles = (since <= t.written && n as usize <= t.writes.len())
            .then(|| t.writes.iter().skip(t.writes.len() - n as usize).copied().collect());
        (tiles, t.written)
    }
}

impl WgpuAtlasTextures {
    fn wrote(&mut self, tile: &AtlasTile) {
        if self.writes.len() == WRITES_KEPT {
            self.writes.pop_front();
        }
        self.writes.push_back((tile.texture_id, tile.tile_id));
        self.written += 1;
    }

    /// Past what any renderer remembers, so each redraws whole.
    fn forget_writes(&mut self) {
        self.writes.clear();
        self.written += WRITES_KEPT as u64 + 1;
    }
}

impl AtlasBackend for WgpuAtlasTextures {
    fn insert(
        &mut self,
        kind: AtlasTextureKind,
        size: Size<DevicePixels>,
        bytes: &[u8],
    ) -> Result<AtlasTile> {
        let tile = self.allocate(size, kind).context("failed to allocate")?;
        self.upload_texture(tile.texture_id, tile.tile_id, tile.bounds, bytes);
        self.wrote(&tile);
        Ok(tile)
    }

    fn insert_padded(
        &mut self,
        kind: AtlasTextureKind,
        size: Size<DevicePixels>,
        bytes: &[u8],
    ) -> Result<AtlasTile> {
        let tile = self.allocate(padded_size(size), kind).context("failed to allocate")?;
        self.wrote(&tile);
        let Some(texture) = self.storage.get(tile.texture_id) else {
            return Ok(tile);
        };
        let bpp = texel_bytes(kind);
        if texture.format == wgpu::TextureFormat::Rgba8Unorm {
            // Swizzled, so copied whole either way.
            let mut data = Vec::new();
            edge_padded_into(&mut data, bytes, size, bpp);
            swap_red_blue(&mut data);
            write_tile(&self.device, &self.queue, &mut self.uploads, texture, tile.tile_id, tile.bounds, &data);
            return Ok(tile);
        }
        let origin = tile.bounds.origin;
        write_edge_padded(bytes, size, bpp, &mut self.scratch, |at, part, src| {
            let bounds = Bounds { origin: Point { x: origin.x + at.x, y: origin.y + at.y }, size: part };
            write_tile(&self.device, &self.queue, &mut self.uploads, texture, tile.tile_id, bounds, src);
            Ok(())
        })?;
        Ok(tile)
    }

    fn remove(&mut self, tile: AtlasTile) {
        let id = tile.texture_id;
        let Some(texture_slot) = self.storage[id.kind].textures.get_mut(id.index as usize) else {
            return;
        };

        if let Some(mut texture) = texture_slot.take() {
            self.uploads.cancel(&texture.texture, tile.tile_id);
            texture.allocator.deallocate(tile.tile_id.into());
            texture.decrement_ref_count();
            if texture.is_unreferenced() {
                self.storage[id.kind]
                    .free_list
                    .push(texture.id.index as usize);
                if id.kind == AtlasTextureKind::Polychrome && texture.size() == DEFAULT_ATLAS_SIZE {
                    self.spare = Some(texture);
                }
            } else {
                *texture_slot = Some(texture);
            }
        }
    }
}

impl WgpuAtlasTextures {
    fn allocate(
        &mut self,
        size: Size<DevicePixels>,
        texture_kind: AtlasTextureKind,
    ) -> Option<AtlasTile> {
        {
            let textures = &mut self.storage[texture_kind];

            if let Some(tile) = textures
                .iter_mut()
                .rev()
                .find_map(|texture| texture.allocate(size))
            {
                return Some(tile);
            }
        }

        let texture = self.push_texture(size, texture_kind);
        texture.allocate(size)
    }

    fn push_texture(
        &mut self,
        min_size: Size<DevicePixels>,
        kind: AtlasTextureKind,
    ) -> &mut WgpuAtlasTexture {
        let max_texture_size = self.max_texture_size as i32;
        let max_atlas_size = Size {
            width: DevicePixels(max_texture_size),
            height: DevicePixels(max_texture_size),
        };

        let size = min_size.min(&max_atlas_size).max(&DEFAULT_ATLAS_SIZE);
        let format = match kind {
            AtlasTextureKind::Monochrome => wgpu::TextureFormat::R8Unorm,
            AtlasTextureKind::Subpixel | AtlasTextureKind::Polychrome => self.color_texture_format,
        };

        let kept = self.spare.take_if(|t| t.id.kind == kind && t.size() == size && t.format == format);
        let mut atlas_texture = kept.unwrap_or_else(|| self.new_texture(size, format));

        let texture_list = &mut self.storage[kind];
        let index = texture_list.free_list.pop();
        let generation = self.next_texture_generation;
        self.next_texture_generation = self.next_texture_generation.wrapping_add(1);

        atlas_texture.id = AtlasTextureId { index: index.unwrap_or(texture_list.textures.len()) as u32, kind };
        atlas_texture.generation = generation;
        atlas_texture.allocator.clear();

        if let Some(ix) = index {
            texture_list.textures[ix] = Some(atlas_texture);
            texture_list
                .textures
                .get_mut(ix)
                .and_then(|t| t.as_mut())
                .expect("texture must exist")
        } else {
            texture_list.textures.push(Some(atlas_texture));
            texture_list
                .textures
                .last_mut()
                .and_then(|t| t.as_mut())
                .expect("texture must exist")
        }
    }

    /// A page without its place in the storage yet.
    fn new_texture(&self, size: Size<DevicePixels>, format: wgpu::TextureFormat) -> WgpuAtlasTexture {
        let at = web_time::Instant::now();
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("atlas"),
            size: wgpu::Extent3d {
                width: size.width.0 as u32,
                height: size.height.0 as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: if cfg!(test) { wgpu::TextureUsages::COPY_SRC } else { wgpu::TextureUsages::empty() }
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        crate::gpu_bytes::ATLAS.fetch_add(texture_bytes(&texture), std::sync::atomic::Ordering::Relaxed);
        gpui::draw_stats::page_made(at.elapsed());
        WgpuAtlasTexture {
            id: AtlasTextureId { index: 0, kind: AtlasTextureKind::Polychrome },
            generation: 0,
            allocator: BucketedAtlasAllocator::new(device_size_to_etagere(size)),
            format,
            texture,
            view,
            live_atlas_keys: 0,
        }
    }

    /// Copied now from the caller's bytes, so only a swizzle needs its own.
    fn upload_texture(&mut self, id: AtlasTextureId, tile: gpui::TileId, bounds: Bounds<DevicePixels>, bytes: &[u8]) {
        let Some(texture) = self.storage.get(id) else {
            return;
        };
        let data = swizzle_upload_data(bytes, texture.format);
        write_tile(&self.device, &self.queue, &mut self.uploads, texture, tile, bounds, &data);
    }

}

fn write_tile(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    uploads: &mut Uploads,
    texture: &WgpuAtlasTexture,
    tile: gpui::TileId,
    bounds: Bounds<DevicePixels>,
    data: &[u8],
) {
    let at = web_time::Instant::now();
    let row = bounds.size.width.0 as usize * texture.bytes_per_pixel() as usize;
    if Uploads::takes(row, bounds.size.height.0 as usize) {
        uploads.push(&texture.texture, tile, bounds, data, row);
        if uploads.is_full() {
            queue.submit(uploads.take(device));
        }
        gpui::draw_stats::uploaded(data.len(), at.elapsed());
        return;
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture.texture,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: bounds.origin.x.0 as u32,
                y: bounds.origin.y.0 as u32,
                z: 0,
            },
            aspect: wgpu::TextureAspect::All,
        },
        data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(bounds.size.width.0 as u32 * texture.bytes_per_pixel() as u32),
            rows_per_image: None,
        },
        wgpu::Extent3d {
            width: bounds.size.width.0 as u32,
            height: bounds.size.height.0 as u32,
            depth_or_array_layers: 1,
        },
    );
    gpui::draw_stats::uploaded(data.len(), at.elapsed());
}

#[derive(Default)]
struct WgpuAtlasStorage {
    monochrome_textures: AtlasTextureList<WgpuAtlasTexture>,
    subpixel_textures: AtlasTextureList<WgpuAtlasTexture>,
    polychrome_textures: AtlasTextureList<WgpuAtlasTexture>,
}

impl ops::Index<AtlasTextureKind> for WgpuAtlasStorage {
    type Output = AtlasTextureList<WgpuAtlasTexture>;
    fn index(&self, kind: AtlasTextureKind) -> &Self::Output {
        match kind {
            AtlasTextureKind::Monochrome => &self.monochrome_textures,
            AtlasTextureKind::Subpixel => &self.subpixel_textures,
            AtlasTextureKind::Polychrome => &self.polychrome_textures,
        }
    }
}

impl ops::IndexMut<AtlasTextureKind> for WgpuAtlasStorage {
    fn index_mut(&mut self, kind: AtlasTextureKind) -> &mut Self::Output {
        match kind {
            AtlasTextureKind::Monochrome => &mut self.monochrome_textures,
            AtlasTextureKind::Subpixel => &mut self.subpixel_textures,
            AtlasTextureKind::Polychrome => &mut self.polychrome_textures,
        }
    }
}

impl WgpuAtlasStorage {
    fn get(&self, id: AtlasTextureId) -> Option<&WgpuAtlasTexture> {
        self[id.kind]
            .textures
            .get(id.index as usize)
            .and_then(|t| t.as_ref())
    }
}

struct WgpuAtlasTexture {
    id: AtlasTextureId,
    generation: u64,
    allocator: BucketedAtlasAllocator,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    format: wgpu::TextureFormat,
    live_atlas_keys: u32,
}

fn texture_bytes(t: &wgpu::Texture) -> i64 {
    let bpp = t.format().block_copy_size(None).unwrap_or(4) as i64;
    t.width() as i64 * t.height() as i64 * bpp
}

impl Drop for WgpuAtlasTexture {
    fn drop(&mut self) {
        crate::gpu_bytes::ATLAS.fetch_sub(texture_bytes(&self.texture), std::sync::atomic::Ordering::Relaxed);
    }
}

impl WgpuAtlasTexture {
    fn size(&self) -> Size<DevicePixels> {
        Size { width: DevicePixels(self.texture.width() as i32), height: DevicePixels(self.texture.height() as i32) }
    }

    fn allocate(&mut self, size: Size<DevicePixels>) -> Option<AtlasTile> {
        let allocation = self.allocator.allocate(device_size_to_etagere(size))?;
        let tile = AtlasTile {
            texture_id: self.id,
            tile_id: allocation.id.into(),
            padding: 0,
            bounds: Bounds {
                origin: etagere_point_to_device(allocation.rectangle.min),
                size,
            },
        };
        self.live_atlas_keys += 1;
        Some(tile)
    }

    fn bytes_per_pixel(&self) -> u8 {
        match self.format {
            wgpu::TextureFormat::R8Unorm => 1,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm => 4,
            _ => 4,
        }
    }

    fn decrement_ref_count(&mut self) {
        self.live_atlas_keys -= 1;
    }

    fn is_unreferenced(&self) -> bool {
        self.live_atlas_keys == 0
    }
}

fn swizzle_upload_data(bytes: &[u8], format: wgpu::TextureFormat) -> std::borrow::Cow<'_, [u8]> {
    if format != wgpu::TextureFormat::Rgba8Unorm {
        return std::borrow::Cow::Borrowed(bytes);
    }
    let mut data = bytes.to_vec();
    swap_red_blue(&mut data);
    std::borrow::Cow::Owned(data)
}

/// RGBA <-> BGRA in place. Whole pixels as masked `u32`s, which the compiler vectorises: ~3x the
/// per-byte swap.
fn swap_red_blue(bytes: &mut [u8]) {
    // SAFETY: any bit pattern is a valid u32.
    let (head, words, tail) = unsafe { bytes.align_to_mut::<u32>() };
    if !head.is_empty() {
        // Pixels straddle the words; image buffers never start here.
        for px in bytes.chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        return;
    }
    for w in words {
        let v = u32::from_le(*w);
        *w = ((v & 0xFF00_FF00) | ((v >> 16) & 0xFF) | ((v & 0xFF) << 16)).to_le();
    }
    for px in tail.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
}


#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::*;
    use gpui::block_on;
    use gpui::{ImageId, RenderImageParams};
    use std::sync::Arc;

    fn test_device_and_queue() -> anyhow::Result<(Arc<wgpu::Device>, Arc<wgpu::Queue>)> {
        block_on(async {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends: wgpu::Backends::all(),
                flags: wgpu::InstanceFlags::default(),
                backend_options: wgpu::BackendOptions::default(),
                memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
                display: None,
            });
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::LowPower,
                    compatible_surface: None,
                    force_fallback_adapter: false,
                    apply_limit_buckets: false,
                })
                .await
                .map_err(|error| anyhow::anyhow!("failed to request adapter: {error}"))?;
            let (device, queue) = adapter
                .request_device(&wgpu::DeviceDescriptor {
                    label: Some("wgpu_atlas_test_device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::downlevel_defaults()
                        .using_resolution(adapter.limits())
                        .using_alignment(adapter.limits()),
                    memory_hints: wgpu::MemoryHints::MemoryUsage,
                    trace: wgpu::Trace::Off,
                    experimental_features: wgpu::ExperimentalFeatures::disabled(),
                    default_queue: wgpu::QueueDescriptor::default(),
                })
                .await
                .map_err(|error| anyhow::anyhow!("failed to request device: {error}"))?;
            Ok((Arc::new(device), Arc::new(queue)))
        })
    }

    #[test]
    fn removing_a_new_tile_leaves_the_atlas_usable() -> anyhow::Result<()> {
        let (device, queue) = test_device_and_queue()?;

        let atlas = WgpuAtlas::new(device, queue, wgpu::TextureFormat::Bgra8Unorm);
        let key = AtlasKey::Image(RenderImageParams {
            image_id: ImageId(1),
            frame_index: 0,
        });
        let size = Size {
            width: DevicePixels(1),
            height: DevicePixels(1),
        };
        let mut build = || Ok(Some((size, Cow::Owned(vec![0, 0, 0, 255]))));

        atlas
            .get_or_insert_with(key.clone(), &mut build)?
            .expect("tile should be created");
        atlas.remove(&key);
        atlas
            .get_or_insert_with(key.clone(), &mut build)?
            .expect("tile should be created again");
        Ok(())
    }

    #[test]
    fn remove_deallocates_tile_space_for_reuse() -> anyhow::Result<()> {
        let (device, queue) = test_device_and_queue()?;
        let atlas = WgpuAtlas::new(device, queue, wgpu::TextureFormat::Bgra8Unorm);

        let small = Size {
            width: DevicePixels(64),
            height: DevicePixels(64),
        };
        let big = Size {
            width: DevicePixels(700),
            height: DevicePixels(700),
        };

        let make_key = |image_id: usize| {
            AtlasKey::Image(RenderImageParams {
                image_id: ImageId(image_id),
                frame_index: 0,
            })
        };
        let insert = |key: AtlasKey, size: Size<DevicePixels>| {
            let byte_count = (size.width.0 as usize) * (size.height.0 as usize) * 4;
            atlas
                .get_or_insert_with(key, &mut || {
                    Ok(Some((size, Cow::Owned(vec![0u8; byte_count]))))
                })
                .expect("allocation should succeed")
                .expect("callback returns Some")
        };

        let keeper_key = make_key(1);
        let big_key_a = make_key(2);
        let big_key_b = make_key(3);

        let keeper_tile = insert(keeper_key, small);
        let tile_a = insert(big_key_a.clone(), big);
        assert_eq!(keeper_tile.texture_id, tile_a.texture_id);

        atlas.remove(&big_key_a);
        let tile_b = insert(big_key_b, big);
        assert_eq!(tile_b.texture_id, keeper_tile.texture_id);
        Ok(())
    }

    #[test]
    fn reused_texture_id_has_new_generation() -> anyhow::Result<()> {
        let (device, queue) = test_device_and_queue()?;
        let atlas = WgpuAtlas::new(device, queue, wgpu::TextureFormat::Bgra8Unorm);
        let size = Size {
            width: DevicePixels(700),
            height: DevicePixels(700),
        };
        let make_key = |image_id| {
            AtlasKey::Image(RenderImageParams {
                image_id: ImageId(image_id),
                frame_index: 0,
            })
        };
        let insert = |key: AtlasKey| {
            atlas
                .get_or_insert_with(key, &mut || {
                    Ok(Some((
                        size,
                        Cow::Owned(vec![0; size.width.0 as usize * size.height.0 as usize * 4]),
                    )))
                })
                .expect("allocation should succeed")
                .expect("callback returns Some")
        };

        let first_key = make_key(1);
        let first_tile = insert(first_key.clone());
        let first_generation = atlas
            .get_texture_info(first_tile.texture_id)
            .context("first texture should exist")?
            .generation;
        atlas.remove(&first_key);
        assert!(atlas.get_texture_info(first_tile.texture_id).is_none());

        let second_tile = insert(make_key(2));
        let second_generation = atlas
            .get_texture_info(second_tile.texture_id)
            .context("second texture should exist")?
            .generation;

        assert_eq!(second_tile.texture_id, first_tile.texture_id);
        assert_ne!(second_generation, first_generation);
        Ok(())
    }

    /// Tiles of every size, plain and bordered, some removed, sent over several frames: each must
    /// still hold its own texels.
    #[test]
    fn tiles_sent_together_keep_their_texels() -> anyhow::Result<()> {
        let (device, queue) = test_device_and_queue()?;
        let atlas = WgpuAtlas::new(device.clone(), queue.clone(), wgpu::TextureFormat::Bgra8Unorm);
        let mut seed = 7u32;
        let mut next = |n: u32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) % n
        };
        let mut live: Vec<(AtlasKey, AtlasTile, usize, Vec<u8>)> = Vec::new();
        for id in 0..900 {
            let side = if next(12) == 0 { 250 } else { 22 };
            let size = Size { width: DevicePixels(1 + next(side) as i32), height: DevicePixels(1 + next(side) as i32) };
            let bytes: Vec<u8> = (0..size.width.0 * size.height.0 * 4).map(|_| next(256) as u8).collect();
            let key = AtlasKey::Image(RenderImageParams { image_id: ImageId(id), frame_index: 0 });
            let mut build = || Ok(Some((size, Cow::Borrowed(&bytes[..]))));
            let (tile, pad, held) = if next(2) == 0 {
                (atlas.get_or_insert_with(key.clone(), &mut build)?, 0, bytes.clone())
            } else {
                let mut held = Vec::new();
                edge_padded_into(&mut held, &bytes, size, 4);
                (atlas.get_or_insert_padded_with(key.clone(), &mut build)?, 1, held)
            };
            live.push((key, tile.context("no tile")?, pad, held));
            if next(5) == 0 {
                let (key, ..) = live.swap_remove(next(live.len() as u32) as usize);
                atlas.remove(&key);
            }
            if next(60) == 0 {
                queue.submit(atlas.take_uploads());
            }
        }
        queue.submit(atlas.take_uploads());

        let lock = atlas.0.lock();
        let mut pages = std::collections::HashMap::new();
        for (_, tile, pad, held) in &live {
            let texture = &lock.backend.storage.get(tile.texture_id).context("no page")?.texture;
            let page = pages.entry(tile.texture_id.index).or_insert_with(|| read_back(&device, &queue, texture));
            // `bounds` is inside the border.
            let (x, y) = (tile.bounds.origin.x.0 as usize - pad, tile.bounds.origin.y.0 as usize - pad);
            let row = (tile.bounds.size.width.0 as usize + 2 * pad) * 4;
            assert_eq!(row * (tile.bounds.size.height.0 as usize + 2 * pad), held.len());
            for (i, want) in held.chunks_exact(row).enumerate() {
                let at = ((y + i) * texture.width() as usize + x) * 4;
                assert_eq!(&page[at..at + row], want, "{tile:?} row {i}");
            }
        }
        Ok(())
    }

    fn read_back(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> Vec<u8> {
        let row = texture.width() * 4;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (row * texture.height()) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            texture.size(),
        );
        queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
        device.poll(wgpu::PollType::wait_indefinitely()).expect("polled");
        buffer.slice(..).get_mapped_range().expect("mapped").to_vec()
    }

    #[test]
    fn swizzle_upload_data_preserves_bgra_uploads() {
        let input = vec![0x10, 0x20, 0x30, 0x40];
        assert_eq!(
            swizzle_upload_data(&input, wgpu::TextureFormat::Bgra8Unorm),
            input
        );
    }

    #[test]
    fn swizzle_upload_data_converts_bgra_to_rgba() {
        let input = vec![0x10, 0x20, 0x30, 0x40, 0xAA, 0xBB, 0xCC, 0xDD];
        assert_eq!(
            swizzle_upload_data(&input, wgpu::TextureFormat::Rgba8Unorm),
            vec![0x30, 0x20, 0x10, 0x40, 0xCC, 0xBB, 0xAA, 0xDD]
        );
    }
}
