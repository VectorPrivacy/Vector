//! Dynamic transformer execution and greedy decoding.
//!
//! Assembles the ops into the Bergamot architecture for arbitrary input: a
//! 6-layer transformer **encoder** (bidirectional self-attention + FFN) runs
//! once; a 4-layer **SSRU decoder** (recurrent cell + cross-attention + FFN)
//! runs per step, carrying one cell-state vector per layer. Greedy decoding
//! argmaxes the tied output projection each step until EOS.
//!
//! All GEMMs go through the shifted int8 affine ([`Weights::affine`]); the clean
//! float parts (layernorm, softmax, attention, elementwise) use [`crate::ops`].
//! Greedy decoding is single-sentence; [`Engine::encode_batch`] adds a padded,
//! mask-attention batched encoder for translating a block of sentences together.

use std::cell::RefCell;
use std::f32::consts::FRAC_PI_2;

use crate::ops;
use crate::shortlist::Shortlist;
use crate::spm::SpmVocab;
use crate::weights::{Config, Weights};

/// Layer-norm epsilon (layers/generic.h:463).
const EPS: f32 = 1e-6;

/// The translation engine: model weights + source/target vocabularies.
pub struct Engine {
    weights: Weights,
    src_vocab: SpmVocab,
    trg_vocab: SpmVocab,
    config: Config,
    /// Sinusoidal positional-encoding frequencies and offsets, length `dim`.
    positional_encoding_freq: Vec<f32>,
    positional_encoding_offs: Vec<f32>,
    /// Optional lexical shortlist restricting the output vocabulary per sentence.
    shortlist: Option<Shortlist>,
    /// Whether source and target share a vocabulary (affects shortlist candidates).
    shared_vocab: bool,
    /// Worker-thread count for the data-parallel batch path (feature `threads`).
    /// `1` = serial. Set via [`Engine::with_threads`]; the weights are shared, so
    /// more workers cost only per-thread activation scratch, not more model copies.
    #[cfg(feature = "threads")]
    threads: usize,
}

// The engine holds only immutable state after load (weights are packed once and
// read-only; all per-call scratch is thread-local), so it is `Sync` and can be
// shared by reference across the data-parallel workers. Assert it at compile time
// so a future field with interior mutability can't silently break the invariant.
#[cfg(feature = "threads")]
const _: fn() = || {
    fn assert_sync<T: Sync>() {}
    assert_sync::<Engine>();
};

thread_local! {
    /// Per-thread full-vocab logits buffer for the batched projection, so each decode
    /// step doesn't allocate a fresh `[active, vocab]` vector. Thread-local (not an
    /// `Engine` field) so one `Engine` can be shared across worker threads (feature
    /// `threads`) while each thread reuses its own buffer with no contention.
    static LOGITS_SCRATCH: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
}

/// Per-sentence wall-clock timing from [`Engine::translate_timed`], in the spans
/// the perf harness reports: encode, time-to-first-token, and full decode.
pub struct Timing {
    /// Source tokenization + encoder pass.
    pub encode_ms: f64,
    /// Decode time to the first emitted token (excludes encode). TTFT is
    /// `encode_ms + first_token_ms`.
    pub first_token_ms: f64,
    /// Total greedy-loop time.
    pub decode_ms: f64,
    /// Tokens generated (excludes the terminal EOS).
    pub out_tokens: usize,
}

/// Per-block wall-clock timing from [`Engine::translate_batch_timed`].
pub struct BlockTiming {
    /// Batched encode of the whole block.
    pub encode_ms: f64,
    /// Decode time to the block's first token (excludes encode).
    pub first_token_ms: f64,
    /// Total batched decode-loop time for the block.
    pub decode_ms: f64,
    /// Sentences in the block.
    pub sentences: usize,
    /// Total source tokens across the block (spm subwords + EOS per sentence).
    pub src_tokens: usize,
    /// Total tokens generated across the block (excludes EOS).
    pub tokens: usize,
}

/// A phase boundary reported by [`Engine::translate_batch_phased`], so a host
/// without a usable `Instant` (wasm32, where `std::time::Instant` panics) can
/// time each phase itself with its own clock (`performance.now()`). The callback
/// fires at the same boundaries the native `--timing` path measures with
/// `Instant`, so host-timed spans line up with the native ones:
///
/// - [`Phase::EncodeStart`] — before the batched encode.
/// - [`Phase::DecodeStart`] — encode done, before the decode loop (this is the
///   encode/decode split; the decode span includes cross-attention K/V prep, as
///   in [`Engine::translate_batch_timed`]).
/// - [`Phase::FirstToken`] — the first decode step has emitted; the host's
///   `DecodeStart → FirstToken` gap is the block's first-token latency.
/// - [`Phase::DecodeEnd`] — the decode loop finished.
///
/// This exists only to move the *clock* to the host; it computes no durations and
/// touches no math, so the native `Instant`-based `--timing` path is unaffected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    EncodeStart,
    DecodeStart,
    FirstToken,
    DecodeEnd,
}

/// Token counts for one block from [`Engine::translate_batch_phased`] — the
/// numerators/denominators the host needs to turn its own phase timings into
/// words/s, TTFT, and decode tok/s (the host supplies the durations).
pub struct BlockCounts {
    /// Sentences in the block.
    pub sentences: usize,
    /// Total source tokens across the block (spm subwords + EOS per sentence).
    pub src_tokens: usize,
    /// Total tokens generated across the block (excludes EOS).
    pub tokens: usize,
}

/// Acceptance probe for speculative decoding (notes/21), one sentence.
///
/// The probe runs **ordinary full-vocab greedy** — the shortlist never decides a
/// token — and at each decode step records whether the full-vocab argmax lies in
/// the sentence's shortlist candidate set. Because the full argmax, when it is a
/// candidate, is also the argmax over the candidate subset, an in-set step is
/// exactly a step a shortlist *draft* would have guessed correctly (invariant 4 in
/// the note). So `hits` is the raw signal the speculative-speedup model is built
/// from: the acceptance rate is the mean of `hits`, and the run-length structure
/// of consecutive `true`s predicts average tokens accepted per verify round for a
/// given guess length K. No speculative code runs here; this only measures the
/// ceiling before any is written.
pub struct AcceptanceProbe {
    /// One entry per emitted decode step, in order, **including** the terminal EOS
    /// step: `true` when the full-vocab argmax at that step is in the sentence's
    /// shortlist candidate set (a token the draft would have guessed right),
    /// `false` when it is not (a mismatch the full-vocab verifier must correct).
    pub hits: Vec<bool>,
    /// The shortlist candidate-set size for this sentence — the number of columns a
    /// draft projection would stream, i.e. the draft cost knob (S in the note).
    pub candidate_count: usize,
}

/// One source or target token with its span in the relevant string.
///
/// Offsets are **UTF-16 code-unit** offsets (DOM string space), so a JS HTML
/// layer can slice the string directly without re-encoding. Source-token spans
/// index into [`Aligned::source_normalized`]; target-token spans index into
/// [`Aligned::target_text`]. See [`Engine::translate_aligned`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    /// Vocabulary id.
    pub id: u32,
    /// Start offset (UTF-16 code units), inclusive.
    pub begin: usize,
    /// End offset (UTF-16 code units), exclusive.
    pub end: usize,
}

/// One translated sentence plus everything a tag-transfer (HTML) layer needs to
/// move inline tags from source to target: token spans on both sides and the
/// per-target-token soft alignment over the source.
///
/// Additive to the plain-text path — [`Engine::translate`] / `translate_long`
/// are untouched; this is produced only when a caller asks for it via
/// [`Engine::translate_aligned`].
#[derive(Clone, Debug)]
pub struct Aligned {
    /// Detokenized target string, byte-identical to [`Engine::translate`].
    pub target_text: String,
    /// Source tokens in order, **including** the trailing EOS (a zero-length span
    /// at the end of `source_normalized`). Spans index into `source_normalized`.
    pub source_tokens: Vec<Token>,
    /// Target tokens in order, **including** the terminal EOS (a zero-length span
    /// at the end of `target_text`). Spans index into `target_text`.
    pub target_tokens: Vec<Token>,
    /// Soft alignment `[trg tok][src tok]` = P(src | trg), head 0 of the last
    /// decoder layer's cross-attention — exactly marian's `SoftAlignment`. Row
    /// `t` corresponds to `target_tokens[t]`; row length == `source_tokens.len()`
    /// (including the source EOS column). `alignments.len() ==
    /// target_tokens.len()`.
    pub alignments: Vec<Vec<f32>>,
    /// The SPM-normalized source text the source spans index into. For the en-fr
    /// vocab the charsmap is **non-identity** (NFKC-style: ligatures, full-width
    /// forms, combining marks, `<0xA0>` whitespace are rewritten), so this differs
    /// from the raw input; it is returned so the caller resolves source spans
    /// without re-implementing normalization.
    pub source_normalized: String,
}

/// Encoder output for a batch of sentences: `[batch, seq, dim]` row-major, padded
/// to `seq` = the batch's max source length. `lens[b]` is sentence `b`'s true
/// length, so callers ignore the pad rows.
pub struct BatchedContext {
    pub data: Vec<f32>,
    pub batch: usize,
    pub seq: usize,
    pub dim: usize,
    pub lens: Vec<usize>,
}

impl BatchedContext {
    /// Valid (unpadded) encoder rows for sentence `b`: `[lens[b], dim]`.
    pub fn sentence(&self, b: usize) -> &[f32] {
        let stride = self.seq * self.dim;
        &self.data[b * stride..b * stride + self.lens[b] * self.dim]
    }
}

impl Engine {
    /// Build from a model file and the source/target `.spm` vocabularies. For
    /// most pairs the two vocab paths are identical; for CJK they differ.
    pub fn load(
        model_path: impl AsRef<std::path::Path>,
        src_vocab_path: impl AsRef<std::path::Path>,
        trg_vocab_path: impl AsRef<std::path::Path>,
    ) -> Result<Engine, String> {
        let shared = src_vocab_path.as_ref() == trg_vocab_path.as_ref();
        let weights = Weights::load(model_path)?;
        let src_vocab = SpmVocab::load(src_vocab_path).map_err(|e| e.to_string())?;
        let trg_vocab = SpmVocab::load(trg_vocab_path).map_err(|e| e.to_string())?;
        let mut engine = Engine::new(weights, src_vocab, trg_vocab);
        engine.shared_vocab = shared;
        Ok(engine)
    }

    /// Like [`Engine::load`] but memory-maps the model file (feature `mmap`, on
    /// under `fast`): weight tensors are views into the mapping rather than owned
    /// heap copies.
    #[cfg(feature = "mmap")]
    pub fn load_mmapped(
        model_path: impl AsRef<std::path::Path>,
        src_vocab_path: impl AsRef<std::path::Path>,
        trg_vocab_path: impl AsRef<std::path::Path>,
    ) -> Result<Engine, String> {
        let shared = src_vocab_path.as_ref() == trg_vocab_path.as_ref();
        let weights = Weights::load_mmapped(model_path)?;
        let src_vocab = SpmVocab::load(src_vocab_path).map_err(|e| e.to_string())?;
        let trg_vocab = SpmVocab::load(trg_vocab_path).map_err(|e| e.to_string())?;
        let mut engine = Engine::new(weights, src_vocab, trg_vocab);
        engine.shared_vocab = shared;
        Ok(engine)
    }

