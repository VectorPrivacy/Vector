//! Pictures from disk, read the way Vector Cache keeps them: sealed under the install's key.

use std::path::Path;

use gpui::{ElementId, ImageSource, InteractiveElement, Resource, Stateful};

/// The asset prefix that routes a file through [`read`].
pub const SEALED: &str = "vcache:";

/// `gpui::img`, but a file on disk is read through Vector Cache, which GPUI's own loader can't
/// open, and with an id from its source: GPUI only steps a GIF's frames on an element with one.
pub fn img(source: impl Into<ImageSource>) -> Stateful<gpui::Img> {
    img_fit(source, BIGGEST)
}

/// [`img`] for a picture its parent sizes, never shown wider or taller than `px` points: it is
/// decoded for that many device pixels. One with a size of its own needs no hint.
pub fn img_fit(source: impl Into<ImageSource>, px: f32) -> Stateful<gpui::Img> {
    fitted(source.into(), px, false)
}

/// [`img_fit`] for a face: cut to its centred square, the only part a circle or tile shows.
pub fn img_face(source: impl Into<ImageSource>, px: f32) -> Stateful<gpui::Img> {
    crate::nativemenu::face(fitted(source.into(), px, true))
}

/// The device pixels a picture drawn at most `px` points a side is decoded to.
pub fn fit(px: f32) -> u32 {
    ((px * crate::media::scale()).round() as u32).clamp(1, BIGGEST as u32 * 2)
}

/// What a bundled picture drawn whole in a `px` point square is loaded as.
pub fn name_at(name: &str, px: f32) -> gpui::SharedString {
    gpui::Fit::side(fit(px), false).name(name)
}

fn fitted(source: ImageSource, px: f32, cut: bool) -> Stateful<gpui::Img> {
    let source = sealed(source, gpui::Fit::side(fit(px), cut));
    let id = match &source {
        ImageSource::Render(image) => ElementId::NamedInteger("pic".into(), image.id.0 as u64),
        // Less the box, which a move to another display changes under the same element.
        ImageSource::Resource(Resource::Embedded(name)) => ElementId::Name(format!("pic:{}", gpui::Fit::base(name)).into()),
        ImageSource::Resource(Resource::Uri(uri)) => ElementId::Name(format!("pic:{}", uri.as_ref()).into()),
        _ => ElementId::Name("pic".into()),
    };
    gpui::img(source).id(id)
}

/// The cap on any picture read from disk: past it a decode costs more than a screen can show.
const BIGGEST: f32 = 1024.;

/// `gpui::img` with no id, for a caller that names the element itself.
pub fn img_plain(source: impl Into<ImageSource>) -> gpui::Img {
    gpui::img(sealed(source.into(), gpui::Fit::side(BIGGEST as u32 * 2, false)))
}

fn sealed(source: ImageSource, fit: gpui::Fit) -> ImageSource {
    let whole = fit.w >= BIGGEST as u32 * 2;
    match source {
        ImageSource::Resource(Resource::Path(p)) => {
            ImageSource::Resource(Resource::Embedded(fit.name(&format!("{SEALED}{}", p.display())))) // i18n-exempt: cache key
        }
        // A path given as a string arrives as an asset name.
        ImageSource::Resource(Resource::Embedded(name)) if Path::new(name.as_ref()).is_absolute() => {
            ImageSource::Resource(Resource::Embedded(fit.name(&format!("{SEALED}{name}")))) // i18n-exempt: cache key
        }
        ImageSource::Resource(Resource::Embedded(name)) if !whole => ImageSource::Resource(Resource::Embedded(fit.name(&name))),
        other => other,
    }
}

/// A file's plaintext: a sealed cache file opened, anything else as it is.
pub fn read(path: impl AsRef<Path>) -> std::io::Result<Vec<u8>> {
    // A browser pick is held in memory under its path.
    #[cfg(target_family = "wasm")]
    if let Some(b) = crate::backend::pasted::get(path.as_ref()) {
        return Ok(std::sync::Arc::unwrap_or_clone(b));
    }
    vector_core::vcache::read(path.as_ref())
        .map(|mut b| std::mem::take(&mut *b))
        .map_err(std::io::Error::other)
}

/// [`read`] from wherever the file is held. Code that can wait takes this one: the browser's
/// store answers only asynchronously, and `read` finds nothing in it.
pub async fn load(path: impl AsRef<Path>) -> std::io::Result<Vec<u8>> {
    let path = path.as_ref();
    #[cfg(target_family = "wasm")]
    if crate::backend::pasted::get(path).is_none()
        && let Some(rx) = crate::backend::ask_file(&path.to_string_lossy())
    {
        return match rx.await {
            Ok(got) => got.map_err(std::io::Error::other),
            Err(_) => Err(std::io::ErrorKind::Interrupted.into()),
        };
    }
    read(path)
}

#[cfg(test)]
mod tests {
    fn picture(solid: impl Fn(u32, u32) -> bool) -> gpui::RenderImage {
        let pixels = image::RgbaImage::from_fn(64, 64, |x, y| image::Rgba([1, 2, 3, if solid(x, y) { 255 } else { 0 }]));
        gpui::RenderImage::new(vec![image::Frame::new(pixels)])
    }

    #[test]
    fn only_a_picture_clear_in_every_corner_goes_without_its_tile() {
        let circle = |x: u32, y: u32| (x as f32 - 31.5).hypot(y as f32 - 31.5) <= 32.;
        assert!(picture(circle).is_cut_out());
        assert!(!picture(|_, _| true).is_cut_out());
        assert!(!picture(|x, y| circle(x, y) || (x < 8 && y < 8)).is_cut_out());
    }
}
