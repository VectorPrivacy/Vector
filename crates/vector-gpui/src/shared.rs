//! The desktop client's image preparation (`shared/image.rs` and what it leans on), compiled
//! from its sources: uploads are resized, recompressed and stripped exactly as there.

#[cfg(not(target_family = "wasm"))]
#[path = "../../../src-tauri/src/shared/animated_webp.rs"]
pub mod animated_webp;
#[cfg(target_family = "wasm")]
#[allow(unused, clippy::all)]
pub mod animated_webp {
    include!(concat!(env!("OUT_DIR"), "/webstub/shared__animated_webp.rs"));
}
#[path = "../../../src-tauri/src/shared/cancel.rs"]
pub mod cancel;
#[path = "../../../src-tauri/src/shared/exif.rs"]
pub mod exif;
#[path = "../../../src-tauri/src/shared/image.rs"]
pub mod image;