    /// Like [`Engine::load`] but builds from in-memory buffers instead of file
    /// paths: the model and both `.spm` vocabularies are parsed from bytes and the
    /// weight tensors copied to owned heap storage, so the engine borrows nothing
    /// from the passed slices. This is the byte-path entry the wasm build uses,
    /// where the host supplies the model/vocab bytes rather than a filesystem.
    ///
    /// Pass the same slice (or byte-identical content) for `src_vocab` and
    /// `trg_vocab` on shared-vocab pairs; distinct buffers for split-vocab (CJK).
    pub fn from_bytes(model: &[u8], src_vocab: &[u8], trg_vocab: &[u8]) -> Result<Engine, String> {
        let shared = src_vocab == trg_vocab;
        let weights = Weights::from_bytes(model)?;
        let src_vocab = SpmVocab::from_bytes(src_vocab);
        let trg_vocab = SpmVocab::from_bytes(trg_vocab);
        let mut engine = Engine::new(weights, src_vocab, trg_vocab);
        engine.shared_vocab = shared;
        Ok(engine)
    }

    /// Attach a lexical shortlist so decoding restricts the output vocabulary to
    /// the per-sentence candidate set (required for exact reference parity).
    pub fn with_shortlist(mut self, shortlist: Shortlist) -> Engine {
        self.shortlist = Some(shortlist);
        self
    }

    /// Like [`Engine::with_shortlist`] but parses the shortlist from an in-memory
    /// buffer ([`Shortlist::from_bytes`]) — the byte-path counterpart for the wasm
    /// build, where the host supplies the shortlist bytes.
    pub fn with_shortlist_bytes(self, shortlist: &[u8]) -> Engine {
        self.with_shortlist(Shortlist::from_bytes(shortlist))
    }

    pub fn new(weights: Weights, src_vocab: SpmVocab, trg_vocab: SpmVocab) -> Engine {
        let config = weights.config();
        let d = config.dim_emb;
        let t = d / 2;
        // Positional encoding, rotor form (transformer.h:95):
        //   PE(pos)[c] = sin(pos*freq[c] + offs[c])
        let mut positional_encoding_freq = vec![0.0f32; d];
        let mut positional_encoding_offs = vec![0.0f32; d];
        for c in 0..d {
            positional_encoding_freq[c] = 1e-4f32.powf((c % t) as f32 / (t as f32 - 1.0));
            positional_encoding_offs[c] = (c / t) as f32 * FRAC_PI_2;
        }
        Engine {
            weights,
            src_vocab,
            trg_vocab,
            config,
            positional_encoding_freq,
            positional_encoding_offs,
            shortlist: None,
            shared_vocab: true,
            #[cfg(feature = "threads")]
            threads: 1,
        }
    }

    /// Set the worker-thread count for the data-parallel batch path
    /// ([`translate_batch`](Engine::translate_batch) / [`greedy_batch`](Engine::greedy_batch)).
    /// `0` auto-detects the machine's parallelism; `1` keeps it serial. The weights
    /// are shared across workers, so this trades cores for throughput at the cost of
    /// only per-thread activation scratch — no extra copy of the model.
    ///
    /// Only present under the `threads` feature. Per-sentence output is identical to
    /// the serial path regardless of thread count (the batch is partitioned into
    /// independent sentences), so this never changes a translation.
    #[cfg(feature = "threads")]
    pub fn with_threads(mut self, n: usize) -> Engine {
        self.threads = match n {
            0 => std::thread::available_parallelism()
                .map(|v| v.get())
                .unwrap_or(1),
            n => n,
        };
        self
    }

    /// Expose source tokenization for debugging.
    pub fn src_ids(&self, text: &str) -> Vec<u32> {
        self.src_vocab.encode_with_eos(text)
    }

    /// Tokenize `text`, run greedy decoding, and detokenize the result.
    ///
    /// This is the raw single-sequence path: `text` is fed to the decoder whole,
    /// so input longer than the model's context window truncates (the decoder
    /// emits EOS early — see `tests/translate.rs`). For long or multi-sentence
    /// input use [`translate_long`](Engine::translate_long), which segments first.
    pub fn translate(&self, text: &str) -> String {
        let src_ids = self.src_vocab.encode_with_eos(text);
        let out_ids = self.greedy(&src_ids);
        self.trg_vocab.decode(&out_ids)
    }

    /// Translate long `text` by splitting it into sentences with `seg` and
    /// translating each within the model's context window, then rejoining with the
    /// original inter-sentence whitespace ([`segment::reassemble`]).
    ///
    /// Each sentence is decoded independently — no context is shared across
    /// sentences. Piped/stdin input can't assume adjacent sentences are related;
    /// a batched document-level translator that exploits cross-sentence context is
    /// future work. A sentence that already fits the window (the common case) is
    /// translated byte-for-byte as [`translate`](Engine::translate) would; only a
    /// single sentence exceeding the window is hard-wrapped (see
    /// [`translate_within_window`](Engine::translate_within_window)).
    ///
    /// [`segment::reassemble`]: crate::segment::reassemble
    pub fn translate_segmented(&self, text: &str, seg: &dyn crate::segment::Segmenter) -> String {
        let spans = seg.sentences(text);
        let outputs: Vec<String> = spans
            .iter()
            .map(|s| self.translate_within_window(s.of(text)))
            .collect();
        crate::segment::reassemble(text, &spans, &outputs)
    }

    /// Translate long `text`, segmented by [`BasicSegmenter`](crate::segment::BasicSegmenter).
    pub fn translate_long(&self, text: &str) -> String {
        self.translate_segmented(text, &crate::segment::BasicSegmenter)
    }

    /// Translate one sentence assumed to be a single unit. If it fits the context
    /// window it is translated whole (identical to [`translate`](Engine::translate));
    /// otherwise it is hard-wrapped into window-sized token slices whose
    /// translations are concatenated — accepting a seam. Marian does the same
    /// (`max-length-break` wrapping); a single sentence over ~127 tokens is rare.
    fn translate_within_window(&self, sentence: &str) -> String {
        let mut ids = self.src_vocab.encode(sentence);
        let eos = self.src_vocab.eos_id();
        if ids.len() <= crate::segment::MAX_SOURCE_TOKENS {
            ids.push(eos);
            return self.trg_vocab.decode(&self.greedy(&ids));
        }
        let mut out = String::new();
        for slice in ids.chunks(crate::segment::MAX_SOURCE_TOKENS) {
            let mut piece = slice.to_vec();
            piece.push(eos);
            out.push_str(&self.trg_vocab.decode(&self.greedy(&piece)));
        }
        out
    }

    /// Like [`translate`], but returns wall-clock [`Timing`] for the perf harness
    /// (`--timing`). Mirrors [`greedy`] with `Instant` markers around encode and
    /// the decode loop; the small duplication keeps timing out of the hot path.
    pub fn translate_timed(&self, text: &str) -> (String, Timing) {
        use std::time::Instant;
        let d = self.config.dim_emb;
        let src_ids = self.src_vocab.encode_with_eos(text);
        let seq = src_ids.len();

        let t_enc = Instant::now();
        let context = self.encode(&src_ids);
        let encode_ms = t_enc.elapsed().as_secs_f64() * 1e3;

        let eos = self.trg_vocab.eos_id();
        let mut cells = vec![vec![0.0f32; d]; self.config.dec_depth + 1];
        let max_len = ((2.0 * seq as f32).ceil() as usize + 4).min(256);
        let candidates = self
            .shortlist
            .as_ref()
            .map(|s| s.candidates(&src_ids, self.shared_vocab));

        let t_dec = Instant::now();
        let mut first_token_ms = 0.0;
        let mut out = Vec::new();
        let mut prev = eos;
        for step in 0..max_len {
            let top = self.decode_step(prev, step, &context, seq, &mut cells);
            let next = self.project_argmax(&top, candidates.as_deref());
            if step == 0 {
                first_token_ms = t_dec.elapsed().as_secs_f64() * 1e3;
            }
            if next == eos {
                break;
            }
            out.push(next);
            prev = next;
        }
        let decode_ms = t_dec.elapsed().as_secs_f64() * 1e3;
        let timing = Timing {
            encode_ms,
            first_token_ms,
            decode_ms,
            out_tokens: out.len(),
        };
        (self.trg_vocab.decode(&out), timing)
    }

    /// Greedy decode: encode the source, then argmax the tied projection each
    /// step, carrying SSRU cell state, until EOS or the length cap.
    pub fn greedy(&self, src_ids: &[u32]) -> Vec<u32> {
        self.greedy_scored(src_ids).0
    }

    /// Like [`translate`](Engine::translate), with the mean log-probability the model gave each
    /// token it chose, end of sentence included: how sure it was of the whole.
    pub fn translate_scored(&self, text: &str) -> (String, f32) {
        let src_ids = self.src_vocab.encode_with_eos(text);
        let (out_ids, score) = self.greedy_scored(&src_ids);
        (self.trg_vocab.decode(&out_ids), score)
    }

    /// [`greedy`](Engine::greedy), with the mean log-probability of the tokens chosen. The
    /// shortlist's output rows are gathered once per sentence, not once per step.
    pub fn greedy_scored(&self, src_ids: &[u32]) -> (Vec<u32>, f32) {
        let d = self.config.dim_emb;
        let seq = src_ids.len();
        let context = self.encode(src_ids);
        let eos = self.trg_vocab.eos_id();

        // One SSRU cell-state vector per decoder layer (1-based index; slot 0 unused).
        let mut cells = vec![vec![0.0f32; d]; self.config.dec_depth + 1];

        // max output length = ceil(factor * src_len), capped (config max-length-factor 2.0).
        let max_len = ((2.0 * seq as f32).ceil() as usize + 4).min(256);

        // The shortlist candidate set is per-sentence — computed once. Split
        // vocabs (CJK) pass `shared = false`, so source token ids are not copied
        // into the target candidate set; the lexical translations still are.
        let candidates = self
            .shortlist
            .as_ref()
            .map(|s| s.candidates(src_ids, self.shared_vocab));

        let restricted = candidates.as_deref().and_then(|c| self.restrict(c));
        let mut out = Vec::new();
        let mut logp = 0f32;
        let mut prev = eos; // Seeded with EOS, but `embed_into` discards the embedding at
                            // position 0 (marian zero-pads the shifted target embeddings there), so
                            // the seed id only matters from step 1 on.
        for step in 0..max_len {
            let top = self.decode_step(prev, step, &context, seq, &mut cells);
            let (next, lp) = match &restricted {
                Some(r) => self.project_restricted(&top, r),
                None => {
                    let logits = self.project(&top);
                    let next = match candidates.as_deref() {
                        Some(c) => argmax_restricted(&logits, c),
                        None => argmax(&logits),
                    };
                    let lse = match candidates.as_deref() {
                        Some(c) => log_sum_exp(c.iter().map(|&i| logits[i as usize])),
                        None => log_sum_exp(logits.iter().copied()),
                    };
                    (next, logits[next as usize] - lse)
                }
            };
            logp += lp;
            if next == eos {
                return (out, logp / (step + 1) as f32);
            }
            out.push(next);
            prev = next;
        }
        let n = out.len().max(1) as f32;
        (out, logp / n)
    }

