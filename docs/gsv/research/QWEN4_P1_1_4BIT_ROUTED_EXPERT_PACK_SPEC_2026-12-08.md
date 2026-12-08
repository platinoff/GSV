# P1-1 4-bit routed expert-pack spec (Qwen4 Versus, no-MTP)

**Date:** 2026-12-08  
**Ticket:** `t-1796711438922453100`  
**Status:** spec (no 20GB load, no pack build in this step)

## Source

- Local GGUF: `S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf` (+ shards 2-3)
- Mirror: `L:/gsv_mirror/models/gsv-versus-ai/` (packs/manifests when built)

## Dtype contract (evidence 2026-12-08)

- Routed experts: `blk.N.ffn_{gate,up,down}_exps.weight` = **Q4_K** (`ggml_type=12`) ✅
- Shared expert: `blk.N.ffn_{gate,up,down}_shexp.weight` = **Q8_0** (owner decision needed)
- Router: `ffn_gate_inp.weight` = F32
- PLE: `per_layer_token_embd.weight` ggml_type 20

## Pack layout (routed experts only)

Per layer, per expert:
- `gate_q4k`: Q4_K bytes
- `up_q4k`: Q4_K bytes
- `down_q4k`: Q4_K bytes
- manifest: layer, expert_id, offsets, byte_len, ggml_type, dims, sha256

Rules:
- Immutable source GGUF; pack is derived.
- No MTP tensors required.
- 4-bit only for routed expert pack entries (`Q4_K`/`Q4_0`/`Q4_1` allowed by contract; current source is Q4_K).
- shexp packed separately only if owner approves 4-bit conversion; otherwise keep as Q8_0 sidecar with explicit label.

## SSD-like paging

- Read ranges by selected experts only (top-k routing).
- Hotset LRU in RAM budget; spill to mirror/SSD.
- Prefetch by routing history (non-MTP).
- Proof-gated canary before routing to worker.

## Runtime

- Rust hub computes routing and schedules expert matmuls.
- WASM/WebGPU worker executes Q4_K dequant+matmul kernels.
- CPU fallback allowed.
- No MTP/speculative path.