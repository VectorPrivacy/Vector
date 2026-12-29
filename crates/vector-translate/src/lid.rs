//! Language identification: a reader and predictor for fastText's supervised models, sized for
//! `lid.176.ftz` (176 languages, product-quantised, 917 KB). Predictions match the C++ library's
//! `predict`, which `tests/lid_oracle.rs` checks against its output.

use std::collections::HashMap;

const MAGIC: i32 = 793_712_314;
const VERSION: i32 = 12;
const EOS: &str = "</s>";
const LABEL: &str = "__label__";
const KSUB: usize = 256;

#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

fn bad(what: &str) -> Error {
    Error(format!("language model: {what}"))
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let end = self.at.checked_add(n).filter(|e| *e <= self.b.len()).ok_or_else(|| bad("truncated"))?;
        let s = &self.b[self.at..end];
        self.at = end;
        Ok(s)
    }
    fn i32(&mut self) -> Result<i32, Error> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn i64(&mut self) -> Result<i64, Error> {
        Ok(i64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn f64(&mut self) -> Result<f64, Error> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn u8(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }
    fn count(&mut self, wide: bool, max: usize) -> Result<usize, Error> {
        let n = if wide { self.i64()? } else { self.i32()? as i64 };
        usize::try_from(n).ok().filter(|n| *n <= max).ok_or_else(|| bad("bad size"))
    }
    fn f32s(&mut self, n: usize) -> Result<Vec<f32>, Error> {
        let raw = self.take(n.checked_mul(4).ok_or_else(|| bad("bad size"))?)?;
        Ok(raw.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect())
    }
    fn cstr(&mut self) -> Result<&'a [u8], Error> {
        let rest = &self.b[self.at..];
        let n = memchr0(rest).ok_or_else(|| bad("truncated"))?;
        let s = &rest[..n];
        self.at += n + 1;
        Ok(s)
    }
}

fn memchr0(b: &[u8]) -> Option<usize> {
    b.iter().position(|&c| c == 0)
}

struct Pq {
    nsubq: usize,
    dsub: usize,
    lastdsub: usize,
    centroids: Vec<f32>,
}

impl Pq {
    fn read(r: &mut Reader) -> Result<Pq, Error> {
        let dim = r.count(false, 1 << 16)?;
        let nsubq = r.count(false, 1 << 16)?;
        let dsub = r.count(false, 1 << 16)?;
        let lastdsub = r.count(false, 1 << 16)?;
        if nsubq == 0 || dsub == 0 || (nsubq - 1) * dsub + lastdsub != dim {
            return Err(bad("bad quantiser"));
        }
        let centroids = r.f32s(dim * KSUB)?;
        Ok(Pq { nsubq, dsub, lastdsub, centroids })
    }

    fn centroid(&self, m: usize, i: u8) -> &[f32] {
        let i = i as usize;
        if m == self.nsubq - 1 {
            let at = m * KSUB * self.dsub + i * self.lastdsub;
            &self.centroids[at..at + self.lastdsub]
        } else {
            let at = (m * KSUB + i) * self.dsub;
            &self.centroids[at..at + self.dsub]
        }
    }

    fn add_code(&self, x: &mut [f32], code: &[u8], alpha: f32) {
        for m in 0..self.nsubq {
            let c = self.centroid(m, code[m]);
            for (j, v) in c.iter().enumerate() {
                x[m * self.dsub + j] += alpha * v;
            }
        }
    }
}

enum Matrix {
    Dense { cols: usize, data: Vec<f32> },
    Quant { pq: Pq, codes: Vec<u8>, norms: Option<(Pq, Vec<u8>)> },
}

impl Matrix {
    fn read(r: &mut Reader, quant: bool) -> Result<(Matrix, usize, usize), Error> {
        if !quant {
            let rows = r.count(true, 1 << 26)?;
            let cols = r.count(true, 1 << 12)?;
            let data = r.f32s(rows.checked_mul(cols).ok_or_else(|| bad("bad size"))?)?;
            return Ok((Matrix::Dense { cols, data }, rows, cols));
        }
        let qnorm = r.u8()? != 0;
        let rows = r.count(true, 1 << 26)?;
        let cols = r.count(true, 1 << 12)?;
        let codesize = r.count(false, 1 << 30)?;
        let codes = r.take(codesize)?.to_vec();
        let pq = Pq::read(r)?;
        if codes.len() != rows * pq.nsubq {
            return Err(bad("bad codes"));
        }
        let norms = if qnorm {
            let codes = r.take(rows)?.to_vec();
            Some((Pq::read(r)?, codes))
        } else {
            None
        };
        Ok((Matrix::Quant { pq, codes, norms }, rows, cols))
    }

