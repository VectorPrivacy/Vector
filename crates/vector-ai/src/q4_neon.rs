//! [`crate::q4`]'s product for Arm cores without the dot-product instructions, scheduled for the
//! in-order Cortex-A53. A nibble times a byte is at most 1016, so a block's 32 products of each
//! row fit the 16 bits they are summed in, eight to an instruction with nothing to widen.

use crate::q4::{PACKED, TILE};

/// One vector as the kernels read it: its bytes, and each block's scale and bias.
#[derive(Clone, Copy)]
pub struct Input {
    pub values: *const i8,
    pub scale: *const f32,
    pub bias: *const i32,
}

pub type Lanes = [f32; TILE];

/// Splits the 16 rows of two columns held in `v0`/`v1` into the first's nibbles, left there, and
/// the second's, in `v2`/`v3`. Two such instructions issue at once.
macro_rules! split {
    () => {
        "ushr v2.8b, v0.8b, #4\nushr v3.8b, v1.8b, #4\nand v0.8b, v0.8b, v4.8b\nand v1.8b, v1.8b, v4.8b\n"
    };
}

/// One column for one vector, its sums in `$a`/`$b`, with what is loaded beside each half.
macro_rules! column {
    ($a:literal, $b:literal, $lo:literal, $hi:literal, $x:literal, $beside:expr, $after:expr) => {
        concat!("smlsl ", $a, ".8h, ", $lo, ".8b, ", $x, ".8b\n", $beside, "smlsl ", $b, ".8h, ", $hi, ".8b, ", $x, ".8b\n", $after)
    };
}

macro_rules! next {
    ($x:literal, $from:literal) => {
        concat!("ld1r {{", $x, ".8b}}, [{", $from, "}], #1\n")
    };
}

/// Two columns for four vectors. An input byte is loaded over one just used, three columns before
/// it is needed; `$last` drops the loads past the block.
macro_rules! turn {
    ($a:literal, $b:literal, $c:literal) => {
        concat!(
            split!(),
            column!("v8", "v9", "v0", "v1", $a, "prfm pldl1keep, [{w}, #512]\n", next!($a, "x3")),
            column!("v10", "v11", "v0", "v1", $b, "", next!($b, "x0")),
            column!("v12", "v13", "v0", "v1", $c, "", next!($c, "x1")),
            column!("v14", "v15", "v0", "v1", $a, "", next!($a, "x2")),
            column!("v8", "v9", "v2", "v3", $b, "ldr d0, [{w}], #8\n", next!($b, "x3")),
            column!("v10", "v11", "v2", "v3", $c, "ldr d1, [{w}], #8\n", next!($c, "x0")),
            column!("v12", "v13", "v2", "v3", $a, "", next!($a, "x1")),
            column!("v14", "v15", "v2", "v3", $b, "", next!($b, "x2")),
        )
    };
    ($a:literal, $b:literal, $c:literal, last) => {
        concat!(
            split!(),
            column!("v8", "v9", "v0", "v1", $a, "", next!($a, "x3")),
            column!("v10", "v11", "v0", "v1", $b, "", next!($b, "x0")),
            column!("v12", "v13", "v0", "v1", $c, "", next!($c, "x1")),
            column!("v14", "v15", "v0", "v1", $a, "", next!($a, "x2")),
            column!("v8", "v9", "v2", "v3", $b, "", next!($b, "x3")),
            column!("v10", "v11", "v2", "v3", $c, "", ""),
            column!("v12", "v13", "v2", "v3", $a, "", ""),
            column!("v14", "v15", "v2", "v3", $b, "", ""),
        )
    };
}

/// The rows' scales for the block just read, in `v4` to `v7`.
macro_rules! scales {
    () => {
        "ldp q0, q1, [{w}, #-288]\nfcvtl v4.4s, v0.4h\nfcvtl2 v5.4s, v0.8h\nfcvtl v6.4s, v1.4h\nfcvtl2 v7.4s, v1.8h\n"
    };
}

