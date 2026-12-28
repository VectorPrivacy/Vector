//! A palette for indexed pictures: variance splits, then k-means, without dithering. Colours are
//! compared gamma-bent and weighted toward green, which is nearer to how they are seen.

const GAMMA: f32 = 1.145;
const SCALE: [f32; 4] = [1.0, 1.2, 0.8, 0.75];
/// A palette entry per lane slot, padded to the widest vector.
const WIDE: usize = 256;
/// Above this many colours, near ones are pooled before the palette is built.
const POOL: usize = 1 << 16;
const KMEANS: usize = 4;
const BINS: usize = 512;

/// Distinct colours in first-seen order, with how often each occurs.
#[derive(Default)]
pub(crate) struct Colors {
    slots: Vec<u32>,
    keys: Vec<[u8; 4]>,
    counts: Vec<u32>,
}

impl Colors {
    /// Every pixel of every frame; all fully clear ones count as one colour.
    pub(crate) fn count<'a>(frames: impl Iterator<Item = &'a image::RgbaImage>) -> Self {
        let mut all = Colors::default();
        for frame in frames {
            let mut run = ([0; 4], 0);
            for &p in frame.as_raw().as_chunks::<4>().0 {
                let c = clear_as_one(p);
                if c != run.0 {
                    all.add(run.0, run.1);
                    run = (c, 0);
                }
                run.1 += 1;
            }
            all.add(run.0, run.1);
        }
        all
    }

    pub(crate) fn keys(&self) -> &[[u8; 4]] {
        &self.keys
    }

    fn slot(&self, c: [u8; 4]) -> usize {
        let mask = self.slots.len() - 1;
        let mut at = (u32::from_le_bytes(c).wrapping_mul(0x9E37_79B1) >> (32 - self.slots.len().trailing_zeros())) as usize;
        while self.slots[at] != 0 && self.keys[self.slots[at] as usize - 1] != c {
            at = (at + 1) & mask;
        }
        at
    }

    fn add(&mut self, c: [u8; 4], n: u32) -> usize {
        if n == 0 {
            return 0;
        }
        if self.keys.len() * 2 >= self.slots.len() {
            self.slots = vec![0; (self.slots.len() * 2).max(1024)];
            for i in 0..self.keys.len() {
                let at = self.slot(self.keys[i]);
                self.slots[at] = i as u32 + 1;
            }
        }
        let at = self.slot(c);
        if self.slots[at] == 0 {
            self.keys.push(c);
            self.counts.push(0);
            self.slots[at] = self.keys.len() as u32;
        }
        let i = self.slots[at] as usize - 1;
        self.counts[i] = self.counts[i].saturating_add(n);
        i
    }

    /// Which entry of [`Colors::keys`] a counted pixel is.
    pub(crate) fn index_of(&self, pixel: [u8; 4]) -> usize {
        self.slots[self.slot(clear_as_one(pixel))] as usize - 1
    }
}

fn clear_as_one(p: [u8; 4]) -> [u8; 4] {
    if p[3] == 0 {
        [0; 4]
    } else {
        p
    }
}

type Point = [f32; 4];

struct Space([f32; 256]);

impl Space {
    fn new() -> Self {
        Space(std::array::from_fn(|v| (v as f32 / 255.0).powf(GAMMA)))
    }

    /// Colour fades with alpha, so a faint pixel's hue counts for little.
    fn point(&self, c: [u8; 4]) -> Point {
        let a = self.0[c[3] as usize] * SCALE[3];
        let f = a * 0.99 + 0.01;
        [self.0[c[0] as usize] * SCALE[0] * f, self.0[c[1] as usize] * SCALE[1] * f, self.0[c[2] as usize] * SCALE[2] * f, a]
    }

    fn color(&self, p: Point) -> [u8; 4] {
        let f = p[3] * 0.99 + 0.01;
        let byte = |v: f32| (v.max(0.0).powf(1.0 / GAMMA) * 255.0).round().min(255.0) as u8;
        [byte(p[0] / (SCALE[0] * f)), byte(p[1] / (SCALE[1] * f)), byte(p[2] / (SCALE[2] * f)), byte(p[3] / SCALE[3])]
    }
}

#[derive(Clone, Copy)]
struct Sample {
    at: Point,
    weight: f32,
}

