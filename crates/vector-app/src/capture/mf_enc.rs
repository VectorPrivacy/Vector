//! Hardware H.264 through Media Foundation: the graphics card's own encoder, fed NV12 either from
//! memory or as textures already on that card. None when there is no hardware encoder for it.

use std::mem::ManuallyDrop;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Direct3D11::{ID3D11Device, ID3D11Texture2D};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{
    CO_MTA_USAGE_COOKIE, COINIT_MULTITHREADED, CoDecrementMTAUsage, CoIncrementMTAUsage, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::System::Variant::{VARENUM, VARIANT, VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_BOOL, VT_UI4};
use windows::core::{GUID, Interface};

use super::{Frame, nals};

/// Longest wait for the encoder to take a picture before it is dropped.
const TAKE: Duration = Duration::from_millis(100);

/// Pictures between a call's keyframes, which it asks for itself: some drivers refuse no limit.
const CALL_GOP: u32 = 3000;

/// How far ahead of its rate a call's encoder may spend. Left to themselves drivers allow a second,
/// and what a lower rate then owes for is pictures not sent.
const CALL_BUFFER_MS: u32 = 200;

/// That, as the encoder is told it: for H.264, in bytes.
fn call_buffer(kbps: u32) -> VARIANT {
    ui4(kbps * CALL_BUFFER_MS / 8)
}

/// How long a call's encoder may take to ask for its first picture.
const WAKE: Duration = Duration::from_millis(500);

/// COM as an encoder's thread has it.
enum Com {
    /// The caller's own business.
    Theirs,
    /// Started on this thread, which the encoder never leaves.
    Thread,
    /// Held up for the whole process, for an encoder that is opened on one thread and used on another.
    Process(CO_MTA_USAGE_COOKIE),
}

impl Com {
    fn end(&self) {
        // SAFETY: balances the start this was made from, on the same thread where that matters.
        unsafe {
            match self {
                Com::Theirs => {}
                Com::Thread => CoUninitialize(),
                Com::Process(cookie) => {
                    let _ = CoDecrementMTAUsage(*cookie);
                }
            }
        }
    }
}

/// Media Foundation held up for as long as one encoder lives; released after the transform.
struct Started {
    com: Com,
}

impl Drop for Started {
    fn drop(&mut self) {
        // SAFETY: balances the startup this guard was made from.
        unsafe {
            let _ = MFShutdown();
        }
        self.com.end();
    }
}

pub struct Encoder {
    mft: IMFTransform,
    activate: IMFActivate,
    /// Set when pictures arrive as textures on the encoder's own device.
    _manager: Option<IMFDXGIDeviceManager>,
    /// Present for asynchronous transforms, which every hardware encoder is.
    events: Option<IMFMediaEventGenerator>,
    codec: Option<ICodecAPI>,
    ids: (u32, u32),
    size: (usize, usize),
    frame_100ns: i64,
    /// Pictures the encoder has asked for and not been given.
    need: u32,
    out_info: MFT_OUTPUT_STREAM_INFO,
    /// SPS and PPS in Annex B, for keyframes that come without them.
    headers: Vec<u8>,
    nv12: Vec<u8>,
    _started: Started,
}

fn ui4(v: u32) -> VARIANT {
    variant(VT_UI4, VARIANT_0_0_0 { ulVal: v })
}

fn boolean(v: bool) -> VARIANT {
    variant(VT_BOOL, VARIANT_0_0_0 { boolVal: windows::Win32::Foundation::VARIANT_BOOL(if v { -1 } else { 0 }) })
}

fn variant(vt: VARENUM, value: VARIANT_0_0_0) -> VARIANT {
    VARIANT {
        Anonymous: VARIANT_0 {
            Anonymous: ManuallyDrop::new(VARIANT_0_0 { vt, wReserved1: 0, wReserved2: 0, wReserved3: 0, Anonymous: value }),
        },
    }
}

impl Encoder {
    /// An encoder fed NV12 from memory, on this thread.
    pub fn new(size: (usize, usize), kbps: u32, fps: u32, gop_secs: f32) -> Option<Encoder> {
        // SAFETY: COM is started on this thread and released by `Started` on it.
        let com = if unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok() { Com::Thread } else { Com::Theirs };
        Encoder::start(com, None, size, kbps, fps, Some(gop_secs))
    }

    /// A call's: a constant rate, keyframes only when asked, and the profile every peer's decoder
    /// takes. Ready for its first picture, and fed with `offer` from whichever thread of the
    /// multithreaded apartment it is then given to.
    pub fn for_call(size: (usize, usize), kbps: u32, fps: u32) -> Option<Encoder> {
        // SAFETY: released by `Started`; it may be from any thread.
        let com = Com::Process(unsafe { CoIncrementMTAUsage() }.ok()?);
        let mut enc = Encoder::start(com, None, size, kbps, fps, None)?;
        // SAFETY: a transform no other thread has yet.
        (enc.events.is_none() || unsafe { enc.pump(Some(Instant::now() + WAKE), &mut Vec::new()) }).then_some(enc)
    }

    /// An encoder fed NV12 textures of `dev`'s, on whichever threads of the multithreaded
    /// apartment the caller serialises its calls from.
    pub fn on_gpu(dev: &ID3D11Device, size: (usize, usize), kbps: u32, fps: u32, gop_secs: f32) -> Option<Encoder> {
        Encoder::start(Com::Theirs, Some(dev), size, kbps, fps, Some(gop_secs))
    }

    /// `gop_secs` is replay's keyframe interval; None opens a call's encoder.
    fn start(com: Com, dev: Option<&ID3D11Device>, (w, h): (usize, usize), kbps: u32, fps: u32, gop_secs: Option<f32>) -> Option<Encoder> {
        // SAFETY: Media Foundation is started here and released by `Started`.
        let started = unsafe {
            if MFStartup(MF_VERSION, MFSTARTUP_LITE).is_err() {
                com.end();
                return None;
            }
            Started { com }
        };
        let fps = fps.clamp(1, 120);
        // SAFETY: a device manager over the caller's device, handed to the transform below.
        let (luid, manager) = match dev {
            Some(dev) => unsafe {
                let luid = dev.cast::<IDXGIDevice>().ok()?.GetAdapter().ok()?.GetDesc().ok()?.AdapterLuid;
                let (mut token, mut manager) = (0u32, None);
                MFCreateDXGIDeviceManager(&mut token, &mut manager).ok()?;
                let manager = manager?;
                manager.ResetDevice(dev, token).ok()?;
                (Some(luid), Some(manager))
            },
            None => (None, None),
        };
        let matrix = if manager.is_some() { MFVideoTransferMatrix_BT709 } else { MFVideoTransferMatrix_BT601 };
        for activate in hardware_encoders(luid) {
            // SAFETY: a transform activated here and used only under the caller's serialisation.
            if let Some(e) = unsafe { open(activate, manager.as_ref(), matrix, (w, h), kbps, fps, gop_secs) } {
                let (mft, activate, events, codec, ids, out_info, headers) = e;
                return Some(Encoder {
                    mft,
                    activate,
                    _manager: manager,
                    events,
                    codec,
                    ids,
                    size: (w, h),
                    frame_100ns: 10_000_000 / i64::from(fps),
                    need: 0,
                    out_info,
                    headers,
                    nv12: Vec::new(),
                    _started: started,
                });
            }
        }
        None
    }

    pub fn size(&self) -> (usize, usize) {
        self.size
    }

    /// One I420 picture in; whatever access units have come out since, into `out`.
    pub fn encode(&mut self, i420: &[u8], at_us: u64, key: bool, out: &mut Vec<Frame>) {
        let (w, h) = self.size;
        to_nv12(i420, w, h, &mut self.nv12);
        // SAFETY: the transform and its buffers are this thread's; the lock spans only the copy.
        if let Some(sample) = unsafe { self.sample(at_us) } {
            unsafe { self.submit(sample, key, out) };
        }
    }

    /// One NV12 texture of the encoder's device in; whatever access units have come out since,
    /// into `out`. The texture must not be drawn to again until a few more have gone in.
    pub fn encode_texture(&mut self, tex: &ID3D11Texture2D, at_us: u64, key: bool, out: &mut Vec<Frame>) {
        // SAFETY: a sample wrapping a texture of the device the encoder was given.
        unsafe {
            let Ok(buf) = MFCreateDXGISurfaceBuffer(&ID3D11Texture2D::IID, tex, 0, false) else { return };
            if let Ok(len) = buf.cast::<IMF2DBuffer>().and_then(|b| b.GetContiguousLength()) {
                let _ = buf.SetCurrentLength(len);
            }
            let Ok(s) = MFCreateSample() else { return };
            if s.AddBuffer(&buf).is_err() || s.SetSampleTime(at_us as i64 * 10).is_err() {
                return;
            }
            let _ = s.SetSampleDuration(self.frame_100ns);
            self.submit(s, key, out);
        }
    }

    /// One I420 picture of a call in, unless the encoder has no room for it within `wait`; what
    /// has come out by then, into `out`. None once the encoder has failed.
    pub fn offer(&mut self, i420: &[u8], at_us: u64, key: bool, wait: Duration, out: &mut Vec<Frame>) -> Option<bool> {
        let (w, h) = self.size;
        // SAFETY: the transform and its buffers are this thread's.
        unsafe {
            let until = Instant::now() + wait;
            while self.events.is_some() && self.need == 0 {
                if !self.pump(Some(until), out) {
                    return (Instant::now() >= until).then_some(false);
                }
            }
            to_nv12(i420, w, h, &mut self.nv12);
            let sample = self.sample(at_us)?;
            self.submit(sample, key, out);
        }
        Some(true)
    }

    /// Whatever access units have come out since, into `out`. False once the encoder has failed.
    pub fn collect(&mut self, out: &mut Vec<Frame>) -> bool {
        // SAFETY: this thread's transform.
        self.events.is_none() || unsafe { self.pump(None, out) }
    }

    /// A new bitrate from the next picture on, with no new stream: `named` to the encoder, which
    /// divides it by the frame rate it opened at, to come to `kbps`.
    pub fn set_rate(&mut self, named: u32, kbps: u32) -> bool {
        // SAFETY: this thread's transform.
        self.codec.as_ref().is_some_and(|c| unsafe {
            let _ = c.SetValue(&CODECAPI_AVEncCommonBufferSize, &call_buffer(kbps));
            c.SetValue(&CODECAPI_AVEncCommonMeanBitRate, &ui4(named * 1000)).is_ok()
        })
    }

    unsafe fn submit(&mut self, sample: IMFSample, key: bool, out: &mut Vec<Frame>) {
        unsafe {
            if key && let Some(c) = &self.codec {
                let _ = c.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &ui4(1));
            }
            if self.events.is_some() {
                let until = Instant::now() + TAKE;
                while self.need == 0 {
                    if !self.pump(Some(until), out) {
                        return;
                    }
                }
                if self.mft.ProcessInput(self.ids.0, &sample, 0).is_ok() {
                    self.need -= 1;
                }
                self.pump(None, out);
            } else {
                let mut taken = self.mft.ProcessInput(self.ids.0, &sample, 0);
                if taken.as_ref().is_err_and(|e| e.code() == MF_E_NOTACCEPTING) {
                    while self.pull(out) {}
                    taken = self.mft.ProcessInput(self.ids.0, &sample, 0);
                }
                if taken.is_ok() {
                    while self.pull(out) {}
                }
            }
        }
    }

    unsafe fn sample(&self, at_us: u64) -> Option<IMFSample> {
        unsafe {
            let buf = MFCreateMemoryBuffer(self.nv12.len() as u32).ok()?;
            let mut ptr = std::ptr::null_mut();
            buf.Lock(&mut ptr, None, None).ok()?;
            std::ptr::copy_nonoverlapping(self.nv12.as_ptr(), ptr, self.nv12.len());
            let _ = buf.Unlock();
            buf.SetCurrentLength(self.nv12.len() as u32).ok()?;
            let s = MFCreateSample().ok()?;
            s.AddBuffer(&buf).ok()?;
            s.SetSampleTime(at_us as i64 * 10).ok()?;
            s.SetSampleDuration(self.frame_100ns).ok()?;
            Some(s)
        }
    }

    /// Handles the encoder's events until it wants a picture or `until` passes (with `None`,
    /// until none are waiting). False once the encoder has failed or stopped.
    unsafe fn pump(&mut self, until: Option<Instant>, out: &mut Vec<Frame>) -> bool {
        let Some(events) = self.events.clone() else { return false };
        loop {
            // SAFETY: a no-wait read of this transform's own event queue.
            match unsafe { events.GetEvent(MF_EVENT_FLAG_NO_WAIT) } {
                Ok(ev) => match unsafe { ev.GetType() }.map(|t| MF_EVENT_TYPE(t as i32)) {
                    Ok(t) if t == METransformNeedInput => {
                        self.need += 1;
                        if until.is_some() {
                            return true;
                        }
                    }
                    Ok(t) if t == METransformHaveOutput => {
                        unsafe { self.pull(out) };
                    }
                    _ => {}
                },
                Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => match until {
                    Some(t) if Instant::now() < t => std::thread::sleep(Duration::from_millis(1)),
                    _ => return until.is_none(),
                },
                Err(_) => return false,
            }
        }
    }

    /// One access unit out, if one is ready: whether one was.
    unsafe fn pull(&mut self, out: &mut Vec<Frame>) -> bool {
        unsafe {
            let provides = self.out_info.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0) as u32 != 0;
            let mine = if provides {
                None
            } else {
                let len = self.out_info.cbSize.max((self.size.0 * self.size.1) as u32);
                let (Ok(s), Ok(b)) = (MFCreateSample(), MFCreateMemoryBuffer(len)) else { return false };
                if s.AddBuffer(&b).is_err() {
                    return false;
                }
                Some(s)
            };
            let mut buf = [MFT_OUTPUT_DATA_BUFFER { dwStreamID: self.ids.1, pSample: ManuallyDrop::new(mine), dwStatus: 0, pEvents: ManuallyDrop::new(None) }];
            let mut status = 0u32;
            let r = self.mft.ProcessOutput(0, &mut buf, &mut status);
            let [b] = buf;
            let sample = ManuallyDrop::into_inner(b.pSample);
            drop(ManuallyDrop::into_inner(b.pEvents));
            match r {
                Ok(()) => {
                    if let Some(s) = sample {
                        self.take(&s, out);
                    }
                    true
                }
                Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                    if let Ok(t) = self.mft.GetOutputAvailableType(self.ids.1, 0) {
                        let _ = self.mft.SetOutputType(self.ids.1, &t, 0);
                    }
                    if let Ok(i) = self.mft.GetOutputStreamInfo(self.ids.1) {
                        self.out_info = i;
                    }
                    self.headers = headers(&self.mft, self.ids.1);
                    true
                }
                Err(_) => false,
            }
        }
    }

    unsafe fn take(&mut self, s: &IMFSample, out: &mut Vec<Frame>) {
        unsafe {
            let Ok(buf) = s.ConvertToContiguousBuffer() else { return };
            let (mut ptr, mut len) = (std::ptr::null_mut(), 0u32);
            if buf.Lock(&mut ptr, None, Some(&mut len)).is_err() {
                return;
            }
            let au = std::slice::from_raw_parts(ptr, len as usize).to_vec();
            let _ = buf.Unlock();
            let kinds: Vec<u8> = nals(&au).iter().filter_map(|n| n.first().map(|b| b & 0x1f)).collect();
            let key = kinds.contains(&5);
            if key && !kinds.contains(&7) && self.headers.is_empty() {
                self.headers = headers(&self.mft, self.ids.1);
            }
            let data = if key && !kinds.contains(&7) && !self.headers.is_empty() { [self.headers.as_slice(), &au].concat() } else { au };
            let at_us = s.GetSampleTime().map_or(0, |t| (t.max(0) / 10) as u64);
            out.push(Frame { data: data.into(), at_us, key });
        }
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // SAFETY: this thread's transform, shut before Media Foundation is.
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
            let _ = self.activate.ShutdownObject();
        }
    }
}

