# MoE batched prefill in qwen4-greedy — improvement plan (draft 2026-12-13)

Status: draft note, grounded in a read-only review of `src/bin/rusty.rs`
(`step_layer` MoE section, layer-outer `RUSTY_BATCH_PREFILL` branch).

## Where the >8k prefill time goes

In the batched-prefill branch the prompt pass is already layer-outer, but the
MoE FFN inside `step_layer` stays token-outer: for every token and every routed
expert (top-8) it reads gate/up/down bytes (`expert_triple`) and runs three
`matvec_q4_k_dispatch` calls. With the expert cache off (default) that is

- 8 expert reads x 3 tensors x 40 layers per token,
- i.e. ~1.15 GB of expert I/O per token (measured 73.8 GB for a 64-token prompt
  with ES-1 batching),

so an 8.7k-token prompt streams several TB. That is the dominant cost, not MACs.

## Improvement 1 (main): expert-major MoE inside the layer-outer loop

The MoE FFN is position-independent: token t's MoE output depends only on token
t's `mixed_f`. In the layer-outer batched branch all tokens of a layer are
already available, so the per-token MoE can be replaced by a batched pass:

1. Split `step_layer`'s tail into (a) stateful attention + HC mix per token
   (unchanged, sequential GDN/KV/QSA), (b) MoE, (c) shared-expert + HC combine.
2. For a layer: route all rows (one `matmul` of `gate_inp` 256 x n_embd over rows
   instead of a per-token matvec), keep each token's top-8 ids and normalized
   weights.
3. Bucket tokens by expert id (`expert -> Vec<(row, weight)>`).
4. For each touched expert: read the triple once, run the three
   `matvec`-per-token kernels for every bucketed row, accumulate
   `weight * down` into that row's `moe_out`.
5. Shared-expert projections (dense 512-wide) can run as batched matmuls too.

Numerics: every per-token dot/accumulation keeps the same kernel and the same
order per token, so output is expected bit-identical (same argument as ES-1).

Expected I/O: per layer, distinct experts over 8.7k tokens is at most 256
(almost surely all), vs 8 x 8719 = 69,752 reads now -> ~270x less expert I/O.
Wall estimate: if I/O-bound at ~550 MB/s, multi-TB becomes minutes; the run
becomes compute/attention-bound (rough order-of-magnitude: ~1h vs ~5-8h, to be
measured, not claimed).

Memory: keeping one layer's 256 experts resident costs 256 x 1.77 MB ~ 453 MB,
which fits; otherwise stream expert-major and let the OS cache help.

## Improvement 2: progress + per-layer timing in the probe

The current probe prints nothing between "prompt tokens: [...]" and the final
summary - an 8h run is unobservable. Add (env-gated, e.g. `RUSTY_PROGRESS`)
a line every N tokens with tokens/s, GB read (io_stats) and QSA kept ratio, plus
per-layer wall buckets (attention / GDN / QSA / MoE / shared) so the next
measurement says where time goes instead of guessing.

## Improvement 3: chunked prefill checkpoints

ES-3-c saves post-prefill state at exit only. Saving the state every N tokens
(atomic tmp+rename, same cap/geometry checks) makes a long prefill resumable
after a crash/kill and turns 8h iterations into incremental ones. Reuse must
stay opt-in to keep A/B timings honest.

## Improvement 4: probe harness hygiene (target/qsa_probe/run.sh)

- `meta.txt` is written only after each run; also record start/end epochs,
  model sha256, prompt token count and env (threads, batch flags) per run.
- RSS sampler spawns `ps` every 5 s; keep it, but also sample Windows
  working-set via the engine's own `hub::ram_bytes()` at progress points.
- The A/B (run2) should assert bit-exact continuation vs run1's last tokens and
  fail loudly if the state cache misses (otherwise run2 silently repeats the
  full prefill).

## Exact phase split for improvement 1 (step_layer -> 4 phases per layer)

In the `RUSTY_BATCH_PREFILL` branch, for every layer except the PLE layer:

- A (per token, sequential state): attention part of `step_layer` (GDN/conv/KV/QSA/
  indexer state updates) + HC attn mix -> post-attention residual per token.
- B (per token, dense, batchable): HC ffn mix -> `mixed_f`/`inject_f` rows.
- C (batched MoE): route all rows with one `gate_inp` matmul; bucket by expert;
  expert-major triple read + 3 matvecs per bucketed row; shared-expert gate/up/down
  as batched matmuls. Every per-token dot keeps its current kernel and order,
  so the expected output is bit-identical.
