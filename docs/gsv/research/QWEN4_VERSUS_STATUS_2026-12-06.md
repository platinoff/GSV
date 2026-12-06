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
- **JS Q8_0 dequant:** added in mesh worker JS (no WASM Q8_0 kernel yet).

## What this is NOT

- Not a full Qwen4 inference/generation path.
- Not attention/GDN/QSA/PLE/hyperconn/norm/embeddings/LM-head/KV-state/MTP/tokenizer/sampling.
- Routed live path is still synthetic onehot probe convention; real-orientation routed forward is hub-only reference canary (not mesh-dispatched).

## Remaining to “works like Qwen4”

1. Real routed forward in mesh path (correct dims/input, 2048→512→2048) + parity.
2. Shared+routed combine contract in real forward (shape/projection/norm/residual).
3. GDN/QSA attention blocks + states (rusty-engine/Versus).
4. PLE/per-layer embeddings, norms, embeddings/LM head.
5. Tokenizer/chat template/sampling/stop/EOS runtime loop.
6. MTP optional.
7. llama-rs `qwen4_moe` sys bump only with owner/ECO-8.2 decision.
8. End-to-end oracle parity before any quality claim.