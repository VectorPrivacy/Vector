use anyhow::{Context as _, Result, ensure};
use etagere::BucketedAtlasAllocator;
use gpui::{
    AtlasBackend, AtlasKey, AtlasMoves, AtlasPage, AtlasState, AtlasTextureId, AtlasTextureKind, AtlasTextureList,
    AtlasTile, Bounds, DevicePixels, PlatformAtlas, Point, Size, TileId, padded_size, texel_bytes,
    write_edge_padded,
};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_metal::{
    MTLDevice, MTLOrigin, MTLPixelFormat, MTLRegion, MTLSize, MTLStorageMode, MTLTexture,
    MTLTextureDescriptor, MTLTextureUsage,
};
use parking_lot::Mutex;
use std::{borrow::Cow, collections::HashMap, ptr::NonNull, time::{Duration, Instant}};

/// A page's usual width and height.
const PAGE: i32 = 1024;
/// Packing that frees fewer texels than this (2 MB) isn't worth its copies.
const PACK_SAVES: usize = 512 * 1024;
/// Texels one packing copies at most (8 MB), so it ends well inside a frame; the next one goes on.
const PACK_COPIES: usize = 2 * 1024 * 1024;

pub struct MetalAtlas(Mutex<AtlasState<MetalAtlasTextures>>);

impl MetalAtlas {
    pub(crate) fn new(
        device: Retained<ProtocolObject<dyn MTLDevice>>,
        supports_shared_storage: bool,
    ) -> Self {
        MetalAtlas(Mutex::new(AtlasState::new(MetalAtlasTextures {
            device,
            supports_shared_storage,
            monochrome_textures: AtlasTextureList::default(),
            polychrome_textures: AtlasTextureList::default(),
            scratch: Vec::new(),
            fills: Vec::new(),
            filled: None,
            changed: false,
        })))
    }

    /// Tiles waiting for the GPU to convert their pictures into them, for this draw to encode.
    pub(crate) fn take_fills(&self) -> Vec<YuvFill> {
        let backend = &mut self.0.lock().backend;
        if !backend.fills.is_empty() {
            backend.filled = Some(Instant::now());
        }
        std::mem::take(&mut backend.fills)
    }

    /// Returns the GPU texture backing `id`, or `None` once every tile in it
    /// has been removed. A scene can still reference such a texture when a
    /// cached view replays a paint from before the image was dropped, so
    /// callers must skip those sprites rather than assume the texture exists.
    pub(crate) fn metal_texture(
        &self,
        id: AtlasTextureId,
    ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>> {
        Some(self.0.lock().backend.texture(id)?.metal_texture.clone())
    }
}

struct MetalAtlasTextures {
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    supports_shared_storage: bool,
    monochrome_textures: AtlasTextureList<MetalAtlasTexture>,
    polychrome_textures: AtlasTextureList<MetalAtlasTexture>,
    /// A small tile padded whole, or a large one's border columns.
    scratch: Vec<u8>,
    fills: Vec<YuvFill>,
    /// When the GPU was last handed tiles to write.
    filled: Option<Instant>,
    /// Whether a tile came or went since the last [`Self::pack`].
    changed: bool,
}

/// A padded tile the GPU writes from a decoder's picture.
pub(crate) struct YuvFill {
    pub tile: AtlasTile,
    pub frame: gpui::YuvFrame,
}

impl PlatformAtlas for MetalAtlas {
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
        let mut state = self.0.lock();
        let moves = state.backend.pack();
        if !moves.is_empty() {
            state.follow(&moves);
        }
        moves
    }

    fn pages(&self) -> Vec<AtlasPage> {
        let state = self.0.lock();
        let lists = [&state.backend.monochrome_textures, &state.backend.polychrome_textures];
        lists.into_iter().flat_map(|l| l.textures.iter().flatten()).map(|t| AtlasPage {
            kind: t.id.kind,
            size: t.size(),
            tiles: t.placed.len(),
            used: t.used(),
        }).collect()
    }

    fn get_or_insert_yuv(&self, key: AtlasKey, frame: &gpui::YuvFrame) -> Result<Option<AtlasTile>> {
        let size = Size { width: DevicePixels(frame.width as i32), height: DevicePixels(frame.height as i32) };
        if size.width.0 <= 0 || size.height.0 <= 0 {
            return Ok(None);
        }
        self.0.lock().get_or_insert_tile(key, |backend| {
            let padded = backend.allocate(padded_size(size), AtlasTextureKind::Polychrome)?;
            backend.fills.push(YuvFill { tile: padded, frame: frame.clone() });
            let mut tile = padded;
            tile.bounds.origin.x.0 += 1;
            tile.bounds.origin.y.0 += 1;
            tile.bounds.size = size;
            Ok(Some(tile))
        })
    }
}

