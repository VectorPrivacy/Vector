// Compiles the gemmology SIMD shim (src/gemmology_shim.cpp) when the `gemmology`
// feature is on and a kernel is wired for the target. On success it emits
// `--cfg gemmology_simd`; otherwise it falls back to the portable scalar kernel
// *without failing the build*, so the fast default still builds and runs on any
// target. aarch64 builds NEON and i8mm kernels picked at run time, x86_64 AVX2, AVX-VNNI and
// AVX-512 VNNI ones.
//
// Setting FXTRANSLATE_REQUIRE_SIMD flips that fallback into a hard error: any
// reason we'd otherwise drop to the scalar kernel (unsupported arch, missing
// headers, a failed C++ build, `portable`) becomes a panic. CI sets it so a green
// build proves the SIMD kernel is actually compiled rather than silently absent.
//
// The gemmology/xsimd headers are vendored under vendor/; GEMMOLOGY_DIR /
// XSIMD_INCLUDE_DIR override the include paths.

use std::path::PathBuf;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(gemmology_simd)");
    // `fast_gemm` is the single "a `gemm::PreparedB` fast path exists" switch the
    // engine/weights dispatch keys off. It is set by *either* accelerated backend:
    // the native gemmology FFI kernel (`gemmology_simd`, below) or the pure-Rust
    // wasm SIMD128 kernel (wasm32 target built with `+simd128`). Keeping them under
    // one cfg means the call sites don't fork per-backend.
    println!("cargo::rustc-check-cfg=cfg(fast_gemm)");
    println!("cargo:rerun-if-env-changed=FXTRANSLATE_REQUIRE_SIMD");

    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();

    // The pure-Rust wasm SIMD128 int8 kernel needs no feature and no C++ toolchain:
    // it compiles whenever the wasm32 target is built with `simd128` enabled
    // (`-C target-feature=+simd128`). Detect it here so the plain scalar wasm build
    // keeps the scalar path. `portable` forces scalar everywhere.
    let target_features = std::env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    let wasm_simd128 = arch == "wasm32"
        && target_features.split(',').any(|f| f == "simd128")
        && std::env::var_os("CARGO_FEATURE_PORTABLE").is_none();
    if wasm_simd128 {
        println!("cargo::rustc-cfg=fast_gemm");
    }

    // When required, falling back to scalar is a build failure, not a warning.
    let require_simd = std::env::var_os("FXTRANSLATE_REQUIRE_SIMD").is_some();
    let bail = |reason: String| {
        if require_simd {
            panic!("fxtranslate: FXTRANSLATE_REQUIRE_SIMD is set but {reason}");
        }
        println!("cargo::warning=fxtranslate: {reason} — using the scalar kernel.");
    };

    // Scalar kernel unless the SIMD kernel is both requested and not opted out.
    if std::env::var_os("CARGO_FEATURE_GEMMOLOGY").is_none() {
        return;
    }
    if std::env::var_os("CARGO_FEATURE_PORTABLE").is_some() {
        bail("`portable` is set, which disables the SIMD kernel (no SIMD, no C++)".into());
        return;
    }

    // Each kernel is (define, -m flags, symbol suffix). gemm.rs picks one of them at run time; the suffix keeps their symbols (and gemmology's and xsimd's
    // namespaces, so no inline copy from the i8mm object is ever shared) apart.
    let kernels: &[(&str, &str, &str)] = match arch.as_str() {
        "aarch64" => &[("FXT_GEMM_NEON", "", "neon"), ("FXT_GEMM_I8MM", "-march=armv8.2-a+i8mm", "i8mm")],
        "x86_64" => &[
            ("FXT_GEMM_AVX2", "-mavx2", ""),
            ("FXT_GEMM_AVXVNNI", "-mavx2 -mavxvnni", "avxvnni"),
            ("FXT_GEMM_AVX512VNNI", "-mavx512f -mavx512cd -mavx512dq -mavx512bw -mavx512vnni -ffp-contract=off", "avx512vnni"),
        ],
        _ => {
            bail(format!("no SIMD kernel wired for `{arch}` yet"));
            return;
        }
    };

    let vendor = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("vendor");
    let gemmology = std::env::var_os("GEMMOLOGY_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| vendor.join("gemmology"));
    let xsimd = std::env::var_os("XSIMD_INCLUDE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| vendor.join("xsimd/include"));

    let header = gemmology.join("gemmology.h");
    if !header.exists() {
        bail(format!("gemmology headers not found at {}", header.display()));
        return;
    }

    println!("cargo:rerun-if-changed=src/gemmology_shim.cpp");
    println!("cargo:rerun-if-changed=src/shifted_neon.h");
    println!("cargo:rerun-if-changed={}", header.display());
    println!("cargo:rerun-if-env-changed=GEMMOLOGY_DIR");
    println!("cargo:rerun-if-env-changed=XSIMD_INCLUDE_DIR");

    const EXPORTS: [&str; 7] = [
        "gemmology_prepare_b",
        "gemmology_free_b",
        "gemmology_multiply",
        "gemmology_prepared_bytes",
        "gemmology_read_row",
        "gemmology_backend_name",
        "gemmology_gemm_threads",
    ];
    for (define, flag, suffix) in kernels {
        let mut build = cc::Build::new();
        build
            .cpp(true)
            .std("c++17")
            .define(define, None)
            .opt_level(3)
            .include(&gemmology)
            .include(&xsimd)
            .file("src/gemmology_shim.cpp")
            .flag_if_supported("-Wno-psabi");
        // cl.exe has no `-march` for the NEON and i8mm kernels; clang-cl keeps MSVC's runtime.
        let clang_cl = arch == "aarch64" && std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "msvc");
        if clang_cl {
            build.compiler("clang-cl");
        }
        if !flag.is_empty() {
            let msvc = build.get_compiler().is_like_msvc();
            if clang_cl {
                build.flag(format!("/clang:{flag}"));
            } else {
                // cl.exe takes a level, and never defines the VNNI macros xsimd looks for.
                let flags = match *suffix {
                    _ if !msvc => *flag,
                    "" => "/arch:AVX2",
                    "avxvnni" => "/arch:AVX2 /D__AVXVNNI__",
                    "avx512vnni" => "/arch:AVX512 /D__AVX512VNNI__",
                    _ => *flag,
                };
                for f in flags.split(' ') {
                    build.flag(f);
                }
            }
        }
        if !suffix.is_empty() {
            for name in EXPORTS {
                build.define(name, Some(format!("{name}_{suffix}").as_str()));
            }
            build.define("gemmology", Some(format!("gemmology_{suffix}").as_str()));
            build.define("xsimd", Some(format!("xsimd_{suffix}").as_str()));
        }
        if std::env::var_os("CARGO_FEATURE_GEMM_THREADS").is_some() {
            build.define("FXT_GEMM_THREADS", None);
        }
        let lib = if suffix.is_empty() { "gemmology_shim".to_string() } else { format!("gemmology_shim_{suffix}") };
        if let Err(e) = build.try_compile(&lib) {
            bail(format!("gemmology C++ build failed ({e})"));
            return;
        }
    }
    println!("cargo::rustc-cfg=gemmology_simd");
    println!("cargo::rustc-cfg=fast_gemm");
}
