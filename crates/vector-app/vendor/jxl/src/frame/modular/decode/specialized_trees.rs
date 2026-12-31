// Copyright (c) the JPEG XL Project Authors. All rights reserved.
//
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.

use std::ops::Range;

use crate::bit_reader::BitReader;
use crate::entropy_coding::decode::{Histograms, SymbolReader, unpack_signed};
use crate::error::Result;
use crate::frame::modular::decode::channel::ModularChannelDecoder;
use crate::frame::modular::decode::common::{
    References, init_properties_and_references, make_pixel, precompute_references,
};
use crate::frame::modular::flat_tree::{FlatTreeNode, predict_flat};
use crate::frame::modular::predict::{
    PredictionData, WeightedPredictorScratch, WeightedPredictorState, clamped_gradient,
};
use crate::frame::modular::tree::{PredictionResult, TreeNode};
use crate::frame::modular::{ModularChannel, ModularStorage, Predictor, Tree, TreeScratch};
use crate::headers::modular::GroupHeader;
use crate::image::ImageRectMut;

trait MaybeWeightedPredictor: Sized {
    fn predict(
        &mut self,
        nodes: &[FlatTreeNode],
        prediction_data: PredictionData,
        pos: (usize, usize),
        references: &References,
        prop_buffer: &mut [i32; 256],
    ) -> PredictionResult;
    fn update_errors(&mut self, _val: i32, _pos: (usize, usize)) {}
}

impl MaybeWeightedPredictor for () {
    #[inline(always)]
    fn predict(
        &mut self,
        nodes: &[FlatTreeNode],
        prediction_data: PredictionData,
        pos: (usize, usize),
        references: &References,
        prop_buffer: &mut [i32; 256],
    ) -> PredictionResult {
        predict_flat(nodes, prediction_data, None, pos, references, prop_buffer)
    }
}

impl MaybeWeightedPredictor for WeightedPredictorState<'_> {
    #[inline(always)]
    fn predict(
        &mut self,
        nodes: &[FlatTreeNode],
        prediction_data: PredictionData,
        pos: (usize, usize),
        references: &References,
        prop_buffer: &mut [i32; 256],
    ) -> PredictionResult {
        predict_flat(
            nodes,
            prediction_data,
            Some(self),
            pos,
            references,
            prop_buffer,
        )
    }
    #[inline(always)]
    fn update_errors(&mut self, val: i32, pos: (usize, usize)) {
        self.update_errors(val, pos);
    }
}

trait Reader: Sized {
    fn read(
        &self,
        reader: &mut SymbolReader,
        histograms: &Histograms,
        br: &mut BitReader,
        cluster: usize,
    ) -> i32;
}

impl Reader for i32 {
    #[inline(always)]
    fn read(&self, _: &mut SymbolReader, _: &Histograms, _: &mut BitReader, _: usize) -> i32 {
        *self
    }
}

struct Reader420NoLz;
impl Reader for Reader420NoLz {
    #[inline(always)]
    fn read(
        &self,
        reader: &mut SymbolReader,
        histograms: &Histograms,
        br: &mut BitReader,
        cluster: usize,
    ) -> i32 {
        reader.read_signed_clustered_config_420(histograms, br, cluster)
    }
}

struct ReaderGeneric;
impl Reader for ReaderGeneric {
    #[inline(always)]
    fn read(
        &self,
        reader: &mut SymbolReader,
        histograms: &Histograms,
        br: &mut BitReader,
        cluster: usize,
    ) -> i32 {
        reader.read_signed_clustered_inline(histograms, br, cluster)
    }
}

struct FlatTreeInner<'a> {
    nodes: &'a [FlatTreeNode],
    references: References<'a>,
    property_buffer: &'a mut [i32; 256],
    storage: ModularStorage,
}

struct FlatTree<'a, WP, R> {
    inner: FlatTreeInner<'a>,
    reader: R,
    wp_state: WP,
}

impl<'a, WP: MaybeWeightedPredictor, R: Reader> FlatTree<'a, WP, R> {
    fn new(inner: FlatTreeInner<'a>, reader: R, wp_state: WP) -> Self {
        Self {
            inner,
            reader,
            wp_state,
        }
    }
}

