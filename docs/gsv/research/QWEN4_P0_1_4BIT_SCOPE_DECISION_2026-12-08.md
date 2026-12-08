# QWEN4 P0-1 — 4-bit scope decision record (routed vs shexp/PLE)

**Date:** 2026-12-08  
**Status:** draft for owner decision (no code change, no MTP, no quality claim)  
**Context:** owner constraint “only 4-bit MoE / no MTP”. Web+GGUF evidence shows a scope ambiguity.

## GGUF evidence (local, `Qwen4-35B-A3B-Q4_K_M-00001..3`)
From `rusty-engine` qwen4_contract inventory tests (`78335c3`, `51c336a`):

| Tensor family | Observed dtype (ggml_type) | Meaning |
|---|---:|---|
| `blk.*.ffn_{gate,up,down}_exps.weight` | 12 = Q4_K | routed MoE experts (256/layer, 8 active) |
| `blk.*.ffn_{gate,up,down}_shexp.weight` | 8 = Q8_0 | shared expert (1 per layer) |
| `per_layer_token_embd.weight` | 20 = BF16 (per earlier evidence) | PLE/per-layer embedding table (large) |
| `hc_*_up` / `hc_*_down_inject` / attn/ssm_out/qkv_gate | mixed Q8_0/BF16/F32 | non-MoE control/attn/ssm/HC weights |
| norms/bias/ssm_a/ssm_dt | F32 | small control tensors |

Routing/metadata: `qwen4exp` 40 layers, `[T,T,T,F]x10`, experts=256 used=8, shexp present, PLE present (`ple_per_layer=128`).

## Why this matters
“4-bit only” is currently satisfied for the **routed expert FFN lane** (the big MoE compute/memory path we can distribute). It is **not** satisfied for:
- shared expert weights (`shexp`, Q8_0)
- PLE embedding table (`per_layer_token_embd`, BF16 type20)
- mixed non-routed control weights

This affects pack/mirror format, RAM budget, WASM/kernel scope, and what “numerics parity” means.

## Options (owner decision)

### A. Routed-experts-only 4-bit lane (recommended for minimal Versus)
- Scope “4-bit MoE” = routed `ffn_*_exps` Q4_K only.
- Keep shexp/PLE/control tensors in original dtype; run shexp/PLE on hub/reference path until separately quantized.
- Pros: matches current evidence and 40/40 routed canaries; minimal risk; enables Wi-Fi/WebGPU distribution of the heavy routed path.
- Cons: not “whole model 4-bit”.

### B. Strict whole-model 4-bit
- Requires quantizing/converting shexp and PLE table (and defining policy for norms/bias/control tensors).
- Pros: aligns literal “4-bit only”.
- Cons: larger scope/risk; PLE table is large and semantically sensitive; needs explicit quality/numerics contract (but no G13 claim).

### C. Hybrid explicit contract
- Routed exps Q4_K + shexp Q4_K/Q8_0 allowed + PLE BF16/Q8_0 allowed, all documented.
- Pros: practical and explicit.
- Cons: needs written acceptance rule.

## Recommendation (minimal)
Adopt **Option A** now for P1/P2/P3 Versus work: distribute/pack only routed Q4_K experts; treat shexp/PLE as separate typed lanes with explicit evidence. Escalate to B/C only by owner decision.

## No-MTP
Unchanged: no MTP/speculative draft path.
