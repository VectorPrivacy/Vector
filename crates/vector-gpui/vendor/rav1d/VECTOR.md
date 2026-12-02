# vector-rav1d

rav1d 1.1.0 from crates.io, with:

- the `dav1d_*` API declared `extern "C-unwind"`, so a panic reaches the caller's
  `catch_unwind` instead of aborting the process;
- fixes for panics damaged streams reach (found by `av1::tests` fuzzing in vector-gpui);
- `src/arm/asm-offsets.h` from the rav1d repository at the release commit (782dab21): the
  crates.io package's `*.h` exclude drops it, and the aarch64 assembly needs it.

Unused upstream files (lock file, toolchain pin, transpile script) are left out.
