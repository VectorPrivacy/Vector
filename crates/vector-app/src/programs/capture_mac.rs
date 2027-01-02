//! A program's window through ScreenCaptureKit: the window server's composited copy of its
//! pixels and its app's sound, so the game's process is never opened. Needs the Screen Recording
//! permission. The overlay is a window of its own, so it never shows in a capture.

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_core_media::{CMSampleBuffer, CMTime};
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow, CVPixelBufferGetHeight, CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferUnlockBaseAddress,
};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_foundation::NSError;
use objc2_screen_capture_kit::{SCContentFilter, SCShareableContent, SCStream, SCStreamConfiguration, SCStreamOutput, SCStreamOutputType, SCWindow};

use crate::capture::replay::Replay;

/// A picture read out of a frame: BGRA rows `stride` bytes apart.
pub struct Picture {
    pub bgra: Vec<u8>,
    pub w: usize,
    pub h: usize,
    pub stride: usize,
}

enum Sink {
    Replay(Arc<Replay>),
    Once(Mutex<Option<mpsc::Sender<Picture>>>),
    /// Each frame's pixel buffer, as the window server made it, on ScreenCaptureKit's queue.
    Tap(Box<dyn Fn(CFRetained<CVPixelBuffer>) + Send + Sync>),
}

struct Ivars {
    sink: Sink,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = AnyThread]
    #[name = "VectorProgramCapture"]
    #[ivars = Ivars]
    struct Output;

    unsafe impl NSObjectProtocol for Output {}

    unsafe impl SCStreamOutput for Output {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        #[allow(non_snake_case)]
        unsafe fn stream_didOutputSampleBuffer_ofType(&self, _stream: &SCStream, sample: &CMSampleBuffer, kind: SCStreamOutputType) {
            match (&self.ivars().sink, kind) {
                (Sink::Replay(r), SCStreamOutputType::Screen) => {
                    if r.wants()
                        && let Some(p) = unsafe { picture(sample, |len| r.buffer(len)) }
                    {
                        r.push_bgra(p.bgra, p.w, p.h, p.stride);
                    }
                }
                (Sink::Replay(r), SCStreamOutputType::Audio) => {
                    if let Some((rate, channels, f)) = unsafe { vector_media::calls::share_native::pcm_of(sample) } {
                        r.push_audio(0, rate, &stereo(&f, channels));
                    }
                }
                (Sink::Once(tx), SCStreamOutputType::Screen) => {
                    let Ok(mut tx) = tx.lock() else { return };
                    // An idle frame carries no picture: the next one answers.
                    if tx.is_some()
                        && let Some(p) = unsafe { picture(sample, |len| vec![0; len]) }
                        && let Some(tx) = tx.take()
                    {
                        let _ = tx.send(p);
                    }
                }
                (Sink::Tap(f), SCStreamOutputType::Screen) => {
                    // An idle frame carries no picture.
                    if let Some(pb) = unsafe { sample.image_buffer() } {
                        f(pb);
                    }
                }
                _ => {}
            }
        }
    }
);

impl Output {
    fn new(sink: Sink) -> Retained<Self> {
        let this = Self::alloc().set_ivars(Ivars { sink });
        // SAFETY: NSObject's init on a freshly allocated instance.
        unsafe { msg_send![super(this), init] }
    }
}

/// The frame's picture, copied into a buffer from `alloc`. None for frames without one.
unsafe fn picture(sample: &CMSampleBuffer, alloc: impl FnOnce(usize) -> Vec<u8>) -> Option<Picture> {
    let pb = unsafe { sample.image_buffer() }?;
    let (w, h) = (CVPixelBufferGetWidth(&pb), CVPixelBufferGetHeight(&pb));
    if w == 0 || h == 0 {
        return None;
    }
    // SAFETY: a live buffer, unlocked below.
    if unsafe { CVPixelBufferLockBaseAddress(&pb, CVPixelBufferLockFlags::ReadOnly) } != 0 {
        return None;
    }
    let base = CVPixelBufferGetBaseAddress(&pb);
    let stride = CVPixelBufferGetBytesPerRow(&pb);
    let out = (!base.is_null()).then(|| {
        let mut bgra = alloc(w * h * 4);
        for y in 0..h {
            // SAFETY: row `y` of a mapped buffer `stride` bytes a row, `w * 4` of them pixels.
            let row = unsafe { std::slice::from_raw_parts((base as *const u8).add(y * stride), w * 4) };
            bgra[y * w * 4..(y + 1) * w * 4].copy_from_slice(row);
        }
        Picture { bgra, w, h, stride: w * 4 }
    });
    // SAFETY: locked above.
    unsafe { CVPixelBufferUnlockBaseAddress(&pb, CVPixelBufferLockFlags::ReadOnly) };
    out
}

