# Vector's copy of fxtranslate 0.5.0

From crates.io (`fxtranslate` 0.5.0, MPL-2.0, https://github.com/gregtatum/translations). Changes:

- aarch64 builds the gemmology kernel twice, plain NEON and i8mm, and picks one at run time.
  Upstream compiles i8mm only, which faults on CPUs without it (Cortex-A53/A55/A76, Apple M1).
- `shifted_neon.h`: below i8mm the matrix multiply is ours, over gemmology's prepared weights and
  with the same integers and rounding (`vector-translate/tests/gemm.rs`).
- Windows on Arm builds those kernels with `clang-cl`: `cl.exe` rejects them and the build fell back
  to scalar. Its xsimd includes `arm_neon.h` there, as MSVC's `arm64_neon.h` redefines clang's types.
- x86_64 checks for AVX2 at run time and uses the scalar kernel without it. Where the CPU has
  VNNI it runs gemmology's AVX-512 or AVX-VNNI kernel instead, built beside AVX2: exact integers,
  as on Arm (AVX2's 16-bit pairs can saturate, so a rare line reads differently).
- `ops::prepare_a_into` quantises 32 activations at a time (AVX2 or NEON).
- Model discovery and download (`discovery`, `download`, `net`), the ICU segmenter, the cdylib,
  examples and tests are dropped: Vector fetches and verifies packs itself.
- `gemmology_shim.cpp`: `_aligned_malloc`/`_aligned_free` on Windows, which has no `std::aligned_alloc`.
- `Engine::translate_scored` / `greedy_scored`: the mean log-probability of the chosen tokens, so
  a caller can keep the reading the model is surer of. The greedy loop gathers the shortlist's
  int8 output rows and prepared bias once per sentence and multiplies them with the SIMD kernel,
  where upstream re-gathered them (and re-decoded the full bias) on every step for a scalar dot.
