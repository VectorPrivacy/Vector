//! The emoji and kaomoji tables, generated from the Tauri client's own datasets
//! (`src/js/emoji.js`, `src/components/lib/kaomoji.js`), so both clients list, name and rank the same.

use std::fmt::Write;

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let start = line.find(&format!("{key}: '"))? + key.len() + 3;
    let len = line[start..].find('\'')?;
    Some(&line[start..start + len])
}

#[path = "build/webstub.rs"]
mod webstub;

fn git(args: &[&str]) -> Option<String> {
    let out = std::process::Command::new("git").args(args).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (out.status.success() && !text.is_empty()).then_some(text)
}

/// The commit this build is of: test builds share a version number.
fn stamp_commit() {
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    let commit = git(&["rev-parse", "--short=9", "HEAD"])
        .or_else(|| std::env::var("GITHUB_SHA").ok().map(|s| s.chars().take(9).collect()))
        .unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=VECTOR_COMMIT={commit}");
    // Written by every commit and checkout. A missing path would rerun this script every build.
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"]).filter(|p| std::path::Path::new(p).exists()) {
        println!("cargo:rerun-if-changed={log}");
    }
}

fn main() {
    stamp_commit();
    // ScreenCaptureKit arrives in macOS 12.3: weakly linked, 12.0-12.2 open without native screen audio.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-arg=-Wl,-weak_framework,ScreenCaptureKit");
    }
    // Android ships the library in the APK: fold identical code and pack relative relocations
    // (APS2, API 23+). `all`, as LTO bitcode carries no address-significance table for `safe`,
    // and Rust never promises distinct function addresses.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg=-Wl,--icf=all");
        println!("cargo:rustc-link-arg=-Wl,--pack-dyn-relocs=android");
        // Android has 128 pthread keys, fewer than the client's thread locals: src/tlskeys.rs.
        for call in ["pthread_key_create", "pthread_key_delete", "pthread_getspecific", "pthread_setspecific"] {
            println!("cargo:rustc-link-arg=-Wl,--wrap={call}");
        }
        // rav1d's x86 asm reaches its Rust tables PC-relative, which a preemptible export refuses.
        if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64") {
            println!("cargo:rustc-link-arg=-Wl,-Bsymbolic");
        }
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        keep_el9();
    }
    // libjxl, statically linked, for sending JPEG XL. A docs-only check links nothing.
    println!("cargo:rerun-if-env-changed=DOCS_RS");
    let wasm = std::env::var("CARGO_CFG_TARGET_FAMILY").is_ok_and(|f| f.split(',').any(|f| f == "wasm"));
    if wasm {
        webstub::generate(WEB_STUBS);
    }
    if std::env::var_os("DOCS_RS").is_none() && !wasm {
        // jpegxl-src asks MSVC for the static CRT; everything else here links the DLL one. A
        // toolchain file's plain variable shadows its cache entry.
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            let file = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("jxl-crt.cmake");
            std::fs::write(&file, "set(CMAKE_MSVC_RUNTIME_LIBRARY \"MultiThreadedDLL\")\n").unwrap();
            // SAFETY: the build script is single-threaded here.
            unsafe { std::env::set_var("CMAKE_TOOLCHAIN_FILE", file.to_string_lossy().replace('\\', "/")) };
        }
        jpegxl_src::build();
    }
    let src = concat!(env!("CARGO_MANIFEST_DIR"), "/shared/ui/data/emoji.js");
    println!("cargo:rerun-if-changed={src}");
    let js = std::fs::read_to_string(src).expect("emoji dataset");
    let mut out = String::from("pub static EMOJIS: &[Emoji] = &[\n");
    // The dataset's own section comments are its categories.
    const GROUPS: [&str; 9] = ["Smileys & Emotion", "People & Body", "Animals & Nature", "Food & Drink", "Travel & Places", "Activities", "Objects", "Symbols", "Flags"];
    let mut group = 0usize;
    for line in js.lines() {
        let t = line.trim();
        if t.starts_with("// Apply") {
            break;
        }
        if let Some(g) = t.strip_prefix("// ").and_then(|n| GROUPS.iter().position(|g| *g == n)) {
            group = g;
        }
        let Some(emoji) = field(t, "emoji") else {
            continue;
        };
        let name = field(t, "name").unwrap_or("").to_lowercase();
        let display = field(t, "display").unwrap_or("");
        let shortcode = match field(t, "shortcode") {
            Some(s) => s.to_string(),
            None => {
                let s: String = display
                    .to_lowercase()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                    .collect();
                let mut collapsed = String::new();
                for c in s.chars() {
                    if c == '_' && collapsed.ends_with('_') {
                        continue;
                    }
                    collapsed.push(c);
                }
                collapsed.trim_matches('_').to_string()
            }
        };
        let freq: u8 = t
            .find("freq: ")
            .and_then(|i| {
                t[i + 6..]
                    .split(|c: char| !c.is_ascii_digit())
                    .next()?
                    .parse()
                    .ok()
            })
            .unwrap_or(99);
        writeln!(out, "    Emoji {{ emoji: {emoji:?}, name: {name:?}, display: {display:?}, shortcode: {shortcode:?}, freq: {freq}, group: {group} }},").unwrap();
    }
    out.push_str("];\n");
    let dest = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("emoji_data.rs");
    std::fs::write(dest, out).unwrap();
    kaomoji();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        licences();
    }
    icons();
    windows_resources();
    twemoji();
    if std::env::var_os("CARGO_FEATURE_VIDEO_STATIC").is_some() {
        link_ffmpeg_system_libs();
    }
}

