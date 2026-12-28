//! Media Foundation behind call video: the graphics card's encoder, and Windows' own H.264
//! decoder on that card (DXVA).

use std::collections::VecDeque;
use std::ffi::c_void;
use std::mem::ManuallyDrop;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use vector_core::calls::h264::{Coded, Hardware, HardwareEncoders};
use vector_core::calls::wire::VideoKind;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Multithread,
};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize};
use windows::core::Interface;

use super::{Decoder, Shown, yuv};
use crate::capture::replay::{Frame, mf_enc::Encoder};

pub const ENCODERS: Option<HardwareEncoders> = Some(HardwareEncoders { open, align: 2 });

/// How long the encoder may take to ask for its first picture, and any other.
const WAKE: Duration = Duration::from_millis(200);
const ROOM: Duration = Duration::from_millis(5);

fn open(_: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Option<Box<dyn Hardware>> {
    let enc = Encoder::for_call(size, kbps, fps)?;
    log::info!("[video] {}x{} encodes in hardware", size.0, size.1); // i18n-exempt: developer log
    Some(Box::new(Encode { enc, done: Vec::new(), wait: WAKE }))
}

struct Encode {
    enc: Encoder,
    done: Vec<Frame>,
    wait: Duration,
}

// SAFETY: the call's video thread opens, drives and drops it; it never moves to another.
unsafe impl Send for Encode {}

impl Hardware for Encode {
    /// The frame rate is only a hint to these encoders, which go by the pictures' own times.
    fn set_rate(&mut self, kbps: u32, _: u32) -> bool {
        self.enc.set_rate(kbps)
    }

    fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()> {
        let wait = std::mem::replace(&mut self.wait, ROOM);
        self.enc.offer(pic, ts_us, key, wait, &mut self.done).ok_or(())
    }

    fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()> {
        if !self.enc.collect(&mut self.done) {
            return Err(());
        }
        if self.done.is_empty() {
            return Ok(None);
        }
        let f = self.done.remove(0);
        if f.data.starts_with(&[0, 0, 1]) {
            out.push(0);
        }
        out.extend_from_slice(&f.data);
        Ok(Some(Coded { ts_us: f.at_us, key: f.key }))
    }
}

/// The card's decoding device, one for every picture on a call: each costs tens of megabytes.
struct Card(IMFDXGIDeviceManager);

// SAFETY: a device manager is made to be shared across threads, over a device told to expect it.
unsafe impl Send for Card {}
unsafe impl Sync for Card {}

fn card() -> Option<Arc<Card>> {
    static SHARED: Mutex<Weak<Card>> = Mutex::new(Weak::new());
    let mut shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(card) = shared.upgrade() {
        return Some(card);
    }
    // SAFETY: a new device and a manager over it, both owned by what is returned.
    let card = unsafe {
        let mut dev = None;
        let flags = D3D11_CREATE_DEVICE_VIDEO_SUPPORT | D3D11_CREATE_DEVICE_BGRA_SUPPORT;
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), flags, None, D3D11_SDK_VERSION, Some(&mut dev), None, None).ok()?;
        let dev = dev?;
        let _ = dev.cast::<ID3D11Multithread>().ok()?.SetMultithreadProtected(true);
        let (mut token, mut manager) = (0u32, None);
        MFCreateDXGIDeviceManager(&mut token, &mut manager).ok()?;
        let manager = manager?;
        manager.ResetDevice(&dev, token).ok()?;
        Arc::new(Card(manager))
    };
    *shared = Arc::downgrade(&card);
    Some(card)
}

/// Media Foundation and COM, held up on this thread for as long as a decoder lives.
struct Started {
    com: bool,
}

impl Started {
    fn new() -> Option<Self> {
        // SAFETY: balanced by the drop, on the same thread.
        unsafe {
            let started = Self { com: CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
            if MFStartup(MF_VERSION, MFSTARTUP_LITE).is_err() {
                if started.com {
                    CoUninitialize();
                }
                std::mem::forget(started);
                return None;
            }
            Some(started)
        }
    }
}

impl Drop for Started {
    fn drop(&mut self) {
        // SAFETY: balances `new`, on the same thread.
        unsafe {
            let _ = MFShutdown();
            if self.com {
                CoUninitialize();
            }
        }
    }
}

struct Decode {
    mft: IMFTransform,
    size: (usize, usize),
    /// Rows of luma the decoder lays out, where they are more than are shown.
    rows: usize,
    done: VecDeque<Shown>,
    _card: Arc<Card>,
    _started: Started,
}

// SAFETY: as `Encode`.
unsafe impl Send for Decode {}

pub fn decoder(size: (usize, usize)) -> Option<Box<dyn Decoder>> {
    let started = Started::new()?;
    let card = card()?;
    // SAFETY: a transform of our own, driven only from this thread.
    unsafe {
        let mft: IMFTransform = CoCreateInstance(&CLSID_MSH264DecoderMFT, None, CLSCTX_INPROC_SERVER).ok()?;
        let attrs = mft.GetAttributes().ok()?;
        if attrs.GetUINT32(&MF_SA_D3D11_AWARE).unwrap_or(0) == 0 {
            return None;
        }
        // Without it the decoder keeps pictures to put them in an order a call never changes.
        attrs.SetUINT32(&MF_LOW_LATENCY, 1).ok()?;
        mft.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, card.0.as_raw() as usize).ok()?;
        let input = MFCreateMediaType().ok()?;
        input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).ok()?;
        input.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264).ok()?;
        input.SetUINT64(&MF_MT_FRAME_SIZE, ((size.0 as u64) << 32) | size.1 as u64).ok()?;
        input.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).ok()?;
        mft.SetInputType(0, &input, 0).ok()?;
        let mut d = Decode { mft, size, rows: size.1, done: VecDeque::new(), _card: card, _started: started };
        d.settle()?;
        d.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0).ok()?;
        d.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0).ok()?;
        Some(Box::new(d))
    }
}