    /// Whether a row is `dim` long, and its norm, if any, is there to read.
    fn fits(&self, dim: usize) -> bool {
        match self {
            Matrix::Dense { .. } => true,
            Matrix::Quant { pq, norms, .. } => {
                (pq.nsubq - 1) * pq.dsub + pq.lastdsub == dim && norms.as_ref().is_none_or(|(n, _)| n.nsubq == 1 && n.lastdsub == 1)
            }
        }
    }

    fn add_row(&self, x: &mut [f32], i: usize) {
        match self {
            Matrix::Dense { cols, data } => {
                for (a, b) in x.iter_mut().zip(&data[i * cols..(i + 1) * cols]) {
                    *a += b;
                }
            }
            Matrix::Quant { pq, codes, norms } => {
                let norm = norms.as_ref().map_or(1., |(npq, nc)| npq.centroid(0, nc[i])[0]);
                pq.add_code(x, &codes[i * pq.nsubq..(i + 1) * pq.nsubq], norm);
            }
        }
    }

    fn dot_row(&self, x: &[f32], i: usize, cols: usize) -> f32 {
        match self {
            Matrix::Dense { data, .. } => x.iter().zip(&data[i * cols..(i + 1) * cols]).map(|(a, b)| a * b).sum(),
            Matrix::Quant { .. } => {
                let mut row = vec![0.; cols];
                self.add_row(&mut row, i);
                x.iter().zip(&row).map(|(a, b)| a * b).sum()
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Loss {
    Hs,
    Softmax,
}

struct Node {
    left: i32,
    right: i32,
}

/// A loaded identifier. Immutable, so one can be shared between threads.
pub struct Identifier {
    dim: usize,
    minn: usize,
    maxn: usize,
    bucket: u32,
    nwords: i32,
    words: HashMap<Box<[u8]>, i32>,
    /// Subword rows of each in-vocabulary word, itself first.
    subwords: Vec<Box<[i32]>>,
    labels: Vec<String>,
    prune: Option<HashMap<i32, i32>>,
    input: Matrix,
    output: Matrix,
    loss: Loss,
    tree: Vec<Node>,
}

/// One guess: an ISO 639 code as the model names it, and its probability.
#[derive(Clone, Debug, PartialEq)]
pub struct Guess {
    pub lang: String,
    pub p: f32,
}

fn hash(s: &[u8]) -> u32 {
    let mut h: u32 = 2_166_136_261;
    for &b in s {
        h ^= b as i8 as i32 as u32;
        h = h.wrapping_mul(16_777_619);
    }
    h
}

impl Identifier {
    pub fn from_bytes(b: &[u8]) -> Result<Identifier, Error> {
        let mut r = Reader { b, at: 0 };
        if r.i32()? != MAGIC || r.i32()? != VERSION {
            return Err(bad("not a fastText model"));
        }
        let dim = r.count(false, 1 << 12)?;
        let _ws = r.i32()?;
        let _epoch = r.i32()?;
        let _min_count = r.i32()?;
        let _neg = r.i32()?;
        let word_ngrams = r.i32()?;
        let loss = match r.i32()? {
            1 => Loss::Hs,
            3 => Loss::Softmax,
            _ => return Err(bad("unsupported loss")),
        };
        if r.i32()? != 3 || word_ngrams > 1 {
            return Err(bad("not a supervised unigram model"));
        }
        let bucket = r.count(false, i32::MAX as usize)? as u32;
        let minn = r.count(false, 64)?;
        let maxn = r.count(false, 64)?;
        let _lr_update = r.i32()?;
        let _t = r.f64()?;

        // Each entry takes ten bytes or more, so no count can outrun the file.
        let size = r.count(false, b.len() / 10)?;
        let nwords = r.count(false, size)?;
        let nlabels = r.count(false, size)?;
        let _ntokens = r.i64()?;
        let prune_size = r.i64()?;
        let mut words = HashMap::with_capacity(nwords);
        let mut word_list = Vec::with_capacity(nwords);
        let mut labels = Vec::with_capacity(nlabels);
        let mut counts = Vec::with_capacity(nlabels);
        for i in 0..size {
            let w = r.cstr()?;
            let count = r.i64()?;
            let kind = r.u8()?;
            if kind == 0 {
                // Words come first, so an entry's place is also its input row.
                if i >= nwords {
                    return Err(bad("bad dictionary"));
                }
                words.insert(w.into(), i as i32);
                word_list.push(w);
            } else {
                let w = std::str::from_utf8(w).map_err(|_| bad("bad label"))?;
                labels.push(w.strip_prefix(LABEL).unwrap_or(w).to_string());
                counts.push(count);
            }
        }
        if word_list.len() != nwords || labels.len() != nlabels || !words.contains_key(EOS.as_bytes()) {
            return Err(bad("bad dictionary"));
        }
        let prune = if prune_size >= 0 {
            let n = usize::try_from(prune_size).ok().filter(|n| *n <= b.len() / 8).ok_or_else(|| bad("bad size"))?;
            let mut m = HashMap::with_capacity(n);
            for _ in 0..n {
                let (k, v) = (r.i32()?, r.i32()?);
                m.insert(k, v);
            }
            Some(m)
        } else {
            None
        };
        let quant_in = r.u8()? != 0;
        let (input, in_rows, in_cols) = Matrix::read(&mut r, quant_in)?;
        let quant_out = r.u8()? != 0;
        let (output, out_rows, out_cols) = Matrix::read(&mut r, quant_out)?;
        if in_cols != dim || out_cols != dim || !input.fits(dim) || !output.fits(dim) || r.at != b.len() {
            return Err(bad("bad matrices"));
        }
        let grams = in_rows.checked_sub(nwords).ok_or_else(|| bad("bad subword rows"))?;
        let reachable = match &prune {
            Some(p) => p.values().all(|&v| usize::try_from(v).is_ok_and(|v| v < grams)),
            None => bucket as usize <= grams,
        };
        if !reachable || (maxn > 0 && bucket == 0) {
            return Err(bad("bad subword rows"));
        }
        let mut id = Identifier {
            dim,
            minn,
            maxn,
            bucket,
            nwords: nwords as i32,
            words,
            subwords: Vec::new(),
            labels,
            prune,
            input,
            output,
            loss,
            tree: Vec::new(),
        };
        id.subwords = word_list
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let mut ids = vec![i as i32];
                if *w != EOS.as_bytes() {
                    id.char_ngrams(w, &mut ids);
                }
                ids.into_boxed_slice()
            })
            .collect();
        if id.subwords.iter().flatten().any(|&i| i as usize >= in_rows) {
            return Err(bad("bad subword rows"));
        }
        if out_rows != nlabels || nlabels == 0 {
            return Err(bad("bad output"));
        }
        if loss == Loss::Hs {
            // The tree marks its unbuilt nodes with a count no label may reach.
            if counts.iter().try_fold(0i64, |sum, &c| sum.checked_add(c).filter(|_| c >= 0)).is_none_or(|sum| sum >= 1_000_000_000_000_000) {
                return Err(bad("bad label counts"));
            }
            id.tree = tree(&counts);
        }
        Ok(id)
    }

    fn push_hash(&self, out: &mut Vec<i32>, h: i32) {
        match &self.prune {
            None => out.push(self.nwords + h),
            Some(p) => {
                if let Some(&to) = p.get(&h) {
                    out.push(self.nwords + to);
                }
            }
        }
    }

    fn char_ngrams(&self, word: &[u8], out: &mut Vec<i32>) {
        let mut w = Vec::with_capacity(word.len() + 2);
        w.push(b'<');
        w.extend_from_slice(word);
        w.push(b'>');
        let cont = |b: u8| b & 0xC0 == 0x80;
        let mut ngram = Vec::new();
        for i in 0..w.len() {
            if cont(w[i]) {
                continue;
            }
            ngram.clear();
            let mut j = i;
            let mut n = 1;
            while j < w.len() && n <= self.maxn {
                ngram.push(w[j]);
                j += 1;
                while j < w.len() && cont(w[j]) {
                    ngram.push(w[j]);
                    j += 1;
                }
                if n >= self.minn && !(n == 1 && (i == 0 || j == w.len())) {
                    self.push_hash(out, (hash(&ngram) % self.bucket) as i32);
                }
                n += 1;
            }
        }
    }

    fn rows(&self, text: &str) -> Vec<i32> {
        let mut rows = Vec::new();
        let tokens = text
            .split(|c: char| matches!(c, ' ' | '\n' | '\r' | '\t' | '\x0B' | '\x0C' | '\0'))
            .filter(|t| !t.is_empty())
            .chain([EOS]);
        for t in tokens {
            let t = t.as_bytes();
            match self.words.get(t) {
                Some(&wid) => rows.extend_from_slice(&self.subwords[wid as usize]),
                None if t.starts_with(LABEL.as_bytes()) => {}
                None => self.char_ngrams(t, &mut rows),
            }
        }
        rows
    }

    /// Input rows `text` maps to besides the end-of-sentence one: zero when no word or n-gram of
    /// it was kept by the model.
    pub fn evidence(&self, text: &str) -> usize {
        self.rows(text).len().saturating_sub(self.eos_rows())
    }

    /// The `k` likeliest languages for `text`, most likely first, as fastText's `predict(text, k)`.
    pub fn predict(&self, text: &str, k: usize) -> Vec<Guess> {
        self.best(text, k).into_iter().map(|(s, i)| Guess { lang: self.labels[i].clone(), p: s.exp() }).collect()
    }

    /// Every label's probability for `text`, in `labels()` order; all zero for nothing to read.
    pub fn probabilities(&self, text: &str) -> Vec<f32> {
        self.probabilities_and_evidence(text).0
    }

    /// [`probabilities`](Self::probabilities) and [`evidence`](Self::evidence) from one pass.
    pub fn probabilities_and_evidence(&self, text: &str) -> (Vec<f32>, usize) {
        let rows = self.rows(text);
        let mut out = vec![0f32; self.labels.len()];
        for (s, i) in self.best_of(&rows, self.labels.len()) {
            out[i] = s.exp();
        }
        (out, rows.len().saturating_sub(self.eos_rows()))
    }

    fn eos_rows(&self) -> usize {
        self.subwords[self.words[EOS.as_bytes()] as usize].len()
    }

    /// The `k` likeliest labels as (log probability, label index), likeliest first.
    fn best(&self, text: &str, k: usize) -> Vec<(f32, usize)> {
        self.best_of(&self.rows(text), k)
    }

    fn best_of(&self, rows: &[i32], k: usize) -> Vec<(f32, usize)> {
        if rows.is_empty() || k == 0 {
            return vec![];
        }
        let mut hidden = vec![0f32; self.dim];
        for &i in rows {
            self.input.add_row(&mut hidden, i as usize);
        }
        let inv = 1. / rows.len() as f32;
        hidden.iter_mut().for_each(|v| *v *= inv);
        let mut best: Vec<(f32, usize)> = match self.loss {
            Loss::Hs => {
                let mut heap = Vec::new();
                self.dfs(k, self.tree.len() - 1, 0., &hidden, &mut heap);
                heap
            }
            Loss::Softmax => {
                let logits: Vec<f32> = (0..self.labels.len()).map(|i| self.output.dot_row(&hidden, i, self.dim)).collect();
                let max = logits.iter().cloned().fold(f32::MIN, f32::max);
                let z: f32 = logits.iter().map(|l| (l - max).exp()).sum();
                logits.iter().enumerate().map(|(i, l)| (std_log((l - max).exp() / z), i)).collect()
            }
        };
        best.sort_by(|a, b| b.0.total_cmp(&a.0));
        best.truncate(k);
        best
    }

    fn dfs(&self, k: usize, node: usize, score: f32, hidden: &[f32], heap: &mut Vec<(f32, usize)>) {
        if score < std_log(0.) {
            return;
        }
        if heap.len() == k && heap.iter().all(|h| score < h.0) {
            return;
        }
        let n = &self.tree[node];
        if n.left < 0 && n.right < 0 {
            heap.push((score, node));
            if heap.len() > k {
                let (worst, _) = heap.iter().enumerate().min_by(|a, b| a.1.0.total_cmp(&b.1.0)).unwrap();
                heap.swap_remove(worst);
            }
            return;
        }
        let nl = self.labels.len();
        let f = self.output.dot_row(hidden, node - nl, self.dim);
        let f = 1. / (1. + (-f).exp());
        self.dfs(k, n.left as usize, score + std_log(1. - f), hidden, heap);
        self.dfs(k, n.right as usize, score + std_log(f), hidden, heap);
    }

    /// Every language the model knows.
    pub fn labels(&self) -> &[String] {
        &self.labels
    }
}

fn std_log(x: f32) -> f32 {
    (x + 1e-5).ln()
}

/// The Huffman tree fastText builds over label counts, which arrive sorted most frequent first.
fn tree(counts: &[i64]) -> Vec<Node> {
    let osz = counts.len();
    let mut nodes: Vec<(Node, i64)> = (0..2 * osz - 1).map(|_| (Node { left: -1, right: -1 }, 1_000_000_000_000_000)).collect();
    for (i, &c) in counts.iter().enumerate() {
        nodes[i].1 = c;
    }
    let mut leaf = osz as i64 - 1;
    let mut node = osz;
    for i in osz..2 * osz - 1 {
        let mut mini = [0usize; 2];
        for m in &mut mini {
            if leaf >= 0 && nodes[leaf as usize].1 < nodes[node].1 {
                *m = leaf as usize;
                leaf -= 1;
            } else {
                *m = node;
                node += 1;
            }
        }
        nodes[i].0 = Node { left: mini[0] as i32, right: mini[1] as i32 };
        nodes[i].1 = nodes[mini[0]].1 + nodes[mini[1]].1;
    }
    nodes.into_iter().map(|(n, _)| n).collect()
}

#[cfg(test)]
mod hostile {
    use super::*;

    struct Model {
        bucket: i32,
        maxn: i32,
        size: i32,
        prune: i64,
        word: &'static str,
        rows: i64,
    }

    impl Model {
        fn bytes(&self) -> Vec<u8> {
            let mut b = Vec::new();
            let mut int = |b: &mut Vec<u8>, v: i32| b.extend_from_slice(&v.to_le_bytes());
            // magic, version, dim, ws, epoch, minCount, neg, wordNgrams, softmax, supervised.
            for v in [MAGIC, VERSION, 2, 0, 0, 0, 0, 1, 3, 3, self.bucket, 1, self.maxn, 0] {
                int(&mut b, v);
            }
            b.extend_from_slice(&0f64.to_le_bytes());
            for v in [self.size, 1, 1] {
                int(&mut b, v);
            }
            b.extend_from_slice(&0i64.to_le_bytes());
            b.extend_from_slice(&self.prune.to_le_bytes());
            for (word, kind) in [(self.word, 0u8), ("__label__en", 1)] {
                b.extend_from_slice(word.as_bytes());
                b.push(0);
                b.extend_from_slice(&1i64.to_le_bytes());
                b.push(kind);
            }
            for rows in [self.rows, 1] {
                b.push(0);
                b.extend_from_slice(&rows.to_le_bytes());
                b.extend_from_slice(&2i64.to_le_bytes());
                b.resize(b.len() + rows as usize * 8, 0);
            }
            b
        }
    }

    const SOUND: Model = Model { bucket: 4, maxn: 3, size: 2, prune: -1, word: EOS, rows: 5 };

    #[test]
    fn a_damaged_model_is_refused_not_trusted() {
        let id = Identifier::from_bytes(&SOUND.bytes()).expect("a sound model");
        assert_eq!(id.predict("hello there", 1)[0].lang, "en");
        for damaged in [
            Model { bucket: 0, ..SOUND },
            Model { bucket: 5, ..SOUND },
            Model { size: 1 << 26, ..SOUND },
            Model { prune: 1 << 40, ..SOUND },
            Model { word: "no end mark", ..SOUND },
            Model { rows: 0, ..SOUND },
        ] {
            assert!(Identifier::from_bytes(&damaged.bytes()).is_err());
        }
    }
}
