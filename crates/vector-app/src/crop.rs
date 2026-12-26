//! Crop and re-encode in the source's own format, a moving picture kept moving: the
//! desktop client's emoji-pack crop, so avatars and emojis come out byte for byte alike.

use std::io::Cursor;

use image::ImageEncoder;

/// Downscale floor when shrinking an oversized crop to fit a byte cap.
const MIN_EMOJI_DIM: u32 = 48;
/// Static emojis upload at most this wide (`UploadImageKind::Emoji`).
const MAX_UPLOAD_DIM: u32 = 256;

pub(crate) fn decode_webp_frames(bytes: &[u8]) -> Result<Vec<(image::RgbaImage, u32)>, String> {
    // Animated WebPs go through libwebp, which composites disposal and blending;
    // `image-webp` 0.2.x leaves transparent regions holding the prior frame.
    if let Ok(anim) = crate::shared::animated_webp::Decoder::new(bytes) {
        if anim.frame_count() > 1 {
            if let Ok(frames) = anim
                .map(|f| f.map(|(rgba, ms)| (rgba, crate::media::browser_delay(ms))))
                .collect()
            {
                return Ok(frames);
            }
        }
    }

    // Still WebP (or an animation libwebp could not finish, as its first frame): image-webp.
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::WebP);
    reader.limits(vector_core::crypto::bounded_image_limits());
    let img = reader
        .decode()
        .map_err(|e| format!("webp still: {}", e))? // i18n-exempt: decoder diagnostic
        .into_rgba8();
    Ok(vec![(img, 100)])
}

pub struct EmojiCropInput {
    pub bytes: Vec<u8>,
    pub mime: String,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

pub(crate) fn crop_image(
    bytes: Vec<u8>,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
) -> Result<Vec<u8>, String> {
    if w == 0 || h == 0 {
        return Err("crop must be non-empty".to_string()); // i18n-exempt: decoder diagnostic
    }
    let mime = vector_core::crypto::mime_from_magic_bytes(&bytes).to_string();
    crop_and_reencode_blocking(
        EmojiCropInput {
            bytes,
            mime,
            x,
            y,
            w,
            h,
        },
        None,
    )
}

/// A crop drawn for an emoji or pack logo: shrunk until it fits the upload cap.
pub(crate) fn crop_emoji(
    bytes: Vec<u8>,
    crop: vector_core::image_crop::CropRect,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    let dims = vector_core::image_crop::upright_dims(&bytes).ok_or_else(|| crate::t::crop_unreadable().to_string())?;
    let (x, y, w, h) = vector_core::image_crop::map_crop(crop, dims);
    let side = w.min(h);
    if side == 0 {
        return Err("crop must be non-empty".to_string()); // i18n-exempt: decoder diagnostic
    }
    let mime = vector_core::crypto::mime_from_magic_bytes(&bytes).to_string();
    crop_and_reencode_blocking(
        EmojiCropInput {
            bytes,
            mime,
            x,
            y,
            w: side,
            h: side,
        },
        Some(max_bytes),
    )
}

/// A crop drawn on whatever copy the page showed (maybe a scaled preview), made on the image itself.
pub(crate) fn crop_drawn(
    bytes: Vec<u8>,
    crop: vector_core::image_crop::CropRect,
) -> Result<Vec<u8>, String> {
    let dims = vector_core::image_crop::upright_dims(&bytes).ok_or_else(|| crate::t::crop_unreadable().to_string())?;
    let (x, y, w, h) = vector_core::image_crop::map_crop(crop, dims);
    crop_image(bytes, x, y, w, h)
}

/// `max_bytes`: shrink until the output fits, or `None` to keep the native size.
fn crop_and_reencode_blocking(
    input: EmojiCropInput,
    max_bytes: Option<usize>,
) -> Result<Vec<u8>, String> {
    let EmojiCropInput {
        bytes,
        mime,
        x,
        y,
        w,
        h,
    } = input;
    let mime = mime.to_lowercase();

    let format = if mime.contains("jpeg") || mime.contains("jpg") {
        "jpeg"
    } else if mime.contains("png") {
        if is_apng(&bytes) {
            return crop_apng(&bytes, x, y, w, h, max_bytes);
        }
        "png"
    } else if mime.contains("gif") {
        "gif"
    } else if mime.contains("webp") {
        // Animated WebP routes to the animated round-trip; libwebp's frame count, so a
        // one-frame ANIM counts as a still.
        if crate::shared::animated_webp::Decoder::new(&bytes).is_ok_and(|d| d.frame_count() > 1) {
            return crop_animated_webp(&bytes, x, y, w, h, max_bytes);
        }
        "webp"
    } else {
        return Err(format!("unsupported mime: {}", mime)); // i18n-exempt: decoder diagnostic
    };

    if format == "gif" {
        return crop_gif(&bytes, x, y, w, h, max_bytes);
    }

    let mut reader = image::ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|e| format!("sniff: {}", e))?; // i18n-exempt: decoder diagnostic
    reader.limits(vector_core::crypto::bounded_image_limits());
    // Upright, as the cropper showed it: a webview applies EXIF orientation, so the
    // rectangle is in rotated pixels.
    let mut decoder = reader
        .into_decoder()
        .map_err(|e| format!("decode: {}", e))?; // i18n-exempt: decoder diagnostic
    let orientation = image::ImageDecoder::orientation(&mut decoder).ok();
    let mut dynimg =
        image::DynamicImage::from_decoder(decoder).map_err(|e| format!("decode: {}", e))?; // i18n-exempt: decoder diagnostic
    if let Some(o) = orientation {
        dynimg.apply_orientation(o);
    }
    let (sw, sh) = (dynimg.width(), dynimg.height());
    validate_crop_bounds(x, y, w, h, sw, sh)?;
    let mut cropped = dynimg.crop_imm(x, y, w, h).to_rgba8();
    // An emoji uploads at most MAX_UPLOAD_DIM wide: sized once here, the budget is met in one encode.
    if max_bytes.is_some() && w > MAX_UPLOAD_DIM {
        cropped = image::imageops::resize(
            &cropped,
            MAX_UPLOAD_DIM,
            MAX_UPLOAD_DIM,
            image::imageops::FilterType::Lanczos3,
        );
    }
    encode_within_budget(&[(cropped, 0u32)], max_bytes, |scaled| {
        encode_static(&scaled[0].0, format)
    })
}