/// A box of samples and the best way to cut it in two.
struct Node {
    start: usize,
    end: usize,
    mean: Point,
    /// How much squared error the cut removes; zero when there is none to make.
    gain: f64,
    axis: Point,
    low: f32,
    step: f32,
    cut: usize,
}

fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

impl Node {
    fn bin(&self, p: Point) -> usize {
        (((dot(p, self.axis) - self.low) * self.step) as usize).min(BINS - 1)
    }

    fn new(samples: &[Sample], start: usize, end: usize) -> Self {
        let own = &samples[start..end];
        let mut total = 0f64;
        let mut sum = [0f64; 4];
        for s in own {
            total += s.weight as f64;
            for k in 0..4 {
                sum[k] += (s.at[k] * s.weight) as f64;
            }
        }
        let mean: [f64; 4] = std::array::from_fn(|k| sum[k] / total);
        let mut node = Node { start, end, mean: std::array::from_fn(|k| mean[k] as f32), gain: 0.0, axis: [0.0; 4], low: 0.0, step: 0.0, cut: 0 };
        if own.len() < 2 {
            return node;
        }
        // The principal axis of the box, by power iteration on its covariance.
        let mut cov = [[0f32; 4]; 4];
        for s in own {
            let d: Point = std::array::from_fn(|k| s.at[k] - node.mean[k]);
            for (row, &x) in cov.iter_mut().zip(&d) {
                for (v, &y) in row.iter_mut().zip(&d) {
                    *v += x * y * s.weight;
                }
            }
        }
        let widest = (0..4).max_by(|&a, &b| cov[a][a].total_cmp(&cov[b][b])).unwrap_or(0);
        let mut axis = cov[widest];
        for _ in 0..8 {
            let next: Point = std::array::from_fn(|k| dot(cov[k], axis));
            let len = dot(next, next).sqrt();
            if len <= f32::MIN_POSITIVE {
                break;
            }
            axis = std::array::from_fn(|k| next[k] / len);
        }
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for s in own {
            let at = dot(s.at, axis);
            low = low.min(at);
            high = high.max(at);
        }
        if high <= low {
            return node;
        }
        node.axis = axis;
        node.low = low;
        node.step = BINS as f32 / (high - low);
        let mut bins = vec![(0f64, [0f64; 4]); BINS];
        for s in own {
            let bin = &mut bins[node.bin(s.at)];
            bin.0 += s.weight as f64;
            for k in 0..4 {
                bin.1[k] += (s.at[k] * s.weight) as f64;
            }
        }
        // Error removed by a cut: each side's |sum|^2 / weight, less the whole's.
        let square = |v: [f64; 4]| v.iter().map(|x| x * x).sum::<f64>();
        let whole = square(sum) / total;
        let (mut left, mut at) = (0f64, [0f64; 4]);
        for (i, bin) in bins.iter().enumerate().take(BINS - 1) {
            left += bin.0;
            for k in 0..4 {
                at[k] += bin.1[k];
            }
            if left <= 0.0 || total - left <= 0.0 {
                continue;
            }
            let rest: [f64; 4] = std::array::from_fn(|k| sum[k] - at[k]);
            let gain = square(at) / left + square(rest) / (total - left) - whole;
            if gain > node.gain {
                node.gain = gain;
                node.cut = i;
            }
        }
        node
    }
}

fn split(samples: &mut [Sample], max: usize) -> Vec<Point> {
    let mut nodes = vec![Node::new(samples, 0, samples.len())];
    while nodes.len() < max {
        let Some(best) = (0..nodes.len()).filter(|&i| nodes[i].gain > 0.0).max_by(|&a, &b| nodes[a].gain.total_cmp(&nodes[b].gain)) else { break };
        let node = nodes.swap_remove(best);
        let mut mid = node.start;
        for i in node.start..node.end {
            if node.bin(samples[i].at) <= node.cut {
                samples.swap(i, mid);
                mid += 1;
            }
        }
        nodes.push(Node::new(samples, node.start, mid));
        nodes.push(Node::new(samples, mid, node.end));
    }
    nodes.iter().map(|n| n.mean).collect()
}

/// The centres as one row per channel, which is the shape the vector units read.
struct Centres([[f32; WIDE]; 4]);

impl Centres {
    fn new(points: &[Point]) -> Self {
        let mut rows = [[f32::INFINITY; WIDE]; 4];
        for (i, p) in points.iter().enumerate() {
            for k in 0..4 {
                rows[k][i] = p[k];
            }
        }
        Centres(rows)
    }

