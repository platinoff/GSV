# QWEN4-VERSUS-B2c — Q8_0 shared-expert hub-only matvec canary (2026-12-06)

**Status:** numerics-only evidence · **Ticket:** `t-1796564115991338400`

## Scope

Hub-only CPU/reference path only (GSV `dequant_q8_0` + `dequant_q8_0_matvec` logic equivalent). No mesh JS/WASM Q8_0 kernel claim. No G13.

## Artifacts

- Model: `S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001..00003-of-00003.gguf`
- shard2 data_offset=8753 align=32 (data_start=8768)
- shard3 data_offset=48022 align=32 (data_start=48032)
- Ground truth: `rusty dump-f32` per tensor.

## Results (blk.18 shared expert, deterministic sin input)

| tensor | shard | dims [ne0,ne1] | rows x cols (matvec) | dequant max_err vs rusty dump | matvec max_err | all_finite |
|---|---:|---:|---:|---:|---:|---:|
| `blk.18.ffn_gate_shexp.weight` | 00003 | [2048,512] | 512x2048 | 0 | 0 | true |
| `blk.18.ffn_up_shexp.weight` | 00003 | [2048,512] | 512x2048 | 0 | 0 | true |
| `blk.18.ffn_down_shexp.weight` | 00002 | [512,2048] | 2048x512 | 0 | 0 | true |

Notes:
- GGUF/ggml matvec orientation used: `rows=ne1`, `cols=ne0` (contiguous ne0).
- This validates GSV Q8_0 dequant+matvec numerics against rusty dump for real Qwen4 shexp tensors.
- Not validated: mesh WGSL/JS Q8_0 kernel, full shared-expert forward composition, attention/GDN/QSA/PLE/MTP.