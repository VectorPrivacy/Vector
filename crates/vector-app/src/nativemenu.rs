//! What an element holds, for the browser's own context menu on Vector Web (Firefox's
//! Shift + right-click). Vector's own menus are untouched; elsewhere this does nothing.

use gpui::InteractiveElement;

#[cfg(target_family = "wasm")]
pub use gpui_web::native_menu::{PROBE, Said, Under, Video, VideoSource, offer};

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

/// A clip as the browser's menu shows it.
#[cfg(target_family = "wasm")]
pub struct Clip {
    pub source: Option<crate::audio::AudioInputSpec>,
    /// Milliseconds in.
    pub at: u64,
    pub playing: bool,
    pub muted: bool,
    pub rate: f32,
    pub looped: bool,
}

/// `on` does, on the app's own player, what is chosen from the browser's menu.
#[cfg(target_family = "wasm")]
pub fn video<E: InteractiveElement>(el: E, clip: Clip, on: impl Fn(Said, &mut gpui::Window, &mut gpui::App) + 'static) -> E {
    use futures::StreamExt as _;
    thread_local!(static READ: std::cell::Cell<Option<web_time::Instant>> = const { std::cell::Cell::new(None) });
    let Clip { source, at, playing, muted, rate, looped } = clip;
    let Some(source) = source else { return el };
    let again = source.clone();
    let on = std::rc::Rc::new(on);
    // Idle bytes are let go: read back before the press can come.
    el.on_mouse_move(move |_, _, _| {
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
        let (tx, mut rx) = futures::channel::mpsc::unbounded();
        let on = on.clone();
        // A streamed clip's element can't play alongside, so pause: the menu's "Play" is then true.
        if playing && matches!(src, VideoSource::Url(_)) {
            let _ = tx.unbounded_send(Said::Play(false));
        }
        window
            .spawn(cx, async move |cx| {
                while let Some(said) = rx.next().await {
                    if cx.update(|window, cx| on(said, window, cx)).is_err() {
                        break;
                    }
                }
            })
            .detach();
        let tell = Box::new(move |said| {
            let _ = tx.unbounded_send(said);
        });
        offer(Under::Video(Box::new(Video { src, at, playing, muted, rate, looped, on: tell })));
    })
}

/// With text selected, a press on nothing in particular is about the selection, as on any page.
#[cfg(target_family = "wasm")]
pub fn answer_for_selection() {
    gpui_web::native_menu::set_elsewhere(|| crate::select::text().map(Under::Text));
}