impl AtlasBackend for MetalAtlasTextures {
    fn insert(
        &mut self,
        kind: AtlasTextureKind,
        size: Size<DevicePixels>,
        bytes: &[u8],
    ) -> Result<AtlasTile> {
        let upload = AtlasUpload::new(kind, size, bytes)?;
        let tile = self.allocate(size, kind)?;
        let texture = self
            .texture(tile.texture_id)
            .context("looking up allocated atlas texture")?;
        texture.upload(tile.bounds.origin, &upload)?;
        Ok(tile)
    }

    fn insert_padded(
        &mut self,
        kind: AtlasTextureKind,
        size: Size<DevicePixels>,
        bytes: &[u8],
    ) -> Result<AtlasTile> {
        AtlasUpload::new(kind, size, bytes)?;
        let tile = self.allocate(padded_size(size), kind)?;
        let mut scratch = std::mem::take(&mut self.scratch);
        let written = match self.texture(tile.texture_id) {
            Some(texture) => write_edge_padded(bytes, size, texel_bytes(kind), &mut scratch, |at, part, src| {
                let origin = Point {
                    x: tile.bounds.origin.x + at.x,
                    y: tile.bounds.origin.y + at.y,
                };
                texture.upload(origin, &AtlasUpload::new(kind, part, src)?)
            }),
            None => Err(anyhow::anyhow!("looking up allocated atlas texture")),
        };
        self.scratch = scratch;
        written.map(|()| tile)
    }

    fn remove(&mut self, tile: AtlasTile) {
        let id = tile.texture_id;
        // A tile freed before its conversion ran must not be written once handed to another image.
        self.fills.retain(|f| f.tile.texture_id != id || f.tile.tile_id != tile.tile_id);

        let textures = match id.kind {
            AtlasTextureKind::Monochrome => &mut self.monochrome_textures,
            AtlasTextureKind::Polychrome => &mut self.polychrome_textures,
            AtlasTextureKind::Subpixel => unreachable!(),
        };

        let Some(texture_slot) = textures
            .textures
            .iter_mut()
            .find(|texture| texture.as_ref().is_some_and(|v| v.id == id))
        else {
            return;
        };

        if let Some(mut texture) = texture_slot.take() {
            texture.allocator.deallocate(tile.tile_id.into());
            texture.placed.remove(&tile.tile_id.0);
            self.changed = true;
            if texture.is_unreferenced() {
                textures.free_list.push(id.index as usize);
            } else {
                *texture_slot = Some(texture);
            }
        }
    }
}

impl MetalAtlasTextures {
    fn allocate(
        &mut self,
        size: Size<DevicePixels>,
        texture_kind: AtlasTextureKind,
    ) -> Result<AtlasTile> {
        self.changed = true;
        {
            let textures = match texture_kind {
                AtlasTextureKind::Monochrome => &mut self.monochrome_textures,
                AtlasTextureKind::Polychrome => &mut self.polychrome_textures,
                AtlasTextureKind::Subpixel => unreachable!(),
            };

            if let Some(tile) = textures
                .iter_mut()
                .rev()
                .find_map(|texture| texture.allocate(size))
            {
                return Ok(tile);
            }
        }

        let texture = self.push_texture(size, texture_kind)?;
        texture.allocate(size).context("allocating atlas tile")
    }

    fn push_texture(
        &mut self,
        min_size: Size<DevicePixels>,
        kind: AtlasTextureKind,
    ) -> Result<&mut MetalAtlasTexture> {
        // Max texture size on all modern Apple GPUs. Anything bigger than that crashes in validateWithDevice.
        const MAX_ATLAS_SIZE: Size<DevicePixels> = Size {
            width: DevicePixels(16384),
            height: DevicePixels(16384),
        };
        let size = min_size.min(&MAX_ATLAS_SIZE).max(&Size { width: DevicePixels(PAGE), height: DevicePixels(PAGE) });
        self.push_page(size, kind)
    }

