// Hunyuan-dense's steps beside the matrix products: norms, rotation, the attention cache and
// attention over it. Rows are `f32`, the cache half floats, a row a token.

struct P { m: u32, n: u32, k: u32, a: u32, b: u32, c: u32, d: u32, e: u32, s: f32, f: u32, g: u32, h: u32 }
@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var<storage, read> a1: array<f32>;
@group(0) @binding(1) var<storage, read> a4: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> b4: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> bh: array<u32>;
@group(0) @binding(3) var<storage, read> cu: array<u32>;
@group(0) @binding(4) var<storage, read_write> o1: array<f32>;
@group(0) @binding(4) var<storage, read_write> o4: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> ou: array<u32>;

var<workgroup> part: array<f32, 64>;
var<workgroup> scores: array<f32, 2048>;
var<workgroup> sums: array<vec4<f32>, 64>;

// RMS norm of `m` rows `n` wide from row `a` of the input into row `b`, times the gain; `s` is
// the epsilon. A workgroup a row.
@compute @workgroup_size(64)
fn rms(@builtin(workgroup_id) id: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let quads = p.n / 4u;
    let first = (p.a + id.x) * quads;
    var squares = vec4<f32>(0.0);
    for (var j = t; j < quads; j += 64u) {
        let v = a4[first + j];
        squares += v * v;
    }
    part[t] = squares.x + squares.y + squares.z + squares.w;
    workgroupBarrier();
    var total = 0.0;
    for (var i = 0u; i < 64u; i++) { total += part[i]; }
    let scale = inverseSqrt(total / f32(p.n) + p.s);
    let to = (p.b + id.x) * quads;
    for (var j = t; j < quads; j += 64u) { o4[to + j] = a4[first + j] * scale * b4[j]; }
}

// A head rotated by its position (NeoX: value `i` with value `i + n/2`) and RMS normed, into
// `sums` and `part`. Queries and keys are heads `n` wide, `k` to a row, from column `h` of the
// input's rows of `g`; row `a` on holds tokens at
// positions `f` on; `s` is the epsilon and `cu` the angle's step per pair, as floats.
fn turned(token: u32, head: u32, t: u32) -> vec4<f32> {
    let half = p.n / 8u;
    let row = (p.a + token) * (p.g / 4u) + p.h / 4u + head * (p.n / 4u);
    var out = vec4<f32>(0.0);
    let pos = f32(p.f + token);
    let i = t % half;
    let angle = pos * bitcast<vec4<f32>>(vec4<u32>(cu[4u * i], cu[4u * i + 1u], cu[4u * i + 2u], cu[4u * i + 3u]));
    let x = a4[row + i];
    let y = a4[row + half + i];
    if (t < half) {
        out = x * cos(angle) - y * sin(angle);
    } else {
        out = x * sin(angle) + y * cos(angle);
    }
    return out;
}

fn normed(token: u32, head: u32, t: u32) -> vec4<f32> {
    let quads = p.n / 4u;
    var v = vec4<f32>(0.0);
    if (t < quads) {
        v = turned(token, head, t);
        sums[t] = v;
        part[t] = dot(v, v);
    } else {
        part[t] = 0.0;
    }
    workgroupBarrier();
    var total = 0.0;
    for (var i = 0u; i < 64u; i++) { total += part[i]; }
    let scale = inverseSqrt(total / f32(p.n) + p.s);
    return v * scale;
}

fn gain(t: u32) -> vec4<f32> {
    return b4[t];
}

@compute @workgroup_size(64)
fn turn_q(@builtin(workgroup_id) id: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let v = normed(id.x, id.y, t);
    let quads = p.n / 4u;
    if (t < quads) { o4[(p.a + id.x) * (p.k * quads) + id.y * quads + t] = v * gain(t); }
}

// As `turn_q`, into the cache's rows as half floats.
@compute @workgroup_size(64)
fn turn_k(@builtin(workgroup_id) id: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let v = normed(id.x, id.y, t);
    let quads = p.n / 4u;
    if (t < quads) {
        let g = v * gain(t);
        let at = (p.f + id.x) * (p.k * p.n / 2u) + id.y * (p.n / 2u) + 2u * t;
        ou[at] = pack2x16float(g.xy);
        ou[at + 1u] = pack2x16float(g.zw);
    }
}

