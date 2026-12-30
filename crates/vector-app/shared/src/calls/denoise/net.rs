//! RNNoise's network: a dense layer, three GRUs and two outputs, with 8-bit weights.

use super::simd::mul_add;
use super::BANDS;

/// Widest layer.
const MAX: usize = 128;
const SCALE: f32 = 1.0 / 256.0;
pub const FEATURES: usize = 42;
static WEIGHTS: &[u8] = include_bytes!("weights.rnn");

#[derive(Clone, Copy)]
enum Act {
    Tanh,
    Sigmoid,
    Relu,
}

struct Layer {
    inputs: usize,
    neurons: usize,
    act: Act,
    /// Column by column: one run of `gates * neurons` for each input.
    weights: &'static [i8],
    /// The same for each neuron of state; empty in a dense layer.
    recurrent: &'static [i8],
    bias: &'static [i8],
}

/// Takes the next layer off the weight file: a three-byte header, then its arrays.
fn layer(bytes: &mut &'static [i8], gates: usize) -> Layer {
    let mut take = |n: usize| {
        let (head, tail) = bytes.split_at(n);
        *bytes = tail;
        head
    };
    let head = take(3);
    let (inputs, neurons) = (head[0] as usize, head[1] as usize);
    let act = match head[2] {
        0 => Act::Tanh,
        1 => Act::Sigmoid,
        _ => Act::Relu,
    };
    let weights = take(gates * inputs * neurons);
    let recurrent = take(if gates == 3 { 3 * neurons * neurons } else { 0 });
    let bias = take(gates * neurons);
    Layer { inputs, neurons, act, weights, recurrent, bias }
}

fn load(out: &mut [f32], bias: &[i8]) {
    for (o, b) in out.iter_mut().zip(bias) {
        *o = *b as f32;
    }
}

fn activate(act: Act, x: f32) -> f32 {
    match act {
        Act::Tanh => tansig(x),
        Act::Sigmoid => sigmoid(x),
        Act::Relu => x.max(0.0),
    }
}

impl Layer {
    fn dense(&self, out: &mut [f32], input: &[f32]) {
        let out = &mut out[..self.neurons];
        load(out, self.bias);
        mul_add(out, self.weights, self.neurons, 0, &input[..self.inputs]);
        for o in out.iter_mut() {
            *o = activate(self.act, *o * SCALE);
        }
    }

    fn gru(&self, state: &mut [f32], input: &[f32]) {
        let n = self.neurons;
        let (state, input) = (&mut state[..n], &input[..self.inputs]);
        let (mut z, mut r, mut h) = ([0.0; MAX], [0.0; MAX], [0.0; MAX]);
        let gate = |out: &mut [f32], k: usize, memory: &[f32]| {
            load(out, &self.bias[k * n..]);
            mul_add(out, self.weights, 3 * n, k * n, input);
            mul_add(out, self.recurrent, 3 * n, k * n, memory);
        };
        gate(&mut z[..n], 0, state);
        for z in &mut z[..n] {
            *z = sigmoid(SCALE * *z);
        }
        gate(&mut r[..n], 1, state);
        for (r, s) in r[..n].iter_mut().zip(state.iter()) {
            *r = s * sigmoid(SCALE * *r);
        }
        gate(&mut h[..n], 2, &r[..n]);
        for ((s, z), h) in state.iter_mut().zip(&z).zip(&h) {
            *s = z * *s + (1.0 - z) * activate(self.act, SCALE * h);
        }
    }
}

pub struct Net {
    input: Layer,
    vad: Layer,
    noise: Layer,
    denoise: Layer,
    gains: Layer,
    voice: Layer,
    vad_state: [f32; MAX],
    noise_state: [f32; MAX],
    denoise_state: [f32; MAX],
}

impl Net {
    pub fn new() -> Self {
        // SAFETY: the same bytes, read as signed.
        let mut bytes: &'static [i8] = unsafe { std::slice::from_raw_parts(WEIGHTS.as_ptr() as *const i8, WEIGHTS.len()) };
        Net {
            input: layer(&mut bytes, 1),
            vad: layer(&mut bytes, 3),
            noise: layer(&mut bytes, 3),
            denoise: layer(&mut bytes, 3),
            gains: layer(&mut bytes, 1),
            voice: layer(&mut bytes, 1),
            vad_state: [0.0; MAX],
            noise_state: [0.0; MAX],
            denoise_state: [0.0; MAX],
        }
    }