impl Decode {
    /// Takes NV12 out, at the size the decoder now names.
    unsafe fn settle(&mut self) -> Option<()> {
        unsafe {
            let nv12 = (0..).map_while(|i| self.mft.GetOutputAvailableType(0, i).ok()).find(|t| t.GetGUID(&MF_MT_SUBTYPE).is_ok_and(|g| g == MFVideoFormat_NV12))?;
            self.mft.SetOutputType(0, &nv12, 0).ok()?;
            let coded = nv12.GetUINT64(&MF_MT_FRAME_SIZE).ok()?;
            self.rows = ((coded & 0xFFFF_FFFF) as usize).max(self.size.1);
            Some(())
        }
    }

    unsafe fn drain(&mut self) -> Result<(), String> {
        loop {
            let mut buf = [MFT_OUTPUT_DATA_BUFFER { dwStreamID: 0, pSample: ManuallyDrop::new(None), dwStatus: 0, pEvents: ManuallyDrop::new(None) }];
            let mut status = 0u32;
            let r = unsafe { self.mft.ProcessOutput(0, &mut buf, &mut status) };
            let [b] = buf;
            let sample = ManuallyDrop::into_inner(b.pSample);
            drop(ManuallyDrop::into_inner(b.pEvents));
            match r {
                Ok(()) => {
                    let pic = sample.and_then(|s| unsafe { self.read(&s) }).ok_or("a picture not on the card")?; // i18n-exempt: developer error
                    self.done.push_back(pic);
                }
                Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(()),
                Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => unsafe { self.settle() }.ok_or("no NV12 out")?, // i18n-exempt: developer error
                Err(e) => return Err(e.to_string()),
            }
        }
    }

    /// None for a picture that isn't in the card's memory: Windows decoded it in software, which
    /// OpenH264 does as well.
    unsafe fn read(&self, s: &IMFSample) -> Option<Shown> {
        let (w, h) = self.size;
        unsafe {
            let buf = s.GetBufferByIndex(0).ok()?;
            buf.cast::<IMFDXGIBuffer>().ok()?;
            let flat = buf.cast::<IMF2DBuffer>().ok()?;
            let (mut base, mut pitch) = (std::ptr::null_mut(), 0i32);
            flat.Lock2D(&mut base, &mut pitch).ok()?;
            let stride = pitch.max(0) as usize;
            let bgra = (!base.is_null() && stride >= w).then(|| {
                // SAFETY: mapped until the unlock: `rows` of luma, then half as many of chroma.
                let pic = std::slice::from_raw_parts(base.cast_const(), stride * (self.rows + h / 2));
                yuv::nv12_to_bgra(pic, &pic[stride * self.rows..], (stride, stride), w, h)
            });
            let _ = flat.Unlock2D();
            Some(Shown { ts_us: (s.GetSampleTime().ok()?.max(0) / 10) as u64, w, h, bgra: bgra? })
        }
    }
}

impl Decoder for Decode {
    fn push(&mut self, au: &[u8], ts_us: u64, key: bool) -> Result<(), String> {
        // SAFETY: this thread's transform; the lock spans only the copy.
        unsafe {
            let sample = || -> windows::core::Result<IMFSample> {
                let buf = MFCreateMemoryBuffer(au.len() as u32)?;
                let mut ptr = std::ptr::null_mut();
                buf.Lock(&mut ptr, None, None)?;
                std::ptr::copy_nonoverlapping(au.as_ptr(), ptr, au.len());
                buf.Unlock()?;
                buf.SetCurrentLength(au.len() as u32)?;
                let s = MFCreateSample()?;
                s.AddBuffer(&buf)?;
                s.SetSampleTime(ts_us as i64 * 10)?;
                if key {
                    s.SetUINT32(&MFSampleExtension_CleanPoint, 1)?;
                }
                Ok(s)
            }()
            .map_err(|e| e.to_string())?;
            self.mft.ProcessInput(0, &sample, 0).map_err(|e| e.to_string())?;
            self.drain()
        }
    }

    fn pull(&mut self) -> Result<Option<Shown>, String> {
        Ok(self.done.pop_front())
    }
}

impl Drop for Decode {
    fn drop(&mut self) {
        // SAFETY: this thread's transform, let go of the card before the card goes.
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, std::ptr::null::<c_void>() as usize);
        }
    }
}
