# QWEN4 rusty-engine next plan (2026-12-07)

**Scope:** actionable plan for rusty-engine qwen4exp parity. Numerics-only, oracle-backed. No G13.

## Inputs (already proven)

- GSV FFN-slice numerics: routed real-forward + `--mesh-shexp` L0-L39 PASS.
- Confirmed GGUF tensors (B4ak): fused `attn_qkv_gate`, SSM/GDN (`ssm_*`), HC (`hc_*`, `output_hc_*`), PLE (`per_layer_token_embd`), MoE FFN (`ffn_*_exps/shexp/gate_inp*`), `token_embd`, `output`.
- Gap audit (B4bc): `model.rs`/`tokenizer.rs` have qwen4exp structure-only checks; no forward/serve/gguf qwen4 path.

## Stepwise plan

### R1 — Tensor contract tests (read-only, local GGUF)
- Add ignored/local test that opens Qwen4 split GGUF and asserts required tensor names/shapes/dtypes for blk.0 and globals.
- Gate: test passes on local model files; no runtime math.

### R2 — Config/loader plumbing
- Extend config/model loading for qwen4exp fields used by block (dims, n_heads/groups, ssm params, PLE dims, HC dims).
- Keep qwen35 path unchanged.

### R3 — FFN block parity (lowest risk)
- Reuse/port proven MoE FFN math (routed + shexp gate scalar) with qwen4 tensor names.
- Golden canary: compare one layer FFN output vs GSV reference / llama.cpp oracle.

### R4 — Norm/residual/HC semantics (oracle required)
- Implement HC norm/up/down/inject semantics only after confirming formula from llama.cpp/reference.
- Canaries on small tensors before full block.

### R5 — Fused attention + SSM/GDN
- Unpack `attn_qkv_gate` per confirmed layout.
- Implement SSM/GDN state update step; validate step-by-step canaries (conv, dt/a, state, out).
- Highest risk; do not guess.

### R6 — Embeddings/PLE/LM head
- `token_embd`, `per_layer_token_embd` injection, `output`/`output_hc_*` head path.

### R7 — End-to-end decode parity
- Greedy decode, fixed prompt, compare token ids/logits against llama.cpp.
- Only after R1-R6 component canaries pass.

## Rules

- One component = one canary = one ticket.
- No "works like Qwen4" claim until R7 parity evidence.
- No G13/quality claim.
- Owner/ECO-8.2 gate remains for llama-rs sys bump.