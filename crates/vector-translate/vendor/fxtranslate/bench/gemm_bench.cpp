// Scratch timing of the Arm matrix multiply variants; not part of any build.
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <thread>
#include <vector>
#include "gemmology.h"
#include "shifted_neon.h"

using Arch = xsimd::neon64;

static void *grab(size_t bytes) {
  void *p = nullptr;
  if (posix_memalign(&p, 64, (bytes + 63) / 64 * 64)) std::abort();
  std::memset(p, 0, bytes);
  return p;
}

struct Weight {
  int8_t *packed;
  int32_t *shift;
};

int main() {
  struct Size { size_t m, k, n; const char *what; };
  const Size sizes[] = {{1, 256, 256, "decoder attention"},  {1, 256, 1536, "decoder ffn in"},
                        {1, 1536, 256, "decoder ffn out"},   {1, 256, 4096, "output shortlist"},
                        {10, 256, 1536, "encoder ffn in"},   {10, 256, 256, "encoder attention"}};
  for (const Size &s : sizes) {
    const size_t np = (s.n + 7) / 8 * 8;
    // Enough distinct weights (16 MB) that each pass reads them from memory, as a model does.
    const size_t copies = (16u << 20) / (np * s.k) + 1;
    std::vector<Weight> weights(copies);
    int8_t *src = static_cast<int8_t *>(grab(np * s.k));
    unsigned seed = 1;
    for (size_t i = 0; i < s.n * s.k; ++i) src[i] = static_cast<int8_t>(int((seed = seed * 75 + 74) % 127) - 63);
    for (Weight &w : weights) {
      w.packed = static_cast<int8_t *>(grab(np * s.k));
      w.shift = static_cast<int32_t *>(grab(np * 4));
      gemmology::PrepareBQuantizedTransposed<Arch>(src, w.packed, s.k, np);
      shifted::column_shifts(src, s.n, s.k, np, w.shift);
    }
    uint8_t *a = static_cast<uint8_t *>(grab(s.m * s.k));
    for (size_t i = 0; i < s.m * s.k; ++i) a[i] = static_cast<uint8_t>((i * 37) % 255);
    float *bias = static_cast<float *>(grab(np * 4));
    float *out = static_cast<float *>(grab(s.m * np * 4));
    const float unq = 0.000123f;

    auto time = [&](const char *name, auto run) {
      double best = 1e30;
      for (int rep = 0; rep < 5; ++rep) {
        const auto t0 = std::chrono::steady_clock::now();
        for (Weight &w : weights) run(w);
        const double s_ = std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count();
        if (s_ < best) best = s_;
      }
      std::printf("%-18s m=%-3zu k=%-5zu n=%-5zu %-12s %7.2f MMAC/ms-ish %8.1f us/call\n", s.what, s.m, s.k, s.n,
                  name, double(s.m) * s.k * np * copies / best / 1e9, best / copies * 1e6);
    };
    time("gemmology", [&](Weight &w) {
      gemmology::Shift::Multiply<Arch>(a, w.packed, s.m, s.k, np,
                                       gemmology::callbacks::UnquantizeAndAddBiasAndWrite(unq, bias, out));
    });
    time("ours-0", [&](Weight &w) { shifted::multiply<0>(a, w.packed, w.shift, s.m, s.k, s.n, unq, bias, out); });
    time("ours-512", [&](Weight &w) { shifted::multiply<512>(a, w.packed, w.shift, s.m, s.k, s.n, unq, bias, out); });
    time("ours-1536", [&](Weight &w) { shifted::multiply<1536>(a, w.packed, w.shift, s.m, s.k, s.n, unq, bias, out); });
    time("ours-4096", [&](Weight &w) { shifted::multiply<4096>(a, w.packed, w.shift, s.m, s.k, s.n, unq, bias, out); });
    // Four threads splitting the columns, spawned per call: an upper bound on what a pool gives.
    if (np >= 1024) time("ours-1536x4", [&](Weight &w) {
      std::vector<std::thread> pool;
      const size_t part = np / 4;
      std::vector<float> scratch(s.m * part * 4);
      for (size_t t = 0; t < 4; ++t)
        pool.emplace_back([&, t] {
          shifted::multiply<1536>(a, w.packed + t * part * s.k, w.shift + t * part, s.m, s.k, part, unq,
                                  bias + t * part, scratch.data() + t * s.m * part);
        });
      for (auto &th : pool) th.join();
    });
    for (Weight &w : weights) {
      std::free(w.packed);
      std::free(w.shift);
    }
    std::free(src), std::free(a), std::free(bias), std::free(out);
    std::fflush(stdout);
  }
}
