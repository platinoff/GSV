# QWEN4 Versus block component map (2026-12-06)

**Scope:** numerics-only planning map. No G13. No full Qwen4 claim.

## Confirmed tensor names (Qwen4-35B-A3B Q4_K_M split GGUF, read-only manifest scan)

Source: `rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001..00003.gguf` (shard1 metadata only; shard2+3 tensor infos).

### Global
- `token_embd.weight` `[2048, 248320]` dtype=8 (Q8_0)
- `output.weight` `[2048, 248320]` dtype=8
- `per_layer_token_embd.weight` `[128, 160003584]` dtype=20 (PLE; very large)

### Per block (blk.0 example; blk.1 confirms same families)
- **MoE routed FFN (verified in GSV):** `ffn_gate_inp.weight` `[2048,256]` F32; `ffn_gate/up/down_exps.weight` Q4_K (256 experts); `ffn_gate/up/down_shexp.weight` Q8_0; `ffn_gate_inp_shexp.weight` `[2048]` F32.
- **Attention/SSM (hybrid):** `attn_qkv_gate.weight` `[2048,12288]` Q8_0 (fused); `ssm_out.weight` `[4096,2048]` Q8_0; `ssm_norm.weight` `[128]` F32; `ssm_a` `[32]` F32; `ssm_dt.bias` `[32]` F32; `ssm_conv1d.weight` `[4,8192]` F32; `ssm_beta_alpha.weight` `[2048,64]` dtype=30.
- **Hyper-connections (HC):** `hc_attn_norm.weight` `[8192]` F32; `hc_ffn_norm.weight` `[8192]` F32; `hc_attn_up.weight` `[256,8192]` Q8_0; `hc_ffn_up.weight` `[256,8192]` dtype=30; `hc_attn_down_inject.weight` `[8192,260]` Q8_0; `hc_ffn_down_inject.weight` `[8192,260]` dtype=30.
- **Not present as simple qwen3 names:** no `attn_norm.weight`, no `post_attention_norm.weight`, no separate `attn_q/k/v/o.weight` in blk.0.

## Interpretation (cautious)

- Architecture is **not** a plain qwen3moe block: it includes hybrid SSM/GDN-like tensors + fused qkv+gate + hyper-connections + PLE.
- GSV has only proven the **MoE FFN slice** numerics (routed+shared expert). This is necessary but far from full-model parity.

## Next code scope (realistic)

1. **GSV (low-risk):** keep FFN mesh evidence; add optional block-level reference composition only where tensor semantics are proven (norm/residual helpers done). Do not guess HC/SSM math.
2. **rusty-engine (primary):** implement/confirm qwen4_moe graph for fused qkv_gate, SSM/GDN state, hyper-connections, PLE, norms, residuals; golden parity vs llama.cpp.
3. **llama-rs:** owner-gated (ECO-8.2) qwen4_moe sys bump only after oracle path is clear.
4. **GSV mesh after oracle:** wire proven block components one-by-one with numeric canaries.

## Owner-gated / blocked

- llama-rs qwen4_moe support: ECO-8.2 / sys bump decision.
- End-to-end quality claim: G13.
- PH-1206/PH-406/PH-1202/PH-A5/G19 unchanged.