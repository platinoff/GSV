# Qwen4 manipulation research: LoRA + NanoJev (no MTP, 4-bit MoE)

**Date:** 2026-12-08  
**Ticket:** `t-1796711303688137200` (QWEN4-RESEARCH-B4cf)  
**Constraints:** MTP forbidden. Only 4-bit MoE allowed (routed experts Q4_K confirmed). No G13/quality claim.

## Sources

- Local: `docs/gsv/WSP_JEV_ASTRA_RESEARCH_2026-11-18.md`, `docs/gsv/NANOJEV_PORT_FEASIBILITY_2026-11-18.md`, `docs/gsv/wsp-battery/WSP_PATCH_CANARY_2026-11-18.md`.
- Web: Qwen4 HF/Unsloth/llama.cpp usage; Atomic Chat Qwen4 uncensored LoRA note (107MB adapter applied to BF16 via llama.cpp `--lora-scaled`).

## Theses

1. **LoRA = low-rank weight delta (manipulation without full retrain).**
   - Form: `W' = W + scale * A*B` (or equivalent) on selected projections.
   - Useful for behavior/style/safety steering with small artifact.
   - In GGUF/llama.cpp ecosystem LoRA can be applied as adapter; for our Rust/WASM Versus we need Rust-side delta application (prefer at dequant/matmul boundary, not by rewriting base Q4_K weights).

2. **NanoJev/WSP lesson = small targeted weight-space edits can have measurable effect, but need verification.**
   - NanoJev (Qwen3-0.6B) used strict capability protocol (frozen cases, replay, SHA256).
   - Astra typed-decisions showed large gain from changing only `scalar.weight` (1024 weights) on NanoJev; but WSP patch canary on MiniCPM-1B showed no fact unlock and broad zeroing broke outputs (negative control). 
   - Implication: manipulations must be **narrow, measured, reversible, and artifact-manifested**.

3. **Qwen4-4bit-MoE-compatible manipulation surfaces (no MTP):**

| Surface | 4-bit MoE compatible | Risk | Notes |
|---|---:|---|---|
| Routed expert gate/up/down LoRA delta (Q4_K base) | Yes | Medium | Apply delta in f32 after dequant or as sidecar; keep base pack immutable. |
| Router/gate_inp bias or tiny weight patch | Yes (small) | Medium/High | NanoJev-like tiny edit; can shift expert selection. Needs routing stats evidence. |
| Shared expert (shexp Q8_0) LoRA/patch | Contract gap | Medium | shexp currently Q8_0; owner said only 4-bit MoE allowed. |
| PLE/per-layer embeddings | No (huge, ggml_type20) | High | Avoid as first manipulation. |
| Attention/output projections LoRA | Possible | Medium | Not MoE expert tensors; separate contract decision. |
| Activation steering (runtime hook) | Yes | Low/Med | No weight change; easiest reversible manipulation. |

4. **Recommended order for GSV (safe):**
   - **M0:** manifest-only "manipulation plan" (no weights changed).
   - **M1:** activation-steering hook in Rusty/Versus (no file mutation), A/B on fixed prompts.
   - **M2:** LoRA sidecar for routed experts only (Q4_K base immutable), applied in Rust/WASM matmul path.
   - **M3:** NanoJev-style tiny weight patch only with frozen battery + rollback + hash manifest (WSP discipline).

5. **Do not do now:** MTP, full retrain, PLE rewrites, blind weight edits, quality claims without oracle parity.
