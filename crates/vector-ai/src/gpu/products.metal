// The matrix products Metal runs in its own language, a large one with `simdgroup_matrix` and a
// few rows with SIMD reductions. They take the same bindings as the WGSL ones.
//
// Rows past a matrix's end may be read (the buffers have slack for it) but are never written.

#include <metal_stdlib>
#include <metal_simdgroup_matrix>
using namespace metal;

struct P { uint m, n, k, a, b, c, d, e; float s; uint f, g, h; };

typedef simdgroup_float8x8 F8;

// Thirty-two of one row's weights, from column `32 * block`.
struct F16 {
    template <typename Out>
    static void decode(const device uint* w, uint row, uint k, uint block, Out out) {
        const device half* from = (const device half*)w + row * k + 32 * block;
        for (uint i = 0; i < 32; i++) out[i] = from[i];
    }
};

struct Q8 {
    template <typename Out>
    static void decode(const device uint* w, uint row, uint k, uint block, Out out) {
        const device uint* from = w + (row * (k / 32) + block) * 9;
        const float scale = as_type<float>(from[0]);
        const device char4* bytes = (const device char4*)(from + 1);
        for (uint q = 0; q < 8; q++) {
            const float4 v = float4(bytes[q]) * scale;
            for (uint i = 0; i < 4; i++) out[4 * q + i] = v[i];
        }
    }
};

struct Q5 {
    template <typename Out>
    static void decode(const device uint* w, uint row, uint k, uint block, Out out) {
        const device uint* from = w + (row * (k / 32) + block) * 6;
        const float scale = as_type<float>(from[0]);
        const uint top = from[1];
        for (uint q = 0; q < 8; q++) {
            const uint4 nibble = (uint4(from[2 + (q & 3)]) >> (uint4(0, 8, 16, 24) + 4 * (q >> 2))) & 15u;
            const uint4 fifth = (uint4(top) >> (uint4(0, 1, 2, 3) + 4 * (q & 3) + 16 * (q >> 2))) & 1u;
            const float4 v = (float4(nibble | (fifth << 4u)) - 16.0) * scale;
            for (uint i = 0; i < 4; i++) out[4 * q + i] = v[i];
        }
    }
};

struct Q4 {
    template <typename Out>
    static void decode(const device uint* w, uint row, uint k, uint block, Out out) {
        const device uint* from = w + (row * (k / 32) + block) * 5;
        const float scale = as_type<float>(from[0]);
        for (uint q = 0; q < 8; q++) {
            const uint4 nibble = (uint4(from[1 + (q & 3)]) >> (uint4(0, 8, 16, 24) + 4 * (q >> 2))) & 15u;
            const float4 v = (float4(nibble) - 8.0) * scale;
            for (uint i = 0; i < 4; i++) out[4 * q + i] = v[i];
        }
    }
};

// What a product does with each result: `c` bit 0 adds the bias and bit 1 adds to what `out`
// holds; `d` applies the activation. A few rows can instead be left as half floats (`c` bit 2).
static float finished(constant P& p, float v, const device float* bias, uint r, float held) {
    if (p.c & 1) v += bias[r];
    if (p.c & 2) v += held;
    if (p.d == 1) {
        const float z = 0.7978845608 * v * (1.0 + 0.044715 * v * v);
        v = v / (1.0 + exp(-2.0 * z));
    }
    return v;
}