    /// A new, empty page of exactly `size`.
    fn push_page(&mut self, size: Size<DevicePixels>, kind: AtlasTextureKind) -> Result<&mut MetalAtlasTexture> {
        let texture_descriptor = MTLTextureDescriptor::new();
        // SAFETY: Both dimensions are clamped to the existing 16384 limit and at least one shelf tall.
        unsafe {
            texture_descriptor.setWidth(size.width.0 as usize);
            texture_descriptor.setHeight(size.height.0 as usize);
        }
        let pixel_format;
        let usage;
        match kind {
            AtlasTextureKind::Monochrome => {
                pixel_format = MTLPixelFormat::A8Unorm;
                usage = MTLTextureUsage::ShaderRead;
            }
            AtlasTextureKind::Polychrome => {
                pixel_format = MTLPixelFormat::BGRA8Unorm;
                // Render target too: decoded video converts straight into its tiles.
                usage = MTLTextureUsage::ShaderRead | MTLTextureUsage::RenderTarget;
            }
            AtlasTextureKind::Subpixel => unreachable!(),
        }
        texture_descriptor.setPixelFormat(pixel_format);
        texture_descriptor.setUsage(usage);
        // Shared memory mode can be used only on Apple GPU families
        // https://developer.apple.com/documentation/metal/mtlresourceoptions/storagemodeshared
        texture_descriptor.setStorageMode(if self.supports_shared_storage {
            MTLStorageMode::Shared
        } else {
            MTLStorageMode::Managed
        });
        let metal_texture = self
            .device
            .newTextureWithDescriptor(&texture_descriptor)
            .context("allocating atlas texture")?;
        crate::metal_renderer::gpu_bytes::add(&crate::metal_renderer::gpu_bytes::ATLAS, texture_bytes(&metal_texture));

        let texture_list = match kind {
            AtlasTextureKind::Monochrome => &mut self.monochrome_textures,
            AtlasTextureKind::Polychrome => &mut self.polychrome_textures,
            AtlasTextureKind::Subpixel => unreachable!(),
        };

        let index = texture_list.free_list.pop().unwrap_or_else(|| {
            let index = texture_list.textures.len();
            texture_list.textures.push(None);
            index
        });

        let atlas_texture = MetalAtlasTexture {
            id: AtlasTextureId {
                index: index as u32,
                kind,
            },
            allocator: etagere::BucketedAtlasAllocator::new(size_to_etagere(size)),
            metal_texture,
            placed: HashMap::new(),
        };

        Ok(texture_list.textures[index].insert(atlas_texture))
    }

