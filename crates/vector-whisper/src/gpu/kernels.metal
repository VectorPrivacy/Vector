// The kernels Metal runs in its own language besides the shared matrix products:
// `simdgroup_matrix` for attention over the audio, and SIMD reductions for the decoder's small
// steps, which WGSL would leave to a few threads each. They take the same bindings as the WGSL ones.
//
// Rows past a matrix's end may be read (the buffers have slack for it) but are never written.

#include <metal_stdlib>
#include <metal_simdgroup_matrix>
using namespace metal;

struct P { uint m, n, k, a, b, c, d, e; float s; uint f, g, h; };

typedef simdgroup_float8x8 F8;

// Self-attention over `k` frames for 16 queries of one head, 64 wide, without ever holding all
// the scores: 64 keys at a time, with the softmax kept as a running maximum and sum.
// Queries, keys, values and the result are rows of `n`. The matrices are all named one by one,
// so that they stay in registers.
[[kernel]] void attention(
    constant P& p [[buffer(0)]], const device float* q [[buffer(1)]],
    const device float* k [[buffer(2)]], const device float* v [[buffer(3)]],
    device float* out [[buffer(4)]], uint3 group [[threadgroup_position_in_grid]],
    uint lane [[thread_index_in_simdgroup]])
{
    threadgroup float scores[16 * 64];
    threadgroup float keeps[2 * 64];
    const uint q0 = group.x * 16, head = group.y * 64, n = p.n;
    // Two lanes share a query's row of 64.
    const uint mine = lane / 2, half_row = (lane & 1) * 32;
    float top = -FLT_MAX, total = 0.0;
    for (uint i = lane; i < 128; i += 32) keeps[i] = 0.0;
    const device float* queries = q + (p.a + q0) * n + head;
#define COLUMNS(F) F(0) F(1) F(2) F(3) F(4) F(5) F(6) F(7)
#define DECLARE(d) F8 a##d = make_filled_simdgroup_matrix<float, 8, 8>(0.0), b##d = make_filled_simdgroup_matrix<float, 8, 8>(0.0);
    COLUMNS(DECLARE)
    for (uint first = 0; first < p.k; first += 64) {
        threadgroup_barrier(mem_flags::mem_threadgroup);
        for (uint j = 0; j < 8; j++) {
            F8 s0 = make_filled_simdgroup_matrix<float, 8, 8>(0.0), s1 = s0;
#define SCORE(d)                                                                               \
    {                                                                                          \
        F8 keys, q_0, q_1;                                                                     \
        simdgroup_load(keys, k + (first + j * 8) * n + head + d * 8, n, ulong2(0), true);      \
        simdgroup_load(q_0, queries + d * 8, n);                                               \
        simdgroup_load(q_1, queries + 8 * n + d * 8, n);                                       \
        simdgroup_multiply_accumulate(s0, q_0, keys, s0);                                      \
        simdgroup_multiply_accumulate(s1, q_1, keys, s1);                                      \
    }
            COLUMNS(SCORE)
            simdgroup_store(s0, scores + j * 8, 64);
            simdgroup_store(s1, scores + 8 * 64 + j * 8, 64);
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
        threadgroup float4* row = (threadgroup float4*)(scores + mine * 64 + half_row);
        const int seen = int(min(64u, p.k - first)) - int(half_row);
        float4 values[8];
        float high = -FLT_MAX;
        for (int i = 0; i < 8; i++) {
            const bool4 in = int4(4 * i, 4 * i + 1, 4 * i + 2, 4 * i + 3) < seen;
            values[i] = select(float4(-FLT_MAX), row[i] * p.s, in);
            high = max(high, max(max(values[i].x, values[i].y), max(values[i].z, values[i].w)));
        }
        const float now = max(top, max(high, simd_shuffle_xor(high, 1)));
        const float keep = exp(top - now);
        top = now;
        float added = 0.0;
        for (int i = 0; i < 8; i++) {
            const bool4 in = int4(4 * i, 4 * i + 1, 4 * i + 2, 4 * i + 3) < seen;
            const float4 w = select(float4(0.0), exp(values[i] - now), in);
            row[i] = w;
            added += w.x + w.y + w.z + w.w;
        }
        total = total * keep + added + simd_shuffle_xor(added, 1);
        if (half_row == 0) keeps[(mine / 8) * 64 + (mine % 8) * 9] = keep;
        threadgroup_barrier(mem_flags::mem_threadgroup);
        F8 k0, k1;
        simdgroup_load(k0, keeps, 8);
        simdgroup_load(k1, keeps + 64, 8);
#define SHRINK(d) simdgroup_multiply(a##d, k0, a##d); simdgroup_multiply(b##d, k1, b##d);
        COLUMNS(SHRINK)
        for (uint j = 0; j < 8; j++) {
            F8 w0, w1;
            simdgroup_load(w0, scores + j * 8, 64);
            simdgroup_load(w1, scores + 8 * 64 + j * 8, 64);
#define WEIGH(d)                                                                               \
    {                                                                                          \
        F8 value;                                                                              \
        simdgroup_load(value, v + (first + j * 8) * n + head + d * 8, n);                      \
        simdgroup_multiply_accumulate(a##d, w0, value, a##d);                                  \
        simdgroup_multiply_accumulate(b##d, w1, value, b##d);                                  \
    }
            COLUMNS(WEIGH)
        }
        // The matrices are held until every lane has read the weights.
        simdgroup_barrier(mem_flags::mem_threadgroup);
    }
    threadgroup_barrier(mem_flags::mem_threadgroup);
#define STORE(d) simdgroup_store(a##d, scores + d * 8, 64); simdgroup_store(b##d, scores + 8 * 64 + d * 8, 64);
    COLUMNS(STORE)
    simdgroup_barrier(mem_flags::mem_threadgroup);
    const uint query = q0 + mine;
    if (query >= p.m) return;
    device float* to = out + (p.a + query) * n + head + half_row;
    for (uint i = 0; i < 32; i++) to[i] = scores[mine * 64 + half_row + i] / total;
#undef COLUMNS
#undef DECLARE
#undef SCORE
#undef SHRINK
#undef WEIGH
#undef STORE
}

// Layer norm of row `group.x`, `n` wide.
[[kernel]] void norm(
    constant P& p [[buffer(0)]], const device float4* x [[buffer(1)]],
    const device float4* gain [[buffer(2)]], const device float4* bias [[buffer(3)]],
    device float4* out [[buffer(4)]], uint3 group [[threadgroup_position_in_grid]],
    uint lane [[thread_index_in_simdgroup]])
{
    const uint quads = p.n / 4, row = group.x * quads;
    float sum = 0.0;
    for (uint j = lane; j < quads; j += 32) sum += dot(x[row + j], float4(1.0));
    const float mean = simd_sum(sum) / float(p.n);
    float squares = 0.0;
    for (uint j = lane; j < quads; j += 32) {
        const float4 v = x[row + j] - mean;
        squares += dot(v, v);
    }
    const float scale = rsqrt(simd_sum(squares) / float(p.n) + 1e-5);
    for (uint j = lane; j < quads; j += 32) out[row + j] = (x[row + j] - mean) * scale * gain[j] + bias[j];
}

// Softmax over row `(group.y, group.x)` of `k` scores, in place.
[[kernel]] void softmax_rows(
    constant P& p [[buffer(0)]], device float* scores [[buffer(4)]],
    uint3 group [[threadgroup_position_in_grid]], uint lane [[thread_index_in_simdgroup]])
{
    device float* row = scores + (group.y * p.m + group.x) * p.e;
    float high = -FLT_MAX;
    for (uint i = lane; i < p.k; i += 32) high = max(high, row[i]);
    high = simd_max(high);
    float sum = 0.0;
    for (uint i = lane; i < p.k; i += 32) {
        const float v = exp(row[i] - high);
        row[i] = v;
        sum += v;
    }
    const float scale = 1.0 / simd_sum(sum);
    for (uint i = lane; i < p.k; i += 32) row[i] *= scale;
}

// One query's weighted sum of one head's values, `b` wide (64 at most), the lanes sharing out
// the keys.
template <typename Value>
static void weigh(
    constant P& p, const device float* scores, const device Value* values, device float4* out,
    uint query, uint head, uint lane)
{
    const device float* row = scores + (head * p.m + query) * p.e;
    const uint quads = p.b / 4;
    float4 sum[16];
    for (uint q = 0; q < quads; q++) sum[q] = 0.0;
    for (uint key = lane; key < p.k; key += 32) {
        const float s = row[key];
        const device vec<Value, 4>* from = (const device vec<Value, 4>*)(values + key * p.n + head * p.b);
        for (uint q = 0; q < quads; q++) sum[q] += s * float4(from[q]);
    }
    for (uint q = 0; q < quads; q++) {
        const float4 total = simd_sum(sum[q]);
        if (lane == 0) out[(p.a + query) * (p.n / 4) + head * quads + q] = total;
    }
}

#define WEIGH(name, Value)                                                                      \
    [[kernel]] void name(                                                                       \
        constant P& p [[buffer(0)]], const device float* scores [[buffer(1)]],                  \
        const device Value* values [[buffer(2)]], device float4* out [[buffer(4)]],             \
        uint3 group [[threadgroup_position_in_grid]], uint lane [[thread_index_in_simdgroup]])  \
    {                                                                                           \
        weigh<Value>(p, scores, values, out, group.x, group.y, lane);                           \
    }

WEIGH(weigh_rows_f32, float)
WEIGH(weigh_rows_f16, half)

// Attention of one query's head over half-float keys in one dispatch: the scores stay in the
// threadgroup, whose SIMD groups share out the keys. With `d` set, `seen` holds the cache's cells
// and from `f` the queries.
[[kernel]] void attend_one(
    constant P& p [[buffer(0)]], const device float4* q [[buffer(1)]],
    const device half* k [[buffer(2)]], const device half* v [[buffer(3)]],
    device float4* out [[buffer(4)]], const device uint* seen [[buffer(5)]],
    uint3 group [[threadgroup_position_in_grid]], uint lane [[thread_index_in_simdgroup]],
    uint sg [[simdgroup_index_in_threadgroup]], uint me [[thread_index_in_threadgroup]])
{
    threadgroup float scores[4096];
    threadgroup float highs[8];
    threadgroup float totals[8];
    threadgroup float4 parts[8 * 16];
    const uint query = group.x, head = group.y, n = p.n, all = 256, groups = all / 32;
    const device float4* from = q + (p.a + query) * (n / 4) + head * 16;
    float4 asked[16];
    for (uint i = 0; i < 16; i++) asked[i] = from[i];
    uint2 mine = 0;
    if (p.d == 1) mine = uint2(seen[p.f + 2 * (p.a + query)], seen[p.f + 2 * (p.a + query) + 1]);
    float high = -FLT_MAX;
    for (uint key = me; key < p.k; key += all) {
        float s = -FLT_MAX;
        if (p.d == 0 || (seen[2 * key] <= mine.x && (seen[2 * key + 1] & (1u << mine.y)) != 0)) {
            const device half4* row = (const device half4*)(k + key * n + head * 64);
            float4 sum = 0.0;
            for (uint i = 0; i < 16; i++) sum += asked[i] * float4(row[i]);
            s = (sum.x + sum.y + sum.z + sum.w) * p.s;
        }
        scores[key] = s;
        high = max(high, s);
    }
    high = simd_max(high);
    if (lane == 0) highs[sg] = high;
    threadgroup_barrier(mem_flags::mem_threadgroup);
    for (uint i = 0; i < groups; i++) high = max(high, highs[i]);
    float4 sum[16];
    for (uint i = 0; i < 16; i++) sum[i] = 0.0;
    float total = 0.0;
    for (uint key = me; key < p.k; key += all) {
        const float w = exp(scores[key] - high);
        total += w;
        const device half4* row = (const device half4*)(v + key * n + head * 64);
        for (uint i = 0; i < 16; i++) sum[i] += w * float4(row[i]);
    }
    total = simd_sum(total);
    if (lane == 0) totals[sg] = total;
    for (uint i = 0; i < 16; i++) {
        const float4 part = simd_sum(sum[i]);
        if (lane == 0) parts[sg * 16 + i] = part;
    }
    threadgroup_barrier(mem_flags::mem_threadgroup);
    if (me >= 16) return;
    float4 out_sum = 0.0;
    float weight = 0.0;
    for (uint i = 0; i < groups; i++) {
        out_sum += parts[i * 16 + me];
        weight += totals[i];
    }
    out[(p.a + query) * (n / 4) + head * 16 + me] = out_sum / weight;
}
