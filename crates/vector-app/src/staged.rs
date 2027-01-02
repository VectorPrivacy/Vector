//! Files waiting in the composer to go with the next message: the tray of tiles above the
//! input, each opened in the file preview to rename it or mark it as a spoiler.

use std::sync::Arc;
use web_time::Instant;

use gpui::prelude::*;
use gpui::{AnyElement, Context, Entity, ImageSource, ObjectFit, RenderImage, SharedString, div, px, svg};

use crate::filepreview::FilePreview;
use crate::kit::Tipped as _;
use crate::t;
use crate::theme::{c, white_a};

/// A tile's side, and the tray's height around a row of them.
pub const TILE: f32 = 64.;
const GAP: f32 = 8.;
pub const TRAY: f32 = TILE + 2. * GAP;
const IN_SECS: f32 = 0.22;
const OUT_SECS: f32 = 0.18;
/// The file editor's picture square, where a tile's face shows again at this size.
pub const EDITOR: f32 = 120.;
/// Thumbnails are held at 2x the tile, so they stay sharp on a Retina screen.
const THUMB_PX: u32 = (TILE * 2.) as u32;

#[derive(Clone)]
pub struct Staged {
    pub id: u64,
    pub preview: Entity<FilePreview>,
    /// The tile's picture: a photo or GIF shrunk to the tile, a video's first frame.
    pub thumb: Option<Arc<RenderImage>>,
    /// Its blur, drawn while it is a spoiler.
    pub blur: Option<Arc<RenderImage>>,
    pub video: bool,
    /// A Mini App's own icon, read from its package as the chat reads it.
    pub icon: Option<std::path::PathBuf>,
    /// A text file's opening lines, drawn in place of its icon.
    pub snippet: Option<SharedString>,
    pub added: Instant,
    pub leaving: Option<Instant>,
}

/// What a tile draws for a file without a picture, shared with its editor so both show the
/// same thing from the same cache.
#[derive(Clone)]
pub struct Face {
    pub icon: Option<std::path::PathBuf>,
    pub snippet: Option<SharedString>,
    pub models: std::rc::Rc<std::cell::RefCell<crate::model3d::stage::Models>>,
    pub model_key: String,
}

impl Staged {
    pub fn face(&self, models: &std::rc::Rc<std::cell::RefCell<crate::model3d::stage::Models>>) -> Face {
        Face {
            icon: self.icon.clone(),
            snippet: self.snippet.clone(),
            models: models.clone(),
            model_key: model_key(self.id),
        }
    }

    pub fn live(&self) -> bool {
        self.leaving.is_none()
    }

    /// 0 → 1 as it arrives, and back to 0 as it leaves.
    fn shown(&self, now: Instant) -> f32 {
        let curve = crate::kit::bezier(0.22, 1., 0.36, 1.);
        match self.leaving {
            Some(at) => 1. - curve(((now - at).as_secs_f32() / OUT_SECS).min(1.)),
            None => curve(((now - self.added).as_secs_f32() / IN_SECS).min(1.)),
        }
    }

    /// Gone from view: the tray may drop it.
    pub fn spent(&self, now: Instant) -> bool {
        self.leaving.is_some_and(|at| (now - at).as_secs_f32() >= OUT_SECS)
    }
}

/// The tile's picture and blur, decoded off the main thread at tile size.
pub fn thumb(path: &std::path::Path, ext: &str) -> (Option<RenderImage>, Option<RenderImage>, bool) {
    let video = crate::video::EXTENSIONS.contains(&ext);
    let image = if video {
        crate::video::poster(path, 0.5).and_then(|p| Arc::try_unwrap(p).ok())
    } else if crate::formats::drawn(ext) {
        crate::backend::pasted::read(path).ok().and_then(|b| {
            let max = crate::media::preview_max(&b, (THUMB_PX * 2, THUMB_PX * 2), THUMB_PX / 2);
            crate::media::decode(&b, ext, max).map(|(i, _, _)| i)
        })
    } else {
        None
    };
    let blur = image.as_ref().and_then(|i| {
        let size = i.size(0);
        // Decoded frames are BGRA, as the GPU takes them.
        let mut bytes = i.as_bytes(0)?.to_vec();
        crate::media::swap_red_blue(&mut bytes);
        let rgba = image::RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, bytes)?;
        let hash = crate::util::generate_thumbhash_from_image(&image::DynamicImage::ImageRgba8(rgba))?;
        crate::media::decode_thumbhash(&hash)
    });
    (image, blur, video)
}

