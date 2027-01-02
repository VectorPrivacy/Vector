// `card.wgsl`'s small steps in Metal's own language for a few rows, with SIMD group sums in place
// of barriers. The bindings, grids and results are the WGSL ones'.

#include <metal_stdlib>
#include <metal_simdgroup>
using namespace metal;

struct P { uint m, n, k, a, b, c, d, e; float s; uint f, g, h; };

[[kernel]] void rms(
    constant P& p [[buffer(0)]], const device float4* x [[buffer(1)]], const device float4* gain [[buffer(2)]],
    device float4* out [[buffer(4)]], uint3 group [[threadgroup_position_in_grid]],
    uint t [[thread_index_in_simdgroup]])
{
    const uint quads = p.n / 4, first = (p.a + group.x) * quads, to = (p.b + group.x) * quads;
    float squares = 0.0;
    for (uint j = t; j < quads; j += 32) {
        const float4 v = x[first + j];
        squares += dot(v, v);
    }
    const float scale = rsqrt(simd_sum(squares) / float(p.n) + p.s);
    for (uint j = t; j < quads; j += 32) out[to + j] = x[first + j] * scale * gain[j];
}

// A head of at most 256 values rotated by its position (value `i` with value `i + n/2`), RMS
// normed and times the gain: this thread's quads of it, at `t` and `t + 32`.
static void turned(
    constant P& p, const device float4* x, const device float4* gain, const device float4* steps,
    uint2 group, uint t, thread float4 (&v)[2])
{
    const uint quads = p.n / 4, half_quads = p.n / 8;
    const uint row = (p.a + group.x) * (p.g / 4) + p.h / 4 + group.y * quads;
    const float position = float(p.f + group.x);
    float squares = 0.0;
    for (uint c = 0; c < 2; c++) {
        const uint j = t + 32 * c;
        v[c] = 0.0;
        if (j >= quads) continue;
        const uint i = j % half_quads;
        const float4 angle = position * steps[i];
        const float4 a = x[row + i], b = x[row + half_quads + i];
        v[c] = j < half_quads ? a * cos(angle) - b * sin(angle) : a * sin(angle) + b * cos(angle);
        squares += dot(v[c], v[c]);
    }
    const float scale = rsqrt(simd_sum(squares) / float(p.n) + p.s);
    for (uint c = 0; c < 2; c++)
        if (t + 32 * c < quads) v[c] *= scale * gain[t + 32 * c];
}

[[kernel]] void turn_q(
    constant P& p [[buffer(0)]], const device float4* x [[buffer(1)]], const device float4* gain [[buffer(2)]],
    const device float4* steps [[buffer(3)]], device float4* out [[buffer(4)]],
    uint3 group [[threadgroup_position_in_grid]], uint t [[thread_index_in_simdgroup]])
{
    float4 v[2];
    turned(p, x, gain, steps, group.xy, t, v);
    const uint quads = p.n / 4, to = ((p.a + group.x) * p.k + group.y) * quads;
    for (uint c = 0; c < 2; c++)
        if (t + 32 * c < quads) out[to + t + 32 * c] = v[c];
}

[[kernel]] void turn_k(
    constant P& p [[buffer(0)]], const device float4* x [[buffer(1)]], const device float4* gain [[buffer(2)]],
    const device float4* steps [[buffer(3)]], device half4* out [[buffer(4)]],
    uint3 group [[threadgroup_position_in_grid]], uint t [[thread_index_in_simdgroup]])
{
    float4 v[2];
    turned(p, x, gain, steps, group.xy, t, v);
    const uint quads = p.n / 4, to = ((p.f + group.x) * p.k + group.y) * quads;
    for (uint c = 0; c < 2; c++)
        if (t + 32 * c < quads) out[to + t + 32 * c] = half4(v[c]);
}

// `card.wgsl`'s `attend`: four SIMD groups share the keys, and each lane sums whole values.
[[kernel]] void attend(
    constant P& p [[buffer(0)]], const device float4* queries [[buffer(1)]], const device half4* keys [[buffer(2)]],
    const device half4* values [[buffer(3)]], device float4* out [[buffer(4)]],
    uint3 group [[threadgroup_position_in_grid]], uint t [[thread_index_in_threadgroup]],
    uint lane [[thread_index_in_simdgroup]], uint sg [[simdgroup_index_in_threadgroup]])
{
    threadgroup float scores[2048];
    threadgroup float part[4];
    threadgroup float4 sums[4][32];
    const uint token = group.x, head = group.y;
    const uint count = p.f + token + 1, quads = p.b / 4;
    const uint row = (p.a + token) * (p.n / 4) + head * quads;
    const uint column = (head / p.c) * quads, stride = p.e / 4;
    float4 query[32], acc[32];
    for (uint q = 0; q < quads; q++) {
        query[q] = queries[row + q];
        acc[q] = 0.0;
    }
    float top = -3e38;
    for (uint key = t; key < count; key += 128) {
        const uint base = key * stride + column;
        float4 dots = 0.0;
        for (uint q = 0; q < quads; q++) dots += query[q] * float4(keys[base + q]);
        const float s = (dots.x + dots.y + dots.z + dots.w) * p.s;
        scores[key] = s;
        top = max(top, s);
    }
    part[sg] = simd_max(top);
    threadgroup_barrier(mem_flags::mem_threadgroup);
    top = max(max(part[0], part[1]), max(part[2], part[3]));
    float sum = 0.0;
    for (uint key = t; key < count; key += 128) {
        const float w = exp(scores[key] - top);
        sum += w;
        const uint base = key * stride + column;
        for (uint q = 0; q < quads; q++) acc[q] += w * float4(values[base + q]);
    }
    sum = simd_sum(sum);
    threadgroup_barrier(mem_flags::mem_threadgroup);
    part[sg] = sum;
    for (uint q = 0; q < quads; q++) {
        const float4 v = simd_sum(acc[q]);
        if (lane == 0) sums[sg][q] = v;
    }
    threadgroup_barrier(mem_flags::mem_threadgroup);
    const float total = part[0] + part[1] + part[2] + part[3];
    for (uint q = t; q < quads; q += 128) out[row + q] = (sums[0][q] + sums[1][q] + sums[2][q] + sums[3][q]) / total;
}
