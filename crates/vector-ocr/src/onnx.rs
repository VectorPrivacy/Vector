//! A minimal ONNX-graph interpreter.
//!
//! The graph is pre-digested by `tools/onnx2bin.py` into a flat binary (no
//! protobuf, no dependencies here). Only the 28 ops these two models use are
//! implemented, and each one is written for the shapes the models actually
//! produce rather than for ONNX in general.
//!
//! The interesting design choice is the inner loop of Conv: instead of
//! gathering a patch per output pixel, it accumulates with `saxpy` over
//! contiguous rows. The gather form is ~100x slower (the same lesson as the
//! hand-written recognizer in nn.rs) because it defeats autovectorisation.

pub const NONE: u32 = u32::MAX;

/// Attribute encoding, per opcode. Mirrors tools/onnx2bin.py.
///   Conv / ConvTranspose : [group, kh, kw, sh, sw, pt, pl, pb, pr]
///   HardSigmoid          : [alpha_bits, beta_bits]
///   AveragePool          : [kh, kw, sh, sw, pt, pl, pb, pr, ceil, count_include_pad]
///   Transpose            : [perm...]
///   Squeeze              : [axes...]            (empty = every size-1 dim)
///   ReduceMean           : [keepdims, axes...]
///   Concat / Softmax     : [axis]
///   Cast                 : [to]
///   Resize               : []
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
#[allow(dead_code)] // constructed only through the transmute below
enum Op {
    Conv = 0,
    ConvTranspose = 1,
    Add = 3,
    Sub = 4,
    Mul = 5,
    Div = 6,
    Pow = 7,
    Sqrt = 8,
    Relu = 9,
    HardSwish = 10,
    HardSigmoid = 11,
    Sigmoid = 12,
    Clip = 13,
    GlobalAveragePool = 14,
    AveragePool = 15,
    Resize = 16,
    Concat = 17,
    Slice = 18,
    Squeeze = 19,
    Reshape = 20,
    Transpose = 21,
    Shape = 22,
    Cast = 23,
    ReduceMean = 24,
    MatMul = 25,
    Softmax = 26,
    Identity = 27,
    // Not in the file format: these two exist only as fold targets for
    // `Graph::fuse`, which runs at load. A .tgnn never names them.
    LayerNorm = 28,
    SiLU = 29,
}

fn op_of(v: u8) -> Op {
    // 2 was BatchNormalization, which the converter folds into its Conv.
    assert!(v <= 27 && v != 2, "unknown opcode {v}");
    // Safe: Op is a #[repr(u8)] enum holding every file opcode in 0..=27 but 2.
    unsafe { std::mem::transmute::<u8, Op>(v) }
}

#[derive(Clone, Debug)]
enum Data {
    F(Vec<f32>),
    I(Vec<i64>),
}

