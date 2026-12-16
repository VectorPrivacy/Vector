//! A pretend Windows for drawing and driving the window elsewhere. Nothing is written.
//!
//! `VECTOR_SETUP_FAKE` picks the machine, comma-separated:
//! - `installed=0.5.2`: Vector is already there at that version (`installed=broken` for a
//!   missing exe);
//! - `running`: it is open;
//! - `fail=<step>`: that step fails (`copy`, `links`, ...);
//! - `slow`: every step takes a few seconds, as on a slow disk;
//! - `tamper`: the bundled app fails its signature check.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::Survey;
use crate::engine::{Host, Result};
use crate::plan::Existing;

const TEST_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IHRlc3QKUldRQkFnTUVCUVlIQ0FPaEI3L3p6aEMrSFhEZEdPZEx3SmxuNU5Zd202VU5YeDNjaG1RU1ZURzQK";
const TEST_SIG: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRQkFnTUVCUVlIQ0hxcStvenNSbDhVTG5LMGN0Q3ZJYnFPNXFrd3BMcGt6TmJTRW9CZE1YV0JDMnNYWlFIODVBbkg3RWlOUlFqbzNMMEVnNkZQaWNvMHRPeTFkOGxjcWdrPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDowCWZpbGU6YnVuZGxlCnZwSzJNcU9hQ1QrUFcvTUpvNjhIbkJXKzB4RHdaNXFCM0I3anl6aWpJUlhxSDZWTEtwY0ZpbEFBWFNKaWZ0aXZ4QkVrUFlYQ0pTM1c2V21maUVSR0NBPT0K";

struct Fake {
    running: AtomicBool,
    fail: Option<String>,
    pace: Duration,
}

fn opts() -> Vec<(String, String)> {
    std::env::var("VECTOR_SETUP_FAKE")
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| s.split_once('=').map_or((s.to_string(), String::new()), |(k, v)| (k.into(), v.into())))
        .collect()
}

fn opt(name: &str) -> Option<String> {
    opts().into_iter().find(|(k, _)| k == name).map(|(_, v)| v)
}

pub fn survey(app: Option<crate::payload::Bundle>) -> Survey {
    let dir = PathBuf::from(r"C:\Users\You\AppData\Local\Vector");
    let existing = opt("installed").map(|v| Existing {
        dir: dir.to_string_lossy().into_owned(),
        version: if v == "broken" { "0.6.0".into() } else { v.clone() },
        exe_intact: v != "broken",
        msi: opt("msi").map(|_| "{00000000-0000-0000-0000-000000000000}".into()),
    });
    let pace = if opt("slow").is_some() { Duration::from_millis(2600) } else { Duration::from_millis(900) };
    let host = Fake { running: AtomicBool::new(opt("running").is_some()), fail: opt("fail"), pace };
    // A stand-in app, signed by the updater's test key, which this build trusts in its place.
    Survey {
        host: Arc::new(host),
        app,
        // `tamper`: trust the release key instead, which the stand-in fails, as a changed app would.
        key: if opt("tamper").is_some() { crate::payload::RELEASE_KEY } else { TEST_KEY },
        shown_size: Some(118 * 1024 * 1024),
        existing,
        default_dir: dir,
        locale: std::env::var("VECTOR_SETUP_LANG").ok().or_else(|| std::env::var("LANG").ok()).unwrap_or_else(|| "en-GB".into()),
    }
}

pub fn data_size() -> u64 {
    std::thread::sleep(Duration::from_millis(400));
    412 * 1024 * 1024
}

impl Fake {
    fn step(&self, name: &str) -> Result<()> {
        std::thread::sleep(self.pace);
        if self.fail.as_deref() == Some(name) {
            return Err(format!("pretend failure at {name}"));
        }
        Ok(())
    }
}

impl Host for Fake {
    fn running(&self, _: &Path) -> bool {
        self.running.load(Ordering::Relaxed)
    }
    fn close_app(&self, _: &Path, _: Duration) -> Result<()> {
        self.running.store(false, Ordering::Relaxed);
        self.step("close")
    }
    fn write_app(&self, _: &Path, exe: &[u8], progress: &mut dyn FnMut(u64)) -> Result<()> {
        let total = exe.len() as u64;
        let ticks = (self.pace.as_millis() as u64 * 4 / 30).max(1);
        for i in 1..=ticks {
            std::thread::sleep(Duration::from_millis(30));
            progress(total * i / ticks);
        }
        self.step("copy")
    }
    fn shortcuts(&self, _: &Path, _: bool, _: bool) -> Result<()> {
        self.step("shortcuts")
    }
    fn links(&self, _: &Path) -> Result<()> {
        self.step("links")
    }
    fn notifications(&self, _: &Path) -> Result<()> {
        self.step("notifications")
    }
    fn register(&self, _: &Path, _: &str) -> Result<()> {
        Ok(())
    }
    fn startup(&self, _: &Path, _: bool) -> Result<()> {
        Ok(())
    }
    fn clear_images(&self) -> Result<()> {
        self.step("images")
    }
    fn unregister(&self, _: &Path) -> Result<()> {
        self.step("unlink")
    }
    fn remove_app(&self, _: &Path) -> Result<()> {
        self.step("remove")
    }
    fn remove_data(&self) -> Result<()> {
        self.step("data")
    }
    fn remove_msi(&self, _: &str) -> Result<()> {
        self.step("msi")
    }
    fn launch(&self, _: &Path) -> Result<()> {
        Ok(())
    }
}

/// The app a stand-in setup puts in place; `VECTOR_SETUP_FAKE=uninstaller` runs without one.
pub fn dev_app() -> Option<crate::payload::Bundle> {
    opt("uninstaller").is_none().then(|| crate::payload::Bundle {
        manifest: crate::payload::Manifest { version: "0.6.0".into(), arch: "x64".into(), exe_len: 20, packed_len: 0, sig_len: 0, chunks: Vec::new() },
        signature: TEST_SIG.as_bytes().to_vec(),
        exe: crate::payload::Exe::Bytes(b"vector update bundle".to_vec()),
    })
}