    /// Moves the tiles of picture pages with room to spare onto as few pages as hold them, big
    /// tiles onto pages of their own size and the last one cut to what it needs, and lets the emptied pages go. The pixels are copied as they
    /// are. Does nothing unless it frees [`PACK_SAVES`] texels or more.
    fn pack(&mut self) -> AtlasMoves {
        let mut moves = AtlasMoves::default();
        // Tiles the GPU may still be writing can't be read yet.
        let filling = !self.fills.is_empty() || self.filled.is_some_and(|t| t.elapsed() < Duration::from_secs(1));
        if !self.supports_shared_storage || filling || !std::mem::take(&mut self.changed) {
            return moves;
        }
        let page = etagere::Size::new(PAGE, PAGE);
        let mut sources: Vec<(usize, usize, &MetalAtlasTexture)> = self.polychrome_textures.textures.iter().flatten()
            .map(|t| (t.used(), t.size().width.0 as usize * t.size().height.0 as usize, t))
            .filter(|(used, texels, t)| {
                used * 20 < texels * 17 && t.placed.values().all(|b| b.size.width.0 <= PAGE && b.size.height.0 <= PAGE)
            })
            .collect();
        sources.sort_by_key(|(used, texels, t)| (used * 1000 / texels, t.id.index));
        let mut tiles = Vec::new();
        let mut sparse = Vec::new();
        let (mut held, mut copied) = (0, 0);
        for (used, texels, texture) in sources {
            if copied > 0 && copied + used > PACK_COPIES {
                self.changed = true;
                break;
            }
            copied += used;
            held += texels;
            sparse.push(texture.id);
            tiles.extend(texture.placed.iter().map(|(&tile, &at)| (texture.id, TileId(tile), at)));
        }
        // Tall ones first, so a shelf wastes little; the rest of the order only keeps runs alike.
        tiles.sort_by_key(|(id, tile, at)| (-at.size.height.0, -at.size.width.0, id.index, tile.0));
        let mut pages: Vec<(BucketedAtlasAllocator, Vec<usize>)> = Vec::new();
        let mut alone = Vec::new();
        for (ix, (.., at)) in tiles.iter().enumerate() {
            let size = size_to_etagere(at.size);
            // A big tile leaves room few others fit: a page of exactly its size wastes none.
            if size.width * size.height * 4 >= PAGE * PAGE {
                alone.push(ix);
                continue;
            }
            let fits = pages.iter_mut().any(|(page, on)| {
                let fits = page.allocate(size).is_some();
                if fits {
                    on.push(ix);
                }
                fits
            });
            if !fits {
                let mut page = BucketedAtlasAllocator::new(page);
                if page.allocate(size).is_none() {
                    return moves;
                }
                pages.push((page, vec![ix]));
            }
        }
        // A page holding little goes on a shorter one.
        let shared = pages.into_iter().map(|(_, on)| {
            let height = [PAGE / 4, PAGE / 2].into_iter().find(|&height| {
                let mut page = BucketedAtlasAllocator::new(etagere::Size::new(PAGE, height));
                on.iter().all(|&ix| page.allocate(size_to_etagere(tiles[ix].2.size)).is_some())
            }).unwrap_or(PAGE);
            (Size { width: DevicePixels(PAGE), height: DevicePixels(height) }, on)
        });
        let pages: Vec<(Size<DevicePixels>, Vec<usize>)> =
            alone.into_iter().map(|ix| (tiles[ix].2.size, vec![ix])).chain(shared).collect();
        let needs: usize = pages.iter().map(|(s, _)| s.width.0 as usize * s.height.0 as usize).sum();
        if held < needs + PACK_SAVES {
            return moves;
        }
        let mut made = Vec::new();
        let mut bytes = Vec::new();
        for (size, on) in pages {
            let Ok(new) = self.push_page(size, AtlasTextureKind::Polychrome).map(|t| t.id) else {
                return self.unmake(made);
            };
            made.push(new);
            for ix in on {
                let (old, tile, at) = tiles[ix];
                let Some(from) = self.texture(old).map(|t| t.metal_texture.clone()) else { return self.unmake(made) };
                let Some(to) = self.polychrome_textures.textures[new.index as usize].as_mut() else { return self.unmake(made) };
                let Some(placed) = to.allocate(at.size) else { return self.unmake(made) };
                read_region(&from, at, &mut bytes);
                let copied = AtlasUpload::new(AtlasTextureKind::Polychrome, at.size, &bytes)
                    .and_then(|upload| to.upload(placed.bounds.origin, &upload));
                if copied.is_err() {
                    return self.unmake(made);
                }
                moves.record((old, tile, at.origin), (new, placed.tile_id, placed.bounds.origin));
            }
        }
        for id in sparse {
            self.polychrome_textures.textures[id.index as usize] = None;
            self.polychrome_textures.free_list.push(id.index as usize);
        }
        moves
    }

    /// Lets go of the pages a [`Self::pack`] that failed halfway made: no tile moved.
    fn unmake(&mut self, made: Vec<AtlasTextureId>) -> AtlasMoves {
        for id in made {
            self.polychrome_textures.textures[id.index as usize] = None;
            self.polychrome_textures.free_list.push(id.index as usize);
        }
        AtlasMoves::default()
    }

    fn texture(&self, id: AtlasTextureId) -> Option<&MetalAtlasTexture> {
        let textures = match id.kind {
            AtlasTextureKind::Monochrome => &self.monochrome_textures,
            AtlasTextureKind::Polychrome => &self.polychrome_textures,
            AtlasTextureKind::Subpixel => unreachable!(),
        };
        textures.textures.get(id.index as usize)?.as_ref()
    }
}

struct MetalAtlasTexture {
    id: AtlasTextureId,
    allocator: BucketedAtlasAllocator,
    metal_texture: Retained<ProtocolObject<dyn MTLTexture>>,
    /// Where each live tile sits, borders included, by tile id.
    placed: HashMap<u32, Bounds<DevicePixels>>,
}

impl Drop for MetalAtlasTexture {
    fn drop(&mut self) {
        crate::metal_renderer::gpu_bytes::sub(&crate::metal_renderer::gpu_bytes::ATLAS, texture_bytes(&self.metal_texture));
    }
}