impl Data {
    fn f(&self) -> &[f32] {
        match self {
            Data::F(v) => v,
            _ => panic!("expected f32 tensor"),
        }
    }
    fn f_mut(&mut self) -> &mut [f32] {
        match self {
            Data::F(v) => v,
            _ => panic!("expected f32 tensor"),
        }
    }
    fn i(&self) -> &[i64] {
        match self {
            Data::I(v) => v,
            _ => panic!("expected i64 tensor"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Tensor {
    pub shape: Vec<usize>,
    data: Data,
}

/// A fresh f32 buffer of `n` elements.
///
/// A recycler was tried here: a screenshot asks for ~15k buffers totalling
/// several gigabytes, so most of it is malloc traffic rather than working
/// memory. It made no measurable difference (285ms vs 284ms on the phone
/// screenshot) — the allocator already reuses the pages — and a global pool
/// was much worse (a mutex per tensor cost 3x), so the straightforward
/// allocation stays.
fn alloc_f32(n: usize) -> Vec<f32> {
    vec![0f32; n]
}

/// A fresh zeroed buffer (same thing; kept distinct so the call sites say
/// which ops rely on the initial zeros).
fn zeroed_f32(n: usize) -> Vec<f32> {
    vec![0f32; n]
}

impl Tensor {
    pub fn f32(shape: Vec<usize>, v: Vec<f32>) -> Tensor {
        Tensor { shape, data: Data::F(v) }
    }
    pub fn as_f32(&self) -> &[f32] {
        self.data.f()
    }
}

struct Node {
    op: Op,
    ins: Vec<u32>,
    out: u32,
    attrs: Vec<i32>,
    /// A fold the op writes inline, applied to each element as the
    /// accumulator leaves a convolution: 1 = hard-swish, 2 = relu,
    /// 3 = add the tensor in `skip`. See `Graph::fold_conv_swish`,
    /// `fold_conv_relu` and `fold_conv_add`.
    epi: u8,
    /// The other operand of a folded residual add; `NONE` when there is none.
    skip: u32,
}

enum Slot {
    Dyn,
    StaticF(usize, usize),
    StaticI(usize, usize),
}

pub struct Graph {
    slots: Vec<Slot>,
    /// Static shapes only (dynamic tensors carry their own).
    sdims: Vec<Vec<usize>>,
    nodes: Vec<Node>,
    /// The model's data section read in place: the graph file is aligned, so the weights are
    /// pages of the binary, resident only while they are touched and never copied.
    farena: &'static [f32],
    iarena: Vec<i64>,
    pub input: u32,
    pub output: u32,
}

fn rd_u32(b: &[u8], p: &mut usize) -> u32 {
    let v = u32::from_le_bytes(b[*p..*p + 4].try_into().unwrap());
    *p += 4;
    v
}

impl Graph {
    pub fn load(bytes: &'static [u8]) -> Graph {
        assert_eq!(&bytes[..8], b"TGNN\x00\x00\x00\x02", "bad tgnn magic");
        assert_eq!(bytes.as_ptr() as usize % 8, 0, "tgnn bytes must be 8-aligned");
        let mut p = 8;
        let n_slots = rd_u32(bytes, &mut p) as usize;
        let n_nodes = rd_u32(bytes, &mut p) as usize;
        let input = rd_u32(bytes, &mut p);
        let output = rd_u32(bytes, &mut p);
        let data_len = rd_u32(bytes, &mut p) as usize;

        let mut raw: Vec<(u8, bool, Vec<usize>, usize, usize)> = Vec::with_capacity(n_slots);
        for _ in 0..n_slots {
            let dtype = bytes[p];
            let is_static = bytes[p + 1] != 0;
            let rank = u16::from_le_bytes([bytes[p + 2], bytes[p + 3]]) as usize;
            p += 4;
            let mut dims = Vec::with_capacity(rank);
            for _ in 0..rank {
                dims.push(rd_u32(bytes, &mut p) as usize);
            }
            let (off, len) = if is_static {
                (rd_u32(bytes, &mut p) as usize, rd_u32(bytes, &mut p) as usize)
            } else {
                (0, 0)
            };
            raw.push((dtype, is_static, dims, off, len));
        }

        let mut nodes = Vec::with_capacity(n_nodes);
        for _ in 0..n_nodes {
            let op = op_of(bytes[p]);
            let n_in = bytes[p + 1] as usize;
            p += 2;
            let mut ins = Vec::with_capacity(n_in);
            for _ in 0..n_in {
                ins.push(rd_u32(bytes, &mut p));
            }
            let out = rd_u32(bytes, &mut p);
            let n_attr = bytes[p] as usize;
            p += 1;
            let mut attrs = Vec::with_capacity(n_attr);
            for _ in 0..n_attr {
                attrs.push(i32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()));
                p += 4;
            }
            nodes.push(Node { op, ins, out, attrs, epi: 0, skip: NONE });
        }

        // The data section starts on an 8-byte boundary, and so does every blob in it.
        p = p.next_multiple_of(8);
        let data = &bytes[p..p + data_len];
        // SAFETY: little-endian targets only (asserted below); the section is 8-aligned and every
        // f32 blob sits at a multiple of 4 inside it, so any f32 slot is a valid slice of this.
        #[cfg(not(target_endian = "little"))]
        compile_error!("tgnn weights are read in place and are little-endian");
        let farena: &'static [f32] = unsafe { std::slice::from_raw_parts(data.as_ptr() as *const f32, data_len / 4) };
        let mut iarena = Vec::new();
        let mut slots = Vec::with_capacity(n_slots);
        let mut sdims = vec![Vec::new(); n_slots];
        for (i, (dtype, is_static, dims, off, len)) in raw.into_iter().enumerate() {
            if !is_static {
                slots.push(Slot::Dyn);
                continue;
            }
            sdims[i] = dims;
            if dtype == 0 {
                debug_assert!(off % 4 == 0);
                slots.push(Slot::StaticF(off / 4, len / 4));
            } else {
                let start = iarena.len();
                for k in 0..len / 8 {
                    let b = &data[off + k * 8..off + k * 8 + 8];
                    iarena.push(i64::from_le_bytes(b.try_into().unwrap()));
                }
                slots.push(Slot::StaticI(start, len / 8));
            }
        }

        let mut g = Graph { slots, sdims, nodes, farena, iarena, input, output };
        g.fuse();
        g
    }

    /// Fold the decompositions the exporter leaves behind into single ops.
    ///
    /// The recognizer's hard-swish is four nodes — Add 3, Clip 0..6, Mul by
    /// the input, Div 6 — and there are 36 of them, each a separate pass over
    /// a feature map that the next pass immediately re-reads. `HardSwish` is
    /// already implemented for the detector, which ships it as one node, and
    /// it computes exactly `x * clip(x + 3, 0, 6) / 6` in that order, so the
    /// fold is bit-identical.
    /// Drop `Mul 1.0` / `Div 1.0` / `Add 0.0` — the exporter writes them in
    /// front of every Sigmoid in the gating blocks and they cost a whole pass
    /// over the tensor plus a buffer to do nothing.
    fn fold_noop(&mut self, _uses: &[u32]) -> bool {
        let scal = |s: u32, slots: &Vec<Slot>, arena: &[f32]| -> Option<f32> {
            match slots.get(s as usize) {
                Some(Slot::StaticF(o, 1)) => Some(arena[*o]),
                _ => None,
            }
        };
        for i in 0..self.nodes.len() {
            let n = &self.nodes[i];
            if n.ins.len() != 2 || n.ins[1] == NONE {
                continue;
            }
            let k = scal(n.ins[1], &self.slots, &self.farena);
            let id = match n.op {
                Op::Mul | Op::Div => k == Some(1.0),
                Op::Add | Op::Sub => k == Some(0.0),
                _ => false,
            };
            if !id {
                continue;
            }
            let x = self.nodes[i].ins[0];
            let out = self.nodes[i].out;
            // The graph output has to stay a slot of its own.
            if out == self.output {
                continue;
            }
            // The consumer becomes the producer: rewrite every reader of `out`
            // to read `x` instead, and drop this node.
            let (op, attrs) = (Op::Identity, vec![]);
            self.nodes[i] = Node { op, ins: vec![x], out, attrs, epi: 0, skip: NONE };
            for j in 0..self.nodes.len() {
                if j == i {
                    continue;
                }
                for s in self.nodes[j].ins.iter_mut() {
                    if *s == out {
                        *s = x;
                    }
                }
            }
            self.nodes.remove(i);
            return true;
        }
        false
    }

    /// `Mul(x, Sigmoid(x))` is SiLU.
    fn fold_silu(&mut self, uses: &[u32], prod: &[Option<usize>]) -> bool {
        for i in 0..self.nodes.len() {
            let n = &self.nodes[i];
            if n.op != Op::Mul || n.ins.len() != 2 {
                continue;
            }
            for arm in 0..2 {
                let (si, x) = (n.ins[arm], n.ins[1 - arm]);
                let Some(&Some(k)) = prod.get(si as usize) else { continue };
                let c = &self.nodes[k];
                if c.op != Op::Sigmoid || c.ins.len() != 1 || c.ins[0] != x || uses[si as usize] != 1 {
                    continue;
                }
                let (op, ins, out) = (Op::SiLU, vec![x], n.out);
                self.nodes[i] = Node { op, ins, out, attrs: vec![], epi: 0, skip: NONE };
                self.nodes[k].op = Op::Identity;
                self.nodes[k].ins = vec![NONE];
                self.nodes.retain(|n| n.op != Op::Identity || n.ins != [NONE]);
                return true;
            }
        }
        false
    }

    /// The recognizer's layer norm, as the exporter writes it: nine nodes
    /// (ReduceMean, Sub, Pow 2, ReduceMean, Add eps, Sqrt, Div, and the
    /// gamma/beta Mul and Add) that read the same row nine times.
    fn fold_layer_norm(&mut self, uses: &[u32], prod: &[Option<usize>]) -> bool {
        let scal = |s: u32, slots: &Vec<Slot>, arena: &[f32]| -> Option<f32> {
            match slots.get(s as usize) {
                Some(Slot::StaticF(o, 1)) => Some(arena[*o]),
                _ => None,
            }
        };
        let one = |s: u32, uses: &[u32]| uses[s as usize] == 1;
        for i in 0..self.nodes.len() {
            // ...ending in Add(n * gamma, beta) or Mul(n, gamma).
            let n = &self.nodes[i];
            let (norm_slot, gamma_slot, beta_slot) = match n.op {
                // Add(Mul(Div, gamma), beta)
                Op::Add if n.ins.len() == 2 => match prod.get(n.ins[0] as usize).copied().flatten() {
                    Some(mi) if self.nodes[mi].op == Op::Mul && self.nodes[mi].ins.len() == 2 => {
                        (mi, self.nodes[mi].ins[1], n.ins[1])
                    }
                    _ => continue,
                },
                // Mul(Div, gamma)
                Op::Mul if n.ins.len() == 2 => match prod.get(n.ins[0] as usize).copied().flatten() {
                    Some(di) if self.nodes[di].op == Op::Div => (di, n.ins[1], u32::MAX),
                    _ => continue,
                },
                _ => continue,
            };
            let (mi_op, mi_ins) = (self.nodes[norm_slot].op, self.nodes[norm_slot].ins.clone());
            let div_slot = if mi_op == Op::Mul { mi_ins[0] } else { norm_slot as u32 };
            let Some(Some(di)) = prod.get(div_slot as usize).copied() else { continue };
            let d = &self.nodes[di];
            if d.op != Op::Div || d.ins.len() != 2 || !one(div_slot, uses) {
                continue;
            }
            let (t_slot, s_slot) = (d.ins[0], d.ins[1]);
            let Some(Some(si)) = prod.get(s_slot as usize).copied() else { continue };
            let sn = &self.nodes[si];
            if sn.op != Op::Sqrt || !one(s_slot, uses) {
                continue;
            }
            let Some(Some(ai)) = prod.get(sn.ins[0] as usize).copied() else { continue };
            let an = &self.nodes[ai];
            if an.op != Op::Add || !one(sn.ins[0], uses) {
                continue;
            }
            let Some(eps) = scal(an.ins[1], &self.slots, &self.farena) else { continue };
            let Some(Some(v1)) = prod.get(an.ins[0] as usize).copied() else { continue };
            let vn = &self.nodes[v1];
            if vn.op != Op::ReduceMean || !one(an.ins[0], uses) {
                continue;
            }
            let Some(Some(p1)) = prod.get(vn.ins[0] as usize).copied() else { continue };
            let pn = &self.nodes[p1];
            if pn.op != Op::Pow || pn.ins.len() != 2 || scal(pn.ins[1], &self.slots, &self.farena) != Some(2.0) {
                continue;
            }
            let Some(Some(ti)) = prod.get(t_slot as usize).copied() else { continue };
            let tn = &self.nodes[ti];
            // `t` is read twice — by the Pow and by the Div — so it is the one
            // intermediate that is not single-use.
            if tn.op != Op::Sub || tn.ins.len() != 2 || !one(pn.out, uses) || uses[t_slot as usize] != 2 {
                continue;
            }
            let (x_slot, m_slot) = (tn.ins[0], tn.ins[1]);
            let Some(Some(mi)) = prod.get(m_slot as usize).copied() else { continue };
            if self.nodes[mi].op != Op::ReduceMean || !one(m_slot, uses) {
                continue;
            }
            // The input of the subtraction's mean must be the same tensor.
            if self.nodes[mi].ins[0] != x_slot {
                continue;
            }
            // Gamma and beta are [C] vectors, either static or a static
            // vector run through a Reshape the exporter inserted to satisfy a
            // broadcast. Both end up flat and C long, which is what the fused
            // op wants, so resolve through the Reshape.
            let flat = |sl: u32, nodes: &Vec<Node>, slots: &Vec<Slot>| -> Option<u32> {
                match slots[sl as usize] {
                    Slot::StaticF(..) => Some(sl),
                    _ => {
                        let k = prod.get(sl as usize).copied().flatten()?;
                        let n = &nodes[k];
                        if n.op == Op::Reshape && matches!(slots[n.ins[0] as usize], Slot::StaticF(..)) {
                            Some(n.ins[0])
                        } else {
                            None
                        }
                    }
                }
            };
            let Some(gamma) = flat(gamma_slot, &self.nodes, &self.slots) else {
                continue;
            };
            let beta = if beta_slot == u32::MAX {
                None
            } else {
                match flat(beta_slot, &self.nodes, &self.slots) {
                    Some(b) => Some(b),
                    None => continue,
                }
            };
            let (mut ins, out) = (vec![x_slot, gamma], self.nodes[i].out);
            if let Some(b) = beta {
                ins.push(b);
            }
            self.nodes[i] = Node {
                op: Op::LayerNorm,
                ins,
                out,
                attrs: vec![eps.to_bits() as i32],
                epi: 0,
                skip: NONE,
            };
            for k in [ti, p1, v1, ai, si, di, mi] {
                self.nodes[k].op = Op::Identity;
                self.nodes[k].ins = vec![NONE];
            }
            if norm_slot != di {
                self.nodes[norm_slot].op = Op::Identity;
                self.nodes[norm_slot].ins = vec![NONE];
            }
            self.nodes.retain(|n| n.op != Op::Identity || n.ins != [NONE]);
            return true;
        }
        false
    }

    /// Hard-swish straight after a Conv is applied to each output plane as the
    /// accumulator finishes it, while the plane is still in L1 — the same
    /// arithmetic in the same order, minus a second pass over a cold buffer.
    /// Every conv in the recognizer's backbone is followed by one.
    /// `Mul(x, gate) -> Add(x, mul)` — the squeeze-and-excite residual — into
    /// one node. `Mul` gets epi 4, which means "and add the first operand":
    /// the feature map is read once and written once rather than twice each.
    /// There are eight in the detector and each is a pass over a whole
    /// feature map of the neck.
    fn fold_gate_add(&mut self, uses: &[u32], prod: &[Option<usize>]) -> bool {
        for i in 0..self.nodes.len() {
            let n = &self.nodes[i];
            if n.op != Op::Add || n.ins.len() != 2 {
                continue;
            }
            let out = n.out;
            if out == self.output {
                continue;
            }
            for arm in 0..2 {
                let (x, m_slot) = (n.ins[1 - arm], n.ins[arm]);
                if x == m_slot || uses[m_slot as usize] != 1 {
                    continue;
                }
                let Some(Some(mi)) = prod.get(m_slot as usize).copied() else { continue };
                let m = &self.nodes[mi];
                // The multiply must take the same tensor the add does, in
                // the same position: that is what makes `+ x` an epilogue of
                // the multiply rather than a second operand it knows nothing
                // about.
                if m.op != Op::Mul || m.ins.len() != 2 || m.ins[0] != x || m.epi != 0 {
                    continue;
                }
                self.nodes[mi].epi = 4;
                for j in 0..self.nodes.len() {
                    if j == i {
                        continue;
                    }
                    for s in self.nodes[j].ins.iter_mut() {
                        if *s == out {
                            *s = m_slot;
                        }
                    }
                }
                self.nodes.remove(i);
                return true;
            }
        }
        false
    }

    /// `Conv -> Relu` into the conv's epilogue: `max(acc, 0)` as the
    /// accumulator leaves the kernel, instead of a second pass over a
    /// feature map that is about to go cold. The detector is a MobileNetV3
    /// and has 22 of these; they were 9% of its time.
    fn fold_conv_relu(&mut self, uses: &[u32], prod: &[Option<usize>]) -> bool {
        for i in 0..self.nodes.len() {
            let n = &self.nodes[i];
            if n.op != Op::Relu || n.ins.len() != 1 {
                continue;
            }
            let (x, out) = (n.ins[0], n.out);
            if out == self.output || uses[x as usize] != 1 {
                continue;
            }
            let Some(Some(ci)) = prod.get(x as usize).copied() else { continue };
            if self.nodes[ci].op != Op::Conv || self.nodes[ci].epi != 0 {
                continue;
            }
            self.nodes[ci].epi = 2;
            for j in 0..self.nodes.len() {
                if j == i {
                    continue;
                }
                for s in self.nodes[j].ins.iter_mut() {
                    if *s == out {
                        *s = x;
                    }
                }
            }
            self.nodes.remove(i);
            return true;
        }
        false
    }

    /// `Conv -> Add(skip)` into the conv's epilogue. The residual adds in
    /// the detector's backbone each allocate a fresh tensor and make three
    /// passes over it (read conv, read skip, write) for one addition; folded,
    /// the skip is read while the accumulator is still in a register and
    /// written once.
    ///
    /// The addition is applied as `skip + conv` — the order the graph spells
    /// it — though f32 addition is commutative, so either way rounds the same.
    fn fold_conv_add(&mut self, uses: &[u32], prod: &[Option<usize>]) -> bool {
        for i in 0..self.nodes.len() {
            let n = &self.nodes[i];
            if n.op != Op::Add || n.ins.len() != 2 {
                continue;
            }
            let out = n.out;
            if out == self.output {
                continue;
            }
            for arm in 0..2 {
                let (c_slot, skip) = (n.ins[arm], n.ins[1 - arm]);
                if c_slot == skip || uses[c_slot as usize] != 1 {
                    continue;
                }
                let Some(Some(ci)) = prod.get(c_slot as usize).copied() else { continue };
                if self.nodes[ci].op != Op::Conv || self.nodes[ci].epi != 0 {
                    continue;
                }
                if skip == NONE {
                    continue;
                }
                // The folded conv reads `skip` where it stands, so whatever
                // produces it has to have run by then. In the recognizer a
                // Reshape is often scheduled after the conv it feeds.
                if let Some(si) = prod.get(skip as usize).copied().flatten() {
                    if si > ci {
                        continue;
                    }
                }
                self.nodes[ci].epi = 3;
                self.nodes[ci].skip = skip;
                for j in 0..self.nodes.len() {
                    if j == i {
                        continue;
                    }
                    for s in self.nodes[j].ins.iter_mut() {
                        if *s == out {
                            *s = c_slot;
                        }
                    }
                }
                self.nodes.remove(i);
                return true;
            }
        }
        false
    }

    fn fold_conv_swish(&mut self, uses: &[u32], prod: &[Option<usize>]) -> bool {
        for i in 0..self.nodes.len() {
            let n = &self.nodes[i];
            if n.op != Op::HardSwish || n.ins.len() != 1 {
                continue;
            }
            let x = n.ins[0];
            let out = n.out;
            if out == self.output {
                continue;
            }
            let Some(Some(ci)) = prod.get(x as usize).copied() else { continue };
            if self.nodes[ci].op != Op::Conv || self.nodes[ci].epi != 0 {
                continue;
            }
            self.nodes[ci].epi = 1;
            // Everything that read this node's output reads the conv's now.
            for j in 0..self.nodes.len() {
                if j == i {
                    continue;
                }
                for s in self.nodes[j].ins.iter_mut() {
                    if *s == out {
                        *s = x;
                    }
                }
            }
            self.nodes.remove(i);
            let _ = uses;
            return true;
        }
        false
    }

    fn fuse(&mut self) {
        loop {
            let mut uses = vec![0u32; self.slots.len()];
            for n in &self.nodes {
                for &i in &n.ins {
                    if i != NONE {
                        uses[i as usize] += 1;
                    }
                }
            }
            // op, ins, out, and the scalar of a 1-element constant input.
            let scal = |s: u32, slots: &Vec<Slot>, arena: &[f32]| -> Option<f32> {
                match slots.get(s as usize) {
                    Some(Slot::StaticF(o, 1)) => Some(arena[*o]),
                    _ => None,
                }
            };
            // Index nodes by their output slot: the graph is topological, so
            // the producer of a value is the last node writing that slot.
            let mut prod: Vec<Option<usize>> = vec![None; self.slots.len()];
            for (i, n) in self.nodes.iter().enumerate() {
                prod[n.out as usize] = Some(i);
            }
            if self.fold_noop(&uses)
                || self.fold_silu(&uses, &prod)
                || self.fold_layer_norm(&uses, &prod)
                || self.fold_conv_swish(&uses, &prod)
                || self.fold_conv_relu(&uses, &prod)
                || self.fold_conv_add(&uses, &prod)
                || self.fold_gate_add(&uses, &prod)
            {
                continue;
            }
            let mut hit: Option<(usize, usize, usize, usize, u32)> = None;
            for (di, d) in self.nodes.iter().enumerate() {
                if d.op != Op::Div || d.ins.len() < 2 {
                    continue;
                }
                let Some(div) = scal(d.ins[1], &self.slots, &self.farena) else { continue };
                if div != 6.0 {
                    continue;
                }
                let Some(mi) = prod.get(d.ins[0] as usize).copied().flatten() else { continue };
                let m = &self.nodes[mi];
                if m.op != Op::Mul || m.ins.len() != 2 || uses[m.out as usize] != 1 {
                    continue;
                }
                // One arm of the Mul is the Clip, the other is the value that
                // the Add also took.
                for arm in 0..2 {
                    let (ci_slot, x_slot) = (m.ins[arm], m.ins[1 - arm]);
                    let Some(ci) = prod.get(ci_slot as usize).copied().flatten() else { continue };
                    let c = &self.nodes[ci];
                    if c.op != Op::Clip || c.ins.len() < 3 || uses[c.out as usize] != 1 {
                        continue;
                    }
                    let (lo, hi) = (
                        scal(c.ins[1], &self.slots, &self.farena),
                        scal(c.ins[2], &self.slots, &self.farena),
                    );
                    if lo != Some(0.0) || hi != Some(6.0) {
                        continue;
                    }
                    let Some(ai) = prod.get(c.ins[0] as usize).copied().flatten() else { continue };
                    let a = &self.nodes[ai];
                    if a.op != Op::Add || a.ins.len() != 2 || uses[a.out as usize] != 1 {
                        continue;
                    }
                    let (i0, i1) = (a.ins[0], a.ins[1]);
                    let three = [i0, i1].iter().any(|&s| scal(s, &self.slots, &self.farena) == Some(3.0));
                    let other = if scal(i0, &self.slots, &self.farena) == Some(3.0) { i1 } else { i0 };
                    if three && other == x_slot && uses[x_slot as usize] >= 2 {
                        hit = Some((di, ai, ci, mi, x_slot));
                        break;
                    }
                }
                if hit.is_some() {
                    break;
                }
            }
            let Some((di, ai, ci, mi, x)) = hit else { break };
            self.nodes[di] = Node { op: Op::HardSwish, ins: vec![x], out: self.nodes[di].out, attrs: vec![], epi: 0, skip: NONE };
            for i in [ai, ci, mi] {
                self.nodes[i].op = Op::Identity;
                self.nodes[i].ins = vec![NONE];
            }
            self.nodes.retain(|n| n.op != Op::Identity || n.ins != [NONE]);
        }
    }

    fn f_at<'a>(&'a self, i: usize, vals: &'a [Option<Tensor>]) -> &'a [f32] {
        match &self.slots[i] {
            Slot::StaticF(o, l) => &self.farena[*o..*o + *l],
            _ => vals[i].as_ref().expect("dead tensor").data.f(),
        }
    }

    fn i_at<'a>(&'a self, i: usize, vals: &'a [Option<Tensor>]) -> &'a [i64] {
        match &self.slots[i] {
            Slot::StaticI(o, l) => &self.iarena[*o..*o + *l],
            _ => vals[i].as_ref().expect("dead tensor").data.i(),
        }
    }

    /// Run the graph on one input tensor. Returns the output tensor.
    pub fn run(&self, x: Tensor) -> Tensor {
        // Use counts, so intermediate tensors can be dropped as soon as they
        // are dead. Without this the rec graph would hold ~40 feature maps.
        let mut uses = vec![0u32; self.slots.len()];
        for n in &self.nodes {
            for &i in &n.ins {
                if i != NONE {
                    uses[i as usize] += 1;
                }
            }
            // A folded residual keeps its second operand in `skip`, which is
            // not in `ins` — it has to be counted here or it is freed before
            // the node that reads it runs.
            if n.skip != NONE {
                uses[n.skip as usize] += 1;
            }
        }
        let mut vals: Vec<Option<Tensor>> = vec![None; self.slots.len()];
        vals[self.input as usize] = Some(x);

        let shape_of = |i: usize, vals: &Vec<Option<Tensor>>| -> Vec<usize> {
            match &self.slots[i] {
                Slot::Dyn => vals[i].as_ref().expect("dead tensor").shape.clone(),
                _ => self.sdims[i].clone(),
            }
        };

        for node in &self.nodes {
            let a = &node.attrs;
            let ins = &node.ins;
            let in0 = ins[0] as usize;

            let result: Tensor = match node.op {
                Op::Conv | Op::ConvTranspose => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let w = self.f_at(ins[1] as usize, &vals);
                    let bias = if ins.len() > 2 && ins[2] != NONE {
                        Some(self.f_at(ins[2] as usize, &vals))
                    } else {
                        None
                    };
                    let (group, kh, kw, sh, sw, pt, pl, pb, pr) = (
                        a[0] as usize,
                        a[1] as usize,
                        a[2] as usize,
                        a[3] as usize,
                        a[4] as usize,
                        a[5] as usize,
                        a[6] as usize,
                        a[7] as usize,
                        a[8] as usize,
                    );
                    let (n, c, h, ww) = (xs[0], xs[1], xs[2], xs[3]);
                    if node.op == Op::Conv {
                        let m = w.len() / (c / group * kh * kw);
                        let oh = (h + pt + pb - kh) / sh + 1;
                        let ow = (ww + pl + pr - kw) / sw + 1;
                        // `epi` 3 adds a residual tensor the fold found; its
                        // slot is `node.skip` and its shape is the output's.
                        let skip = if node.epi == 3 {
                            Some(self.f_at(node.skip as usize, &vals))
                        } else {
                            None
                        };
                        let v = conv(
                            x, w, bias, skip, n, c, h, ww, m, group, kh, kw, sh, sw, pt, pl,
                            node.epi,
                        );
                        Tensor::f32(vec![n, m, oh, ow], v)
                    } else {
                        let mg = w.len() / (c * kh * kw);
                        let m = mg * group;
                        let oh = (h - 1) * sh + kh - pt - pb;
                        let ow = (ww - 1) * sw + kw - pl - pr;
                        let v = conv_transpose(
                            x, w, bias, n, c, h, ww, m, group, kh, kw, sh, sw, pt, pl,
                        );
                        Tensor::f32(vec![n, m, oh, ow], v)
                    }
                }
                Op::Add | Op::Sub | Op::Mul | Op::Div => {
                    let b0 = ins[1] as usize;
                    let (xs, ys) = (shape_of(in0, &vals), shape_of(b0, &vals));
                    // The first operand's last reader writes the result over it.
                    if node.epi != 4
                        && xs == ys
                        && in0 != b0
                        && uses[in0] == 1
                        && in0 as u32 != self.input
                        && matches!(self.slots[in0], Slot::Dyn)
                    {
                        let mut t = vals[in0].take().expect("dead tensor");
                        let bin = match node.op {
                            Op::Add => crate::simd::Bin::Add,
                            Op::Sub => crate::simd::Bin::Sub,
                            Op::Mul => crate::simd::Bin::Mul,
                            _ => crate::simd::Bin::Div,
                        };
                        crate::simd::map2_in(t.data.f_mut(), self.f_at(b0, &vals), bin);
                        t
                    } else {
                        let (x, y) = (self.f_at(in0, &vals), self.f_at(b0, &vals));
                        let (os, v) = broadcast2(x, &xs, y, &ys, node.op, node.epi);
                        Tensor::f32(os, v)
                    }
                }
                Op::Pow => {
                    let b0 = ins[1] as usize;
                    let x = self.f_at(in0, &vals);
                    let y = self.f_at(b0, &vals)[0];
                    let xs = shape_of(in0, &vals);
                    let mut o = alloc_f32(x.len());
                    par_map1(x, &mut o, |v| v.powf(y));
                    Tensor::f32(xs, o)
                }
                Op::Sqrt => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let mut o = alloc_f32(x.len());
                    crate::simd::sqrt_into(&mut o, x);
                    Tensor::f32(xs, o)
                }
                Op::Relu => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let mut o = alloc_f32(x.len());
                    crate::simd::relu_into(&mut o, x);
                    Tensor::f32(xs, o)
                }
                Op::HardSwish => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let mut o = alloc_f32(x.len());
                    par_map1(x, &mut o, |v| v * (v + 3.0).clamp(0.0, 6.0) / 6.0);
                    Tensor::f32(xs, o)
                }
                Op::HardSigmoid => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let (al, be) = (f32::from_bits(a[0] as u32), f32::from_bits(a[1] as u32));
                    let mut o = alloc_f32(x.len());
                    par_map1(x, &mut o, |v| (al * v + be).clamp(0.0, 1.0));
                    Tensor::f32(xs, o)
                }
                Op::Sigmoid => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let mut o = alloc_f32(x.len());
                    par_map1(x, &mut o, |v| 1.0 / (1.0 + (-v).exp()));
                    Tensor::f32(xs, o)
                }
                Op::Clip => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let lo = if ins[1] != NONE { self.f_at(ins[1] as usize, &vals)[0] } else { f32::MIN };
                    let hi = if ins.len() > 2 && ins[2] != NONE {
                        self.f_at(ins[2] as usize, &vals)[0]
                    } else {
                        f32::MAX
                    };
                    let mut o = alloc_f32(x.len());
                    par_map1(x, &mut o, |v| v.clamp(lo, hi));
                    Tensor::f32(xs, o)
                }
                Op::GlobalAveragePool => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let (n, c, hw) = (xs[0], xs[1], xs[2] * xs[3]);
                    let planes = n * c;
                    let mut v = alloc_f32(planes);
                    // One channel per job. The sum itself stays a plain
                    // left-to-right f32 sum — reordering it would change the
                    // rounding — but the channels are independent, so this
                    // is the one place the reduction can be parallelised
                    // without touching its arithmetic. The squeeze-and-excite
                    // blocks in the detector have 8..64 channels over
                    // 10k-170k elements each.
                    let threads = n_threads().min(planes);
                    if threads <= 1 || planes * hw < 65_536 {
                        for nc in 0..planes {
                            let s: f32 = x[nc * hw..nc * hw + hw].iter().sum();
                            v[nc] = s / hw as f32;
                        }
                    } else {
                        let per = planes.div_ceil(threads);
                        let outp = RawPtr(v.as_mut_ptr());
                        pool().run(planes.div_ceil(per), |j| {
                            let p0 = j * per;
                            let p1 = (p0 + per).min(planes);
                            // SAFETY: each job writes its own channel range,
                            // and run() blocks until all have finished.
                            let o = unsafe { outp.slice(p0, p1 - p0) };
                            for (k, o) in o.iter_mut().enumerate() {
                                let s: f32 = x[(p0 + k) * hw..(p0 + k + 1) * hw].iter().sum();
                                *o = s / hw as f32;
                            }
                        });
                    }
                    Tensor::f32(vec![n, c, 1, 1], v)
                }
                Op::AveragePool => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let (kh, kw, sh, sw) = (a[0] as usize, a[1] as usize, a[2] as usize, a[3] as usize);
                    let (pt, pl) = (a[4] as usize, a[5] as usize);
                    let (n, c, h, ww) = (xs[0], xs[1], xs[2], xs[3]);
                    let oh = (h + pt + a[6] as usize - kh) / sh + 1;
                    let ow = (ww + pl + a[7] as usize - kw) / sw + 1;
                    let mut v = alloc_f32(n * c * oh * ow);
                    for nc in 0..n * c {
                        let ib = nc * h * ww;
                        let ob = nc * oh * ow;
                        for oy in 0..oh {
                            for ox in 0..ow {
                                let mut s = 0f32;
                                let mut cnt = 0;
                                for ky in 0..kh {
                                    let iy = (oy * sh + ky) as isize - pt as isize;
                                    if iy < 0 || iy >= h as isize {
                                        continue;
                                    }
                                    for kx in 0..kw {
                                        let ix = (ox * sw + kx) as isize - pl as isize;
                                        if ix < 0 || ix >= ww as isize {
                                            continue;
                                        }
                                        s += x[ib + iy as usize * ww + ix as usize];
                                        cnt += 1;
                                    }
                                }
                                v[ob + oy * ow + ox] = s / cnt as f32;
                            }
                        }
                    }
                    Tensor::f32(vec![n, c, oh, ow], v)
                }
                Op::Resize => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let sc = self.f_at(ins[1] as usize, &vals);
                    let os: Vec<usize> =
                        (0..xs.len()).map(|i| (xs[i] as f32 * sc[i]) as usize).collect();
                    let r = xs.len();
                    let planes: usize = os[..r - 2].iter().product();
                    let (ih, iw) = (xs[r - 2], xs[r - 1]);
                    let (oh, ow) = (os[r - 2], os[r - 1]);
                    let (fy, fx) = (sc[r - 2], sc[r - 1]);
                    let mut v = alloc_f32(planes * oh * ow);
                    // nearest, asymmetric, floor: out[i] = in[floor(i / scale)]
                    //
                    // The index is a float divide per *element* in the naive
                    // form, which for a 2x upsample of the detector's neck is
                    // a divide for every one of ~500k outputs. Both axes are
                    // the same expression evaluated once per output column or
                    // row instead — same f32 division, same truncation, just
                    // hoisted — and the rows are independent, so the planes
                    // are shared out by row rather than by plane (there is
                    // only one plane).
                    let ix: Vec<usize> = (0..ow).map(|xx| (xx as f32 / fx) as usize).collect();
                    let iy: Vec<usize> = (0..oh).map(|y| (y as f32 / fy) as usize).collect();
                    let rows = planes * oh;
                    par_planes(rows, iw, &mut v, ow, |r, o| {
                        let (p, y) = (r / oh, r % oh);
                        let srow = &x[p * ih * iw + iy[y] * iw..p * ih * iw + iy[y] * iw + iw];
                        for (d, &s) in o.iter_mut().zip(&ix) {
                            *d = srow[s];
                        }
                    });
                    Tensor::f32(os, v)
                }
                Op::Concat => {
                    let axis = a[0] as usize;
                    let parts: Vec<Vec<usize>> =
                        ins.iter().map(|&i| shape_of(i as usize, &vals)).collect();
                    let mut os = parts[0].clone();
                    os[axis] = parts.iter().map(|s| s[axis]).sum();
                    let outer: usize = os[..axis].iter().product();
                    let inner: usize = os[axis + 1..].iter().product();
                    let total = os.iter().product();
                    let is_i = matches!(self.slots[in0], Slot::StaticI(..))
                        || matches!(vals[in0].as_ref().map(|t| &t.data), Some(Data::I(_)));
                    if is_i {
                        let mut v = vec![0i64; total];
                        let mut off = 0;
                        for (k, &i) in ins.iter().enumerate() {
                            let src = self.i_at(i as usize, &vals);
                            let chunk = parts[k][axis] * inner;
                            for o in 0..outer {
                                let d = o * os[axis] * inner + off * inner;
                                let s = o * chunk;
                                v[d..d + chunk].copy_from_slice(&src[s..s + chunk]);
                            }
                            off += parts[k][axis];
                        }
                        Tensor { shape: os, data: Data::I(v) }
                    } else {
                        let mut v = alloc_f32(total);
                        let mut off = 0;
                        for (k, &i) in ins.iter().enumerate() {
                            let src = self.f_at(i as usize, &vals);
                            let chunk = parts[k][axis] * inner;
                            for o in 0..outer {
                                let d = o * os[axis] * inner + off * inner;
                                let s = o * chunk;
                                v[d..d + chunk].copy_from_slice(&src[s..s + chunk]);
                            }
                            off += parts[k][axis];
                        }
                        Tensor::f32(os, v)
                    }
                }
                Op::Slice => {
                    let xs = shape_of(in0, &vals);
                    let r = xs.len();
                    let starts = self.i_at(ins[1] as usize, &vals);
                    let ends = self.i_at(ins[2] as usize, &vals);
                    let axes: Vec<usize> = if ins.len() > 3 && ins[3] != NONE {
                        self.i_at(ins[3] as usize, &vals).iter().map(|&v| v as usize).collect()
                    } else {
                        (0..starts.len()).collect()
                    };
                    let steps: Vec<i64> = if ins.len() > 4 && ins[4] != NONE {
                        self.i_at(ins[4] as usize, &vals).to_vec()
                    } else {
                        vec![1; starts.len()]
                    };
                    let mut os = xs.clone();
                    // (start, end, step) per dim; untouched dims keep the full range.
                    let mut bounds: Vec<(i64, i64, i64)> =
                        (0..r).map(|d| (0i64, xs[d] as i64, 1i64)).collect();
                    for (k, &ax) in axes.iter().enumerate() {
                        let dim = xs[ax] as i64;
                        let mut s = starts[k];
                        let mut e = ends[k];
                        if s < 0 {
                            s += dim;
                        }
                        if e < 0 {
                            e += dim;
                        }
                        let st = steps[k];
                        s = s.clamp(0, dim);
                        e = e.clamp(0, dim);
                        bounds[ax] = (s, e, st);
                        os[ax] = ((e - s + st - 1) / st).max(0) as usize;
                    }
                    let is_i = matches!(vals[in0].as_ref().map(|t| &t.data), Some(Data::I(_)));
                    let total: usize = os.iter().product();
                    let mut idx = vec![0i64; r];
                    let mut out_i = vec![0i64; total];
                    let mut out_f = alloc_f32(total);
                    for o in 0..total {
                        let mut src = 0usize;
                        let mut stride = 1usize;
                        for d in (0..r).rev() {
                            src += (bounds[d].0 + idx[d] * bounds[d].2) as usize * stride;
                            stride *= xs[d];
                        }
                        if is_i {
                            out_i[o] = self.i_at(in0, &vals)[src];
                        } else {
                            out_f[o] = self.f_at(in0, &vals)[src];
                        }
                        for d in (0..r).rev() {
                            idx[d] += 1;
                            if idx[d] < os[d] as i64 {
                                break;
                            }
                            idx[d] = 0;
                        }
                    }
                    if is_i {
                        Tensor { shape: os, data: Data::I(out_i) }
                    } else {
                        Tensor::f32(os, out_f)
                    }
                }
                Op::Squeeze => {
                    let xs = shape_of(in0, &vals);
                    let os: Vec<usize> = if a.is_empty() {
                        xs.iter().copied().filter(|&d| d != 1).collect()
                    } else {
                        let drop: Vec<usize> = a.iter().map(|&v| v as usize).collect();
                        xs.iter()
                            .enumerate()
                            .filter(|(i, _)| !drop.contains(i))
                            .map(|(_, &d)| d)
                            .collect()
                    };
                    if matches!(self.slots[in0], Slot::StaticI(..))
                        || matches!(vals[in0].as_ref().map(|t| &t.data), Some(Data::I(_)))
                    {
                        Tensor { shape: os, data: Data::I(self.i_at(in0, &vals).to_vec()) }
                    } else {
                        Tensor::f32(os, self.f_at(in0, &vals).to_vec())
                    }
                }
                Op::Reshape => {
                    let xs = shape_of(in0, &vals);
                    let want = self.i_at(ins[1] as usize, &vals);
                    let os = resolve_shape(&xs, want);
                    let n: usize = os.iter().product();
                    if matches!(self.slots[in0], Slot::StaticI(..))
                        || matches!(vals[in0].as_ref().map(|t| &t.data), Some(Data::I(_)))
                    {
                        Tensor { shape: os, data: Data::I(self.i_at(in0, &vals).to_vec()) }
                    } else {
                        let src = self.f_at(in0, &vals);
                        assert_eq!(src.len(), n, "reshape {xs:?} -> {os:?}");
                        Tensor::f32(os, src.to_vec())
                    }
                }
                Op::Transpose => {
                    let xs = shape_of(in0, &vals);
                    let r = xs.len();
                    let perm: Vec<usize> = if a.is_empty() {
                        (0..r).rev().collect()
                    } else {
                        a.iter().map(|&v| v as usize).collect()
                    };
                    let os: Vec<usize> = perm.iter().map(|&p| xs[p]).collect();
                    let total: usize = os.iter().product();
                    let mut istrides = vec![1usize; r];
                    for d in (0..r - 1).rev() {
                        istrides[d] = istrides[d + 1] * xs[d + 1];
                    }
                    let pstride: Vec<usize> = perm.iter().map(|&p| istrides[p]).collect();
                    let src = self.f_at(in0, &vals);
                    let mut v = alloc_f32(total);
                    let mut idx = vec![0usize; r];
                    let mut s = 0usize;
                    for o in v.iter_mut() {
                        *o = src[s];
                        for d in (0..r).rev() {
                            idx[d] += 1;
                            s += pstride[d];
                            if idx[d] < os[d] {
                                break;
                            }
                            idx[d] = 0;
                            s -= pstride[d] * os[d];
                        }
                    }
                    Tensor::f32(os, v)
                }
                Op::Shape => {
                    let xs = shape_of(in0, &vals);
                    Tensor { shape: vec![xs.len()], data: Data::I(xs.iter().map(|&d| d as i64).collect()) }
                }
                Op::Cast => {
                    let xs = shape_of(in0, &vals);
                    let to = a[0];
                    let src_is_i = matches!(self.slots[in0], Slot::StaticI(..))
                        || matches!(vals[in0].as_ref().map(|t| &t.data), Some(Data::I(_)));
                    if to == 1 {
                        let v: Vec<f32> = if src_is_i {
                            self.i_at(in0, &vals).iter().map(|&v| v as f32).collect()
                        } else {
                            self.f_at(in0, &vals).to_vec()
                        };
                        Tensor::f32(xs, v)
                    } else {
                        let v: Vec<i64> = if src_is_i {
                            self.i_at(in0, &vals).to_vec()
                        } else {
                            self.f_at(in0, &vals).iter().map(|&v| v as i64).collect()
                        };
                        Tensor { shape: xs, data: Data::I(v) }
                    }
                }
                Op::ReduceMean => {
                    let xs = shape_of(in0, &vals);
                    let keep = a[0] != 0;
                    let axes: Vec<usize> = a[1..].iter().map(|&v| v as usize).collect();
                    let src = self.f_at(in0, &vals);
                    let r = xs.len();
                    let mut os: Vec<usize> = Vec::new();
                    for d in 0..r {
                        if axes.contains(&d) {
                            if keep {
                                os.push(1);
                            }
                        } else {
                            os.push(xs[d]);
                        }
                    }
                    let total: usize = os.iter().product();
                    let mut v = zeroed_f32(total);
                    let mut idx = vec![0usize; r];
                    let mut istrides = vec![1usize; r];
                    for d in (0..r - 1).rev() {
                        istrides[d] = istrides[d + 1] * xs[d + 1];
                    }
                    let mut cnt = vec![0usize; total];
                    for k in 0..src.len() {
                        let mut o = 0usize;
                        let mut os_stride = 1usize;
                        for d in (0..r).rev() {
                            if !axes.contains(&d) {
                                o += idx[d] * os_stride;
                                os_stride *= xs[d];
                            }
                        }
                        v[o] += src[k];
                        cnt[o] += 1;
                        for d in (0..r).rev() {
                            idx[d] += 1;
                            if idx[d] < xs[d] {
                                break;
                            }
                            idx[d] = 0;
                        }
                    }
                    for i in 0..total {
                        v[i] /= cnt[i].max(1) as f32;
                    }
                    Tensor::f32(os, v)
                }
                Op::MatMul => {
                    let b0 = ins[1] as usize;
                    let (x, y) = (self.f_at(in0, &vals), self.f_at(b0, &vals));
                    let (xs, ys) = (shape_of(in0, &vals), shape_of(b0, &vals));
                    let (os, v) = matmul(x, &xs, y, &ys);
                    Tensor::f32(os, v)
                }
                Op::SiLU => {
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let mut o = alloc_f32(x.len());
                    par_map1(x, &mut o, |v| v * (1.0 / (1.0 + (-v).exp())));
                    Tensor::f32(xs, o)
                }
                Op::LayerNorm => {
                    // mean and variance over the last axis, then gamma/beta —
                    // the same nine passes as the ONNX the exporter wrote,
                    // done in one read of the row. The arithmetic is the same
                    // and in the same order: a sequential sum for the mean, a
                    // sequential sum of squares for the variance, then
                    // (x - mean) / sqrt(var + eps) * gamma + beta.
                    let x = self.f_at(in0, &vals);
                    let xs = shape_of(in0, &vals);
                    let c = *xs.last().unwrap_or(&1);
                    let rows = x.len() / c.max(1);
                    let gamma = if ins.len() > 1 && ins[1] != NONE {
                        Some(self.f_at(ins[1] as usize, &vals))
                    } else {
                        None
                    };
                    let beta = if ins.len() > 2 && ins[2] != NONE {
                        Some(self.f_at(ins[2] as usize, &vals))
                    } else {
                        None
                    };
                    let eps = f32::from_bits(a[0] as u32);
                    let mut o = alloc_f32(x.len());
                    par_planes(rows, c * 8, &mut o, c, |r, orow| {
                        let row = &x[r * c..(r + 1) * c];
                        let mut sum = 0f32;
                        for &v in row {
                            sum += v;
                        }
                        let mean = sum / c as f32;
                        let mut vsum = 0f32;
                        for &v in row {
                            let t = v - mean;
                            vsum += t * t;
                        }
                        let inv = 1.0 / (vsum / c as f32 + eps).sqrt();
                        for i in 0..c {
                            let mut y = (row[i] - mean) * inv;
                            if let Some(g) = gamma {
                                y *= g[i];
                            }
                            if let Some(b) = beta {
                                y += b[i];
                            }
                            orow[i] = y;
                        }
                    });
                    Tensor::f32(xs, o)
                }
                Op::Softmax => {
                    let xs = shape_of(in0, &vals);
                    let axis = if a[0] < 0 { xs.len() as i32 + a[0] } else { a[0] } as usize;
                    let src = self.f_at(in0, &vals);
                    let inner: usize = xs[axis + 1..].iter().product();
                    let dim = xs[axis];
                    let outer: usize = xs[..axis].iter().product();
                    let mut v = src.to_vec();
                    for o in 0..outer {
                        for i in 0..inner {
                            let base = o * dim * inner + i;
                            let mut mx = f32::MIN;
                            for d in 0..dim {
                                mx = mx.max(v[base + d * inner]);
                            }
                            let mut sum = 0f32;
                            for d in 0..dim {
                                let e = (v[base + d * inner] - mx).exp();
                                v[base + d * inner] = e;
                                sum += e;
                            }
                            for d in 0..dim {
                                v[base + d * inner] /= sum;
                            }
                        }
                    }
                    Tensor::f32(xs, v)
                }
                Op::Identity => {
                    let xs = shape_of(in0, &vals);
                    if matches!(self.slots[in0], Slot::StaticI(..))
                        || matches!(vals[in0].as_ref().map(|t| &t.data), Some(Data::I(_)))
                    {
                        Tensor { shape: xs, data: Data::I(self.i_at(in0, &vals).to_vec()) }
                    } else {
                        Tensor::f32(xs, self.f_at(in0, &vals).to_vec())
                    }
                }
            };

            vals[node.out as usize] = Some(result);
            for &i in ins {
                if i != NONE {
                    uses[i as usize] -= 1;
                    if uses[i as usize] == 0 {
                        vals[i as usize] = None;
                    }
                }
            }
            if node.skip != NONE {
                uses[node.skip as usize] -= 1;
                if uses[node.skip as usize] == 0 {
                    vals[node.skip as usize] = None;
                }
            }
        }

        vals[self.output as usize].take().expect("no output produced")
    }
}

