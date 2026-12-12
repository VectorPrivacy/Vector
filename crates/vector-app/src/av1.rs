//! AV1 through rav1d (the Rust port of dav1d): AVIF pictures, AVIF sequences and AV1 video.

use rav1d::include::dav1d::data::Dav1dData;
use rav1d::include::dav1d::dav1d::{Dav1dContext, Dav1dSettings};
use rav1d::include::dav1d::headers::{
    DAV1D_PIXEL_LAYOUT_I400, DAV1D_PIXEL_LAYOUT_I420, DAV1D_PIXEL_LAYOUT_I422, DAV1D_PIXEL_LAYOUT_I444,
};
use rav1d::include::dav1d::picture::Dav1dPicture;
use rav1d::src::lib as d;
use std::mem::MaybeUninit;
use std::ptr::NonNull;

#[cfg(not(target_family = "wasm"))]
const EAGAIN: i32 = -(libc::EAGAIN);
/// rav1d's wasm libc stand-in uses Linux's number.
#[cfg(target_family = "wasm")]
const EAGAIN: i32 = -11;

/// A decoded picture: the decoder's own buffers, released on drop.
pub struct Picture(Dav1dPicture);

impl Drop for Picture {
    fn drop(&mut self) {
        // SAFETY: a picture `dav1d_get_picture` filled, released once.
        unsafe { d::dav1d_picture_unref(Some(NonNull::from(&mut self.0))) }
    }
}

// SAFETY: its buffers are reference counted atomically and never written once out.
unsafe impl Send for Picture {}

impl Picture {
    pub fn width(&self) -> usize {
        self.0.p.w.max(0) as usize
    }

    pub fn height(&self) -> usize {
        self.0.p.h.max(0) as usize
    }

    /// The timestamp its data was sent with.
    pub fn timestamp(&self) -> i64 {
        self.0.m.timestamp
    }

    /// 8, 10 or 12.
    pub fn depth(&self) -> u8 {
        self.0.p.bpc as u8
    }

    /// Chroma subsampling as shifts; None for grey.
    pub fn shift(&self) -> Option<(u8, u8)> {
        match self.0.p.layout {
            DAV1D_PIXEL_LAYOUT_I420 => Some((1, 1)),
            DAV1D_PIXEL_LAYOUT_I422 => Some((1, 0)),
            DAV1D_PIXEL_LAYOUT_I444 => Some((0, 0)),
            _ => None,
        }
    }

    pub fn grey(&self) -> bool {
        self.0.p.layout == DAV1D_PIXEL_LAYOUT_I400
    }

    /// The sequence header's matrix coefficients and range.
    pub fn signalled(&self) -> (Option<u16>, Option<bool>) {
        // SAFETY: the header lives as long as the picture holds its reference.
        let Some(seq) = self.0.seq_hdr.map(|s| unsafe { s.as_ref() }) else { return (None, None) };
        let m = seq.mtrx as u16;
        ((m != 2).then_some(m), Some(seq.color_range != 0))
    }

    /// Plane `i` (0 luma, 1 and 2 chroma) and its stride in bytes: samples are one byte at
    /// depth 8, else two in native order.
    pub fn plane(&self, i: usize) -> Option<(&[u8], usize)> {
        let ptr = self.0.data.get(i).copied().flatten()?;
        let (rows, stride) = match i {
            0 => (self.height(), self.0.stride[0]),
            _ => {
                let (_, sy) = self.shift()?;
                (self.height().div_ceil(1 << sy), self.0.stride[1])
            }
        };
        if stride <= 0 || rows == 0 {
            return None;
        }
        let stride = stride as usize;
        // SAFETY: dav1d's allocator gives every plane `stride * rows` bytes, held by the picture.
        Some((unsafe { std::slice::from_raw_parts(ptr.as_ptr() as *const u8, stride * rows) }, stride))
    }
}

/// A grey picture's stand-in chroma: one neutral sample at its depth, read for every pixel.
fn neutral(depth: u8) -> &'static [u8] {
    match depth {
        8 => &[128, 128],
        10 => &[0x00, 0x02],
        _ => &[0x00, 0x08],
    }
}