    /// The first of the nearest centres.
    #[inline(always)]
    fn nearest(&self, p: Point) -> usize {
        const LANES: usize = 16;
        let mut far = [0f32; WIDE];
        for (i, far) in far.iter_mut().enumerate() {
            let d: Point = std::array::from_fn(|k| self.0[k][i] - p[k]);
            *far = dot(d, d);
        }
        let mut low = [f32::INFINITY; LANES];
        for chunk in far.as_chunks::<LANES>().0 {
            for (low, &d) in low.iter_mut().zip(chunk) {
                *low = if d < *low { d } else { *low };
            }
        }
        let min = low.into_iter().fold(f32::INFINITY, f32::min);
        let chunk = far.as_chunks::<LANES>().0.iter().position(|c| c.iter().fold(false, |hit, &d| hit | (d == min))).unwrap_or(0);
        chunk * LANES + far[chunk * LANES..].iter().position(|&d| d == min).unwrap_or(0)
    }
}

#[inline(always)]
fn assign_any(centres: &Centres, points: impl Iterator<Item = Point>, mut each: impl FnMut(usize, usize)) {
    for (i, p) in points.enumerate() {
        each(i, centres.nearest(p));
    }
}

/// The same loop compiled for wider vectors, where the processor has them.
fn assign(centres: &Centres, points: impl Iterator<Item = Point>, each: impl FnMut(usize, usize)) {
    #[cfg(target_arch = "x86_64")]
    {
        #[target_feature(enable = "avx512f,avx512vl")]
        unsafe fn avx512(c: &Centres, p: impl Iterator<Item = Point>, e: impl FnMut(usize, usize)) {
            assign_any(c, p, e)
        }
        #[target_feature(enable = "avx2,fma")]
        unsafe fn avx2(c: &Centres, p: impl Iterator<Item = Point>, e: impl FnMut(usize, usize)) {
            assign_any(c, p, e)
        }
        if is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("avx512vl") {
            // SAFETY: the features were just detected.
            return unsafe { avx512(centres, points, each) };
        }
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            // SAFETY: as above.
            return unsafe { avx2(centres, points, each) };
        }
    }
    assign_any(centres, points, each)
}

/// One sample per colour, or per cell of near colours when there are very many.
fn samples(space: &Space, colors: &Colors) -> Vec<Sample> {
    let shown = || colors.keys.iter().zip(&colors.counts).filter(|(c, _)| c[3] != 0);
    if colors.keys.len() <= POOL {
        return shown().map(|(&c, &n)| Sample { at: space.point(c), weight: n as f32 }).collect();
    }
    let mut cells = Colors::default();
    let mut sums: Vec<([f64; 4], f64)> = Vec::new();
    for (&c, &n) in shown() {
        let at = space.point(c);
        let i = cells.add(c.map(|v| v & 0xFC), 1);
        if i == sums.len() {
            sums.push(([0.0; 4], 0.0));
        }
        for k in 0..4 {
            sums[i].0[k] += at[k] as f64 * n as f64;
        }
        sums[i].1 += n as f64;
    }
    sums.iter().map(|(sum, n)| Sample { at: std::array::from_fn(|k| (sum[k] / n) as f32), weight: *n as f32 }).collect()
}

