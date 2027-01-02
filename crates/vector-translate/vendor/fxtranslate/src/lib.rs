//! fxtranslate: a Rust reimplementation of the Firefox Translations inference
//! engine, validated against the reference C++ engine.
//!
//! - [`trace`] reads the oracle produced by the C++ `TraceRecorder`.
//! - [`model`] reads the marian binary model, giving the logical int8 weights
//!   the packed trace can't.
//! - [`ops`] holds the CPU ops — float, structural, gather, batched matmul, and
//!   the shifted int8 affine.
//! - [`weights`] resolves model parameters; [`spm`] tokenizes; [`shortlist`]
//!   reads the lexical shortlist; [`engine`] runs the transformer and greedy decode.
//!
//! Vector's copy: model discovery and download are dropped (see VECTOR.md); call
//! [`engine::Engine::load`] on files already on disk.

// Tolerance comparator, built only for `cargo test` so the ops unit tests can
// assert against it. The public comparison harness lives in `fxtranslate-oracle`.
#[cfg(test)]
mod compare;
pub mod engine;
/// Accelerated int8 GEMM (`gemm::PreparedB`): the vendored gemmology SIMD kernel
/// via FFI (`gemmology` feature, native) or the pure-Rust wasm SIMD128 kernel
/// (wasm32 + `simd128`). Present under either so the engine has one fast-path
/// surface; when neither is live it is a scalar-returning stub.
#[cfg(any(feature = "gemmology", fast_gemm))]
pub mod gemm;
pub mod model;
pub mod ops;
pub mod segment;
pub mod shortlist;
pub mod spm;
pub mod trace;
pub mod weights;