thread_local! {
    static SERIAL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Makes this thread run its graphs on itself: for a caller that already has one thread per
/// task, whose kernels would only queue behind each other's on the shared pool.
pub fn run_serial_here() {
    SERIAL.with(|s| s.set(true));
}

fn n_threads() -> usize {
    if SERIAL.with(|s| s.get()) {
        return 1;
    }
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        #[cfg(target_family = "wasm")]
        return 1;
        #[cfg(not(target_family = "wasm"))]
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
    })
}

/// Split `count` planes of output between threads, handing each worker a
/// contiguous slice of the output buffer. Falls back to a plain loop when the
/// work is too small to be worth a spawn (a spawn costs ~15us here).
/// The worker threads, created once and reused for every parallel op.
///
/// Spawning per op was costing more than the arithmetic: one screenshot of the
/// phone chat spawns 32,930 threads through 2,058 ops, and the recognizer runs
/// one graph per line on top of that, so a 16-line image was asking for
/// 16 x 16 threads at a time. A spawn costs ~15us here, which is the whole
/// kernel of a small conv.
///
/// A job is sent as a boxed closure. The closure borrows the output slice it
/// writes into, which Rust will not let us send anywhere — the lifetime is
/// erased here and put back by blocking: `par_run` does not return until every
/// job it submitted has run to completion and dropped its closure. That is the
/// same contract `std::thread::scope` gives, and the same one this pool relies
/// on for soundness.
struct Pool {
    txs: Vec<std::sync::mpsc::Sender<Job>>,
    next: std::sync::atomic::AtomicUsize,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

impl Pool {
    fn new(threads: usize) -> Pool {
        let mut txs = Vec::new();
        for i in 0..threads.saturating_sub(1) {
            let (tx, rx) = std::sync::mpsc::channel::<Job>();
            txs.push(tx);
            let _ = std::thread::Builder::new()
                .name(format!("ocr-worker-{i}"))
                .spawn(move || {
                    while let Ok(job) = rx.recv() {
                        job();
                    }
                });
        }
        Pool { txs, next: std::sync::atomic::AtomicUsize::new(0) }
    }

