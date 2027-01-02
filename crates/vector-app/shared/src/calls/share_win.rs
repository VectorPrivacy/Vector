//! Windows' process loopback (10 2004 and later): the sound of one process and those it
//! started, or of everything but them. Also what a shared screen's sound comes from.

use crate::calls::media::ShareInput;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vector_core::calls::share::ShareSource;

use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDIOCLIENT_ACTIVATION_PARAMS, AUDIOCLIENT_ACTIVATION_PARAMS_0, AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
    AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS, ActivateAudioInterfaceAsync, IActivateAudioInterfaceAsyncOperation, IActivateAudioInterfaceCompletionHandler,
    IActivateAudioInterfaceCompletionHandler_Impl, IAudioCaptureClient, IAudioClient, PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
    PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE, VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, WAVE_FORMAT_PCM, WAVEFORMATEX,
};
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0};
use windows::Win32::System::Com::{BLOB, COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::Win32::System::Variant::VT_BLOB;
use windows::core::{Interface, implement};

/// Loopback hands out 48 kHz stereo, as asked.
pub const RATE: u32 = 48_000;

#[derive(Clone, Copy)]
pub enum Tree {
    /// This process and its children.
    Only(u32),
    /// Every process but this one and its children.
    Except(u32),
}

/// Listening until dropped.
pub struct Loopback {
    stop: Arc<AtomicBool>,
}

impl Drop for Loopback {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

type Began = mpsc::SyncSender<Result<(), String>>;

/// Hands `sink` interleaved stereo until it answers false. `began` hears how the first try went.
pub fn listen(tree: Tree, mut sink: impl FnMut(&[i16]) -> bool + Send + 'static, mut began: Option<Began>) -> Option<Loopback> {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    std::thread::Builder::new()
        .name("vector-loopback".into())
        .spawn(move || {
            // SAFETY: balanced below on this thread.
            let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            keep_hearing(tree, &mut sink, &flag, &mut began);
            if com {
                // SAFETY: pairs the CoInitializeEx above.
                unsafe { CoUninitialize() };
            }
        })
        .ok()?;
    Some(Loopback { stop })
}

/// Listens again whenever the stream fails, as it can when audio devices change.
fn keep_hearing(tree: Tree, sink: &mut dyn FnMut(&[i16]) -> bool, stop: &AtomicBool, began: &mut Option<Began>) {
    let (mut wait, mut said) = (Duration::from_secs(1), None);
    while !stop.load(Ordering::Acquire) {
        let at = Instant::now();
        let Err(e) = hear(tree, sink, stop, began) else { break };
        if let Some(first) = began.take() {
            let _ = first.send(Err(e.message()));
            break;
        }
        if said != Some(e.code()) {
            log_warn!("[CALLS] Program sound lost, retrying: {e}");
            said = Some(e.code());
        }
        // A stream that ran a while earns a prompt retry; one that never starts backs off.
        wait = if at.elapsed() > Duration::from_secs(30) { Duration::from_secs(1) } else { (wait * 2).min(Duration::from_secs(30)) };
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

fn hear(tree: Tree, sink: &mut dyn FnMut(&[i16]) -> bool, stop: &AtomicBool, began: &mut Option<Began>) -> windows::core::Result<()> {
    let (pid, mode) = match tree {
        Tree::Only(pid) => (pid, PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE),
        Tree::Except(pid) => (pid, PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE),
    };
    let params = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS { TargetProcessId: pid, ProcessLoopbackMode: mode },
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
            if let Some(first) = began.take() {
                let _ = first.send(Ok(()));
            }
            let mut pcm: Vec<i16> = Vec::with_capacity(RATE as usize / 5);
            while !stop.load(Ordering::Acquire) {
                if WaitForSingleObject(event, 200) != WAIT_OBJECT_0 {
                    continue;
                }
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
                if !pcm.is_empty() && !sink(&pcm) {
                    break;
                }
            }
            let _ = client.Stop();
            Ok(())
        })();
        let _ = CloseHandle(event);
        read
    }
}

static RUNNING: Mutex<Option<Loopback>> = Mutex::new(None);

pub fn available() -> bool {
    true
}

pub fn permitted() -> bool {
    true
}

pub async fn start(share: Arc<ShareInput>, source: ShareSource) -> Result<(), String> {
    stop().await;
    let me = std::process::id();
    let tree = match source {
        ShareSource::System => Tree::Except(me),
        ShareSource::Window { pid, .. } if pid != 0 && pid != me => Tree::Only(pid),
        ShareSource::Window { .. } => return Err("That window's sound can't be shared".into()),
    };
    let (tx, rx) = mpsc::sync_channel(1);
    let feed = Arc::clone(&share);
    let mut floats = Vec::with_capacity(RATE as usize / 5);
    let listening = listen(
        tree,
        move |pcm| {
            floats.clear();
            floats.extend(pcm.iter().map(|s| *s as f32 / 32768.0));
            feed.push(RATE, 2, &floats);
            true
        },
        Some(tx),
    )
    .ok_or("Sound capture did not start")?;
    tokio::task::spawn_blocking(move || rx.recv_timeout(Duration::from_secs(8)))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|_| "Sound capture did not start".to_string())??;
    share.active.store(true, Ordering::Relaxed);
    *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = Some(listening);
    Ok(())
}

pub async fn stop() {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner()).take();
}