// out[(b + i) * n + r] = x[a + i] . w[r], then [`finished`]. `k` is a multiple of 32.
// A threadgroup of two simdgroups makes 64 rows of `x` by 32 rows of `w`, a weight block at a
// time, so each weight is decoded once for all 64.
template <typename W>
static void product(
    constant P& p, const device uint* w, const device float* x, const device float* bias,
    device float* out, threadgroup float* xs, threadgroup float* ws,
    uint2 group, uint lane, uint sg)
{
    const uint r0 = group.x * 32, i0 = group.y * 64, me = sg * 32 + lane;
    const uint row = min(i0 + me / 2, p.m - 1), half_row = (me & 1) * 16;
#define EACH(F) F(0, 0) F(0, 1) F(0, 2) F(0, 3) F(1, 0) F(1, 1) F(1, 2) F(1, 3)
#define DECLARE(i, j) F8 s##i##j = make_filled_simdgroup_matrix<float, 8, 8>(0.0);
    EACH(DECLARE)
    for (uint block = 0; block < p.k / 32; block++) {
        threadgroup_barrier(mem_flags::mem_threadgroup);
        const device float4* from = (const device float4*)(x + (p.a + row) * p.k + 32 * block + half_row);
        threadgroup float4* into = (threadgroup float4*)(xs + (me / 2) * 32 + half_row);
        into[0] = from[0]; into[1] = from[1]; into[2] = from[2]; into[3] = from[3];
        if (me < 32) W::decode(w, min(r0 + me, p.n - 1), p.k, block, ws + me * 32);
        threadgroup_barrier(mem_flags::mem_threadgroup);
        for (uint cb = 0; cb < 4; cb++) {
            F8 a0, a1, b0, b1, b2, b3;
            simdgroup_load(a0, xs + (sg * 16) * 32 + cb * 8, 32);
            simdgroup_load(a1, xs + (sg * 16 + 8) * 32 + cb * 8, 32);
            simdgroup_load(b0, ws + 0 * 32 + cb * 8, 32, ulong2(0), true);
            simdgroup_load(b1, ws + 8 * 32 + cb * 8, 32, ulong2(0), true);
            simdgroup_load(b2, ws + 16 * 32 + cb * 8, 32, ulong2(0), true);
            simdgroup_load(b3, ws + 24 * 32 + cb * 8, 32, ulong2(0), true);
#define ACCUMULATE(i, j) simdgroup_multiply_accumulate(s##i##j, a##i, b##j, s##i##j);
            EACH(ACCUMULATE)
        }
    }
    threadgroup_barrier(mem_flags::mem_threadgroup);
    threadgroup float* mine = xs + sg * 16 * 32;
#define STORE(i, j) simdgroup_store(s##i##j, mine + i * 8 * 32 + j * 8, 32);
    EACH(STORE)
    simdgroup_barrier(mem_flags::mem_threadgroup);
    for (uint t = lane; t < 16 * 32; t += 32) {
        const uint i = i0 + sg * 16 + t / 32, r = r0 + t % 32;
        if (i >= p.m || r >= p.n) continue;
        device float* to = out + (p.b + i) * p.n + r;
        *to = finished(p, mine[t], bias, r, p.c & 2 ? *to : 0.0);
    }
#undef EACH
#undef DECLARE
#undef ACCUMULATE
#undef STORE
}

#define PRODUCT(name, W)                                                                        \
    [[kernel]] void name(                                                                       \
        constant P& p [[buffer(0)]], const device uint* w [[buffer(1)]],                        \
        const device float* x [[buffer(2)]], const device float* bias [[buffer(3)]],            \
        device float* out [[buffer(4)]], uint3 group [[threadgroup_position_in_grid]],          \
        uint lane [[thread_index_in_simdgroup]], uint sg [[simdgroup_index_in_threadgroup]])    \
    {                                                                                           \
        threadgroup float xs[64 * 32];                                                          \
        threadgroup float ws[32 * 32];                                                           \
        product<W>(p, w, x, bias, out, xs, ws, group.xy, lane, sg);                             \
    }

PRODUCT(product_f16, F16)
PRODUCT(product_q8, Q8)
PRODUCT(product_q5, Q5)
PRODUCT(product_q4, Q4)

// [`product`] for a few rows of `x`: a simdgroup makes four rows of `w` against one of them,
// its lanes sharing out the weight blocks.
template <typename W>
static void matvec(
    constant P& p, const device uint* w, const device float* x, const device float* bias,
    device float* out, uint2 group, uint lane)
{
    const uint r0 = group.x * 4, i = group.y, blocks = p.k / 32;
    const device float* from = x + (p.a + i) * p.k;
    float4 sum = 0.0;
    for (uint block = lane; block < blocks; block += 32) {
        const device float4* xs = (const device float4*)(from + 32 * block);
        for (uint r = 0; r < 4; r++) {
            float values[32];
            W::decode(w, min(r0 + r, p.n - 1), p.k, block, (thread float*)values);
            const thread float4* v = (const thread float4*)values;
            float4 part = 0.0;
            for (uint q = 0; q < 8; q++) part += v[q] * xs[q];
            sum[r] += part.x + part.y + part.z + part.w;
        }
    }
    sum = simd_sum(sum);
    if (lane != 0) return;
    if (p.c & 4) {
        device half* to = (device half*)out + (p.b + i) * p.n + r0;
        for (uint r = 0; r < 4 && r0 + r < p.n; r++)
            to[r] = half(finished(p, sum[r], bias, r0 + r, 0.0));
        return;
    }
    for (uint r = 0; r < 4 && r0 + r < p.n; r++) {
        device float* to = out + (p.b + i) * p.n + r0 + r;
        *to = finished(p, sum[r], bias, r0 + r, p.c & 2 ? *to : 0.0);
    }
}

#define MATVEC(name, W)                                                                         \
    [[kernel]] void name(                                                                       \
        constant P& p [[buffer(0)]], const device uint* w [[buffer(1)]],                        \
        const device float* x [[buffer(2)]], const device float* bias [[buffer(3)]],            \
        device float* out [[buffer(4)]], uint3 group [[threadgroup_position_in_grid]],          \
        uint lane [[thread_index_in_simdgroup]])                                                \
    {                                                                                           \
        matvec<W>(p, w, x, bias, out, group.xy, lane);                                          \
    }

MATVEC(matvec_f16, F16)
MATVEC(matvec_q8, Q8)
MATVEC(matvec_q5, Q5)
MATVEC(matvec_q4, Q4)
