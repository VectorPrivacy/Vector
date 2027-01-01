//! The compute shaders. Activations are `f32` rows; weights stay in their file's format, packed
//! into words the shader can address.

/// What every dispatch is told, as the shaders' `P`.
pub const COMMON: &str = r"
struct P { m: u32, n: u32, k: u32, a: u32, b: u32, c: u32, d: u32, e: u32, s: f32, f: u32, g: u32, h: u32 }
@group(0) @binding(0) var<uniform> p: P;
";

/// What the weighted shaders bind.
pub const BINDINGS: &str = r"
@group(0) @binding(1) var<storage, read> w: array<u32>;
@group(0) @binding(2) var<storage, read> x4: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> ids: array<u32>;
@group(0) @binding(3) var<storage, read> add1: array<f32>;
@group(0) @binding(4) var<storage, read_write> out1: array<f32>;
@group(0) @binding(4) var<storage, read_write> out4: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> ou: array<u32>;

";

/// Matrix products and the token lookup, each written once over `quad(r, j)`: the four weights of
/// row `r` from column `4j`.
pub const WEIGHTED: &str = r"
var<workgroup> part: array<f32, 32>;

// A few rows of `x`, a workgroup to each output so a token's products run wide: adds the bias
// when `c & 1`, adds to `out` when `c & 2`, through GELU when `d`.
@compute @workgroup_size(32)
fn matvec(@builtin(workgroup_id) id: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let r = id.x;
    let quads = p.k / 4u;
    let row = (p.a + id.y) * quads;
    var acc = 0.0;
    for (var j = t; j < quads; j += 32u) { acc += dot(quad(r, j), x4[row + j]); }
    part[t] = acc;
    workgroupBarrier();
    if (t != 0u) { return; }
    var v = 0.0;
    for (var i = 0u; i < 32u; i++) { v += part[i]; }
    if ((p.c & 1u) != 0u) { v += add1[r]; }
    if (p.d != 0u) {
        let z = 0.7978845608 * v * (1.0 + 0.044715 * v * v);
        v = v / (1.0 + exp(-2.0 * z));
    }
    let to = (p.b + id.y) * p.n + r;
    if ((p.c & 2u) != 0u) { v += out1[to]; }
    out1[to] = v;
}

// The weights as half floats, rows of `k`, for the matrix units to read.
@compute @workgroup_size(64)
fn unpacked(@builtin(global_invocation_id) id: vec3<u32>) {
    let j = id.x;
    if (j >= p.k / 4u || id.y >= p.n) { return; }
    let v = quad(id.y, j);
    let at = id.y * (p.k / 2u) + 2u * j;
    ou[at] = pack2x16float(v.xy);
    ou[at + 1u] = pack2x16float(v.zw);
}

