//! Keeps other programs out of this one's memory, where the system allows it without breaking
//! anything Vector needs. It stops passive readers, not an attacker with administrator rights.

/// Measuring builds attach profilers and heap tools, so they stay open.
const OPEN: bool = cfg!(any(
    debug_assertions,
    feature = "devctl",
    feature = "dhat-heap",
    feature = "alloc-owners",
    feature = "test-build",
));

/// Call before any secret is in memory.
pub(crate) fn apply() {
    if !OPEN {
        imp::apply();
    }
}

#[cfg(target_os = "macos")]
mod imp {
    pub fn apply() {
        // SAFETY: PT_DENY_ATTACH takes no pointers that are read.
        unsafe { libc::ptrace(libc::PT_DENY_ATTACH, 0, std::ptr::null_mut(), 0) };
    }
}

#[cfg(target_os = "linux")]
mod imp {
    // Not PR_SET_DUMPABLE: xdg-desktop-portal then refuses file pickers and screen sharing
    // (flatpak/xdg-desktop-portal#1490). Core dumps alone can be turned off.
    pub fn apply() {
        let mut core = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: reads and writes one rlimit this frame owns.
        unsafe {
            if libc::getrlimit(libc::RLIMIT_CORE, &mut core) == 0 {
                // The soft limit alone, so a program launched from Vector can raise it again.
                core.rlim_cur = 0;
                libc::setrlimit(libc::RLIMIT_CORE, &core);
            }
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
mod imp {
    pub fn apply() {}
}
