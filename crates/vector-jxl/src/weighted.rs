//! The self-correcting predictor (annex H.5), with the format's default parameters.

/// Predictions and errors carry this many fraction bits.
const FRACTION: u32 = 3;
const ROUND: i32 = (1 << FRACTION >> 1) - 1;
const WEIGHTS: [u32; 4] = [13, 12, 12, 12];

/// `(1 << 24) / (i + 1)`.
const DIVIDE: [u32; 64] = {
    let mut t = [0u32; 64];
    let mut i = 0;
    while i < 64 {
        t[i] = (1 << 24) / (i as u32 + 1);
        i += 1;
    }
    t
};

/// What stands around the sample being predicted.
#[derive(Clone, Copy)]
pub(crate) struct Around {
    pub w: i32,
    pub n: i32,
    pub ne: i32,
}

/// The predictor's memory of how wrong it has been, over two rows of one channel.
pub(crate) struct Weighted {
    width: usize,
    /// Each sub-predictor's error, summed forward into the next sample's neighbourhood.
    each: Vec<[u32; 4]>,
    total: Vec<i32>,
    sub: [i32; 4],
    last: i32,
}

impl Weighted {
    pub fn new(width: usize) -> Self {
        let slots = (width + 1) * 2;
        Self {
            width,
            each: vec![[0; 4]; slots],
            total: vec![0; slots],
            sub: [0; 4],
            last: 0,
        }
    }

    #[inline(always)]
    fn rows(&self, y: usize) -> (usize, usize) {
        if y & 1 != 0 {
            (0, self.width + 1)
        } else {
            (self.width + 1, 0)
        }
    }

    /// The prediction for `(x, y)` and the largest recent error, which contexts split on.
    #[inline(always)]
    pub fn predict(&mut self, x: usize, y: usize, at: Around) -> (i32, i32) {
        let (current, previous) = self.rows(y);
        let east = if x + 1 < self.width { x + 1 } else { x };
        let west = x.saturating_sub(1);
        let (a, b, c) = (
            self.each[previous + x],
            self.each[previous + east],
            self.each[previous + west],
        );
        let mut weight = [0u32; 4];
        for i in 0..4 {
            let error = a[i].wrapping_add(b[i]).wrapping_add(c[i]);
            let shift = (error + 1).ilog2().saturating_sub(5);
            weight[i] = 4 + ((WEIGHTS[i] * DIVIDE[(error >> shift) as usize & 63]) >> shift);
        }
        let te_w = self.total[current + x];
        let te_n = self.total[previous + 1 + x];
        let te_nw = self.total[previous + 1 + west];
        let te_ne = self.total[previous + 1 + east];
        let mut largest = te_w;
        for e in [te_n, te_nw, te_ne] {
            if e.abs() > largest.abs() {
                largest = e;
            }
        }
        let (n, w, ne) = (at.n << FRACTION, at.w << FRACTION, at.ne << FRACTION);
        let sum = te_n + te_w;
        self.sub = [
            w + ne - n,
            n - (((sum + te_ne) * 16) >> 5),
            w - (((sum + te_nw) * 10) >> 5),
            n - ((te_nw * 7 + te_n * 7 + te_ne * 7) >> 5),
        ];
        let all: u64 = weight.iter().map(|&w| u64::from(w)).sum();
        let down = all.ilog2() - 4;
        let weight = weight.map(|w| (w >> down) as i32);
        let weights: i32 = weight.iter().sum();
        let mut mix = (weights >> 1) - 1;
        for i in 0..4 {
            mix += weight[i] * self.sub[i];
        }
        let mut prediction =
            ((i64::from(mix) * i64::from(DIVIDE[(weights - 1) as usize & 63])) >> 24) as i32;
        if ((te_n ^ te_w) | (te_n ^ te_nw)) <= 0 {
            prediction = prediction.clamp(w.min(ne).min(n), w.max(ne).max(n));
        }
        self.last = prediction;
        ((prediction + ROUND) >> FRACTION, largest)
    }

    /// Learns the true value of the sample just predicted.
    #[inline(always)]
    pub fn update(&mut self, x: usize, y: usize, value: i32) {
        let (current, previous) = self.rows(y);
        let value = value << FRACTION;
        self.total[current + x + 1] = self.last - value;
        let error = self
            .sub
            .map(|p| (((p - value).abs() + ROUND) >> FRACTION) as u32);
        self.each[current + x] = error;
        let ahead = &mut self.each[previous + x + 1];
        for i in 0..4 {
            ahead[i] = ahead[i].wrapping_add(error[i]);
        }
    }
}
