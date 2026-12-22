//! Android gives a process 128 pthread keys and Rust's std takes one for every `thread_local!`,
//! aborting when none is left. The link wraps the four key calls (build.rs) so that everything in
//! the library shares a single real key, which holds each thread's table of virtual ones.

use std::ffi::{c_int, c_void};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use libc::pthread_key_t;

const KEYS: usize = 1024;
/// How often a thread's exit goes round again for values its destructors set.
const ROUNDS: usize = 4;

type Destructor = unsafe extern "C" fn(*mut c_void);

#[cfg(target_os = "android")]
use real::{create as real_create, delete as real_delete, get as real_get, set as real_set};
#[cfg(target_os = "android")]
mod real {
    use super::*;
    unsafe extern "C" {
        #[link_name = "__real_pthread_key_create"]
        pub fn create(key: *mut pthread_key_t, destructor: Option<Destructor>) -> c_int;
        #[link_name = "__real_pthread_key_delete"]
        pub fn delete(key: pthread_key_t) -> c_int;
        #[link_name = "__real_pthread_getspecific"]
        pub fn get(key: pthread_key_t) -> *mut c_void;
        #[link_name = "__real_pthread_setspecific"]
        pub fn set(key: pthread_key_t, value: *const c_void) -> c_int;
    }
}
#[cfg(not(target_os = "android"))]
use libc::{pthread_getspecific as real_get, pthread_key_delete as real_delete, pthread_setspecific as real_set};
#[cfg(not(target_os = "android"))]
unsafe fn real_create(key: *mut pthread_key_t, destructor: Option<Destructor>) -> c_int {
    // SAFETY: the caller's pointer, passed on.
    unsafe { libc::pthread_key_create(key, destructor) }
}

/// Odd while the key is taken; a reused key gets a new number, so old values read as unset.
static TAKEN: [AtomicUsize; KEYS] = [const { AtomicUsize::new(0) }; KEYS];
static DESTRUCTORS: [AtomicUsize; KEYS] = [const { AtomicUsize::new(0) }; KEYS];
/// The one real key, plus one; zero until made.
static HOST: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
struct Slot {
    taken: usize,
    value: *mut c_void,
}

/// How many virtual keys are in use.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn in_use() -> usize {
    TAKEN.iter().filter(|t| t.load(SeqCst) % 2 == 1).count()
}

fn host() -> Option<pthread_key_t> {
    let made = HOST.load(SeqCst);
    if made != 0 {
        return Some((made - 1) as pthread_key_t);
    }
    let mut key: pthread_key_t = 0;
    // No `Once`: it may itself want a key.
    // SAFETY: a local out-pointer and a destructor of the right type.
    if unsafe { real_create(&mut key, Some(thread_exit)) } != 0 {
        return None;
    }
    match HOST.compare_exchange(0, key as usize + 1, SeqCst, SeqCst) {
        Ok(_) => Some(key),
        Err(first) => {
            // SAFETY: made just above and never handed out.
            unsafe { real_delete(key) };
            Some((first - 1) as pthread_key_t)
        }
    }
}

/// A live virtual key's index and generation.
fn live(key: pthread_key_t) -> Option<(usize, usize)> {
    let at = (key as usize).checked_sub(1)?;
    let taken = TAKEN.get(at)?.load(SeqCst);
    (taken % 2 == 1).then_some((at, taken))
}

/// This thread's table, or null before its first value.
fn table() -> *mut Slot {
    let made = HOST.load(SeqCst);
    if made == 0 {
        return null_mut();
    }
    // SAFETY: the host key, which is never deleted.
    unsafe { real_get((made - 1) as pthread_key_t).cast() }
}

unsafe extern "C" fn thread_exit(table: *mut c_void) {
    let slots: *mut Slot = table.cast();
    let Some(host) = host() else { return };
    // The system cleared the key before calling: destructors must still find this table.
    // SAFETY: the host key and the table it just held.
    unsafe { real_set(host, table) };
    for _ in 0..ROUNDS {
        let mut ran = false;
        for at in 0..KEYS {
            // SAFETY: the table has KEYS slots; no reference outlives the destructor call.
            let slot = unsafe { *slots.add(at) };
            if slot.value.is_null() || slot.taken != TAKEN[at].load(SeqCst) {
                continue;
            }
            let destructor = DESTRUCTORS[at].load(SeqCst);
            if destructor == 0 {
                continue;
            }
            // SAFETY: as above; the address was stored from a `Destructor`.
            unsafe {
                (*slots.add(at)).value = null_mut();
                std::mem::transmute::<usize, Destructor>(destructor)(slot.value);
            }
            ran = true;
        }
        if !ran {
            break;
        }
    }
    // SAFETY: unset first, so nothing reads the table once freed.
    unsafe {
        real_set(host, std::ptr::null());
        libc::free(table);
    }
}

