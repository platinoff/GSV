# QWEN4 Versus L0-L39 real mesh forward report (2026-12-06)

**Scope:** numerics-only, no G13, no quality claim.

## Command

```bash
cargo xtask moe-real-forward-mesh-all --start-layer <N> --layers <3|4> --top 8 --shards 1 --wait-secs 180 --seed 7.0 --out <batch.json>
```

## What was measured

- Routed path: mesh `*_real` aliases, real orientation `hidden 2048 -> ffn 512 -> hidden 2048`, Q4_K expert-pack.
- Shexp: hub reference (default path); mesh Q8_0 shexp separately proven by `moe-shexp-mesh-forward` (blk.18, max_err_vs_hub_reference 5.500424e-8).
- Router/top8 selected locally from GGUF manifest; combine on hub.
- No attention/GDN/QSA/PLE/norm/embeddings/LM head/KV/MTP/tokenizer/sampling.

## Coverage

- **L0-L39 (40/40) PASS** (all `ok=true`, `all_finite=true`, `mixed_out_len=2048`).
- Consolidated JSON: `docs/gsv/research/QWEN4_VERSUS_L0_L39_REAL_MESH_2026-12-06.json` (merged batch checkpoints).

## Batch evidence

| Batch | wall_secs | max_err_model (per layer) | gate_scalar (per layer) |
|---|---:|---|---|
| L0-L2 | 575.674 | 1.169442e-7 / 1.186211e-7 / 1.191933e-7 | 0.607273 / 0.518999 / 0.611448 |
| L3-L5 | 623.308 | 1.187474e-7 / 1.169628e-7 / 1.184127e-7 | 0.393340 / 0.488077 / 0.460380 |
| L6-L8 | 621.778 | 1.181113e-7 / 1.185749e-7 / 1.185542e-7 | 0.606258 / 0.522570 / 0.587108 |
| L9-L11 | 817.742 | 1.189800e-7 / 1.191156e-7 / 1.187669e-7 | 0.491023 / 0.527207 / 0.503267 |
| L12-L14 | 744.015 | 1.191116e-7 / 1.190759e-7 / 1.185316e-7 | 0.586798 / 0.662367 / 0.465283 |
| L15-L17 | 756.353 | 1.184063e-7 / 1.189885e-7 / 1.182176e-7 | 0.585626 / 0.510592 / 0.449282 |
| L18-L20 | 833.358 | 1.190947e-7 / 1.190799e-7 / 1.191489e-7 | 0.561186 / 0.529371 / 0.626431 |
| L21-L23 | 734.074 | 1.166027e-7 / 1.182909e-7 / 1.182632e-7 | 0.643419 / 0.562630 / 0.573200 |
| L24-L26 | 749.128 | 2.282202e-7 / 1.188191e-7 / 1.190640e-7 | 0.562286 / 0.581856 / 0.431570 |
| L27-L29 | 812.514 | 1.183321e-7 / 1.556181e-7 / 1.164687e-7 | 0.562373 / 0.452438 / 0.461094 |
| L30-L32 | 798.828 | 1.180686e-7 / 2.259288e-7 / 1.186531e-7 | 0.472405 / 0.514977 / 0.467103 |
| L33-L35 | 865.812 | 1.175629e-7 / 1.184198e-7 / 1.191923e-7 | 0.440269 / 0.462395 / 0.453303 |
| L36-L39 | 1529.989 | 1.188928e-7 / 1.186200e-7 / 2.251725e-7 / 1.724552e-7 | 0.476596 / 0.459455 / 0.479715 / 0.507867 |

## Conclusion

Versus real-orientation MoE FFN path is numerically stable on live mesh for all 40 Qwen4 layers in this probe (max_err_model in ~1.16e-7..2.28e-7 range, all finite). This is **not** a full Qwen4 model run.