const TEXT_EXTS: [&str; 9] = ["txt", "log", "md", "csv", "json", "toml", "yaml", "yml", "xml"];
const SNIPPET_BYTES: usize = 480;
const SNIPPET_LINES: usize = 7;

/// A text file's first lines, for its tile; `None` for anything that isn't readable text.
pub fn snippet(path: &std::path::Path, ext: &str) -> Option<SharedString> {
    if !TEXT_EXTS.iter().any(|e| e.eq_ignore_ascii_case(ext)) {
        return None;
    }
    let head = match crate::backend::pasted::get(path) {
        Some(b) => b[..b.len().min(SNIPPET_BYTES)].to_vec(),
        None => {
            use std::io::Read as _;
            let mut buf = Vec::with_capacity(SNIPPET_BYTES);
            std::fs::File::open(path).ok()?.take(SNIPPET_BYTES as u64).read_to_end(&mut buf).ok()?;
            buf
        }
    };
    let text = match std::str::from_utf8(&head) {
        Ok(t) => t,
        // A character cut by the byte limit is fine; bytes that never were UTF-8 are not text.
        Err(e) if e.error_len().is_none() => std::str::from_utf8(&head[..e.valid_up_to()]).ok()?,
        Err(_) => return None,
    };
    let lines: Vec<String> = text
        .lines()
        .map(|l| l.trim_end().replace('\t', "  ").chars().filter(|c| !c.is_control()).take(48).collect::<String>())
        .skip_while(|l| l.is_empty())
        .take(SNIPPET_LINES)
        .collect();
    let joined = lines.join("\n");
    (!joined.trim().is_empty()).then(|| joined.into())
}

pub fn model_key(id: u64) -> String {
    format!("staged:{id}")
}

/// A text file's tile: its opening lines, small, over its extension; `k` scales it up.
fn text_face(snippet: SharedString, ext: &str, k: f32) -> gpui::Div {
    div()
        .size_full()
        .relative()
        .overflow_hidden()
        .rounded(px(8. * k))
        .child(
            div()
                .absolute()
                .inset_0()
                .px(px(5. * k))
                .pt(px(4. * k))
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(crate::theme::MONO)
                .text_size(px(5.5 * k))
                .line_height(px(7. * k))
                .text_color(white_a(0.5))
                .child(snippet),
        )
        .child(
            div()
                .absolute()
                .bottom(px(3. * k))
                .left(px(5. * k))
                .px(px(3. * k))
                .rounded(px(3. * k))
                .bg(c(0x141414))
                .text_size(px(8. * k))
                .line_height(px(11. * k))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(white_a(0.7))
                .child(SharedString::from(ext.to_uppercase())),
        )
}