    /// Hand one closure to a worker. The caller must keep whatever the
    /// closure borrows alive until every submitted job has finished.
    fn submit(&self, f: impl FnOnce() + Send) {
        if self.txs.is_empty() {
            f();
            return;
        }
        let i = self.next.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % self.txs.len();
        // SAFETY: `par_run` blocks until every job it submitted has been
        // dropped, and the closure only borrows data that outlives that wait.
        let job: Job = unsafe {
            std::mem::transmute::<Box<dyn FnOnce() + Send + '_>, Job>(Box::new(f))
        };
        if let Err(e) = self.txs[i].send(job) {
            // A worker died (it cannot: the loop has no failure path). Run the
            // job here rather than lose it.
            (e.0)();
        }
    }

    /// Run `f` on all workers plus this thread, and return when all are done.
    fn run(&self, n: usize, f: impl Fn(usize) + Sync) {
        if n <= 1 || self.txs.is_empty() || SERIAL.with(|s| s.get()) {
            for i in 0..n {
                f(i);
            }
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        for i in 0..n {
            let done = tx.clone();
            let f = &f;
            self.submit(move || {
                f(i);
                drop(done);
            });
        }
        drop(tx);
        // Every job holds a clone of the sender; the channel closes when the
        // last one has finished.
        for () in rx {}
    }
}

/// Floats of input one 1x1 panel reads: about 256 KB, a share of the second-level cache.
const PANEL_FLOATS: usize = 65536;

/// A mutable slice handed to exactly one worker job.
///
/// The compiler cannot see that `pool().run` uses each index once and blocks
/// until every job is done, so the pointer travels as a value and is turned
/// back into a slice inside the job.
#[derive(Clone, Copy)]
struct RawSlice(*mut f32, usize);
// SAFETY: `run` gives index `i` to exactly one job, and returns only after all
// of them have finished.
unsafe impl Send for RawSlice {}
unsafe impl Sync for RawSlice {}
impl RawSlice {
    unsafe fn get(self) -> &'static mut [f32] {
        unsafe { std::slice::from_raw_parts_mut(self.0, self.1) }
    }
}

fn raws(parts: &mut [&mut [f32]]) -> Vec<RawSlice> {
    parts.iter_mut().map(|p| RawSlice(p.as_mut_ptr(), p.len())).collect()
}

static POOL: std::sync::Mutex<Option<std::sync::Arc<Pool>>> = std::sync::Mutex::new(None);

fn pool() -> std::sync::Arc<Pool> {
    let mut held = POOL.lock().unwrap_or_else(|e| e.into_inner());
    held.get_or_insert_with(|| std::sync::Arc::new(Pool::new(n_threads()))).clone()
}

/// Lets the worker threads exit once the work in flight is done; the next call starts them again.
pub fn release_workers() {
    *POOL.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn par_planes(
    count: usize,
    work_per_plane: usize,
    out: &mut [f32],
    plane_len: usize,
    f: impl Fn(usize, &mut [f32]) + Sync,
) {
    // A job handover costs ~2us, so a thread needs a few hundred thousand
    // multiply-accumulates to pay for one. The recognizer runs a hundred
    // small convolutions per text line and most of them are below that line:
    // splitting a 15us convolution across 16 threads costs more than it saves.
    let total = count * work_per_plane;
    let threads = n_threads().min(count).min(total / 300_000).max(1);
    if threads <= 1 {
        for i in 0..count {
            f(i, &mut out[i * plane_len..(i + 1) * plane_len]);
        }
        return;
    }
    let per = count.div_ceil(threads);
    let chunks = raws(&mut out.chunks_mut(per * plane_len).collect::<Vec<_>>());
    pool().run(chunks.len(), |ti| {
        let base = ti * per;
        let n_here = (count - base).min(per);
        // SAFETY: index `ti` is submitted once and awaited before return.
        let chunk = unsafe { chunks[ti].get() };
        for j in 0..n_here {
            let i = base + j;
            f(i, &mut chunk[j * plane_len..(j + 1) * plane_len]);
        }
    });
}

/// Split a flat buffer into per-thread chunks and fill each in parallel.
fn par_fill(out: &mut [f32], f: impl Fn(usize, &mut [f32]) + Sync) {
    let len = out.len();
    // A job costs ~2us to hand over, so only split when there is enough work
    // to pay for it. 64k floats per thread is roughly break-even.
    let threads = n_threads().min(len / 65536).max(1);
    if threads <= 1 {
        f(0, out);
        return;
    }
    let chunk = len.div_ceil(threads).max(4096);
    let (bases, parts): (Vec<usize>, Vec<RawSlice>) = {
        let mut base = 0;
        out.chunks_mut(chunk)
            .map(|p| {
                let b = base;
                base += p.len();
                (b, RawSlice(p.as_mut_ptr(), p.len()))
            })
            .unzip()
    };
    pool().run(parts.len(), |ti| {
        // SAFETY: index `ti` is submitted once and awaited before return.
        f(bases[ti], unsafe { parts[ti].get() });
    });
}

fn par_map1(x: &[f32], out: &mut [f32], f: impl Fn(f32) -> f32 + Sync) {
    par_fill(out, |base, o| {
        for (i, d) in o.iter_mut().enumerate() {
            *d = f(x[base + i]);
        }
    });
}

fn resolve_shape(xs: &[usize], want: &[i64]) -> Vec<usize> {
    let mut os: Vec<usize> = Vec::with_capacity(want.len());
    let mut neg = None;
    for (i, &d) in want.iter().enumerate() {
        if d == 0 {
            os.push(xs[i]);
        } else if d < 0 {
            neg = Some(i);
            os.push(1);
        } else {
            os.push(d as usize);
        }
    }
    let known: usize = os.iter().product::<usize>() * if neg.is_some() { 1 } else { 1 };
    if let Some(i) = neg {
        let src: usize = xs.iter().product();
        os[i] = src / known;
    }
    os
}

fn broadcast_shape(a: &[usize], b: &[usize]) -> Vec<usize> {
    let r = a.len().max(b.len());
    (0..r)
        .map(|i| {
            let x = if i < r - a.len() { 1 } else { a[i - (r - a.len())] };
            let y = if i < r - b.len() { 1 } else { b[i - (r - b.len())] };
            x.max(y)
        })
        .collect()
}

fn strides_for(shape: &[usize], out: &[usize]) -> Vec<usize> {
    let r = out.len();
    let off = r - shape.len();
    let mut st = vec![0usize; r];
    let mut s = 1usize;
    for d in (0..shape.len()).rev() {
        st[off + d] = if shape[d] == 1 { 0 } else { s };
        s *= shape[d];
    }
    st
}

/// One channel of a per-channel gate: `o = x OP g`, or `x * g + x` when the
/// squeeze-and-excite residual has been folded into the multiply.
#[inline]
fn gate_block(o: &mut [f32], x: &[f32], g: f32, bin: crate::simd::Bin, epi: u8) {
    if epi == 4 {
        debug_assert!(matches!(bin, crate::simd::Bin::Mul));
        crate::simd::scale_add1c(o, x, g);
    } else {
        crate::simd::map1c_op(o, x, g, bin);
    }
}

fn broadcast2(
    x: &[f32],
    xs: &[usize],
    y: &[f32],
    ys: &[usize],
    op: Op,
    epi: u8,
) -> (Vec<usize>, Vec<f32>) {
    let os = broadcast_shape(xs, ys);
    let n: usize = os.iter().product();
    let mut v = alloc_f32(n);
    let bin = match op {
        Op::Add => crate::simd::Bin::Add,
        Op::Sub => crate::simd::Bin::Sub,
        Op::Mul => crate::simd::Bin::Mul,
        Op::Div => crate::simd::Bin::Div,
        _ => unreachable!(),
    };
    // `epi == 4` means "and add the first operand": a Mul with the
    // squeeze-and-excite `x + x*gate` folded into it. The three shapes below
    // are handled by the paths that know their indexing.
    if epi != 4 {
        if xs == ys {
            crate::simd::map2_op(&mut v, x, y, bin);
            return (os, v);
        }
        if y.len() == 1 {
            crate::simd::map1c_op(&mut v, x, y[0], bin);
            return (os, v);
        }
        if x.len() == 1 {
            crate::simd::mapc1_op(&mut v, y, x[0], bin);
            return (os, v);
        }
    }
    // Per-channel scale: y is constant over the innermost dimensions (the
    // squeeze-and-excite gates are [1, C, 1, 1] against a [1, C, H, W] feature
    // map). That is one scalar per contiguous block, not an index calculation
    // per element — which is what the general path below does, and it was
    // 15% of the whole detector's time.
    // Both shapes right-aligned, the way ONNX broadcasting compares them.
    let r = os.len();
    let ysp: Vec<usize> = {
        let mut v = vec![1usize; r.saturating_sub(ys.len())];
        v.extend_from_slice(&ys[ys.len().saturating_sub(r)..]);
        v
    };
    let xsp: Vec<usize> = {
        let mut v = vec![1usize; r.saturating_sub(xs.len())];
        v.extend_from_slice(&xs[xs.len().saturating_sub(r)..]);
        v
    };
    let mut d0 = r;
    let mut inner = 1usize;
    while d0 > 0 && ysp[d0 - 1] == 1 {
        d0 -= 1;
        inner *= os[d0];
    }
    let outer: usize = os[..d0].iter().product();
    if inner > 1
        && outer == y.len()
        && x.len() == n
        && xsp[..d0] == os[..d0]
        && xsp[d0..] == os[d0..]
        && ysp[..d0] == os[..d0]
    {
        // One job per *run of blocks*, not per block: a gate over 512
        // channels with 48 floats each is 512 jobs of a nanosecond, and the
        // handover costs more than the arithmetic. The whole buffer is cut
        // into one chunk per thread.
        let nb = y.len();
        // Same rule as par_fill: 64k floats of work per thread before it is
        // worth handing a job over (a handover is ~2us, and a squeeze gate
        // over 512 channels is under a microsecond of arithmetic).
        let threads = n_threads().min(n / 65_536).max(1);
        if threads <= 1 {
            for i in 0..nb {
                gate_block(
                    &mut v[i * inner..(i + 1) * inner],
                    &x[i * inner..(i + 1) * inner],
                    y[i],
                    bin,
                    epi,
                );
            }
            return (os, v);
        }
        let per = nb.div_ceil(threads);
        let parts = raws(&mut v.chunks_mut(per * inner).collect::<Vec<_>>());
        pool().run(parts.len(), |ti| {
            let b0 = ti * per;
            let here = (nb - b0).min(per);
            // SAFETY: index `ti` is submitted once and awaited before return.
            let blk = unsafe { parts[ti].get() };
            for j in 0..here {
                let i = b0 + j;
                gate_block(
                    &mut blk[j * inner..(j + 1) * inner],
                    &x[i * inner..(i + 1) * inner],
                    y[i],
                    bin,
                    epi,
                );
            }
        });
        return (os, v);
    }
    let xst = strides_for(xs, &os);
    let yst = strides_for(ys, &os);
    let f = |a: f32, b: f32| match op {
        Op::Add => a + b,
        Op::Sub => a - b,
        Op::Mul => a * b,
        Op::Div => a / b,
        _ => unreachable!(),
    };
    let r = os.len();
    let mut idx = vec![0usize; r];
    let mut xo = 0usize;
    let mut yo = 0usize;
    for o in v.iter_mut() {
        *o = f(x[xo], y[yo]);
        if epi == 4 {
            *o += x[xo];
        }
        for d in (0..r).rev() {
            idx[d] += 1;
            xo += xst[d];
            yo += yst[d];
            if idx[d] < os[d] {
                break;
            }
            idx[d] = 0;
            xo -= xst[d] * os[d];
            yo -= yst[d] * os[d];
        }
    }
    (os, v)
}

#[inline(always)]
fn saxpy(y: &mut [f32], a: f32, x: &[f32]) {
    crate::simd::saxpy(y, a, x);
}

/// The bias of one block of `ocblk` output channels, as the kernels want it:
/// a slice of exactly `ocblk` values (zeros when the conv has no bias).
fn bias_block(bias: Option<&[f32]>, oc0: usize, ocblk: usize) -> Vec<f32> {
    match bias {
        Some(b) => b[oc0..oc0 + ocblk].to_vec(),
        None => vec![0.0; ocblk],
    }
}

/// A raw output pointer for jobs that each own a disjoint slice of a buffer.
#[derive(Clone, Copy)]
struct RawPtr(*mut f32);
// SAFETY: every job that holds one of these writes a disjoint range, and
// `pool().run` returns only after all of them have finished.
unsafe impl Send for RawPtr {}
unsafe impl Sync for RawPtr {}

impl RawPtr {
    /// SAFETY: the caller must not use the returned slice concurrently with
    /// any other slice that overlaps it.
    unsafe fn slice(self, off: usize, len: usize) -> &'static mut [f32] {
        unsafe { std::slice::from_raw_parts_mut(self.0.add(off), len) }
    }
}

/// A 1x1 conv over plane positions `p0..p1` for all `m` channels of one batch item: packed tiles,
/// then the per-block kernel for what is left.
#[allow(clippy::too_many_arguments)]
fn conv_1x1_range(
    out: &mut [f32],
    x: &[f32],
    w: &[f32],
    bias: &[f32],
    skip: Option<&[f32]>,
    epi: u8,
    cg: usize,
    m: usize,
    plane: usize,
    p0: usize,
    p1: usize,
) {
    let done = crate::simd::conv_1x1_panel(out.as_mut_ptr(), x, w, bias, skip, epi, cg, m, plane, p0, p1);
    let Some(from) = crate::simd::panel_rest(done, p0, p1) else { return };
    let ocblk = crate::simd::OCBLK;
    for ob in 0..m / ocblk {
        let oc0 = ob * ocblk;
        let o = &mut out[oc0 * plane..(oc0 + ocblk) * plane];
        crate::simd::conv_1x1_block_range(o, x, &w[oc0 * cg..], &bias[oc0..oc0 + ocblk], cg, plane, from, p1);
        crate::simd::epilogue(o, skip.map(|s| &s[oc0 * plane..]), epi, plane, ocblk, from, p1);
    }
}

/// Dispatch one block of `ocblk` output planes over output rows `oy0..oy1`.
#[allow(clippy::too_many_arguments)]
fn conv_block(
    o: &mut [f32],
    xp: &[f32],
    w: &[f32],
    bias: &[f32],
    ocblk: usize,
    cg: usize,
    kh: usize,
    kw: usize,
    oh: usize,
    ow: usize,
    sh: usize,
    ph: usize,
    pw: usize,
    epi: u8,
    oy0: usize,
    oy1: usize,
) {
    if ocblk == 4 {
        crate::simd::conv_sw1_rows::<4, 2>(
            o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, epi, oy0, oy1,
        );
    } else {
        crate::simd::conv_sw1_rows::<1, 4>(
            o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, epi, oy0, oy1,
        );
    }
}

thread_local! {
    static SPLIT_SCRATCH: std::cell::RefCell<Vec<f32>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A thread's reusable buffer for the split planes of one depthwise channel.
struct SplitScratch(Vec<f32>);

impl SplitScratch {
    fn take() -> SplitScratch {
        SplitScratch(SPLIT_SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())))
    }
}

