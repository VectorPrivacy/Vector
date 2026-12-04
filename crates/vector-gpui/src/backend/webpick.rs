//! Files picked in the browser: an `<input type=file>` opened inside the tap (browsers refuse
//! it otherwise), each file read into memory and held where a picked path would be.

use std::path::PathBuf;

use js_sys::{Array, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

#[wasm_bindgen(inline_js = r#"
// A tap is handled on its press, but iOS opens a picker only from the release: one asked for
// while a pointer is down opens on that release.
let held = false;
let pending = null;
addEventListener('pointerdown', () => { held = true; }, true);
for (const t of ['pointerup', 'pointercancel', 'touchend', 'click']) {
    addEventListener(t, () => {
        held = false;
        const open = pending;
        pending = null;
        open?.();
    }, true);
}
export function pick(multiple, accept) {
    const input = document.createElement('input');
    input.type = 'file';
    input.multiple = multiple;
    if (accept) input.accept = accept;
    input.style.display = 'none';
    document.body.appendChild(input);
    const done = new Promise((resolve) => {
        const finish = async () => {
            input.remove();
            const out = [];
            for (const f of input.files || []) out.push([f.name, new Uint8Array(await f.arrayBuffer())]);
            resolve(out);
        };
        input.addEventListener('change', finish, { once: true });
        input.addEventListener('cancel', () => { input.remove(); resolve([]); }, { once: true });
    });
    if (held) pending = () => input.click(); else input.click();
    return done;
}
"#)]
extern "C" {
    fn pick(multiple: bool, accept: &str) -> js_sys::Promise;
}

/// Opens the picker now (inside the tap), then answers with each file held in memory.
pub fn files(multiple: bool, accept: &str) -> impl std::future::Future<Output = Vec<PathBuf>> {
    let picking = wasm_bindgen_futures::JsFuture::from(pick(multiple, accept));
    async move {
        let Ok(list) = picking.await else { return Vec::new() };
        list.dyn_into::<Array>()
            .map(|a| {
                a.iter()
                    .filter_map(|pair| {
                        let pair: Array = pair.dyn_into().ok()?;
                        let name = pair.get(0).as_string()?;
                        let bytes = pair.get(1).dyn_into::<Uint8Array>().ok()?.to_vec();
                        Some(super::pasted::hold_named(bytes, &vector_core::crypto::sanitize_filename(&name)))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}