/// The AppImage runs on RHEL 9 and its rebuilds: build/el9.c.
fn keep_el9() {
    println!("cargo:rerun-if-changed=build/el9.c");
    for object in cc::Build::new().file("build/el9.c").compile_intermediates() {
        println!("cargo:rustc-link-arg-bin=vector-app={}", object.display());
    }
    for symbol in ["hypot", "hypotf", "_ZNSt18condition_variable4waitERSt11unique_lockISt5mutexE"] {
        println!("cargo:rustc-link-arg-bin=vector-app=-Wl,--wrap={symbol}");
    }
}

/// ffmpeg-sys-next links FFmpeg's own static libraries but not what they need from the
/// system (libm, frameworks); the build's pkg-config files list those.
fn link_ffmpeg_system_libs() {
    println!("cargo:rerun-if-env-changed=FFMPEG_DIR");
    let dir = std::env::var("FFMPEG_DIR")
        .expect("video-static needs FFMPEG_DIR=native-deps/ffmpeg/<target> (scripts/build-ffmpeg.sh)");
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let mut seen = std::collections::HashSet::new();
    let pc_dir = std::path::Path::new(&dir).join("lib/pkgconfig");
    for entry in std::fs::read_dir(&pc_dir).expect("FFMPEG_DIR has no lib/pkgconfig").flatten() {
        let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
        for line in text.lines().filter(|l| l.starts_with("Libs:") || l.starts_with("Libs.private:")) {
            let mut tokens = line.split_whitespace().skip(1);
            while let Some(t) = tokens.next() {
                let lib = if t == "-framework" {
                    tokens.next().map(|f| format!("framework={f}"))
                } else if let Some(l) = t.strip_prefix("-l").or_else(|| t.strip_suffix(".lib")) {
                    // MSVC keeps libm and atomics in its CRT.
                    let crt = target_os == "windows" && matches!(l, "m" | "atomic");
                    (!l.starts_with("av") && !l.starts_with("sw") && !crt).then(|| l.to_string())
                } else if t == "-pthread" && target_os == "linux" {
                    Some("pthread".into())
                } else {
                    None
                };
                if let Some(lib) = lib.filter(|l| seen.insert(l.clone())) {
                    println!("cargo:rustc-link-lib={lib}");
                }
            }
        }
    }
}

/// The JS string literals on a line, unescaped.
fn literals(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '\'' && c != '"' {
            continue;
        }
        let mut s = String::new();
        while let Some(d) = chars.next() {
            match d {
                '\\' => s.extend(chars.next()),
                d if d == c => break,
                d => s.push(d),
            }
        }
        out.push(s);
    }
    out
}

/// The open source credits, which only the macOS menu bar opens.
fn licences() {
    use std::io::Write as _;
    let src = concat!(env!("CARGO_MANIFEST_DIR"), "/licences/licences.json");
    println!("cargo:rerun-if-changed={src}");
    let json = std::fs::read(src).expect("licences.json");
    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("licences.br");
    brotli::CompressorWriter::new(std::fs::File::create(out).unwrap(), 1 << 16, 11, 24).write_all(&json).unwrap();
}

fn kaomoji() {
    let src = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/shared/ui/data/kaomoji.js"
    );
    println!("cargo:rerun-if-changed={src}");
    let js = std::fs::read_to_string(src).expect("kaomoji dataset");
    let mut out = String::from("pub static KAOMOJI: &[Category] = &[\n");
    let mut open = false;
    for line in js.lines() {
        let t = line.trim();
        if t.starts_with("{ name:") {
            if open {
                out.push_str("    ] },\n");
            }
            let name = &literals(t)[0];
            writeln!(out, "    Category {{ name: {name:?}, items: &[").unwrap();
            open = true;
        } else if open && t.starts_with('[') {
            let l = literals(t);
            writeln!(
                out,
                "        Kaomoji {{ face: {:?}, name: {:?}, tags: {:?} }},",
                l[0], l[1], l[2]
            )
            .unwrap();
        }
    }
    if open {
        out.push_str("    ] },\n");
    }
    out.push_str("];\n");
    let dest = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("kaomoji_data.rs");
    std::fs::write(dest, out).unwrap();
}

