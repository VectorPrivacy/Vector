//! Whisper's own compute shaders, beside the shared matrix products. Activations are `f32` rows.

pub use vector_ai::gpu::shaders::*;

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
