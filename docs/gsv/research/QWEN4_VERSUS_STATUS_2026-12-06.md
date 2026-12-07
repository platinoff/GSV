# QWEN4 Versus status (2026-12-06)

**Scope:** GSV Versus numerics-only evidence. **No G13. No “full Qwen4 works”.**

## Works now (verified)

- **Model/artifacts (real):** Qwen4-35B-A3B Q4_K_M split GGUF in rusty-engine (`00001..00003`), manifest/inspect/sha256 recorded.
- **Expert pack:** Q4_K routed experts packed for L0–L39 (`L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack/`).
- **Routed FFN probe (mesh):** L0–L39 `moe-forward` PASS on live hub (`127.0.0.1:9999`, peer39), `all_finite=true`, `max_err_model ~5.6e-11..1.16e-10` (3 transient retries passed). L0–L1 `moe-forward-all` PASS.
- **Q8_0 shared expert path (hub reference):** dequant/matvec/tensor_f32_range/weight_store path matches `rusty dump-f32` exactly for blk.18 gate/up/down shexp (`max_err=0`).
- **Gated shared expert core:** `sigmoid(dot(x, gate_inp_shexp)) * down(swiglu(gate(x),up(x)))` canary PASS (blk.18, finite).
- **Live shexp evidence:** `moe-forward` L0 and `moe-forward-all` L0-L1 include `evidence.shexp` (`ok=true`, gate scalars 0.578531 / 0.499999, `out_len=2048`).
- **Real-orientation routed FFN (hub reference):** hidden 2048→ffn 512→hidden 2048 PASS (L00 e0), `out_len=2048`.
- **Routed+shexp combine (hub reference):** 2 routed + gated shexp combine PASS (`out_len=2048`, finite, diff=shexp contribution).
- **Real forward reference (hub):** `moe-real-forward` / `moe-real-forward-all` PASS L0-L2 (router+top8+real routed+shexp+combine, out_len=2048, finite).
- **Real mesh forward (live):** `moe-real-mesh-canary` PASS L0 E0/E1 (out_len=2048, max_err ~1.14e-7/1.17e-7). `moe-real-forward-mesh` L0 top8 PASS. `moe-real-forward-mesh-all` **L0-L39 (40/40) PASS** in batches (top8, numerics-only). Final L36-L39 (1530.0s): max_err 1.188928e-7/1.186200e-7/2.251725e-7/1.724552e-7, gates 0.476596/0.459455/0.479715/0.507867, mixed_out_len=2048. Routed via mesh `*_real` aliases + hub shexp ref.
- **Mesh-shexp full-layer:** **L0-L39 (40/40) `--mesh-shexp` PASS** (batches L0-L2..L36-L39; mode=mesh_q8_0, max_err_vs_hub_reference ~1.6e-8..1.144e-7, mixed_out_len=2048).
- **JS Q8_0 dequant:** added in mesh worker JS; **mesh canary PASS** on peer39 after worker reload (blk.18 gate/up/down Q8_0 matvec max_err_vs_hub_reference 5.871079e-8 / 1.079905e-7 / 5.843606e-8, all finite). **Mesh shexp gated forward PASS** (`moe-shexp-mesh-forward`, blk.18): gate/up/down via mesh Q8_0 + local gate scalar => `max_err_vs_hub_reference=5.500424e-8`, `gate_scalar=0.5611861866156665`, out_len=2048. No WASM Q8_0 kernel yet.

## What this is NOT

- Not a full Qwen4 inference/generation path.
- Not attention/GDN/QSA/PLE/hyperconn/norm/embeddings/LM-head/KV-state/MTP/tokenizer/sampling.
- Routed live path is still synthetic onehot probe convention; real-orientation routed forward is hub-only reference canary (not mesh-dispatched).

## Remaining to “works like Qwen4”

1. Full real mesh forward-all evidence: **L0-L39 top8 proven** (`QWEN4_VERSUS_L0_L39_REAL_MESH_2026-12-06.json/.md`); **`--mesh-shexp` L0-L39 proven** (`QWEN4_VERSUS_L0_L39_MESH_SHEXP_2026-12-06.json/.md` + per-batch artifacts).
2. Q8_0 mesh WASM kernel still absent (JS path verified on peer39). `--mesh-shexp` optional; default keeps hub shexp reference.
3. Norm/residual block composition + shared+routed combine in real forward path. **Prep:** `QWEN4_VERSUS_BLOCK_COMPONENT_MAP_2026-12-06.md`, `rmsnorm`/`residual_add` ref helpers+tests.
4. GDN/QSA attention blocks + states (rusty-engine/Versus).
5. PLE/per-layer embeddings, norms, embeddings/LM head.
6. Tokenizer/chat template/sampling/stop/EOS runtime loop.
7. MTP optional.
8. llama-rs `qwen4_moe` sys bump only with owner/ECO-8.2 decision.
9. End-to-end oracle parity before any quality claim (no G13).