/// Interleaved stereo i16 from interleaved f32 of one or two channels.
fn stereo(f: &[f32], channels: u8) -> Vec<i16> {
    let q = |s: f32| (s.clamp(-1., 1.) * 32767.) as i16;
    if channels == 1 { f.iter().flat_map(|&s| [q(s), q(s)]).collect() } else { f.iter().map(|&s| q(s)).collect() }
}

/// A retained object crossing a channel between our own threads.
struct Carried<T>(T);
// SAFETY: only handed from ScreenCaptureKit's completion queue to the thread waiting on it.
unsafe impl<T> Send for Carried<T> {}

/// The window `id` as ScreenCaptureKit lists it. The first ask raises the permission prompt.
fn window(id: u32) -> Result<Retained<SCWindow>, String> {
    let (tx, rx) = mpsc::channel::<Carried<Result<Retained<SCShareableContent>, String>>>();
    let handler = RcBlock::new(move |content: *mut SCShareableContent, error: *mut NSError| {
        let result = if content.is_null() {
            // SAFETY: an error ScreenCaptureKit handed us, alive for this call.
            Err(if error.is_null() { "no shareable content".to_string() } else { unsafe { (*error).localizedDescription().to_string() } }) // i18n-exempt: log only
        } else {
            // SAFETY: a live object ScreenCaptureKit handed us.
            unsafe { Retained::retain(content) }.ok_or_else(|| "no shareable content".to_string()) // i18n-exempt: log only
        };
        let _ = tx.send(Carried(result));
    });
    // SAFETY: the handler is called once, on ScreenCaptureKit's queue.
    unsafe { SCShareableContent::getShareableContentWithCompletionHandler(&handler) };
    let content = rx.recv_timeout(Duration::from_secs(30)).map_err(|_| "screen recording not permitted".to_string())?.0?; // i18n-exempt: log only
    // SAFETY: reading the list ScreenCaptureKit gave us.
    unsafe { content.windows().iter().find(|w| w.windowID() == id).ok_or_else(|| "window not capturable".to_string()) } // i18n-exempt: log only
}

/// A capture running: stopped when dropped.
pub struct Capture {
    stream: Retained<SCStream>,
    config: Retained<SCStreamConfiguration>,
    _output: Retained<Output>,
}

// SAFETY: ScreenCaptureKit drives these from its own queues; we only start and stop them.
unsafe impl Send for Capture {}

impl Capture {
    /// Captures `area` at `size` pixels from the next frame on, without restarting.
    pub fn retarget(&self, area: Area, size: (usize, usize)) {
        // SAFETY: a configuration this capture owns, handed back to its running stream.
        unsafe {
            self.config.setSourceRect(CGRect::new(CGPoint::new(0., area.top), CGSize::new(area.w, area.h)));
            self.config.setWidth(size.0);
            self.config.setHeight(size.1);
            self.stream.updateConfiguration_completionHandler(&self.config, None);
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        // SAFETY: stopping a stream we started; the reply isn't waited on.
        unsafe { self.stream.stopCaptureWithCompletionHandler(None) };
    }
}

/// The part of a window to capture, in points from its top-left: the game's content.
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub top: f64,
    pub w: f64,
    pub h: f64,
}

