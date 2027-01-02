//! A clip's game audio to AAC-LC through Media Foundation's encoder, at save.

use std::mem::ManuallyDrop;

use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize};

use super::Aac;

/// Media Foundation held up for the encode; released after the transform.
struct Started {
    com: bool,
}

impl Drop for Started {
    fn drop(&mut self) {
        // SAFETY: balances the startup this guard was made from, on the same thread.
        unsafe {
            let _ = MFShutdown();
            if self.com {
                CoUninitialize();
            }
        }
    }
}

/// `pcm`, interleaved stereo at `rate`, as AAC-LC frames; None where Windows can't.
pub fn encode(pcm: &[i16], rate: u32, bps: u32) -> Option<Aac> {
    // SAFETY: COM and Media Foundation are started here and released by `Started` on this thread;
    // the transform lives only within it.
    unsafe {
        let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        if MFStartup(MF_VERSION, MFSTARTUP_LITE).is_err() {
            if com {
                CoUninitialize();
            }
            return None;
        }
        let _started = Started { com };
        let activate = encoder()?;
        let mft: IMFTransform = activate.ActivateObject().ok()?;
        let frames = run(&mft, pcm, rate, bps);
        let _ = activate.ShutdownObject();
        let frames = frames?;
        (!frames.is_empty()).then_some(Aac { frames, priming: 0 })
    }
}

unsafe fn encoder() -> Option<IMFActivate> {
    let input = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Audio, guidSubtype: MFAudioFormat_PCM };
    let output = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Audio, guidSubtype: MFAudioFormat_AAC };
    let mut list: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut n = 0u32;
    // SAFETY: the list is ours to free once its entries are moved out.
    unsafe {
        let flags = MFT_ENUM_FLAG(MFT_ENUM_FLAG_SYNCMFT.0 | MFT_ENUM_FLAG_SORTANDFILTER.0);
        if MFTEnumEx(MFT_CATEGORY_AUDIO_ENCODER, flags, Some(&input), Some(&output), &mut list, &mut n).is_err() || list.is_null() {
            return None;
        }
        let found: Vec<IMFActivate> = (0..n as usize).filter_map(|i| (*list.add(i)).take()).collect();
        CoTaskMemFree(Some(list as *const _));
        found.into_iter().next()
    }
}

unsafe fn run(mft: &IMFTransform, pcm: &[i16], rate: u32, bps: u32) -> Option<Vec<Vec<u8>>> {
    // SAFETY: the caller holds Media Foundation up; every object here is the transform's or ours.
    unsafe {
        let out = MFCreateMediaType().ok()?;
        out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).ok()?;
        out.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC).ok()?;
        out.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).ok()?;
        out.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, rate).ok()?;
        out.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 2).ok()?;
        // The encoder takes 96, 128, 160 or 192 kbps.
        out.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, (bps / 8).clamp(12_000, 24_000)).ok()?;
        out.SetUINT32(&MF_MT_AAC_PAYLOAD_TYPE, 0).ok()?;
        mft.SetOutputType(0, &out, 0).ok()?;
        let inp = MFCreateMediaType().ok()?;
        inp.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).ok()?;
        inp.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM).ok()?;
        inp.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).ok()?;
        inp.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, rate).ok()?;
        inp.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 2).ok()?;
        inp.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 4).ok()?;
        inp.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, rate * 4).ok()?;
        mft.SetInputType(0, &inp, 0).ok()?;
        let info = mft.GetOutputStreamInfo(0).ok()?;
        let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0);
        let mut frames = Vec::new();
        // About a tenth of a second a sample.
        let step = 4800 * 2;
        for (i, chunk) in pcm.chunks(step).enumerate() {
            let bytes = std::slice::from_raw_parts(chunk.as_ptr() as *const u8, chunk.len() * 2);
            let buf = MFCreateMemoryBuffer(bytes.len() as u32).ok()?;
            let mut ptr = std::ptr::null_mut();
            buf.Lock(&mut ptr, None, None).ok()?;
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let _ = buf.Unlock();
            buf.SetCurrentLength(bytes.len() as u32).ok()?;
            let s = MFCreateSample().ok()?;
            s.AddBuffer(&buf).ok()?;
            let at = (i * step / 2) as i64 * 10_000_000 / i64::from(rate);
            let _ = s.SetSampleTime(at);
            let _ = s.SetSampleDuration((chunk.len() / 2) as i64 * 10_000_000 / i64::from(rate));
            if mft.ProcessInput(0, &s, 0).is_err() {
                drain(mft, &info, &mut frames);
                mft.ProcessInput(0, &s, 0).ok()?;
            }
            drain(mft, &info, &mut frames);
        }
        let _ = mft.ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0);
        drain(mft, &info, &mut frames);
        Some(frames)
    }
}

/// Every frame the encoder has ready, into `frames`.
unsafe fn drain(mft: &IMFTransform, info: &MFT_OUTPUT_STREAM_INFO, frames: &mut Vec<Vec<u8>>) {
    // SAFETY: as `run`.
    unsafe {
        let provides = info.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0) as u32 != 0;
        loop {
            let mine = if provides {
                None
            } else {
                let (Ok(s), Ok(b)) = (MFCreateSample(), MFCreateMemoryBuffer(info.cbSize.max(8192))) else { return };
                if s.AddBuffer(&b).is_err() {
                    return;
                }
                Some(s)
            };
            let mut buf = [MFT_OUTPUT_DATA_BUFFER { dwStreamID: 0, pSample: ManuallyDrop::new(mine), dwStatus: 0, pEvents: ManuallyDrop::new(None) }];
            let mut status = 0u32;
            let r = mft.ProcessOutput(0, &mut buf, &mut status);
            let [b] = buf;
            let sample = ManuallyDrop::into_inner(b.pSample);
            drop(ManuallyDrop::into_inner(b.pEvents));
            if r.is_err() {
                return;
            }
            let Some(s) = sample else { continue };
            let Ok(cb) = s.ConvertToContiguousBuffer() else { continue };
            let (mut ptr, mut len) = (std::ptr::null_mut(), 0u32);
            if cb.Lock(&mut ptr, None, Some(&mut len)).is_err() {
                continue;
            }
            if len > 0 {
                frames.push(std::slice::from_raw_parts(ptr, len as usize).to_vec());
            }
            let _ = cb.Unlock();
        }
    }
}
