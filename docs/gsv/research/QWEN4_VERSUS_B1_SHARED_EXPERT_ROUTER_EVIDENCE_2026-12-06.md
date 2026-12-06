# QWEN4-VERSUS-B1 — shared-expert/router parity inspect (2026-12-06)

**Status:** read-only evidence (no model code change) · **Ticket:** `t-1796561419070162500`  
**Source:** local Qwen4-35B-A3B Q4_K_M split GGUF (`S:/rust/rusty-engine/data/models/...00001-00003.gguf`) + rusty manifest/inspect.

## Router (routed experts) — confirmed

| Tensor | Shape | Dtype | Count | Notes |
|---|---:|---:|---:|---|
| `blk.L.ffn_gate_inp.weight` | `[2048, 256]` | F32 (`ggml=0`) | 40/40 | Routed-expert router logits matrix (D_MODEL x N_EXPERTS). Matches current Versus `moe_forward` assumption. |

## Shared expert — confirmed (naming differs from “missing”)

| Tensor | Shape | Dtype | Count | Notes |
|---|---:|---:|---:|---|
| `blk.L.ffn_gate_shexp.weight` | `[2048, 512]` | Q8_0 (`ggml=8`) | 40/40 | Shared expert gate projection. |
| `blk.L.ffn_up_shexp.weight` | `[2048, 512]` | Q8_0 (`ggml=8`) | 40/40 | Shared expert up projection. |
| `blk.L.ffn_down_shexp.weight` | `[512, 2048]` | Q8_0 (`ggml=8`) | 40/40 | Shared expert down projection (2 in shard2, 38 in shard3). |
| `blk.L.ffn_gate_inp_shexp.weight` | `[2048]` | F32 (`ggml=0`) | 40/40 | Shared-expert gate/scalar vector (1D). **Not** same shape/role as routed router `[2048,256]`; needs semantics confirmation before wiring. |

## Routed experts (for context)

| Tensor | Shape | Dtype | Count |
|---|---:|---:|---:|
| `blk.L.ffn_gate_exps.weight` | `[2048, 512, 256]` | Q4_K | 40 |
| `blk.L.ffn_up_exps.weight` | `[2048, 512, 256]` | Q4_K | 40 |
| `blk.L.ffn_down_exps.weight` | `[512, 2048, 256]` | Q4_K | 40 |

## Implication for Versus

- Current Versus packs/executes routed experts only (`ffn_*_exps`) + router `ffn_gate_inp`. That matches the L0–L39 numerics smoke slice.
- Shared expert exists and is quantized differently (Q8_0 2D matrices) than routed experts (Q4_K 3D packed tensors). It is **not** included in current `moe_pack`/`moe_forward`.
- `ffn_gate_inp_shexp.weight` (F32 `[2048]`) is an extra shared-expert control tensor; do not confuse with routed router `[2048,256]`.
- Hyper-connection tensors (`hc_*`) are present in GGUF (observed near inspected blocks) and remain out of scope for current Versus FFN-only path.

## Next code slice (after this evidence)

- Add read-only support decision for shared expert: separate pack/alias (`*_shexp`) and explicit dtype handling (Q8_0), plus golden numerics vs rusty-engine/llama.cpp.
- Do **not** claim "works like Qwen4" until shared+norm/residual+attention/GDN/QSA/PLE/MTP path is evidenced.

## Evidence commands

```bash
rusty inspect .../Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf
rusty manifest .../Qwen4-35B-A3B-Q4_K_M-00002-of-00003.gguf
rusty manifest .../Qwen4-35B-A3B-Q4_K_M-00003-of-00003.gguf
# grep tensor names for ffn_gate_inp / ffn_*_shexp / ffn_*_exps
```