/// Encode `frames` via `encode`, shrinking them (aspect kept) until the output
/// fits `max_bytes` (or the `MIN_EMOJI_DIM` floor on the width). The common path
/// encodes once at native size; only an oversized result (e.g. a GIF the
/// re-encoder inflated past the cap) triggers downscaling. Emojis render tiny,
/// so shrinking is imperceptible and is the only way such an emote can publish
/// at all instead of being rejected.
pub(crate) fn encode_within_budget<F>(
    frames: &[(image::RgbaImage, u32)],
    max_bytes: Option<usize>,
    encode: F,
) -> Result<Vec<u8>, String>
where
    F: Fn(&[(image::RgbaImage, u32)]) -> Result<Vec<u8>, String>,
{
    let out = encode(frames)?;
    let (src_w, src_h) = frames
        .first()
        .map(|(img, _)| img.dimensions())
        .unwrap_or((0, 0));
    // No budget, fits, or already at/below the floor (shrinking a tiny input
    // would only upscale it) — take the native encode.
    let Some(max_bytes) = max_bytes else {
        return Ok(out);
    };
    if out.len() <= max_bytes || src_w <= MIN_EMOJI_DIM {
        return Ok(out);
    }
    let (mut w, mut len) = (src_w, out.len());
    loop {
        // Bytes follow area: aim just under the cap, at least 3% smaller each pass.
        let aim = (w as f64 * (max_bytes as f64 / len as f64).sqrt() * 0.97) as u32;
        w = aim.min(w * 97 / 100).max(MIN_EMOJI_DIM);
        let h = ((w as u64 * src_h as u64) / src_w as u64).max(1) as u32;
        let scaled: Vec<(image::RgbaImage, u32)> = frames
            .iter()
            .map(|(img, d)| {
                (
                    image::imageops::resize(img, w, h, image::imageops::FilterType::Lanczos3),
                    *d,
                )
            })
            .collect();
        let out = encode(&scaled)?;
        if out.len() <= max_bytes || w <= MIN_EMOJI_DIM {
            return Ok(out);
        }
        len = out.len();
    }
}

