//! Free space on the volume holding a path, so a transfer too big for the disk is refused up
//! front instead of failing on a write halfway through.

use std::path::Path;

/// Bytes available to this process on the volume holding `path` (or its nearest existing parent).
/// None where the platform can't say: the transfer then goes ahead.
pub fn free_bytes(path: &Path) -> Option<u64> {
    let mut probe = path;
    while !probe.exists() {
        probe = probe.parent()?;
    }
    imp::free(probe)
}

/// Err with a plain sentence when the volume holding `path` has less than `need` bytes free.
pub fn ensure_room(path: &Path, need: u64) -> Result<(), String> {
    match free_bytes(path) {
        Some(free) if free < need => Err(format!(
            "Not enough free disk space: this needs {}, and {} is free.",
            crate::crypto::format_bytes(need),
            crate::crypto::format_bytes(free),
        )),
        _ => Ok(()),
    }
}

#[cfg(unix)]
mod imp {
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    pub fn free(path: &Path) -> Option<u64> {
        let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
        let mut st = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
        // SAFETY: `c` is NUL-terminated and `st` is a writable statvfs.
        if unsafe { libc::statvfs(c.as_ptr(), st.as_mut_ptr()) } != 0 {
            return None;
        }
        // SAFETY: statvfs returned 0, so it filled `st`.
        let st = unsafe { st.assume_init() };
        Some((st.f_bavail as u64).saturating_mul(st.f_frsize as u64))
    }
}

#[cfg(windows)]
mod imp {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(dir: *const u16, avail: *mut u64, total: *mut u64, free: *mut u64) -> i32;
    }

    pub fn free(path: &Path) -> Option<u64> {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let mut avail = 0u64;
        // SAFETY: `wide` is NUL-terminated and `avail` is a valid out pointer; the others may be null.
        let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, std::ptr::null_mut(), std::ptr::null_mut()) };
        (ok != 0).then_some(avail)
    }
}

#[cfg(not(any(unix, windows)))]
mod imp {
    pub fn free(_: &std::path::Path) -> Option<u64> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_temp_volume_reports_room_and_an_absurd_need_is_refused() {
        let dir = std::env::temp_dir();
        assert!(free_bytes(&dir).is_some_and(|f| f > 0));
        assert!(ensure_room(&dir, 1).is_ok());
        assert!(ensure_room(&dir, u64::MAX).is_err());
    }
}
