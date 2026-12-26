//! Large blocks, kept out of the system's malloc: that one reuses them too, but then holds what a
//! burst of decoding freed for minutes. Here a freed block waits on a shelf for the next request of
//! its size and goes back to the system after a few seconds unused.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::thread::Thread;
use std::time::{Duration, Instant};

/// Mapped from this size up; smaller blocks are the system's.
const LARGE: usize = 1 << 20;
/// Mapped blocks start on a page, which is at least this.
const PAGE: usize = 4 << 10;
/// The most the shelf keeps, in bytes and in blocks. Past either, the oldest goes.
const MOST: usize = 128 << 20;
const PLACES: usize = 64;
/// Longer than the gap between two pictures of a chat being scrolled: each would otherwise pay to
/// have its memory mapped anew.
const UNUSED: Duration = Duration::from_secs(4);

pub struct Shelf;

#[derive(Clone, Copy)]
struct Freed {
    len: usize,
    at: usize,
    when: Instant,
}

/// Oldest first. A fixed array, so keeping a block never allocates.
struct Kept {
    blocks: [Option<Freed>; PLACES],
    count: usize,
    bytes: usize,
}

static KEPT: Mutex<Kept> = Mutex::new(Kept { blocks: [None; PLACES], count: 0, bytes: 0 });
static SWEEPER: OnceLock<Thread> = OnceLock::new();
static LIVE: AtomicUsize = AtomicUsize::new(0);

fn kept() -> MutexGuard<'static, Kept> {
    KEPT.lock().unwrap_or_else(|e| e.into_inner())
}

impl Kept {
    fn remove(&mut self, i: usize) -> Option<Freed> {
        let gone = self.blocks[i].take()?;
        self.blocks[i..self.count].rotate_left(1);
        self.count -= 1;
        self.bytes -= gone.len;
        Some(gone)
    }

    /// The most recently freed block of this length: the likeliest to still be in cache.
    fn take(&mut self, len: usize) -> Option<usize> {
        let i = self.blocks[..self.count].iter().rposition(|b| b.is_some_and(|b| b.len == len))?;
        self.remove(i).map(|b| b.at)
    }
}

/// Bytes in use in large blocks, which malloc's own counters don't see.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn live() -> usize {
    LIVE.load(Ordering::Relaxed)
}

/// Until this runs a freed block goes straight back to the system.
pub fn start() {
    SWEEPER.get_or_init(|| {
        // spawn-detached: process-lifetime allocator housekeeping, no account state.
        let sweeper = crate::thread::Builder::new().name("shelf".into()).stack_size(64 * 1024).spawn(|| {
            loop {
                while kept().count > 0 {
                    std::thread::sleep(UNUSED / 4);
                    while let Some(old) = stale() {
                        unmap(old);
                    }
                }
                std::thread::park();
            }
        });
        sweeper.expect("shelf thread").thread().clone()
    });
}

fn stale() -> Option<Freed> {
    let mut kept = kept();
    kept.blocks[0].filter(|b| b.when.elapsed() >= UNUSED)?;
    kept.remove(0)
}

/// Rounded up to an eighth of its size's power of two, so blocks of nearly one size stand in for
/// each other. The slack is never touched, so it costs addresses and no memory.
fn class(size: usize) -> usize {
    size.next_multiple_of(size.next_power_of_two() / 16)
}

fn large(layout: &Layout) -> bool {
    layout.size() >= LARGE && layout.size() <= isize::MAX as usize / 2 && layout.align() <= PAGE
}

/// A block, and whether it is fresh from the system and so zeroed.
fn get(size: usize) -> (*mut u8, bool) {
    let len = class(size);
    if let Some(at) = kept().take(len) {
        LIVE.fetch_add(len, Ordering::Relaxed);
        return (at as *mut u8, false);
    }
    let (rw, anon) = (libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANON);
    // SAFETY: a new private mapping, placed by the system.
    let at = unsafe { libc::mmap(std::ptr::null_mut(), len, rw, anon, -1, 0) };
    if at == libc::MAP_FAILED {
        return (std::ptr::null_mut(), true);
    }
    LIVE.fetch_add(len, Ordering::Relaxed);
    (at.cast(), true)
}