fn crop_animated_webp(
    bytes: &[u8],
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    max_bytes: Option<usize>,
) -> Result<Vec<u8>, String> {
    // Reuse the existing libwebp-based decoder — it already returns
    // fully-composed RGBA frames with per-frame deltas (the spec's
    // disposal + blend logic is handled inside libwebp).
    let frames = decode_webp_frames(bytes)?;
    if frames.is_empty() {
        return Err("webp: no frames".to_string()); // i18n-exempt: decoder diagnostic
    }
    let (fw, fh) = (frames[0].0.width(), frames[0].0.height());
    validate_crop_bounds(x, y, w, h, fw, fh)?;

    let cropped: Vec<(image::RgbaImage, u32)> = frames
        .into_iter()
        .map(|(rgba, duration)| {
            (
                image::imageops::crop_imm(&rgba, x, y, w, h).to_image(),
                duration,
            )
        })
        .collect();

    encode_within_budget(&cropped, max_bytes, |scaled| {
        let (fw, fh) = scaled[0].0.dimensions();
        let mut encoder = crate::shared::animated_webp::Encoder::lossy(fw, fh, 80.0)?;
        for (img, duration) in scaled.iter() {
            encoder.add(img.as_raw(), *duration)?;
        }
        encoder.finish()
    })
}

fn crop_gif(
    bytes: &[u8],
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    max_bytes: Option<usize>,
) -> Result<Vec<u8>, String> {
    if let Some(out) = vector_core::image_crop::crop_gif(bytes, x, y, w, h) {
        if max_bytes.is_none_or(|max| out.len() <= max) {
            return Ok(out);
        }
    }
    let cropped = composited_crop(bytes, x, y, w, h)?;
    encode_within_budget(&cropped, max_bytes, encode_gif)
}

/// The frames whole on the canvas, each cut to the rectangle, at the delays a browser plays.
fn composited_crop(bytes: &[u8], x: u32, y: u32, w: u32, h: u32) -> Result<Vec<(image::RgbaImage, u32)>, String> {
    let mut frames = Vec::new();
    let mut bounds = Ok(());
    crate::media::each_frame(bytes, |rgba, ms| {
        if frames.is_empty() {
            bounds = validate_crop_bounds(x, y, w, h, rgba.width(), rgba.height());
        }
        if bounds.is_ok() {
            frames.push((image::imageops::crop_imm(rgba, x, y, w, h).to_image(), ms));
        }
    })
    .ok_or("animation: no frames")?; // i18n-exempt: decoder diagnostic
    bounds?;
    Ok(frames)
}

/// One shared palette, each frame stored as what changed since the one before; a frame is
/// stored whole, and the one before it cleared, when it turns a shown pixel transparent.
pub(crate) fn encode_gif(frames: &[(image::RgbaImage, u32)]) -> Result<Vec<u8>, String> {
    let (w, h) = frames[0].0.dimensions();
    let (w16, h16) = (u16::try_from(w).map_err(|_| "gif: too wide")?, u16::try_from(h).map_err(|_| "gif: too tall")?); // i18n-exempt: decoder diagnostic
    // GIF transparency is on or off.
    let binary: Vec<image::RgbaImage> = frames
        .iter()
        .map(|(f, _)| {
            let mut f = f.clone();
            f.pixels_mut().for_each(|p| p[3] = if p[3] < 128 { 0 } else { 255 });
            f
        })
        .collect();
    let (palette, idx, clear) = index_frames(binary.iter());
    let n = idx.len();
    // clears[i]: frame i + 1 (the first again, after the last) hides a pixel frame i shows.
    let clears: Vec<bool> = (0..n)
        .map(|i| clear.is_some_and(|t| idx[i].iter().zip(&idx[(i + 1) % n]).any(|(&a, &b)| b == t && a != t)))
        .collect();
    let mut out = Vec::new();
    {
        let mut flat: Vec<u8> = palette.iter().flat_map(|c| [c[0], c[1], c[2]]).collect();
        flat.resize(flat.len().max(6), 0);
        let mut enc = gif::Encoder::new(&mut out, w16, h16, &flat).map_err(|e| format!("gif: {}", e))?; // i18n-exempt: decoder diagnostic
        enc.set_repeat(gif::Repeat::Infinite).map_err(|e| format!("gif repeat: {}", e))?; // i18n-exempt: decoder diagnostic
        for (i, (cur, (_, ms))) in idx.iter().zip(frames).enumerate() {
            let whole = i == 0 || clears[i] || clears[i - 1];
            let (l, t, r, b) = if whole { (0, 0, w, h) } else { changed(&idx[i - 1], cur, w as usize, 1).unwrap_or((0, 0, 1, 1)) };
            let mut frame = gif::Frame {
                delay: gif_delay_cs(*ms),
                dispose: if clears[i] { gif::DisposalMethod::Background } else { gif::DisposalMethod::Keep },
                transparent: clear,
                left: l as u16,
                top: t as u16,
                width: (r - l) as u16,
                height: (b - t) as u16,
                ..gif::Frame::default()
            };
            frame.buffer = region(cur, w, 1, (l, t, r, b)).into();
            enc.write_frame(&frame).map_err(|e| format!("gif frame: {}", e))?; // i18n-exempt: decoder diagnostic
        }
    }
    Ok(out)
}

