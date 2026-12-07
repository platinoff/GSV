# QWEN4 rusty-engine gap audit (2026-12-07, read-only)

**Scope:** read-only code audit vs confirmed Qwen4-35B-A3B GGUF tensor names. No code changes.

## Confirmed by audit

- `src/model.rs` recognizes `qwen4exp/qwen4_moe/qwen4_moe_text/qwen4` (`is_qwen4exp`) and validates basic structure:
  - split GGUF metadata (`split.count` / `split.tensors.count`)
  - `tokenizer.ggml.pre == qwen4`
  - required tensors: `output_hc_norm.weight`, `output_hc_down.weight`, `output_hc_up.weight`
  - then returns early with comment: "verifies structure, not full Qwen4 numerics (QWEN4-RUSTY-FORWARD-06)".
- `src/tokenizer.rs` treats `qwen4` as qwen-family splitter path.
- No `qwen4`/`is_qwen4exp` handling found in `src/forward.rs`, `src/serve.rs`, `src/gguf.rs`.

## Confirmed Qwen4 GGUF tensor families (from B4ak)

Global: `token_embd.weight`, `output.weight`, `per_layer_token_embd.weight` (PLE).
Per block: fused `attn_qkv_gate.weight`; SSM/GDN (`ssm_out`, `ssm_norm`, `ssm_a`, `ssm_dt.bias`, `ssm_conv1d`, `ssm_beta_alpha`); HC (`hc_attn_norm/ffn_norm`, `hc_attn_up/ffn_up`, `hc_attn_down_inject/ffn_down_inject`); MoE FFN (`ffn_gate_inp`, `ffn_*_exps`, `ffn_*_shexp`, `ffn_gate_inp_shexp`).

## Gaps (actionable)

1. **Loader/graph selection:** add qwen4exp forward graph path (not qwen35/qwen35moe).
2. **Tensor loading:** map fused `attn_qkv_gate`, SSM tensors, HC tensors, PLE/per-layer embeddings, output_hc_*.
3. **Block math (needs oracle):** HC residual/norm semantics, fused Q/G/K/V/gate unpacking, SSM/GDN state update, MoE FFN (already understood), final norm/head.
4. **Runtime:** tokenizer/chat template/sampling/stop/EOS already partly there; verify qwen4 template + EOS ids.
5. **Parity harness:** golden canaries per component against llama.cpp (CPU) before mesh wiring.

## Safe order

1. Tensor-name/shape contract tests from local GGUF (read-only).
2. Implement/reference one component at a time with numeric canary (FFN already done in GSV).
3. HC+norm residual semantics (must be oracle-backed).
4. SSM/GDN step (hardest).
5. End-to-end greedy decode parity.

## Not done / not claimed

- No qwen4 forward implementation in rusty-engine today.
- No GSV full-block Qwen4 numerics.
- No G13/quality claim.