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

## Correctness note (web research, 2026-12-07)

- Web sources checked: llama.cpp/ik_llama.cpp convert/PR notes and GGUF expert-tensor layout docs indicate MoE expert weights are stacked as `blk.N.ffn_{gate,up,down}_exps.weight` (expert dimension present; gate/up split from `gate_up_proj`).
- Local confirmation: `moe-gguf-tensors` shows `blk.0.ffn_gate_exps.weight [2048,512,256]` Q4_K, `blk.0.ffn_up_exps.weight [2048,512,256]` Q4_K, `blk.0.ffn_down_exps.weight [512,2048,256]` Q6_K.
- Action correctness: GSV per-expert byte slicing (`values_per_expert` / 256-blocks) and `routed_expert_real_reference` orientation are consistent with proven L0-L39 mesh evidence. A temporary manual canary NaN was caused by a bad input vector (GSV reference reproduced NaN for same vector), not by GGUF layout; no layout change made. Also deterministic_hidden seed7 token0 plus blk0 expert0 yields NaN in same reference path (expert may be non-top8); parity anchors must use a selected expert-layer-hidden pair from a proven command.
- R3 parity bridge (local): GSV reference anchor L0 E208 seed7/token0 saved (QWEN4_VERSUS_L0_E208_FFN_ANCHOR_2026-12-07.json, sum=4.612756886571, finite). rusty-engine qwen4_l0_e208_ffn_parity_anchor PASS (392deaf, tol 1e-4) using same pack bytes + deterministic hidden + GSV-compatible orientation.
- R3 extended: L1E9/L2E253/L39E224 anchors added (QWEN4_VERSUS_FFN_ANCHORS_L0_L1_L2_L39_2026-12-07.json), rusty-engine qwen4_ffn_parity_anchors_l1_l2_l39 PASS (3db3e88).

## What this is NOT

- Not a full Qwen4 inference/generation path.
- Not attention/GDN/QSA/PLE/hyperconn/norm/embeddings/LM-head/KV-state/MTP/tokenizer/sampling.
- JS Q8_0 shexp path is verified; WASM Q8_0 kernel is still absent.

## Remaining to “works like Qwen4” (steady-state queue)

1. **R3 parity bridge (next):** produce deterministic FFN reference anchors (same seed/hidden as GSV `moe-real-forward`) for selected Qwen4 experts/layers and make rusty-engine/GSV compare to the same numbers (oracle-backed, no guessed layout).
2. **Block graph (oracle-required):** map/implement Qwen4 hybrid block semantics (fused `attn_qkv_gate`, SSM/GDN, HC up/down/inject norms, PLE) with per-component canaries before full block claim. R4 HC oracle+formula ref+real-weight sanity PASS (no oracle parity). R5 SSM/GDN oracle note added (`QWEN4_R5_SSM_GDN_ORACLE_NOTE_2026-12-07.md`). llama-rs oracle path packaged (`QWEN4_LLAMA_RS_ORACLE_BUMP_DECISION_2026-12-07.md`): 0.1.154 too old; 0.1.161 build/API smoke PASS (43/0) but **not full Qwen4 oracle** (predates b12969/PR33626 qwen4 pre-tokenizer, 2026-12-03). Real oracle needs post-b12969 llama.cpp (ECO-8.2 owner-gated).
3. **Runtime path:** embeddings/PLE injection, LM head/output_hc, KV/state, tokenizer/chat template, greedy decode loop, stop/EOS.
4. **Performance/transport:** Q8_0 WASM kernel (optional, JS path works), pack/chunk tuning only with evidence.
5. **Owner-gated:** llama-rs `qwen4_moe` sys bump (ECO-8.2 decision), no G13/quality claim, no PH-1206/PH-406/PH-1202/PH-A5/G19.