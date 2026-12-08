# QWEN4 P3-2g — GDN/delta-net recurrence source-grounded contract (minimal)

**Date:** 2026-12-08  
**Status:** source-grounded evidence (no runtime oracle, no MTP, no quality claim)  
**Source:** vendored `llama.cpp b12969` (`74e7f446`) `src/models/models.h` + `src/models/delta-net-base.cpp` + `src/models/qwen4exp.cpp`.

## GDN L2 norm
`build_gdn_l2_norm(ctx, x, eps)` (models.h):
- `n = x->ne[0]`
- returns `ggml_scale(ggml_rms_norm(x, eps/n), 1/sqrtf(n))`

Used by qwen4exp on `q_conv` and `k_conv` with `eps = hparams.f_norm_rms_eps`.

## Delta-net core (`build_delta_net`)
Inputs/shapes asserted (delta-net-base.cpp):
- `q,k`: `[S_k,H_k,n_tokens,n_seqs]`
- `v`: `[S_v,H_v,n_tokens,n_seqs]`, `S_k==S_v`, `H_v % H_k == 0`
- `g`: `[1 or S_v, H_v, n_tokens, n_seqs]`
- `b`: `[1, H_v, n_tokens, n_seqs]`
- `s` (state): `[S_v,S_v,H_v,n_seqs]`

Call:
- `result = ggml_gated_delta_net_ext(ctx0, q,k,v,g,b,s, nullptr,nullptr,nullptr,nullptr,false)`
- output view: `[S_v,H_v,n_tokens,n_seqs]`
- new_state view: `[S_v,S_v,H_v,n_seqs]` (tail of result)
- returns `{output, new_state}`.

## qwen4exp recurrent path
- qkv mixed comes from conv(silu) split into q/k/v (see P3-2c).
- `q,k = build_gdn_l2_norm(..., f_norm_rms_eps)`.
- `beta = sigmoid(beta)`; `gate = -A_log.exp() * softplus(alpha + ssm_dt_bias)`.
- `build_recurrent_attn(...)`:
  - normal path: `build_delta_net(q,k,v,g,b,s)` then copy `new_state` into `ssm_states_all` view for kv_head.
  - replay path (`rs_replay`): uses pending k/v/g/b buffers and `ggml_gated_delta_net_ext` with replay inputs.
- output is gated RMSNorm with `z`: `rmsnorm(output, ssm_norm) * sigmoid(z_2d)`, then reshape/proj (`ssm_out`).

## Implication for Rusty P3
- Rusty needs a delta-net/GDN recurrence kernel or a strict oracle-backed reference path; no guessing.
- State layout/shape must match `[head_v_dim, head_v_dim, num_v_heads, n_seqs]` and conv state layout from `build_conv_state`.
- Full numeric parity still blocked on RAM-safe oracle/runtime fixtures. No MTP.