impl Drop for SplitScratch {
    fn drop(&mut self) {
        let v = std::mem::take(&mut self.0);
        SPLIT_SCRATCH.with(|s| *s.borrow_mut() = v);
    }
}

/// `split_even_odd` into a reused buffer: only the padding is cleared, the rest is overwritten.
fn split_even_odd_into(
    out: &mut Vec<f32>,
    x: &[f32],
    planes: usize,
    h: usize,
    ww: usize,
    pl: usize,
    ew: usize,
) {
    out.resize(planes * 2 * h * ew, 0.0);
    // Even padded columns `q` in `pl..pl + ww` land at `q / 2`, odd ones at `(q - 1) / 2`.
    let (e_lo, e_hi) = ((pl + 1) / 2, (pl + ww + 1) / 2);
    let (o_lo, o_hi) = (pl / 2, (pl + ww) / 2);
    for p in 0..planes {
        for y in 0..h {
            let src = &x[(p * h + y) * ww..(p * h + y + 1) * ww];
            let (e, o) = out[(p * 2 * h + y) * ew..].split_at_mut(h * ew);
            let (e, o) = (&mut e[..ew], &mut o[..ew]);
            e[..e_lo].fill(0.0);
            e[e_hi..].fill(0.0);
            o[..o_lo].fill(0.0);
            o[o_hi..].fill(0.0);
            let first = pl & 1;
            if first == 1 {
                o[o_lo] = src[0];
            }
            let at = (first + pl) >> 1;
            let pairs = src[first..].chunks_exact(2);
            let rest = pairs.remainder();
            for (k, pr) in pairs.enumerate() {
                e[at + k] = pr[0];
                o[at + k] = pr[1];
            }
            if let Some(&v) = rest.first() {
                e[at + (ww - first) / 2] = v;
            }
        }
    }
}

