// The matrix products Metal runs in its own language, a large one with `simdgroup_matrix` and a
// few rows with SIMD reductions. They take the same bindings as the WGSL ones.
//
// Rows past a matrix's end may be read (the buffers have slack for it) but are never written.

#include <metal_stdlib>
#include <metal_simdgroup_matrix>
using namespace metal;

struct P { uint m, n, k, a, b, c, d, e; float s; uint f, g, h; };

typedef simdgroup_float8x8 F8;

// `count` quads from `first` of a row's thirty-two weights at column `32 * block`, each written at
// its place among them.
struct F16 {
    template <typename Out>
    static void decode(const device uint* w, uint row, uint k, uint block, Out out, uint first, uint count) {
        const device half* from = (const device half*)w + row * k + 32 * block;
        for (uint i = 4 * first; i < 4 * (first + count); i++) out[i] = from[i];
    }
};

struct Q8 {
    template <typename Out>
    static void decode(const device uint* w, uint row, uint k, uint block, Out out, uint first, uint count) {
        const device uint* from = w + (row * (k / 32) + block) * 9;
        const float scale = as_type<float>(from[0]);
        const device char4* bytes = (const device char4*)(from + 1);
        for (uint q = first; q < first + count; q++) {
            const float4 v = float4(bytes[q]) * scale;
            for (uint i = 0; i < 4; i++) out[4 * q + i] = v[i];
        }
    }
};

struct Q5 {
    template <typename Out>
    static void decode(const device uint* w, uint row, uint k, uint block, Out out, uint first, uint count) {
        const device uint* from = w + (row * (k / 32) + block) * 6;
        const float scale = as_type<float>(from[0]);
        const uint top = from[1];
        for (uint q = first; q < first + count; q++) {
            const uint4 nibble = (uint4(from[2 + (q & 3)]) >> (uint4(0, 8, 16, 24) + 4 * (q >> 2))) & 15u;
            const uint4 fifth = (uint4(top) >> (uint4(0, 1, 2, 3) + 4 * (q & 3) + 16 * (q >> 2))) & 1u;
            const float4 v = (float4(nibble | (fifth << 4u)) - 16.0) * scale;
            for (uint i = 0; i < 4; i++) out[4 * q + i] = v[i];
        }
    }
};

struct Q4 {
    template <typename Out>
    static void decode(const device uint* w, uint row, uint k, uint block, Out out, uint first, uint count) {
        const device uint* from = w + (row * (k / 32) + block) * 5;
        const float scale = as_type<float>(from[0]);
        for (uint q = first; q < first + count; q++) {
            const uint4 nibble = (uint4(from[1 + (q & 3)]) >> (uint4(0, 8, 16, 24) + 4 * (q >> 2))) & 15u;
            const float4 v = (float4(nibble) - 8.0) * scale;
            for (uint i = 0; i < 4; i++) out[4 * q + i] = v[i];
        }
    }
};

// The formats of 256 values a block, read a quad at a time as their WGSL ones are: `j` counts a
// row's quads, and `k` is its values.
#define QUADS(name)                                                                             \
    template <typename Out>                                                                     \
    static void decode(const device uint* w, uint row, uint k, uint block, Out out, uint first, uint count) {           \
        for (uint q = first; q < first + count; q++) {                                          \
            const float4 v = name::quad(w, row, k, 8 * block + q);                              \
            for (uint i = 0; i < 4; i++) out[4 * q + i] = v[i];                                 \
        }                                                                                       \
    }

static inline uint4 bytes_of(uint word) { return (uint4(word) >> uint4(0, 8, 16, 24)) & 255u; }

struct Q6 {
    static float4 quad(const device uint* w, uint r, uint k, uint j) {
        const device uint* from = w + (r * (k / 256) + j / 64) * 53;
        const uint side = (j & 63) >> 5, q = j & 7, run = (j >> 3) & 3;
        const uint low = from[5 + side * 16 + (run & 1) * 8 + q];
        const uint high = from[37 + side * 8 + q];
        const uint4 nibble = (uint4(low) >> (uint4(0, 8, 16, 24) + 4 * (run >> 1))) & 15u;
        const uint4 top = (uint4(high) >> (uint4(0, 8, 16, 24) + 2 * run)) & 3u;
        const uint s = side * 8 + 2 * run + q / 4;
        const float small = float(extract_bits(as_type<int>(from[1 + s / 4]), 8 * (s & 3), 8));
        return (float4(nibble | (top << 4u)) - 32.0) * small * as_type<float>(from[0]);
    }
    QUADS(Q6)
};