fn texture_bytes(t: &ProtocolObject<dyn MTLTexture>) -> usize {
    let texel = if t.pixelFormat() == MTLPixelFormat::A8Unorm { 1 } else { 4 };
    t.width() * t.height() * texel
}

impl MetalAtlasTexture {
    fn allocate(&mut self, size: Size<DevicePixels>) -> Option<AtlasTile> {
        let allocation = self.allocator.allocate(size_to_etagere(size))?;
        let tile = AtlasTile {
            texture_id: self.id,
            tile_id: allocation.id.into(),
            bounds: Bounds {
                origin: point_from_etagere(allocation.rectangle.min),
                size,
            },
            padding: 0,
        };
        self.placed.insert(tile.tile_id.0, tile.bounds);
        Some(tile)
    }

    fn upload(&self, origin: Point<DevicePixels>, upload: &AtlasUpload<'_>) -> Result<()> {
        ensure!(
            self.id.kind == upload.kind,
            "atlas upload kind does not match texture"
        );
        ensure!(
            origin.x.0 >= 0
                && origin.y.0 >= 0
                && (origin.x.0 as usize)
                    .checked_add(upload.size.width.0 as usize)
                    .is_some_and(|end| end <= self.metal_texture.width())
                && (origin.y.0 as usize)
                    .checked_add(upload.size.height.0 as usize)
                    .is_some_and(|end| end <= self.metal_texture.height()),
            "atlas upload is outside texture bounds"
        );
        let region = MTLRegion {
            origin: MTLOrigin {
                x: origin.x.0 as usize,
                y: origin.y.0 as usize,
                z: 0,
            },
            size: MTLSize {
                width: upload.size.width.0 as usize,
                height: upload.size.height.0 as usize,
                depth: 1,
            },
        };
        // SAFETY: Validated bytes cover every row of the checked region in this CPU-accessible texture.
        // The borrowed bytes remain live for the copy; GPU ordering is a separate caller requirement.
        unsafe {
            self.metal_texture
                .replaceRegion_mipmapLevel_withBytes_bytesPerRow(
                    region,
                    0,
                    NonNull::from(upload.bytes).cast(),
                    upload.bytes_per_row,
                );
        }
        Ok(())
    }

    fn is_unreferenced(&self) -> bool {
        self.placed.is_empty()
    }

    fn size(&self) -> Size<DevicePixels> {
        Size {
            width: DevicePixels(self.metal_texture.width() as i32),
            height: DevicePixels(self.metal_texture.height() as i32),
        }
    }

    /// Texels its live tiles cover.
    fn used(&self) -> usize {
        self.placed.values().map(|b| b.size.width.0 as usize * b.size.height.0 as usize).sum()
    }
}

struct AtlasUpload<'a> {
    kind: AtlasTextureKind,
    size: Size<DevicePixels>,
    bytes: &'a [u8],
    bytes_per_row: usize,
}

impl<'a> AtlasUpload<'a> {
    fn new(kind: AtlasTextureKind, size: Size<DevicePixels>, bytes: &'a [u8]) -> Result<Self> {
        ensure!(
            size.width.0 > 0 && size.height.0 > 0,
            "atlas dimensions must be positive"
        );
        let bytes_per_pixel = match kind {
            AtlasTextureKind::Monochrome => 1,
            AtlasTextureKind::Polychrome => 4,
            AtlasTextureKind::Subpixel => unreachable!(),
        };
        let bytes_per_row = (size.width.0 as usize)
            .checked_mul(bytes_per_pixel)
            .context("calculating atlas row byte count")?;
        let byte_count = bytes_per_row
            .checked_mul(size.height.0 as usize)
            .context("calculating atlas byte count")?;
        ensure!(
            bytes.len() >= byte_count,
            "atlas upload byte length is {}, expected at least {byte_count}",
            bytes.len()
        );
        Ok(Self {
            kind,
            size,
            bytes,
            bytes_per_row,
        })
    }
}

/// The pixels of `at` in `texture`, which the GPU must not be writing.
fn read_region(texture: &ProtocolObject<dyn MTLTexture>, at: Bounds<DevicePixels>, out: &mut Vec<u8>) {
    let (w, h) = (at.size.width.0 as usize, at.size.height.0 as usize);
    out.clear();
    out.resize(w * h * 4, 0);
    let region = MTLRegion {
        origin: MTLOrigin { x: at.origin.x.0 as usize, y: at.origin.y.0 as usize, z: 0 },
        size: MTLSize { width: w, height: h, depth: 1 },
    };
    // SAFETY: the region is a tile the page's allocator placed inside it, the texture is BGRA in
    // shared storage, and `out` holds `h` rows of `w` texels.
    unsafe {
        texture.getBytes_bytesPerRow_fromRegion_mipmapLevel(NonNull::from(&mut out[..]).cast(), w * 4, region, 0);
    }
}