/// Adds the block's sums `$a`/`$b`, which hold the bias less the products, to a vector's totals.
macro_rules! total {
    ($a:literal, $b:literal, $x:literal, $t0:literal, $t1:literal, $t2:literal, $t3:literal) => {
        concat!(
            "sxtl v0.4s, ", $a, ".4h\nsxtl2 ", $a, ".4s, ", $a, ".8h\nsxtl v1.4s, ", $b, ".4h\nsxtl2 ", $b, ".4s, ", $b, ".8h\n",
            "scvtf v0.4s, v0.4s\nscvtf ", $a, ".4s, ", $a, ".4s\nscvtf v1.4s, v1.4s\nscvtf ", $b, ".4s, ", $b, ".4s\n",
            "fmul v0.4s, v0.4s, ", $x, "\nfmul ", $a, ".4s, ", $a, ".4s, ", $x, "\nfmul v1.4s, v1.4s, ", $x, "\nfmul ", $b, ".4s, ", $b, ".4s, ", $x, "\n",
            "fmls ", $t0, ".4s, v0.4s, v4.4s\nfmls ", $t1, ".4s, ", $a, ".4s, v5.4s\nfmls ", $t2, ".4s, v1.4s, v6.4s\nfmls ", $t3, ".4s, ", $b, ".4s, v7.4s\n",
        )
    };
}

/// A tile's rows times four vectors.
///
/// # Safety
/// `tile` holds `blocks` (one or more) blocks, and each of `x` as many.
pub unsafe fn four(tile: *const u8, blocks: usize, x: [Input; 4], out: &mut [Lanes; 4]) {
    // SAFETY: each turn of the outer loop reads one block of everything, and no more.
    unsafe {
        std::arch::asm!(
            "movi v16.4s, #0", "movi v17.4s, #0", "movi v18.4s, #0", "movi v19.4s, #0",
            "movi v20.4s, #0", "movi v21.4s, #0", "movi v22.4s, #0", "movi v23.4s, #0",
            "movi v24.4s, #0", "movi v25.4s, #0", "movi v26.4s, #0", "movi v27.4s, #0",
            "movi v28.4s, #0", "movi v29.4s, #0", "movi v30.4s, #0", "movi v31.4s, #0",
            "2:",
            "ldr d0, [{w}, #32]", "ldr d1, [{w}, #40]", "add {w}, {w}, #48",
            "movi v4.8b, #15",
            "ld1r {{v5.8b}}, [{x0}], #1", "ld1r {{v6.8b}}, [{x1}], #1", "ld1r {{v7.8b}}, [{x2}], #1",
            // Only the low halves matter: the sums wrap, and come back in range by the last column.
            "ld1r {{v8.8h}}, [{b0}]", "ld1r {{v9.8h}}, [{b0}], #2", "add {b0}, {b0}, #2",
            "ld1r {{v10.8h}}, [{b1}]", "ld1r {{v11.8h}}, [{b1}], #2", "add {b1}, {b1}, #2",
            "ld1r {{v12.8h}}, [{b2}]", "ld1r {{v13.8h}}, [{b2}], #2", "add {b2}, {b2}, #2",
            "ld1r {{v14.8h}}, [{b3}]", "ld1r {{v15.8h}}, [{b3}], #2", "add {b3}, {b3}, #2",
            ".rept 5",
            turn!("v5", "v6", "v7"),
            turn!("v7", "v5", "v6"),
            turn!("v6", "v7", "v5"),
            ".endr",
            turn!("v5", "v6", "v7", last),
            scales!(),
            "ld1 {{v3.s}}[0], [{s0}], #4", "ld1 {{v3.s}}[1], [{s1}], #4", "ld1 {{v3.s}}[2], [{s2}], #4", "ld1 {{v3.s}}[3], [{s3}], #4",
            total!("v8", "v9", "v3.s[0]", "v16", "v17", "v18", "v19"),
            total!("v10", "v11", "v3.s[1]", "v20", "v21", "v22", "v23"),
            total!("v12", "v13", "v3.s[2]", "v24", "v25", "v26", "v27"),
            "subs {n}, {n}, #1",
            total!("v14", "v15", "v3.s[3]", "v28", "v29", "v30", "v31"),
            "b.ne 2b",
            "stp q16, q17, [{out}]", "stp q18, q19, [{out}, #32]", "stp q20, q21, [{out}, #64]", "stp q22, q23, [{out}, #96]",
            "stp q24, q25, [{out}, #128]", "stp q26, q27, [{out}, #160]", "stp q28, q29, [{out}, #192]", "stp q30, q31, [{out}, #224]",
            w = inout(reg) tile => _,
            n = inout(reg) blocks => _,
            x0 = inout(reg) x[0].values => _, x1 = inout(reg) x[1].values => _, x2 = inout(reg) x[2].values => _, x3 = inout(reg) x[3].values => _,
            s0 = inout(reg) x[0].scale => _, s1 = inout(reg) x[1].scale => _, s2 = inout(reg) x[2].scale => _, s3 = inout(reg) x[3].scale => _,
            b0 = inout(reg) x[0].bias => _, b1 = inout(reg) x[1].bias => _, b2 = inout(reg) x[2].bias => _, b3 = inout(reg) x[3].bias => _,
            out = in(reg) out.as_mut_ptr(),
            out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            out("v24") _, out("v25") _, out("v26") _, out("v27") _, out("v28") _, out("v29") _, out("v30") _, out("v31") _,
            options(nostack),
        );
    }
}