// One row of `x` against more rows of weights than the card has threads: a thread to each.
@compute @workgroup_size(64)
fn long(@builtin(global_invocation_id) id: vec3<u32>) {
    let r = id.x;
    if (r >= p.n) { return; }
    let quads = p.k / 4u;
    let row = (p.a + id.y) * quads;
    var acc = 0.0;
    for (var j = 0u; j < quads; j++) { acc += dot(quad(r, j), x4[row + j]); }
    out1[(p.b + id.y) * p.n + r] = acc;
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

/// Rows of `x` and of the weights one workgroup of [`product`] multiplies, and of each one thread.
pub const BLOCK_M: usize = 64;
pub const BLOCK_N: usize = 128;
const EACH_M: usize = 8;
const EACH_N: usize = 8;
const BQ: usize = 4;
const STR: usize = BQ + 1;

/// `mul`: `out[(b + i) * n + r] = x[a + i] . w[r]`, plus a bias when `c & 1`, added to what `out`
/// holds when `c & 2`, through GELU when `d`. The weights are decoded into shared memory, once
/// for all a tile's rows of `x`. `half` multiplies in half floats, adding in full ones: a card
/// with them runs it a quarter faster.
pub fn product(half: bool) -> String {
    let (t, zero) = if half { ("f16", "0.0h") } else { ("f32", "0.0") };
    // A half float product widens before it is added up.
    let wide = if half { "vec4<f32>" } else { "" };
    let threads = (BLOCK_M / EACH_M) * (BLOCK_N / EACH_N);
    let (mut declare, mut multiply, mut store) = (String::new(), String::new(), String::new());
    for y in 0..EACH_M {
        for z in 0..EACH_N / 4 {
            declare += &format!("var c{y}_{z} = vec4<f32>(0.0);\n");
            multiply += &format!("c{y}_{z} += {wide}(tx[(i + {y}u) * {STR}u + q] * w{z});\n");
            store += &format!("put(first + i + {y}u, row + r + {z}u * 4u, c{y}_{z});\n");
        }
    }
    let weights: String = (0..EACH_N / 4)
        .map(|z| {
            let at = |l: usize| format!("tw[(r + {}u) * {STR}u + q]", z * 4 + l);
            format!("let w{z} = mat4x4<{t}>({}, {}, {}, {});\n", at(0), at(1), at(2), at(3))
        })
        .collect();
    format!(
        r"
var<workgroup> tx: array<vec4<{t}>, {xp}>;
var<workgroup> tw: array<vec4<{t}>, {wp}>;

fn put(line: u32, row: u32, sum: vec4<f32>) {{
    if (line >= p.m) {{ return; }}
    for (var z = 0u; z < 4u && row + z < p.n; z++) {{
        var v = sum[z];
        if ((p.c & 1u) != 0u) {{ v += add1[row + z]; }}
        if (p.d != 0u) {{
            let g = 0.7978845608 * v * (1.0 + 0.044715 * v * v);
            v = v / (1.0 + exp(-2.0 * g));
        }}
        let to = (p.b + line) * p.n + row + z;
        if ((p.c & 2u) != 0u) {{ v += out1[to]; }}
        out1[to] = v;
    }}
}}

@compute @workgroup_size({threads})
fn mul(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) t: u32) {{
    let row = group.x * {bn}u;
    let first = group.y * {bm}u;
    let quads = p.k / 4u;
    // This thread's rows of each side.
    let i = (t / {across}u) * {em}u;
    let r = (t % {across}u) * {en}u;
    {declare}
    for (var k0 = 0u; k0 < quads; k0 += {bq}u) {{
        workgroupBarrier();
        for (var at = t; at < {xs}u; at += {threads}u) {{
            let line = first + at / {bq}u;
            let j = k0 + at % {bq}u;
            var x = vec4<{t}>({zero});
            if (j < quads && line < p.m) {{ x = vec4<{t}>(x4[(p.a + line) * quads + j]); }}
            tx[(at / {bq}u) * {str}u + at % {bq}u] = x;
        }}
        for (var at = t; at < {ws}u; at += {threads}u) {{
            let line = row + at / {bq}u;
            let j = k0 + at % {bq}u;
            var v = vec4<{t}>({zero});
            if (j < quads && line < p.n) {{ v = vec4<{t}>(quad(line, j)); }}
            tw[(at / {bq}u) * {str}u + at % {bq}u] = v;
        }}
        workgroupBarrier();
        for (var q = 0u; q < {bq}u; q++) {{
            {weights}
            {multiply}
        }}
    }}
    {store}
}}
",
        xs = BLOCK_M * BQ,
        bq = BQ,
        str = STR,
        xp = BLOCK_M * STR,
        wp = BLOCK_N * STR,
        ws = BLOCK_N * BQ,
        bm = BLOCK_M,
        bn = BLOCK_N,
        em = EACH_M,
        en = EACH_N,
        across = BLOCK_N / EACH_N,
    )
}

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
@group(0) @binding(5) var<storage, read> mt: array<u32>;
var<workgroup> part: array<f32, 64>;
var<workgroup> other: array<f32, 64>;
var<workgroup> line: array<f32, 4096>;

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

