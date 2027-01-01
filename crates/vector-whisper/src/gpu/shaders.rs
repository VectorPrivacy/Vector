//! The compute shaders. Activations are `f32` rows; weights stay in their file's format, packed
//! into words the shader can address.

/// What every dispatch is told, as the shaders' `P`.
pub const COMMON: &str = r"
struct P { m: u32, n: u32, k: u32, a: u32, b: u32, c: u32, d: u32, e: u32, s: f32, f: u32, g: u32, h: u32 }
@group(0) @binding(0) var<uniform> p: P;
";

/// Matrix products and the token lookup, each written once over `quad(r, j)`: the four weights of
/// row `r` from column `4j`.
pub const WEIGHTED: &str = r"
@group(0) @binding(1) var<storage, read> w: array<u32>;
@group(0) @binding(2) var<storage, read> x4: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> ids: array<u32>;
@group(0) @binding(3) var<storage, read> add1: array<f32>;
@group(0) @binding(4) var<storage, read_write> out1: array<f32>;
@group(0) @binding(4) var<storage, read_write> out4: array<vec4<f32>>;

// out[(b + i) * n + r] = x[a + i] . w[r], plus a bias when c is set.
@compute @workgroup_size(64)
fn mul(@builtin(global_invocation_id) id: vec3<u32>) {
    let r = id.x;
    if (r >= p.n) { return; }
    let first = id.y * 4u;
    let quads = p.k / 4u;
    let last = p.m - 1u;
    let o = vec4<u32>(
        (p.a + min(first, last)) * quads,
        (p.a + min(first + 1u, last)) * quads,
        (p.a + min(first + 2u, last)) * quads,
        (p.a + min(first + 3u, last)) * quads,
    );
    var acc = vec4<f32>(0.0);
    for (var j = 0u; j < quads; j++) {
        let v = quad(r, j);
        acc += vec4<f32>(dot(v, x4[o.x + j]), dot(v, x4[o.y + j]), dot(v, x4[o.z + j]), dot(v, x4[o.w + j]));
    }
    if (p.c == 1u) { acc += vec4<f32>(add1[r]); }
    for (var i = 0u; i < 4u && first + i < p.m; i++) {
        out1[(p.b + first + i) * p.n + r] = acc[i];
    }
}

// out[t] = w[ids[2t]] + positions[ids[2t + 1]], `k` wide.
@compute @workgroup_size(64)
fn embed(@builtin(global_invocation_id) id: vec3<u32>) {
    let j = id.x;
    let t = id.y;
    let quads = p.k / 4u;
    if (j >= quads) { return; }
    let at = ids[2u * t + 1u] * p.k + 4u * j;
    out4[t * quads + j] = quad(ids[2u * t], j) + vec4<f32>(add1[at], add1[at + 1u], add1[at + 2u], add1[at + 3u]);
}
";

pub const F16: &str = r"
fn quad(r: u32, j: u32) -> vec4<f32> {
    let at = r * (p.k / 2u) + 2u * j;
    return vec4<f32>(unpack2x16float(w[at]), unpack2x16float(w[at + 1u]));
}
";

/// Blocks of 32: the scale's bits, then eight words of signed bytes.
pub const Q8: &str = r"
fn quad(r: u32, j: u32) -> vec4<f32> {
    let base = (r * (p.k / 32u) + j / 8u) * 9u;
    return vec4<f32>(unpack4xI8(w[base + 1u + (j & 7u)])) * bitcast<f32>(w[base]);
}
";

/// Blocks of 32: the scale's bits, each value's fifth bit, then four words of low nibbles. A word
/// holds four values in its bytes' low halves and the four 16 on in the high halves.
pub const Q5: &str = r"
fn quad(r: u32, j: u32) -> vec4<f32> {
    let base = (r * (p.k / 32u) + j / 8u) * 6u;
    let q = j & 7u;
    let nibble = (vec4<u32>(w[base + 2u + (q & 3u)]) >> (vec4<u32>(0u, 8u, 16u, 24u) + 4u * (q >> 2u))) & vec4<u32>(15u);
    let top = (vec4<u32>(w[base + 1u]) >> (vec4<u32>(0u, 1u, 2u, 3u) + 4u * (q & 3u) + 16u * (q >> 2u))) & vec4<u32>(1u);
    return (vec4<f32>(nibble | (top << vec4<u32>(4u))) - 16.0) * bitcast<f32>(w[base]);
}
";