impl Picture {
    /// Its planes for the YUV converter; a grey picture reads a neutral chroma everywhere.
    pub fn yuv(&self) -> Option<crate::yuv::Yuv<'_>> {
        use crate::yuv::{Depth, Plane, Yuv};
        let depth = match self.depth() {
            8 => Depth::U8,
            d @ (10 | 12) => Depth::Low(d),
            _ => return None,
        };
        let (y, ys) = self.plane(0)?;
        let (u, v, shift) = match self.shift() {
            Some(shift) => {
                let (u, us) = self.plane(1)?;
                let (v, vs) = self.plane(2)?;
                (Plane { data: u, stride: us }, Some(Plane { data: v, stride: vs }), shift)
            }
            // Every chroma lookup lands on sample 0 of a one-sample plane.
            None => {
                let n = neutral(self.depth());
                (Plane { data: n, stride: 0 }, Some(Plane { data: n, stride: 0 }), (31, 31))
            }
        };
        let (matrix, full) = self.signalled();
        Some(Yuv {
            w: self.width(),
            h: self.height(),
            y: Plane { data: y, stride: ys },
            u,
            v,
            shift,
            depth,
            full_range: full.unwrap_or(false),
            bt709: matches!(matrix, Some(1 | 9 | 10)) || (matrix.is_none() && self.height() >= 720),
        })
    }
}

/// One AV1 stream's decoder. Data is copied in, so a caller's buffer need not outlive a call.
pub struct Decoder {
    ctx: Option<Dav1dContext>,
    /// Data dav1d refused while its output queue was full, sent again once a picture leaves.
    pending: Option<Dav1dData>,
    /// A call panicked: the context is in no known state, so it is never touched again (leaked
    /// rather than closed).
    dead: bool,
}

/// Runs a dav1d call, catching a panic a damaged stream drove it into.
fn guarded<T>(dead: &mut bool, f: impl FnOnce() -> T) -> Option<T> {
    if *dead {
        return None;
    }
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok();
    *dead = r.is_none();
    r
}

// SAFETY: the context is only touched through `&mut self`; rav1d's own threads synchronise inside.
unsafe impl Send for Decoder {}

impl Drop for Decoder {
    fn drop(&mut self) {
        if self.dead {
            std::mem::forget(self.pending.take());
            return;
        }
        if let Some(mut p) = self.pending.take() {
            // SAFETY: data `dav1d_data_create` made and dav1d never took.
            unsafe { d::dav1d_data_unref(Some(NonNull::from(&mut p))) };
        }
        let ctx = &mut self.ctx;
        // SAFETY: a context from `dav1d_open`, closed once.
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { d::dav1d_close(Some(NonNull::from(ctx))) }));
    }
}