fn size_to_etagere(size: Size<DevicePixels>) -> etagere::Size {
    etagere::Size::new(size.width.into(), size.height.into())
}

fn point_from_etagere(value: etagere::Point) -> Point<DevicePixels> {
    Point {
        x: DevicePixels::from(value.x),
        y: DevicePixels::from(value.y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{PlatformAtlas, point, size};
    use objc2_metal::{MTLCreateSystemDefaultDevice, MTLGPUFamily};
    use std::borrow::Cow;

    #[test]
    fn test_remove_clears_stale_keys_from_tiles_by_key() {
        let Some(atlas) = create_atlas() else {
            return;
        };

        let small = Size {
            width: DevicePixels(64),
            height: DevicePixels(64),
        };

        let key_a = make_image_key(1, 0);
        let key_b = make_image_key(2, 0);
        let key_c = make_image_key(3, 0);

        let tile_a = insert_tile(&atlas, key_a.clone(), small);
        let tile_b = insert_tile(&atlas, key_b.clone(), small);
        let tile_c = insert_tile(&atlas, key_c.clone(), small);

        assert_eq!(tile_a.texture_id, tile_b.texture_id);
        assert_eq!(tile_b.texture_id, tile_c.texture_id);

        // Remove A: texture still has B and C, so it stays.
        // The key for A must be removed from tiles_by_key.
        atlas.remove(&key_a);

        // Remove B: texture still has C.
        atlas.remove(&key_b);

        // Remove C: texture becomes unreferenced and is deleted.
        atlas.remove(&key_c);

        // Re-inserting A must allocate a fresh tile on a new texture,
        // NOT return a stale tile referencing the deleted texture.
        let tile_a2 = insert_tile(&atlas, key_a, small);
        assert_eq!(tile_a2.texture_id, tile_a.texture_id);

        // The texture must actually exist — this would panic before the fix.
        assert!(atlas.metal_texture(tile_a2.texture_id).is_some());
    }

    #[test]
    fn test_metal_texture_is_none_after_last_tile_removed() {
        let Some(atlas) = create_atlas() else {
            return;
        };

        let key = make_image_key(1, 0);
        let tile = insert_tile(
            &atlas,
            key.clone(),
            Size {
                width: DevicePixels(64),
                height: DevicePixels(64),
            },
        );
        assert!(atlas.metal_texture(tile.texture_id).is_some());

        // A scene built before the removal may still carry `tile`; looking its
        // texture up must report the gap instead of panicking.
        atlas.remove(&key);
        assert!(atlas.metal_texture(tile.texture_id).is_none());
    }

    #[test]
    fn test_remove_deallocates_tile_space_for_reuse() {
        let Some(atlas) = create_atlas() else {
            return;
        };

        let small = Size {
            width: DevicePixels(64),
            height: DevicePixels(64),
        };
        let big = Size {
            width: DevicePixels(700),
            height: DevicePixels(700),
        };

        let keeper_key = make_image_key(1, 0);
        let big_key_a = make_image_key(2, 0);
        let big_key_b = make_image_key(3, 0);

        let keeper_tile = insert_tile(&atlas, keeper_key, small);
        let tile_a = insert_tile(&atlas, big_key_a.clone(), big);
        assert_eq!(keeper_tile.texture_id, tile_a.texture_id);

        atlas.remove(&big_key_a);
        let tile_b = insert_tile(&atlas, big_key_b, big);
        assert_eq!(tile_b.texture_id, keeper_tile.texture_id);
    }

    fn pixels(atlas: &MetalAtlas, tile: AtlasTile) -> Vec<u8> {
        let mut out = Vec::new();
        // The border too: what a linear sampler reads at the tile's edge.
        let mut at = tile.bounds;
        at.origin.x.0 -= 1;
        at.origin.y.0 -= 1;
        at.size = padded_size(at.size);
        read_region(&atlas.metal_texture(tile.texture_id).expect("page"), at, &mut out);
        out
    }

    #[test]
    fn packing_moves_every_pixel_and_frees_the_sparse_pages() {
        let Some(atlas) = create_atlas() else { return };
        let side = |i: usize| 60 + (i * 37 % 90) as i32;
        let key = |i: usize| make_image_key(i, 0);
        let mut tiles = Vec::new();
        for i in 0..600 {
            let size = Size { width: DevicePixels(side(i)), height: DevicePixels(side(i * 3 + 1)) };
            let n = size.width.0 as usize * size.height.0 as usize * 4;
            let bytes: Vec<u8> = (0..n).map(|b| (b * 31 + i * 7 + b / 251) as u8).collect();
            let tile = atlas.get_or_insert_padded_with(key(i), &mut || Ok(Some((size, Cow::Borrowed(&bytes[..]))))).unwrap().unwrap();
            tiles.push(tile);
        }
        let before = atlas.pages();
        assert!(before.len() >= 5, "{before:?}");
        for i in (0..600).filter(|i| i % 20 != 0) {
            atlas.remove(&key(i));
        }
        let kept: Vec<(usize, Vec<u8>)> = (0..600).step_by(20).map(|i| (i, pixels(&atlas, tiles[i]))).collect();
        assert_eq!(atlas.pages().len(), before.len(), "a few tiles hold every page");
        let moves = atlas.pack();
        assert!(!moves.is_empty());
        let after = atlas.pages();
        assert_eq!(after.len(), 1, "{after:?}");
        assert!(after[0].size.height.0 < PAGE, "{after:?}");
        assert_eq!(after[0].tiles, kept.len());
        for (i, was) in kept {
            let now = atlas.get_or_insert_with(key(i), &mut || panic!("still held")).unwrap().unwrap();
            let mut held = tiles[i];
            moves.follow(&mut held);
            assert_eq!(held, now, "a scene's tile follows its key");
            // A picture cut to what shows keeps its offset into the tile.
            let mut cut = tiles[i];
            cut.bounds.origin.x.0 += 5;
            moves.follow(&mut cut);
            assert_eq!(cut.bounds.origin.x.0, now.bounds.origin.x.0 + 5);
            assert!(pixels(&atlas, now) == was, "tile {i} changed");
        }
        assert!(atlas.pack().is_empty(), "nothing changed since");
        // Removing and adding still work on the packed page.
        for i in (0..600).step_by(20) {
            atlas.remove(&key(i));
        }
        assert!(atlas.pages().is_empty());
    }

    #[test]
    fn a_big_tile_gets_a_page_of_its_own_size() {
        let Some(atlas) = create_atlas() else { return };
        let size = Size { width: DevicePixels(701), height: DevicePixels(703) };
        let bytes: Vec<u8> = (0..701 * 703 * 4).map(|b| (b * 13 + b / 701) as u8).collect();
        let tiles: Vec<AtlasTile> = (0..3).map(|i| {
            atlas.get_or_insert_padded_with(make_image_key(i, 0), &mut || Ok(Some((size, Cow::Borrowed(&bytes[..]))))).unwrap().unwrap()
        }).collect();
        let was = pixels(&atlas, tiles[0]);
        let moves = atlas.pack();
        assert!(atlas.pages().iter().all(|p| p.size == padded_size(size) && p.tiles == 1), "{:?}", atlas.pages());
        for mut tile in tiles {
            moves.follow(&mut tile);
            assert!(pixels(&atlas, tile) == was);
        }
        atlas.remove(&make_image_key(1, 0));
        assert_eq!(atlas.pages().len(), 2, "its page goes with it");
    }

    #[test]
    fn full_pages_stay_where_they_are() {
        let Some(atlas) = create_atlas() else { return };
        let big = Size { width: DevicePixels(1000), height: DevicePixels(1000) };
        let tile = insert_tile(&atlas, make_image_key(1, 0), big);
        insert_tile(&atlas, make_image_key(2, 0), big);
        // Larger than a page, so on one of its own.
        insert_tile(&atlas, make_image_key(3, 0), Size { width: DevicePixels(2000), height: DevicePixels(40) });
        assert!(atlas.pack().is_empty());
        assert!(atlas.metal_texture(tile.texture_id).is_some());
    }

    #[test]
    fn test_remove_nonexistent_key_is_noop() {
        let Some(atlas) = create_atlas() else {
            return;
        };
        let key = make_image_key(999, 0);
        atlas.remove(&key);
    }

    #[test]
    fn test_invalid_upload_does_not_allocate() {
        let Some(atlas) = create_atlas() else {
            return;
        };
        let mut state = atlas.0.lock();
        for (kind, short_bytes, short_error) in [
            (
                AtlasTextureKind::Monochrome,
                &[][..],
                "atlas upload byte length is 0, expected at least 1",
            ),
            (
                AtlasTextureKind::Polychrome,
                &[0][..],
                "atlas upload byte length is 1, expected at least 4",
            ),
        ] {
            for (width, height, bytes, expected_error) in [
                (1, 1, short_bytes, short_error),
                (0, 1, &[][..], "atlas dimensions must be positive"),
                (1, 0, &[][..], "atlas dimensions must be positive"),
                (i32::MIN, 1, &[][..], "atlas dimensions must be positive"),
                (1, i32::MIN, &[][..], "atlas dimensions must be positive"),
            ] {
                assert_eq!(
                    state
                        .backend
                        .insert(kind, size(DevicePixels(width), DevicePixels(height)), bytes)
                        .err()
                        .map(|error| error.to_string()),
                    Some(expected_error.to_owned())
                );
                for textures in [
                    &state.backend.monochrome_textures,
                    &state.backend.polychrome_textures,
                ] {
                    assert_eq!((textures.textures.len(), textures.free_list.len()), (0, 0));
                }
            }
        }
    }

    #[test]
    fn test_texture_upload_preserves_pixel_layout() -> Result<()> {
        let Some(atlas) = create_atlas() else {
            return Ok(());
        };
        let mut state = atlas.0.lock();
        for (kind, bytes_per_pixel) in [
            (AtlasTextureKind::Monochrome, 1),
            (AtlasTextureKind::Polychrome, 4),
        ] {
            let texture = state
                .backend
                .push_texture(size(DevicePixels(8), DevicePixels(8)), kind)?;
            texture.upload(
                Point::default(),
                &AtlasUpload::new(
                    kind,
                    size(DevicePixels(8), DevicePixels(8)),
                    &vec![0; 8 * 8 * bytes_per_pixel],
                )?,
            )?;
            let pixels = (1..=3 * 2 * bytes_per_pixel)
                .map(|value| value as u8)
                .collect::<Vec<_>>();
            texture.upload(
                point(DevicePixels(2), DevicePixels(3)),
                &AtlasUpload::new(kind, size(DevicePixels(3), DevicePixels(2)), &pixels)?,
            )?;
            let mut actual = vec![0; 8 * 8 * bytes_per_pixel];
            unsafe {
                texture
                    .metal_texture
                    .getBytes_bytesPerRow_fromRegion_mipmapLevel(
                        NonNull::from(actual.as_mut_slice()).cast(),
                        8 * bytes_per_pixel,
                        MTLRegion {
                            origin: MTLOrigin { x: 0, y: 0, z: 0 },
                            size: MTLSize {
                                width: 8,
                                height: 8,
                                depth: 1,
                            },
                        },
                        0,
                    );
            }
            let mut expected = vec![0; actual.len()];
            for row in 0..2 {
                let start = ((row + 3) * 8 + 2) * bytes_per_pixel;
                let source = row * 3 * bytes_per_pixel;
                expected[start..start + 3 * bytes_per_pixel]
                    .copy_from_slice(&pixels[source..source + 3 * bytes_per_pixel]);
            }
            assert_eq!(actual, expected);
        }
        Ok(())
    }

    fn create_atlas() -> Option<MetalAtlas> {
        let device = MTLCreateSystemDefaultDevice()?;
        let supports_shared_storage =
            cfg!(target_os = "ios") || device.supportsFamily(MTLGPUFamily::Apple1);
        Some(MetalAtlas::new(device, supports_shared_storage))
    }

    fn make_image_key(image_id: usize, frame_index: usize) -> AtlasKey {
        AtlasKey::Image(gpui::RenderImageParams {
            image_id: gpui::ImageId(image_id),
            frame_index,
        })
    }

    fn insert_tile(atlas: &MetalAtlas, key: AtlasKey, size: Size<DevicePixels>) -> AtlasTile {
        atlas
            .get_or_insert_with(key, &mut || {
                let byte_count = (size.width.0 as usize) * (size.height.0 as usize) * 4;
                Ok(Some((size, Cow::Owned(vec![0u8; byte_count]))))
            })
            .expect("inserting atlas tile")
            .expect("retrieving inserted atlas tile")
    }
}