/// Starts capturing `area` of window `id` into `sink` at `size` pixels and up to `fps`, with its
/// app's sound when `audio`. Blocks until the stream runs: call off the main thread.
fn start(id: u32, area: Area, size: (usize, usize), fps: u32, audio: bool, sink: Sink) -> Result<Capture, String> {
    let win = window(id)?;
    // SAFETY: plain ScreenCaptureKit setup on objects we own.
    let (stream, config, output) = unsafe {
        let filter = SCContentFilter::initWithDesktopIndependentWindow(SCContentFilter::alloc(), &win);
        let config = SCStreamConfiguration::new();
        config.setSourceRect(CGRect::new(CGPoint::new(0., area.top), CGSize::new(area.w, area.h)));
        config.setWidth(size.0);
        config.setHeight(size.1);
        config.setMinimumFrameInterval(CMTime::new(1, fps.clamp(1, 60) as i32));
        config.setPixelFormat(u32::from_be_bytes(*b"BGRA"));
        config.setShowsCursor(false);
        if audio {
            config.setCapturesAudio(true);
            config.setExcludesCurrentProcessAudio(true);
            config.setSampleRate(48_000);
            config.setChannelCount(2);
        }
        let output = Output::new(sink);
        let stream = SCStream::initWithFilter_configuration_delegate(SCStream::alloc(), &filter, &config, None);
        let out: &ProtocolObject<dyn SCStreamOutput> = ProtocolObject::from_ref(&*output);
        let queue = DispatchQueue::new("io.vectorapp.program-capture", None);
        stream.addStreamOutput_type_sampleHandlerQueue_error(out, SCStreamOutputType::Screen, Some(&queue)).map_err(|e| e.localizedDescription().to_string())?;
        if audio {
            stream.addStreamOutput_type_sampleHandlerQueue_error(out, SCStreamOutputType::Audio, Some(&queue)).map_err(|e| e.localizedDescription().to_string())?;
        }
        (stream, config, output)
    };
    let (tx, rx) = mpsc::channel::<Result<(), String>>();
    let done = RcBlock::new(move |error: *mut NSError| {
        // SAFETY: an error ScreenCaptureKit handed us, alive for this call.
        let _ = tx.send(if error.is_null() { Ok(()) } else { Err(unsafe { (*error).localizedDescription().to_string() }) });
    });
    // SAFETY: the handler is called once, on ScreenCaptureKit's queue.
    unsafe { stream.startCaptureWithCompletionHandler(Some(&done)) };
    rx.recv_timeout(Duration::from_secs(10)).map_err(|_| "capture did not start".to_string())??; // i18n-exempt: log only
    Ok(Capture { stream, config, _output: output })
}

/// Pixels of an area on a Retina display.
fn pixels(a: Area) -> (usize, usize) {
    ((a.w * 2.).round().max(2.) as usize, (a.h * 2.).round().max(2.) as usize)
}

/// A replay capture of window `id`, started on a thread of its own: held until dropped.
pub struct Held {
    slot: Arc<Mutex<(bool, Option<Capture>)>>,
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Ok(mut s) = self.slot.lock() {
            s.0 = true;
            s.1 = None;
        }
    }
}

/// Feeds `area` of window `id` into `replay` from now on, sound included (macOS 13+).
pub fn replay(id: u32, area: Area, replay: Arc<Replay>) -> Held {
    let slot = Arc::new(Mutex::new((false, None)));
    let spec = replay.spec();
    let (w, h) = pixels(area);
    let size = crate::capture::replay::fit(w, h, spec.max);
    let audio = objc2::runtime::AnyClass::get(c"SCStreamConfiguration").is_some_and(|c| c.instance_method(objc2::sel!(setCapturesAudio:)).is_some());
    let held = Held { slot: slot.clone() };
    let _ = std::thread::Builder::new().name("program-capture".into()).spawn(move || match start(id, area, size, spec.fps, audio, Sink::Replay(replay)) {
        Ok(c) => {
            if let Ok(mut s) = slot.lock()
                && !s.0
            {
                s.1 = Some(c);
            }
        }
        Err(e) => log::warn!("program replay capture failed: {e}"),
    });
    held
}

/// Calls `each` with every new frame of `area` of window `id` at `size` pixels, up to `fps` a
/// second and with no sound. Blocks until the stream runs: call off the main thread.
pub fn tap(id: u32, area: Area, size: (usize, usize), fps: u32, each: impl Fn(CFRetained<CVPixelBuffer>) + Send + Sync + 'static) -> Result<Capture, String> {
    start(id, area, size, fps, false, Sink::Tap(Box::new(each)))
}

/// One picture of `area` of window `id` at full size. Blocks: call off the main thread.
pub fn grab(id: u32, area: Area) -> Option<Picture> {
    let (tx, rx) = mpsc::channel();
    let capture = start(id, area, pixels(area), 30, false, Sink::Once(Mutex::new(Some(tx)))).map_err(|e| log::warn!("program screenshot failed: {e}")).ok()?;
    let picture = rx.recv_timeout(Duration::from_secs(3)).ok();
    drop(capture);
    picture
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mono_sound_doubles_into_both_channels_and_clips_at_full_scale() {
        assert_eq!(stereo(&[0.5, -2.], 1), vec![16383, 16383, -32767, -32767]);
        assert_eq!(stereo(&[1., -1.], 2), vec![32767, -32767]);
    }
}