    /// The int8 output projection's rows and prepared bias for one sentence's shortlist, or
    /// `None` for a model without an int8 projection.
    fn restrict(&self, candidates: &[u32]) -> Option<Restricted> {
        let qwemb = self.weights.output_wemb_qmult()?;
        let d = self.config.dim_emb;
        let n = candidates.len();
        let qa = self.weights.output_qa();
        let unquant = 1.0 / (qa * qwemb);
        let bias_full = self
            .weights
            .f32("decoder_ff_logit_out_b")
            .unwrap_or_else(|| vec![0.0; self.weights.output_vocab()]);
        let mut b = vec![0i8; n * d];
        let mut raw_bias = vec![0.0f32; n];
        for (j, &c) in candidates.iter().enumerate() {
            self.weights.output_wemb_int8_row(c, &mut b[j * d..(j + 1) * d]);
            raw_bias[j] = bias_full[c as usize];
        }
        let bias = ops::prepare_bias(&b, n, d, &raw_bias, unquant);
        #[cfg(fast_gemm)]
        let packed = crate::gemm::PreparedB::new(&b, n, d);
        Some(Restricted {
            candidates: candidates.to_vec(),
            b,
            bias,
            unquant,
            qa,
            #[cfg(fast_gemm)]
            packed,
        })
    }

    /// The best candidate for decoder state `h` and its log-probability among the candidates;
    /// the same choice as [`project_int8`](Engine::project_int8).
    fn project_restricted(&self, h: &[f32], r: &Restricted) -> (u32, f32) {
        let d = self.config.dim_emb;
        let n = r.candidates.len();
        let a = ops::prepare_a(h, r.qa);
        #[cfg(fast_gemm)]
        let logits = match &r.packed {
            Some(p) => p.matmul(&a, 1, r.unquant, &r.bias),
            None => ops::intgemm_affine(&a, 1, d, &r.b, n, r.unquant, &r.bias),
        };
        #[cfg(not(fast_gemm))]
        let logits = ops::intgemm_affine(&a, 1, d, &r.b, n, r.unquant, &r.bias);
        let mut best = 0usize;
        for j in 1..n {
            if logits[j] > logits[best] {
                best = j;
            }
        }
        (r.candidates[best], logits[best] - log_sum_exp(logits.iter().copied()))
    }

    /// Acceptance probe for shortlist-as-draft speculative decoding (notes/21).
    /// Decodes `src_ids` with **full-vocab greedy** — identical token
    /// choices to [`greedy`] on a shortlist-free engine — and returns, per step,
    /// whether that step's full-vocab argmax is in the sentence's shortlist
    /// candidate set (see [`AcceptanceProbe`]). This measures the speculative
    /// speedup ceiling without writing any speculative code.
    ///
    /// Requires a shortlist to be attached (it is the candidate set we test the
    /// argmax against); returns `None` when none is. The shortlist here is only a
    /// *membership oracle* — it never restricts the argmax, so the decoded path is
    /// plain full-vocab greedy regardless of whether one is attached.
    pub fn acceptance_probe(&self, src_ids: &[u32]) -> Option<AcceptanceProbe> {
        let shortlist = self.shortlist.as_ref()?;
        let d = self.config.dim_emb;
        let seq = src_ids.len();
        let context = self.encode(src_ids);
        let eos = self.trg_vocab.eos_id();

        let mut cells = vec![vec![0.0f32; d]; self.config.dec_depth + 1];
        let max_len = ((2.0 * seq as f32).ceil() as usize + 4).min(256);

        // The candidate set is per-sentence and fixed for the whole decode.
        let cand_set = shortlist.candidate_set(src_ids, self.shared_vocab);
        let candidate_count = cand_set.len();

        let mut hits = Vec::new();
        let mut prev = eos; // Seeded with EOS, but `embed_into` discards the embedding at
                            // position 0 (marian zero-pads the shifted target embeddings there), so
                            // the seed id only matters from step 1 on. Same as `greedy`.
        for step in 0..max_len {
            let top = self.decode_step(prev, step, &context, seq, &mut cells);
            // Full-vocab argmax — the shortlist does NOT decide the token here.
            let next = argmax(&self.project(&top));
            hits.push(cand_set.contains(&next));
            if next == eos {
                break;
            }
            prev = next;
        }
        Some(AcceptanceProbe {
            hits,
            candidate_count,
        })
    }

    /// Speculative greedy decode (notes/21): use the lexical shortlist as a cheap
    /// *draft* and the full-vocab projection as the *verifier*. Each round drafts
    /// up to `k` tokens autoregressively with the shortlisted projection (small
    /// candidate set → cheap), then verifies all `k` at once with **one** full-vocab
    /// projection over the saved hidden vectors (the expensive ~17 MB weight haul is
    /// streamed once per round instead of once per token), and keeps the longest
    /// prefix the full model agrees with plus one correction.
    ///
    /// **Output ids are byte-identical to full-vocab [`greedy`]** (shortlist off)
    /// by construction: every emitted token is the full-vocab argmax `fs[j]`, never
    /// the draft guess. The draft only decides *how far* to speculate each round, so
    /// the shortlist affects speed alone — it can never change the output, even if
    /// its int8 projection path disagrees numerically with the full one (that only
    /// lowers the acceptance rate). Requires a shortlist; with none attached it is
    /// exactly [`greedy`] (which is then full-vocab).
    ///
    /// The decoder layers still run once per drafted position (they are cheap and
    /// bandwidth-light); the win is collapsing `k` full-vocab projection hauls into
    /// one. `k` is the guess length.
    ///
    /// **Measured, this is a throughput regression at every `k` tried** (en-ru base,
    /// one thread: 0.91× at k=2, 0.86× at k=4, against full-vocab greedy) — the extra
    /// draft steps cost more than the collapsed projection hauls save. It is kept
    /// because it is proven byte-identical to [`greedy`] and the tradeoff may flip on
    /// other hardware, but nothing enables it by default. See the NEGATIVE RESULT
    /// section of notes/21.
    pub fn greedy_speculative(&self, src_ids: &[u32], k: usize) -> Vec<u32> {
        assert!(k >= 1, "guess length k must be >= 1");
        let Some(shortlist) = self.shortlist.as_ref() else {
            // No draft available — plain full-vocab greedy (the reference itself).
            return self.greedy(src_ids);
        };
        let d = self.config.dim_emb;
        let seq = src_ids.len();
        let context = self.encode(src_ids);
        let eos = self.trg_vocab.eos_id();
        let cands = shortlist.candidates(src_ids, self.shared_vocab);

        let mut cells = vec![vec![0.0f32; d]; self.config.dec_depth + 1];
        let max_len = ((2.0 * seq as f32).ceil() as usize + 4).min(256);

        let mut out: Vec<u32> = Vec::new();
        let mut carried = eos; // decoder is seeded with EOS, as in `greedy`
        let mut pos = 0usize; // next output position
        while pos < max_len {
            let kk = k.min(max_len - pos);

            // DRAFT: kk cheap autoregressive steps via the shortlisted projection.
            // Save each step's hidden vector `u` (verify reuses them — the layers are
            // not re-run) and a snapshot of the SSRU cell state (to roll back to).
            let mut us = vec![0.0f32; kk * d];
            let mut ds: Vec<u32> = Vec::with_capacity(kk);
            let mut snaps: Vec<Vec<Vec<f32>>> = Vec::with_capacity(kk);
            let mut in_tok = carried;
            for j in 0..kk {
                let u = self.decode_step(in_tok, pos + j, &context, seq, &mut cells);
                let dj = self.project_argmax(&u, Some(&cands));
                us[j * d..(j + 1) * d].copy_from_slice(&u);
                ds.push(dj);
                snaps.push(cells.clone());
                in_tok = dj;
            }

            // VERIFY: one full-vocab projection over all kk hidden vectors, argmax
            // per position. `fs[j]` is exactly what full-vocab greedy emits at this
            // position (same hidden vector, same projection as `greedy`).
            let fs = self.full_argmax_batch(&us, kk);

            // ACCEPT: everything up to the first draft/full disagreement matched the
            // full model; take that prefix plus the correction at the mismatch. With
            // no mismatch, the whole guess is accepted.
            let m = (0..kk).find(|&j| ds[j] != fs[j]).unwrap_or(kk);
            let accept_upto = if m < kk { m } else { kk - 1 };

            // Emit the accepted full-vocab tokens, stopping at EOS (excluded from
            // output, exactly like `greedy`). The state up to `accept_upto` was
            // computed consuming accepted tokens, so carrying it is valid.
            let mut done = false;
            for j in 0..=accept_upto {
                if fs[j] == eos {
                    done = true;
                    break;
                }
                out.push(fs[j]);
            }
            if done {
                break;
            }
            cells = std::mem::take(&mut snaps[accept_upto]);
            carried = fs[accept_upto];
            pos += accept_upto + 1;
        }
        out
    }

    /// Full-vocab argmax for `m` stacked decoder tops `us` `[m, dim]`, in one batched
    /// projection (the verify haul of [`greedy_speculative`]). Per-row argmax equals
    /// [`project_argmax`]`(u, None)`, so each `fs[j]` matches full-vocab [`greedy`].
    fn full_argmax_batch(&self, us: &[f32], m: usize) -> Vec<u32> {
        let vocab = self.weights.output_vocab();
        let mut fs = Vec::with_capacity(m);
        LOGITS_SCRATCH.with_borrow_mut(|logits| {
            self.weights.full_logits_batch_into(us, m, logits);
            for i in 0..m {
                fs.push(argmax(&logits[i * vocab..(i + 1) * vocab]));
            }
        });
        fs
    }

