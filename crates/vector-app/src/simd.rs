//! The desktop client's SIMD image codecs, compiled from its own sources so both clients
//! prepare pictures byte for byte alike.

#[path = "../shared/src/simd/audio.rs"]
#[allow(dead_code)]
pub mod audio;
#[path = "../shared/src/simd/image.rs"]
pub mod image;
#[path = "../shared/src/simd/jpeg/mod.rs"]
pub mod jpeg;
#[path = "../shared/src/simd/neuquant.rs"]
pub mod neuquant;
#[path = "../shared/src/simd/png.rs"]
pub mod png;