/// The machine's hardware H.264 encoders, best first: only those of adapter `luid` when given.
fn hardware_encoders(luid: Option<LUID>) -> Vec<IMFActivate> {
    let input = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Video, guidSubtype: MFVideoFormat_NV12 };
    let output = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Video, guidSubtype: MFVideoFormat_H264 };
    let mut list: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut n = 0u32;
    // SAFETY: the list is ours to free once its entries are moved out.
    unsafe {
        let flags = MFT_ENUM_FLAG(MFT_ENUM_FLAG_HARDWARE.0 | MFT_ENUM_FLAG_SORTANDFILTER.0);
        let listed = match luid {
            Some(l) => {
                let mut attrs = None;
                if MFCreateAttributes(&mut attrs, 1).is_err() {
                    return Vec::new();
                }
                let Some(attrs) = attrs else { return Vec::new() };
                let bytes = [l.LowPart.to_le_bytes(), l.HighPart.to_le_bytes()].concat();
                if attrs.SetBlob(&MFT_ENUM_ADAPTER_LUID, &bytes).is_err() {
                    return Vec::new();
                }
                MFTEnum2(MFT_CATEGORY_VIDEO_ENCODER, flags, Some(&input), Some(&output), &attrs, &mut list, &mut n)
            }
            None => MFTEnumEx(MFT_CATEGORY_VIDEO_ENCODER, flags, Some(&input), Some(&output), &mut list, &mut n),
        };
        if listed.is_err() || list.is_null() {
            return Vec::new();
        }
        let found = (0..n as usize).filter_map(|i| (*list.add(i)).take()).collect();
        CoTaskMemFree(Some(list as *const _));
        found
    }
}

