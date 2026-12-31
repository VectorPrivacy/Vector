// Copyright (c) the JPEG XL Project Authors. All rights reserved.
//
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.

use num_traits::abs;

use crate::api::JxlParallelRunner;
use crate::error::Result;
use crate::headers::frame_header::FrameHeader;
use crate::image::Image;
use crate::render::buffer_splitter::OutputChannelSplitter;

#[allow(clippy::excessive_precision)]
const W_SIDE: f32 = 0.20345139757231578;
#[allow(clippy::excessive_precision)]
const W_CORNER: f32 = 0.0334829185968739;
const W_CENTER: f32 = 1.0 - 4.0 * (W_SIDE + W_CORNER);

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn compute_pixel_channel(
    dc_factor: f32,
    gap: f32,
    x_left: usize,
    x_center: usize,
    x_right: usize,
    row_top: &[f32],
    row: &[f32],
    row_bottom: &[f32],
) -> (f32, f32, f32) {
    let tl = row_top[x_left];
    let tc = row_top[x_center];
    let tr = row_top[x_right];
    let ml = row[x_left];
    let mc = row[x_center];
    let mr = row[x_right];
    let bl = row_bottom[x_left];
    let bc = row_bottom[x_center];
    let br = row_bottom[x_right];
    let corner = tl + tr + bl + br;
    let side = ml + mr + tc + bc;
    let sm = corner * W_CORNER + side * W_SIDE + mc * W_CENTER;
    (mc, sm, gap.max(abs((mc - sm) / dc_factor)))
}