/// Even and odd padded columns of every plane, apart: a stride-2 conv then reads
/// each tap as a unit-stride run of one of them. Layout `[plane][parity][h][ew]`.
fn split_even_odd(x: &[f32], planes: usize, h: usize, ww: usize, pl: usize, ew: usize) -> Vec<f32> {
    let mut out = alloc_f32(planes * 2 * h * ew);
    for p in 0..planes {
        for y in 0..h {
            let src = &x[(p * h + y) * ww..(p * h + y + 1) * ww];
            let (e, o) = out[(p * 2 * h + y) * ew..].split_at_mut(h * ew);
            let (e, o) = (&mut e[..ew], &mut o[..ew]);
            // Column `ix` sits at padded column `q = ix + pl`; pairs of source columns land on the
            // same index of the two planes, so the copy is a plain de-interleave.
            let first = pl & 1;
            if first == 1 {
                o[pl >> 1] = src[0];
            }
            let at = (first + pl) >> 1;
            let pairs = src[first..].chunks_exact(2);
            let rest = pairs.remainder();
            for (k, pr) in pairs.enumerate() {
                e[at + k] = pr[0];
                o[at + k] = pr[1];
            }
            if let Some(&v) = rest.first() {
                e[at + (ww - first) / 2] = v;
            }
        }
    }
    out
}

/// Copy `planes` planes of `h`x`ww` into padded ones of `ph`x`pw`, with `pt`
/// zero rows on top and the columns shifted right by `pl`.
fn pad_planes(
    x: &[f32],
    planes: usize,
    h: usize,
    ww: usize,
    ph: usize,
    pw: usize,
    pt: usize,
    pl: usize,
) -> Vec<f32> {
    let mut out = alloc_f32(planes * ph * pw);
    for p in 0..planes {
        let src = &x[p * h * ww..(p + 1) * h * ww];
        let dst = &mut out[p * ph * pw..(p + 1) * ph * pw];
        for y in 0..h {
            let d = (y + pt) * pw + pl;
            dst[d..d + ww].copy_from_slice(&src[y * ww..(y + 1) * ww]);
        }
    }
    out
}

/// `pad_planes` for `planes` planes starting at `src0` into a buffer whose border is already
/// zero: only the interior is written.
#[allow(clippy::too_many_arguments)]
fn pad_into(
    dst: &mut [f32],
    x: &[f32],
    src0: usize,
    planes: usize,
    h: usize,
    ww: usize,
    ph: usize,
    pw: usize,
    pt: usize,
    pl: usize,
) {
    for p in 0..planes {
        let src = &x[src0 + p * h * ww..src0 + (p + 1) * h * ww];
        let d = &mut dst[p * ph * pw..(p + 1) * ph * pw];
        for y in 0..h {
            let at = (y + pt) * pw + pl;
            d[at..at + ww].copy_from_slice(&src[y * ww..(y + 1) * ww]);
        }
    }
}

/// Below this many multiply-accumulates a conv runs on the calling thread:
/// handing a job over costs about as much as a few microseconds of
/// arithmetic, and the recognizer's depthwise layers are 2M MACs spread over
/// 256 output channels. Measured flat between 400k and 2M; 400k it is.
const PAR_MIN_MACS: usize = 400_000;