type Opened = (IMFTransform, IMFActivate, Option<IMFMediaEventGenerator>, Option<ICodecAPI>, (u32, u32), MFT_OUTPUT_STREAM_INFO, Vec<u8>);

unsafe fn open(activate: IMFActivate, manager: Option<&IMFDXGIDeviceManager>, matrix: MFVideoTransferMatrix, (w, h): (usize, usize), kbps: u32, fps: u32, gop_secs: Option<f32>) -> Option<Opened> {
    unsafe {
        let mft: IMFTransform = activate.ActivateObject().ok()?;
        let fail = |activate: &IMFActivate| {
            let _ = activate.ShutdownObject();
        };
        let attrs = mft.GetAttributes().ok();
        let asynchronous = attrs.as_ref().is_some_and(|a| a.GetUINT32(&MF_TRANSFORM_ASYNC).unwrap_or(0) == 1);
        if let Some(a) = &attrs {
            if asynchronous && a.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1).is_err() {
                fail(&activate);
                return None;
            }
            let _ = a.SetUINT32(&MF_LOW_LATENCY, 1);
        }
        if let Some(m) = manager {
            let aware = attrs.as_ref().is_some_and(|a| a.GetUINT32(&MF_SA_D3D11_AWARE).unwrap_or(0) == 1);
            if !aware || mft.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, m.as_raw() as usize).is_err() {
                fail(&activate);
                return None;
            }
        }
        let events = if asynchronous {
            match mft.cast::<IMFMediaEventGenerator>() {
                Ok(e) => Some(e),
                Err(_) => {
                    fail(&activate);
                    return None;
                }
            }
        } else {
            None
        };
        let (mut i, mut o) = ([0u32], [0u32]);
        let ids = if mft.GetStreamIDs(&mut i, &mut o).is_ok() { (i[0], o[0]) } else { (0, 0) };
        let codec = mft.cast::<ICodecAPI>().ok();
        if let Some(c) = &codec {
            let set = |api: &GUID, v: VARIANT| {
                let _ = c.SetValue(api, &v);
            };
            let control = if gop_secs.is_some() { eAVEncCommonRateControlMode_UnconstrainedVBR } else { eAVEncCommonRateControlMode_CBR };
            set(&CODECAPI_AVEncCommonRateControlMode, ui4(control.0 as u32));
            set(&CODECAPI_AVEncCommonMeanBitRate, ui4(kbps * 1000));
            if gop_secs.is_none() {
                set(&CODECAPI_AVEncCommonBufferSize, call_buffer(kbps));
            }
            set(&CODECAPI_AVEncMPVGOPSize, ui4(gop_secs.map_or(CALL_GOP, |s| (fps as f32 * s).round() as u32)));
            set(&CODECAPI_AVEncMPVDefaultBPictureCount, ui4(0));
            set(&CODECAPI_AVLowLatencyMode, boolean(true));
        }
        let size = ((w as u64) << 32) | h as u64;
        let rate = (u64::from(fps) << 32) | 1;
        let Ok(out) = MFCreateMediaType() else {
            fail(&activate);
            return None;
        };
        let _ = out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video);
        let _ = out.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264);
        let _ = out.SetUINT32(&MF_MT_AVG_BITRATE, kbps * 1000);
        let _ = out.SetUINT64(&MF_MT_FRAME_SIZE, size);
        let _ = out.SetUINT64(&MF_MT_FRAME_RATE, rate);
        let _ = out.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1);
        let _ = out.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32);
        colour(&out, matrix);
        let profiles = if gop_secs.is_some() {
            [eAVEncH264VProfile_High, eAVEncH264VProfile_Main, eAVEncH264VProfile_Base]
        } else {
            [eAVEncH264VProfile_ConstrainedBase, eAVEncH264VProfile_Base, eAVEncH264VProfile_Main]
        };
        let profiled = profiles.into_iter().any(|p| {
            let _ = out.SetUINT32(&MF_MT_MPEG2_PROFILE, p.0 as u32);
            mft.SetOutputType(ids.1, &out, 0).is_ok()
        });
        let Ok(inp) = MFCreateMediaType() else {
            fail(&activate);
            return None;
        };
        let _ = inp.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video);
        let _ = inp.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12);
        let _ = inp.SetUINT64(&MF_MT_FRAME_SIZE, size);
        let _ = inp.SetUINT64(&MF_MT_FRAME_RATE, rate);
        let _ = inp.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1);
        let _ = inp.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32);
        let _ = inp.SetUINT32(&MF_MT_DEFAULT_STRIDE, w as u32);
        colour(&inp, matrix);
        if !profiled || mft.SetInputType(ids.0, &inp, 0).is_err() {
            fail(&activate);
            return None;
        }
        let Ok(out_info) = mft.GetOutputStreamInfo(ids.1) else {
            fail(&activate);
            return None;
        };
        if mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0).is_err() || mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0).is_err() {
            fail(&activate);
            return None;
        }
        let headers = headers(&mft, ids.1);
        Some((mft, activate, events, codec, ids, out_info, headers))
    }
}

