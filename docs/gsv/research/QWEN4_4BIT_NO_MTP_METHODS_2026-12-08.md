# Qwen4 4-bit MoE methods (no MTP) — research note

**Date:** 2026-12-08  
**Ticket:** `t-1796709961299362600` (QWEN4-RESEARCH-B4cc)  
**Constraints (owner):** MTP forbidden. Only 4-bit MoE allowed. GSV ecosystem/tickets.

## What was checked

- Web: Hugging Face Qwen4 blog/model card, Unsloth Qwen4 docs, llama.cpp Qwen4 GGUF usage, llama.cpp discussion #33910.
- Local: `QWEN4_VERSUS_STATUS_2026-12-06.md`, `QWEN4_LLAMA_RS_ORACLE_BUMP_DECISION_2026-12-07.md`, `QWEN4_R4_HC_ORACLE_NOTE_2026-12-07.md`, `QWEN4_R5_SSM_GDN_ORACLE_NOTE_2026-12-07.md`, this-node smoke result.
- Ecosystem: GSV Versus mesh evidence (L0-L39 routed/real FFN, mesh-shexp), rusty-engine Qwen4 contract tests, llama-rs b12969 wiring.

## Findings (theses)

1. **No-MTP is valid.** llama.cpp Qwen4 examples show MTP as optional (`--spec-type draft-mtp ...`) for speed; baseline inference works without MTP. For GSV/rusty-engine, no-MTP means plain autoregressive prefill+decode only. No speculative draft model/head.

2. **4-bit MoE routed experts are satisfied in this GGUF.** Local dtype evidence (`rusty-engine` test `qwen4_moe_expert_dtype_evidence`, 2026-12-08): `blk.0.ffn_{gate,up,down}_exps.weight` = `Q4_K` (`ggml_type=12`, dims `[2048,512,256]`/`[512,2048,256]`). **But shared expert is not 4-bit:** `blk.0.ffn_{gate,up,down}_shexp.weight` = `Q8_0` (`ggml_type=8`). Router `ffn_gate_inp.weight` = `F32`. So "only 4-bit MoE allowed" is met for routed experts; shared-expert tensors need an explicit owner decision (keep Q8_0 as non-MoE/shared path, or requant to 4-bit).

3. **Versus MoE FFN already proven (numerics, no quality claim).** L0-L39 real-orientation routed FFN mesh PASS and mesh-shexp PASS (40/40, finite, small max_err). This covers MoE FFN math path; not full Qwen4 model.

4. **Full Qwen4 still not end-to-end.** Missing/partial: HC mix/combine full block wiring, GDN/SSM recurrence/state, fused qkv_gate split semantics, PLE/per-layer embeddings, final norm+lm_head, tokenizer/chat-template/runtime decode loop, oracle parity. Qwen4 is hybrid (MoE + GDN/SSM + HC + PLE), so MoE-only pass != model pass.

5. **Oracle status (this node).** llama-rs vendored to `llama.cpp b12969` (`74e7f446`, includes qwen4 pre-tokenizer fix PR #33626) compiles and lib tests 43/0 PASS. Real Qwen4 GGUF load reached tensor mapping but failed on RAM allocation (~18.1GB CPU_REPACK) on 7.4GB/1.3GB-free node; no unknown-arch/pretokenizer error observed. Full oracle smoke needs RAM-safe node.

6. **Memory-safe methods (no MTP, 4-bit MoE):** mmap/lazy loading; per-layer/expert streaming; expert cache/offload (CPU/NVMe); keep only active experts resident; small context; no draft model; disable MTP. For Versus this matches existing L:/pack streaming + mesh-shexp canary.

## Recommended next steps (GSV ecosystem)

- **R-M1 (doc/contract):** define "4-bit MoE only" concretely. Confirmed: routed experts gate/up/down are Q4_K already; shexp is Q8_0, router F32. **Decided A 2026-12-12** (owner delegated the pick): keep shexp Q8_0, scope the contract to routed MoE experts; PLE stays IQ4_NL. No requant.
- **R-M2 (no-MTP runtime):** keep all smoke/decode paths MTP-off; add explicit guard in docs/tests.
- **R-M3 (non-oracle, this node):** continue Qwen4 block-graph non-oracle canaries (HC wiring, GDN/SSM formula/shape, qkv split) using real GGUF tensors; no 20GB load.
- **R-M4 (RAM-safe oracle):** run b12969 llama-rs smoke on node with enough RAM; capture arch/tokenizer/1-2 token logits or tensor dumps for R4/R5 parity.
- **R-M5 (Versus 4-bit):** enforce routed MoE expert quant in {Q4_0,Q4_K,Q4_1} only; if shexp must be 4-bit, requant/pack shexp separately and re-run canary.

## Evidence

- Versus FFN numerics: `QWEN4_VERSUS_L0_L39_REAL_MESH_2026-12-06.*`, `QWEN4_VERSUS_*_MESH_SHEXP_2026-12-06.json`.
- Oracle decision: `QWEN4_LLAMA_RS_ORACLE_BUMP_DECISION_2026-12-07.md` (updated for b12969).
- This-node smoke: load parsed Qwen4 tensors, failed only on 18.1GB CPU_REPACK allocation (RAM limit).
