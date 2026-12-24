//! The camera and screen on the web: the page captures and encodes them (`web/video.js`), so a
//! capture here is only the handle that ends it.

use std::sync::mpsc::Sender;

use vector_core::calls::wire::VideoKind;

use super::In;
use super::webjs;

pub struct Capture {
    release: Option<Box<dyn FnOnce() + Send>>,
}

impl Drop for Capture {
    fn drop(&mut self) {
        if let Some(release) = self.release.take() {
            release();
        }
    }
}

fn handle(id: u32) -> Capture {
    Capture { release: Some(Box::new(move || webjs::close(id))) }
}

/// Opens at once; a refused or ended camera arrives later as a lost source.
pub fn open(kind: VideoKind, _to: Sender<In>) -> Result<Capture, String> {
    if !webjs::supported() {
        return Err(crate::t::call_camera_failed().to_string());
    }
    Ok(handle(webjs::camera(kind.index() as u32)))
}

/// The rear camera for reading codes: its pictures go to `to` until the capture drops.
pub fn open_back(kind: VideoKind, to: Sender<In>) -> Result<Capture, String> {
    let id = webjs::scan();
    if id == 0 {
        return Err(crate::t::call_camera_failed().to_string());
    }
    wasm_bindgen_futures::spawn_local(async move {
        loop {
            let Ok(got) = wasm_bindgen_futures::JsFuture::from(webjs::next_scan(id)).await else { return };
            if got.is_undefined() {
                return;
            }
            if got.is_null() {
                continue;
            }
            if got.as_bool() == Some(false) {
                let _ = to.send(In::SourceLost(kind));
                return;
            }
            let (w, h) = (webjs::num(&got, "w") as usize, webjs::num(&got, "h") as usize);
            let rgba = webjs::bytes(&got, "data");
            if let Some(pic) = super::yuv::I420::from_rgb(&rgba, w, h, w * 4, 4, false)
                && to.send(In::Frame { kind, pic: std::sync::Arc::new(pic), ts_us: super::clock_us() }).is_err()
            {
                return;
            }
        }
    });
    Ok(handle(id))
}

pub mod screen {
    use super::*;

    pub static FPS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(15);

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Target {
        Monitor(u32),
        Window(u32),
    }

    impl Target {
        pub fn asks(self) -> bool {
            false
        }
    }

    pub struct Source {
        pub target: Target,
        pub name: String,
        pub thumb: Option<(u32, u32, Vec<u8>)>,
        pub sound: vector_core::calls::share::ShareSource,
    }

    /// The browser lists what can be shared in its own picker.
    pub fn sources() -> Result<Vec<Source>, String> {
        Ok(Vec::new())
    }

    /// Must run inside the tap: the browser offers its picker only on a user's gesture.
    pub fn open(_target: Target, _to: Sender<In>) -> Result<Option<Capture>, String> {
        if !webjs::supported() {
            return Err(crate::t::call_screen_failed().to_string());
        }
        Ok(Some(handle(webjs::screen(VideoKind::Screen.index() as u32))))
    }
}