impl<WP: MaybeWeightedPredictor, R: Reader> ModularChannelDecoder for FlatTree<'_, WP, R> {
    fn init_row(&mut self, buffers: &mut [&mut ModularChannel], chan: usize, y: usize) {
        precompute_references(
            buffers,
            chan,
            y,
            &mut self.inner.references,
            self.inner.storage,
        );
        self.inner.property_buffer[GRADIENT_PROPERTY as usize] = 0;
    }

    #[inline(always)]
    fn decode_one(
        &mut self,
        prediction_data: PredictionData,
        pos: (usize, usize),
        reader: &mut SymbolReader,
        br: &mut BitReader,
        histograms: &Histograms,
    ) -> i32 {
        let prediction_result = self.wp_state.predict(
            self.inner.nodes,
            prediction_data,
            pos,
            &self.inner.references,
            self.inner.property_buffer,
        );
        let dec = self
            .reader
            .read(reader, histograms, br, prediction_result.context as usize);
        let val = make_pixel(dec, prediction_result.multiplier, prediction_result.guess);
        self.wp_state.update_errors(val, pos);
        val
    }
}

const LUT_MAX_SPLITVAL: i32 = 1023;
const LUT_MIN_SPLITVAL: i32 = -1024;
pub const LUT_TABLE_SIZE: usize = (LUT_MAX_SPLITVAL - LUT_MIN_SPLITVAL + 1) as usize;
const _: () = assert!(LUT_TABLE_SIZE.is_power_of_two());

pub(crate) struct RangeAndNode {
    range: Range<i32>,
    node: u32,
}

fn make_lut<'a>(
    tree: &[TreeNode],
    ans: &'a mut [u8; LUT_TABLE_SIZE],
    stack: &mut Vec<RangeAndNode>,
) -> Option<&'a [u8; LUT_TABLE_SIZE]> {
    stack.clear();
    stack.push(RangeAndNode {
        range: LUT_MIN_SPLITVAL..LUT_MAX_SPLITVAL + 1,
        node: 0,
    });

    while let Some(RangeAndNode { range, node }) = stack.pop() {
        let v = tree[node as usize];
        match v {
            TreeNode::Split {
                val, left, right, ..
            } => {
                let first_left = val + 1;
                if first_left >= range.end || first_left <= range.start {
                    return None;
                }
                stack.push(RangeAndNode {
                    range: first_left..range.end,
                    node: left,
                });
                stack.push(RangeAndNode {
                    range: range.start..first_left,
                    node: right,
                });
            }
            TreeNode::Leaf {
                offset,
                multiplier,
                id,
                ..
            } => {
                if offset != 0 || multiplier != 1 {
                    return None;
                }
                let start = range.start - LUT_MIN_SPLITVAL;
                let end = range.end - LUT_MIN_SPLITVAL;
                ans[start as usize..end as usize].fill(id as u8);
            }
        }
    }

    Some(ans)
}

struct WpOnly<'a, R> {
    lut: &'a [u8; LUT_TABLE_SIZE],
    wp_state: WeightedPredictorState<'a>,
    reader: R,
}

impl<'a, R: Reader> WpOnly<'a, R> {
    fn new(
        tree: &[TreeNode],
        header: &GroupHeader,
        xsize: usize,
        reader: R,
        lut: &'a mut [u8; LUT_TABLE_SIZE],
        lut_stack: &mut Vec<RangeAndNode>,
        wp_scratch: &'a mut WeightedPredictorScratch,
    ) -> Option<Self> {
        let lut = make_lut(tree, lut, lut_stack)?;
        let wp_state = WeightedPredictorState::new(&header.wp_header, xsize, wp_scratch);
        Some(Self {
            lut,
            wp_state,
            reader,
        })
    }
}

impl<'a, R: Reader> ModularChannelDecoder for WpOnly<'a, R> {
    #[inline(always)]
    fn decode_one(
        &mut self,
        prediction_data: PredictionData,
        pos: (usize, usize),
        reader: &mut SymbolReader,
        br: &mut BitReader,
        histograms: &Histograms,
    ) -> i32 {
        let (wp_pred, property) = self.wp_state.predict_and_property(pos, &prediction_data);
        let ctx = self.lut[(property as i64 - LUT_MIN_SPLITVAL as i64)
            .clamp(0, LUT_TABLE_SIZE as i64 - 1) as usize];
        let dec = self.reader.read(reader, histograms, br, ctx as usize);
        let val = dec.wrapping_add(wp_pred as i32);
        self.wp_state.update_errors(val, pos);
        val
    }
}

