# QWEN4 Versus block component map (2026-12-06)

**Scope:** numerics-only planning map. No G13. No full Qwen4 claim.

## Verified in GSV (this session)

### FFN / MoE (real Qwen4 35B-A3B Q4_K_M)
- `blk.N.ffn_gate_inp.weight` — router, `[2048,256]` F32 (B1).
- `blk.N.ffn_gate_exps.weight`, `ffn_up_exps.weight`, `ffn_down_exps.weight` — routed experts, Q4_K, packed L0-L39.
- `blk.N.ffn_gate_shexp.weight`, `ffn_up_shexp.weight` — `[2048,512]` Q8_0.
- `blk.N.ffn_down_shexp.weight` — `[512,2048]` Q8_0.
- `blk.N.ffn_gate_inp_shexp.weight` — `[2048]` F32 scalar gate input.
- Proven numerics: routed real-orientation mesh L0-L39 top8 PASS; shexp hub/mcanary/gated forward PASS.

## Expected/likely block components (needs tensor-name confirmation per Qwen4 GGUF)

From rusty-engine qwen35/qwen35moe path and Qwen4 metadata keys (`qwen4exp.ssm.*`, `qwen4exp.attn.*`):

| Component | Likely tensors (to confirm) | Status | Best owner |
|---|---|---|---|
| Token embedding / output | `token_embd.weight`, `output.weight` / tied | not verified | rusty-engine/GSV ref |
| Pre/post norms | `attn_norm.weight`, `post_attention_norm.weight`, maybe `ssm_norm` | not verified for Qwen4 names | rusty-engine first |
| Attention/GDN-QSA | q/k/v/o + GDN/SSM tensors (`ssm_*`, conv/state) | not verified | rusty-engine first, then GSV |
| MoE routed FFN | `ffn_gate_inp`, `ffn_*_exps` | **verified** | GSV done (probe/real-orientation) |
| Shared expert FFN | `ffn_*_shexp`, `ffn_gate_inp_shexp` | **verified** | GSV done |
| Residual wiring | graph composition | not implemented | GSV/rusty-engine |
| HyperConn/PLE/MTP | model-specific tensors | not verified | rusty-engine/owner-gated |

## Next code scope (low-risk, GSV)

1. **Tensor inventory command** for one Qwen4 GGUF: list names/shapes/ggml types containing `norm|attn|ssm|embd|output|rope|mtp|hyper` (read-only).
2. **Reference block glue** (hub-only): RMSNorm + residual add + routed+shexp FFN composition function (no attention yet) with synthetic tests.
3. **Mesh-shexp in full-layer default?** keep optional until full block parity exists.

## Next code scope (rusty-engine)

1. Confirm Qwen4 tensor names and qwen4_moe graph in rusty-engine loader/forward.
2. Implement/verify GDN/QSA + norms + residual for qwen4_moe.
3. Golden parity against llama.cpp/oracle before any GSV mesh wiring.

## Owner-gated / blocked

- llama-rs qwen4_moe support: ECO-8.2 / sys bump decision.
- End-to-end quality claim: G13.
- PH-1206/PH-406/PH-1202/PH-A5/G19 unchanged.