# QWEN4 R4 HC oracle note (2026-12-07, read-only)

**Scope:** evidence for Qwen4/Qwen4exp hyper-connection semantics before any GSV/rusty-engine HC implementation. **No parity claim. No G13.**

## Oracle source (web)

- `ggml-org/llama.cpp` `src/models/qwen4exp.cpp` (fetched raw: `6c5afc86a/src/models/qwen4exp.cpp`).
- Public PR/commit references also show `qwen4exp` HC tensors (`hc_attn_norm/down/up/inject`, `hc_ffn_*`, `hc_head_*`) and graph wiring.

## Confirmed tensor mapping (local GGUF observation)

- Per layer (observed in Qwen4-35B-A3B Q4_K_M split):
  - `blk.L.hc_attn_norm.weight` `[8192]` F32 (shard2)
  - `blk.L.hc_attn_down_inject.weight` `[8192,260]` Q8_0 (shard3) — **fused name** (down+inject?) vs llama.cpp separate `hc_attn_down`/`hc_attn_inject`; needs oracle confirmation.
  - `blk.L.hc_attn_up.weight` `[256,8192]` Q8_0 (shard3)
  - `blk.L.hc_ffn_norm.weight` `[8192]` F32
  - `blk.L.hc_ffn_down_inject.weight` `[8192,260]` BF16 (dtype 30)
  - `blk.L.hc_ffn_up.weight` `[256,8192]` BF16 (dtype 30)
- Head: `output_hc_norm.weight` `[8192]`, `output_hc_down.weight` `[8192,256]`, `output_hc_up.weight` `[256,8192]` (names differ from llama.cpp `hc_head_*` naming; mapping must be verified).
- Shape hint: `8192 = hc*n_embd (4*2048)`, `256 = hc_lr`, `260 = 256+4 = hc_lr + hc` (consistent with fused down+inject). **Hypothesis only; requires oracle.**

## Semantics (from llama.cpp `qwen4exp` master, verified 2026-12-07)

`build_hc_mix(x, w_norm, w_down, w_up, w_inject, w_down_inject, il)` where `x` is wide residual `[n_embd, hc, T]`:
1. `xn = mul(rms_norm(x, eps), w_norm)` (grouped over one stream), reshape `[hc_dim, T]`.
2. **Fused path (our GGUF):** `lo_inject = mm(w_down_inject, xn)` where `n_lo = ne1-hc`; scale combined by `1/hc`; split first `n_lo` rows = `lo`, last `hc` rows = `inject` (already scaled). **Separate path:** `lo = scale(mm(w_down,xn),1/hc)`, `inject = scale(mm(w_inject,xn),1/hc)`.
3. `gate = mm(w_up, silu(lo))` (raw), then `gated = xn * sigmoid(gate)`.
4. `mixed = mean over hc streams` (`1/hc`) => `[n_embd, T]`.
5. return `{mixed, inject}`.

`build_hc_combine(residual, block_out, inject, il)`:
1. `w = 2*sigmoid(inject)` reshaped `[1, hc, T]` (inject already scaled in mix).
2. return `residual + repeat(block_out)*w`.

GGUF mapping (master): supports both separate (`hc_attn_down` + `hc_attn_inject`) and fused (`hc_attn_down_inject` = down rows then inject rows). Our local GGUF uses fused form.

Graph usage (qwen4exp): init wide residual as `hc` copies of embedding; for each layer: `mixed=hc_mix(attn)` -> attn/linear block -> `res=hc_combine(res, cur, inject)` -> `mixed=hc_mix(ffn)` -> ffn -> `res=hc_combine(...)`; final `build_hc_mix` with head norm/down/up (no inject) -> output projection.

## Implications for our plan

- R4 is not "simple norm": it requires wide residual stream `[n_embd,hc,T]` through the whole block graph.
- `hc_attn_*` / `hc_ffn_*` are pre-mixer weights (norm/down/up/inject), not plain per-token RMSNorm weights.
- Our existing `rmsnorm` helper is only a primitive; it is not sufficient for HC mix.
- Safe next code step: implement pure HC mix/combine reference functions with synthetic unit tests matching formula; then real-weight canary against llama.cpp/oracle dump (required before claiming parity).

## Not done

- No real Qwen4 HC numeric canary (no llama.cpp intermediate dump/oracle run in this session).
- No GSV/rusty-engine HC implementation yet.
- No full Qwen4 block graph.