/// Up to `max` colours (at most 256) for what was counted, clear left out, and the nearest of
/// them to each of [`Colors::keys`].
pub(crate) fn palette(colors: &Colors, max: usize) -> (Vec<[u8; 4]>, Vec<u8>) {
    let space = Space::new();
    let mut samples = samples(&space, colors);
    if samples.is_empty() {
        return (Vec::new(), vec![0; colors.keys.len()]);
    }
    let mut centres = split(&mut samples, max.min(WIDE));
    for _ in 0..KMEANS {
        let mut sums = vec![([0f64; 4], 0f64); centres.len()];
        assign(&Centres::new(&centres), samples.iter().map(|s| s.at), |i, to| {
            let s = samples[i];
            for k in 0..4 {
                sums[to].0[k] += (s.at[k] * s.weight) as f64;
            }
            sums[to].1 += s.weight as f64;
        });
        // A centre that won nothing stays where it was.
        for (c, (sum, n)) in centres.iter_mut().zip(sums) {
            if n > 0.0 {
                *c = std::array::from_fn(|k| (sum[k] / n) as f32);
            }
        }
    }
    let mut out: Vec<[u8; 4]> = Vec::with_capacity(centres.len());
    for c in centres {
        let color = space.color(c);
        if color[3] != 0 && !out.contains(&color) {
            out.push(color);
        }
    }
    // Matched against the bytes that will be stored, not the centres they were rounded from.
    let stored: Vec<Point> = out.iter().map(|&c| space.point(c)).collect();
    let mut nearest = vec![0; colors.keys.len()];
    assign(&Centres::new(&stored), colors.keys.iter().map(|&c| space.point(c)), |i, to| nearest[i] = to as u8);
    (out, nearest)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Smooth shading with grain: far more colours than a palette holds.
    fn picture(w: u32, h: u32, seed: u32) -> image::RgbaImage {
        let mut n = seed;
        image::RgbaImage::from_fn(w, h, |x, y| {
            n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let grain = (n >> 28) as u8;
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let wave = ((u * 9.0).sin() * (v * 7.0).cos() * 0.5 + 0.5) * 255.0;
            image::Rgba([(u * 240.0) as u8 + grain, (v * 240.0) as u8 + grain, (wave * 0.9) as u8 + grain, 255])
        })
    }

    fn error(img: &image::RgbaImage, palette: &[[u8; 4]], index: impl Fn(usize, [u8; 4]) -> usize) -> f64 {
        let sum: f64 = img
            .pixels()
            .enumerate()
            .map(|(i, p)| {
                let q = palette[index(i, p.0)];
                (0..3).map(|k| (p.0[k] as f64 - q[k] as f64).powi(2)).sum::<f64>()
            })
            .sum();
        sum / (img.width() * img.height() * 3) as f64
    }

    fn exoquant(img: &image::RgbaImage) -> f64 {
        use ::exoquant::{ditherer, optimizer::KMeans, Color, Histogram, Remapper, SimpleColorSpace};
        let pixels: Vec<Color> = img.pixels().map(|p| Color::new(p[0], p[1], p[2], p[3])).collect();
        let space = SimpleColorSpace::default();
        let hist: Histogram = pixels.iter().cloned().collect();
        let palette = ::exoquant::generate_palette(&hist, &space, &KMeans, 256);
        let ix = Remapper::new(&palette, &space, &ditherer::None).remap(&pixels, img.width() as usize);
        let palette: Vec<[u8; 4]> = palette.iter().map(|c| [c.r, c.g, c.b, c.a]).collect();
        error(img, &palette, |i, _| ix[i] as usize)
    }

    fn ours(img: &image::RgbaImage) -> f64 {
        let colors = Colors::count(std::iter::once(img));
        let (palette, nearest) = palette(&colors, 256);
        assert!(palette.len() <= 256);
        error(img, &palette, |_, p| nearest[colors.index_of(p)] as usize)
    }

    #[test]
    fn no_worse_than_exoquant() {
        for (w, h, seed) in [(160, 120, 1), (480, 360, 2)] {
            let img = picture(w, h, seed);
            let (theirs, mine) = (exoquant(&img), ours(&img));
            assert!(mine <= theirs * 1.02, "{w}x{h}: {mine:.2} against {theirs:.2}");
        }
    }

    /// Every colour goes to its nearest entry, whichever vector width ran.
    #[test]
    fn matching_is_exact() {
        let img = picture(120, 90, 3);
        let colors = Colors::count(std::iter::once(&img));
        let (palette, nearest) = palette(&colors, 37);
        assert_eq!(palette.len(), 37);
        let space = Space::new();
        for (&c, &to) in colors.keys().iter().zip(&nearest) {
            let far = |q: [u8; 4]| {
                let (a, b) = (space.point(c), space.point(q));
                let d: Point = std::array::from_fn(|k| a[k] - b[k]);
                dot(d, d)
            };
            let best = palette.iter().map(|&q| far(q)).fold(f32::MAX, f32::min);
            assert!(far(palette[to as usize]) <= best * 1.000_01 + 1e-9);
        }
    }

    #[test]
    fn counts_clear_as_one_colour_and_survives_nothing_to_show() {
        let img = image::RgbaImage::from_fn(40, 40, |x, y| image::Rgba([x as u8, y as u8, 3, 0]));
        let colors = Colors::count(std::iter::once(&img));
        assert_eq!(colors.keys(), [[0; 4]]);
        assert_eq!(palette(&colors, 255), (Vec::new(), vec![0]));
    }
}