/// Property 9 is the "gradient property": left + top - topleft
const GRADIENT_PROPERTY: u8 = 9;
const WEIGHTED_PROPERTY: u8 = 15;

struct GradientOnly<'a, R> {
    lut: &'a [u8; LUT_TABLE_SIZE],
    reader: R,
}

impl<'a, R: Reader> GradientOnly<'a, R> {
    fn new(
        tree: &[TreeNode],
        reader: R,
        lut: &'a mut [u8; LUT_TABLE_SIZE],
        lut_stack: &mut Vec<RangeAndNode>,
    ) -> Option<Self> {
        let lut = make_lut(tree, lut, lut_stack)?;
        Some(Self { lut, reader })
    }
}

impl<'a, R: Reader> ModularChannelDecoder for GradientOnly<'a, R> {
    #[inline(always)]
    fn needs_toptop(&self) -> bool {
        false
    }

    #[inline(always)]
    fn decode_one(
        &mut self,
        prediction_data: PredictionData,
        _: (usize, usize),
        reader: &mut SymbolReader,
        br: &mut BitReader,
        histograms: &Histograms,
    ) -> i32 {
        let prop9 = prediction_data
            .left
            .wrapping_add(prediction_data.top)
            .wrapping_sub(prediction_data.topleft);

        let index =
            (prop9 as i64 - LUT_MIN_SPLITVAL as i64).clamp(0, LUT_TABLE_SIZE as i64 - 1) as usize;
        let cluster = self.lut[index];

        let pred = clamped_gradient(
            prediction_data.left as i64,
            prediction_data.top as i64,
            prediction_data.topleft as i64,
        );

        let dec = self.reader.read(reader, histograms, br, cluster as usize);
        dec.wrapping_add(pred as i32)
    }
}

struct SingleGradientOnly<R> {
    clustered_ctx: usize,
    reader: R,
}

impl<R: Reader> ModularChannelDecoder for SingleGradientOnly<R> {
    #[inline(always)]
    fn needs_toptop(&self) -> bool {
        false
    }

    #[inline(always)]
    fn decode_one(
        &mut self,
        prediction_data: PredictionData,
        _: (usize, usize),
        reader: &mut SymbolReader,
        br: &mut BitReader,
        histograms: &Histograms,
    ) -> i32 {
        let pred = clamped_gradient(
            prediction_data.left as i64,
            prediction_data.top as i64,
            prediction_data.topleft as i64,
        );
        let dec = self.reader.read(reader, histograms, br, self.clustered_ctx);
        dec.wrapping_add(pred as i32)
    }
}

struct NoTreeZero {
    clustered_ctx: usize,
    single_value: Option<i32>,
    multiplier: u32,
    offset: i64,
}

impl ModularChannelDecoder for NoTreeZero {
    #[inline(never)]
    fn decode_one(
        &mut self,
        _prediction_data: PredictionData,
        _pos: (usize, usize),
        _reader: &mut SymbolReader,
        _br: &mut BitReader,
        _histograms: &Histograms,
    ) -> i32 {
        unreachable!()
    }
    #[inline(never)]
    fn decode_row(
        &mut self,
        buffers: &mut [&mut ModularChannel],
        chan: usize,
        histograms: &Histograms,
        reader: &mut SymbolReader,
        br: &mut BitReader,
        y: usize,
        xsize: usize,
        scratch: Option<&mut [Vec<i32>; 3]>,
    ) {
        let storage = if scratch.is_some() {
            ModularStorage::I16
        } else {
            ModularStorage::I32
        };
        match storage {
            ModularStorage::I16 => {
                let mut rect = ImageRectMut::<i16>::from_raw(buffers[chan].data.as_rect_mut());
                let row = &mut rect.row(y)[..xsize];
                if let Some(sym) = self.single_value {
                    row.fill(make_pixel(sym, self.multiplier, self.offset) as i16);
                } else if self.multiplier == 1 && self.offset == 0 {
                    reader.read_signed_clustered_row(histograms, br, self.clustered_ctx, row);
                } else {
                    for r in row.iter_mut() {
                        let residual =
                            reader.read_signed_clustered_inline(histograms, br, self.clustered_ctx);
                        *r = make_pixel(residual, self.multiplier, self.offset) as i16;
                    }
                }
            }
            ModularStorage::I32 => {
                let mut rect = ImageRectMut::<i32>::from_raw(buffers[chan].data.as_rect_mut());
                let row = &mut rect.row(y)[..xsize];
                if let Some(sym) = self.single_value {
                    row.fill(make_pixel(sym, self.multiplier, self.offset));
                } else if self.multiplier == 1 && self.offset == 0 {
                    reader.read_signed_clustered_row(histograms, br, self.clustered_ctx, row);
                } else {
                    for r in row.iter_mut() {
                        let residual =
                            reader.read_signed_clustered_inline(histograms, br, self.clustered_ctx);
                        *r = make_pixel(residual, self.multiplier, self.offset);
                    }
                }
            }
        }
    }
}

