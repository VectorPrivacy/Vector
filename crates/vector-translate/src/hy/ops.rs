//! Our own kernels as custom nodes in ggml's graph, run on its threads.

use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use vector_ai::q4;
use whisper_rs_sys as g;

/// A matrix the model multiplies by.
pub enum Weight {
    Ggml(*mut g::ggml_tensor),
    Ours(q4::Matrix),
}

struct Mul {
    matrix: *const q4::Matrix,
    x: *const UnsafeCell<q4::Vectors>,
    /// The next row tile no thread has taken: cores of unequal speed finish together.
    next: AtomicUsize,
}

struct Rows {
    matrix: *const q4::Matrix,
    ids: Vec<i32>,
}

/// The custom nodes of one graph. It must outlive the graph's compute, as must the weights.
pub struct Graph {
    ctx: *mut g::ggml_context,
    /// Each quantised input: the tensor, its node, and where the node puts it.
    quantised: Vec<(*mut g::ggml_tensor, *mut g::ggml_tensor, Box<UnsafeCell<q4::Vectors>>)>,
    // Boxed: the nodes point at these, which must not move as the lists grow.
    #[allow(clippy::vec_box)]
    muls: Vec<Box<Mul>>,
    #[allow(clippy::vec_box)]
    rows: Vec<Box<Rows>>,
}

impl Graph {
    pub fn new(ctx: *mut g::ggml_context) -> Graph {
        Graph { ctx, quantised: Vec::new(), muls: Vec::new(), rows: Vec::new() }
    }

    /// `w × x`, for the contiguous float vectors `x`.
    ///
    /// # Safety
    /// `x` belongs to this graph's context and `w` to the model that context is built for.
    pub unsafe fn mul(&mut self, w: &Weight, x: *mut g::ggml_tensor) -> *mut g::ggml_tensor {
        unsafe {
            let m = match w {
                Weight::Ggml(t) => return g::ggml_mul_mat(self.ctx, *t, x),
                Weight::Ours(m) => m,
            };
            assert!((*x).type_ == g::ggml_type_GGML_TYPE_F32 && g::ggml_is_contiguous(x) && (*x).ne[0] as usize == m.cols());
            // Matrices sharing an input share its quantised form.
            let at = match self.quantised.iter().position(|q| q.0 == x) {
                Some(at) => at,
                None => {
                    let to = Box::new(UnsafeCell::new(q4::Vectors::default()));
                    let mut args = [x];
                    let node = g::ggml_custom_4d(self.ctx, g::ggml_type_GGML_TYPE_I32, 1, 1, 1, 1, args.as_mut_ptr(), 1, Some(quantise), 1, to.get().cast());
                    self.quantised.push((x, node, to));
                    self.quantised.len() - 1
                }
            };
            let (_, node, to) = &self.quantised[at];
            let job = Box::new(Mul { matrix: m, x: &**to, next: AtomicUsize::new(0) });
            let mut args = [*node];
            let out = g::ggml_custom_4d(self.ctx, g::ggml_type_GGML_TYPE_F32, m.rows() as i64, (*x).ne[1], 1, 1, args.as_mut_ptr(), 1, Some(mul), g::GGML_N_TASKS_MAX, (&raw const *job).cast_mut().cast());
            self.muls.push(job);
            out
        }
    }

    /// The rows of `w` that `inp` holds the numbers of, given again as `ids`.
    ///
    /// # Safety
    /// As [`Graph::mul`].
    pub unsafe fn rows(&mut self, w: &Weight, inp: *mut g::ggml_tensor, ids: &[i32]) -> *mut g::ggml_tensor {
        unsafe {
            let m = match w {
                Weight::Ggml(t) => return g::ggml_get_rows(self.ctx, *t, inp),
                Weight::Ours(m) => m,
            };
            let job = Box::new(Rows { matrix: m, ids: ids.to_vec() });
            let out = g::ggml_custom_4d(self.ctx, g::ggml_type_GGML_TYPE_F32, m.cols() as i64, ids.len() as i64, 1, 1, std::ptr::null_mut(), 0, Some(rows), 1, (&raw const *job).cast_mut().cast());
            self.rows.push(job);
            out
        }
    }
}

// ggml runs every node on all its threads, so work that isn't split is left to the first.

unsafe extern "C" fn quantise(dst: *mut g::ggml_tensor, ith: i32, _: i32, to: *mut c_void) {
    if ith != 0 {
        return;
    }
    // SAFETY: one thread writes, and ggml's barrier holds readers back until it has.
    unsafe {
        let x = (*dst).src[0];
        let data = std::slice::from_raw_parts((*x).data as *const f32, g::ggml_nelements(x) as usize);
        (*(to as *mut q4::Vectors)).set(data, (*x).ne[0] as usize);
    }
}

unsafe extern "C" fn mul(dst: *mut g::ggml_tensor, _: i32, nth: i32, job: *mut c_void) {
    // SAFETY: the job outlives the compute, each thread takes its own tiles, and `dst` holds a
    // row of the matrix per vector. `Weight::Ours` is only made where the kernel is supported.
    unsafe {
        let job = &*(job as *const Mul);
        let (m, x) = (&*job.matrix, &*(*job.x).get());
        let step = (m.tiles() / (nth as usize * 8)).max(1);
        loop {
            let from = job.next.fetch_add(step, Ordering::Relaxed);
            if from >= m.tiles() {
                break;
            }
            m.mul(x, from..(from + step).min(m.tiles()), (*dst).data as *mut f32);
        }
    }
}

unsafe extern "C" fn rows(dst: *mut g::ggml_tensor, ith: i32, _: i32, job: *mut c_void) {
    if ith != 0 {
        return;
    }
    // SAFETY: the job outlives the compute, one thread writes, and `dst` holds a row per
    // number.
    unsafe {
        let job = &*(job as *const Rows);
        let m = &*job.matrix;
        let out = std::slice::from_raw_parts_mut((*dst).data as *mut f32, m.cols() * job.ids.len());
        for (&id, out) in job.ids.iter().zip(out.chunks_exact_mut(m.cols())) {
            // As `ggml_get_rows` does, an id outside the vocabulary must not be read.
            m.row((id as usize).min(m.rows() - 1), out);
        }
    }
}
