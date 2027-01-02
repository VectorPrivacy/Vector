//! Notification sounds in the browser: one AudioContext, started and resumed inside a tap or
//! key press (iOS keeps audio silent until a gesture does), playing the bundled pair.

use std::path::{Path, PathBuf};

use wasm_bindgen::prelude::*;

/// The stored `notif_sound` value: default, techno, none, or `custom:<path>`.
#[derive(Clone, PartialEq)]
pub enum Sound {
    Default,
    Techno,
    None,
    Custom(PathBuf),
}

impl Sound {
    pub fn parse(v: &str) -> Self {
        match v {
            "techno" => Sound::Techno,
            "none" => Sound::None,
            v => v.strip_prefix("custom:").map(|p| Sound::Custom(p.into())).unwrap_or(Sound::Default),
        }
    }
}

#[wasm_bindgen(inline_js = r#"
let ctx = null;
const buffers = new Map();
function wake() {
    try {
        ctx ??= new AudioContext();
        if (ctx.state !== 'running') ctx.resume().catch(() => {});
    } catch {}
}
// Every gesture, not the first only: iOS suspends the context again after an interruption.
for (const t of ['pointerdown', 'keydown', 'touchend']) addEventListener(t, wake, { capture: true, passive: true });
export async function chime(name) {
    if (!ctx || ctx.state !== 'running') return;
    if (!buffers.has(name)) {
        buffers.set(name, fetch(`/sounds/${name}`).then((r) => r.arrayBuffer()).then((b) => ctx.decodeAudioData(b)));
    }
    try {
        const src = ctx.createBufferSource();
        src.buffer = await buffers.get(name);
        src.connect(ctx.destination);
        src.start();
    } catch { buffers.delete(name); }
}
export function forget() { buffers.clear(); }
"#)]
extern "C" {
    async fn chime(name: &str);
    fn forget();
}

/// Play `sound` once. A picked file has no copy in the browser: it plays the default.
pub fn play(sound: Sound) {
    let name = match sound {
        Sound::None => return,
        Sound::Techno => "notif-techno.mp3",
        Sound::Default | Sound::Custom(_) => "notif-prelude.mp3",
    };
    // spawn-detached: plays a bundled file; owns no account state.
    wasm_bindgen_futures::spawn_local(async move { chime(name).await });
}

/// Forget decoded samples, for a sound that changed or went quiet.
pub fn play_now(sound: &Sound) -> Result<(), String> {
    play(sound.clone());
    Ok(())
}

pub fn purge() {
    forget();
}

pub fn import(_source: &Path, _sounds_dir: &Path) -> Result<PathBuf, String> {
    Err(String::from("not available on Vector Web yet")) // i18n-exempt: matches the web stubs
}
