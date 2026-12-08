# Qwen4 manipulation contract (M0, no-MTP, 4-bit MoE)

**Date:** 2026-12-08  
**Ticket:** `t-1796711433246243000` (P4-M0)  
**Status:** spec only (no weight mutation)

## Constraints

- MTP forbidden.
- Routed MoE experts are 4-bit (`Q4_K`) in source GGUF: allowed manipulation surface.
- `shexp` is Q8_0, `router` F32, `per_layer_token_embd` ggml_type 20 — **not** "4-bit MoE routed expert" surfaces; require separate owner decision.
- No G13/quality claim. No blind weight edits.

## Allowed manipulation modes (in order)

### M1 — Activation steering (runtime, reversible)
- Where: Rusty engine / Versus inference hook (residual or selected projection output).
- Form: `x := x + alpha * v` or clamp/scale mask, feature-flagged.
- Artifacts: JSON manifest (layer, vector hash, alpha, prompt set, result).
- Rollback: disable flag.

### M2 — Routed-expert LoRA sidecar (preferred weight manipulation)
- Target: routed experts only (`blk.N.ffn_{gate,up,down}_exps.weight`, Q4_K).
- Base: immutable GGUF/pack; never rewrite Q4_K base.
- Form: sidecar `A/B` or sparse delta applied in f32 after dequant / around matmul:
  - `y = matmul(dequant(W_q4k), x) + scale * B(A(x))`
- Rust/WASM: compute delta in Rust; WASM kernel gets optional delta buffer.
- Manifest: base hash, tensor name, rank, scale, A/B hashes, target layers/experts.
- Rollback: remove sidecar.

### M3 — NanoJev/WSP tiny weight patch (high discipline)
- Only after frozen battery + hypothesis.
- Max scope: explicit tensor + index range; no full-tensor zeroing except canary control.
- Requires: before/after hash, prompt battery, rollback artifact, owner go.

## Forbidden in M0/M1/M2

- MTP/speculative decode.
- Rewriting base GGUF/pack in place.
- PLE mass edits.
- Untested broad zeroing/randomization.
- Claims of quality/parity improvement without evidence.

## Evidence required per manipulation

- Base model hash + tensor/pack hash.
- Exact layer/tensor/expert ids.
- Before/after outputs on fixed prompt set.
- Routing/latency/err metrics (for Versus).
- Rollback command/path.
