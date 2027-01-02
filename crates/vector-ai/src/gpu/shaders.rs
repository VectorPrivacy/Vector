//! The matrix products in WGSL; weights stay in their file's format, packed into words the
//! shader can address.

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

/// Blocks of 256: the scale's bits, sixteen signed bytes of scales, then each value's low nibble
/// and high two bits. A half of a block is four runs of 32 values; a byte of nibbles holds a value
/// of two runs and a byte of high bits one of all four.
pub const Q6: &str = r"
fn quad(r: u32, j: u32) -> vec4<f32> {
    let base = (r * (p.k / 256u) + j / 64u) * 53u;
    let half = (j & 63u) >> 5u;
    let q = j & 7u;
    let run = (j >> 3u) & 3u;
    let low = w[base + 5u + half * 16u + (run & 1u) * 8u + q];
    let high = w[base + 37u + half * 8u + q];
    let nibble = (vec4<u32>(low) >> (vec4<u32>(0u, 8u, 16u, 24u) + 4u * (run >> 1u))) & vec4<u32>(15u);
    let top = (vec4<u32>(high) >> (vec4<u32>(0u, 8u, 16u, 24u) + 2u * run)) & vec4<u32>(3u);
    let s = half * 8u + 2u * run + q / 4u;
    let small = f32(extractBits(bitcast<i32>(w[base + 1u + s / 4u]), 8u * (s & 3u), 8u));
    return (vec4<f32>(nibble | (top << vec4<u32>(4u))) - 32.0) * small * bitcast<f32>(w[base]);
}
";

// The formats below hold 256 values a block. A quad is read whole: its four values share a scale.

/// Scale and minimum of the block's, then twelve bytes holding a six-bit scale and minimum for
/// each eighth of it, then nibbles: 32 values' low halves and the 32 after them in the high ones.
pub const Q4K: &str = r"
fn six(at: u32, i: u32) -> u32 { return (w[at + i / 4u] >> (8u * (i % 4u))) & 255u; }

fn quad(r: u32, j: u32) -> vec4<f32> {
    let base = (r * (p.k / 256u) + j / 64u) * 37u;
    let q = j & 63u;
    let half = (q >> 3u) & 1u;
    let is = 2u * (q >> 4u) + half;
    let at = base + 2u;
    var d: u32;
    var m: u32;
    if (is < 4u) {
        d = six(at, is) & 63u;
        m = six(at, is + 4u) & 63u;
    } else {
        d = (six(at, is + 4u) & 15u) | ((six(at, is - 4u) >> 6u) << 4u);
        m = (six(at, is + 4u) >> 4u) | ((six(at, is) >> 6u) << 4u);
    }
    let word = w[base + 5u + 8u * (q >> 4u) + (q & 7u)];
    let v = (vec4<u32>(word) >> (vec4<u32>(0u, 8u, 16u, 24u) + 4u * half)) & vec4<u32>(15u);
    return vec4<f32>(v) * (bitcast<f32>(w[base]) * f32(d)) - bitcast<f32>(w[base + 1u]) * f32(m);
}
";

/// As [`Q4K`] with each value's fifth bit ahead of the nibbles.
pub const Q5K: &str = r"
fn six(at: u32, i: u32) -> u32 { return (w[at + i / 4u] >> (8u * (i % 4u))) & 255u; }

fn quad(r: u32, j: u32) -> vec4<f32> {
    let base = (r * (p.k / 256u) + j / 64u) * 45u;
    let q = j & 63u;
    let half = (q >> 3u) & 1u;
    let is = 2u * (q >> 4u) + half;
    let at = base + 2u;
    var d: u32;
    var m: u32;
    if (is < 4u) {
        d = six(at, is) & 63u;
        m = six(at, is + 4u) & 63u;
    } else {
        d = (six(at, is + 4u) & 15u) | ((six(at, is - 4u) >> 6u) << 4u);
        m = (six(at, is + 4u) >> 4u) | ((six(at, is) >> 6u) << 4u);
    }
    let word = w[base + 13u + 8u * (q >> 4u) + (q & 7u)];
    let low = (vec4<u32>(word) >> (vec4<u32>(0u, 8u, 16u, 24u) + 4u * half)) & vec4<u32>(15u);
    let high = (vec4<u32>(w[base + 5u + (q & 7u)]) >> (vec4<u32>(0u, 8u, 16u, 24u) + (2u * (q >> 4u) + half))) & vec4<u32>(1u);
    return vec4<f32>(low | (high << vec4<u32>(4u))) * (bitcast<f32>(w[base]) * f32(d)) - bitcast<f32>(w[base + 1u]) * f32(m);
}
";

