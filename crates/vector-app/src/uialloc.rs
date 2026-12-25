//! The allocator, with a shelf of small blocks for the UI thread. A frame makes and drops a couple
//! of thousand of them, and a system allocator takes locks and checks for each: Android's costs
//! several times what glibc's does. The shelf hands the same blocks back without asking, holds a
//! bounded amount, and empties while the window rests.
//!
//! Every small block is made at its class's size, whichever thread asks, so that one freed on the
//! UI thread fits whatever that class next asks for.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// Classes step by 16 bytes from here: the sizes the system allocator has no slack beyond, so
/// rounding up to one costs no memory. glibc keeps 8 bytes of its own in each 16.
const FIRST: usize = if cfg!(all(target_os = "linux", target_env = "gnu")) { 24 } else { 16 };
const CLASSES: usize = 64;
const LARGEST: usize = FIRST + 16 * (CLASSES - 1);
/// What every system allocator aligns to unasked.
const ALIGNED: usize = 2 * size_of::<usize>();
/// The most the shelf holds.
const ROOM: usize = 512 << 10;

pub struct UiAlloc;

struct Shelf {
    heads: [*mut Free; CLASSES],
    held: usize,
}

struct Free {
    next: *mut Free,
}

struct Own(UnsafeCell<Shelf>);
// SAFETY: only the thread in `OWNER` reaches the shelf.
unsafe impl Sync for Own {}

static SHELF: Own = Own(UnsafeCell::new(Shelf { heads: [null_mut(); CLASSES], held: 0 }));
/// The thread the shelf belongs to, 0 for none.
static OWNER: AtomicUsize = AtomicUsize::new(0);

#[inline(always)]
fn this_thread() -> usize {
    // SAFETY: no preconditions.
    unsafe { libc::pthread_self() as usize }
}

#[inline(always)]
fn shelf() -> Option<*mut Shelf> {
    let owner = OWNER.load(Relaxed);
    (owner != 0 && owner == this_thread()).then(|| SHELF.0.get())
}

/// The class of a small block and the size it is made at.
#[inline(always)]
fn class(layout: &Layout) -> Option<(usize, Layout)> {
    if layout.size() > LARGEST || layout.align() > ALIGNED {
        return None;
    }
    let ix = (layout.size() + 15).saturating_sub(FIRST) / 16;
    // SAFETY: the alignment is the layout's own, and the size no larger than `LARGEST`.
    Some((ix, unsafe { Layout::from_size_align_unchecked(FIRST + 16 * ix, layout.align()) }))
}

// SAFETY: every block comes from `System` at the size its layout rounds up to, and goes back to it
// at that size; the shelf is reached by one thread alone.
unsafe impl GlobalAlloc for UiAlloc {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe {
            let Some((ix, whole)) = class(&layout) else { return System.alloc(layout) };
            if let Some(shelf) = shelf() {
                let head = (*shelf).heads[ix];
                if !head.is_null() {
                    (*shelf).heads[ix] = (*head).next;
                    (*shelf).held -= whole.size();
                    return head.cast();
                }
            }
            System.alloc(whole)
        }
    }

    #[inline]
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        unsafe {
            let Some((ix, whole)) = class(&layout) else { return System.dealloc(block, layout) };
            if let Some(shelf) = shelf()
                && (*shelf).held + whole.size() <= ROOM
            {
                let free = block.cast::<Free>();
                (*free).next = (*shelf).heads[ix];
                (*shelf).heads[ix] = free;
                (*shelf).held += whole.size();
                return;
            }
            System.dealloc(block, whole)
        }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        unsafe {
            let Some((_, whole)) = class(&layout) else { return System.alloc_zeroed(layout) };
            if shelf().is_none() {
                return System.alloc_zeroed(whole);
            }
            let block = self.alloc(layout);
            if !block.is_null() {
                block.write_bytes(0, layout.size());
            }
            block
        }
    }

    #[inline]
    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        unsafe {
            let new = Layout::from_size_align_unchecked(size, layout.align());
            match (class(&layout), class(&new)) {
                (None, None) => System.realloc(block, layout, size),
                (Some((a, _)), Some((b, _))) if a == b => block,
                (old, whole) if shelf().is_none() => {
                    System.realloc(block, old.map_or(layout, |o| o.1), whole.map_or(size, |w| w.1.size()))
                }
                _ => {
                    let moved = self.alloc(new);
                    if !moved.is_null() {
                        moved.copy_from_nonoverlapping(block, layout.size().min(size));
                        self.dealloc(block, layout);
                    }
                    moved
                }
            }
        }
    }
}

/// Gives the shelf to this thread, until the claim is dropped.
pub fn claim() -> Claim {
    Claim(OWNER.compare_exchange(0, this_thread(), Relaxed, Relaxed).is_ok(), std::marker::PhantomData)
}

/// Not `Send`: it must drop on the thread that made it.
pub struct Claim(bool, std::marker::PhantomData<*mut ()>);

impl Drop for Claim {
    fn drop(&mut self) {
        if self.0 {
            clear();
            OWNER.store(0, Relaxed);
        }
    }
}

/// Gives everything on the shelf back to the system. Call on the UI thread; elsewhere it does nothing.
pub fn clear() {
    let Some(shelf) = shelf() else { return };
    // SAFETY: this thread owns the shelf, and nothing below allocates.
    unsafe {
        for ix in 0..CLASSES {
            let mut head = std::mem::replace(&mut (*shelf).heads[ix], null_mut());
            while !head.is_null() {
                let next = (*head).next;
                System.dealloc(head.cast(), Layout::from_size_align_unchecked(FIRST + 16 * ix, ALIGNED));
                head = next;
            }
        }
        (*shelf).held = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_block_is_made_at_a_size_that_holds_every_layout_of_its_class() {
        for size in 1..=LARGEST {
            let (ix, whole) = class(&Layout::from_size_align(size, 8).unwrap()).unwrap();
            assert!(ix < CLASSES && whole.size() >= size && whole.size() < size + 16 + FIRST);
        }
        assert!(class(&Layout::from_size_align(LARGEST + 1, 8).unwrap()).is_none());
        assert!(class(&Layout::from_size_align(64, 64).unwrap()).is_none());
    }

    #[test]
    fn blocks_keep_their_contents_through_the_shelf_and_across_threads() {
        std::thread::spawn(|| {
            let made_elsewhere: Vec<Vec<u8>> = std::thread::spawn(|| (1..400).map(|n| vec![n as u8; n]).collect()).join().unwrap();
            let claim = claim();
            let mut seed = 7usize;
            let mut live = made_elsewhere;
            for round in 0..60_000 {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let (at, size) = ((seed >> 33) % live.len(), 1 + (seed >> 20) % 1_400);
                let fill = live[at][0];
                assert!(live[at].iter().all(|b| *b == fill), "round {round}");
                match seed >> 61 {
                    0..3 => live[at] = vec![round as u8; size],
                    3..6 => {
                        live[at].resize(size, fill);
                        live[at].shrink_to_fit();
                    }
                    6 => assert!(vec![0u8; size].iter().all(|b| *b == 0)),
                    _ => clear(),
                }
            }
            // Some freed by a thread without the shelf.
            let rest = live.split_off(live.len() / 2);
            std::thread::spawn(move || drop(rest)).join().unwrap();
            drop(live);
            if claim.0 {
                assert!(unsafe { (*SHELF.0.get()).held } <= ROOM);
                clear();
                assert_eq!(unsafe { (*SHELF.0.get()).held }, 0);
            }
        })
        .join()
        .unwrap();
    }
}
