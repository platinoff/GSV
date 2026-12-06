# QWEN4-VERSUS-A4 — Acceptance contract: “Qwen4-capable Versus” (2026-12-06)

**Status:** docs-only contract · **Ticket:** `t-1796561418885118500`  
**Rule:** numerics-first evidence. **No G13. No “quality is good / works like Qwen4 for users”.**

## 1. Definition

“Qwen4-capable Versus” is a staged capability label, not a single binary claim. A slice is accepted only when its evidence bundle passes.

## 2. Component matrix

| Component | Current state (2026-12-06) | Evidence required for acceptance | Gate |
|---|---|---|---|
| Artifact identity | GGUF split sha256 recorded | sha256 for every GGUF/mmproj/MTP/pack manifest used | required |
| Router (routed) | `ffn_gate_inp [2048,256] F32` confirmed; used in smoke | router logits parity/golden on fixed hidden vectors; top-k indices+weights match oracle within tol | numerics |
| Routed experts FFN | L0–L39 PASS on peer39 (`max_err_model ~1e-10`, finite) | per-layer/seed report JSON; `all_finite=true`; `max_err_model<=1e-4` (target tighter 1e-9 where stable) | PASS (FFN-only slice) |
| Shared expert | tensors confirmed (`ffn_*_shexp`, Q8_0; `gate_inp_shexp` F32 [2048]) | dtype-aware load/pack, golden matvec/SwiGLU/out parity, residual composition evidence | open |
| GDN/SSM blocks | not implemented in Versus | stateful kernel parity (prefill/decode), fixed-state numerics golden | open |
| QSA/indexer attention | not implemented in Versus | indexer/top-k block selection parity, attention output golden | open |
| Hyper-connections | tensors present, not wired | HC norm/up/down parity per block | open |
| PLE / per-layer token embedding | tensor present (`per_layer_token_embd`), not wired | lookup/gate/convolution parity; lazy/offload does not change values | open |
| Embedding/LM head/norm | not in Versus slice | token-id embedding + final norm/head logits parity | open |
| Tokenizer/chat template | not in Versus | token ids/EOS/template rendering parity fixtures | open |
| MTP | sidecar/embedded packaging known from refs, not wired | draft/acceptance path numerics; optional perf claim only with benchmark | optional |
| End-to-end decode | not claimed | oracle logit/token parity on fixed prompt+seed; no quality claim | blocked until components pass |

## 3. Evidence bundle (minimum)

For any accepted slice attach:
- command(s) + repo HEAD + artifact paths;
- GGUF/pack sha256;
- JSON result: `ok`, `all_finite`, `max_err_model`, layer/range, seed, wall_secs, peer id(s), chosen experts where relevant;
- golden reference source (rusty-engine/llama.cpp) and tolerance;
- failure/retry log (if any).

## 4. Forbidden claims

- “Works like Qwen4” as general product claim.
- Any G13/image→answer/quality/benchmark-win claim from numerics-only slice.
- “Full model” when only FFN experts are covered.

## 5. Allowed labels

- `Qwen4 FFN expert-pack numerics PASS (layers X-Y, mesh peer39, numerics-only)`.
- `Qwen4 shared-expert numerics PASS` (only after evidence).
- `Qwen4 component parity PASS: <component>` (component-specific).

## 6. Promotion rule

Promote to next stage only after prior stage evidence is committed in docs + ticket note; cross-repo runtime bumps require owner/ECO-8.2 gate.