/// Modules Vector Web compiles as stand-ins until each is ported to the browser.
const WEB_STUBS: &[&str] = &[
    "backend/install",
    "backend/archive",
    "backend/mediaport",
    "backend/biometric",
    "backend/stream",
    "backend/standby",
    "backend/updates",
    "fileclip",
    "winstate",
    "paste_md",
    "shared__animated_webp=../shared/src/shared/animated_webp.rs",
];

/// The Tauri client's icons less what this client draws from a file of its own.
fn icons() {
    const OWN: [&str; 1] = ["login/cctv.png"];
    let from = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("shared/ui/icons");
    println!("cargo:rerun-if-changed={}", from.display());
    let to = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("icons");
    // Afresh each time, so an icon removed or renamed there goes from here.
    let _ = std::fs::remove_dir_all(&to);
    let mut dirs = vec![std::path::PathBuf::new()];
    while let Some(dir) = dirs.pop() {
        std::fs::create_dir_all(to.join(&dir)).expect("icons copy");
        for entry in std::fs::read_dir(from.join(&dir)).expect("icons folder") {
            let entry = entry.expect("icon entry");
            let path = dir.join(entry.file_name());
            if entry.path().is_dir() {
                dirs.push(path);
            } else if !OWN.iter().any(|own| path == std::path::Path::new(own)) {
                std::fs::copy(entry.path(), to.join(&path)).expect("icon copy");
            }
        }
    }
}

/// Twemoji, and Noto's art for the emoji it lacks, each file brotli-compressed on its own so one emoji decodes without the rest: 3.7 MB
/// of SVG becomes 1.5 MB in the binary. A 64 KiB window bounds the decoder's buffer.
fn twemoji() {
    use std::io::Write as _;
    // Twemoji's file wins: the later folder only fills gaps.
    let mut files = std::collections::BTreeMap::new();
    for dir in ["/shared/ui/twemoji/svg", "/shared/ui/noto-emoji"] {
        let dir = format!("{}{dir}", env!("CARGO_MANIFEST_DIR"));
        println!("cargo:rerun-if-changed={dir}");
        for e in std::fs::read_dir(dir).expect("emoji folder").map(|e| e.expect("emoji entry")) {
            let name = e.file_name().into_string().expect("emoji name");
            if name.ends_with(".svg") {
                files.entry(name).or_insert_with(|| e.path());
            }
        }
    }
    let mut blob = Vec::new();
    let mut index = String::from("pub static TWEMOJI: &[(&str, u32, u32)] = &[\n");
    for (name, path) in files {
        let svg = std::fs::read(path).expect("twemoji file");
        let start = blob.len();
        {
            let mut w = brotli::CompressorWriter::new(&mut blob, 4096, 11, 16);
            w.write_all(&svg).unwrap();
        }
        writeln!(index, "    ({name:?}, {start}, {}),", blob.len() - start).unwrap();
    }
    index.push_str("];\n");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::write(out.join("twemoji.br"), blob).unwrap();
    std::fs::write(out.join("twemoji_index.rs"), index).unwrap();
}

/// Vector's icon as resource 1 (the exe's own icon, and the one GPUI gives its windows) and its
/// version info. GPUI embeds the manifest.
fn windows_resources() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || std::env::var_os("DOCS_RS").is_some() {
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/windows");
    println!("cargo:rerun-if-changed={}", dir.join("icon.ico").display());
    let version = env!("CARGO_PKG_VERSION");
    let mut n = version.split(['.', '-']).map(|p| p.parse::<u16>().unwrap_or(0)).chain(std::iter::repeat(0));
    let v = [n.next().unwrap(), n.next().unwrap(), n.next().unwrap(), n.next().unwrap()];
    let rc = format!(
        r#"1 ICON "icon.ico"
1 VERSIONINFO
FILEVERSION {a},{b},{c},{d}
PRODUCTVERSION {a},{b},{c},{d}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "Vector Privacy"
      VALUE "LegalCopyright", "Copyright (C) 2026 Vector Privacy"
      VALUE "InternalName", "Vector"
      VALUE "FileDescription", "Vector"
      VALUE "FileVersion", "{version}"
      VALUE "ProductName", "Vector"
      VALUE "ProductVersion", "{version}"
      VALUE "OriginalFilename", "Vector.exe"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        a = v[0],
        b = v[1],
        c = v[2],
        d = v[3],
    );
    let file = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("vector.rc");
    std::fs::write(&file, rc).expect("vector.rc");
    embed_resource::compile(&file, embed_resource::ParamsIncludeDirs([&dir])).manifest_optional().expect("Windows resources");
}
