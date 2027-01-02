//! Files in and out of the browser: an `<input type=file>` opened inside the tap (browsers refuse
//! it otherwise), each file read into memory and held where a picked path would be; and saves,
//! through the share sheet on a phone (Save Image, Save to Files) or as a download.

use std::path::PathBuf;

use js_sys::{Array, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

#[wasm_bindgen(inline_js = r#"
// A tap is handled on its press, but iOS opens a picker or share sheet only from the release:
// one asked for while a pointer is down opens on that release.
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
    inTap(() => input.click());
    return done;
}
function inTap(open) {
    if (held) pending = open; else open();
}
// iOS offers Save Image and Save Video only for a file whose type it knows.
const TYPES = {
    png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', gif: 'image/gif', webp: 'image/webp',
    avif: 'image/avif', heic: 'image/heic', bmp: 'image/bmp', jxl: 'image/jxl', mp4: 'video/mp4',
    m4v: 'video/mp4', mov: 'video/quicktime', webm: 'video/webm', mp3: 'audio/mpeg', m4a: 'audio/mp4',
    aac: 'audio/aac', ogg: 'audio/ogg', opus: 'audio/ogg', wav: 'audio/wav', flac: 'audio/flac',
    pdf: 'application/pdf',
};
const PHOTOS = /\.(png|jpe?g|gif|webp|avif|heic|bmp|mp4|m4v|mov|webm)$/i;
// The write is asked for inside the tap; the picture can arrive after it.
export function copyImage(pixels) {
    const png = pixels.then(([rgba, width, height]) => {
        const canvas = new OffscreenCanvas(width, height);
        canvas.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(rgba.buffer), width, height), 0, 0);
        return canvas.convertToBlob({ type: 'image/png' });
    });
    png.catch(() => {});
    return new Promise((resolve) => inTap(() => {
        try {
            navigator.clipboard.write([new ClipboardItem({ 'image/png': png })]).then(() => resolve(''), (e) => resolve(String(e?.message || e)));
        } catch (e) {
            resolve(String(e?.message || e));
        }
    }));
}
export function save(name, bytes) {
    const ext = (/\.([a-z0-9]+)$/i.exec(name) || [])[1]?.toLowerCase();
    const file = new File([bytes], name, { type: TYPES[ext] || 'application/octet-stream' });
    const download = () => {
        const url = URL.createObjectURL(file);
        const a = document.createElement('a');
        a.href = url;
        a.download = name;
        document.body.appendChild(a);
        a.click();
        a.remove();
        setTimeout(() => URL.revokeObjectURL(url), 60000);
    };
    // Any other file downloads, which iOS asks about itself.
    const share = matchMedia('(pointer: coarse)').matches && PHOTOS.test(name) && navigator.canShare?.({ files: [file] });
    if (!share) return inTap(download);
    inTap(() => navigator.share({ files: [file] }).catch((e) => { if (e?.name !== 'AbortError') download(); }));
}
"#)]
extern "C" {
    fn pick(multiple: bool, accept: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = copyImage)]
    fn js_copy_image(pixels: &js_sys::Promise) -> js_sys::Promise;
    #[wasm_bindgen(js_name = save)]
    fn js_save(name: &str, bytes: Uint8Array);
}

/// Hands the file to the browser to keep: the share sheet for photos and videos on a phone, a
/// download otherwise.
pub fn save(name: &str, bytes: &[u8]) {
    js_save(name, Uint8Array::from(bytes));
}

/// Puts a picture on the clipboard, asked for inside the tap. The browser takes only PNG, so
/// `pixels` arrives decoded: RGBA, width, height.
pub fn copy_image(pixels: impl std::future::Future<Output = Result<(Vec<u8>, u32, u32), String>> + 'static) -> impl std::future::Future<Output = Result<(), String>> {
    let pixels = wasm_bindgen_futures::future_to_promise(async move {
        let (rgba, width, height) = pixels.await.map_err(|e| JsValue::from_str(&e))?;
        Ok(Array::of3(&Uint8Array::from(rgba.as_slice()), &width.into(), &height.into()).into())
    });
    let written = wasm_bindgen_futures::JsFuture::from(js_copy_image(&pixels));
    async move {
        match written.await.ok().and_then(|v| v.as_string()) {
            Some(e) if e.is_empty() => Ok(()),
            e => Err(e.unwrap_or_default()),
        }
    }
}

/// Opens the picker now (inside the tap), then answers with each file held in memory.
pub fn files(multiple: bool, accept: &str) -> impl std::future::Future<Output = Vec<PathBuf>> + use<> {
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