/// The imatrix formats: a table of magnitudes at the start, then blocks of the scale's bits,
/// indices into the table, a sign a value and small scales.
pub const IQ2S: &str = r"
fn quad(r: u32, j: u32) -> vec4<f32> {
    let base = 2048u + (r * (p.k / 256u) + j / 64u) * 21u;
    let q = j & 63u;
    let sub = q >> 3u;
    let four = (q >> 1u) & 3u;
    let half = q & 1u;
    let low = (w[base + 1u + sub] >> (8u * four)) & 255u;
    let high = (w[base + 17u + sub / 4u] >> (8u * (sub % 4u) + 2u * four)) & 3u;
    let entry = low | (high << 8u);
    let grid = unpack4xU8(w[2u * entry + half]);
    let signs = (w[base + 9u + sub] >> (8u * four + 4u * half)) & 15u;
    let small = (w[base + 19u + sub / 4u] >> (8u * (sub % 4u) + 4u * (four >> 1u))) & 15u;
    let scale = bitcast<f32>(w[base]) * (0.5 + f32(small)) * 0.25;
    return select(vec4<f32>(grid), -vec4<f32>(grid), (vec4<u32>(signs) & vec4<u32>(1u, 2u, 4u, 8u)) != vec4<u32>(0u)) * scale;
}
";

pub const IQ3S: &str = r"
fn quad(r: u32, j: u32) -> vec4<f32> {
    let base = 512u + (r * (p.k / 256u) + j / 64u) * 28u;
    let q = j & 63u;
    let sub = q >> 3u;
    let within = q & 7u;
    let low = (w[base + 1u + q / 4u] >> (8u * (q % 4u))) & 255u;
    let high = (w[base + 17u + sub / 4u] >> (8u * (sub % 4u) + within)) & 1u;
    let grid = unpack4xU8(w[low | (high << 8u)]);
    let signs = (w[base + 19u + sub] >> (8u * (within >> 1u) + 4u * (within & 1u))) & 15u;
    let small = (w[base + 27u] >> (4u * sub)) & 15u;
    let scale = bitcast<f32>(w[base]) * f32(1u + 2u * small);
    return select(vec4<f32>(grid), -vec4<f32>(grid), (vec4<u32>(signs) & vec4<u32>(1u, 2u, 4u, 8u)) != vec4<u32>(0u)) * scale;
}
";

pub const IQ3XXS: &str = r"
fn quad(r: u32, j: u32) -> vec4<f32> {
    let base = 256u + (r * (p.k / 256u) + j / 64u) * 25u;
    let q = j & 63u;
    let sub = q >> 3u;
    let four = (q >> 1u) & 3u;
    let half = q & 1u;
    let grid = unpack4xU8(w[(w[base + 1u + q / 4u] >> (8u * (q % 4u))) & 255u]);
    let word = w[base + 17u + sub];
    // Seven signs are stored; the eighth is their parity.
    var signs = (word >> (7u * four)) & 127u;
    signs |= (countOneBits(signs) & 1u) << 7u;
    let scale = bitcast<f32>(w[base]) * (0.5 + f32(word >> 28u)) * 0.5;
    return select(vec4<f32>(grid), -vec4<f32>(grid), (vec4<u32>(signs >> (4u * half)) & vec4<u32>(1u, 2u, 4u, 8u)) != vec4<u32>(0u)) * scale;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn valid(source: &str) {
        let module = naga::front::wgsl::parse_str(source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
        let capabilities = naga::valid::Capabilities::SHADER_FLOAT16_IN_FLOAT32
            | naga::valid::Capabilities::SHADER_FLOAT16
            | naga::valid::Capabilities::COOPERATIVE_MATRIX;
        let mut validator = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), capabilities);
        validator.validate(&module).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
    }

    #[test]
    fn every_module_is_valid() {
        for quad in [F16, Q8, Q5, Q4, Q6, Q4K, Q5K, IQ2S, IQ3S, IQ3XXS] {
            valid(&[COMMON, BINDINGS, WEIGHTED, &product(false), quad].concat());
            valid(&["enable f16;\n", COMMON, BINDINGS, WEIGHTED, &product(true), quad].concat());
        }
        valid(&coop_product());
    }
}
