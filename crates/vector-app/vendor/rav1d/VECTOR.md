# vector-rav1d

rav1d 1.1.0 from crates.io, with:

- the `dav1d_*` API declared `extern "C-unwind"`, so a panic reaches the caller's
  `catch_unwind` instead of aborting the process;
- no `#[no_mangle]` on that API: exported under libdav1d's names, it takes the library's place
  inside a system FFmpeg on Linux, which then crashes;
- fixes for panics damaged streams reach (found by `av1::tests` fuzzing in vector-app);
- `src/arm/asm-offsets.h` from the rav1d repository at the release commit (782dab21): the
  crates.io package's `*.h` exclude drops it, and the aarch64 assembly needs it;
- the assembly gated on a `rav1d_asm` cfg the build script sets once it has built it, in place
  of `feature = "asm"`: with no nasm on an x86 host it warns and builds plain Rust;
- `.hidden` on the Rust-defined tables the Arm assembly reads (`src/arm/asm.S`), so its
  PC-relative references link in a shared object;
- Windows on Arm assembles with `clang`: `cl.exe` ignores `.S` files.

Unused upstream files (lock file, toolchain pin, transpile script) are left out.
