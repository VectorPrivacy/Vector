//! Our kernels behind the table ggml's `vector` buffer type calls (patch 0020 of the whisper.cpp
//! patches), so graphs built inside a C library run on them.

use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::q4::Kernel;
use crate::q8;

/// `struct ggml_vector_kernels`.
#[repr(C)]
pub struct Kernels {
    packed_size: unsafe extern "C" fn(i64, i64) -> usize,
    pack: unsafe extern "C" fn(*const c_void, i64, i64, *mut c_void),
    work_size: unsafe extern "C" fn(i64, i64) -> usize,
    prepare: unsafe extern "C" fn(*mut c_void),
    quantize: unsafe extern "C" fn(*const f32, i64, i64, i64, *mut c_void),
    mul: unsafe extern "C" fn(*const c_void, i64, i64, i64, *mut c_void, i32, *mut f32),
}

static KERNELS: Kernels = Kernels { packed_size, pack, work_size, prepare, quantize, mul };

/// The table to register, where this CPU has a kernel.
pub fn kernels() -> Option<&'static Kernels> {
    Kernel::best().map(|_| &KERNELS)
}

/// The scratch starts with the next row tile no thread has taken, then the vectors' scales,
/// sums and bytes.
const HEAD: usize = 64;

fn view(work: *mut c_void, cols: i64, n: i64) -> q8::Vectors {
    let (blocks, n) = (cols as usize / 32, n as usize);
    // SAFETY: `work_size` asked for room for all of it.
    unsafe {
        let scale = work.cast::<u8>().add(HEAD).cast::<f32>();
        let sum = scale.add(blocks * n).cast::<i32>();
        q8::Vectors { blocks, n, scale, sum, values: sum.add(blocks * n).cast::<i8>() }
    }
}

unsafe extern "C" fn packed_size(cols: i64, rows: i64) -> usize {
    q8::size(cols as usize, rows as usize)
}

unsafe extern "C" fn pack(from: *const c_void, cols: i64, rows: i64, to: *mut c_void) {
    let (cols, rows) = (cols as usize, rows as usize);
    // SAFETY: ggml hands a whole Q8_0 tensor and a buffer of `packed_size` bytes.
    unsafe {
        let from = std::slice::from_raw_parts(from.cast::<u8>(), rows * (cols / 32) * 34);
        let to = std::slice::from_raw_parts_mut(to.cast::<u8>(), q8::size(cols, rows));
        q8::pack(from, cols, rows, to);
    }
}

unsafe extern "C" fn work_size(cols: i64, n: i64) -> usize {
    let (blocks, n) = (cols as usize / 32, n as usize);
    HEAD + n * blocks * (8 + 32)
}

unsafe extern "C" fn prepare(work: *mut c_void) {
    // SAFETY: the scratch is aligned for any type and one thread prepares it.
    unsafe { (*work.cast::<AtomicUsize>()).store(0, Ordering::Relaxed) };
}

unsafe extern "C" fn quantize(x: *const f32, cols: i64, n: i64, v: i64, work: *mut c_void) {
    // SAFETY: `x` is a row of `cols` floats, and only this thread has vector `v`.
    unsafe { view(work, cols, n).set(v as usize, std::slice::from_raw_parts(x, cols as usize)) };
}

unsafe extern "C" fn mul(packed: *const c_void, cols: i64, rows: i64, n: i64, work: *mut c_void, nth: i32, out: *mut f32) {
    let Some(kernel) = Kernel::best() else { return };
    let (cols_, rows) = (cols as usize, rows as usize);
    let tiles = rows.div_ceil(16);
    let step = (tiles / (nth.max(1) as usize * 8)).max(1);
    // SAFETY: ggml's barrier has put every vector in the scratch, each thread takes its own
    // tiles, and `out` holds a row of the matrix per vector.
    unsafe {
        let next = &*work.cast::<AtomicUsize>();
        let packed = std::slice::from_raw_parts(packed.cast::<u8>(), q8::size(cols_, rows));
        loop {
            let from = next.fetch_add(step, Ordering::Relaxed);
            if from >= tiles {
                break;
            }
            q8::mul(kernel, packed, rows, view(work, cols, n), from..(from + step).min(tiles), out);
        }
    }
}
