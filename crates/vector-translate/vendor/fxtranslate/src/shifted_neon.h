// gemmology's shifted multiply for Arm without i8mm, over the same prepared weights and with the
// same integers, so the same floats. It takes the 127 back off the activations to multiply signed
// bytes directly (or with `sdot` where the build has it), and adds 127 times each column's sum.

#include <arm_neon.h>

namespace shifted {

// Each column's sum times 127, for `n_pad` columns of `b` [n_pad, k] whose first `n` are real.
inline void column_shifts(const int8_t *b, size_t n, size_t k, size_t n_pad, int32_t *out) {
  for (size_t j = 0; j < n_pad; ++j) {
    int32_t sum = 0;
    if (j < n)
      for (size_t i = 0; i < k; ++i) sum += b[j * k + i];
    out[j] = sum * 127;
  }
}

// One row of activations against one group of 8 columns over `pairs` (at least one) pairs of
// 16-element blocks: four partial sums per column into `acc`. The group's data is, per block, 16
// weights of each of the 8 columns in turn.
inline void dot_pairs(const uint8_t *a, const int8_t *b, size_t pairs, int32_t *acc) {
  const int8_t *next = b + 128;
  // Four columns: their weights of one block in v2-v5, of the next in v6-v9.
#define SHIFTED_LOAD                                                   \
  "ld1 {v2.16b, v3.16b, v4.16b, v5.16b}, [%[b]], #64\n"                \
  "ld1 {v6.16b, v7.16b, v8.16b, v9.16b}, [%[next]], #64\n"
#ifdef __ARM_FEATURE_DOTPROD
#define SHIFTED_COLUMNS(s0, s1, s2, s3)                                \
  SHIFTED_LOAD                                                         \
  "sdot " s0 ".4s, v2.16b, v0.16b\n"                                   \
  "sdot " s1 ".4s, v3.16b, v0.16b\n"                                   \
  "sdot " s2 ".4s, v4.16b, v0.16b\n"                                   \
  "sdot " s3 ".4s, v5.16b, v0.16b\n"                                   \
  "sdot " s0 ".4s, v6.16b, v1.16b\n"                                   \
  "sdot " s1 ".4s, v7.16b, v1.16b\n"                                   \
  "sdot " s2 ".4s, v8.16b, v1.16b\n"                                   \
  "sdot " s3 ".4s, v9.16b, v1.16b\n"
#else
  // Two signed products fit an i16, so each pair of blocks is widened once. Each result is read
  // well after it is made, which an in-order core needs.
#define SHIFTED_COLUMNS(s0, s1, s2, s3)                                \
  SHIFTED_LOAD                                                         \
  "smull v10.8h, v0.8b, v2.8b\n"    "smull2 v11.8h, v0.16b, v2.16b\n"  \
  "smull v12.8h, v0.8b, v3.8b\n"    "smull2 v13.8h, v0.16b, v3.16b\n"  \
  "smull v24.8h, v0.8b, v4.8b\n"    "smull2 v25.8h, v0.16b, v4.16b\n"  \
  "smull v26.8h, v0.8b, v5.8b\n"    "smull2 v27.8h, v0.16b, v5.16b\n"  \
  "smlal v10.8h, v1.8b, v6.8b\n"    "smlal2 v11.8h, v1.16b, v6.16b\n"  \
  "smlal v12.8h, v1.8b, v7.8b\n"    "smlal2 v13.8h, v1.16b, v7.16b\n"  \
  "smlal v24.8h, v1.8b, v8.8b\n"    "smlal2 v25.8h, v1.16b, v8.16b\n"  \
  "smlal v26.8h, v1.8b, v9.8b\n"    "smlal2 v27.8h, v1.16b, v9.16b\n"  \
  "sadalp " s0 ".4s, v10.8h\n"      "sadalp " s1 ".4s, v12.8h\n"       \
  "sadalp " s2 ".4s, v24.8h\n"      "sadalp " s3 ".4s, v26.8h\n"       \
  "sadalp " s0 ".4s, v11.8h\n"      "sadalp " s1 ".4s, v13.8h\n"       \
  "sadalp " s2 ".4s, v25.8h\n"      "sadalp " s3 ".4s, v27.8h\n"
#endif
  asm volatile(
      "movi v31.16b, #127\n"
      "movi v16.4s, #0\n" "movi v17.4s, #0\n" "movi v18.4s, #0\n" "movi v19.4s, #0\n"
      "movi v20.4s, #0\n" "movi v21.4s, #0\n" "movi v22.4s, #0\n" "movi v23.4s, #0\n"
      "1:\n"
      "ld1 {v0.16b, v1.16b}, [%[a]], #32\n"
      "sub v0.16b, v0.16b, v31.16b\n"
      "sub v1.16b, v1.16b, v31.16b\n"
      "prfm pldl1keep, [%[b], #512]\n"
      SHIFTED_COLUMNS("v16", "v17", "v18", "v19")
      SHIFTED_COLUMNS("v20", "v21", "v22", "v23")
      "add %[b], %[b], #128\n"
      "add %[next], %[next], #128\n"
      "subs %[pairs], %[pairs], #1\n"
      "b.ne 1b\n"
      "st1 {v16.4s, v17.4s, v18.4s, v19.4s}, [%[acc]], #64\n"
      "st1 {v20.4s, v21.4s, v22.4s, v23.4s}, [%[acc]]\n"
      : [a] "+r"(a), [b] "+r"(b), [next] "+r"(next), [pairs] "+r"(pairs), [acc] "+r"(acc)
      :
      : "cc", "memory", "v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11",
        "v12", "v13", "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23", "v24", "v25", "v26",
        "v27", "v31");
#undef SHIFTED_COLUMNS
#undef SHIFTED_LOAD
}

// Each of four columns' partial sums added up.
inline int32x4_t totals(const int32_t *acc) {
  return vpaddq_s32(vpaddq_s32(vld1q_s32(acc), vld1q_s32(acc + 4)),
                    vpaddq_s32(vld1q_s32(acc + 8), vld1q_s32(acc + 12)));
}

// out[m, n] = float(A[m,k] . B[n,k]) * unquant + bias[n], `a` the shifted uint8 activations and
// `b` as PrepareBQuantizedTransposed left it. `k` is a multiple of 16.
inline void multiply(const uint8_t *a, const int8_t *b, const int32_t *shift, size_t m, size_t k,
                     size_t n, float unquant, const float *bias, float *out) {
  const size_t blocks = k / 16;
  for (size_t j = 0; j < n; j += 8) {
    const int8_t *group = b + j * k;
    const size_t width = n - j < 8 ? n - j : 8;
    alignas(16) float add[8] = {};
    std::memcpy(add, bias + j, width * sizeof(float));
    for (size_t r = 0; r < m; ++r) {
      const uint8_t *row = a + r * k;
      alignas(16) int32_t acc[32] = {};
      if (blocks >= 2) dot_pairs(row, group, blocks / 2, acc);
      if (blocks & 1) {
        const size_t last = blocks - 1;
        const int8x16_t x = vreinterpretq_s8_u8(vsubq_u8(vld1q_u8(row + last * 16), vdupq_n_u8(127)));
        for (size_t c = 0; c < 8; ++c) {
          const int8x16_t w = vld1q_s8(group + last * 128 + c * 16);
          int32x4_t sum = vld1q_s32(acc + 4 * c);
          sum = vpadalq_s16(sum, vmull_s8(vget_low_s8(w), vget_low_s8(x)));
          sum = vpadalq_s16(sum, vmull_s8(vget_high_s8(w), vget_high_s8(x)));
          vst1q_s32(acc + 4 * c, sum);
        }
      }
      float result[8];
      for (size_t half = 0; half < 2; ++half) {
        const int32x4_t total = vaddq_s32(totals(acc + 16 * half), vld1q_s32(shift + j + 4 * half));
        float32x4_t scaled = vmulq_n_f32(vcvtq_f32_s32(total), unquant);
        // Round before adding the bias, as gemmology and the scalar kernel do: no fused add.
        asm("" : "+w"(scaled));
        vst1q_f32(result + 4 * half, vaddq_f32(scaled, vld1q_f32(add + 4 * half)));
      }
      std::memcpy(out + r * n + j, result, width * sizeof(float));
    }
  }
}

}  // namespace shifted