/// # Safety
/// As `pthread_key_create`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wrap_pthread_key_create(key: *mut pthread_key_t, destructor: Option<Destructor>) -> c_int {
    if host().is_none() {
        return libc::EAGAIN;
    }
    for (at, taken) in TAKEN.iter().enumerate() {
        let seen = taken.load(SeqCst);
        if seen % 2 == 0 && taken.compare_exchange(seen, seen + 1, SeqCst, SeqCst).is_ok() {
            DESTRUCTORS[at].store(destructor.map_or(0, |d| d as usize), SeqCst);
            // SAFETY: the caller's out-pointer.
            unsafe { *key = (at + 1) as pthread_key_t };
            return 0;
        }
    }
    libc::EAGAIN
}

/// # Safety
/// As `pthread_key_delete`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wrap_pthread_key_delete(key: pthread_key_t) -> c_int {
    match live(key) {
        Some((at, taken)) if TAKEN[at].compare_exchange(taken, taken + 1, SeqCst, SeqCst).is_ok() => 0,
        _ => libc::EINVAL,
    }
}

/// # Safety
/// As `pthread_getspecific`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wrap_pthread_getspecific(key: pthread_key_t) -> *mut c_void {
    let table = table();
    match live(key) {
        Some((at, taken)) if !table.is_null() => {
            // SAFETY: `at` is under KEYS, the table's length.
            let slot = unsafe { *table.add(at) };
            if slot.taken == taken { slot.value } else { null_mut() }
        }
        _ => null_mut(),
    }
}

/// # Safety
/// As `pthread_setspecific`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wrap_pthread_setspecific(key: pthread_key_t, value: *const c_void) -> c_int {
    let Some((at, taken)) = live(key) else { return libc::EINVAL };
    let Some(host) = host() else { return libc::ENOMEM };
    let mut table = table();
    if table.is_null() {
        // libc's allocator, not Rust's: a global allocator may keep thread locals of its own.
        // SAFETY: zeroed bytes are empty slots.
        table = unsafe { libc::calloc(KEYS, size_of::<Slot>()) }.cast();
        if table.is_null() {
            return libc::ENOMEM;
        }
        // SAFETY: the host key and a fresh table it now owns.
        if unsafe { real_set(host, table.cast()) } != 0 {
            // SAFETY: never published.
            unsafe { libc::free(table.cast()) };
            return libc::ENOMEM;
        }
    }
    // SAFETY: `at` is under KEYS, the table's length.
    unsafe { *table.add(at) = Slot { taken, value: value.cast_mut() } };
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    fn key(destructor: Option<Destructor>) -> pthread_key_t {
        let mut key = 0;
        assert_eq!(unsafe { __wrap_pthread_key_create(&mut key, destructor) }, 0);
        key
    }

    static DROPPED: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "C" fn count(value: *mut c_void) {
        DROPPED.fetch_add(value as usize, SeqCst);
    }

    #[test]
    fn far_more_keys_than_android_has_keep_each_threads_values() {
        let keys: Vec<_> = (0..300).map(|_| key(Some(count))).collect();
        let held = keys.clone();
        std::thread::spawn(move || {
            for &k in &held {
                assert!(unsafe { __wrap_pthread_getspecific(k) }.is_null());
                assert_eq!(unsafe { __wrap_pthread_setspecific(k, 1 as *const c_void) }, 0);
            }
            assert!(held.iter().all(|&k| unsafe { __wrap_pthread_getspecific(k) } as usize == 1));
        })
        .join()
        .unwrap();
        assert_eq!(DROPPED.load(SeqCst), 300, "each value's destructor ran at exit");
        assert!(keys.iter().all(|&k| unsafe { __wrap_pthread_getspecific(k) }.is_null()));

        unsafe { __wrap_pthread_setspecific(keys[0], 7 as *const c_void) };
        assert_eq!(unsafe { __wrap_pthread_key_delete(keys[0]) }, 0);
        let reused = key(None);
        assert!(unsafe { __wrap_pthread_getspecific(reused) }.is_null(), "a new key starts unset");
        for k in keys.into_iter().skip(1).chain([reused]) {
            assert_eq!(unsafe { __wrap_pthread_key_delete(k) }, 0);
        }
    }
}