fn put(at: *mut u8, size: usize) {
    let block = Freed { len: class(size), at: at as usize, when: Instant::now() };
    LIVE.fetch_sub(block.len, Ordering::Relaxed);
    let Some(sweeper) = SWEEPER.get().filter(|_| block.len <= MOST) else {
        return unmap(block);
    };
    let first = loop {
        let mut kept = kept();
        if kept.count < PLACES && kept.bytes + block.len <= MOST {
            let i = kept.count;
            kept.blocks[i] = Some(block);
            kept.count += 1;
            kept.bytes += block.len;
            break i == 0;
        }
        let old = kept.remove(0);
        drop(kept);
        old.into_iter().for_each(unmap);
    };
    if first {
        sweeper.unpark();
    }
}

fn unmap(block: Freed) {
    // SAFETY: mapped by `get` at this length, freed by its owner and no longer on the shelf.
    unsafe { libc::munmap(block.at as *mut c_void, block.len) };
}

// SAFETY: a size and alignment always pick the same side, so each block returns to where it came
// from; a mapped block is as long as its class, page-aligned and in one owner's hands.
unsafe impl GlobalAlloc for Shelf {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if large(&layout) { get(layout.size()).0 } else { unsafe { System.alloc(layout) } }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if !large(&layout) {
            return unsafe { System.alloc_zeroed(layout) };
        }
        let (at, zeroed) = get(layout.size());
        if !zeroed {
            unsafe { at.write_bytes(0, layout.size()) };
        }
        at
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        if large(&layout) { put(at, layout.size()) } else { unsafe { System.dealloc(at, layout) } }
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: the caller keeps `size` within what a layout of this alignment may hold.
        let new = unsafe { Layout::from_size_align_unchecked(size, layout.align()) };
        match (large(&layout), large(&new)) {
            (false, false) => unsafe { System.realloc(at, layout, size) },
            (true, true) if class(layout.size()) == class(size) => at,
            _ => unsafe {
                let to = self.alloc(new);
                if !to.is_null() {
                    to.copy_from_nonoverlapping(at, layout.size().min(size));
                    self.dealloc(at, layout);
                }
                to
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_reused_zeroed_when_asked_and_given_back() {
        start();
        let layout = |size| Layout::from_size_align(size, 8).unwrap();
        unsafe {
            // A size nothing else in the process asks for.
            let odd = (37 << 20) + 5;
            let a = Shelf.alloc(layout(odd));
            a.write_bytes(7, odd);
            let grown = Shelf.realloc(a, layout(odd), odd + 100);
            assert_eq!(a, grown, "grows in place within its class");
            Shelf.dealloc(grown, layout(odd + 100));
            let b = Shelf.alloc_zeroed(layout(odd));
            assert_eq!(a, b, "the freed block serves the next request");
            assert!(std::slice::from_raw_parts(b, odd).iter().all(|x| *x == 0));
            b.write_bytes(9, odd);
            let small = Shelf.realloc(b, layout(odd), 1000);
            assert!(std::slice::from_raw_parts(small, 1000).iter().all(|x| *x == 9));
            let back = Shelf.realloc(small, layout(1000), 2 * LARGE);
            assert!(std::slice::from_raw_parts(back, 1000).iter().all(|x| *x == 9));
            Shelf.dealloc(back, layout(2 * LARGE));
        }
        let until = Instant::now() + UNUSED * 3;
        while kept().blocks.iter().flatten().any(|b| b.len == class((37 << 20) + 5)) {
            assert!(Instant::now() < until, "an unused block goes back to the system");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn the_shelf_keeps_no_more_than_its_share() {
        start();
        let layout = Layout::from_size_align(33 << 20, 8).unwrap();
        unsafe {
            let all: Vec<_> = (0..8).map(|_| Shelf.alloc(layout)).collect();
            all.iter().for_each(|at| Shelf.dealloc(*at, layout));
        }
        let kept = kept();
        assert!(kept.bytes <= MOST);
        assert_eq!(kept.bytes, kept.blocks.iter().flatten().map(|b| b.len).sum::<usize>());
        assert_eq!(kept.count, kept.blocks.iter().flatten().count());
    }
}