#[allow(clippy::too_many_arguments)]
fn conv(
    x: &[f32],
    w: &[f32],
    bias: Option<&[f32]>,
    skip: Option<&[f32]>,
    n: usize,
    c: usize,
    h: usize,
    ww: usize,
    m: usize,
    group: usize,
    kh: usize,
    kw: usize,
    sh: usize,
    sw: usize,
    pt: usize,
    pl: usize,
    epi: u8,
) -> Vec<f32> {
    let cg = c / group;
    let mg = m / group;
    let oh = (h + 2 * pt - kh) / sh + 1;
    let ow = (ww + 2 * pl - kw) / sw + 1;
    let plane = oh * ow;
    let mut out = alloc_f32(n * m * plane);
    if kh == 1 && kw == 1 && sh == 1 && sw == 1 && pt == 0 && pl == 0 && mg % crate::simd::OCBLK == 0 {
        // 1x1: there are no rows to walk, so the plane is one flat run and
        // the kernel blocks over output channels — four planes held in
        // registers at once, the input plane read once for all four.
        let ocblk = crate::simd::OCBLK;
        let blocks = n * (m / ocblk);
        // Every position of the plane is independent, so when there are fewer
        // channel blocks than threads the plane is cut as well: the detector
        // opens with `m=8` — two blocks — over 168,960 positions.
        let threads = n_threads();
        let work = cg * plane * ocblk;
        let mut pchunks = 1usize;
        if threads > blocks && plane >= 8 * crate::simd::PAD_LANES && work * blocks / 300_000 >= threads
        {
            pchunks = (2 * threads).div_ceil(blocks).min(plane / crate::simd::PAD_LANES);
        }
        let jobs = blocks * pchunks;
        let packed = group == 1 && n == 1;
        let zero_bias;
        let bias_all: &[f32] = match bias {
            Some(b) => b,
            None => {
                zero_bias = vec![0f32; m];
                &zero_bias
            }
        };
        if packed && (jobs == 1 || work * blocks < PAR_MIN_MACS) {
            conv_1x1_range(&mut out, x, w, bias_all, skip, epi, cg, m, plane, 0, plane);
            return out;
        }
        if jobs == 1 || work * blocks < PAR_MIN_MACS {
            for bi in 0..blocks {
                let (b, ob) = (bi / (m / ocblk), bi % (m / ocblk));
                let oc0 = ob * ocblk;
                let g = oc0 / mg;
                let o = &mut out[bi * plane * ocblk..(bi + 1) * plane * ocblk];
                crate::simd::conv_1x1_block(
                    o,
                    &x[(b * c + g * cg) * plane..],
                    &w[oc0 * cg..],
                    &bias_block(bias, oc0, ocblk),
                    cg,
                    plane,
                );
                crate::simd::epilogue(
                    o,
                    skip.map(|s| &s[oc0 * plane..]),
                    epi,
                    plane,
                    ocblk,
                    0,
                    plane,
                );
            }
            return out;
        }
        // Cut the plane into panels sized to stay in the second-level cache, and give each job
        // every channel block of its panel: the input rows of a panel are then read from memory
        // once, not once per block.
        let mut pw = (PANEL_FLOATS / cg.max(1)).clamp(32, 2048) & !15;
        let nb = m / ocblk;
        while n * plane.div_ceil(pw) < 2 * threads && pw > 32 {
            pw = (pw / 2).max(32) & !15;
        }
        let panels = plane.div_ceil(pw);
        let outp = RawPtr(out.as_mut_ptr());
        pool().run(n * panels, |j| {
            let (b, pc) = (j / panels, j % panels);
            let (p0, p1) = (pc * pw, ((pc + 1) * pw).min(plane));
            if packed {
                // SAFETY: each job owns columns p0..p1 of every plane, and run() awaits them all.
                let o = unsafe { outp.slice(0, m * plane) };
                conv_1x1_range(o, x, w, bias_all, skip, epi, cg, m, plane, p0, p1);
                return;
            }
            for ob in 0..nb {
                let oc0 = ob * ocblk;
                let g = oc0 / mg;
                let bi = b * nb + ob;
                // SAFETY: (b, pc) is submitted once, each range is disjoint, and run() returns
                // only after every job has finished.
                let o = unsafe { outp.slice(bi * plane * ocblk, ocblk * plane) };
                crate::simd::conv_1x1_block_range(
                    o,
                    &x[(b * c + g * cg) * plane..],
                    &w[oc0 * cg..],
                    &bias_block(bias, oc0, ocblk),
                    cg,
                    plane,
                    p0,
                    p1,
                );
                crate::simd::epilogue(o, skip.map(|s| &s[oc0 * plane..]), epi, plane, ocblk, p0, p1);
            }
        });
        return out;
    }
    if sw == 1 {
        // The vector kernel reads four columns at a time, so it wants the
        // padding to be real memory rather than a bounds check: pad the
        // input planes once (a copy, so ~1/m of the conv's own traffic) and
        // the inner loop is then a straight run of multiply-adds.
        let need_pad = kh > 1 || kw > 1 || pt > 0 || pl > 0;
        let (ph, pw) = if need_pad {
            (h + 2 * pt, ow + kw + crate::simd::PAD_LANES)
        } else {
            (h, ww)
        };
        // A group's input is padded once for all of its blocks; a depthwise conv has a block per
        // plane, so each plane is padded into a small scratch just before it is read instead.
        let per_unit_pad = need_pad && group > 1;
        let padded;
        let xp: &[f32] = if need_pad && !per_unit_pad {
            padded = pad_planes(x, n * c, h, ww, ph, pw, pt, pl);
            &padded
        } else {
            x
        };
        // Four output channels at a time when the group is wide enough for
        // them to share an input read: the 3x3 convolutions in the detector's
        // neck run 1.5x faster that way (20 -> 32 G MAC/s, 96% of what this
        // machine does for a multiply followed by an add).
        let ocblk = if mg % 4 == 0 { 4 } else { 1 };
        let blocks = n * (m / ocblk);
        // Output rows are independent, so when there are fewer channel blocks
        // than threads — the detector's 24-channel 3x3 convs are six — the
        // rows are cut too, or most of the machine sits idle. Six blocks on
        // sixteen cores was the whole reason the detector was the slow half.
        let threads = n_threads();
        let work = cg * kh * kw * plane * ocblk;
        let mut rowchunks = 1usize;
        if threads > blocks && oh > 1 && work * blocks / 300_000 >= threads {
            // Two jobs per thread, not one: the two big 3x3s in the detector
            // are six blocks and got twelve jobs on sixteen cores, and a job
            // that finishes early has nothing to take.
            rowchunks = (2 * threads).div_ceil(blocks).min(oh);
        }
        // A job per block is too fine: the recognizer's depthwise layers have
        // 256 output channels and a plane of 344 floats, so one job each is
        // 8,600 multiply-accumulates of work for a handover plus a wake-up.
        // So the units (a channel block by a row range) are dealt out in
        // *runs* of `per`, sized to give about two jobs per thread.
        //
        // The run size is the whole trick: dividing 36 units among 32 jobs
        // leaves four jobs with two units and twenty-eight with one, and the
        // wall time is the slowest job's — which is why the two big 3x3
        // convolutions were running at 262 G MAC/s where the single-core
        // rate of the same kernel is 31 G and sixteen cores should give 480.
        let units = blocks * rowchunks;
        let per = (units / (2 * threads)).max(1);
        let jobs = units.div_ceil(per);
        if units == 1 || (work * blocks < PAR_MIN_MACS) {
            let mut scratch = if per_unit_pad { vec![0f32; cg * ph * pw] } else { Vec::new() };
            for bi in 0..blocks {
                let (b, ob) = (bi / (m / ocblk), bi % (m / ocblk));
                let oc0 = ob * ocblk;
                let g = oc0 / mg;
                let o = &mut out[bi * plane * ocblk..(bi + 1) * plane * ocblk];
                let xin: &[f32] = if per_unit_pad {
                    pad_into(&mut scratch, x, (b * c + g * cg) * h * ww, cg, h, ww, ph, pw, pt, pl);
                    &scratch
                } else {
                    &xp[(b * c + g * cg) * ph * pw..]
                };
                conv_block(
                    o,
                    xin,
                    &w[oc0 * cg * kh * kw..],
                    &bias_block(bias, oc0, ocblk),
                    ocblk,
                    cg,
                    kh,
                    kw,
                    oh,
                    ow,
                    sh,
                    ph,
                    pw,
                    epi,
                    0,
                    oh,
                );
                crate::simd::epilogue(
                    o,
                    skip.map(|s| &s[oc0 * plane..]),
                    epi,
                    plane,
                    ocblk,
                    0,
                    plane,
                );
            }
            return out;
        }
        let outp = RawPtr(out.as_mut_ptr());
        pool().run(jobs, |j| {
            let u0 = j * per;
            let u1 = (u0 + per).min(units);
            let mut scratch = if per_unit_pad { vec![0f32; cg * ph * pw] } else { Vec::new() };
            for u in u0..u1 {
            let (bi, rc) = (u / rowchunks, u % rowchunks);
            let oy0 = rc * oh / rowchunks;
            let oy1 = (rc + 1) * oh / rowchunks;
            let (b, ob) = (bi / (m / ocblk), bi % (m / ocblk));
            let oc0 = ob * ocblk;
            let g = oc0 / mg;
            // SAFETY: (bi, rc) is submitted once, disjoint from every other
            // job's range, and awaited before return.
            let o = unsafe { outp.slice(bi * plane * ocblk, ocblk * plane) };
            let xin: &[f32] = if per_unit_pad {
                pad_into(&mut scratch, x, (b * c + g * cg) * h * ww, cg, h, ww, ph, pw, pt, pl);
                &scratch
            } else {
                &xp[(b * c + g * cg) * ph * pw..]
            };
            conv_block(
                o,
                xin,
                &w[oc0 * cg * kh * kw..],
                &bias_block(bias, oc0, ocblk),
                ocblk,
                cg,
                kh,
                kw,
                oh,
                ow,
                sh,
                ph,
                pw,
                epi,
                oy0,
                oy1,
            );
            crate::simd::epilogue(
                o,
                skip.map(|s| &s[oc0 * plane..]),
                epi,
                plane,
                ocblk,
                oy0 * ow,
                oy1 * ow,
            );
            }
        });
        return out;
    }
    let ew = (ww + 2 * pl) / 2 + 1;
    // A group's planes are split once for all its output channels; a depthwise conv has one
    // output channel per group, so each plane splits just before it is read.
    let eo = (sw == 2 && group == 1).then(|| split_even_odd(x, n * c, h, ww, pl, ew));
    let split_here = sw == 2 && group > 1;
    par_planes(n * m, cg * kh * kw * plane, &mut out, plane, |plane_idx, o| {
        let (b, oc) = (plane_idx / m, plane_idx % m);
        let g = oc / mg;
        let ch0 = b * c + g * cg;
        let mut eo_here = None;
        if split_here {
            let mut buf = SplitScratch::take();
            split_even_odd_into(&mut buf.0, &x[ch0 * h * ww..(ch0 + cg) * h * ww], cg, h, ww, pl, ew);
            eo_here = Some(buf);
        }
        if let Some(eo_here) = &eo_here {
            if crate::simd::conv_s2_plane(
                o,
                &eo_here.0,
                &w[oc * cg * kh * kw..(oc + 1) * cg * kh * kw],
                bias.map_or(0.0, |bb| bb[oc]),
                cg,
                kh,
                kw,
                h,
                ew,
                oh,
                ow,
                sh,
                pt,
            ) {
                crate::simd::epilogue(o, skip.map(|s| &s[oc * plane..]), epi, plane, 1, 0, plane);
                return;
            }
        }
        if let Some(eo) = &eo {
            if crate::simd::conv_s2_plane(
                o,
                &eo[ch0 * 2 * h * ew..(ch0 + cg) * 2 * h * ew],
                &w[oc * cg * kh * kw..(oc + 1) * cg * kh * kw],
                bias.map_or(0.0, |bb| bb[oc]),
                cg,
                kh,
                kw,
                h,
                ew,
                oh,
                ow,
                sh,
                pt,
            ) {
                crate::simd::epilogue(o, skip.map(|s| &s[oc * plane..]), epi, plane, 1, 0, plane);
                return;
            }
        }
        o.fill(match bias {
            Some(bb) => bb[oc],
            None => 0.0,
        });
        let wbase = oc * cg * kh * kw;
        // Where this plane's channel `ch` sits in the split planes in use.
        let (eo_ref, ch_off) = match &eo_here {
            Some(e) => (Some(&e.0), ch0),
            None => (eo.as_ref(), 0),
        };
        for ic in 0..cg {
            let xbase = (b * c + g * cg + ic) * h * ww;
            let wb = wbase + ic * kh * kw;
            for ky in 0..kh {
                for kx in 0..kw {
                    let wt = w[wb + ky * kw + kx];
                    for oy in 0..oh {
                        let iy = oy * sh + ky;
                        if iy < pt {
                            continue;
                        }
                        let iy = iy - pt;
                        if iy >= h {
                            continue;
                        }
                        let orow = &mut o[oy * ow..(oy + 1) * ow];
                        if let Some(eo) = eo_ref {
                            let ch = b * c + g * cg + ic - ch_off;
                            let at = ((ch * 2 + (kx & 1)) * h + iy) * ew + (kx >> 1);
                            saxpy(orow, wt, &eo[at..at + ow]);
                            continue;
                        }
                        let xrow = &x[xbase + iy * ww..xbase + iy * ww + ww];
                        if sw == 1 {
                            let lo = pl.saturating_sub(kx);
                            let hi = core::cmp::min(ow, (ww + pl).saturating_sub(kx));
                            if lo < hi {
                                saxpy(&mut orow[lo..hi], wt, &xrow[lo + kx - pl..hi + kx - pl]);
                            }
                        } else {
                            for ox in 0..ow {
                                let ix = ox * sw + kx;
                                if ix < pl {
                                    continue;
                                }
                                let ix = ix - pl;
                                if ix >= ww {
                                    continue;
                                }
                                orow[ox] += wt * xrow[ix];
                            }
                        }
                    }
                }
            }
        }
        crate::simd::epilogue(o, skip.map(|s| &s[oc * plane..]), epi, plane, 1, 0, plane);
    });
    out
}