/// The properties made of a sample's left, top, top left and top right alone.
const NEAR_PROPERTIES: std::ops::RangeInclusive<u8> = 9..=12;
/// One property's values the table tells apart, centred on zero.
const NEAR_SPAN: usize = LUT_TABLE_SIZE / 2;
/// Classes one property may be cut into.
const NEAR_CLASSES: usize = 16;

/// Vector's own: a tree over at most two near properties with plain gradient leaves, walked
/// once per pair of classes instead of once per sample.
struct GradientPair<'a, R> {
    /// Which of the near properties each table answers for, counted from the first.
    picks: (usize, usize),
    first: &'a [u8],
    second: &'a [u8],
    clusters: [u8; NEAR_CLASSES * NEAR_CLASSES],
    reader: R,
}

#[inline(always)]
fn near_properties(data: &PredictionData) -> [i32; 4] {
    [
        data.left.wrapping_add(data.top).wrapping_sub(data.topleft),
        data.left.wrapping_sub(data.topleft),
        data.topleft.wrapping_sub(data.top),
        data.top.wrapping_sub(data.topright),
    ]
}

#[inline(always)]
fn near_index(value: i32) -> usize {
    value.saturating_add(NEAR_SPAN as i32 / 2).clamp(0, NEAR_SPAN as i32 - 1) as usize
}

impl<R: Reader> ModularChannelDecoder for GradientPair<'_, R> {
    #[inline(always)]
    fn needs_toptop(&self) -> bool {
        false
    }

    #[inline(always)]
    fn decode_one(
        &mut self,
        data: PredictionData,
        _: (usize, usize),
        reader: &mut SymbolReader,
        br: &mut BitReader,
        histograms: &Histograms,
    ) -> i32 {
        let near = near_properties(&data);
        let a = self.first[near_index(near[self.picks.0 & 3])] as usize;
        let b = self.second[near_index(near[self.picks.1 & 3])] as usize;
        let cluster = self.clusters[(a * NEAR_CLASSES + b) % (NEAR_CLASSES * NEAR_CLASSES)];
        let pred = clamped_gradient(data.left as i64, data.top as i64, data.topleft as i64);
        let dec = self.reader.read(reader, histograms, br, cluster as usize);
        dec.wrapping_add(pred as i32)
    }
}

/// The two properties a pruned tree splits on, and the tables that answer for it.
struct Pair<'a> {
    properties: (u8, u8),
    first: &'a [u8],
    second: &'a [u8],
    clusters: [u8; NEAR_CLASSES * NEAR_CLASSES],
}