/// A tile's rows times one vector, where the weights come from memory and arithmetic waits.
///
/// # Safety
/// As [`four`].
pub unsafe fn one(tile: *const u8, blocks: usize, x: Input, out: &mut Lanes) {
    // SAFETY: each turn of the outer loop reads one block of everything, and no more.
    unsafe {
        std::arch::asm!(
            "movi v16.4s, #0", "movi v17.4s, #0", "movi v18.4s, #0", "movi v19.4s, #0",
            "movi v4.8b, #15",
            "2:",
            "ldr d0, [{w}, #32]", "ldr d1, [{w}, #40]", "add {w}, {w}, #48",
            "ld1r {{v5.8b}}, [{x}], #1", "ld1r {{v6.8b}}, [{x}], #1",
            "ld1r {{v8.8h}}, [{b}]", "ld1r {{v9.8h}}, [{b}], #2", "add {b}, {b}, #2",
            "movi v10.4s, #0", "movi v11.4s, #0",
            ".rept 15",
            split!(),
            column!("v8", "v9", "v0", "v1", "v5", "ldr d0, [{w}], #8\n", "ldr d1, [{w}], #8\n"),
            column!("v10", "v11", "v2", "v3", "v6", next!("v5", "x"), next!("v6", "x")),
            "prfm pldl1keep, [{w}, #768]",
            ".endr",
            split!(),
            column!("v8", "v9", "v0", "v1", "v5", "", ""),
            column!("v10", "v11", "v2", "v3", "v6", "", ""),
            "add v8.8h, v8.8h, v10.8h", "add v9.8h, v9.8h, v11.8h",
            "ldp q0, q1, [{w}, #-288]",
            "fcvtl v20.4s, v0.4h", "fcvtl2 v21.4s, v0.8h", "fcvtl v22.4s, v1.4h", "fcvtl2 v23.4s, v1.8h",
            "ldr s7, [{s}], #4",
            "sxtl v0.4s, v8.4h", "sxtl2 v1.4s, v8.8h", "sxtl v2.4s, v9.4h", "sxtl2 v3.4s, v9.8h",
            "scvtf v0.4s, v0.4s", "scvtf v1.4s, v1.4s", "scvtf v2.4s, v2.4s", "scvtf v3.4s, v3.4s",
            "fmul v0.4s, v0.4s, v7.s[0]", "fmul v1.4s, v1.4s, v7.s[0]", "fmul v2.4s, v2.4s, v7.s[0]", "fmul v3.4s, v3.4s, v7.s[0]",
            "subs {n}, {n}, #1",
            "fmls v16.4s, v0.4s, v20.4s", "fmls v17.4s, v1.4s, v21.4s", "fmls v18.4s, v2.4s, v22.4s", "fmls v19.4s, v3.4s, v23.4s",
            "b.ne 2b",
            "stp q16, q17, [{out}]", "stp q18, q19, [{out}, #32]",
            w = inout(reg) tile => _,
            n = inout(reg) blocks => _,
            x = inout(reg) x.values => _,
            s = inout(reg) x.scale => _,
            b = inout(reg) x.bias => _,
            out = in(reg) out.as_mut_ptr(),
            out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            options(nostack),
        );
    }
}

/// The bytes the kernels take a block in: they are written for one shape.
const _: () = assert!(PACKED == 288 && TILE == 16);
