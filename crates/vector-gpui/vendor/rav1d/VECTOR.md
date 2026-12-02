# vector-rav1d

rav1d 1.1.0 from crates.io, with:

- the `dav1d_*` API declared `extern "C-unwind"`, so a panic reaches the caller's
  `catch_unwind` instead of aborting the process;
- fixes for panics damaged streams reach (found by `av1::tests` fuzzing in vector-gpui).

Unused upstream files (lock file, toolchain pin, transpile script) are left out.
