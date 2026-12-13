# KV-compression note: TurboQuant vs FP8 (ES-8)

**Status:** done · **Date:** 2026-12-13 · **Ticket:** `t-1797168583990796900`
**Sources:**
[Google Research TurboQuant](https://research.google/blog/turboquant-redefining-ai-efficiency-with-extreme-compression/) ·
[vLLM TurboQuant study (2026-05-11)](https://vllm.ai/blog/2026-05-11-turboquant) ·
[llama.cpp discussion #20969](https://github.com/ggml-org/llama.cpp/discussions/20969) ·
[GSV research digest](NEXT_SESSION_RESEARCH_2026-12-12.md) §3.4.

## What the sources say

- **TurboQuant** compresses the KV cache to roughly **3 bits** per value with
  near-lossless quality reported by Google Research.
- The **vLLM study** measured it in a real engine and concluded **FP8 KV remains the
  best default**: TurboQuant has to dequantize before attention, so the memory saving
  does not turn into attention speed.
- **llama.cpp** has community TurboQuant implementations (discussion #20969), none of
  them upstream-default.

## Our KV budget (from the local Qwen4 contract)

Qwen4-35B-A3B: 40 layers, pattern `tttf` × 10 → **30 GDN + 10 full-attention** layers
(`qwen4exp_contract`). Only full-attention layers keep a growing KV cache:

| Component | Per token | 8k ctx | 32k ctx | 128k ctx |
|---|---:|---:|---:|---:|
| Full-attn KV (10 layers × 1024 values × f32) | **40 KiB** | **320 MiB** | **1.25 GiB** | **5 GiB** |
| GDN recurrent state (30 × 128×128×32 f32) | constant | 60 MiB | 60 MiB | 60 MiB |
| Streamed weights per token (Q4_K_M pack) | ~1–2 GB read | — | — | — |

QSA already bounds the *attention work* (block budget), but it does not bound KV
*bytes*: every token still appends K and V.

## Verdict

- **Default stays FP8-style KV** (the vLLM conclusion). Our KV is currently f32, so
  an 8-bit KV is itself the first future step, not TurboQuant.
- **Revisit TurboQuant only when a >8k run shows KV as the bottleneck** rather than
  streamed weights: i.e. when KV bytes approach the per-token weight read or attention
  time dominates the profile. At 8k that is 0.3 GiB against gigabytes of weights per
  token; the crossover is far beyond 8k (≈128k makes KV alone ~5 GiB).
- No code, no quality claim. Implementation would be a separate measured band with an
  A/B on the same prompt.

## Non-goals

- Do not adopt TurboQuant before KV is the bottleneck.
- Do not claim quality from a 3-bit KV without a measured gate (G13 discipline).
