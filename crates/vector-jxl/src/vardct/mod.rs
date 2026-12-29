//! Lossy coding (annex I): XYB, 8x8 transforms, quantised coefficients coded with ANS.

mod color;
mod dct;
mod group;
mod lf;
mod quant;

use std::sync::OnceLock;

use crate::ans::{Ans, Histograms};
use crate::bits::BitWriter;
use crate::frame::{GROUP_SIDE, finish, xyb_header};
use crate::par::parallel;
use group::{AC_CONTEXTS, BLOCK_CONTEXTS, Group, Scratch, Source};
use lf::{LfGroup, Tree};
use quant::Quant;

/// Groups along an LF group's side.
const GROUPS_PER_LF: usize = lf::SIDE * 8 / GROUP_SIDE;

pub(crate) fn encode(
    pixels: &[u8],
    width: usize,
    height: usize,
    distance: f32,
    threads: usize,
) -> Vec<u8> {
    let quant = Quant::new(distance);
    let linear = color::linear_table();
    let source = Source {
        pixels,
        width,
        height,
        linear: &linear,
    };
    let (across, down) = (width.div_ceil(GROUP_SIDE), height.div_ceil(GROUP_SIDE));
    let groups = across * down;
    let done: Vec<OnceLock<Group>> = (0..groups).map(|_| OnceLock::new()).collect();
    parallel(groups, threads, Scratch::new, |scratch, g| {
        let (x, y) = ((g % across) * GROUP_SIDE, (g / across) * GROUP_SIDE);
        let _ = done[g].set(group::encode(&source, &quant, x, y, scratch));
    });
    let done: Vec<Group> = done
        .into_iter()
        .map(|g| g.into_inner().expect("every group ran"))
        .collect();

    // Gather each LF group's DC from the groups under it.
    let (lf_across, lf_down) = (across.div_ceil(GROUPS_PER_LF), down.div_ceil(GROUPS_PER_LF));
    let lf_count = lf_across * lf_down;
    let blocks = (width.div_ceil(8), height.div_ceil(8));
    let lf_groups: Vec<LfGroup> = (0..lf_count)
        .map(|l| {
            let (x0, y0) = ((l % lf_across) * lf::SIDE, (l / lf_across) * lf::SIDE);
            let bw = (blocks.0 - x0).min(lf::SIDE);
            let bh = (blocks.1 - y0).min(lf::SIDE);
            let mut dc: [Vec<i32>; 3] = std::array::from_fn(|_| vec![0; bw * bh]);
            let side = GROUP_SIDE / 8;
            for gy in 0..bh.div_ceil(side) {
                for gx in 0..bw.div_ceil(side) {
                    let g = (y0 / side + gy) * across + x0 / side + gx;
                    let w = (bw - gx * side).min(side);
                    for (plane, part) in dc.iter_mut().zip(&done[g].dc) {
                        for (row, line) in part.chunks_exact(w).enumerate() {
                            plane[(gy * side + row) * bw + gx * side..][..w].copy_from_slice(line);
                        }
                    }
                }
            }
            // The order the format sends them in: Y first.
            let [x, y, b] = dc;
            LfGroup {
                bw,
                bh,
                dc: [y, x, b],
            }
        })
        .collect();

    let tree = Tree::new(lf_count);
    let scale = quant.qf as i32;
    let lf_tokens: Vec<_> = lf_groups
        .iter()
        .map(|g| (lf::dc_tokens(g, &tree), lf::choice_tokens(g, scale, &tree)))
        .collect();
    let mut histograms = tree.histograms();
    for (dc, choices) in &lf_tokens {
        histograms.count(dc);
        histograms.count(choices);
    }
    let lf_codes = Ans::new(&histograms);

    let mut histograms = Histograms::new(AC_CONTEXTS);
    for group in &done {
        histograms.count(&group.tokens);
    }
    let ac_codes = Ans::new(&histograms);

    let mut global = BitWriter::default();
    global.put(1, 1); // default DC quantisation steps
    write_scales(&mut global, &quant);
    write_block_contexts(&mut global);
    global.put(1, 1); // default chroma-from-luma
    global.put(1, 1); // a tree for all modular streams follows
    tree.write(&mut global);
    lf_codes.write_header(&mut global);

    let write_lf = |l: usize, w: &mut BitWriter| {
        lf::write(
            &lf_groups[l],
            &lf_tokens[l].0,
            &lf_tokens[l].1,
            &lf_codes,
            w,
        );
    };
    let group_bits = usize::BITS - (groups - 1).leading_zeros();
    let write_hf = |w: &mut BitWriter| {
        w.put(1, 1); // default quantisation weights
        w.put(group_bits, 0); // one set of AC codes
        w.put(2, 2); // no custom coefficient orders
        ac_codes.write_header(w);
    };

    let mut header = BitWriter::default();
    xyb_header(&mut header, width, height);
    header.put(1, 1); // frame header all default: VarDCT with both smoothing filters

    if groups == 1 {
        let mut all = global;
        write_lf(0, &mut all);
        write_hf(&mut all);
        ac_codes.write_stream(&done[0].tokens, &mut all);
        return finish(header, &[all.finish()]);
    }
    let mut sections = Vec::with_capacity(2 + lf_count + groups);
    sections.push(global.finish());
    for l in 0..lf_count {
        let mut w = BitWriter::default();
        write_lf(l, &mut w);
        sections.push(w.finish());
    }
    let mut w = BitWriter::default();
    write_hf(&mut w);
    sections.push(w.finish());
    let coded: Vec<OnceLock<Vec<u8>>> = (0..groups).map(|_| OnceLock::new()).collect();
    parallel(
        groups,
        threads,
        || (),
        |_, g| {
            let mut w = BitWriter::with_capacity(done[g].tokens.len());
            ac_codes.write_stream(&done[g].tokens, &mut w);
            let _ = coded[g].set(w.finish());
        },
    );
    sections.extend(
        coded
            .into_iter()
            .map(|c| c.into_inner().expect("every group ran")),
    );
    finish(header, &sections)
}

fn write_scales(w: &mut BitWriter, quant: &Quant) {
    let v = u64::from(quant.global_scale);
    let (selector, offset, n) = match v {
        0..2049 => (0, 1, 11),
        2049..4097 => (1, 2049, 11),
        4097..8193 => (2, 4097, 12),
        _ => (3, 8193, 16),
    };
    w.put(2, selector);
    w.put(n, v - offset);
    let v = u64::from(quant.quant_dc);
    match v {
        16 => w.put(2, 0),
        1..33 => {
            w.put(2, 1);
            w.put(5, v - 1);
        }
        33..257 => {
            w.put(2, 2);
            w.put(8, v - 1);
        }
        _ => {
            w.put(2, 3);
            w.put(16, v - 1);
        }
    }
}

/// Which histograms each channel's blocks use: luma's own, and one for both chroma.
fn write_block_contexts(w: &mut BitWriter) {
    w.put(1, 0); // not the default map
    w.put(12, 0); // no thresholds on DC
    w.put(4, 0); // nor on the block scale
    // Thirteen transform shapes each for Y, X and B.
    let map: [u8; 39] = std::array::from_fn(|i| u8::from(i >= 13));
    debug_assert_eq!(usize::from(map[38]) + 1, BLOCK_CONTEXTS);
    crate::entropy::write_context_map(w, &map);
}