    /// Translate one sentence and return token-level [`Aligned`] output for a
    /// tag-transfer (HTML) layer: source/target token spans plus the per-target
    /// soft alignment over the source (head 0, last decoder layer — marian's
    /// `SoftAlignment`).
    ///
    /// The target text is byte-identical to [`translate`](Engine::translate); the
    /// alignment rows are captured on a duplicate of the greedy loop so the plain
    /// hot path keeps no alignment branch. Like `translate`, this is the raw
    /// single-sequence path (no sentence segmentation): input past the model's
    /// context window truncates. For alignment over long/multi-sentence input, run
    /// this per segment as `translate_long` does for plain text.
    pub fn translate_aligned(&self, text: &str) -> Aligned {
        let d = self.config.dim_emb;
        let (source_normalized, src_offsets) = self.src_vocab.encode_with_offsets(text);
        // Source ids fed to the encoder = the encoded ids plus EOS, matching the
        // plain path (`encode_with_eos`). The EOS has no source span (zero-length
        // at end); the alignment rows include the EOS column.
        let eos_src = self.src_vocab.eos_id();
        let mut src_ids: Vec<u32> = src_offsets.iter().map(|(id, _)| *id).collect();
        src_ids.push(eos_src);
        let seq = src_ids.len();

        // Source tokens with UTF-16 offsets into `source_normalized`.
        let u16_src = Utf16Map::new(&source_normalized);
        let mut source_tokens: Vec<Token> = src_offsets
            .iter()
            .map(|(id, r)| Token {
                id: *id,
                begin: u16_src.at(r.start),
                end: u16_src.at(r.end),
            })
            .collect();
        let end16 = u16_src.at(source_normalized.len());
        source_tokens.push(Token {
            id: eos_src,
            begin: end16,
            end: end16,
        });

        let context = self.encode(&src_ids);
        let eos = self.trg_vocab.eos_id();
        let mut cells = vec![vec![0.0f32; d]; self.config.dec_depth + 1];
        let max_len = ((2.0 * seq as f32).ceil() as usize + 4).min(256);
        let candidates = self
            .shortlist
            .as_ref()
            .map(|s| s.candidates(&src_ids, self.shared_vocab));

        let mut out_ids = Vec::new();
        let mut alignments: Vec<Vec<f32>> = Vec::new();
        let mut prev = eos;
        for step in 0..max_len {
            let mut align_row = vec![0.0f32; seq];
            let top =
                self.decode_step_aligned(prev, step, &context, seq, &mut cells, &mut align_row);
            let next = self.project_argmax(&top, candidates.as_deref());
            // The alignment row is captured for the token emitted at this step;
            // marian includes the terminal EOS row too, so keep it.
            alignments.push(align_row);
            if next == eos {
                out_ids.push(eos);
                break;
            }
            out_ids.push(next);
            prev = next;
        }

        // Detokenize with per-target-token spans. `out_ids` carries the emitted
        // tokens plus (when it terminated) the EOS; decode ignores EOS text but
        // keeps its aligned slot, so target_tokens lines up with `alignments`.
        let (target_text, trg_ranges) = self.trg_vocab.decode_with_offsets(&out_ids);
        let u16_trg = Utf16Map::new(&target_text);
        let target_tokens: Vec<Token> = out_ids
            .iter()
            .zip(&trg_ranges)
            .map(|(&id, r)| Token {
                id,
                begin: u16_trg.at(r.start),
                end: u16_trg.at(r.end),
            })
            .collect();

        Aligned {
            target_text,
            source_tokens,
            target_tokens,
            alignments,
            source_normalized,
        }
    }

    /// One decoder step that also captures head 0 of the **last** decoder layer's
    /// cross-attention softmax into `align_row` (`[seq]`, P(src | this trg token)
    /// — marian's alignment). Mirrors [`decode_step`](Engine::decode_step)
    /// exactly; only the last layer's context block routes through the capturing
    /// [`multihead_capture`](Engine::multihead_capture), so the produced tokens
    /// are identical to the plain path.
    fn decode_step_aligned(
        &self,
        prev_id: u32,
        pos: usize,
        context: &[f32],
        seq: usize,
        cells: &mut [Vec<f32>],
        align_row: &mut [f32],
    ) -> Vec<f32> {
        let mut x = self.embed(&[prev_id], pos, Side::Target);
        let last = self.config.dec_depth;
        for layer in 1..=self.config.dec_depth {
            let p = format!("decoder_l{layer}");
            let cand = self.weights.affine(&format!("{p}_rnn_W"), &x, 1, None);
            let gate =
                self.weights
                    .affine(&format!("{p}_rnn_Wf"), &x, 1, Some(&format!("{p}_rnn_bf")));
            let c = ops::highway(&cells[layer], &cand, &gate);
            cells[layer] = c.clone();
            let h = ops::relu(&c);
            let x_self = self.postnorm(&h, &x, 1, &format!("{p}_rnn_ffn"));
            let attn = if layer == last {
                self.multihead_capture(&format!("{p}_context"), &x_self, context, 1, seq, align_row)
            } else {
                self.multihead(&format!("{p}_context"), &x_self, context, 1, seq)
            };
            let x_ctx = self.postnorm(&attn, &x_self, 1, &format!("{p}_context_Wo"));
            x = self.ffn(&format!("{p}_ffn"), &x_ctx, 1);
        }
        x
    }

    /// Pick the next token for each active row of one decode step, updating
    /// `done`/`out`/`prev`. `tops` is `[active.len(), dim]` — already compacted to
    /// the rows still decoding (the decoder body no longer computes finished
    /// rows), and `active[i]` is row `i`'s original batch index. When no shortlist
    /// is attached (the default), the full-vocab projection is batched across all
    /// active rows in one GEMM (streaming the vocab weight once per batch); with a
    /// shortlist, candidate sets differ per row, so it projects per row. Rows are
    /// independent, so the tokens are identical either way.
    fn select_active(
        &self,
        active: &[usize],
        tops: &[f32],
        cands: &[Option<Vec<u32>>],
        eos: u32,
        prev: &mut [u32],
        out: &mut [Vec<u32>],
        done: &mut [bool],
    ) {
        let d = self.config.dim_emb;
        let n = active.len();

        if self.shortlist.is_none() {
            let vocab = self.weights.output_vocab();
            LOGITS_SCRATCH.with_borrow_mut(|logits| {
                self.weights.full_logits_batch_into(tops, n, logits);
                for (i, &b) in active.iter().enumerate() {
                    let next = argmax(&logits[i * vocab..(i + 1) * vocab]);
                    if next == eos {
                        done[b] = true;
                    } else {
                        out[b].push(next);
                        prev[b] = next;
                    }
                }
            });
        } else {
            for (i, &b) in active.iter().enumerate() {
                let next = self.project_argmax(&tops[i * d..(i + 1) * d], cands[b].as_deref());
                if next == eos {
                    done[b] = true;
                } else {
                    out[b].push(next);
                    prev[b] = next;
                }
            }
        }
    }

    /// Project the decoder top and return the argmax token id. With a shortlist
    /// and a quantized `Wemb`, this runs the reference's int8 projection over the
    /// candidate columns (the `SelectColumnsB` path) for exact parity; otherwise
    /// it falls back to the full-vocab float projection.
    ///
    /// A float32 model always takes that fallback (it has no quant multiplier),
    /// which costs the full vocab but is numerically identical to gathering the
    /// candidate rows first: each logit is an independent dot product over `dim`.
    /// The int8 shortlist path, by contrast, genuinely differs from int8
    /// full-vocab — it re-derives the prepared bias from the gathered columns.
    fn project_argmax(&self, h: &[f32], candidates: Option<&[u32]>) -> u32 {
        match (candidates, self.weights.output_wemb_qmult()) {
            (Some(cands), Some(qwemb)) => self.project_int8(h, cands, qwemb),
            (Some(cands), None) => argmax_restricted(&self.project(h), cands),
            (None, _) => argmax(&self.project(h)),
        }
    }

    /// The int8 tied output projection restricted to `candidates`, matching the
    /// reference's `intgemmSelectColumnsB` + affine. Returns the best candidate's
    /// full-vocabulary id.
    fn project_int8(&self, h: &[f32], candidates: &[u32], qwemb: f32) -> u32 {
        let d = self.config.dim_emb;
        let n = candidates.len();
        // qA for the decoder-top activation feeding the tied projection.
        let qa = self.weights.output_qa();
        let unquant = 1.0 / (qa * qwemb);

        // Gather candidate embedding rows as the [N, K] weight (out of the packed
        // buffer when the raw copy has been freed), and their biases.
        let bias_full = self
            .weights
            .f32("decoder_ff_logit_out_b")
            .unwrap_or_else(|| vec![0.0; self.weights.output_vocab()]);
        let mut b_transposed = vec![0i8; n * d];
        let mut raw_bias = vec![0.0f32; n];
        for (j, &c) in candidates.iter().enumerate() {
            self.weights
                .output_wemb_int8_row(c, &mut b_transposed[j * d..(j + 1) * d]);
            raw_bias[j] = bias_full[c as usize];
        }
        let prepared = ops::prepare_bias(&b_transposed, n, d, &raw_bias, unquant);
        let a = ops::prepare_a(h, qa);
        let logits = ops::intgemm_affine(&a, 1, d, &b_transposed, n, unquant, &prepared);

        // argmax over candidates -> map back to the vocabulary id.
        let mut best = 0usize;
        for j in 1..n {
            if logits[j] > logits[best] {
                best = j;
            }
        }
        candidates[best]
    }

    // --- encoder -------------------------------------------------------------

    /// Run the encoder over the source ids, returning the context `[seq, dim]`.
    pub fn encode(&self, src_ids: &[u32]) -> Vec<f32> {
        let seq = src_ids.len();
        let mut x = self.embed(src_ids, 0, Side::Source);
        for layer in 1..=self.config.enc_depth {
            x = self.encoder_layer(layer, &x, seq);
        }
        x
    }

    fn encoder_layer(&self, layer: usize, x: &[f32], seq: usize) -> Vec<f32> {
        let p = format!("encoder_l{layer}");
        // Self-attention sublayer: LayerNorm(x + SelfAttn(x)).
        let attn = self.multihead(&format!("{p}_self"), x, x, seq, seq);
        let x = self.postnorm(&attn, x, seq, &format!("{p}_self_Wo"));
        // FFN sublayer.
        self.ffn(&format!("{p}_ffn"), &x, seq)
    }

    /// Batched encoder over a block of sentences (the production unit). Sentences
    /// are padded to the batch's max source length; padded key positions are
    /// masked out of self-attention, so each sentence's valid rows are computed
    /// exactly as if it were encoded alone. The affines and FFN/layernorm are
    /// per-row and run over `batch·seq` rows unchanged; only attention needs the
    /// padding mask.
    pub fn encode_batch(&self, sentences: &[Vec<u32>]) -> BatchedContext {
        let d = self.config.dim_emb;
        let batch = sentences.len();
        let seq = sentences.iter().map(Vec::len).max().unwrap_or(0);
        let lens: Vec<usize> = sentences.iter().map(Vec::len).collect();

        // Embed into [batch, seq, dim]; pad rows stay zero (masked in attention).
        let mut x = vec![0.0f32; batch * seq * d];
        for (b, ids) in sentences.iter().enumerate() {
            let base = b * seq * d;
            self.embed_into(ids, 0, Side::Source, &mut x[base..base + ids.len() * d]);
        }
        for layer in 1..=self.config.enc_depth {
            x = self.encoder_layer_batched(layer, &x, batch, seq, &lens);
        }
        BatchedContext {
            data: x,
            batch,
            seq,
            dim: d,
            lens,
        }
    }