/// Blocks of 32: the scale's bits, then four words of nibbles laid out as [`Q5`]'s.
pub const Q4: &str = r"
fn quad(r: u32, j: u32) -> vec4<f32> {
    let base = (r * (p.k / 32u) + j / 8u) * 5u;
    let q = j & 7u;
    let nibble = (vec4<u32>(w[base + 1u + (q & 3u)]) >> (vec4<u32>(0u, 8u, 16u, 24u) + 4u * (q >> 2u))) & vec4<u32>(15u);
    return (vec4<f32>(nibble) - 8.0) * bitcast<f32>(w[base]);
}
";

/// Everything that reads no weights.
pub const OPS: &str = r"
@group(0) @binding(1) var<storage, read> a1: array<f32>;
@group(0) @binding(1) var<storage, read> a4: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> b1: array<f32>;
@group(0) @binding(2) var<storage, read> b4: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> bh: array<u32>;
@group(0) @binding(3) var<storage, read> c1: array<f32>;
@group(0) @binding(3) var<storage, read> cu: array<u32>;
@group(0) @binding(4) var<storage, read_write> o1: array<f32>;
@group(0) @binding(4) var<storage, read_write> o4: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> ou: array<u32>;

// The activation whisper.cpp's CPU and GPU kernels both approximate.
@compute @workgroup_size(64)
fn gelu(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.y * 4096u * 64u + id.x;
    if (i >= p.m) { return; }
    let v = o1[i];
    let z = 0.7978845608 * v * (1.0 + 0.044715 * v * v);
    o1[i] = v / (1.0 + exp(-2.0 * z));
}

@compute @workgroup_size(64)
fn add(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.y * 4096u * 64u + id.x;
    if (i >= p.m) { return; }
    o1[i] = o1[i] + a1[i];
}

// Layer norm of `m` rows `n` wide: b is the gain, c the bias.
@compute @workgroup_size(1)
fn norm(@builtin(global_invocation_id) id: vec3<u32>) {
    let quads = p.n / 4u;
    let row = id.x * quads;
    var sum = vec4<f32>(0.0);
    for (var j = 0u; j < quads; j++) { sum += a4[row + j]; }
    let mean = (sum.x + sum.y + sum.z + sum.w) / f32(p.n);
    var squares = vec4<f32>(0.0);
    for (var j = 0u; j < quads; j++) {
        let v = a4[row + j] - mean;
        squares += v * v;
    }
    let scale = inverseSqrt((squares.x + squares.y + squares.z + squares.w) / f32(p.n) + 1e-5);
    for (var j = 0u; j < quads; j++) {
        let gain = vec4<f32>(b1[4u * j], b1[4u * j + 1u], b1[4u * j + 2u], b1[4u * j + 3u]);
        let bias = vec4<f32>(c1[4u * j], c1[4u * j + 1u], c1[4u * j + 2u], c1[4u * j + 3u]);
        o4[row + j] = (a4[row + j] - mean) * scale * gain + bias;
    }
}

fn half(v: f32) -> f32 {
    return unpack2x16float(pack2x16float(vec2<f32>(v, 0.0))).x;
}

// The second convolution's input columns, `[frame][channel][3]` from `[frame][channel]`: `m` of
// `n` channels, taken two frames apart from `b`.
@compute @workgroup_size(64)
fn columns(@builtin(global_invocation_id) id: vec3<u32>) {
    let c = id.x;
    let ti = id.y;
    if (c >= p.n) { return; }
    for (var k = 0u; k < 3u; k++) {
        let at = 2u * ti + k;
        var v = 0.0;
        if (at >= 1u && at - 1u < p.b) { v = half(a1[(at - 1u) * p.n + c]); }
        o1[(ti * p.n + c) * 3u + k] = v;
    }
}

// Rows of `n` from `b` on, rounded to half floats into rows from `a` on.
@compute @workgroup_size(64)
fn pack(@builtin(global_invocation_id) id: vec3<u32>) {
    let j = id.x;
    if (j >= p.n / 2u) { return; }
    let row = (p.b + id.y) * p.n + 2u * j;
    ou[(p.a + id.y) * (p.n / 2u) + j] = pack2x16float(vec2<f32>(a1[row], a1[row + 1u]));
}

