//! `web/video.js`, the page's WebCodecs half of call video.

use js_sys::{Array, Object, Uint8Array};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn supported() -> bool;
    #[wasm_bindgen(js_namespace = __vectorVideo, js_name = canShare)]
    pub fn can_share() -> bool;
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn camera(kind: u32) -> u32;
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn screen(kind: u32) -> u32;
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn close(id: u32);
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn scan() -> u32;
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn sleep(ms: u32) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = __vectorVideo, js_name = nextScan)]
    pub fn next_scan(id: u32) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn capture(kind: u32, fps: u32, kbps: u32);
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn stop(kind: u32);
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn rate(kind: u32, kbps: u32, width: u32, height: u32, fps: u32);
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn skip(kind: u32);
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn key(kind: u32);
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn pause(on: bool);
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn hold(on: bool);
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn h264(on: bool);
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn decode(slot: &str, codec: u32, key: bool, ts: f64, data: &[u8]) -> u32;
    #[wasm_bindgen(js_namespace = __vectorVideo, js_name = drop)]
    pub fn drop_slot(slot: &str);
    #[wasm_bindgen(js_namespace = __vectorVideo, js_name = takeEncoded)]
    pub fn take_encoded() -> Array;
    #[wasm_bindgen(js_namespace = __vectorVideo, js_name = takePictures)]
    pub fn take_pictures() -> Array;
    #[wasm_bindgen(js_namespace = __vectorVideo, js_name = takeLost)]
    pub fn take_lost() -> Array;
    #[wasm_bindgen(js_namespace = __vectorVideo, js_name = takeLostCaptures)]
    pub fn take_lost_captures() -> Array;
    #[wasm_bindgen(js_namespace = __vectorVideo)]
    pub fn stats() -> Object;
}

pub fn get(o: &JsValue, k: &str) -> JsValue {
    js_sys::Reflect::get(o, &JsValue::from_str(k)).unwrap_or(JsValue::UNDEFINED)
}

pub fn num(o: &JsValue, k: &str) -> f64 {
    get(o, k).as_f64().unwrap_or(0.)
}

pub fn bytes(o: &JsValue, k: &str) -> Vec<u8> {
    Uint8Array::new(&get(o, k)).to_vec()
}