/// Every frame on one palette of at most 256 colours: exact when they hold no more, else
/// k-means without dithering, which here beat Floyd-Steinberg on both error and size. A clear
/// pixel keeps an entry of its own, so no edge takes on a half-clear average.
/// Also the clear pixels' index, if any are.
fn index_frames<'a>(frames: impl Iterator<Item = &'a image::RgbaImage> + Clone) -> (Vec<[u8; 4]>, Vec<Vec<u8>>, Option<u8>) {
    use exoquant::{Color, Histogram, Remapper, SimpleColorSpace, ditherer, optimizer::KMeans};
    let px = |p: &image::Rgba<u8>| if p[3] == 0 { [0; 4] } else { p.0 };
    let mut exact: std::collections::HashMap<[u8; 4], u8> = std::collections::HashMap::new();
    let fits = frames.clone().flat_map(|f| f.pixels()).all(|p| {
        let c = px(p);
        if exact.contains_key(&c) {
            return true;
        }
        let n = exact.len();
        n < 256 && exact.insert(c, n as u8).is_none()
    });
    if fits {
        let mut palette = vec![[0u8; 4]; exact.len()];
        exact.iter().for_each(|(c, &i)| palette[i as usize] = *c);
        let idx = frames.map(|f| f.pixels().map(|p| exact[&px(p)]).collect()).collect();
        return (palette, idx, exact.get(&[0; 4]).copied());
    }
    let any_clear = exact.contains_key(&[0; 4]) || frames.clone().flat_map(|f| f.pixels()).any(|p| p[3] == 0);
    let color = |p: &image::Rgba<u8>| Color::new(p[0], p[1], p[2], p[3]);
    let space = SimpleColorSpace::default();
    let hist: Histogram = frames.clone().flat_map(|f| f.pixels().filter(|p| p[3] != 0).map(color)).collect();
    // generate_palette already runs k-means as it splits; another pass empties clusters,
    // fewer colours for a lower PSNR.
    let mut palette = exoquant::generate_palette(&hist, &space, &KMeans, 256 - usize::from(any_clear));
    // An emptied cluster comes back as clear black; it would swallow the pixels mapped to it.
    palette.retain(|c| c.a != 0);
    let remap = Remapper::new(&palette, &space, &ditherer::None);
    let clear = palette.len() as u8;
    let idx = frames
        .map(|f| {
            let mut ix = remap.remap(&f.pixels().map(color).collect::<Vec<_>>(), f.width() as usize);
            ix.iter_mut().zip(f.pixels()).filter(|(_, p)| p[3] == 0).for_each(|(i, _)| *i = clear);
            ix
        })
        .collect();
    let mut out: Vec<[u8; 4]> = palette.iter().map(|c| [c.r, c.g, c.b, c.a]).collect();
    if any_clear {
        out.push([0; 4]);
    }
    (out, idx, any_clear.then_some(clear))
}

/// The rows of a box cut from a `w`-wide image of `px`-byte pixels.
fn region(data: &[u8], w: u32, px: usize, (l, t, r, b): (u32, u32, u32, u32)) -> Vec<u8> {
    let row = w as usize * px;
    (t..b).flat_map(|y| &data[y as usize * row + l as usize * px..y as usize * row + r as usize * px]).copied().collect()
}

/// Milliseconds as GIF centiseconds, never down to the 0-1 cs a browser stretches to 100 ms.
fn gif_delay_cs(ms: u32) -> u16 {
    ((ms + 5) / 10).clamp(2, u32::from(u16::MAX)) as u16
}

pub(crate) fn is_apng(bytes: &[u8]) -> bool {
    let mut dec = png::Decoder::new(Cursor::new(bytes));
    dec.set_ignore_text_chunk(true);
    dec.read_info().is_ok_and(|r| r.info().animation_control.is_some_and(|a| a.num_frames > 1))
}

/// One APNG frame: its region of the canvas and how it lands there.
struct ApngFrame {
    rgba: image::RgbaImage,
    left: u32,
    top: u32,
    ms: u32,
    dispose: png::DisposeOp,
    blend: png::BlendOp,
}