- D (per token): shared-expert sigmoid gate + `hc_combine`.

Phase C is the only new code path; A/D stay as they are today.

## External grounding (web research 2026-12-13)

- llama.cpp CPU-MoE prompt processing: raising the micro-batch (`-ub`) from the
  default 512 took prompt processing from ~380 to ~2091 tok/s (~5.5x) - the same
  "more tokens per expert read" effect (LocalLLaMA thread; issue ggml-org/llama.cpp#25859).
- llama.cpp RFC "persistent expert slot pool" for MoE CPU offload: +84% reported
  (discussion ggml-org/llama.cpp#28248).
- KTransformers (SOSP'25 paper): expert weights preprocessed into AMX-compatible
  submatrices, same-expert reuse maximized; dynamic scheduling up to 1.83x prefill.
- vLLM / llm-d wide expert parallelism: grouped GEMM for high-throughput MoE prefill
  (variable activation sizes per expert) - the GPU-side analog of the same idea.
- "Efficient MoE Serving in the Memory-Bound Regime" (arXiv 2512.09277): runtime is
  governed by activated expert replicas, not token count -> amortize each expert over
  its whole bucket.
- Local counter-evidence to keep in mind: ES-7 (K=16 LFU cache) gave only 3.3% because
  the OS page cache already served misses; expert-major batching is different - it
  removes the read itself (not just the miss), and one layer's 256 experts
  (~453 MB) fit in RAM, unlike the whole 33 GB model.
- Strata review #8 (GSV docs) already lists QSA >8k as a measurement target, so the
  probe now running is the prerequisite for this work, not a replacement.

## What the >8k run will show (arithmetic, to be confirmed by the run)

`qsa_cell_mask(idx_scores, 4, 2048, n_cells)` keeps at most 2048 pooled cells of
4 tokens each (~8192 visible tokens). At the probe's 8719 tokens n_cells ~ 2180,
so ~94% of cells should be kept and only ~6% hidden - the run is just past the
knee. The "~3/4 hidden" regime starts around 32k tokens. So ES-3-d at 8.7k mostly
measures cost, not sparsity; a follow-up 32k measurement would be the real
sparse-regime number if the wall time becomes affordable after improvement 1.

## Improvement 5: QSA path costs at >8k (secondary, from `qwen4exp::qsa_cell_mask`)

- `qsa_cell_mask` sorts **all** completed blocks for every token x full-attn layer
  (O(n_cells log n_cells)), then truncates to the budget. At 8.7k tokens that is
  ~2180 blocks x 40 layers x 8719 tokens of comparisons; `select_nth_unstable_by`
  (O(n) selection of the top `budget/block`) removes the log factor and the mask
  Vec can be reused. Numerics: the kept set is identical when scores are distinct;
  ties need the same stable-order rule as today.
- Indexer scoring is still inherently O(n^2) in total (each token scores all pooled
  blocks), but it is a plain dot against pooled keys - in the layer-outer branch it
  can be one triangular GEMM per layer instead of per-token loops, which lifts the
  arithmetic intensity without touching numerics.

## Improvement 6: prefetch overlap (ES-3-b) in qwen4-greedy

Code facts (read-only): `qwen4-greedy` keeps its own `HashMap` expert cache in
`src/bin/rusty.rs`; the reusable `ExpertCache` with `prefetch` / Belady next-use
lives in `src/cache.rs` but is not wired here. Read vs compute per routed expert
is comparable in the token-ordered path (1.77 MB read ~ 3 ms at 550 MB/s vs three
512x2048 Q4_K matvecs ~ 1-2 ms), so a read-ahead queue (2-4 reader threads, the
token's 8 experts enqueued right after routing) can overlap I/O with matvecs.

Order matters: improvement 1 (expert-major batching) amortizes one read over all
tokens of the layer, which makes the overlapped read negligible in prefill; ES-3-b
is most valuable for **decode** (one token, no batching) and for the residual
serial parts. So: do ES-3-d -> improvement 1 -> then re-evaluate ES-3-b on decode.

## Non-goals

- No quality/image->answer claims (G13 stays blocked).
- No default changes without an A/B above the 5% threshold and owner sign-off.