/// A file with no picture: its type's icon over its extension.
fn file_face(ext: &str) -> gpui::Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .child(svg().path(if ext == "xdc" { "icons/gamepad.svg" } else { crate::filepreview::file_icon(ext) }).size(px(22.)).text_color(white_a(0.7)))
        .child(
            div()
                .max_w(px(TILE - 8.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(px(10.))
                .line_height(px(12.))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(white_a(0.55))
                .child(SharedString::from(ext.to_uppercase())),
        )
}

/// The tile's face at the editor's size, reusing the tray's icon, snippet and model frames;
/// `None` when the tile shows only its type's icon.
pub fn editor_face(face: &Face, ext: &str) -> Option<AnyElement> {
    let frame = || {
        div()
            .size(px(EDITOR))
            .mb(px(8.))
            .relative()
            .rounded(px(16.))
            .overflow_hidden()
            .bg(white_a(0.06))
            .border_1()
            .border_color(white_a(0.08))
    };
    if let Ok(mut m) = face.models.try_borrow_mut()
        && !m.unavailable(&face.model_key)
        && m.get(&face.model_key).is_some()
    {
        // The tile's backdrop size, so the cached glow isn't redrawn for each.
        let side = (TILE * m.scale.max(1.)).round() as u32;
        let backdrop = m.backdrop(side, side);
        let shot = m.get(&face.model_key).and_then(|v| v.frame.clone().map(|f| (f, v.opacity())));
        return Some(
            frame()
                .child(crate::pic::img(backdrop).absolute().inset_0().size_full())
                .children(shot.map(|(f, alpha)| crate::pic::img(ImageSource::Render(f)).absolute().inset_0().size_full().opacity(alpha)))
                .into_any_element(),
        );
    }
    if let Some(icon) = face.icon.clone() {
        return Some(crate::pic::img(icon).size(px(EDITOR)).mb(px(8.)).rounded(px(16.)).object_fit(ObjectFit::Cover).into_any_element());
    }
    let snippet = face.snippet.clone()?;
    Some(frame().child(text_face(snippet, ext, EDITOR / TILE)).into_any_element())
}

/// What a tile asks of the app.
pub enum Act {
    Open(u64),
    Remove(u64),
}

pub type On = std::rc::Rc<dyn Fn(Act, &mut gpui::Window, &mut gpui::App)>;

/// The row of tiles. Arriving tiles grow in and leaving ones fold away, so the row beside
/// them slides rather than jumps.
/// `editing` is the tile open in the editor: its model renders at the editor's size.
pub fn tray<V: 'static>(staged: &[Staged], models: &mut crate::model3d::stage::Models, editing: Option<u64>, on: On, cx: &mut Context<V>) -> AnyElement {
    let now = Instant::now();
    let tiles = staged.iter().map(|s| {
        let shown = s.shown(now);
        if shown < 1. && (s.leaving.is_some() || now - s.added < std::time::Duration::from_secs_f32(IN_SECS)) {
            crate::kit::keep_moving();
        }
        let p = s.preview.read(cx);
        let (name, ext, spoiler) = (p.shown_name(), p.ext().to_string(), p.spoiler());
        // A model sits on the stage's backdrop and fades in over it, never over a file icon.
        let is_model = crate::model3d::supports(&ext) && crate::backend::pasted::len(p.path()).is_some_and(|n| n <= crate::model3d::stage::GIANT);
        let scale = models.scale;
        let model = is_model
            .then(|| {
                let path = p.path().to_path_buf();
                let v = models.view(&model_key(s.id), &ext, || Some(crate::model3d::Src::File(path)))?;
                v.seen = Some(now);
                let side = if editing == Some(s.id) { EDITOR } else { TILE };
                v.set_size(side, side, scale);
                v.frame.clone().map(|f| (f, v.opacity()))
            })
            .flatten();
        let backdrop = is_model.then(|| {
            let side = (TILE * scale).round() as u32;
            models.backdrop(side, side)
        });
        let id = s.id;
        let picture = if spoiler { s.blur.clone().or_else(|| s.thumb.clone()) } else { s.thumb.clone() };
        let face = match (picture, s.icon.clone()) {
            (Some(image), _) => crate::pic::img(ImageSource::Render(image))
                .size(px(TILE))
                .rounded(px(8.))
                .object_fit(if spoiler { ObjectFit::Fill } else { ObjectFit::Cover })
                .into_any_element(),
            (None, Some(icon)) => crate::pic::img(icon)
                .size(px(TILE))
                .rounded(px(8.))
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            (None, None) if s.snippet.is_some() && !is_model => {
                text_face(s.snippet.clone().unwrap_or_default(), &ext, 1.).into_any_element()
            }
            (None, None) => {
                let under = match backdrop {
                    Some(b) => crate::pic::img(b).absolute().inset_0().size(px(TILE)).rounded(px(8.)).into_any_element(),
                    None => file_face(&ext).into_any_element(),
                };
                div()
                    .size_full()
                    .relative()
                    .child(under)
                    .children(model.map(|(frame, alpha)| {
                        crate::pic::img(ImageSource::Render(frame)).absolute().inset_0().size(px(TILE)).rounded(px(8.)).opacity(alpha)
                    }))
                    .into_any_element()
            }
        };
        let open = on.clone();
        let remove = on.clone();
        let tile = div()
            .id(("staged", id))
            .group("staged-tile")
            .relative()
            .size(px(TILE))
            .flex_shrink_0()
            .rounded(px(8.))
            .bg(white_a(0.06))
            .border_1()
            .border_color(white_a(0.08))
            .hover(|d| d.border_color(white_a(0.22)))
            .cursor_pointer()
            .tip(t::composer_staged_edit(name.clone()))
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                open(Act::Open(id), window, cx)
            })
            .child(face)
            .when(s.video && !spoiler, |d| {
                d.child(
                    crate::kit::lit(div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .size(px(24.))
                                .rounded_full()
                                .bg(c(0x141414))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(svg().path("icons/play.svg").size(px(12.)).text_color(white_a(0.95))),
                        )),
                )
            })
            .when(spoiler, |d| {
                d.child(
                    crate::kit::lit(div()
                        .absolute()
                        .inset_0()
                        .rounded(px(8.))
                        .bg(gpui::black().opacity(0.25))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg().path("icons/eye-off.svg").size(px(18.)).text_color(white_a(0.9)))),
                )
            })
            .child(
                div()
                    .id(("staged-remove", id))
                    .absolute()
                    .top(px(4.))
                    .right(px(4.))
                    .size(px(18.))
                    .rounded_full()
                    .bg(c(0x141414))
                    .border_1()
                    .border_color(c(0x2e2e2e))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|d| d.bg(c(0x262626)))
                    .aria_label(t::composer_staged_remove(name))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        remove(Act::Remove(id), window, cx)
                    })
                    .child(svg().path("ui/chrome-close.svg").size(px(8.)).text_color(c(0xd9d9d9))),
            );
        // The slot grows with the tile, so its neighbours slide; the tile itself pops.
        div()
            .flex_shrink_0()
            .w(px((TILE + GAP) * shown))
            .h(px(TILE))
            .child(gpui::zoom(tile).scale(0.6 + 0.4 * shown).opacity(shown))
    });
    div()
        .id("staged-tray")
        .size_full()
        .pt(px(GAP))
        .pl(px(GAP + 2.))
        .flex()
        .overflow_x_scroll()
        .children(tiles)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn media(name: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("reference/media").join(name)
    }

    #[test]
    fn a_tile_holds_a_picture_no_larger_than_it_needs() {
        let (image, blur, video) = thumb(&media("photo.png"), "png");
        let size = image.expect("a photo has a thumbnail").size(0);
        assert!(size.width.0 <= THUMB_PX as i32 * 2 && size.height.0 <= THUMB_PX as i32 * 2);
        assert!(blur.is_some() && !video);
    }

    #[test]
    fn a_bmp_tile_shows_its_picture() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("snip.bmp");
        image::RgbaImage::from_pixel(64, 48, image::Rgba([200, 30, 30, 255])).save(&path).unwrap();
        let (image, blur, video) = thumb(&path, "bmp");
        assert!(image.is_some() && blur.is_some() && !video);
    }

    #[test]
    fn an_svg_tile_shows_its_drawing_and_a_broken_one_its_icon() {
        let dir = tempfile::tempdir().unwrap();
        let good = dir.path().join("good.svg");
        std::fs::write(&good, r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="red"/></svg>"#).unwrap();
        let (image, blur, video) = thumb(&good, "svg");
        assert!(image.is_some() && blur.is_some() && !video);
        let bad = dir.path().join("bad.svg");
        std::fs::write(&bad, "<svg not closed").unwrap();
        assert!(thumb(&bad, "svg").0.is_none());
    }

    #[test]
    fn a_file_without_a_picture_draws_its_icon() {
        let (image, blur, video) = thumb(&media("golden-hour.mp3"), "mp3");
        assert!(image.is_none() && blur.is_none() && !video);
    }

    #[cfg(feature = "video")]
    #[test]
    fn a_video_tile_shows_its_first_frame() {
        let (image, _, video) = thumb(&media("clip.mp4"), "mp4");
        assert!(image.is_some() && video);
    }

    #[test]
    fn a_held_text_tile_shows_its_opening_lines() {
        let path = crate::backend::pasted::hold_named(format!("\n\nfirst\tline\nsecond é{}", "x".repeat(4000)).into_bytes(), "pasted_text.txt");
        let snip = snippet(&path, "txt").expect("text");
        assert!(snip.starts_with("first  line\nsecond é"));
        assert!(snip.lines().all(|l| l.chars().count() <= 48));
        crate::backend::pasted::forget(&path);

        let bin = crate::backend::pasted::hold_named(vec![0xff, 0xfe, 0x00, 0x41], "blob.txt");
        assert!(snippet(&bin, "txt").is_none());
        assert!(snippet(&bin, "png").is_none());
        crate::backend::pasted::forget(&bin);
    }
}
