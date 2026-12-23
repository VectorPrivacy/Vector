//! A program's own sound for its replay: Windows' process loopback (10 2004 and later), which
//! hears the game and the processes it started and nothing else, read on a thread of its own.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDIOCLIENT_ACTIVATION_PARAMS, AUDIOCLIENT_ACTIVATION_PARAMS_0, AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
    AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS, ActivateAudioInterfaceAsync, IActivateAudioInterfaceAsyncOperation, IActivateAudioInterfaceCompletionHandler,
    IActivateAudioInterfaceCompletionHandler_Impl, IAudioCaptureClient, IAudioClient, PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
    VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, WAVE_FORMAT_PCM, WAVEFORMATEX,
};
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0};
use windows::Win32::System::Com::{BLOB, COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::Win32::System::Variant::VT_BLOB;
use windows::core::{Interface, implement};

use crate::capture::replay::Replay;

const RATE: u32 = 48_000;

/// Hearing a program until dropped.
pub struct Loopback {
    stop: Arc<AtomicBool>,
}

impl Drop for Loopback {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

/// Starts feeding process `pid`'s sound, and its children's, into `replay`.
pub fn start(pid: u32, replay: Weak<Replay>) -> Option<Loopback> {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    std::thread::Builder::new()
        .name("vector-program-audio".into())
        .spawn(move || {
            // SAFETY: balanced below on this thread.
            let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            keep_hearing(pid, &replay, &flag);
            if com {
                // SAFETY: pairs the CoInitializeEx above.
                unsafe { CoUninitialize() };
            }
        })
        .ok()?;
    Some(Loopback { stop })
}

/// Listens again whenever the stream fails, as it can when audio devices change.
fn keep_hearing(pid: u32, replay: &Weak<Replay>, stop: &AtomicBool) {
    let (mut wait, mut said) = (Duration::from_secs(1), None);
    while !stop.load(Ordering::Acquire) && replay.strong_count() > 0 {
        let began = Instant::now();
        let Err(e) = hear(pid, replay, stop) else { break };
        if said != Some(e.code()) {
            log::warn!("program sound lost, retrying: {e}");
            said = Some(e.code());
        }
        // A stream that ran a while earns a prompt retry; one that never starts backs off.
        wait = if began.elapsed() > Duration::from_secs(30) { Duration::from_secs(1) } else { (wait * 2).min(Duration::from_secs(30)) };
        std::thread::park_timeout(wait);
    }
}

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Activated(mpsc::SyncSender<()>);

impl IActivateAudioInterfaceCompletionHandler_Impl for Activated_Impl {
    fn ActivateCompleted(&self, _op: windows::core::Ref<IActivateAudioInterfaceAsyncOperation>) -> windows::core::Result<()> {
        let _ = self.0.try_send(());
        Ok(())
    }
}

fn hear(pid: u32, replay: &Weak<Replay>, stop: &AtomicBool) -> windows::core::Result<()> {
    let params = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: pid,
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    // Never cleared: PropVariantClear would free the blob, which is `params` on this stack.
    let prop = std::mem::ManuallyDrop::new(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_BLOB,
                Anonymous: PROPVARIANT_0_0_0 {
                    blob: BLOB { cbSize: std::mem::size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32, pBlobData: (&params as *const AUDIOCLIENT_ACTIVATION_PARAMS).cast_mut().cast() },
                },
                ..Default::default()
            }),
        },
    });
    let (tx, rx) = mpsc::sync_channel(1);
    let handler: IActivateAudioInterfaceCompletionHandler = Activated(tx).into();
    // SAFETY: `params` and `prop` outlive the activation, which completes before `rx` answers.
    let op = unsafe { ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, &IAudioClient::IID, Some(&*prop), &handler)? };
    if rx.recv_timeout(Duration::from_secs(5)).is_err() {
        return Err(windows::core::Error::from_hresult(windows::Win32::Foundation::E_FAIL));
    }
    let mut hr = windows::core::HRESULT(0);
    let mut iface: Option<windows::core::IUnknown> = None;
    // SAFETY: the operation has completed; both outputs are ours.
    unsafe { op.GetActivateResult(&mut hr, &mut iface)? };
    hr.ok()?;
    let client: IAudioClient = iface.ok_or_else(|| windows::core::Error::from_hresult(windows::Win32::Foundation::E_NOINTERFACE))?.cast()?;
    let format = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: 2,
        nSamplesPerSec: RATE,
        nAvgBytesPerSec: RATE * 4,
        nBlockAlign: 4,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    // SAFETY: plain WASAPI calls on the client just activated; the event is closed below.
    unsafe {
        client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
            2_000_000,
            0,
            &format,
            None,
        )?;
        let event = CreateEventW(None, false, false, None)?;
        let read = (|| -> windows::core::Result<()> {
            client.SetEventHandle(event)?;
            let capture: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            let mut pcm: Vec<i16> = Vec::with_capacity(RATE as usize / 5);
            while !stop.load(Ordering::Acquire) {
                if WaitForSingleObject(event, 200) != WAIT_OBJECT_0 {
                    continue;
                }
                let Some(r) = replay.upgrade() else { break };
                pcm.clear();
                while capture.GetNextPacketSize()? > 0 {
                    let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                    capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                    let n = frames as usize * 2;
                    if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                        pcm.resize(pcm.len() + n, 0);
                    } else {
                        pcm.extend_from_slice(std::slice::from_raw_parts(data as *const i16, n));
                    }
                    capture.ReleaseBuffer(frames)?;
                }
                if !pcm.is_empty() {
                    r.push_audio(0, RATE, &pcm);
                }
            }
            let _ = client.Stop();
            Ok(())
        })();
        let _ = CloseHandle(event);
        read
    }
}