/// An APNG keeps its own frame regions, blending and disposal, each clipped to the rectangle
/// (as `crop_gif` does), so it stays about the size it was. Whole re-encoded frames, shrunk
/// as needed, when that won't fit the budget or the file can't be cut that way.
fn crop_apng(bytes: &[u8], x: u32, y: u32, w: u32, h: u32, max_bytes: Option<usize>) -> Result<Vec<u8>, String> {
    let plays = {
        let mut dec = png::Decoder::new(Cursor::new(bytes));
        dec.set_ignore_text_chunk(true);
        dec.read_info().ok().and_then(|r| r.info().animation_control).map_or(0, |a| a.num_plays)
    };
    if let Some(out) = apng_regions(bytes, x, y, w, h).and_then(|f| encode_apng(w, h, plays, &f).ok()) {
        if max_bytes.is_none_or(|max| out.len() <= max) {
            return Ok(out);
        }
    }
    let cropped = composited_crop(bytes, x, y, w, h)?;
    encode_within_budget(&cropped, max_bytes, |scaled| encode_apng_indexed(scaled, plays))
}

/// One shared palette, each frame stored as what changed since the one before.
pub(crate) fn encode_apng_indexed(frames: &[(image::RgbaImage, u32)], plays: u32) -> Result<Vec<u8>, String> {
    let fail = |e: png::EncodingError| format!("apng encode: {}", e); // i18n-exempt: decoder diagnostic
    let (w, h) = frames[0].0.dimensions();
    let (palette, idx, _) = index_frames(frames.iter().map(|(f, _)| f));
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Indexed);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_palette(palette.iter().flat_map(|c| [c[0], c[1], c[2]]).collect::<Vec<_>>());
        enc.set_trns(palette.iter().map(|c| c[3]).collect::<Vec<_>>());
        enc.set_compression(png::Compression::High);
        // Indices aren't magnitudes: row filters only scramble them (about 25% larger here).
        enc.set_filter(png::Filter::NoFilter);
        enc.set_animated(frames.len() as u32, plays).map_err(fail)?;
        let mut wr = enc.write_header().map_err(fail)?;
        for (i, (cur, (_, ms))) in idx.iter().zip(frames).enumerate() {
            let (l, t, r, b) = if i == 0 { (0, 0, w, h) } else { changed(&idx[i - 1], cur, w as usize, 1).unwrap_or((0, 0, 1, 1)) };
            wr.set_frame_position(0, 0).map_err(fail)?;
            wr.set_frame_dimension(r - l, b - t).map_err(fail)?;
            wr.set_frame_position(l, t).map_err(fail)?;
            let (num, den) = apng_delay(*ms);
            wr.set_frame_delay(num, den).map_err(fail)?;
            wr.set_dispose_op(png::DisposeOp::None).map_err(fail)?;
            wr.set_blend_op(png::BlendOp::Source).map_err(fail)?;
            wr.write_image_data(&region(cur, w, 1, (l, t, r, b))).map_err(fail)?;
        }
        wr.finish().map_err(fail)?;
    }
    Ok(out)
}

fn apng_delay(ms: u32) -> (u16, u16) {
    if ms <= u32::from(u16::MAX) { (ms as u16, 1000) } else { ((ms / 10).min(u32::from(u16::MAX)) as u16, 100) }
}

/// The box (left, top, right, bottom) holding every pixel that differs between two `w`-wide
/// images of `px`-byte pixels; `None` when none does.
fn changed(a: &[u8], b: &[u8], w: usize, px: usize) -> Option<(u32, u32, u32, u32)> {
    let (mut l, mut t, mut r, mut bot) = (usize::MAX, usize::MAX, 0, 0);
    for (y, (ra, rb)) in a.chunks_exact(w * px).zip(b.chunks_exact(w * px)).enumerate() {
        if ra == rb {
            continue;
        }
        let first = ra.chunks_exact(px).zip(rb.chunks_exact(px)).position(|(p, q)| p != q)?;
        let last = w - 1 - ra.chunks_exact(px).rev().zip(rb.chunks_exact(px).rev()).position(|(p, q)| p != q)?;
        (l, r) = (l.min(first), r.max(last + 1));
        (t, bot) = (t.min(y), y + 1);
    }
    (t != usize::MAX).then_some((l as u32, t as u32, r as u32, bot as u32))
}

