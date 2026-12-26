# Test-only: the general decode takes no picture past 192 MB on a 32-bit phone.
p = "src/crates/vector-app/src/media.rs"
s = open(p).read()
old = "        image::Limits::default().reserve(dec.total_bytes()).ok()?;\n"
assert s.count(old) == 1
new = """        let mut limits = image::Limits::default();
        if cfg!(all(target_os = "android", target_pointer_width = "32")) {
            // Past this a 32-bit address space may have no gap left, and a failed allocation aborts.
            limits.max_alloc = Some(192 << 20);
        }
        limits.reserve(dec.total_bytes()).ok()?;
"""
open(p, "w").write(s.replace(old, new))
