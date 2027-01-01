//! What an element holds, for the browser's own context menu on Vector Web (Firefox's
//! Shift + right-click). Vector's own menus are untouched; elsewhere this does nothing.

use gpui::InteractiveElement;

#[cfg(target_family = "wasm")]
pub use gpui_web::native_menu::{PROBE, Under, Video, VideoSource, offer};

/// A decoded picture drawn by `el`.
pub fn picture<E: InteractiveElement>(el: E, image: &std::sync::Arc<gpui::RenderImage>) -> E {
    #[cfg(target_family = "wasm")]
    {
        let image = image.clone();
        el.on_mouse_down(PROBE, move |_, _, _| offer(Under::Picture(image.clone())))
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let _ = image;
        el
    }
}

/// A profile picture or icon, whose pixels are only known once it paints.
pub fn face(img: gpui::Stateful<gpui::Img>) -> gpui::Stateful<gpui::Img> {
    #[cfg(target_family = "wasm")]
    {
        let drawn = std::rc::Rc::new(std::cell::RefCell::new(None));
        let told = drawn.clone();
        img.on_data(move |data| *told.borrow_mut() = Some(data.clone())).on_mouse_down(PROBE, move |_, _, _| {
            if let Some(image) = drawn.borrow().clone() {
                offer(Under::Picture(image));
            }
        })
    }
    #[cfg(not(target_family = "wasm"))]
    {
        img
    }
}

/// A clip's player `at` so many milliseconds in. `opened` runs as its menu does.
#[cfg(target_family = "wasm")]
pub fn video<E: InteractiveElement + gpui::ParentElement>(
    el: E,
    source: Option<crate::audio::AudioInputSpec>,
    at: u64,
    opened: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
) -> E {
    use gpui::{Styled, canvas};
    let Some(source) = source else { return el };
    let bounds = std::rc::Rc::new(std::cell::Cell::new(gpui::Bounds::default()));
    let measured = bounds.clone();
    thread_local!(static READ: std::cell::Cell<Option<web_time::Instant>> = const { std::cell::Cell::new(None) });
    let again = source.clone();
    el.child(canvas(move |b, _, _| measured.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        // Idle bytes are let go: read back before the press can come.
        .on_mouse_move(move |_, _, _| {
            // Spaced out: a file too large to keep would otherwise be read on every move.
            if READ.get().is_none_or(|at| at.elapsed().as_secs() >= 10) && crate::audio::peek(&again).is_none() {
                READ.set(Some(web_time::Instant::now()));
                let again = again.clone();
                // spawn-detached: reads media already chosen into the page's cache.
                wasm_bindgen_futures::spawn_local(async move {
                    let _ = crate::audio::resident(&again).await;
                });
            }
        })
        .on_mouse_down(PROBE, move |_, window, cx| {
            let Some(vector_media::audio_engine::AudioInput::Held(held)) = crate::audio::peek(&source) else { return };
            let src = match held.url() {
                Some(url) => VideoSource::Url(url.to_string()),
                None => {
                    let Ok(bytes) = vector_media::audio_engine::AudioInput::Held(held.clone()).read_all() else { return };
                    VideoSource::Bytes(bytes.to_vec(), held.mime().to_string())
                }
            };
            offer(Under::Video(Box::new(Video { src, bounds: bounds.get(), at })));
            opened(window, cx);
        })
}

/// With text selected, a press on nothing in particular is about the selection, as on any page.
#[cfg(target_family = "wasm")]
pub fn answer_for_selection() {
    gpui_web::native_menu::set_elsewhere(|| crate::select::text().map(Under::Text));
}