fn apng_regions(bytes: &[u8], x: u32, y: u32, w: u32, h: u32) -> Option<Vec<ApngFrame>> {
    let mut dec = png::Decoder::new(Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    dec.set_ignore_text_chunk(true);
    let mut r = dec.read_info().ok()?;
    if x.checked_add(w)? > r.info().width || y.checked_add(h)? > r.info().height {
        return None;
    }
    let count = r.info().animation_control?.num_frames;
    // The default image is a frame only when its own fcTL comes before it.
    let skip_default = r.info().frame_control.is_none();
    let mut buf = vec![0u8; r.output_buffer_size()?];
    let mut frames: Vec<ApngFrame> = Vec::new();
    for i in 0..count + u32::from(skip_default) {
        let out = r.next_frame(&mut buf).ok()?;
        if i == 0 && skip_default {
            continue;
        }
        let fc = r.info().frame_control?;
        let den = if fc.delay_den == 0 { 100 } else { u32::from(fc.delay_den) };
        let ms = crate::media::browser_delay(u32::from(fc.delay_num) * 1000 / den);
        let (fl, ft) = (fc.x_offset, fc.y_offset);
        let (x0, y0) = (fl.max(x), ft.max(y));
        let (x1, y1) = (fl.saturating_add(out.width).min(x + w), ft.saturating_add(out.height).min(y + h));
        if x0 >= x1 || y0 >= y1 {
            // Wholly outside: its drawing and disposal never touch the rectangle.
            let prev = frames.last_mut()?;
            prev.ms = prev.ms.saturating_add(ms);
            continue;
        }
        let (color, _) = r.output_color_type();
        let rgba = crate::media::to_rgba(&buf[..out.buffer_size()], color, out.width, out.height)?;
        // A first frame's "dispose to previous" means clear: there is nothing before it.
        let dispose = if frames.is_empty() && fc.dispose_op == png::DisposeOp::Previous { png::DisposeOp::Background } else { fc.dispose_op };
        frames.push(ApngFrame {
            rgba: image::imageops::crop_imm(&rgba, x0 - fl, y0 - ft, x1 - x0, y1 - y0).to_image(),
            left: x0 - x,
            top: y0 - y,
            ms,
            dispose,
            blend: fc.blend_op,
        });
    }
    // The first frame must cover the canvas.
    let first = frames.first()?;
    (first.left == 0 && first.top == 0 && first.rgba.dimensions() == (w, h)).then_some(frames)
}

fn encode_apng(w: u32, h: u32, plays: u32, frames: &[ApngFrame]) -> Result<Vec<u8>, String> {
    let fail = |e: png::EncodingError| format!("apng encode: {}", e); // i18n-exempt: decoder diagnostic
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::High);
        enc.set_filter(png::Filter::Adaptive);
        enc.set_animated(frames.len() as u32, plays).map_err(fail)?;
        let mut wr = enc.write_header().map_err(fail)?;
        for f in frames {
            let (fw, fh) = f.rgba.dimensions();
            wr.set_frame_position(0, 0).map_err(fail)?;
            wr.set_frame_dimension(fw, fh).map_err(fail)?;
            wr.set_frame_position(f.left, f.top).map_err(fail)?;
            let (num, den) = apng_delay(f.ms);
            wr.set_frame_delay(num, den).map_err(fail)?;
            wr.set_dispose_op(f.dispose).map_err(fail)?;
            wr.set_blend_op(f.blend).map_err(fail)?;
            wr.write_image_data(f.rgba.as_raw()).map_err(fail)?;
        }
        wr.finish().map_err(fail)?;
    }
    Ok(out)
}

fn validate_crop_bounds(x: u32, y: u32, w: u32, h: u32, sw: u32, sh: u32) -> Result<(), String> {
    if x.saturating_add(w) > sw || y.saturating_add(h) > sh {
        return Err("crop outside source bounds".to_string()); // i18n-exempt: decoder diagnostic
    }
    Ok(())
}