impl<'a> Pair<'a> {
    fn new(tree: &[TreeNode], lut: &'a mut [u8; LUT_TABLE_SIZE]) -> Option<Self> {
        let mut properties = [None::<u8>; 2];
        // Each property's thresholds, in order and without repeats.
        let mut cuts = [[0i32; NEAR_CLASSES - 1]; 2];
        let mut count = [0usize; 2];
        for node in tree {
            match *node {
                TreeNode::Split { property, val, .. } => {
                    if !NEAR_PROPERTIES.contains(&property) {
                        return None;
                    }
                    let half = NEAR_SPAN as i32 / 2;
                    if !(-half..half - 1).contains(&val) {
                        return None;
                    }
                    let which = (0..2).find(|&i| properties[i].is_none_or(|p| p == property))?;
                    properties[which] = Some(property);
                    let n = count[which];
                    if let Err(at) = cuts[which][..n].binary_search(&val) {
                        if n == NEAR_CLASSES - 1 {
                            return None;
                        }
                        cuts[which].copy_within(at..n, at + 1);
                        cuts[which][at] = val;
                        count[which] += 1;
                    }
                }
                TreeNode::Leaf {
                    predictor,
                    multiplier,
                    offset,
                    ..
                } => {
                    if predictor != Predictor::Gradient || multiplier != 1 || offset != 0 {
                        return None;
                    }
                }
            }
        }
        let first_property = properties[0]?;
        let properties = (first_property, properties[1].unwrap_or(first_property));

        // Class `n` of a property is above `n` of its thresholds; each pair walks the tree once.
        let mut clusters = [0u8; NEAR_CLASSES * NEAR_CLASSES];
        let value = |which: usize, class: usize| -> i32 {
            match class {
                0 => i32::MIN,
                n => cuts[which][n - 1] + 1,
            }
        };
        for a in 0..=count[0] {
            for b in 0..=count[1] {
                let mut at = 0;
                clusters[a * NEAR_CLASSES + b] = loop {
                    match tree[at] {
                        TreeNode::Split {
                            property,
                            val,
                            left,
                            right,
                        } => {
                            let v = if property == properties.0 {
                                value(0, a)
                            } else {
                                value(1, b)
                            };
                            at = if v > val { left } else { right } as usize;
                        }
                        TreeNode::Leaf { id, .. } => break id as u8,
                    }
                };
            }
        }

        let (first, second) = lut.split_at_mut(NEAR_SPAN);
        for (which, table) in [&mut *first, &mut *second].into_iter().enumerate() {
            let cuts = &cuts[which][..count[which]];
            let mut class = 0;
            for (i, out) in table.iter_mut().enumerate() {
                let v = i as i32 - NEAR_SPAN as i32 / 2;
                while class < cuts.len() && v > cuts[class] {
                    class += 1;
                }
                *out = class as u8;
            }
        }
        Some(Self {
            properties,
            first,
            second,
            clusters,
        })
    }

