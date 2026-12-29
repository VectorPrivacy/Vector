//! Lossy coding (annex I): XYB, 8x8 transforms, quantised coefficients coded with ANS.

mod aq;
mod color;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
mod fast;
mod group;
mod lf;
mod order;
mod profile;
mod quant;
mod quantise;
mod select;
mod shape;
mod small;
mod tokens;
mod transform;

use crate::ans::{Ans, Histograms};
use crate::bits::BitWriter;
use crate::frame::{GROUP_SIDE, finish, xyb_header};
use crate::par::parallel;
use group::{Group, Scratch, Source};
use lf::{LfGroup, Tree};
use quant::Quant;
use tokens::{AC_CONTEXTS, BLOCK_CONTEXTS};

/// Which settings a picture is coded with.
pub(crate) enum Style {
    Photo,
    Drawn,
    /// No searching at all, for any picture.
    Fast,
}

/// Groups along an LF group's side.
const GROUPS_PER_LF: usize = lf::SIDE * 8 / GROUP_SIDE;

pub(crate) fn encode(
    pixels: &[u8],
    width: usize,
    height: usize,
    distance: f32,
    style: Style,
    threads: usize,
) -> Vec<u8> {
    let profile = match style {
        Style::Photo => &profile::CAMERA,
        Style::Drawn => &profile::DRAWN,
        Style::Fast => &profile::FAST,
    };
    let quant = Quant::new(distance, profile);
    let linear = color::linear_table();
    let source = Source {
        pixels,
        width,
        height,
        linear: &linear,
    };
    let (across, down) = (width.div_ceil(GROUP_SIDE), height.div_ceil(GROUP_SIDE));
    let groups = across * down;
    let (done, _) = parallel(groups, threads, Scratch::new, |scratch, g| {
        let (x, y) = ((g % across) * GROUP_SIDE, (g / across) * GROUP_SIDE);
        group::encode(&source, &quant, x, y, scratch)
    });

    // Gather each LF group's DC from the groups under it.
    let (lf_across, lf_down) = (across.div_ceil(GROUPS_PER_LF), down.div_ceil(GROUPS_PER_LF));
    let lf_count = lf_across * lf_down;
    let blocks = (width.div_ceil(8), height.div_ceil(8));
    let tree = Tree::new(lf_count);
    let (coded_lf, _) = parallel(
        lf_count,
        threads,
        || (),
        |_, l| {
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
            // Everything per block or per tile, stitched from the groups' own rows.
            let gather = |unit: usize, part: &dyn Fn(&Group) -> &[u8]| {
                let (w, h) = (bw.div_ceil(unit), bh.div_ceil(unit));
                let mut all = vec![0u8; w * h];
                let side = side / unit;
                for gy in 0..h.div_ceil(side) {
                    for gx in 0..w.div_ceil(side) {
                        let g = (y0 * 8 / GROUP_SIDE + gy) * across + x0 * 8 / GROUP_SIDE + gx;
                        let row = (w - gx * side).min(side);
                        for (y, line) in part(&done[g]).chunks_exact(row).enumerate() {
                            all[(gy * side + y) * w + gx * side..][..row].copy_from_slice(line);
                        }
                    }
                }
                all
            };
            let shapes = gather(1, &|g| &g.shapes);
            let scales = gather(1, &|g| &g.scales);
            let signed = |v: Vec<u8>| v.into_iter().map(|v| v as i8).collect::<Vec<i8>>();
            let x_from_y = signed(gather(8, &|g| &g.x_from_y));
            let b_from_y = signed(gather(8, &|g| &g.b_from_y));
            // The order the format sends them in: Y first.
            let [x, y, b] = dc;
            let group = LfGroup {
                bw,
                bh,
                dc: [y, x, b],
                shapes,
                scales,
                x_from_y,
                b_from_y,
            };
            let tokens = (
                lf::dc_tokens(&group, &tree),
                lf::choice_tokens(&group, &tree),
            );
            (group, tokens)
        },
    );
    let (lf_groups, lf_tokens): (Vec<LfGroup>, Vec<_>) = coded_lf.into_iter().unzip();
    let mut histograms = tree.histograms();
    for (dc, choices) in &lf_tokens {
        histograms.count(dc);
        histograms.count(choices);
    }
    let lf_codes = Ans::new(&histograms);

    let mut used = order::Used::default();
    for group in &done {
        used.add(&group.used);
    }
    let orders = order::Orders::fit(&used);
    let (tokens, counts) = parallel(
        groups,
        threads,
        || Histograms::new(AC_CONTEXTS),
        |histograms, g| tokens::tokenise(&done[g], &orders, histograms),
    );
    let mut histograms = Histograms::new(AC_CONTEXTS);
    for part in &counts {
        histograms.add(part);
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
        if orders.used == 0 {
            w.put(2, 2);
        } else {
            w.put(2, 3);
            w.put(13, u64::from(orders.used));
            orders.write(w);
        }
        ac_codes.write_header(w);
    };

    let mut header = BitWriter::default();
    xyb_header(&mut header, width, height);
    // The fast mode does not sharpen for the decoder's blur, so it asks for no blur.
    write_frame_header(&mut header, profile.flat.is_none());

    if groups == 1 {
        let mut all = global;
        write_lf(0, &mut all);
        write_hf(&mut all);
        ac_codes.write_stream(&tokens[0], &mut all);
        return finish(header, &[all.finish()]);
    }
    let mut sections = Vec::with_capacity(2 + lf_count + groups);
    sections.push(global.finish());
    // The LF groups' sections and the groups' own, on one set of threads.
    let (mut coded, _) = parallel(
        lf_count + groups,
        threads,
        || (),
        |_, i| {
            let mut w;
            match i.checked_sub(lf_count) {
                None => {
                    w = BitWriter::default();
                    write_lf(i, &mut w);
                }
                Some(g) => {
                    w = BitWriter::with_capacity(tokens[g].len());
                    ac_codes.write_stream(&tokens[g], &mut w);
                }
            }
            w.finish()
        },
    );
    let groups_coded = coded.split_off(lf_count);
    sections.extend(coded);
    let mut w = BitWriter::default();
    write_hf(&mut w);
    sections.push(w.finish());
    sections.extend(groups_coded);
    finish(header, &sections)
}

/// VarDCT with the edge-preserving filter, and the decoder's 3x3 blur if `blur`.
fn write_frame_header(w: &mut BitWriter, blur: bool) {
    if blur {
        w.put(1, 1); // all default
        return;
    }
    w.put(1, 0);
    w.put(2, 0); // a regular frame
    w.put(1, 0); // VarDCT
    w.put(2, 0); // no flags
    w.put(2, 0); // not upsampled
    w.put(3, 3); // default chroma scales
    w.put(3, 2);
    w.put(2, 0); // one pass
    w.put(1, 0); // not cropped
    w.put(2, 0); // replaces the canvas
    w.put(1, 1); // the last frame
    w.put(2, 0); // unnamed
    w.put(1, 0); // filters, not the default ones
    w.put(1, 0); // no blur
    w.put(2, 2); // two filter passes, the default
    w.put(3, 0); // with default settings
    w.put(2, 0); // no filter extensions
    w.put(2, 0); // no frame extensions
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
