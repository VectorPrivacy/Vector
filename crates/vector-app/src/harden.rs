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

#[cfg(target_os = "android")]
mod imp {
    pub fn apply() {
        // SAFETY: plain integer arguments.
        unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0) };
    }
}

#[cfg(target_os = "linux")]
mod imp {
    // Not PR_SET_DUMPABLE: xdg-desktop-portal then refuses file pickers and screen sharing
    // (flatpak/xdg-desktop-portal#1490). Core dumps alone can be turned off.
    pub fn apply() {
        let none = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: reads one initialised rlimit.
        unsafe { libc::setrlimit(libc::RLIMIT_CORE, &none) };
    }
}

// Not the Microsoft-signed-only DLL policy: the GPU driver draws in this process.
#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    const SE_KERNEL_OBJECT: u32 = 6;
    const DACL_SECURITY_INFORMATION: u32 = 4;
    const DENY_ACCESS: u32 = 3;
    const TRUSTEE_IS_NAME: u32 = 1;
    const TRUSTEE_IS_WELL_KNOWN_GROUP: u32 = 5;
    /// PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_DUP_HANDLE
    const MEMORY_ACCESS: u32 = 0x0010 | 0x0020 | 0x0040;

    #[repr(C)]
    struct Trustee {
        multiple: *const c_void,
        multiple_operation: u32,
        form: u32,
        kind: u32,
        name: *const u8,
    }

    #[repr(C)]
    struct ExplicitAccess {
        permissions: u32,
        mode: u32,
        inheritance: u32,
        trustee: Trustee,
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn GetSecurityInfo(
            handle: *mut c_void, object: u32, info: u32, owner: *mut *mut c_void, group: *mut *mut c_void,
            dacl: *mut *mut c_void, sacl: *mut *mut c_void, descriptor: *mut *mut c_void,
        ) -> u32;
        fn SetEntriesInAclA(count: u32, entries: *const ExplicitAccess, old: *const c_void, new: *mut *mut c_void) -> u32;
        fn SetSecurityInfo(
            handle: *mut c_void, object: u32, info: u32, owner: *const c_void, group: *const c_void,
            dacl: *const c_void, sacl: *const c_void,
        ) -> u32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn LocalFree(memory: *mut c_void) -> *mut c_void;
    }

    pub fn apply() {
        let entry = ExplicitAccess {
            permissions: MEMORY_ACCESS,
            mode: DENY_ACCESS,
            inheritance: 0,
            trustee: Trustee {
                multiple: null(),
                multiple_operation: 0,
                form: TRUSTEE_IS_NAME,
                kind: TRUSTEE_IS_WELL_KNOWN_GROUP,
                name: c"Everyone".as_ptr().cast(),
            },
        };
        // SAFETY: the current-process pseudo handle, out pointers to locals, and each buffer the
        // system allocates freed once, after its last use.
        unsafe {
            let (mut old, mut descriptor, mut new) = (null_mut(), null_mut(), null_mut());
            let process = GetCurrentProcess();
            // The deny entry joins the existing list: replacing it would shut Explorer out too.
            if GetSecurityInfo(process, SE_KERNEL_OBJECT, DACL_SECURITY_INFORMATION, null_mut(), null_mut(), &mut old, null_mut(), &mut descriptor) != 0 {
                return;
            }
            if !old.is_null() && SetEntriesInAclA(1, &entry, old, &mut new) == 0 && !new.is_null() {
                SetSecurityInfo(process, SE_KERNEL_OBJECT, DACL_SECURITY_INFORMATION, null(), null(), new, null());
                LocalFree(new);
            }
            LocalFree(descriptor);
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "android", target_os = "linux", windows)))]
mod imp {
    pub fn apply() {}
}

#[cfg(all(test, windows))]
mod tests {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, id: u32) -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    fn opens(access: u32) -> bool {
        // SAFETY: a handle that opened is closed at once.
        unsafe {
            let handle = OpenProcess(access, 0, std::process::id());
            !handle.is_null() && CloseHandle(handle) != 0
        }
    }

    #[test]
    fn memory_reads_are_refused_and_nothing_else_is() {
        super::imp::apply();
        assert!(!opens(0x0010), "VM_READ");
        assert!(opens(0x1000), "QUERY_LIMITED_INFORMATION");
    }
}