    fn encoder_layer_batched(
        &self,
        layer: usize,
        x: &[f32],
        batch: usize,
        seq: usize,
        lens: &[usize],
    ) -> Vec<f32> {
        let p = format!("encoder_l{layer}");
        let rows = batch * seq;
        let attn = self.multihead_batched(&format!("{p}_self"), x, x, batch, seq, seq, lens);
        let x = self.postnorm(&attn, x, rows, &format!("{p}_self_Wo"));
        self.ffn(&format!("{p}_ffn"), &x, rows)
    }

    // --- decoder -------------------------------------------------------------

    /// One decoder step for the token `prev_id` at output position `pos`.
    /// Updates the per-layer SSRU cell states and returns the top output `[dim]`.
    pub fn decode_step(
        &self,
        prev_id: u32,
        pos: usize,
        context: &[f32],
        seq: usize,
        cells: &mut [Vec<f32>],
    ) -> Vec<f32> {
        let mut x = self.embed(&[prev_id], pos, Side::Target);
        for layer in 1..=self.config.dec_depth {
            let p = format!("decoder_l{layer}");
            // SSRU autoregressive sublayer.
            let cand = self.weights.affine(&format!("{p}_rnn_W"), &x, 1, None); // x̃ = u·W
            let gate =
                self.weights
                    .affine(&format!("{p}_rnn_Wf"), &x, 1, Some(&format!("{p}_rnn_bf"))); // f = u·Wf + bf
                                                                                          // c = σ(f)·c_prev + (1−σ(f))·x̃ ; h = ReLU(c)
            let c = ops::highway(&cells[layer], &cand, &gate);
            cells[layer] = c.clone();
            let h = ops::relu(&c);
            let x_self = self.postnorm(&h, &x, 1, &format!("{p}_rnn_ffn"));
            // Cross-attention to the encoder context.
            let attn = self.multihead(&format!("{p}_context"), &x_self, context, 1, seq);
            let x_ctx = self.postnorm(&attn, &x_self, 1, &format!("{p}_context_Wo"));
            // FFN.
            x = self.ffn(&format!("{p}_ffn"), &x_ctx, 1);
        }
        x
    }

    /// One batched decoder step over the **active** rows only. `active[i]` is the
    /// original batch index of the `i`-th still-decoding sentence; `prev[b]` /
    /// `cells[..][b·dim..]` are indexed by original batch id, so finished rows are
    /// simply skipped — the affines run at `m = active.len()`, not the full batch
    /// (finished sentences would otherwise cost redundant GEMM work every step).
    /// Cross-attention attends to each active sentence's own encoder context
    /// (`cross_kv`, indexed by original id, masked to its source length). Updates
    /// the active rows' SSRU cell state in place and returns the tops
    /// `[active.len(), dim]`. Decoder rows are independent (no decoder
    /// self-attention), so a row's output matches single-sentence decoding.
    ///
    /// `pos_of(i)` gives the output position of the `i`-th active row. In lockstep
    /// batched greedy that is the shared step for every row (`|_| step`); the
    /// speculative batch path passes each row's own position, since rows accept
    /// different numbers of tokens per round and drift apart.
    fn decode_step_batch(
        &self,
        active: &[usize],
        prev: &[u32],
        pos_of: impl Fn(usize) -> usize,
        ctx: &BatchedContext,
        cross_kv: &[(Vec<f32>, Vec<f32>)],
        cells: &mut [Vec<f32>],
    ) -> Vec<f32> {
        let d = self.config.dim_emb;
        let n = active.len();
        let mut x = vec![0.0f32; n * d];
        for (i, &b) in active.iter().enumerate() {
            self.embed_into(
                &[prev[b]],
                pos_of(i),
                Side::Target,
                &mut x[i * d..(i + 1) * d],
            );
        }
        for layer in 1..=self.config.dec_depth {
            let p = format!("decoder_l{layer}");
            let cand = self.weights.affine(&format!("{p}_rnn_W"), &x, n, None);
            let gate =
                self.weights
                    .affine(&format!("{p}_rnn_Wf"), &x, n, Some(&format!("{p}_rnn_bf")));
            // Gather the active rows' previous cell state, run the (elementwise)
            // highway/ReLU over the compacted [n, dim], then scatter c back.
            let mut cell_prev = vec![0.0f32; n * d];
            for (i, &b) in active.iter().enumerate() {
                cell_prev[i * d..(i + 1) * d].copy_from_slice(&cells[layer][b * d..(b + 1) * d]);
            }
            let c = ops::highway(&cell_prev, &cand, &gate);
            for (i, &b) in active.iter().enumerate() {
                cells[layer][b * d..(b + 1) * d].copy_from_slice(&c[i * d..(i + 1) * d]);
            }
            let h = ops::relu(&c);
            let x_self = self.postnorm(&h, &x, n, &format!("{p}_rnn_ffn"));
            // Cross-attention: one query per active row over its own context. K/V
            // are the per-layer cache (indexed by original batch id); Q is per-step.
            let (k, v) = &cross_kv[layer - 1];
            let attn = self.attend_cross(
                &format!("{p}_context"),
                &x_self,
                k,
                v,
                active,
                ctx.seq,
                &ctx.lens,
            );
            let x_ctx = self.postnorm(&attn, &x_self, n, &format!("{p}_context_Wo"));
            x = self.ffn(&format!("{p}_ffn"), &x_ctx, n);
        }
        x
    }

    /// Cross-attention for the active decoder rows: like [`attend_batched`] with
    /// one query per active row, but the cached K/V span the full batch, so row
    /// `i`'s query attends to `k`/`v` rows of its *original* batch id `active[i]`
    /// (masked to that sentence's source length). Returns `[active.len(), dim]`.
    #[allow(clippy::too_many_arguments)]
    fn attend_cross(
        &self,
        prefix: &str,
        q_in: &[f32],
        k: &[f32],
        v: &[f32],
        active: &[usize],
        kv_len: usize,
        kv_lens: &[usize],
    ) -> Vec<f32> {
        let d = self.config.dim_emb;
        let h = self.config.heads;
        let dk = d / h;
        let scale = 1.0 / (dk as f32).sqrt();
        let n = active.len();

        let q = self.weights.affine(
            &format!("{prefix}_Wq"),
            q_in,
            n,
            Some(&format!("{prefix}_bq")),
        );

        let mut joined = vec![0.0f32; n * d];
        let mut scores = vec![0.0f32; kv_len];
        for (i, &b) in active.iter().enumerate() {
            let klen = kv_lens[b];
            for head in 0..h {
                let off = head * dk;
                let qh = &q[i * d + off..i * d + off + dk];
                for j in 0..kv_len {
                    if j < klen {
                        let kh = &k[(b * kv_len + j) * d + off..(b * kv_len + j) * d + off + dk];
                        scores[j] = qh.iter().zip(kh).map(|(&a, &b)| a * b).sum::<f32>() * scale;
                    } else {
                        scores[j] = f32::NEG_INFINITY;
                    }
                }
                ops::softmax_in_place(&mut scores, 1, kv_len);
                let out = &mut joined[i * d + off..i * d + off + dk];
                for (j, &w) in scores.iter().enumerate() {
                    if w == 0.0 {
                        continue;
                    }
                    let vh = &v[(b * kv_len + j) * d + off..(b * kv_len + j) * d + off + dk];
                    for c in 0..dk {
                        out[c] += w * vh[c];
                    }
                }
            }
        }
        self.weights.affine(
            &format!("{prefix}_Wo"),
            &joined,
            n,
            Some(&format!("{prefix}_bo")),
        )
    }

    /// Precompute per-decoder-layer cross-attention K/V over the encoder context.
    /// The context is fixed for the whole decode, so `K = Wk·ctx` and `V = Wv·ctx`
    /// are constant across steps; projecting them once here (instead of every
    /// decode step) removes the largest redundant GEMM in the decoder. Indexed by
    /// `layer - 1`. Bit-identical to projecting per step — pure memoization.
    fn cross_attn_kv(&self, ctx: &BatchedContext) -> Vec<(Vec<f32>, Vec<f32>)> {
        (1..=self.config.dec_depth)
            .map(|layer| {
                self.project_kv(
                    &format!("decoder_l{layer}_context"),
                    &ctx.data,
                    ctx.batch * ctx.seq,
                )
            })
            .collect()
    }

    /// Greedy-decode a block of sentences together (batched encode + batched
    /// decode with per-row EOS). Returns each sentence's output token ids, in
    /// input order. Sentences that hit EOS or their length cap are kept in the
    /// batch and masked out (their tops ignored) until the whole block finishes.
    pub fn greedy_batch(&self, sentences: &[Vec<u32>]) -> Vec<Vec<u32>> {
        // Data-parallel path (feature `threads`): the sentences of a batch are
        // independent, so split them into contiguous chunks and translate the chunks
        // on separate worker threads that share `&self` (the weights are read-only;
        // each worker uses its own thread-local scratch). Concatenating in chunk
        // order preserves input order, and each sentence is still batched within its
        // chunk, so the tokens are bit-identical to the serial path.
        #[cfg(feature = "threads")]
        {
            if self.threads > 1 && sentences.len() > 1 {
                let n = self.threads.min(sentences.len());
                let chunk = sentences.len().div_ceil(n);
                let mut out: Vec<Vec<u32>> = Vec::with_capacity(sentences.len());
                std::thread::scope(|s| {
                    let handles: Vec<_> = sentences
                        .chunks(chunk)
                        .map(|c| s.spawn(move || self.greedy_batch_serial(c)))
                        .collect();
                    for h in handles {
                        out.extend(h.join().expect("greedy_batch worker panicked"));
                    }
                });
                return out;
            }
        }
        self.greedy_batch_serial(sentences)
    }

    /// Serial batched greedy decode of a block of sentences — one batched encode +
    /// batched decode with per-row EOS. [`greedy_batch`] calls this directly (serial
    /// build / `threads == 1`) or once per worker chunk (data-parallel).
    fn greedy_batch_serial(&self, sentences: &[Vec<u32>]) -> Vec<Vec<u32>> {
        let d = self.config.dim_emb;
        let batch = sentences.len();
        let ctx = self.encode_batch(sentences);
        let eos = self.trg_vocab.eos_id();

        let max_len: Vec<usize> = sentences
            .iter()
            .map(|s| ((2.0 * s.len() as f32).ceil() as usize + 4).min(256))
            .collect();
        let cap = max_len.iter().copied().max().unwrap_or(0);
        // Per-sentence shortlist candidate sets (None when no shortlist attached).
        let cands: Vec<Option<Vec<u32>>> = sentences
            .iter()
            .map(|s| {
                self.shortlist
                    .as_ref()
                    .map(|sl| sl.candidates(s, self.shared_vocab))
            })
            .collect();

        let mut cells = vec![vec![0.0f32; batch * d]; self.config.dec_depth + 1];
        let mut prev = vec![eos; batch];
        let mut out = vec![Vec::new(); batch];
        let mut done = vec![false; batch];
        let cross_kv = self.cross_attn_kv(&ctx);

        for step in 0..cap {
            let active = active_rows(&done, &max_len, step);
            if active.is_empty() {
                break;
            }
            let tops =
                self.decode_step_batch(&active, &prev, |_| step, &ctx, &cross_kv, &mut cells);
            self.select_active(&active, &tops, &cands, eos, &mut prev, &mut out, &mut done);
        }
        out
    }