impl Decoder {
    /// `threads` 0 for one per core. `delay` frames may be in flight at once: 1 for a still,
    /// whose picture should come out as soon as its data is in.
    pub fn new(threads: usize, delay: usize) -> Option<Decoder> {
        let mut s = MaybeUninit::<Dav1dSettings>::uninit();
        // SAFETY: `dav1d_default_settings` writes every field.
        let mut s = unsafe {
            d::dav1d_default_settings(NonNull::new_unchecked(s.as_mut_ptr()));
            s.assume_init()
        };
        // The browser's threads can't be spawned from here: rav1d decodes on the caller's.
        let (threads, delay) = if cfg!(target_family = "wasm") { (1, 1) } else { (threads, delay) };
        s.n_threads = threads.min(64) as i32;
        s.max_frame_delay = delay.min(8) as i32;
        // A few bytes can claim any canvas.
        s.frame_size_limit = 16384 * 16384;
        // A logger whose cookie and callback are both None: dav1d stays quiet.
        // SAFETY: the logger is two nullable pointers, for which all zeroes is None.
        unsafe { std::ptr::write_bytes(std::ptr::addr_of_mut!(s.logger) as *mut u8, 0, std::mem::size_of_val(&s.logger)) };
        let mut ctx = None;
        // SAFETY: both pointers are to locals that outlive the call.
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            d::dav1d_open(Some(NonNull::from(&mut ctx)), Some(NonNull::from(&mut s)))
        }))
        .ok()?;
        (r.0 == 0 && ctx.is_some()).then_some(Decoder { ctx, pending: None, dead: false })
    }

    /// Queues one temporal unit. None when dav1d rejects it.
    pub fn send(&mut self, data: &[u8]) -> Option<()> {
        self.send_at(data, i64::MIN)
    }

    /// `send`, with a timestamp its picture carries out.
    pub fn send_at(&mut self, data: &[u8], ts: i64) -> Option<()> {
        if data.is_empty() {
            return Some(());
        }
        // A unit still waiting must go first.
        if self.pending.is_some() {
            return None;
        }
        // SAFETY: an all-zero Dav1dData is the empty value dav1d expects to be filled.
        let mut buf: Dav1dData = unsafe { std::mem::zeroed() };
        // SAFETY: `buf` is a local; the returned pointer has `data.len()` writable bytes.
        unsafe {
            let p = d::dav1d_data_create(Some(NonNull::from(&mut buf)), data.len());
            if p.is_null() {
                return None;
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
        }
        buf.m.timestamp = ts;
        self.pending = Some(buf);
        self.push()
    }

    /// Sends what is pending; None on a decode error.
    fn push(&mut self) -> Option<()> {
        let ctx = self.ctx;
        let Some(buf) = self.pending.as_mut() else { return Some(()) };
        // SAFETY: an open context and data it may consume in part.
        let r = guarded(&mut self.dead, || unsafe { d::dav1d_send_data(ctx, Some(NonNull::from(&mut *buf))) })?;
        match r.0 {
            0 if buf.sz == 0 => {
                self.pending = None;
                Some(())
            }
            0 | EAGAIN => Some(()),
            _ => {
                let mut p = self.pending.take()?;
                // SAFETY: the data dav1d refused, released once.
                unsafe { d::dav1d_data_unref(Some(NonNull::from(&mut p))) };
                None
            }
        }
    }

    /// Whether a call panicked.
    #[cfg(test)]
    pub fn dead(&self) -> bool {
        self.dead
    }

    /// Whether data is still waiting to go in.
    pub fn waiting(&self) -> bool {
        self.pending.is_some()
    }

    /// The next picture out. `Ok(None)` when dav1d wants more data first (or, once everything is
    /// sent, when it has nothing left), `Err` on a decode error.
    pub fn picture(&mut self) -> Result<Option<Picture>, ()> {
        let mut out = MaybeUninit::<Dav1dPicture>::zeroed();
        let ctx = self.ctx;
        // SAFETY: `out` is written on every return.
        let r = guarded(&mut self.dead, || unsafe { d::dav1d_get_picture(ctx, Some(NonNull::new_unchecked(out.as_mut_ptr()))) })
            .ok_or(())?;
        match r.0 {
            0 => {
                // SAFETY: filled by a successful call.
                let pic = Picture(unsafe { out.assume_init() });
                self.push().ok_or(())?;
                Ok(Some(pic))
            }
            EAGAIN => {
                if self.pending.is_some() {
                    self.push().ok_or(())?;
                }
                Ok(None)
            }
            _ => Err(()),
        }
    }

    /// The next picture, sending what is pending and draining frames still in flight: for a
    /// caller with no more data to give.
    pub fn drain(&mut self) -> Option<Picture> {
        // dav1d drains on the second ask in a row with nothing sent between.
        let mut idle = 0;
        for _ in 0..256 {
            match self.picture() {
                Ok(Some(p)) => return Some(p),
                Ok(None) if self.pending.is_some() => idle = 0,
                Ok(None) if idle < 1 => idle += 1,
                _ => return None,
            }
        }
        None
    }

    /// Drops every frame in flight, for a seek.
    pub fn flush(&mut self) {
        if let Some(mut p) = self.pending.take() {
            // SAFETY: data dav1d never took, released once.
            unsafe { d::dav1d_data_unref(Some(NonNull::from(&mut p))) };
        }
        if let Some(c) = self.ctx {
            // SAFETY: an open context.
            guarded(&mut self.dead, || unsafe { d::dav1d_flush(c) });
        }
    }
}

/// A whole AV1 picture from one temporal unit, for a still.
#[cfg(feature = "bench")]
pub fn still(data: &[u8], threads: usize) -> Option<Picture> {
    let mut dec = Decoder::new(threads, 1)?;
    dec.send(data)?;
    loop {
        match dec.picture() {
            Ok(Some(p)) => return Some(p),
            Ok(None) if dec.waiting() => continue,
            Ok(None) => return dec.drain(),
            Err(()) => return None,
        }
    }
}