static inline uint six(const device uint* at, uint i) { return (at[i / 4] >> (8 * (i % 4))) & 255u; }

// The block's scale and minimum, and the six-bit ones of the sixteen values `q` is among.
static inline float2 k_scales(const device uint* from, uint q) {
    const uint is = 2 * (q >> 4) + ((q >> 3) & 1);
    const device uint* at = from + 2;
    uint d, m;
    if (is < 4) {
        d = six(at, is) & 63;
        m = six(at, is + 4) & 63;
    } else {
        d = (six(at, is + 4) & 15) | ((six(at, is - 4) >> 6) << 4);
        m = (six(at, is + 4) >> 4) | ((six(at, is) >> 6) << 4);
    }
    return float2(as_type<float>(from[0]) * float(d), as_type<float>(from[1]) * float(m));
}

struct Q4K {
    static float4 quad(const device uint* w, uint r, uint k, uint j) {
        const device uint* from = w + (r * (k / 256) + j / 64) * 37;
        const uint q = j & 63, side = (q >> 3) & 1;
        const float2 s = k_scales(from, q);
        const uint word = from[5 + 8 * (q >> 4) + (q & 7)];
        const uint4 v = (uint4(word) >> (uint4(0, 8, 16, 24) + 4 * side)) & 15u;
        return float4(v) * s.x - s.y;
    }
    QUADS(Q4K)
};

struct Q5K {
    static float4 quad(const device uint* w, uint r, uint k, uint j) {
        const device uint* from = w + (r * (k / 256) + j / 64) * 45;
        const uint q = j & 63, side = (q >> 3) & 1;
        const float2 s = k_scales(from, q);
        const uint word = from[13 + 8 * (q >> 4) + (q & 7)];
        const uint4 low = (uint4(word) >> (uint4(0, 8, 16, 24) + 4 * side)) & 15u;
        const uint4 high = (uint4(from[5 + (q & 7)]) >> (uint4(0, 8, 16, 24) + (2 * (q >> 4) + side))) & 1u;
        return float4(low | (high << 4u)) * s.x - s.y;
    }
    QUADS(Q5K)
};

// The imatrix formats: magnitudes from the table at the start, a sign a value.
static inline float4 signed_by(float4 v, uint signs) {
    return select(v, -v, (uint4(signs) & uint4(1, 2, 4, 8)) != uint4(0));
}

struct IQ2S {
    static float4 quad(const device uint* w, uint r, uint k, uint j) {
        const device uint* from = w + 2048 + (r * (k / 256) + j / 64) * 21;
        const uint q = j & 63, sub = q >> 3, four = (q >> 1) & 3, side = q & 1;
        const uint low = (from[1 + sub] >> (8 * four)) & 255u;
        const uint high = (from[17 + sub / 4] >> (8 * (sub % 4) + 2 * four)) & 3u;
        const float4 grid = float4(bytes_of(w[2 * (low | (high << 8)) + side]));
        const uint signs = (from[9 + sub] >> (8 * four + 4 * side)) & 15u;
        const uint small = (from[19 + sub / 4] >> (8 * (sub % 4) + 4 * (four >> 1))) & 15u;
        return signed_by(grid, signs) * (as_type<float>(from[0]) * (0.5 + float(small)) * 0.25);
    }
    QUADS(IQ2S)
};

struct IQ3S {
    static float4 quad(const device uint* w, uint r, uint k, uint j) {
        const device uint* from = w + 512 + (r * (k / 256) + j / 64) * 28;
        const uint q = j & 63, sub = q >> 3, within = q & 7;
        const uint low = (from[1 + q / 4] >> (8 * (q % 4))) & 255u;
        const uint high = (from[17 + sub / 4] >> (8 * (sub % 4) + within)) & 1u;
        const float4 grid = float4(bytes_of(w[low | (high << 8)]));
        const uint signs = (from[19 + sub] >> (8 * (within >> 1) + 4 * (within & 1))) & 15u;
        const uint small = (from[27] >> (4 * sub)) & 15u;
        return signed_by(grid, signs) * (as_type<float>(from[0]) * float(1 + 2 * small));
    }
    QUADS(IQ3S)
};