    /// Batched speculative greedy decode (notes/21): the block analogue of
    /// [`greedy_speculative`]. Each sentence is an independent row with its own
    /// position, SSRU state, carried token and pending K-guess; one round drafts up
    /// to `k` tokens per live row (cheap shortlist projection), then **one shared
    /// full-vocab projection** verifies every live row's K positions at once, and
    /// each row independently accepts its own prefix + correction and re-guesses.
    /// Rows retire at EOS and the batch compacts (only live rows draft/verify), so a
    /// straggler at the ragged tail still gets multi-token-per-haul from its own
    /// guesses. There is no global rollback — one row's bad guess never touches
    /// another.
    ///
    /// **Output is byte-identical to batched full-vocab [`greedy_batch`]** (shortlist
    /// off) for every row, hence to serial [`greedy`]: emitted tokens are always the
    /// full-vocab argmax, the draft only sets speculation depth. Serial (single
    /// thread), matching the 1-thread comparison workload; requires a shortlist (with
    /// none attached it is exactly [`greedy_batch`]).
    pub fn greedy_batch_speculative(&self, sentences: &[Vec<u32>], k: usize) -> Vec<Vec<u32>> {
        assert!(k >= 1, "guess length k must be >= 1");
        let Some(shortlist) = self.shortlist.as_ref() else {
            return self.greedy_batch(sentences);
        };
        let d = self.config.dim_emb;
        let depth = self.config.dec_depth;
        let batch = sentences.len();
        let vocab = self.weights.output_vocab();
        let ctx = self.encode_batch(sentences);
        let eos = self.trg_vocab.eos_id();
        let cross_kv = self.cross_attn_kv(&ctx);

        let cands: Vec<Vec<u32>> = sentences
            .iter()
            .map(|s| shortlist.candidates(s, self.shared_vocab))
            .collect();
        let max_len: Vec<usize> = sentences
            .iter()
            .map(|s| ((2.0 * s.len() as f32).ceil() as usize + 4).min(256))
            .collect();

        // Per-row state, indexed by original batch id.
        let mut cells = vec![vec![0.0f32; batch * d]; depth + 1];
        let mut carried = vec![eos; batch]; // each row seeded with EOS
        let mut pos = vec![0usize; batch]; // next output position per row
        let mut out = vec![Vec::new(); batch];
        let mut done = vec![false; batch];

        loop {
            // Live rows: not finished and still within their length cap.
            let active: Vec<usize> = (0..batch)
                .filter(|&b| !done[b] && pos[b] < max_len[b])
                .collect();
            if active.is_empty() {
                break;
            }
            let n = active.len();
            // Per-row guess length this round (clamped to the row's remaining cap).
            let kk: Vec<usize> = active.iter().map(|&b| k.min(max_len[b] - pos[b])).collect();
            let kmax = kk.iter().copied().max().unwrap_or(0);

            // DRAFT: kmax sub-steps; at sub-step j only rows with kk > j draft. Save
            // each row's hidden vectors, draft tokens and per-step SSRU snapshots.
            let mut us_rows: Vec<Vec<f32>> = vec![Vec::new(); n];
            let mut ds_rows: Vec<Vec<u32>> = vec![Vec::new(); n];
            let mut snaps_rows: Vec<Vec<Vec<Vec<f32>>>> = vec![Vec::new(); n];
            let mut draft_prev = carried.clone(); // indexed by original id
            for j in 0..kmax {
                let sub: Vec<(usize, usize)> = active
                    .iter()
                    .enumerate()
                    .filter(|&(a, _)| j < kk[a])
                    .map(|(a, &b)| (a, b))
                    .collect();
                let sub_ids: Vec<usize> = sub.iter().map(|&(_, b)| b).collect();
                let tops = self.decode_step_batch(
                    &sub_ids,
                    &draft_prev,
                    |ii| pos[sub_ids[ii]] + j,
                    &ctx,
                    &cross_kv,
                    &mut cells,
                );
                for (ii, &(a, b)) in sub.iter().enumerate() {
                    let u = &tops[ii * d..(ii + 1) * d];
                    let dj = self.project_argmax(u, Some(&cands[b]));
                    us_rows[a].extend_from_slice(u);
                    ds_rows[a].push(dj);
                    let snap: Vec<Vec<f32>> = (0..=depth)
                        .map(|layer| cells[layer][b * d..(b + 1) * d].to_vec())
                        .collect();
                    snaps_rows[a].push(snap);
                    draft_prev[b] = dj;
                }
            }

            // VERIFY: one full-vocab projection over every live row's K positions
            // (Σ kk rows), the single expensive weight haul shared across the batch.
            let total: usize = kk.iter().sum();
            let mut verify_in = Vec::with_capacity(total * d);
            for a in 0..n {
                verify_in.extend_from_slice(&us_rows[a]);
            }
            let mut fs_rows: Vec<Vec<u32>> = vec![Vec::new(); n];
            LOGITS_SCRATCH.with_borrow_mut(|logits| {
                self.weights
                    .full_logits_batch_into(&verify_in, total, logits);
                let mut idx = 0;
                for a in 0..n {
                    for _ in 0..kk[a] {
                        fs_rows[a].push(argmax(&logits[idx * vocab..(idx + 1) * vocab]));
                        idx += 1;
                    }
                }
            });

            // ACCEPT per row: keep the matched prefix + one correction, emit the
            // full-vocab tokens (stopping at EOS), and roll this row's state back to
            // the last accepted step. Independent across rows — no global rollback.
            for a in 0..n {
                let b = active[a];
                let kka = kk[a];
                let m = (0..kka)
                    .find(|&j| ds_rows[a][j] != fs_rows[a][j])
                    .unwrap_or(kka);
                let accept_upto = if m < kka { m } else { kka - 1 };
                let mut fin = false;
                for j in 0..=accept_upto {
                    if fs_rows[a][j] == eos {
                        fin = true;
                        break;
                    }
                    out[b].push(fs_rows[a][j]);
                }
                if fin {
                    done[b] = true;
                    continue;
                }
                let snap = &snaps_rows[a][accept_upto];
                for layer in 0..=depth {
                    cells[layer][b * d..(b + 1) * d].copy_from_slice(&snap[layer]);
                }
                carried[b] = fs_rows[a][accept_upto];
                pos[b] += accept_upto + 1;
            }
        }
        out
    }

    /// Tokenize a block of sentences, batch-translate, and detokenize each.
    pub fn translate_batch(&self, texts: &[&str]) -> Vec<String> {
        let ids: Vec<Vec<u32>> = texts
            .iter()
            .map(|t| self.src_vocab.encode_with_eos(t))
            .collect();
        self.greedy_batch(&ids)
            .iter()
            .map(|o| self.trg_vocab.decode(o))
            .collect()
    }

    /// Like [`translate_batch`], but returns per-block [`BlockTiming`] for the
    /// block benchmark. Mirrors [`greedy_batch`] with `Instant` markers around the
    /// batched encode and decode loop.
    pub fn translate_batch_timed(&self, texts: &[&str]) -> (Vec<String>, BlockTiming) {
        use std::time::Instant;
        let d = self.config.dim_emb;
        let sentences: Vec<Vec<u32>> = texts
            .iter()
            .map(|t| self.src_vocab.encode_with_eos(t))
            .collect();
        let batch = sentences.len();

        let t_enc = Instant::now();
        let ctx = self.encode_batch(&sentences);
        let encode_ms = t_enc.elapsed().as_secs_f64() * 1e3;

        let eos = self.trg_vocab.eos_id();
        let max_len: Vec<usize> = sentences
            .iter()
            .map(|s| ((2.0 * s.len() as f32).ceil() as usize + 4).min(256))
            .collect();
        let cap = max_len.iter().copied().max().unwrap_or(0);
        let cands: Vec<Option<Vec<u32>>> = sentences
            .iter()
            .map(|s| {
                self.shortlist
                    .as_ref()
                    .map(|sl| sl.candidates(s, self.shared_vocab))
            })
            .collect();

        let mut cells = vec![vec![0.0f32; batch * d]; self.config.dec_depth + 1];
        let mut prev = vec![eos; batch];
        let mut out = vec![Vec::new(); batch];
        let mut done = vec![false; batch];

        let t_dec = Instant::now();
        // Counted as decode work: it replaces the per-step cross-attention K/V.
        let cross_kv = self.cross_attn_kv(&ctx);
        let mut first_token_ms = 0.0;
        for step in 0..cap {
            let active = active_rows(&done, &max_len, step);
            if active.is_empty() {
                break;
            }
            let tops =
                self.decode_step_batch(&active, &prev, |_| step, &ctx, &cross_kv, &mut cells);
            if step == 0 {
                first_token_ms = t_dec.elapsed().as_secs_f64() * 1e3;
            }
            self.select_active(&active, &tops, &cands, eos, &mut prev, &mut out, &mut done);
        }
        let decode_ms = t_dec.elapsed().as_secs_f64() * 1e3;
        let timing = BlockTiming {
            encode_ms,
            first_token_ms,
            decode_ms,
            sentences: batch,
            src_tokens: sentences.iter().map(Vec::len).sum(),
            tokens: out.iter().map(Vec::len).sum(),
        };
        (
            out.iter().map(|o| self.trg_vocab.decode(o)).collect(),
            timing,
        )
    }

