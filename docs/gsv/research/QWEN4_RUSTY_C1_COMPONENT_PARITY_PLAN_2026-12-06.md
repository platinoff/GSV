# QWEN4-RUSTY-C1 — Component parity plan for full qwen4_moe graph (2026-12-06)

**Status:** plan/docs-only (no code) · **Ticket:** `t-1796561419146984400` (rusty-engine)  
**Oracle:** llama.cpp qwen4_moe behavior (reference). **No G13/quality claim.**

## Components (in dependency order)

1. **Tokenizer/chat template** — Qwen4 tokenizer (`qwen4`/gpt2 BPE, 248320 vocab), EOS/pad/special tokens, chat template parity fixtures.
2. **Embedding + output head** — token embedding, tied/untied head check, LM head logits golden.
3. **Norms/HC plumbing** — RMSNorm and hyper-connection tensors (`hc_*`) wiring; residual stream parity.
4. **PLE (per-layer n-gram embedding)** — `per_layer_token_embd` lookup/gating/conv path; lazy/offload must preserve values.
5. **Router + MoE FFN** — routed `ffn_gate_inp` + top-8 experts + shared expert (`ffn_*_shexp`, `ffn_gate_inp_shexp`) + combine; golden per-layer.
6. **GDN/SSM blocks** — linear-attention/SSM state path (`ssm_*`, conv/state params), prefill/decode state parity.
7. **QSA/indexer attention** — indexer/top-k block selection + attention output parity.
8. **RoPE/position** — rope theta/section/partial rotary/mrope settings as configured.
9. **MTP (optional)** — draft head/sidecar parity; feature-gated.
10. **End-to-end decode** — fixed prompt/seed logits/token parity against llama.cpp (numerics-only).

## Evidence per component

- tensor names/shapes/dtypes from `rusty inspect/manifest`;
- golden vectors (input, expected output, max_abs_err);
- prefill + 1 decode step at minimum;
- sha256 of model artifacts.

## Suggested order for implementation (rusty-engine)

A. tokenizer/template fixtures  
B. embedding + LM head + norm  
C. routed MoE FFN + shared expert (closest to existing Versus evidence)  
D. PLE  
E. GDN block  
F. QSA/indexer block  
G. full graph + decode  
H. MTP optional

## Risks

- PLE table size (large) needs lazy/mmap strategy.
- GDN/QSA are architecture-specific; no “approximate ok”.
- Shared-expert control tensor `ffn_gate_inp_shexp [2048] F32` semantics must be confirmed before wiring.
- llama.cpp version drift: pin reference build/commit for goldens.