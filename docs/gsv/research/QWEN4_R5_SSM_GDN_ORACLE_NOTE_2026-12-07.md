# QWEN4 R5 SSM/GDN oracle note (2026-12-07, read-only)

**Scope:** evidence for Qwen4/Qwen4exp linear-attention (GDN/SSM) path before implementation. **No parity claim. No G13.**

## Oracle source

- `ggml-org/llama.cpp` master `src/models/qwen4exp.cpp` (fetched 2026-12-07), functions `build_layer_attn_linear`, `build_qkvz`, `build_norm_gated`.

## Local GGUF tensor evidence (blk.0)

- `attn_qkv_gate.weight` `[2048,12288]` (fused qkv+? name in GGUF; llama.cpp qwen4exp loads `wqkv` and `wqkv_gate` separately in the non-fused path) — **layout must be confirmed**.
- `ssm_out.weight` `[4096,2048]`, `ssm_norm.weight` `[128]`, `ssm_conv1d.weight` `[4,8192]`, `ssm_dt.bias` `[32]`, `ssm_a` `[32]`, `ssm_beta_alpha.weight` `[2048,64]` (fused beta+alpha).

## Oracle flow (llama.cpp)

1. `qkvz = build_qkvz(cur, il)` => `qkv_mixed` + `z` (separate `wqkv` and `wqkv_gate` matmuls in observed path).
2. `beta/alpha`: fused `ssm_beta_alpha_cat` matmul => split first `num_v_heads` rows as beta, next as alpha (or separate `ssm_beta`/`ssm_alpha`).
3. `beta = sigmoid(beta)`; `gate = softplus(alpha + ssm_dt.bias) * ssm_a` (A_log.exp form in comment), reshape.
4. Conv state + `ggml_ssm_conv(conv_input, ssm_conv1d)` -> silu.
5. Split conv output into q/k/v by contiguous channels (`head_k_dim*num_k_heads`, same, `head_v_dim*num_v_heads`).
6. `q = l2_norm(q)`, `k = l2_norm(k)` (`build_gdn_l2_norm`).
7. `output = build_recurrent_attn(... q,k,v,gate,beta,state ...)`.
8. `attn_out_norm = rms_norm(output, ssm_norm) * sigmoid(z_2d)` (`build_norm_gated`).
9. reshape and `ssm_out` projection.

## Key risks / unknowns

- Exact qkv/z tensor packing in this Qwen4 GGUF (`attn_qkv_gate` fused name) vs llama.cpp expected tensors.
- `beta_alpha` row order (beta first, alpha second) confirmed by code path but must be validated by canary.
- `build_recurrent_attn` internals/state layout (GGML op) need separate oracle mapping.
- No local SSM/GDN numeric oracle run yet.

## Safe next step

- Map GGUF qkv/z/beta_alpha tensor names to llama.cpp loader names for this model variant.
- Add shape/dequant smoke tests for SSM tensors (R5 prep), then one tiny formula canary only where reference is explicit. No full GDN claim.