// Attention scores into `o[head][query][key]`, keys `e` apart: queries are rows of `a` from `a` on,
// heads `b` wide, `c` of them, `k` keys.
@compute @workgroup_size(64)
fn scores_f32(@builtin(global_invocation_id) id: vec3<u32>) {
    let first = id.x * 4u;
    if (first >= p.k) { return; }
    let query = id.y;
    let head = id.z;
    let width = p.n / 4u;
    let at = (p.a + query) * width + head * (p.b / 4u);
    for (var i = 0u; i < 4u && first + i < p.k; i++) {
        let key = (first + i) * width + head * (p.b / 4u);
        var acc = vec4<f32>(0.0);
        for (var q = 0u; q < p.b / 4u; q++) { acc += a4[at + q] * b4[key + q]; }
        o1[(head * p.m + query) * p.e + first + i] = (acc.x + acc.y + acc.z + acc.w) * p.s;
    }
}

fn key_quad(key: u32, head: u32, q: u32) -> vec4<f32> {
    let at = key * (p.n / 2u) + head * (p.b / 2u) + 2u * q;
    return vec4<f32>(unpack2x16float(bh[at]), unpack2x16float(bh[at + 1u]));
}

fn score_f16(query: u32, head: u32, key: u32) -> f32 {
    let at = (p.a + query) * (p.n / 4u) + head * (p.b / 4u);
    var acc = vec4<f32>(0.0);
    for (var q = 0u; q < p.b / 4u; q++) { acc += a4[at + q] * key_quad(key, head, q); }
    return (acc.x + acc.y + acc.z + acc.w) * p.s;
}

@compute @workgroup_size(64)
fn scores_cross(@builtin(global_invocation_id) id: vec3<u32>) {
    let key = id.x;
    if (key >= p.k) { return; }
    o1[(id.z * p.m + id.y) * p.e + key] = score_f16(id.y, id.z, key);
}

// `c` holds each cache cell's position and sequences, then from `f` each query's position and
// sequence.
@compute @workgroup_size(64)
fn scores_cached(@builtin(global_invocation_id) id: vec3<u32>) {
    let key = id.x;
    if (key >= p.k) { return; }
    let query = p.f + 2u * (p.a + id.y);
    let seen = cu[2u * key] <= cu[query] && (cu[2u * key + 1u] & (1u << cu[query + 1u])) != 0u;
    var s = -1e30;
    if (seen) { s = score_f16(id.y, id.z, key); }
    o1[(id.z * p.m + id.y) * p.e + key] = s;
}

// Softmax over each row of `k` scores, rows `e` apart, in place.
@compute @workgroup_size(1)
fn softmax(@builtin(global_invocation_id) id: vec3<u32>) {
    let row = (id.y * p.m + id.x) * p.e;
    var top = o1[row];
    for (var i = 1u; i < p.k; i++) { top = max(top, o1[row + i]); }
    var sum = 0.0;
    for (var i = 0u; i < p.k; i++) {
        let v = exp(o1[row + i] - top);
        o1[row + i] = v;
        sum += v;
    }
    let scale = 1.0 / sum;
    for (var i = 0u; i < p.k; i++) { o1[row + i] *= scale; }
}

// Each query's weighted sum of values, into rows from `a` on: `a` holds the scores.
@compute @workgroup_size(16)
fn weigh_f32(@builtin(global_invocation_id) id: vec3<u32>) {
    let q = id.x;
    if (q >= p.b / 4u) { return; }
    let width = p.n / 4u;
    let value = id.z * (p.b / 4u) + q;
    let row = (id.z * p.m + id.y) * p.e;
    var acc = vec4<f32>(0.0);
    for (var i = 0u; i < p.k; i++) { acc += a1[row + i] * b4[i * width + value]; }
    o4[(p.a + id.y) * width + value] = acc;
}

@compute @workgroup_size(16)
fn weigh_f16(@builtin(global_invocation_id) id: vec3<u32>) {
    let q = id.x;
    if (q >= p.b / 4u) { return; }
    let row = (id.z * p.m + id.y) * p.e;
    var acc = vec4<f32>(0.0);
    for (var i = 0u; i < p.k; i++) { acc += a1[row + i] * key_quad(i, id.z, q); }
    o4[(p.a + id.y) * (p.n / 4u) + id.z * (p.b / 4u) + q] = acc;
}
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_module_is_valid() {
        let weighted = [F16, Q8, Q5, Q4].map(|quad| [COMMON, WEIGHTED, quad].concat());
        for source in weighted.into_iter().chain([[COMMON, OPS].concat()]) {
            let module = naga::front::wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
            let flags = naga::valid::ValidationFlags::all();
            let mut validator = naga::valid::Validator::new(flags, naga::valid::Capabilities::SHADER_FLOAT16_IN_FLOAT32);
            validator.validate(&module).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
        }
    }
}