    fn run<R: Reader, F: FnOnce(&mut dyn ModularChannelDecoder) -> Result<()>>(
        self,
        reader: R,
        run: F,
    ) -> Result<()> {
        let pick = |p: u8| usize::from(p - NEAR_PROPERTIES.start());
        run(&mut GradientPair {
            picks: (pick(self.properties.0), pick(self.properties.1)),
            first: self.first,
            second: self.second,
            clusters: self.clusters,
            reader,
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn run_on_specialized_tree<F: FnOnce(&mut dyn ModularChannelDecoder) -> Result<()>>(
    tree: &Tree,
    channel: usize,
    stream: usize,
    xsize: usize,
    header: &GroupHeader,
    storage: ModularStorage,
    lut_scratch: &mut [u8; LUT_TABLE_SIZE],
    tree_scratch: &mut TreeScratch,
    run: F,
) -> Result<()> {
    // TODO(veluca): consider skipping the pruning if header.uses_global_tree is true.
    let TreeScratch {
        pruned_tree,
        pruned_tree_queue: queue,
        flat_tree,
        flat_tree_bfs_queue,
        lut_stack,
        property_buffer,
        wp_scratch,
        references,
    } = tree_scratch;
    pruned_tree.clear();
    queue.clear();
    pruned_tree.try_reserve(tree.nodes.len())?;
    queue.try_reserve(tree.nodes.len())?;
    queue.push_front(0);

    let mut uses_wp = false;
    let mut uses_non_wp = false;
    let mut max_property_count = 0;
    let mut uses_non_gradient = false;

    // If, after pruning the tree, `is_single_symbol` is true, then `single_symbol` is the
    // only symbol that could possibly be decoded by this tree.
    // TODO(veluca): The single-symbol special case corrupts the lz77 window, so it is
    // disabled for now if lz77 is enabled. Figure out how to make them work together.
    let mut is_single_symbol = !tree.histograms.lz77_params().enabled;
    let mut single_symbol = None;

    // Obtain a pruned tree without nodes that are not relevant in the current channel and stream.
    // Proceed in BFS order, so that we know that the children of a node will be adjacent.
    // Also re-maps context IDs to cluster IDs.
    while let Some(v) = queue.pop_front() {
        let mut node = tree.nodes[v as usize];
        match node {
            TreeNode::Split {
                property,
                val,
                left,
                right,
            } if property < 2 => {
                // If the node splits on static properties, re-enqueue its correct child immediately.
                let vv = if property == 0 { channel } else { stream };
                queue.push_front(if vv as i32 > val { left } else { right });
                continue;
            }
            TreeNode::Split {
                property,
                val,
                left,
                right,
            } => {
                uses_wp |= property == WEIGHTED_PROPERTY;
                uses_non_wp |= property != WEIGHTED_PROPERTY;
                uses_non_gradient |= property != GRADIENT_PROPERTY;
                max_property_count = max_property_count.max(property as usize + 1);
                let base = (queue.len() + pruned_tree.len() + 1) as u32;
                pruned_tree.push(TreeNode::Split {
                    property,
                    val,
                    left: base,
                    right: base + 1,
                });
                queue.push_back(left);
                queue.push_back(right);
            }
            TreeNode::Leaf { predictor, .. } => {
                uses_wp |= predictor == Predictor::Weighted;
                uses_non_wp |= predictor != Predictor::Weighted;
                uses_non_gradient |= predictor != Predictor::Gradient;
                let TreeNode::Leaf { id, .. } = &mut node else {
                    unreachable!()
                };
                *id = tree.histograms.map_context_to_cluster(*id as usize) as u32;
                if is_single_symbol {
                    if let Some(sym) = tree.histograms.single_symbol(*id as usize) {
                        if sym >= tree.histograms.uint(*id as usize).split_token() {
                            // This symbol would need extra bits. This is rare enough, so disable
                            // the optimization.
                            is_single_symbol = false;
                        }
                        if single_symbol.is_none() {
                            single_symbol = Some(sym);
                        }
                        if single_symbol != Some(sym) {
                            is_single_symbol = false;
                        }
                    } else {
                        is_single_symbol = false;
                    }
                }
                pruned_tree.push(node);
            }
        }
    }

    if !is_single_symbol {
        single_symbol = None;
    }

    if let [
        TreeNode::Leaf {
            predictor: Predictor::Zero,
            multiplier,
            offset,
            id,
        },
    ] = pruned_tree.as_slice()
    {
        return run(&mut NoTreeZero {
            clustered_ctx: *id as usize,
            single_value: single_symbol.map(unpack_signed),
            multiplier: *multiplier,
            offset: *offset as i64,
        });
    }

    if let [
        TreeNode::Leaf {
            predictor: Predictor::Gradient,
            multiplier: 1,
            offset: 0,
            id,
        },
    ] = pruned_tree.as_slice()
    {
        return run(&mut SingleGradientOnly {
            clustered_ctx: *id as usize,
            reader: ReaderGeneric,
        });
    }

    let uses_non420 = !tree.histograms.can_use_config_420_fast_path();

    if !uses_non_wp {
        if !uses_non420 {
            if let Some(mut wp) = WpOnly::new(
                pruned_tree,
                header,
                xsize,
                Reader420NoLz,
                lut_scratch,
                lut_stack,
                wp_scratch,
            ) {
                return run(&mut wp);
            }
        } else if let Some(mut wp) = WpOnly::new(
            pruned_tree,
            header,
            xsize,
            ReaderGeneric,
            lut_scratch,
            lut_stack,
            wp_scratch,
        ) {
            return run(&mut wp);
        }
    }

    if !uses_non_gradient {
        if !uses_non420 {
            if let Some(mut grad) =
                GradientOnly::new(pruned_tree, Reader420NoLz, lut_scratch, lut_stack)
            {
                return run(&mut grad);
            }
        } else if let Some(mut grad) =
            GradientOnly::new(pruned_tree, ReaderGeneric, lut_scratch, lut_stack)
        {
            return run(&mut grad);
        }
    }

    if single_symbol.is_none()
        && let Some(pair) = Pair::new(pruned_tree, lut_scratch)
    {
        return if uses_non420 {
            pair.run(ReaderGeneric, run)
        } else {
            pair.run(Reader420NoLz, run)
        };
    }

    let single_symbol = single_symbol.map(unpack_signed);

    let (references, property_buffer) = init_properties_and_references(
        references,
        property_buffer,
        channel,
        stream,
        xsize,
        max_property_count,
    );
    Tree::build_flat_tree_into(pruned_tree, flat_tree, flat_tree_bfs_queue)?;

    let inner = FlatTreeInner {
        nodes: flat_tree,
        references,
        property_buffer,
        storage,
    };

    // Non-WP trees (includes effort 2 encoding and some groups in effort > 3)
    if !uses_wp {
        if let Some(ss) = single_symbol {
            return run(&mut FlatTree::new(inner, ss, ()));
        }
        if !uses_non420 {
            return run(&mut FlatTree::new(inner, Reader420NoLz, ()));
        }
        return run(&mut FlatTree::new(inner, ReaderGeneric, ()));
    }

    let wp_state = WeightedPredictorState::new(&header.wp_header, xsize, wp_scratch);

    if let Some(ss) = single_symbol {
        return run(&mut FlatTree::new(inner, ss, wp_state));
    }
    if !uses_non420 {
        return run(&mut FlatTree::new(inner, Reader420NoLz, wp_state));
    }
    run(&mut FlatTree::new(inner, ReaderGeneric, wp_state))
}

#[cfg(test)]
mod pair_tests {
    use super::*;

    #[test]
    fn the_table_answers_as_the_tree_does() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut roll = move |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n) as i64
        };
        let mut built = 0;
        for _ in 0..4000 {
            let used = [9 + roll(4) as u8, 9 + roll(4) as u8];
            // Thresholds close together, or out at the ends of what the table holds.
            let edge = [-512, -256, 0, 256, 500][roll(5) as usize];
            let mut nodes = vec![None];
            let mut leaves = 0;
            let mut at = 0;
            while at < nodes.len() {
                if nodes.len() < 19 && (at == 0 || roll(3) > 0) {
                    let left = nodes.len() as u32;
                    nodes.extend([None, None]);
                    nodes[at] = Some(TreeNode::Split {
                        property: used[roll(2) as usize],
                        val: edge + roll(11) as i32,
                        left,
                        right: left + 1,
                    });
                } else {
                    nodes[at] = Some(TreeNode::Leaf {
                        predictor: Predictor::Gradient,
                        offset: 0,
                        multiplier: 1,
                        id: leaves,
                    });
                    leaves += 1;
                }
                at += 1;
            }
            let tree: Vec<TreeNode> = nodes.into_iter().flatten().collect();
            let mut lut = [0u8; LUT_TABLE_SIZE];
            let Some(pair) = Pair::new(&tree, &mut lut) else {
                continue;
            };
            built += 1;
            for _ in 0..200 {
                let mut sample = || match roll(8) {
                    0 => i32::MIN,
                    1 => i32::MAX,
                    2 => roll(4000) as i32 - 2000,
                    _ => edge + roll(15) as i32 - 2,
                };
                let data = PredictionData {
                    left: sample(),
                    top: sample(),
                    topleft: sample(),
                    topright: sample(),
                    ..Default::default()
                };
                let near = near_properties(&data);
                let mut at = 0;
                let want = loop {
                    match tree[at] {
                        TreeNode::Split {
                            property,
                            val,
                            left,
                            right,
                        } => {
                            at = if near[usize::from(property - 9)] > val {
                                left
                            } else {
                                right
                            } as usize;
                        }
                        TreeNode::Leaf { id, .. } => break id as u8,
                    }
                };
                let pick = |p: u8, table: &[u8]| {
                    table[near_index(near[usize::from(p - 9)])] as usize
                };
                let a = pick(pair.properties.0, pair.first);
                let b = pick(pair.properties.1, pair.second);
                assert_eq!(pair.clusters[a * NEAR_CLASSES + b], want, "{tree:?} {near:?}");
            }
        }
        assert!(built > 1000);
    }
}