    /// Like [`translate_batch_timed`], but the *host* keeps the clock: `on_phase`
    /// fires at each [`Phase`] boundary so a caller with no usable `Instant`
    /// (wasm32) can time encode vs. decode vs. first-token with its own timer
    /// (`performance.now()`), then combine the returned [`BlockCounts`] into
    /// words/s / TTFT / decode-tok/s exactly as the native perf harness does.
    ///
    /// The decode logic is identical to [`translate_batch_timed`]; only the timing
    /// mechanism differs (a closure the host times, vs. `Instant` spans). Native
    /// code keeps using `translate_batch_timed`, so the `--timing` path is
    /// untouched.
    pub fn translate_batch_phased(
        &self,
        texts: &[&str],
        mut on_phase: impl FnMut(Phase),
    ) -> (Vec<String>, BlockCounts) {
        let d = self.config.dim_emb;
        let sentences: Vec<Vec<u32>> = texts
            .iter()
            .map(|t| self.src_vocab.encode_with_eos(t))
            .collect();
        let batch = sentences.len();

        on_phase(Phase::EncodeStart);
        let ctx = self.encode_batch(&sentences);
        on_phase(Phase::DecodeStart);

        let eos = self.trg_vocab.eos_id();
        let max_len: Vec<usize> = sentences
            .iter()
            .map(|s| ((2.0 * s.len() as f32).ceil() as usize + 4).min(256))
            .collect();
        let cap = max_len.iter().copied().max().unwrap_or(0);
        let cands: Vec<Option<Vec<u32>>> = sentences
            .iter()
            .map(|s| {
                self.shortlist
                    .as_ref()
                    .map(|sl| sl.candidates(s, self.shared_vocab))
            })
            .collect();

        let mut cells = vec![vec![0.0f32; batch * d]; self.config.dec_depth + 1];
        let mut prev = vec![eos; batch];
        let mut out = vec![Vec::new(); batch];
        let mut done = vec![false; batch];

        // Counted as decode work (as in `translate_batch_timed`): it replaces the
        // per-step cross-attention K/V, so it sits inside the decode span.
        let cross_kv = self.cross_attn_kv(&ctx);
        for step in 0..cap {
            let active = active_rows(&done, &max_len, step);
            if active.is_empty() {
                break;
            }
            let tops =
                self.decode_step_batch(&active, &prev, |_| step, &ctx, &cross_kv, &mut cells);
            if step == 0 {
                on_phase(Phase::FirstToken);
            }
            self.select_active(&active, &tops, &cands, eos, &mut prev, &mut out, &mut done);
        }
        on_phase(Phase::DecodeEnd);

        let counts = BlockCounts {
            sentences: batch,
            src_tokens: sentences.iter().map(Vec::len).sum(),
            tokens: out.iter().map(Vec::len).sum(),
        };
        (
            out.iter().map(|o| self.trg_vocab.decode(o)).collect(),
            counts,
        )
    }

    /// Tied output projection over the full target vocabulary,
    /// `logits[v] = h · Wemb[v] + b_out[v]`. Delegates to
    /// [`Weights::full_logits`], whose representation (resident f32 table vs.
    /// on-the-fly int8) is chosen by the `lean-embed` feature.
    pub fn project(&self, h: &[f32]) -> Vec<f32> {
        self.weights.full_logits(h)
    }

    /// Dump reference tensors for the clean-room ONNX exporter cross-check: run the
    /// int8 engine on `text` and return the encoder context (`[seq, dim]` row-major),
    /// `seq`, the first decode step's full-vocab logits (`[vocab]`), and the source
    /// token ids used (spm subwords + EOS, no BOS). The first step seeds the decoder
    /// with the target EOS at position 0 over zeroed SSRU cells, matching [`greedy`].
    pub fn dump_reference(&self, text: &str) -> (Vec<f32>, usize, Vec<f32>, Vec<u32>) {
        let d = self.config.dim_emb;
        let src_ids = self.src_vocab.encode_with_eos(text);
        let seq = src_ids.len();
        let context = self.encode(&src_ids);
        let eos = self.trg_vocab.eos_id();
        let mut cells = vec![vec![0.0f32; d]; self.config.dec_depth + 1];
        let top = self.decode_step(eos, 0, &context, seq, &mut cells);
        let logits = self.project(&top);
        (context, seq, logits, src_ids)
    }

    // --- shared sublayers ----------------------------------------------------

    /// Multi-head attention. `q_in` is `[q_len, dim]`, `kv_in` is `[kv_len, dim]`.
    /// `prefix` supplies `{prefix}_W{q,k,v,o}` and `{prefix}_b{q,k,v,o}`.
    fn multihead(
        &self,
        prefix: &str,
        q_in: &[f32],
        kv_in: &[f32],
        q_len: usize,
        kv_len: usize,
    ) -> Vec<f32> {
        let d = self.config.dim_emb;
        let h = self.config.heads;
        let dk = d / h;
        let scale = 1.0 / (dk as f32).sqrt();

        let q = self.weights.affine(
            &format!("{prefix}_Wq"),
            q_in,
            q_len,
            Some(&format!("{prefix}_bq")),
        );
        let k = self.weights.affine(
            &format!("{prefix}_Wk"),
            kv_in,
            kv_len,
            Some(&format!("{prefix}_bk")),
        );
        let v = self.weights.affine(
            &format!("{prefix}_Wv"),
            kv_in,
            kv_len,
            Some(&format!("{prefix}_bv")),
        );

        let mut joined = vec![0.0f32; q_len * d];
        let mut scores = vec![0.0f32; kv_len];
        for head in 0..h {
            let off = head * dk;
            for i in 0..q_len {
                let qh = &q[i * d + off..i * d + off + dk];
                // scaled dot-product scores over all kv positions
                for j in 0..kv_len {
                    let kh = &k[j * d + off..j * d + off + dk];
                    let dot: f32 = qh.iter().zip(kh).map(|(&a, &b)| a * b).sum();
                    scores[j] = dot * scale;
                }
                ops::softmax_in_place(&mut scores, 1, kv_len);
                // weighted sum of values
                let out = &mut joined[i * d + off..i * d + off + dk];
                for (j, &w) in scores.iter().enumerate() {
                    let vh = &v[j * d + off..j * d + off + dk];
                    for c in 0..dk {
                        out[c] += w * vh[c];
                    }
                }
            }
        }
        // output projection
        self.weights.affine(
            &format!("{prefix}_Wo"),
            &joined,
            q_len,
            Some(&format!("{prefix}_bo")),
        )
    }

    /// [`multihead`](Engine::multihead) with `q_len == 1`, additionally copying
    /// **head 0**'s post-softmax score row (the alignment `P(src | trg)` for this
    /// single query) into `align_row` (`[kv_len]`). Used only by the aligned
    /// decode path for the last decoder layer's cross-attention; the arithmetic is
    /// identical to `multihead`, so the attention output — and thus the emitted
    /// token — is unchanged. `align_row.len()` must be `kv_len`.
    fn multihead_capture(
        &self,
        prefix: &str,
        q_in: &[f32],
        kv_in: &[f32],
        q_len: usize,
        kv_len: usize,
        align_row: &mut [f32],
    ) -> Vec<f32> {
        let d = self.config.dim_emb;
        let h = self.config.heads;
        let dk = d / h;
        let scale = 1.0 / (dk as f32).sqrt();

        let q = self.weights.affine(
            &format!("{prefix}_Wq"),
            q_in,
            q_len,
            Some(&format!("{prefix}_bq")),
        );
        let k = self.weights.affine(
            &format!("{prefix}_Wk"),
            kv_in,
            kv_len,
            Some(&format!("{prefix}_bk")),
        );
        let v = self.weights.affine(
            &format!("{prefix}_Wv"),
            kv_in,
            kv_len,
            Some(&format!("{prefix}_bv")),
        );

        let mut joined = vec![0.0f32; q_len * d];
        let mut scores = vec![0.0f32; kv_len];
        for head in 0..h {
            let off = head * dk;
            for i in 0..q_len {
                let qh = &q[i * d + off..i * d + off + dk];
                for j in 0..kv_len {
                    let kh = &k[j * d + off..j * d + off + dk];
                    let dot: f32 = qh.iter().zip(kh).map(|(&a, &b)| a * b).sum();
                    scores[j] = dot * scale;
                }
                ops::softmax_in_place(&mut scores, 1, kv_len);
                // Capture head 0's alignment row (q_len == 1 in the decoder).
                if head == 0 && i == 0 {
                    align_row.copy_from_slice(&scores);
                }
                let out = &mut joined[i * d + off..i * d + off + dk];
                for (j, &w) in scores.iter().enumerate() {
                    let vh = &v[j * d + off..j * d + off + dk];
                    for c in 0..dk {
                        out[c] += w * vh[c];
                    }
                }
            }
        }
        self.weights.affine(
            &format!("{prefix}_Wo"),
            &joined,
            q_len,
            Some(&format!("{prefix}_bo")),
        )
    }

    /// Batched multi-head attention over `[batch, q_len, dim]` / `[batch, kv_len,
    /// dim]`. `kv_lens[b]` is sentence `b`'s valid key count; keys at positions
    /// `>= kv_lens[b]` are masked (scored −∞ → zero weight), so a query never
    /// attends to padding. Q/K/V/O affines are per-row and run over the whole
    /// `batch·*_len`; only the scaled-dot-product is per-(batch, head).
    #[allow(clippy::too_many_arguments)]
    fn multihead_batched(
        &self,
        prefix: &str,
        q_in: &[f32],
        kv_in: &[f32],
        batch: usize,
        q_len: usize,
        kv_len: usize,
        kv_lens: &[usize],
    ) -> Vec<f32> {
        let (k, v) = self.project_kv(prefix, kv_in, batch * kv_len);
        self.attend_batched(prefix, q_in, &k, &v, batch, q_len, kv_len, kv_lens)
    }

    /// Project the K and V of an attention block from `kv_in` `[rows_kv, dim]`,
    /// returning `(k, v)` each `[rows_kv, dim]`. Split out from [`attend_batched`]
    /// so cross-attention — whose `kv_in` is the encoder context, fixed for the
    /// whole decode — can project once and reuse (see [`Engine::cross_attn_kv`]).
    fn project_kv(&self, prefix: &str, kv_in: &[f32], rows_kv: usize) -> (Vec<f32>, Vec<f32>) {
        let k = self.weights.affine(
            &format!("{prefix}_Wk"),
            kv_in,
            rows_kv,
            Some(&format!("{prefix}_bk")),
        );
        let v = self.weights.affine(
            &format!("{prefix}_Wv"),
            kv_in,
            rows_kv,
            Some(&format!("{prefix}_bv")),
        );
        (k, v)
    }

