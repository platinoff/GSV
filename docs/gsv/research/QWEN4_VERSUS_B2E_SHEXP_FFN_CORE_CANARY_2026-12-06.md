# QWEN4-VERSUS-B2e — Qwen4 shared-expert FFN core canary (2026-12-06)

**Status:** numerics-only, hub-only reference · **Ticket:** `t-1796564968823907700`

## What was tested

`down(swiglu(gate(x), up(x)))` for real Qwen4 `blk.18` shared-expert tensors (Q8_0), using GSV hub-only reference matvec path.

- gate: `blk.18.ffn_gate_shexp.weight` shard3 [2048,512] Q8_0 (rows=512 cols=2048)
- up:   `blk.18.ffn_up_shexp.weight`   shard3 [2048,512] Q8_0
- down: `blk.18.ffn_down_shexp.weight` shard2 [512,2048] Q8_0
- input: deterministic `x[i]=sin(i*0.001)`, len 2048

## Result

- `ok=true`, `out_len=2048`, `all_finite=true`
- `sum=16.37759019748193`
- `maxabs=7.494101730974186`
- `first4=[-0.28182047649537284, -0.13595053021234108, 0.11381974367774585, -0.9023792550460142]`

## Not included / not claimed

- `ffn_gate_inp_shexp.weight` semantics not wired (unknown role; 1D F32 [2048]).
- No mesh JS/WASM Q8_0 kernel.
- No full Qwen4 graph (attention/GDN/QSA/PLE/norm/residual/MTP).
- No G13/quality claim.