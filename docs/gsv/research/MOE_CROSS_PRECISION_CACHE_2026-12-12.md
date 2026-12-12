# MoE cross-precision expert cache — research note (2026-12-12)

**Status:** research only. No code, no weights, no benchmark was run for this note.
Anything that changes numerics or the pack format is **owner-gated** before code.
Numerics-only framing: no quality claim (G13 stays blocked).

## Why this note

Our 4-bit streaming MoE path (`src/boxes/moe_forward.rs`,
`src/boxes/moe_pack.rs`, `src/boxes/weight_store.rs`) is an SSD/network-resident
expert cache in the same design space as the 2026 cross-precision papers. The
digest at [`NEXT_SESSION_RESEARCH_2026-12-12.md`](./NEXT_SESSION_RESEARCH_2026-12-12.md)
listed them; this note records what they actually do and which ideas fit us.

## What our stack already has (repo facts)

- One routed expert = `EXPERT_BYTES = 589_824 * 2 + 860_160` (gate/up `Q4_K`,
  down `Q6_K`), i.e. **fixed precision per tensor**, not per token.
- Expert-major pack: 4096-aligned `[gate | up | down]` + sidecar manifest with
  sha256 fail-closed (`moe_pack.rs`).
- Bounded chunk cache (256 MB) with hits/misses/evictions counters in the manifest
  (`weight_store.rs`, LOAD-2); parallel expert reads with `Semaphore(2)` (LOAD-4).
- `HotExpertSet`: byte-budgeted LRU + RAM watermark, pinned shared experts,
  Belady/next-use eviction (`use_next_use`, `set_next_use`), phase-aware prefetch
  (prefill 8 / decode 4).
- Routing profile: 64-token profile with `hot_count 8`, Gini 0.969.

So we already do **hot-set caching + next-use eviction**. We do **not** do
per-token precision selection or partial-expert refinement.

## What the field does

### PagedMoE (arXiv:2611.03173)

*Cross-Precision Expert Caching for Token-Level Dynamic Precision in SSD-Resident
MoE Inference* (Lin et al., 2026-11-02).

- Key idea: **precision is the refinement depth of one shared expert state**, not
  separate objects. Each expert is stored once as a **prefix-compatible tree
  codebook + bitplane layout**, so a low-precision representation is a valid
  prefix of a higher-precision one; the cache reuses the prefix and fetches only
  the missing bitplanes.
- Prefix length is chosen **before I/O** from current routing weights plus
  offline expert-specific error profiles; kernels execute cached 1–8-bit prefixes
  directly without materializing full-precision experts.
- Reported: at 2.5-bit average routed precision, quality close to GPTQ-INT4 on
  Qwen3.5-397B-A17B (MXFP4 on most GLM5.2 tasks); with a 24 GiB expert cache,
  **8.89 tok/s** on Qwen3.5, **1.33×** the same dynamic requests with independent
  precision objects and **1.56×** uniform 4-bit. (Their numbers, their hardware.)

### APRO-MoE (arXiv:2612.16084)

*Adaptive Precision Offloading for Efficient SSD-backed MoE Serving*
(Xiong et al., 2026-12-10).

- **Nested weight representation**: every expert keeps an *executable*
  low-precision base in memory, so only **precision upgrades** touch SSD, and
  only the missing refinement data is fetched.
- Policy: recent routing history → experts selected for higher precision by
  **accumulated gating weight**; frequent experts in that set get GPU priority.
  Kernels operate on the nested representation (more parallelism for small
  batches, reconstructed weights reused across tokens for larger ones).
- Reported on Qwen3.5-122B-A10B / Qwen3.5-397B-A17B: **10.0–20.9×** prefill
  throughput and **2.1–2.6×** single-request decode vs the fastest evaluated SSD
  offloading baseline; at 16 concurrent requests **19.75× / 9.86×** aggregate
  output. MMLU/HellaSwag within 0.3 pp of the uniform high-precision baseline in
  their evaluation setting.

### Rest of the field

FineMoE (EuroSys'26), the HF expert-streaming write-up, and llama.cpp discussion
#27149 sit in the same space (per the digest; not fetched here).

## What transfers to us, cheapest first

1. **Routing-history admission score (cheap, no numerics change).**
   `HotExpertSet` admits by profile/recency today. APRO's policy hint is
   *accumulated gating weight* rather than raw frequency. We already emit
   routing stats; a TDD slice could score admissions by accumulated gate weight
   and compare hit/miss/eviction counters (already in the manifest) against the
   current Belady/LRU on the same 64-token profile. Pure Rust, testable without
   the cluster.
2. **Precision tier for hot vs cold experts (medium; numerics-changing).**
   PagedMoE/APRO both keep one expert state and refine it. We store one
   precision per tensor. A canary version could keep a lower-precision copy for
   cold experts and the current `Q6_K` down for hot ones — but that changes
   numbers, so it needs an explicit owner decision, a frozen golden canary, and
   rollback. Disk cost is real: two variants double that expert's storage.
3. **Prefix-compatible bitplane pack (expensive; format change).**
   The full PagedMoE idea needs a new `moe_pack` layout (bitplanes, prefix
   codebook), prefix-aware dequant kernels (WGSL + Rust), and a rewrite of every
   A/B proof. Only worth it after (1) and (2) show measured wins on our fleet.

## Non-goals

- No quality or speed claim on our hardware from the papers' numbers.
- No G13 / PH-1206 / PH-406 work; no new model weights.
- No pack-format change without owner go and a golden numerics canary.

## References

- PagedMoE: <https://arxiv.org/abs/2611.03173>
- APRO-MoE: <https://arxiv.org/abs/2612.16084>
- Digest: [`NEXT_SESSION_RESEARCH_2026-12-12.md`](./NEXT_SESSION_RESEARCH_2026-12-12.md)
- Streaming offload canon: [`GSV_STREAMING_OFFLOAD_RESEARCH_2026-11-26.md`](./GSV_STREAMING_OFFLOAD_RESEARCH_2026-11-26.md)
