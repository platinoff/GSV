# QWEN4-VERSUS-B2b — Q8_0 shared-expert slice evidence (2026-12-06)

**Status:** numerics-only evidence · **Ticket:** `t-1796563673702943600`

## Finding

The earlier B2 "non-finite" read was a debug offset mistake: manifest `offset` is GGUF tensor-data-relative; actual file position is `align_up(data_offset, alignment) + tensor.offset` (rusty-engine loader rule).

For `Qwen4-35B-A3B-Q4_K_M-00003-of-00003.gguf`:
- `data_offset=48022`, `alignment=32` => `data_start=48032`
- `blk.18.ffn_gate_shexp.weight` tensor offset `1272807424` => file pos `1272855456`

## Evidence (blk.18.ffn_gate_shexp.weight, Q8_0 [2048,512], 1048576 values)

- Manual Q8_0 dequant at correct file pos: `bad=0 maxabs=1.2654266 sum=39.329977571964264 first4=[-0.0145971775, 0.004708767, -0.020483136, -0.012478232] last4=[0.02281189, -0.013637543, -0.028266907, -0.0034713745]`
- `rusty dump-f32 ... blk.18.ffn_gate_shexp.weight` (same tensor): `finite=1048576 nan=0 inf=0 maxabs=1.2654266 sum=39.329977571964264` with identical first/last 4 values.
- Conclusion: GSV Q8_0 dequant matches rusty-engine dump for real Qwen4 shared-expert tensor (numerics-only). Prior NaN result was invalid (wrong read position).

## Implication

- `src/boxes/wgpu_dequant.rs` Q8_0 path is numerically consistent for this real tensor.
- Any future manual GGUF reads must add `data_start`.
- moe-pack/manifest_offsets_split already adds `data_start` (correct).