// Layer norm of `m` rows `n` wide: b is the gain, c the bias. A workgroup a row.
@compute @workgroup_size(64)
fn norm(@builtin(workgroup_id) id: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let quads = p.n / 4u;
    let row = id.x * quads;
    var sum = vec4<f32>(0.0);
    for (var j = t; j < quads; j += 64u) { sum += a4[row + j]; }
    part[t] = sum.x + sum.y + sum.z + sum.w;
    workgroupBarrier();
    var total = 0.0;
    for (var i = 0u; i < 64u; i++) { total += part[i]; }
    let mean = total / f32(p.n);
    var squares = vec4<f32>(0.0);
    for (var j = t; j < quads; j += 64u) {
        let v = a4[row + j] - mean;
        squares += v * v;
    }
    other[t] = squares.x + squares.y + squares.z + squares.w;
    workgroupBarrier();
    var spread = 0.0;
    for (var i = 0u; i < 64u; i++) { spread += other[i]; }
    let scale = inverseSqrt(spread / f32(p.n) + 1e-5);
    for (var j = t; j < quads; j += 64u) {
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

// Rows of `n` from `b` on, rounded to half floats into rows from `a` on; zeros past `m` rows.
@compute @workgroup_size(64)
fn pack(@builtin(global_invocation_id) id: vec3<u32>) {
    let j = id.x;
    if (j >= p.n / 2u) { return; }
    let row = (p.b + id.y) * p.n + 2u * j;
    var v = vec2<f32>(0.0);
    if (id.y < p.m) { v = vec2<f32>(a1[row], a1[row + 1u]); }
    ou[(p.a + id.y) * (p.n / 2u) + j] = pack2x16float(v);
}

// A tile of 64 queries by 64 keys, half the head's width of each in shared memory at a time.
var<workgroup> near: array<vec4<f32>, 512>;
var<workgroup> far: array<vec4<f32>, 512>;

// Attention scores into `o[head][query][key]`, keys `e` apart: queries are rows of `a` from `a` on,
// heads `b` wide, `c` of them, `k` keys.
@compute @workgroup_size(64)
fn scores_f32(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let leftmost = group.x * 64u;
    let top = group.y * 64u;
    let head = group.z;
    let width = p.n / 4u;
    let column = head * (p.b / 4u);
    // This thread's eight queries and eight keys.
    let i = (t / 8u) * 8u;
    let j = (t % 8u) * 8u;
    var acc = array<vec4<f32>, 16>();
    for (var q0 = 0u; q0 < p.b / 4u; q0 += 8u) {
        workgroupBarrier();
        for (var at = t; at < 512u; at += 64u) {
            let line = at / 8u;
            let q = column + q0 + at % 8u;
            var a = vec4<f32>(0.0);
            var b = vec4<f32>(0.0);
            if (top + line < p.m) { a = a4[(p.a + top + line) * width + q]; }
            if (leftmost + line < p.k) { b = b4[(leftmost + line) * width + q]; }
            near[at] = a;
            far[at] = b;
        }
        workgroupBarrier();
        for (var q = 0u; q < 8u; q++) {
            for (var z = 0u; z < 2u; z++) {
                let r = j + z * 4u;
                let keys = mat4x4<f32>(far[r * 8u + q], far[(r + 1u) * 8u + q], far[(r + 2u) * 8u + q], far[(r + 3u) * 8u + q]);
                for (var y = 0u; y < 8u; y++) { acc[y * 2u + z] += near[(i + y) * 8u + q] * keys; }
            }
        }
    }
    for (var y = 0u; y < 8u && top + i + y < p.m; y++) {
        let row = (head * p.m + top + i + y) * p.e;
        for (var z = 0u; z < 8u && leftmost + j + z < p.k; z++) {
            o1[row + leftmost + j + z] = acc[y * 2u + z / 4u][z % 4u] * p.s;
        }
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

// Softmax over each row of `k` scores, rows `e` apart, in place. A workgroup a row.
@compute @workgroup_size(64)
fn softmax(@builtin(workgroup_id) id: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let row = (id.y * p.m + id.x) * p.e;
    var top = -3e38;
    for (var i = t; i < p.k; i += 64u) { top = max(top, o1[row + i]); }
    part[t] = top;
    workgroupBarrier();
    for (var i = 0u; i < 64u; i++) { top = max(top, part[i]); }
    var sum = 0.0;
    for (var i = t; i < p.k; i += 64u) {
        let v = exp(o1[row + i] - top);
        o1[row + i] = v;
        sum += v;
    }
    other[t] = sum;
    workgroupBarrier();
    var total = 0.0;
    for (var i = 0u; i < 64u; i++) { total += other[i]; }
    let scale = 1.0 / total;
    for (var i = t; i < p.k; i += 64u) { o1[row + i] *= scale; }
}

// Sixteen keys' values, and their scores for a tile of 32 queries, four keys to a vector.
var<workgroup> values: array<vec4<f32>, 256>;
var<workgroup> shares: array<vec4<f32>, 128>;

// Each query's weighted sum of values, into rows from `a` on: `a` holds the scores. A tile of 32
// queries by a head's 64 values.
@compute @workgroup_size(64)
fn weigh_f32(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let top = group.y * 32u;
    let head = group.z;
    let width = p.n / 4u;
    let column = head * (p.b / 4u);
    // This thread's four queries and eight values.
    let i = (t / 8u) * 4u;
    let j = (t % 8u) * 2u;
    var acc = array<vec4<f32>, 8>();
    for (var k0 = 0u; k0 < p.k; k0 += 16u) {
        workgroupBarrier();
        for (var at = t; at < 256u; at += 64u) {
            let key = k0 + at / 16u;
            var v = vec4<f32>(0.0);
            if (key < p.k) { v = b4[key * width + column + at % 16u]; }
            values[at] = v;
        }
        for (var at = t; at < 128u; at += 64u) {
            let query = top + at / 4u;
            let key = k0 + (at % 4u) * 4u;
            var v = vec4<f32>(0.0);
            if (query < p.m && key < p.k) {
                // The scores' rows are a multiple of four long: what lies past the keys is dropped.
                v = a4[((head * p.m + query) * p.e + key) / 4u];
                v = select(vec4<f32>(0.0), v, vec4<u32>(key, key + 1u, key + 2u, key + 3u) < vec4<u32>(p.k));
            }
            shares[at] = v;
        }
        workgroupBarrier();
        for (var s = 0u; s < 4u; s++) {
            for (var z = 0u; z < 2u; z++) {
                let r = s * 64u + j + z;
                let four = mat4x4<f32>(values[r], values[r + 16u], values[r + 32u], values[r + 48u]);
                for (var y = 0u; y < 4u; y++) { acc[y * 2u + z] += four * shares[(i + y) * 4u + s]; }
            }
        }
    }
    for (var y = 0u; y < 4u && top + i + y < p.m; y++) {
        let row = (p.a + top + i + y) * width + column + j;
        o4[row] = acc[y * 2u];
        o4[row + 1u] = acc[y * 2u + 1u];
    }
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

// One query's attention over half-float keys 64 wide a head, a workgroup to each: `k` keys, seen
// through `mt` from `f` on when `d`.
@compute @workgroup_size(64)
fn attend_one(@builtin(workgroup_id) id: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let query = id.x;
    let head = id.y;
    let at = query * (p.n / 4u) + head * 16u;
    var top = -3e38;
    for (var key = t; key < p.k; key += 64u) {
        var seen = true;
        if (p.d != 0u) {
            let q = p.f + 2u * query;
            seen = mt[2u * key] <= mt[q] && (mt[2u * key + 1u] & (1u << mt[q + 1u])) != 0u;
        }
        var s = -1e30;
        if (seen) {
            let base = key * (p.n / 2u) + head * 32u;
            var acc = vec4<f32>(0.0);
            for (var q = 0u; q < 16u; q++) {
                acc += a4[at + q] * vec4<f32>(unpack2x16float(bh[base + 2u * q]), unpack2x16float(bh[base + 2u * q + 1u]));
            }
            s = (acc.x + acc.y + acc.z + acc.w) * p.s;
        }
        line[key] = s;
        top = max(top, s);
    }
    part[t] = top;
    workgroupBarrier();
    for (var i = 0u; i < 64u; i++) { top = max(top, part[i]); }
    var sum = 0.0;
    for (var key = t; key < p.k; key += 64u) {
        let v = exp(line[key] - top);
        line[key] = v;
        sum += v;
    }
    other[t] = sum;
    workgroupBarrier();
    var total = 0.0;
    for (var i = 0u; i < 64u; i++) { total += other[i]; }
    // Four threads to each four values, a quarter of the keys each.
    let q = t % 16u;
    var acc = vec4<f32>(0.0);
    for (var key = t / 16u; key < p.k; key += 4u) {
        let base = key * (p.n / 2u) + head * 32u + 2u * q;
        acc += line[key] * vec4<f32>(unpack2x16float(cu[base]), unpack2x16float(cu[base + 1u]));
    }
    acc /= total;
    // The results go where the scores are, once no thread reads them.
    workgroupBarrier();
    part[t] = acc.x;
    other[t] = acc.y;
    line[t] = acc.z;
    line[64u + t] = acc.w;
    workgroupBarrier();
    if (t < 16u) {
        var out = vec4<f32>(0.0);
        for (var i = t; i < 64u; i += 16u) { out += vec4<f32>(part[i], other[i], line[i], line[64u + i]); }
        o4[at + t] = out;
    }
}
";


/// Whether the card multiplies the 16 by 16 half-float tiles [`coop_product`] is written for.
pub fn has_tiles(adapter: &wgpu::Adapter) -> bool {
    use wgpu::CooperativeScalarType::{F16, F32};
    adapter.features().contains(wgpu::Features::EXPERIMENTAL_COOPERATIVE_MATRIX | wgpu::Features::SHADER_F16)
        && adapter.cooperative_matrix_properties().iter().any(|p| {
            (p.m_size, p.n_size, p.k_size, p.ab_type, p.cr_type) == (16, 16, 16, F16, F32)
        })
}

/// Rows of `x` and of the weights one workgroup multiplies.
pub const TILE_M: usize = 64;
pub const TILE_N: usize = 64;

/// `out[b + i][r] = x[a + i] . w[r]` on the card's matrix units, both sides half floats read where
/// they lie, plus a bias when `c & 1`, added to what `out` holds when `c & 2`, through GELU when `d`.
pub fn coop_product() -> String {
    let (mt, nt) = (TILE_M / 16, TILE_N / 16);
    let (mut declare, mut multiply, mut store) = (String::new(), String::new(), String::new());
    for i in 0..mt {
        multiply += &format!("let a{i} = coopLoadT<coop_mat16x16<f16, A>>(&hx[(first + {i}u * 16u) * p.k + k0], p.k);\n");
    }
    for j in 0..nt {
        // Column by column, which reads the weights transposed.
        multiply += &format!("let b{j} = coopLoad<coop_mat16x16<f16, B>>(&hw[(row + {j}u * 16u) * p.k + k0], p.k);\n");
    }
    for i in 0..mt {
        for j in 0..nt {
            declare += &format!("var c{i}{j} = coop_mat16x16<f32, C>();\n");
            multiply += &format!("c{i}{j} = coopMultiplyAdd(a{i}, b{j}, c{i}{j});\n");
            store += &format!("coopStoreT(c{i}{j}, &cs[{i}u * 16u * {TILE_N}u + {j}u * 16u], {TILE_N}u);\n");
        }
    }
    let body = format!(
        r"
@group(0) @binding(1) var<storage, read> hw: array<f16>;
@group(0) @binding(2) var<storage, read> hx: array<f16>;
@group(0) @binding(3) var<storage, read> add1: array<f32>;
@group(0) @binding(4) var<storage, read_write> out1: array<f32>;
var<workgroup> cs: array<f32, {held}>;

@compute @workgroup_size(32)
fn product(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) t: u32) {{
    let row = group.x * {TILE_N}u;
    let first = group.y * {TILE_M}u;
    {declare}
    for (var k0 = 0u; k0 < p.k; k0 += 16u) {{
        {multiply}
    }}
    {store}
    workgroupBarrier();
    for (var at = t; at < {held}u; at += 32u) {{
        let i = at / {TILE_N}u;
        let r = row + at % {TILE_N}u;
        if (first + i >= p.m || r >= p.n) {{ continue; }}
        var v = cs[at];
        if ((p.c & 1u) != 0u) {{ v += add1[r]; }}
        if (p.d != 0u) {{
            let z = 0.7978845608 * v * (1.0 + 0.044715 * v * v);
            v = v / (1.0 + exp(-2.0 * z));
        }}
        let to = (p.b + first + i) * p.n + r;
        if ((p.c & 2u) != 0u) {{ v += out1[to]; }}
        out1[to] = v;
    }}
}}
",
        held = TILE_M * TILE_N,
    );
    ["enable f16;\nenable wgpu_cooperative_matrix;\n", COMMON, &body].concat()
}

/// Keys an attention workgroup takes at once.
pub const KEYS: u32 = 128;

/// Attention over the audio on the matrix units, 64 wide a head: queries, keys and values are half
/// floats in one buffer, rows of keys from `a` on and of values from `b` on. A workgroup takes 16
/// queries of one head through the keys a block at a time, rescaling its sums as the top rises.
pub fn coop_attention() -> String {
    let kb = KEYS;
    let keys = kb / 16;
    let mut scores = String::new();
    for j in 0..keys {
        scores += &format!("var c{j} = coop_mat16x16<f32, C>();\n");
    }
    scores += "for (var s = 0u; s < 4u; s++) {\nlet a = coopLoadT<coop_mat16x16<f16, A>>(&hs[first * p.n + column + s * 16u], p.n);\n";
    for j in 0..keys {
        // Column by column, which reads the keys transposed.
        scores += &format!(
            "c{j} = coopMultiplyAdd(a, coopLoad<coop_mat16x16<f16, B>>(&hs[(p.a + k0 + {j}u * 16u) * p.n + column + s * 16u], p.n), c{j});\n"
        );
    }
    scores += "}\n";
    for j in 0..keys {
        scores += &format!("coopStoreT(c{j}, &ws[{j}u * 16u], {kb}u);\n");
    }
    let mut weigh = String::new();
    for j in 0..4 {
        weigh += &format!("var o{j} = coopLoadT<coop_mat16x16<f32, C>>(&wo[{j}u * 16u], 64u);\n");
    }
    weigh += &format!("for (var s = 0u; s < {keys}u; s++) {{\nlet a = coopLoadT<coop_mat16x16<f16, A>>(&wp[s * 16u], {kb}u);\n");
    for j in 0..4 {
        weigh += &format!(
            "o{j} = coopMultiplyAdd(a, coopLoadT<coop_mat16x16<f16, B>>(&hs[(p.b + k0 + s * 16u) * p.n + column + {j}u * 16u], p.n), o{j});\n"
        );
    }
    weigh += "}\n";
    for j in 0..4 {
        weigh += &format!("coopStoreT(o{j}, &wo[{j}u * 16u], 64u);\n");
    }
    let body = format!(
        r"
@group(0) @binding(1) var<storage, read> hs: array<f16>;
@group(0) @binding(4) var<storage, read_write> out4: array<vec4<f32>>;
var<workgroup> ws: array<f32, {scored}>;
var<workgroup> wp: array<f16, {scored}>;
var<workgroup> wo: array<f32, 1024>;
var<workgroup> part: array<f32, 32>;
var<workgroup> tops: array<f32, 16>;
var<workgroup> sums: array<f32, 16>;
// How far a block shrinks a row's sum so far, and its top after it.
var<workgroup> rise: array<vec2<f32>, 16>;

@compute @workgroup_size(32)
fn attention(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) t: u32) {{
    let first = group.x * 16u;
    let column = group.y * 64u;
    // This thread's row of scores, and which half of a block of keys.
    let row = t / 2u;
    let half = (t % 2u) * {kh}u;
    for (var at = t; at < 1024u; at += 32u) {{ wo[at] = 0.0; }}
    if (t < 16u) {{
        tops[t] = -3e38;
        sums[t] = 0.0;
    }}
    for (var k0 = 0u; k0 < p.k; k0 += {kb}u) {{
        {scores}
        workgroupBarrier();
        var top = -3e38;
        for (var i = half; i < half + {kh}u && k0 + i < p.k; i++) {{ top = max(top, ws[row * {kb}u + i] * p.s); }}
        part[t] = top;
        workgroupBarrier();
        let high = max(tops[row], max(part[2u * row], part[2u * row + 1u]));
        let shrink = exp(tops[row] - high);
        if (t % 2u == 0u) {{ rise[row] = vec2<f32>(shrink, high); }}
        workgroupBarrier();
        var sum = 0.0;
        for (var i = half; i < half + {kh}u; i++) {{
            var v = 0.0;
            if (k0 + i < p.k) {{ v = exp(ws[row * {kb}u + i] * p.s - high); }}
            wp[row * {kb}u + i] = f16(v);
            sum += v;
        }}
        part[t] = sum;
        for (var i = (t % 2u) * 32u; i < (t % 2u) * 32u + 32u; i++) {{ wo[row * 64u + i] *= shrink; }}
        workgroupBarrier();
        if (t < 16u) {{
            tops[t] = rise[t].y;
            sums[t] = sums[t] * rise[t].x + part[2u * t] + part[2u * t + 1u];
        }}
        workgroupBarrier();
        {weigh}
    }}
    workgroupBarrier();
    for (var at = t; at < 256u; at += 32u) {{
        let i = at / 16u;
        if (first + i >= p.m) {{ continue; }}
        let q = at % 16u;
        let base = i * 64u + 4u * q;
        out4[(first + i) * (p.n / 4u) + group.y * 16u + q] = vec4<f32>(wo[base], wo[base + 1u], wo[base + 2u], wo[base + 3u]) / sums[i];
    }}
}}
",
        scored = kb * 16,
        kh = kb / 2,
    );
    ["enable f16;\nenable wgpu_cooperative_matrix;\n", COMMON, &body].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_module_is_valid() {
        let weighted = [F16, Q8, Q5, Q4].map(|quad| [COMMON, BINDINGS, WEIGHTED, &product(false), quad].concat());
        let halved = [F16, Q8, Q5, Q4].map(|quad| ["enable f16;\n", COMMON, BINDINGS, WEIGHTED, &product(true), quad].concat());
        let tiled = [coop_product(), coop_attention()];
        for source in weighted.into_iter().chain(halved).chain(tiled).chain([[COMMON, OPS].concat()]) {
            let module = naga::front::wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
            let flags = naga::valid::ValidationFlags::all();
            let mut validator = naga::valid::Validator::new(flags, naga::valid::Capabilities::SHADER_FLOAT16_IN_FLOAT32
                | naga::valid::Capabilities::SHADER_FLOAT16
                | naga::valid::Capabilities::COOPERATIVE_MATRIX);
            validator.validate(&module).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
        }
    }
}