    /// Batched multi-head attention given already-projected `k`/`v` `[rows_kv,
    /// dim]`. Projects `q` from `q_in`, runs the masked scaled-dot-product per
    /// `(batch, head)`, and applies the output projection. Splitting the Q path
    /// from K/V lets the decoder reuse cached cross-attention K/V across steps.
    #[allow(clippy::too_many_arguments)]
    fn attend_batched(
        &self,
        prefix: &str,
        q_in: &[f32],
        k: &[f32],
        v: &[f32],
        batch: usize,
        q_len: usize,
        kv_len: usize,
        kv_lens: &[usize],
    ) -> Vec<f32> {
        let d = self.config.dim_emb;
        let h = self.config.heads;
        let dk = d / h;
        let scale = 1.0 / (dk as f32).sqrt();
        let rows_q = batch * q_len;

        let q = self.weights.affine(
            &format!("{prefix}_Wq"),
            q_in,
            rows_q,
            Some(&format!("{prefix}_bq")),
        );

        let mut joined = vec![0.0f32; rows_q * d];
        let mut scores = vec![0.0f32; kv_len];
        for b in 0..batch {
            let klen = kv_lens[b];
            for head in 0..h {
                let off = head * dk;
                for i in 0..q_len {
                    let qh = &q[(b * q_len + i) * d + off..(b * q_len + i) * d + off + dk];
                    for j in 0..kv_len {
                        if j < klen {
                            let kh =
                                &k[(b * kv_len + j) * d + off..(b * kv_len + j) * d + off + dk];
                            scores[j] =
                                qh.iter().zip(kh).map(|(&a, &b)| a * b).sum::<f32>() * scale;
                        } else {
                            scores[j] = f32::NEG_INFINITY;
                        }
                    }
                    ops::softmax_in_place(&mut scores, 1, kv_len);
                    let out =
                        &mut joined[(b * q_len + i) * d + off..(b * q_len + i) * d + off + dk];
                    for (j, &w) in scores.iter().enumerate() {
                        if w == 0.0 {
                            continue;
                        }
                        let vh = &v[(b * kv_len + j) * d + off..(b * kv_len + j) * d + off + dk];
                        for c in 0..dk {
                            out[c] += w * vh[c];
                        }
                    }
                }
            }
        }
        self.weights.affine(
            &format!("{prefix}_Wo"),
            &joined,
            rows_q,
            Some(&format!("{prefix}_bo")),
        )
    }

    /// FFN sublayer: `LayerNorm(x + W2·ReLU(W1·x))`. `prefix` e.g. `encoder_l1_ffn`.
    fn ffn(&self, prefix: &str, x: &[f32], seq: usize) -> Vec<f32> {
        let hidden = self.weights.affine(
            &format!("{prefix}_W1"),
            x,
            seq,
            Some(&format!("{prefix}_b1")),
        );
        let hidden = ops::relu(&hidden);
        let inner = self.config.dim_ffn;
        let rows = hidden.len() / inner;
        debug_assert_eq!(rows, seq);
        let out = self.weights.affine(
            &format!("{prefix}_W2"),
            &hidden,
            seq,
            Some(&format!("{prefix}_b2")),
        );
        self.postnorm(&out, x, seq, &format!("{prefix}_ffn"))
    }

    /// Post-norm residual: `LayerNorm(branch + residual)` with the `{ln}_ln_*`
    /// scale/bias params.
    fn postnorm(&self, branch: &[f32], residual: &[f32], rows: usize, ln: &str) -> Vec<f32> {
        let d = self.config.dim_emb;
        let sum: Vec<f32> = branch.iter().zip(residual).map(|(&a, &b)| a + b).collect();
        let (gamma, beta) = self
            .weights
            .layer_norm(ln)
            .unwrap_or_else(|| panic!("missing {ln}_ln_scale"));
        ops::layer_normalization(&sum, gamma, beta, rows, d, EPS)
    }

    // --- embeddings ----------------------------------------------------------

    /// Embed a run of token ids at consecutive positions starting at `start`:
    /// `x_t = √d · Wemb[id_t] + PE(start + t)`, where `PE` is the positional
    /// encoding. `side` selects the source (encoder) or target (decoder)
    /// embedding — the same matrix for shared-vocab models, distinct for
    /// split-vocab (CJK) ones.
    fn embed(&self, ids: &[u32], start: usize, side: Side) -> Vec<f32> {
        let mut out = vec![0.0f32; ids.len() * self.config.dim_emb];
        self.embed_into(ids, start, side, &mut out);
        out
    }

    /// [`embed`] directly into `out` (`[ids.len(), dim]`): write the looked-up /
    /// dequantized embedding row into each token's slice, then fold in `√d` and
    /// the positional encoding in place — no per-token or per-call allocation, so
    /// batched callers embed straight into their activation buffer.
    fn embed_into(&self, ids: &[u32], start: usize, side: Side, out: &mut [f32]) {
        let d = self.config.dim_emb;
        let scale = (d as f32).sqrt();
        let freq = &self.positional_encoding_freq;
        let offs = &self.positional_encoding_offs;
        for (t, &id) in ids.iter().enumerate() {
            let dst = &mut out[t * d..(t + 1) * d];
            match side {
                Side::Source => self.weights.src_embed_row_into(id, dst),
                // Decoder position 0 gets *no* embedding — only the positional
                // encoding. marian builds the decoder input by shifting the
                // target embeddings right and zero-padding the vacated first
                // slot (`shift(embeddings, {0, 1, 0})` in
                // `DecoderTransformer::step`), so at the first step there is no
                // previous token to embed. Embedding the seed token instead
                // (the BOS convention other toolkits use) injects a vector
                // ~1.9× the norm of the positional encoding at position 0 into
                // that step, which swamps the sentence-initial signal: the
                // model then prefers the lowercase form of the token it would
                // otherwise emit. Confirmed against the reference trace, whose
                // decoder step-0 embedding node is all zeros; worth 0/20 →
                // 18/20 greedy exact-match vs translator-cli on en-ru. See
                // notes/23-float-model-support.md.
                Side::Target if start + t == 0 => dst.fill(0.0),
                Side::Target => self.weights.trg_embed_row_into(id, dst),
            }
            let pos = (start + t) as f32;
            for c in 0..d {
                dst[c] = scale * dst[c] + (pos * freq[c] + offs[c]).sin();
            }
        }
    }
}

/// A ready translation for a language pair: either one [`Engine`] for a direct
/// pair, or two chained for a pivot (`src`→`pivot`→`trg`). Both engines stay
/// resident for the session — [`translate`](Translation::translate) hands the
/// detokenized intermediate text from the first to the second, mirroring how
/// Firefox pivots outside the engine (Marian itself has no pivot logic).
pub enum Translation {
    /// A single model translates the pair directly.
    Direct(Engine),
    /// Two models chained through a pivot language; `first` is `src`→`pivot`,
    /// `second` is `pivot`→`trg`. `pivot` is kept for reporting the hop.
    Pivot {
        pivot: String,
        first: Engine,
        second: Engine,
    },
}

impl Translation {
    /// Translate `text`, pivoting through the intermediate language when the pair
    /// has no direct model.
    pub fn translate(&self, text: &str) -> String {
        match self {
            Translation::Direct(engine) => engine.translate(text),
            Translation::Pivot { first, second, .. } => second.translate(&first.translate(text)),
        }
    }

    /// Long-input-safe translate: each leg segments and translates per sentence
    /// ([`Engine::translate_long`]). For a pivot, the first leg's rejoined output
    /// is re-segmented by the second leg.
    pub fn translate_long(&self, text: &str) -> String {
        match self {
            Translation::Direct(engine) => engine.translate_long(text),
            Translation::Pivot { first, second, .. } => {
                second.translate_long(&first.translate_long(text))
            }
        }
    }

    /// The pivot language, if this is a two-leg pivot (for status reporting).
    pub fn pivot(&self) -> Option<&str> {
        match self {
            Translation::Direct(_) => None,
            Translation::Pivot { pivot, .. } => Some(pivot),
        }
    }
}

/// Which embedding matrix a lookup uses.
#[derive(Clone, Copy)]
enum Side {
    Source,
    Target,
}

/// Original batch indices still decoding at `step`: not finished (`!done`) and
/// within their length cap (`step < max_len`). Rows past their cap are never
/// active again (step only grows), so they need no explicit "done" flag; the loop
/// stops when this returns empty.
fn active_rows(done: &[bool], max_len: &[usize], step: usize) -> Vec<usize> {
    (0..done.len())
        .filter(|&b| !done[b] && step < max_len[b])
        .collect()
}

/// Maps byte offsets in a string to UTF-16 code-unit offsets, the DOM string
/// space a JS tag-transfer layer works in. Built once per string; `at(byte)`
/// looks up any byte offset that lands on (or past) a char boundary, so the SPM
/// span endpoints (always char boundaries in the normalized/decoded text) resolve
/// directly. A byte offset in the interior of a multi-byte char clamps to that
/// char's start — SPM never produces such offsets, so this only guards misuse.
struct Utf16Map {
    /// `prefix[b]` = UTF-16 code units in the string's first `b` bytes, for every
    /// char-boundary byte offset `b`; non-boundary bytes copy the last boundary.
    prefix: Vec<usize>,
}

impl Utf16Map {
    fn new(s: &str) -> Utf16Map {
        let mut prefix = vec![0usize; s.len() + 1];
        let mut units = 0usize;
        let mut last = 0usize;
        for (b, ch) in s.char_indices() {
            prefix[last..=b].fill(units);
            units += ch.len_utf16();
            last = b + ch.len_utf8();
        }
        prefix[last..=s.len()].fill(units);
        Utf16Map { prefix }
    }

    fn at(&self, byte: usize) -> usize {
        self.prefix[byte.min(self.prefix.len() - 1)]
    }
}

/// Index of the maximum element (first on ties).
/// A sentence's shortlist with its output projection gathered (see `Engine::restrict`).
struct Restricted {
    candidates: Vec<u32>,
    b: Vec<i8>,
    bias: Vec<f32>,
    unquant: f32,
    qa: f32,
    /// `b` in the SIMD kernel's layout, where its width allows.
    #[cfg(fast_gemm)]
    packed: Option<crate::gemm::PreparedB>,
}

fn log_sum_exp(v: impl Iterator<Item = f32> + Clone) -> f32 {
    let max = v.clone().fold(f32::NEG_INFINITY, f32::max);
    max + v.map(|x| (x - max).exp()).sum::<f32>().ln()
}

fn argmax(v: &[f32]) -> u32 {
    let mut best = 0usize;
    for i in 1..v.len() {
        if v[i] > v[best] {
            best = i;
        }
    }
    best as u32
}

/// Argmax over only the candidate ids (the shortlist restriction), returning a
/// full-vocabulary id.
fn argmax_restricted(logits: &[f32], candidates: &[u32]) -> u32 {
    let mut best = candidates[0];
    let mut best_val = logits[best as usize];
    for &c in &candidates[1..] {
        let val = logits[c as usize];
        if val > best_val {
            best_val = val;
            best = c;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::Utf16Map;

    #[test]
    fn utf16_map_handles_astral_and_multibyte() {
        // "aé😀b": 'a'=1 byte/1 u16, 'é'=2 bytes/1 u16, '😀'=4 bytes/2 u16,
        // 'b'=1 byte/1 u16.
        let s = "aé😀b";
        let m = Utf16Map::new(s);
        // Char-boundary byte offsets -> cumulative UTF-16 code units.
        assert_eq!(m.at(0), 0); // before 'a'
        assert_eq!(m.at(1), 1); // after 'a' (before 'é')
        assert_eq!(m.at(3), 2); // after 'é' (before '😀')
        assert_eq!(m.at(7), 4); // after '😀' (before 'b'): 1+1+2
        assert_eq!(m.at(s.len()), 5); // after 'b'
                                      // Slicing the UTF-16 view by these offsets recovers the substrings.
        let u: Vec<u16> = s.encode_utf16().collect();
        assert_eq!(String::from_utf16_lossy(&u[m.at(3)..m.at(7)]), "😀");
    }
}