// `m` runs of `n` values, from column `h` of the input's rows of `g` from row `a`, into the cache
// from row `f`, as half floats.
@compute @workgroup_size(64)
fn pack(@builtin(global_invocation_id) id: vec3<u32>) {
    let j = id.x;
    if (j >= p.n / 2u || id.y >= p.m) { return; }
    let at = (p.a + id.y) * p.g + p.h + 2u * j;
    ou[(p.f + id.y) * (p.n / 2u) + j] = pack2x16float(vec2<f32>(a1[at], a1[at + 1u]));
}

// `m` rows `n` wide as half floats for the matrix units, with zeros on to the end of the rows
// dispatched.
@compute @workgroup_size(64)
fn halve(@builtin(global_invocation_id) id: vec3<u32>) {
    let j = id.x;
    if (j >= p.n / 2u) { return; }
    var v = vec2<f32>(0.0);
    if (id.y < p.m) {
        let at = id.y * p.n + 2u * j;
        v = vec2<f32>(a1[at], a1[at + 1u]);
    }
    ou[id.y * (p.n / 2u) + j] = pack2x16float(v);
}

// One query head's attention over its key head's cache up to the query's own position, into the
// query's row. Queries are rows `n` wide from row `a`, their positions from `f`; heads are `b`
// wide and `c` of them share each of the cache's rows of `e` values. A workgroup a head.
@compute @workgroup_size(64)
fn attend(@builtin(workgroup_id) id: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let token = id.x;
    let head = id.y;
    let count = p.f + token + 1u;
    let quads = p.b / 4u;
    let row = (p.a + token) * (p.n / 4u) + head * quads;
    let column = (head / p.c) * (p.b / 2u);
    var query: array<vec4<f32>, 32>;
    for (var q = 0u; q < quads; q++) { query[q] = a4[row + q]; }
    var top = -3e38;
    for (var key = t; key < count; key += 64u) {
        let base = key * (p.e / 2u) + column;
        var acc = vec4<f32>(0.0);
        for (var q = 0u; q < quads; q++) {
            acc += query[q] * vec4<f32>(unpack2x16float(bh[base + 2u * q]), unpack2x16float(bh[base + 2u * q + 1u]));
        }
        let s = (acc.x + acc.y + acc.z + acc.w) * p.s;
        scores[key] = s;
        top = max(top, s);
    }
    part[t] = top;
    workgroupBarrier();
    for (var i = 0u; i < 64u; i++) { top = max(top, part[i]); }
    // `part` is reused: every thread has read the tops before one writes its sum.
    workgroupBarrier();
    var sum = 0.0;
    for (var key = t; key < count; key += 64u) {
        let v = exp(scores[key] - top);
        scores[key] = v;
        sum += v;
    }
    part[t] = sum;
    workgroupBarrier();
    var total = 0.0;
    for (var i = 0u; i < 64u; i++) { total += part[i]; }
    // Each thread sums a quad of the values over its share of the keys: two shares to a quad.
    let q = t % quads;
    let shares = 64u / quads;
    var acc = vec4<f32>(0.0);
    for (var key = t / quads; key < count; key += shares) {
        let base = key * (p.e / 2u) + column + 2u * q;
        acc += scores[key] * vec4<f32>(unpack2x16float(cu[base]), unpack2x16float(cu[base + 1u]));
    }
    sums[t] = acc;
    workgroupBarrier();
    if (t < quads) {
        var out = vec4<f32>(0.0);
        for (var i = t; i < 64u; i += quads) { out += sums[i]; }
        o4[row + t] = out / total;
    }
}

// `silu` for a feed-forward made in one product: `m` values into the output, each row of the
// input its `k` gates and then its `k` others.
@compute @workgroup_size(64)
fn silu_joined(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.y * 4096u * 64u + id.x;
    if (i >= p.m) { return; }
    let at = i + (i / p.k) * p.k;
    let v = a1[at];
    o1[i] = v / (1.0 + exp(-v)) * a1[at + p.k];
}

// The feed-forward's gate through SiLU times its other half, `m` values.
@compute @workgroup_size(64)
fn silu(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.y * 4096u * 64u + id.x;
    if (i >= p.m) { return; }
    let v = o1[i];
    o1[i] = v / (1.0 + exp(-v)) * a1[i];
}
