# QWEN4 Versus L0-L39 mesh-shexp real forward report (2026-12-07)

**Scope:** numerics-only, no G13, no quality claim.

## Command

```bash
cargo xtask moe-real-forward-mesh-all --start-layer <N> --layers <3|4> --top 8 --shards 1 --wait-secs 180 --seed 7.0 --mesh-shexp --out <batch.json>
```

## What was measured

- Routed path: mesh `*_real` aliases, real orientation `hidden 2048 -> ffn 512 -> hidden 2048`, Q4_K expert-pack.
- Shexp: mesh-dispatched Q8_0 gate/up/down + local gate scalar (`mode=mesh_q8_0`), compared to hub reference (`max_err_vs_hub_reference`).
- Router/top8 selected locally from GGUF manifest; combine on hub.
- No attention/GDN/QSA/PLE/norm/embeddings/LM head/KV/MTP/tokenizer/sampling.

## Coverage

- **L0-L39 (40/40) PASS** with `--mesh-shexp` (all `ok=true`, `all_finite=true`, `mixed_out_len=2048`).
- Total batch wall_secs: 14754.005
- Consolidated JSON: `docs/gsv/research/QWEN4_VERSUS_L0_L39_MESH_SHEXP_2026-12-06.json`.

| Layer | ok | max_err_model | gate_scalar | max_err_vs_hub_ref | mixed_out_len |
|---:|:---:|---:|---:|---:|---:|
| 0 | PASS | 1.169441552e-07 | 0.607272573981 | n/a | 2048 |
| 1 | PASS | 1.186211009e-07 | 0.518999297082 | n/a | 2048 |
| 2 | PASS | 1.191932957e-07 | 0.611448394655 | n/a | 2048 |
| 3 | PASS | 1.187473724e-07 | 0.393340013585 | 3.198333332e-08 | 2048 |
| 4 | PASS | 1.169628052e-07 | 0.488076958359 | 3.512011204e-08 | 2048 |
| 5 | PASS | 1.184127418e-07 | 0.460379794249 | 2.870588689e-08 | 2048 |
| 6 | PASS | 1.181112848e-07 | 0.606258212294 | 2.861827399e-08 | 2048 |
| 7 | PASS | 1.185748997e-07 | 0.522570005313 | 3.296824169e-08 | 2048 |
| 8 | PASS | 1.185542442e-07 | 0.587107943702 | 3.265037191e-08 | 2048 |
| 9 | PASS | 1.189799748e-07 | 0.491023452110 | 2.384524811e-08 | 2048 |
| 10 | PASS | 1.191156160e-07 | 0.527206857281 | 2.349568784e-08 | 2048 |
| 11 | PASS | 1.187668723e-07 | 0.503266680821 | 2.208781569e-08 | 2048 |
| 12 | PASS | 1.191115828e-07 | 0.586798169260 | 3.423612660e-08 | 2048 |
| 13 | PASS | 1.190758878e-07 | 0.662366594440 | 3.398156495e-08 | 2048 |
| 14 | PASS | 1.185315686e-07 | 0.465283013089 | 2.737215699e-08 | 2048 |
| 15 | PASS | 1.184063150e-07 | 0.585625930690 | 5.877831788e-08 | 2048 |
| 16 | PASS | 1.189884542e-07 | 0.510591981894 | 1.899593693e-08 | 2048 |
| 17 | PASS | 1.182175913e-07 | 0.449281972629 | 2.565588975e-08 | 2048 |
| 18 | PASS | 1.190947301e-07 | 0.561186186616 | 5.500423894e-08 | 2048 |
| 19 | PASS | 1.190798664e-07 | 0.529370918597 | 1.889965739e-08 | 2048 |
| 20 | PASS | 1.191488535e-07 | 0.626431029783 | 1.625682017e-08 | 2048 |
| 21 | PASS | 1.166027324e-07 | 0.643419074214 | 2.763151641e-08 | 2048 |
| 22 | PASS | 1.182909419e-07 | 0.562629526115 | 2.954433820e-08 | 2048 |
| 23 | PASS | 1.182631943e-07 | 0.573200397699 | 4.183389984e-08 | 2048 |
| 24 | PASS | 2.282202232e-07 | 0.562285502961 | 3.891770828e-08 | 2048 |
| 25 | PASS | 1.188190524e-07 | 0.581856214822 | 1.702159697e-08 | 2048 |
| 26 | PASS | 1.190640342e-07 | 0.431569888774 | 1.676480488e-08 | 2048 |
| 27 | PASS | 1.183320975e-07 | 0.562372805776 | 2.602975224e-08 | 2048 |
| 28 | PASS | 1.556181317e-07 | 0.452437988709 | 2.170147739e-08 | 2048 |
| 29 | PASS | 1.164687244e-07 | 0.461094470717 | 2.169571109e-08 | 2048 |
| 30 | PASS | 1.180686056e-07 | 0.472405225925 | 2.330771753e-08 | 2048 |
| 31 | PASS | 2.259287699e-07 | 0.514976537092 | 2.084479722e-08 | 2048 |
| 32 | PASS | 1.186531007e-07 | 0.467103468560 | 1.684338724e-08 | 2048 |
| 33 | PASS | 1.175628910e-07 | 0.440269096414 | 1.685853113e-08 | 2048 |
| 34 | PASS | 1.184198197e-07 | 0.462394878658 | 2.125079956e-08 | 2048 |
| 35 | PASS | 1.191923085e-07 | 0.453303199550 | 5.593423136e-08 | 2048 |
| 36 | PASS | 1.188928462e-07 | 0.476596430782 | 7.091051779e-08 | 2048 |
| 37 | PASS | 1.186199730e-07 | 0.459454652567 | 1.143888653e-07 | 2048 |
| 38 | PASS | 2.251724718e-07 | 0.479714694178 | 4.739792059e-08 | 2048 |
| 39 | PASS | 1.724552288e-07 | 0.507866948770 | 2.175538061e-08 | 2048 |

## Notes
- L0-L2 batch JSON predates summary-field addition; `max_err_vs_hub_reference` may be missing in that artifact, but L0-L2 passed with mesh_shexp mode and later batches include the field.
- This is FFN-slice numerics only; not a full Qwen4 inference claim.