/// Limited range in `matrix`, so players read the colours as they were converted.
unsafe fn colour(t: &IMFMediaType, matrix: MFVideoTransferMatrix) {
    unsafe {
        let _ = t.SetUINT32(&MF_MT_YUV_MATRIX, matrix.0 as u32);
        let _ = t.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32);
        if matrix == MFVideoTransferMatrix_BT709 {
            let _ = t.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32);
            let _ = t.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32);
        }
    }
}

/// The stream's SPS and PPS as the encoder reports them, in Annex B.
unsafe fn headers(mft: &IMFTransform, id: u32) -> Vec<u8> {
    unsafe {
        let Ok(t) = mft.GetOutputCurrentType(id) else { return Vec::new() };
        let Ok(n) = t.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER) else { return Vec::new() };
        let mut b = vec![0u8; n as usize];
        if n == 0 || t.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut b, None).is_err() {
            return Vec::new();
        }
        if b.starts_with(&[0, 0, 1]) || b.starts_with(&[0, 0, 0, 1]) { b } else { Vec::new() }
    }
}

/// I420 to NV12: the luma plane as is, the two chroma planes interleaved.
pub fn to_nv12(i420: &[u8], w: usize, h: usize, out: &mut Vec<u8>) {
    let (y, c) = (w * h, (w / 2) * (h / 2));
    out.resize(y + 2 * c, 0);
    out[..y].copy_from_slice(&i420[..y]);
    let (u, v) = (&i420[y..y + c], &i420[y + c..y + 2 * c]);
    for ((pair, &u), &v) in out[y..].chunks_exact_mut(2).zip(u).zip(v) {
        pair[0] = u;
        pair[1] = v;
    }
}