    /// Scores a frame for speech and, when `gains` is wanted, for how much of each band
    /// to keep. The two layers only the gains need are skipped otherwise.
    pub fn run(&mut self, features: &[f32; FEATURES], gains: Option<&mut [f32; BANDS]>) -> f32 {
        let mut dense = [0.0; MAX];
        let mut voice = [0.0; 1];
        self.input.dense(&mut dense, features);
        self.vad.gru(&mut self.vad_state, &dense);
        self.voice.dense(&mut voice, &self.vad_state);
        if let Some(gains) = gains {
            let joined = |out: &mut [f32], parts: [&[f32]; 3]| {
                let mut at = 0;
                for p in parts {
                    out[at..at + p.len()].copy_from_slice(p);
                    at += p.len();
                }
            };
            let mut buf = [0.0; MAX * 3];
            joined(&mut buf, [&dense[..self.input.neurons], &self.vad_state[..self.vad.neurons], features]);
            self.noise.gru(&mut self.noise_state, &buf);
            joined(&mut buf, [&self.vad_state[..self.vad.neurons], &self.noise_state[..self.noise.neurons], features]);
            self.denoise.gru(&mut self.denoise_state, &buf);
            self.gains.dense(gains, &self.denoise_state);
        }
        voice[0]
    }
}

/// tanh from a table in steps of 0.04, with a second-order correction between them.
fn tansig(x: f32) -> f32 {
    // Reversed tests, so a NaN saturates.
    if !(x < 8.0) {
        return 1.0;
    }
    if !(x > -8.0) {
        return -1.0;
    }
    let (mut x, sign) = if x < 0.0 { (-x, -1.0) } else { (x, 1.0) };
    let i = (0.5 + 25.0 * x).floor();
    x -= 0.04 * i;
    let y = TANSIG[i as usize];
    let dy = 1.0 - y * y;
    sign * (y + x * dy * (1.0 - y * x))
}

fn sigmoid(x: f32) -> f32 {
    0.5 + 0.5 * tansig(0.5 * x)
}

const TANSIG: [f32; 201] = [
    0.000000, 0.039979, 0.079830, 0.119427, 0.158649, 0.197375, 0.235496, 0.272905, 0.309507,
    0.345214, 0.379949, 0.413644, 0.446244, 0.477700, 0.507977, 0.537050, 0.564900, 0.591519,
    0.616909, 0.641077, 0.664037, 0.685809, 0.706419, 0.725897, 0.744277, 0.761594, 0.777888,
    0.793199, 0.807569, 0.821040, 0.833655, 0.845456, 0.856485, 0.866784, 0.876393, 0.885352,
    0.893698, 0.901468, 0.908698, 0.915420, 0.921669, 0.927473, 0.932862, 0.937863, 0.942503,
    0.946806, 0.950795, 0.954492, 0.957917, 0.961090, 0.964028, 0.966747, 0.969265, 0.971594,
    0.973749, 0.975743, 0.977587, 0.979293, 0.980869, 0.982327, 0.983675, 0.984921, 0.986072,
    0.987136, 0.988119, 0.989027, 0.989867, 0.990642, 0.991359, 0.992020, 0.992631, 0.993196,
    0.993718, 0.994199, 0.994644, 0.995055, 0.995434, 0.995784, 0.996108, 0.996407, 0.996682,
    0.996937, 0.997172, 0.997389, 0.997590, 0.997775, 0.997946, 0.998104, 0.998249, 0.998384,
    0.998508, 0.998623, 0.998728, 0.998826, 0.998916, 0.999000, 0.999076, 0.999147, 0.999213,
    0.999273, 0.999329, 0.999381, 0.999428, 0.999472, 0.999513, 0.999550, 0.999585, 0.999617,
    0.999646, 0.999673, 0.999699, 0.999722, 0.999743, 0.999763, 0.999781, 0.999798, 0.999813,
    0.999828, 0.999841, 0.999853, 0.999865, 0.999875, 0.999885, 0.999893, 0.999902, 0.999909,
    0.999916, 0.999923, 0.999929, 0.999934, 0.999939, 0.999944, 0.999948, 0.999952, 0.999956,
    0.999959, 0.999962, 0.999965, 0.999968, 0.999970, 0.999973, 0.999975, 0.999977, 0.999978,
    0.999980, 0.999982, 0.999983, 0.999984, 0.999986, 0.999987, 0.999988, 0.999989, 0.999990,
    0.999990, 0.999991, 0.999992, 0.999992, 0.999993, 0.999994, 0.999994, 0.999994, 0.999995,
    0.999995, 0.999996, 0.999996, 0.999996, 0.999997, 0.999997, 0.999997, 0.999997, 0.999997,
    0.999998, 0.999998, 0.999998, 0.999998, 0.999998, 0.999998, 0.999999, 0.999999, 0.999999,
    0.999999, 0.999999, 0.999999, 0.999999, 0.999999, 0.999999, 0.999999, 0.999999, 0.999999,
    0.999999, 1.000000, 1.000000, 1.000000, 1.000000, 1.000000, 1.000000, 1.000000, 1.000000,
    1.000000, 1.000000, 1.000000,
];