/// Vector's own: one interior row of a 4:4:4 picture in a shape the compiler vectorises. The
/// arithmetic is [`compute_pixel_channel`]'s, operation for operation, so the output is the same.
/// `rows` hold one sample more than `out` on each side.
#[inline(always)]
fn smooth_row_444(lf_factors: [f32; 3], rows: [[&[f32]; 3]; 3], out: [&mut [f32]; 3]) {
    let [out_0, out_1, out_2] = out;
    let n = out_0.len();
    let (out_1, out_2) = (&mut out_1[..n], &mut out_2[..n]);
    let rows = rows.map(|channel| channel.map(|row| &row[..n + 2]));
    for i in 0..n {
        let mut gap = 0.5;
        let mut centre = [0.0; 3];
        let mut smooth = [0.0; 3];
        for c in 0..3 {
            let [top, mid, bottom] = rows[c];
            let (mc, sm, wider) =
                compute_pixel_channel(lf_factors[c], gap, i, i + 1, i + 2, top, mid, bottom);
            (centre[c], smooth[c], gap) = (mc, sm, wider);
        }
        let factor = (3.0 - 4.0 * gap).max(0.0);
        out_0[i] = (smooth[0] - centre[0]) * factor + centre[0];
        out_1[i] = (smooth[1] - centre[1]) * factor + centre[1];
        out_2[i] = (smooth[2] - centre[2]) * factor + centre[2];
    }
}
pub fn adaptive_lf_smoothing(
    lf_factors: [f32; 3],
    frame_header: &FrameHeader,
    lf_image: &mut [Image<f32>; 3],
    parallel_runner: &mut dyn JxlParallelRunner,
) -> Result<()> {
    let (xsize, ysize) = lf_image[0].size();
    if ysize <= 2 || xsize <= 2 {
        return Ok(());
    }
    let mut smoothed0 = Image::<f32>::new((xsize, ysize))?;
    let mut smoothed1 = Image::<f32>::new((xsize, ysize))?;
    let mut smoothed2 = Image::<f32>::new((xsize, ysize))?;

    let splitter0 = OutputChannelSplitter::from_image(&mut smoothed0);
    let splitter1 = OutputChannelSplitter::from_image(&mut smoothed1);
    let splitter2 = OutputChannelSplitter::from_image(&mut smoothed2);

    let num_lf_groups = frame_header.num_lf_groups();

    parallel_runner.run_ordered(num_lf_groups, None, &|g| {
        let r = frame_header.lf_group_rect(g);
        let mut out_ref_0 = splitter0.borrow_typed_rect::<f32>(r);
        let mut out_ref_1 = splitter1.borrow_typed_rect::<f32>(r);
        let mut out_ref_2 = splitter2.borrow_typed_rect::<f32>(r);

        if frame_header.is444() {
            // The picture's outer samples are left as they are.
            let left = r.origin.0.max(1);
            let right = (r.origin.0 + r.size.0).min(xsize - 1);
            for ly in 0..r.size.1 {
                let gy = r.origin.1 + ly;
                let mut out = [
                    out_ref_0.typed_row_mut::<f32>(ly),
                    out_ref_1.typed_row_mut::<f32>(ly),
                    out_ref_2.typed_row_mut::<f32>(ly),
                ];
                for (c, row) in out.iter_mut().enumerate() {
                    row[..r.size.0].copy_from_slice(&lf_image[c].row(gy)[r.origin.0..][..r.size.0]);
                }
                if gy == 0 || gy == ysize - 1 || left >= right {
                    continue;
                }
                let rows = std::array::from_fn(|c| {
                    [gy - 1, gy, gy + 1].map(|y| &lf_image[c].row(y)[left - 1..right + 1])
                });
                let out = out.map(|row| &mut row[left - r.origin.0..right - r.origin.0]);
                smooth_row_444(lf_factors, rows, out);
            }
        } else {
            let group_dim = frame_header.group_dim();
            let lf_dims = frame_header.size_lf_groups();
            let gx_group = g % lf_dims.0;
            let gy_group = g / lf_dims.0;
            let mut out_refs = [out_ref_0, out_ref_1, out_ref_2];

            for (c, out_ref) in out_refs.iter_mut().enumerate() {
                let hs = frame_header.hshift(c);
                let vs = frame_header.vshift(c);
                let xsize_c = xsize >> hs;
                let ysize_c = ysize >> vs;

                let rect_w = r.size.0 >> hs;
                let rect_h = r.size.1 >> vs;

                let lfg_dim_x = group_dim >> hs;
                let lfg_dim_y = group_dim >> vs;
                let log_x0 = gx_group * lfg_dim_x;
                let log_y0 = gy_group * lfg_dim_y;

                let to_storage_x = |x: usize| (x / lfg_dim_x) * group_dim + (x % lfg_dim_x);
                let to_storage_y = |y: usize| (y / lfg_dim_y) * group_dim + (y % lfg_dim_y);

                for ly in 0..rect_h {
                    let log_y = log_y0 + ly;
                    let phys_y = r.origin.1 + ly;
                    let out_row = out_ref.typed_row_mut::<f32>(ly);

                    if ysize_c <= 2 || log_y == 0 || log_y == ysize_c - 1 {
                        let in_row = lf_image[c].row(phys_y);
                        out_row[..rect_w].copy_from_slice(&in_row[r.origin.0..r.origin.0 + rect_w]);
                        continue;
                    }

                    let row_top = lf_image[c].row(to_storage_y(log_y - 1));
                    let row = lf_image[c].row(phys_y);
                    let row_bottom = lf_image[c].row(to_storage_y(log_y + 1));

                    for (lx, out_val) in out_row[..rect_w].iter_mut().enumerate() {
                        let log_x = log_x0 + lx;
                        let phys_x = r.origin.0 + lx;

                        if xsize_c <= 2 || log_x == 0 || log_x == xsize_c - 1 {
                            *out_val = row[phys_x];
                            continue;
                        }

                        let x_left = to_storage_x(log_x - 1);
                        let x_right = to_storage_x(log_x + 1);

                        let (mc, sm, gap) = compute_pixel_channel(
                            lf_factors[c],
                            0.5,
                            x_left,
                            phys_x,
                            x_right,
                            row_top,
                            row,
                            row_bottom,
                        );
                        let factor = (3.0 - 4.0 * gap).max(0.0);
                        *out_val = (sm - mc) * factor + mc;
                    }
                }
            }
        }
        Ok(())
    })?;

    drop(splitter0);
    drop(splitter1);
    drop(splitter2);
    *lf_image = [smoothed0, smoothed1, smoothed2];
    Ok(())
}