struct IQ3XXS {
    static float4 quad(const device uint* w, uint r, uint k, uint j) {
        const device uint* from = w + 256 + (r * (k / 256) + j / 64) * 25;
        const uint q = j & 63, sub = q >> 3, four = (q >> 1) & 3, side = q & 1;
        const float4 grid = float4(bytes_of(w[(from[1 + q / 4] >> (8 * (q % 4))) & 255u]));
        const uint word = from[17 + sub];
        // Seven signs are stored; the eighth is their parity.
        uint signs = (word >> (7 * four)) & 127u;
        signs |= (popcount(signs) & 1u) << 7;
        const float scale = as_type<float>(from[0]) * (0.5 + float(word >> 28)) * 0.5;
        return signed_by(grid, signs >> (4 * side)) * scale;
    }
    QUADS(IQ3XXS)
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
//
// A threadgroup of four simdgroups makes 64 rows of `x` by 32 rows of `w`, a weight block at a
// time, so each weight is decoded once for all of them. A simdgroup takes sixteen rows of `x`,
// or when `x` has no more than 32, the other two take half of each block's columns.
//
// A threadgroup's time is its longest chain of multiplies, and a GPU holds more threadgroups the
// less memory each asks for: hence two sets of accumulators fed in turn, and one
// buffer used again for the sums and the outputs.
template <typename W>
static void product(
    constant P& p, const device uint* w, const device float* x, const device float* bias,
    device float* out, threadgroup float* mem, uint2 group, uint lane, uint sg)
{
    threadgroup float* xs = mem;
    threadgroup float* ws = xs + 64 * 32;
    const uint r0 = group.x * 32, i0 = group.y * 64, me = sg * 32 + lane;
    // This thread's row of `x` and of the weights, and the part of each it brings in.
    const uint row = min(i0 + me / 2, p.m - 1), half_row = (me & 1) * 16;
    const uint mine_w = me / 4, quarter = (me & 3) * 2;
    const bool split = p.m <= 32;
    const uint at_x = (split ? sg & 1 : sg) * 16;
    const uint from = split ? (sg >> 1) * 2 : 0, to = split ? from + 2 : 4;
    const bool upper = i0 + at_x < p.m, lower = i0 + at_x + 8 < p.m;

    // Eight rows of `x` (the first index) by eight of the weights.
    F8 sums[2][4], more[2][4];
    for (uint i = 0; i < 2; i++)
        for (uint j = 0; j < 4; j++)
            sums[i][j] = more[i][j] = make_filled_simdgroup_matrix<float, 8, 8>(0.0);

    for (uint block = 0; block < p.k / 32; block++) {
        threadgroup_barrier(mem_flags::mem_threadgroup);
        const device float4* line = (const device float4*)(x + (p.a + row) * p.k + 32 * block + half_row);
        threadgroup float4* into = (threadgroup float4*)(xs + (me / 2) * 32 + half_row);
        for (uint q = 0; q < 4; q++) into[q] = line[q];
        W::decode(w, min(r0 + mine_w, p.n - 1), p.k, block, ws + mine_w * 32, quarter, 2);
        threadgroup_barrier(mem_flags::mem_threadgroup);
        for (uint cb = from; upper && cb < to; cb += 2) {
            simdgroup_float8x8 a[2][2];
            simdgroup_float8x8 b[2][4];
#pragma clang loop unroll(full)
            for (uint c = 0; c < 2; c++) {
                simdgroup_load(a[c][0], xs + at_x * 32 + (cb + c) * 8, 32);
#pragma clang loop unroll(full)
                for (uint j = 0; j < 4; j++)
                    simdgroup_load(b[c][j], ws + j * 8 * 32 + (cb + c) * 8, 32, ulong2(0), true);
            }
#pragma clang loop unroll(full)
            for (uint j = 0; j < 4; j++) {
                simdgroup_multiply_accumulate(sums[0][j], a[0][0], b[0][j], sums[0][j]);
                simdgroup_multiply_accumulate(more[0][j], a[1][0], b[1][j], more[0][j]);
            }
            if (!lower) continue;
#pragma clang loop unroll(full)
            for (uint c = 0; c < 2; c++)
                simdgroup_load(a[c][1], xs + (at_x + 8) * 32 + (cb + c) * 8, 32);
#pragma clang loop unroll(full)
            for (uint j = 0; j < 4; j++) {
                simdgroup_multiply_accumulate(sums[1][j], a[0][1], b[0][j], sums[1][j]);
                simdgroup_multiply_accumulate(more[1][j], a[1][1], b[1][j], more[1][j]);
            }
        }
    }

    const F8 one = F8(1.0);
#pragma clang loop unroll(full)
    for (uint i = 0; i < 2; i++)
#pragma clang loop unroll(full)
        for (uint j = 0; j < 4; j++)
            simdgroup_multiply_accumulate(sums[i][j], more[i][j], one, sums[i][j]);
    if (split) {
        // The second pair's halves, handed to the first.
        threadgroup_barrier(mem_flags::mem_threadgroup);
        if (sg >= 2) {
#pragma clang loop unroll(full)
            for (uint i = 0; i < 2; i++)
#pragma clang loop unroll(full)
                for (uint j = 0; j < 4; j++)
                    simdgroup_store(sums[i][j], mem + (sg - 2) * 512 + i * 8 * 32 + j * 8, 32);
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
        if (sg < 2) {
#pragma clang loop unroll(full)
            for (uint i = 0; i < 2; i++)
#pragma clang loop unroll(full)
                for (uint j = 0; j < 4; j++) {
                    F8 other;
                    simdgroup_load(other, mem + sg * 512 + i * 8 * 32 + j * 8, 32);
                    simdgroup_multiply_accumulate(sums[i][j], other, one, sums[i][j]);
                }
        }
    }
    threadgroup_barrier(mem_flags::mem_threadgroup);
    if (split && sg >= 2) return;
    // Eight rows of outputs at a time, through the simdgroup's own part of the buffer.
    threadgroup float* mine = mem + sg * 256;
    for (uint band = 0; band < 2; band++) {
#pragma clang loop unroll(full)
        for (uint j = 0; j < 4; j++) simdgroup_store(sums[band][j], mine + j * 8, 32);
        simdgroup_barrier(mem_flags::mem_threadgroup);
        for (uint t = lane; t < 8 * 32; t += 32) {
            const uint i = i0 + at_x + band * 8 + t / 32, r = r0 + t % 32;
            if (i >= p.m || r >= p.n) continue;
            device float* o = out + (p.b + i) * p.n + r;
            *o = finished(p, mine[t], bias, r, p.c & 2 ? *o : 0.0);
        }
        simdgroup_barrier(mem_flags::mem_threadgroup);
    }
}

#define PRODUCT(name, W)                                                                        \
    [[kernel]] void name(                                                                       \
        constant P& p [[buffer(0)]], const device uint* w [[buffer(1)]],                        \
        const device float* x [[buffer(2)]], const device float* bias [[buffer(3)]],            \
        device float* out [[buffer(4)]], uint3 group [[threadgroup_position_in_grid]],          \
        uint lane [[thread_index_in_simdgroup]], uint sg [[simdgroup_index_in_threadgroup]])    \
    {                                                                                           \
        threadgroup float mem[64 * 32 + 32 * 32];                                         \
        product<W>(p, w, x, bias, out, mem, group.xy, lane, sg);                                \
    }

PRODUCT(product_f16, F16)
PRODUCT(product_q8, Q8)
PRODUCT(product_q5, Q5)
PRODUCT(product_q4, Q4)
PRODUCT(product_q6, Q6)
PRODUCT(product_q4k, Q4K)
PRODUCT(product_q5k, Q5K)
PRODUCT(product_iq2s, IQ2S)
PRODUCT(product_iq3s, IQ3S)
PRODUCT(product_iq3xxs, IQ3XXS)

// A few rows' sums written where `p` asks.
static void rows_out(
    constant P& p, float4 sum, const device float* bias, device float* out, uint r0, uint i)
{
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

// [`matvec`] for Q4: each nibble is taken where it lies, its place value divided out of `x` once
// for all four rows, and the scale applied once a block.
static void matvec_nibbles(
    constant P& p, const device uint* w, const device float* x, const device float* bias,
    device float* out, uint2 group, uint lane)
{
    const uint r0 = group.x * 4, i = group.y, blocks = p.k / 32;
    const device float* from = x + (p.a + i) * p.k;
    const device uint* rows[4];
    for (uint r = 0; r < 4; r++) rows[r] = w + min(r0 + r, p.n - 1) * blocks * 5;
    const uint4 low = uint4(0x0Fu, 0x0F00u, 0x0F0000u, 0x0F000000u);
    const float4 place = float4(1.0, 1.0 / 256.0, 1.0 / 65536.0, 1.0 / 16777216.0);
    float4 sum = 0.0;
    for (uint block = lane; block < blocks; block += 32) {
        const device float4* xs = (const device float4*)(from + 32 * block);
        float4 lows[4], highs[4];
        float4 total = 0.0;
        for (uint j = 0; j < 4; j++) {
            const float4 a = xs[j], b = xs[4 + j];
            total += a + b;
            lows[j] = a * place;
            highs[j] = b * (place / 16.0);
        }
        const float less = 8.0 * (total.x + total.y + total.z + total.w);
        for (uint r = 0; r < 4; r++) {
            const device uint* of = rows[r] + block * 5;
            float part = -less;
            for (uint j = 0; j < 4; j++) {
                const uint4 word = uint4(of[1 + j]);
                part += dot(float4(word & low), lows[j]) + dot(float4(word & (low << 4u)), highs[j]);
            }
            sum[r] += as_type<float>(of[0]) * part;
        }
    }
    sum = simd_sum(sum);
    if (lane != 0) return;
    rows_out(p, sum, bias, out, r0, i);
}

// [`matvec`] for the other formats it is quicker for. Each gives one row's part of a block of thirty-two
// values, reading a block's scales once; `total` is the sum of that stretch of `x`.
static inline float4 flipped(uint grid, uint signs) {
    const float4 v = float4(as_type<uchar4>(grid));
    return as_type<float4>(as_type<uint4>(v) ^ ((uint4(signs) << uint4(31, 30, 29, 28)) & 0x80000000u));
}

struct DotQ6 {
    static float part(const device uint* w, uint row, uint k, uint block, const thread float4* x, float total) {
        const device uint* from = w + (row * (k / 256) + block / 8) * 53;
        const uint sub = block & 7, side = sub >> 2, run = sub & 3, s = side * 8 + 2 * run;
        const float scale = as_type<float>(from[0]);
        float sum = 0.0;
        for (uint half_ = 0; half_ < 2; half_++) {
            const float small = float(extract_bits(as_type<int>(from[1 + (s + half_) / 4]), 8 * ((s + half_) & 3), 8));
            float some = 0.0;
            for (uint t = 4 * half_; t < 4 * half_ + 4; t++) {
                const uint low = from[5 + side * 16 + (run & 1) * 8 + t], high = from[37 + side * 8 + t];
                const uint4 nibble = (uint4(low) >> (uint4(0, 8, 16, 24) + 4 * (run >> 1))) & 15u;
                const uint4 top = (uint4(high) >> (uint4(0, 8, 16, 24) + 2 * run)) & 3u;
                some += dot(float4(nibble | (top << 4u)) - 32.0, x[t]);
            }
            sum += some * (small * scale);
        }
        return sum;
    }
};

struct DotQ4K {
    static float part(const device uint* w, uint row, uint k, uint block, const thread float4* x, float total) {
        const device uint* from = w + (row * (k / 256) + block / 8) * 37;
        const uint sub = block & 7;
        const float2 s = k_scales(from, sub * 8);
        float sum = 0.0;
        for (uint t = 0; t < 8; t++) {
            const uint word = from[5 + 8 * (sub >> 1) + t];
            sum += dot(float4((uint4(word) >> (uint4(0, 8, 16, 24) + 4 * (sub & 1))) & 15u), x[t]);
        }
        return sum * s.x - total * s.y;
    }
};

struct DotQ5K {
    static float part(const device uint* w, uint row, uint k, uint block, const thread float4* x, float total) {
        const device uint* from = w + (row * (k / 256) + block / 8) * 45;
        const uint sub = block & 7;
        const float2 s = k_scales(from, sub * 8);
        float sum = 0.0;
        for (uint t = 0; t < 8; t++) {
            const uint word = from[13 + 8 * (sub >> 1) + t];
            const uint4 low = (uint4(word) >> (uint4(0, 8, 16, 24) + 4 * (sub & 1))) & 15u;
            const uint4 high = (uint4(from[5 + t]) >> (uint4(0, 8, 16, 24) + sub)) & 1u;
            sum += dot(float4(low | (high << 4u)), x[t]);
        }
        return sum * s.x - total * s.y;
    }
};

struct DotIQ3S {
    static float part(const device uint* w, uint row, uint k, uint block, const thread float4* x, float total) {
        const device uint* from = w + 512 + (row * (k / 256) + block / 8) * 28;
        const uint sub = block & 7;
        const uint highs = from[17 + sub / 4] >> (8 * (sub % 4)), signs = from[19 + sub];
        float sum = 0.0;
        for (uint half_ = 0; half_ < 2; half_++) {
            const uint lows = from[1 + 2 * sub + half_];
            for (uint t = 4 * half_; t < 4 * half_ + 4; t++) {
                const uint at = ((lows >> (8 * (t & 3))) & 255u) | (((highs >> t) & 1u) << 8);
                sum += dot(flipped(w[at], signs >> (8 * (t >> 1) + 4 * (t & 1))), x[t]);
            }
        }
        return sum * as_type<float>(from[0]) * float(1 + 2 * ((from[27] >> (4 * sub)) & 15u));
    }
};

// A simdgroup makes four rows of `w` against one of `x`, its lanes sharing out the blocks.
template <typename W>
static void matvec_direct(
    constant P& p, const device uint* w, const device float* x, const device float* bias,
    device float* out, uint2 group, uint lane)
{
    const uint r0 = group.x * 4, i = group.y, blocks = p.k / 32;
    const device float* from = x + (p.a + i) * p.k;
    float4 sum = 0.0;
    for (uint block = lane; block < blocks; block += 32) {
        const device float4* at = (const device float4*)(from + 32 * block);
        float4 xs[8];
        float4 sums = 0.0;
        for (uint q = 0; q < 8; q++) {
            xs[q] = at[q];
            sums += xs[q];
        }
        const float total = sums.x + sums.y + sums.z + sums.w;
        for (uint r = 0; r < 4; r++)
            sum[r] += W::part(w, min(r0 + r, p.n - 1), p.k, block, xs, total);
    }
    sum = simd_sum(sum);
    if (lane != 0) return;
    rows_out(p, sum, bias, out, r0, i);
}

#define DIRECT(name, W)                                                                         \
    [[kernel]] void name(                                                                       \
        constant P& p [[buffer(0)]], const device uint* w [[buffer(1)]],                        \
        const device float* x [[buffer(2)]], const device float* bias [[buffer(3)]],            \
        device float* out [[buffer(4)]], uint3 group [[threadgroup_position_in_grid]],          \
        uint lane [[thread_index_in_simdgroup]])                                                \
    {                                                                                           \
        matvec_direct<W>(p, w, x, bias, out, group.xy, lane);                                   \
    }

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
            W::decode(w, min(r0 + r, p.n - 1), p.k, block, (thread float*)values, 0, 8);
            const thread float4* v = (const thread float4*)values;
            float4 part = 0.0;
            for (uint q = 0; q < 8; q++) part += v[q] * xs[q];
            sum[r] += part.x + part.y + part.z + part.w;
        }
    }
    sum = simd_sum(sum);
    if (lane != 0) return;
    rows_out(p, sum, bias, out, r0, i);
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
[[kernel]] void matvec_q4(
    constant P& p [[buffer(0)]], const device uint* w [[buffer(1)]],
    const device float* x [[buffer(2)]], const device float* bias [[buffer(3)]],
    device float* out [[buffer(4)]], uint3 group [[threadgroup_position_in_grid]],
    uint lane [[thread_index_in_simdgroup]])
{
    matvec_nibbles(p, w, x, bias, out, group.xy, lane);
}
DIRECT(matvec_q6, DotQ6)
DIRECT(matvec_q4k, DotQ4K)
DIRECT(matvec_q5k, DotQ5K)
MATVEC(matvec_iq2s, IQ2S)
DIRECT(matvec_iq3s, DotIQ3S)
MATVEC(matvec_iq3xxs, IQ3XXS)