pub(crate) fn encode_static(rgba: &image::RgbaImage, format: &str) -> Result<Vec<u8>, String> {
    if format == "webp" {
        // libwebp lossy: much smaller than image-webp's lossless-only encoder for natural images.
        return crate::shared::animated_webp::encode_still(
            rgba.as_raw(),
            rgba.width(),
            rgba.height(),
            88.0,
        );
    }
    let mut out = Vec::with_capacity((rgba.width() * rgba.height()) as usize);
    match format {
        "png" => {
            image::codecs::png::PngEncoder::new_with_quality(
                &mut out,
                image::codecs::png::CompressionType::Best,
                image::codecs::png::FilterType::Adaptive,
            )
            .write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                image::ExtendedColorType::Rgba8,
            )
            .map_err(|e| format!("png encode: {}", e))?; // i18n-exempt: decoder diagnostic
        }
        "jpeg" => {
            // JPEG has no alpha — composite onto white before encode so
            // transparent regions don't render as random noise.
            let mut rgb = image::RgbImage::new(rgba.width(), rgba.height());
            for (dst, src) in rgb.pixels_mut().zip(rgba.pixels()) {
                let a = src.0[3] as u32;
                let inv = 255 - a;
                dst.0[0] = ((src.0[0] as u32 * a + 255 * inv) / 255) as u8;
                dst.0[1] = ((src.0[1] as u32 * a + 255 * inv) / 255) as u8;
                dst.0[2] = ((src.0[2] as u32 * a + 255 * inv) / 255) as u8;
            }
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 88)
                .write_image(
                    rgb.as_raw(),
                    rgb.width(),
                    rgb.height(),
                    image::ExtendedColorType::Rgb8,
                )
                .map_err(|e| format!("jpeg encode: {}", e))?; // i18n-exempt: decoder diagnostic
        }
        _ => return Err(format!("encode: unsupported format {}", format)), // i18n-exempt: decoder diagnostic
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(bytes: &[u8]) -> Vec<(image::RgbaImage, u32)> {
        let mut out = Vec::new();
        crate::media::each_frame(bytes, |f, ms| out.push((f.clone(), ms))).expect("animated");
        out
    }

    fn cut(bytes: Vec<u8>, mime: &str, (x, y, w, h): (u32, u32, u32, u32), max_bytes: Option<usize>) -> Vec<u8> {
        crop_and_reencode_blocking(EmojiCropInput { bytes, mime: mime.into(), x, y, w, h }, max_bytes).expect("cropped")
    }

    /// A 2x2 block stepping across a clear 4x4 canvas, each frame cleared after it shows, at 0 cs.
    fn stepping_gif() -> Vec<u8> {
        let mut out = Vec::new();
        {
            let palette = [0u8, 0, 0, 255, 0, 0];
            let mut enc = gif::Encoder::new(&mut out, 4, 4, &palette).unwrap();
            for (left, top) in [(0, 0), (2, 0), (2, 2)] {
                let mut f = gif::Frame::from_indexed_pixels(2, 2, vec![1u8; 4], Some(0));
                (f.left, f.top, f.delay, f.dispose) = (left, top, 0, gif::DisposalMethod::Background);
                enc.write_frame(&f).unwrap();
            }
        }
        out
    }

    #[test]
    fn a_reencoded_gif_keeps_the_timing_and_clearing_browsers_show() {
        let src = stepping_gif();
        let want = frames(&src);
        // Too small a budget for the lossless cut: the whole-frame re-encode runs.
        let got = frames(&cut(src, "image/gif", (0, 0, 4, 4), Some(1)));
        assert_eq!(got.len(), 3);
        for (i, ((g, gms), (w, wms))) in got.iter().zip(&want).enumerate() {
            assert_eq!((*gms, *wms), (100, 100), "frame {i}: 0 cs plays as 100 ms");
            let alpha = |img: &image::RgbaImage| img.pixels().map(|p| p[3]).collect::<Vec<_>>();
            assert_eq!(alpha(g), alpha(w), "frame {i}: no block left behind");
        }
    }

    struct Part {
        size: (u32, u32),
        at: (u32, u32),
        rgba: [u8; 4],
        delay_ms: u16,
        dispose: png::DisposeOp,
        blend: png::BlendOp,
    }

    fn apng(w: u32, h: u32, parts: &[Part]) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, w, h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_animated(parts.len() as u32, 0).unwrap();
            let mut wr = enc.write_header().unwrap();
            for p in parts {
                wr.set_frame_position(0, 0).unwrap();
                wr.set_frame_dimension(p.size.0, p.size.1).unwrap();
                wr.set_frame_position(p.at.0, p.at.1).unwrap();
                wr.set_frame_delay(p.delay_ms, 1000).unwrap();
                wr.set_dispose_op(p.dispose).unwrap();
                wr.set_blend_op(p.blend).unwrap();
                wr.write_image_data(&p.rgba.repeat((p.size.0 * p.size.1) as usize)).unwrap();
            }
            wr.finish().unwrap();
        }
        out
    }

    /// Red, then a translucent green square laid over and put back, then a blue column at x=0.
    fn sample_apng() -> Vec<u8> {
        use png::{BlendOp, DisposeOp};
        apng(6, 4, &[
            Part { size: (6, 4), at: (0, 0), rgba: [255, 0, 0, 255], delay_ms: 0, dispose: DisposeOp::None, blend: BlendOp::Source },
            Part { size: (2, 2), at: (1, 1), rgba: [0, 255, 0, 128], delay_ms: 50, dispose: DisposeOp::Previous, blend: BlendOp::Over },
            Part { size: (1, 4), at: (0, 0), rgba: [0, 0, 255, 255], delay_ms: 50, dispose: DisposeOp::None, blend: BlendOp::Source },
        ])
    }

    #[test]
    fn an_apng_crop_keeps_every_frame_its_timing_and_its_regions() {
        let src = sample_apng();
        let before = frames(&src);
        let out = cut(src.clone(), "image/png", (2, 0, 4, 4), None);
        assert!(is_apng(&out), "still animated");
        let after = frames(&out);
        assert_eq!(after.len(), 2, "the column outside the crop folds into the frame before");
        assert_eq!(after.iter().map(|f| f.1).collect::<Vec<_>>(), [100, 100], "0 ms plays as 100; 50 + 50");
        for (i, (img, _)) in after.iter().enumerate() {
            let want = image::imageops::crop_imm(&before[i].0, 2, 0, 4, 4).to_image();
            assert_eq!(img.as_raw(), want.as_raw(), "frame {i}");
        }
        assert!(out.len() < 2 * src.len(), "regions, not whole frames");
    }

    #[test]
    fn an_apng_over_budget_is_still_an_animation() {
        let src = sample_apng();
        let before = frames(&src);
        let after = frames(&cut(src, "image/png", (2, 0, 4, 4), Some(1)));
        assert_eq!(after.iter().map(|f| f.1).collect::<Vec<_>>(), [100, 50, 50]);
        for (i, (img, _)) in after.iter().enumerate() {
            let want = image::imageops::crop_imm(&before[i].0, 2, 0, 4, 4).to_image();
            assert_eq!(img.as_raw(), want.as_raw(), "frame {i}");
        }
    }

    #[test]
    fn a_still_png_crops_to_a_still() {
        let mut src = Vec::new();
        image::RgbaImage::from_pixel(4, 4, image::Rgba([1, 2, 3, 255]))
            .write_to(&mut Cursor::new(&mut src), image::ImageFormat::Png)
            .unwrap();
        let out = cut(src, "image/png", (1, 1, 2, 2), None);
        assert!(!is_apng(&out));
        let img = image::load_from_memory(&out).unwrap();
        assert_eq!((img.width(), img.height()), (2, 2));
    }

    /// Two 32x32 frames of a 1024-colour gradient, clear down the left edge.
    fn gradient_apng() -> Vec<u8> {
        let frame = |shift: u32| {
            image::RgbaImage::from_fn(32, 32, |x, y| {
                image::Rgba(if x == 0 { [0; 4] } else { [(x * 8) as u8, (y * 8) as u8, (shift * 40) as u8, 255] })
            })
        };
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, 32, 32);
            enc.set_color(png::ColorType::Rgba);
            enc.set_animated(2, 0).unwrap();
            let mut wr = enc.write_header().unwrap();
            for i in 0..2 {
                wr.set_frame_delay(60, 1000).unwrap();
                wr.write_image_data(frame(i).as_raw()).unwrap();
            }
            wr.finish().unwrap();
        }
        out
    }

    #[test]
    fn a_many_coloured_apng_over_budget_goes_to_a_palette_before_it_shrinks() {
        let src = gradient_apng();
        let before = frames(&src);
        let out = cut(src.clone(), "image/png", (0, 0, 32, 32), Some(src.len() * 3 / 4));
        let info = png::Decoder::new(Cursor::new(&out)).read_info().unwrap().info().clone();
        assert_eq!((info.color_type, info.width), (png::ColorType::Indexed, 32), "a palette, at full size");
        let after = frames(&out);
        assert_eq!(after.iter().map(|f| f.1).collect::<Vec<_>>(), [60, 60]);
        for ((a, _), (b, _)) in after.iter().zip(&before) {
            for (p, q) in a.pixels().zip(b.pixels()) {
                assert_eq!(p[3], q[3], "clear stays clear, solid stays solid");
                assert!((0..3).all(|c| p[c].abs_diff(q[c]) <= 24), "{p:?} near {q:?}");
            }
        }
    }
}