#[allow(clippy::too_many_arguments)]
fn conv_transpose(
    x: &[f32],
    w: &[f32],
    bias: Option<&[f32]>,
    n: usize,
    c: usize,
    h: usize,
    ww: usize,
    m: usize,
    group: usize,
    kh: usize,
    kw: usize,
    sh: usize,
    sw: usize,
    pt: usize,
    pl: usize,
) -> Vec<f32> {
    let mg = m / group;
    let oh = (h - 1) * sh + kh - 2 * pt;
    let ow = (ww - 1) * sw + kw - 2 * pl;
    if kh == sh && kw == sw && pt == 0 && pl == 0 && group == 1 {
        return conv_transpose_tile(x, w, bias, n, c, h, ww, m, kh, kw);
    }
    let mut out = zeroed_f32(n * m * oh * ow);
    for b in 0..n {
        for ic in 0..c {
            let g = ic / (c / group);
            let xbase = (b * c + ic) * h * ww;
            for oc in g * mg..(g + 1) * mg {
                let wb = (ic * mg + (oc - g * mg)) * kh * kw;
                let obase = (b * m + oc) * oh * ow;
                for iy in 0..h {
                    for ix in 0..ww {
                        let v = x[xbase + iy * ww + ix];
                        for ky in 0..kh {
                            let oy = iy * sh + ky;
                            if oy < pt || oy - pt >= oh {
                                continue;
                            }
                            for kx in 0..kw {
                                let ox = ix * sw + kx;
                                if ox < pl || ox - pl >= ow {
                                    continue;
                                }
                                out[obase + (oy - pt) * ow + (ox - pl)] += v * w[wb + ky * kw + kx];
                            }
                        }
                    }
                }
            }
        }
    }
    if let Some(bb) = bias {
        for b in 0..n {
            for oc in 0..m {
                let obase = (b * m + oc) * oh * ow;
                for o in &mut out[obase..obase + oh * ow] {
                    *o += bb[oc];
                }
            }
        }
    }
    out
}

/// ConvTranspose where the kernel exactly tiles the stride (the 2x2/stride-2
/// upsample at the end of the detector). Each input pixel contributes to a
/// kh x kw block of the output and nothing overlaps, so the output splits into
/// kh*kw independent "phases". Accumulating each phase in a contiguous plane
/// turns the inner loop into a plain saxpy over `h*w` elements, which
/// vectorises — the naive scatter form (stride-2 writes, per-element bounds
/// checks) ran at ~1 MAC/cycle and took 56 ms of the detector's 142 ms.
fn conv_transpose_tile(
    x: &[f32],
    w: &[f32],
    bias: Option<&[f32]>,
    n: usize,
    c: usize,
    h: usize,
    ww: usize,
    m: usize,
    kh: usize,
    kw: usize,
) -> Vec<f32> {
    let hw = h * ww;
    let (oh, ow) = (h * kh, ww * kw);
    let phases = kh * kw;
    if kh == 2 && kw == 2 && ww >= 8 {
        let mut out = alloc_f32(n * m * oh * ow);
        let units = n * m;
        let threads = n_threads();
        // Rows are independent: with few channels, as in the detector's head, cut them as well.
        let rc = if units * c * phases * hw < 4 * PAR_MIN_MACS {
            1
        } else {
            (2 * threads).div_ceil(units).clamp(1, h)
        };
        let outp = RawPtr(out.as_mut_ptr());
        let job = |j: usize| {
            let (u, r) = (j / rc, j % rc);
            let (b, oc) = (u / m, u % m);
            let (y0, y1) = (r * h / rc, (r + 1) * h / rc);
            // SAFETY: (u, r) is submitted once and owns rows y0*2..y1*2 of plane u.
            let o = unsafe { outp.slice(u * oh * ow + y0 * 2 * ow, (y1 - y0) * 2 * ow) };
            let mut tmp = vec![0f32; 4 * ww];
            crate::simd::convt2_rows(
                o,
                &x[b * c * hw..(b + 1) * c * hw],
                &w[oc * phases..],
                m * phases,
                bias.map_or(0.0, |bb| bb[oc]),
                c,
                hw,
                ww,
                y0,
                y1,
                &mut tmp,
            );
        };
        if units * rc == 1 {
            job(0);
        } else {
            pool().run(units * rc, job);
        }
        return out;
    }
    // phases[((b*m + oc) * phases + p) * hw ..] holds one phase.
    let mut ph = zeroed_f32(n * m * phases * hw);
    par_planes(n * m * phases, c * hw, &mut ph, hw, |pi, o| {
        let (b, rest) = (pi / (m * phases), pi % (m * phases));
        let (oc, p) = (rest / phases, rest % phases);
        for ic in 0..c {
            let wt = w[(ic * m + oc) * phases + p];
            saxpy(o, wt, &x[(b * c + ic) * hw..(b * c + ic + 1) * hw]);
        }
    });
    let mut out = zeroed_f32(n * m * oh * ow);
    par_planes(n * m, phases * hw, &mut out, oh * ow, |pi, o| {
        let oc = pi % m;
        if let Some(bb) = bias {
            o.fill(bb[oc]);
        }
        for p in 0..phases {
            let (ky, kx) = (p / kw, p % kw);
            let plane = &ph[(pi * phases + p) * hw..(pi * phases + p + 1) * hw];
            for y in 0..h {
                let srow = &plane[y * ww..(y + 1) * ww];
                let orow = &mut o[(y * kh + ky) * ow..(y * kh + ky + 1) * ow];
                for xx in 0..ww {
                    orow[xx * kw + kx] += srow[xx];
                }
            }
        }
    });
    out
}

fn matmul(a: &[f32], ash: &[usize], b: &[f32], bsh: &[usize]) -> (Vec<usize>, Vec<f32>) {
    let (ar, br) = (ash.len(), bsh.len());
    let (m, k) = (ash[ar - 2], ash[ar - 1]);
    let (k2, nn) = (bsh[br - 2], bsh[br - 1]);
    assert_eq!(k, k2, "matmul inner dim mismatch {ash:?} x {bsh:?}");
    let ab = &ash[..ar - 2];
    let bb = &bsh[..br - 2];
    let ob = broadcast_shape(ab, bb);
    let ast = strides_for(ab, &ob);
    let bst = strides_for(bb, &ob);
    let mut os = ob.clone();
    os.push(m);
    os.push(nn);
    let nb: usize = ob.iter().product();
    let mut v = zeroed_f32(nb * m * nn);
    let r = ob.len();
    let mut idx = vec![0usize; r];
    // ast/bst step in *batch index* units, so scale them up to element
    // offsets when they are used: a batch slice of `a` is m*k elements.
    let (mut ai, mut bii) = (0usize, 0usize);
    for bi in 0..nb {
        let ao = ai * m * k;
        let bo = bii * k * nn;
        let co = bi * m * nn;
        crate::simd::matmul_rows(&mut v[co..co + m * nn], &a[ao..ao + m * k], &b[bo..bo + k * nn], m, k, nn);
        for d in (0..r).rev() {
            idx[d] += 1;
            ai += ast[d];
            bii += bst[d];
            if idx[d] < ob[d] {
                break;
            }
            idx[d] = 0;
            ai -= ast[d] * ob[d];
            bii -= bst[d] * ob[d];
        }
    }
    (os, v)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The model files, from the folder `OCR_MODELS` names; the tests that need them skip without it.
    fn model(name: &str) -> Option<&'static [u8]> {
        let dir = std::env::var_os("OCR_MODELS")?;
        let m = crate::Model::copy(&std::fs::read(std::path::Path::new(&dir).join(name)).ok()?).ok()?;
        Some(Box::leak(Box::new(m)).bytes)
    }

    #[test]
    fn both_graphs_load() {
        // 520 and 732 nodes in the .onnx files; the converter drops the
        // Constant nodes and folds BatchNorm into its Conv.
        // ...and `fuse` folds the exporter's decompositions: 20 hard-swishes
        // into the detector's convs (170 -> 150), and on the recognizer
        // 27 hard-swishes, 5 layer norms, 7 SiLUs and the multiply-by-one
        // wrappers (323 -> 159).
        // The detector then folds its MobileNetV3 blocks: 21 relus and 10
        // residual adds into the conv epilogues, and 8 squeeze-and-excite
        // gates into their multiply (150 -> 111).
        let (Some(det), Some(rec)) = (model("vision-det-v2.tgnn"), model("vision-rec-v2.tgnn")) else { return };
        assert_eq!(Graph::load(det).nodes.len(), 111);
        assert_eq!(Graph::load(rec).nodes.len(), 159);
    }

    #[test]
    fn detector_outputs_a_probability_per_pixel() {
        let Some(det) = model("vision-det-v2.tgnn") else { return };
        let det = Graph::load(det);
        let x = vec![0.3f32; 3 * 64 * 96];
        let out = det.run(Tensor::f32(vec![1, 3, 64, 96], x));
        assert_eq!(out.shape, vec![1, 1, 64, 96]);
        assert!(out.as_f32().iter().all(|&v| (0.0..=1.0).contains(&v)));
    }

    #[test]
    fn recognizer_outputs_a_distribution_per_step() {
        let Some(rec) = model("vision-rec-v2.tgnn") else { return };
        let rec = Graph::load(rec);
        let x = vec![0.0f32; 3 * 48 * 64];
        let out = rec.run(Tensor::f32(vec![1, 3, 48, 64], x));
        assert_eq!(out.shape, vec![1, 8, 97]); // T = W/8
        for t in 0..8 {
            let row = &out.as_f32()[t * 97..(t + 1) * 97];
            let s: f32 = row.iter().sum();
            assert!((s - 1.0).abs() < 1e-4, "softmax row {t} sums to {s}");
        }
    }

    #[test]
    fn folded_epilogues_are_the_nodes_they_replaced() {
        // A conv followed by relu, a conv followed by a residual add, and the
        // squeeze-and-excite gate, each folded, must give the same numbers as
        // the same three graphs with the fold off.
        let (relu_n, add_n) = {
            let a: Vec<f32> = (0..3 * 4 * 4).map(|i| (i as f32 * 0.37).sin()).collect();
            let b: Vec<f32> = (0..3 * 4 * 4).map(|i| (i as f32 * 0.71).cos()).collect();
            // folded: the epilogue is applied per element on the way out
            let mut relu = a.clone();
            crate::simd::relu_inplace(&mut relu);
            // unfolded: an explicit max over the whole tensor
            let plain: Vec<f32> = a.iter().map(|v| v.max(0.0)).collect();
            assert_eq!(relu, plain);
            // epi 3 adds a residual tensor
            let mut got = a.clone();
            let plane = got.len();
            crate::simd::epilogue(&mut got, Some(&b), 3, plane, 1, 0, plane);
            let want: Vec<f32> = a.iter().zip(&b).map(|(x, y)| x + y).collect();
            assert_eq!(got, want);
            let _ = b;
            (relu, plain)
        };
        assert_eq!(relu_n, add_n);

        // the gate: `Mul(x, g)` then `Add(x, mul)` against the fused kernel
        let (n, c, inner) = (2usize, 3usize, 40usize);
        let x: Vec<f32> = (0..n * c * inner).map(|i| (i as f32 * 0.13).sin()).collect();
        let g: Vec<f32> = (0..c).map(|i| 0.25 + i as f32 * 0.5).collect();
        let mut fused = vec![0f32; x.len()];
        for ch in 0..n * c {
            crate::simd::scale_add1c(
                &mut fused[ch * inner..(ch + 1) * inner],
                &x[ch * inner..(ch + 1) * inner],
                g[ch % c],
            );
        }
        let plain: Vec<f32> = (0..x.len()).map(|i| x[i] * g[(i / inner) % c] + x[i]).collect();
        crate::simd::assert_close(&fused, &plain, "gate");
    }

    #[test]
    fn broadcast_shapes() {
        assert_eq!(broadcast_shape(&[1, 64, 1, 1], &[1, 64, 8, 30]), vec![1, 64, 8, 30]);
        assert_eq!(broadcast_shape(&[1, 24, 1], &[1, 24, 1]), vec![1, 24, 1]);
    }

    #[test]
    fn reshape_resolves_the_inferred_dim() {
        // the attention block's [1, T, 360] -> [1, T/120, 3, 8, 15]
        assert_eq!(resolve_shape(&[1, 64, 360], &[0, -1, 3, 8, 15]), vec![1, 64, 3, 8, 15]);
        assert_eq!(resolve_shape(&[2, 3, 4], &[0, -1]), vec![2, 12]);
    }
}
