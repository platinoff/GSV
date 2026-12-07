# Versus Qwen4 Full-Engine Plan (2026-12-06)

> **Goal:** evolve GSV Versus from Qwen4 expert-pack FFN numerics to a Qwen4-capable inference path (numerics-first, evidence-gated). Not a G13 claim.
> **Status:** plan + tickets. No owner-gated bump/claim executed.

## 0. Verified baseline (local, 2026-12-06)

- Qwen4-35B-A3B Q4_K_M split GGUF present in rusty-engine (`00001` 11M, `00002` 27G, `00003` 4.6G), sha256 recorded.
- `rusty inspect`: `qwen4exp`, 40 layers, 256 experts / 8 active, `hidden=2048`, `ffn=512`, shared ffn 512, 16/2 heads, GDN+full-attention interval, PLE `[1]` ngram=3, HC 4/256, indexer 4/128 top_k=2048, tokenizer qwen4/gpt2.
- Tensor matrix: `blk.L.ffn_gate_exps/up_exps/down_exps.weight` (Q4_K, 40x3) + `blk.L.ffn_gate_inp.weight` (40) confirmed; `per_layer_token_embd.weight` present; no MTP/vision/mmproj tensors in main split.
- GSV Versus: dtype-aware Qwen4 pack fix committed (`f8ccc65`, `1ecf21a`, test `64a9716`); derived pack `L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack` (40 layers). Live mesh numerics-only smoke PASS L0–L39 (`max_err_model ~5.6e-11..1.16e-10`, `all_finite=true`, peer39). `moe-forward-all` L0–L1 PASS.

## 1. Web research (reinforced, 2026-12-06)

Sources (official/docs/research pages): Qwen Hugging Face model card, Unsloth Qwen4/MTP docs, llama.cpp/ggml-org support notes, vLLM/SGLang day-0 recipes, Tinker AI / DuneBook / local-run guides.

| Area | Confirmed signal | Versus implication |
|---|---|---|
| Architecture | Qwen4-35B-A3B = MoE (35B total, ~3.8B active, 256 routed + 1 shared, top-8) + ~20.5B PLE (layer 2, 16 rows/token) + ~2B MTP; 40 layers = 10×(3 GDN + 1 QSA). | Full "like Qwen4" requires more than expert FFN: router+shared expert+GDN+QSA+PLE+norms+embeddings+LM head. |
| PLE/Engram | PLE is lookup/cached table; llama.cpp uses lazy mmap/offload (`per_layer_token_embd=CPU` / SSD patterns). | Do not put PLE in moe-pack. Add separate lazy source/chunk strategy with checksum evidence. |
| MTP | Qwen4 MTP head embedded/sidecar depending packaging; llama.cpp uses `--spec-type draft-mtp`; SGLang/vLLM expose MTP/NEXTN/EAGLE knobs. | MTP is optional acceleration stage, not required for base correctness. |
| QSA/indexer | QSA picks blocks (indexer, top_k/budget); GDN uses fixed-state SSM path. | Attention path needs dedicated kernel/state design; cannot be approximated by current FFN-only forward. |
| Runtime knobs | llama.cpp: `-fa`, `-ncmoe/--n-cpu-moe`, KV quant, lazy PLE, MTP. vLLM: FP8/NVFP4, tool/reasoning parsers, prefix cache. | Borrow knob semantics for parity checklist; keep GSV runtime Rust-first. |
| Engines | llama.cpp = GGUF oracle; vLLM/SGLang = serving refs; mistral.rs/candle = Rust refs; WebLLM/Transformers.js/wllama = browser refs. | No engine replacement; use for parity/UX decisions only. |

## 2. Gap map (what blocks "works like Qwen4")

1. **Graph coverage gap:** current Versus proves FFN expert matvec numerics only (no attention/GDN/QSA/PLE/hyperconn/embeddings/LM head).
2. **State gap:** no KV cache / GDN SSM state / MTP draft state.
3. **Tokenizer/runtime gap:** no Qwen4 tokenizer/chat-template/sampler/stop/EOS loop in Versus.
4. **Shared expert / routing integration:** router tensor exists; full routing+shared-expert+norm/residual composition not wired as model forward.
5. **llama-rs runtime gap:** qwen4_moe support requires owner-gated sys bump decision (ECO-8.2).
6. **Evidence gap:** need golden numerics per component vs llama.cpp/rusty-engine before any "works like" claim.

## 3. Execution plan (ticketed, staged)

### Stage A — Evidence & contracts (no behavior claim)
- **A1 (GSV, done):** engine landscape + QWEN4 adaptation (`t-1796553877970459100`).
- **A2 (rusty-engine/GSV evidence, done):** tensor/sha256 matrix (`t-1796553878079784500`).
- **A3 (llama-rs decision, done note / gated):** sys bump checklist (`t-1796553878160804600`).
- **A4 (GSV):** define "Qwen4-capable" acceptance contract (numerics-only): component golden vectors, max_err thresholds, no G13. 
- **A5 (GSV):** add reproducible Versus benchmark harness commands + result JSON schema (`moe-forward`, `moe-forward-all`, canary/bench).

### Stage B — Versus FFN-complete (MoE path)
- **B1:** verify router+shared-expert tensor naming/shape parity for Qwen4 (read-only inspect first).
- **B2:** implement shared-expert inclusion in forward (if present in GGUF path) with golden numerics.
- **B3:** add per-layer FFN residual/norm composition only where tensor evidence exists; keep out-of-scope parts explicit.
- **B4:** multi-layer numerics sweep automation (resumable, artifacted JSON report).

### Stage C — Full model components (cross-repo, heavy)
- **C1 (rusty-engine):** Qwen4 graph parity components (embeddings, PLE lookup, GDN/QSA blocks, hyperconn, output head) with golden tests.
- **C2 (llama-rs, owner-gated):** qwen4_moe sys bump after ECO-8.2 decision; load/smoke only.
- **C3 (GSV Versus):** only after C1 evidence, map component kernels to mesh/offload where numerically safe; keep unsupported ops on hub/reference path.

### Stage D — Runtime/serving "like Qwen4" (owner-gated claims)
- **D1:** tokenizer/chat template/EOS/sampling loop integration (reference: llama.cpp/vLLM semantics).
- **D2:** optional MTP draft path (separate ticket, feature-gated).
- **D3:** end-to-end text generation smoke vs oracle (numerics/logit-level first; no quality claim).

## 4. Acceptance gates

- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (affected repo).
- Versus evidence: `ok=true`, `all_finite=true`, `max_err_model` recorded; artifact paths + sha256.
- No G13 / no "model quality is good" claim.
- No blind llama.cpp sys bump; no Python in GSV; no push/`git add -A`.

## 5. Immediate next tickets (create now)

- GSV: A4 acceptance contract for "Qwen4-capable Versus" (docs-only).
- GSV: A5 benchmark harness/report schema for moe-forward/moe-forward-all.
- GSV: B1 shared-expert/router parity inspect (read-only).
- rusty-engine: C1 component parity plan/evidence tasks (separate repo tickets later).
- llama-rs: C2 remains blocked by ECO-8.2 owner decision (existing decision note).

## 6. Tickets (2026-12-06)

- 	-1796561418885118500 [gsv] QWEN4-VERSUS-A4 acceptance contract for Qwen4-capable Versus (numerics-only) — open
- 	-1796561418989947000 [gsv] QWEN4-VERSUS-A5 benchmark harness/report schema for moe-forward runs — open
- 	-1796561419070162500 [gsv] QWEN4-VERSUS-B1 shared-expert/router parity inspect for Qwen4 (read-only) — open
- 	-1796561419146984400 [rusty-engine] QWEN4-RUSTY-C1 component parity plan for full qwen4_moe graph — open

Related done tickets: 	-1796553877970459100 ENG-1, 	-1796553878079784500 QWEN4-RUSTY-WEIGHTS-05, 	-1796553878160804600 QWEN4-LLAMA-SYS-BUMP-DECISION-17, 	-1796553878238910700 QWEN4-VERSUS-BROWSER-ENGINE-NOTES-18.

## 7. Progress update (2026-12-06, session continued)

### Done (numerics-only)
- A4/A5/B1/C1 docs tickets closed (acceptance contract, harness schema, B1 shexp/router evidence, C1 rusty-engine component plan).
- B2a: Q8_0 dequant + matvec + tensor_f32/reference dispatch (wgpu_dequant.rs, moe_forward.rs, wgpu.rs hub-only segment). Synthetic roundtrip PASS.
- B2b: root-cause fixed (manual read used tensor offset without lign_up(data_offset,alignment)). Real blk.18 gate_shexp Q8_0 matches usty dump-f32 exactly.
- B2c: hub-only Q8_0 shexp matvec canary PASS vs rusty dump for gate/up/down (max_err=0, all_finite).
- B2d: ignored weight_store artifact-path test for Q8_0 shexp PASS.
- B2f: fn_gate_inp_shexp semantics confirmed via llama.cpp qwen35moe.cpp (sigmoid(dot(x, gate_inp_shexp)) * shared_out).
- B2g: shexp_gate_scalar + shexp_gated_ffn_core_reference + real canary PASS (gate=0.526456, finite).
- B3a: eport_one_layer attaches fail-open evidence.shexp (GGUF mode); routed output unchanged. Live layer0 shows shexp ok=true gate_scalar=0.578531 out_len=2048.
- B3b/B3c: routed 512 vs shexp 2048 resolved as probe-convention difference (synthetic onehot routed probe vs real hidden->ffn->hidden shexp). No combine.
- B3d: moe-forward-all includes compact shexp summary.
- B3e: q8_0 dtype mapping fixed (fail-closed in mesh JS dequant; hub-only reference path).

### Evidence
- L0-L39 routed pack smoke PASS (max_err ~5.6e-11..1.16e-10), L0-L1 forward-all PASS.
- blk.18 shexp gate/up/down Q8_0 dequant+matvec match rusty dump-f32 exactly.
- Live evidence.shexp present on layer0 (numerics-only).

### Next (GSV-feasible, still numerics-only)
- B4a: JS Q8_0 dequant added (mesh worker) ✅; WASM Q8_0 kernel still absent.
- B4b: real-orientation routed FFN canary PASS (L00 e0, hidden->ffn->hidden, out_len=2048, finite) ✅; shape-compatible with shexp.
- B4c: live moe-forward-all L0-L1 with per-layer shexp summary PASS ✅ (peer39, pack, seed 7.0, 351s; gate_scalar 0.578531/0.499999, out_len 2048, routed max_err ~1e-10).
- B4d: hub-only real-orientation routed+shexp combine canary PASS ✅ (2 routed Q4_K + gated Q8_0 shexp, out_len=2048, finite, max_diff=shexp contribution). Mesh/real forward path still separate.
- B4f: hub-only real forward reference function PASS ✅ (`real_forward_reference_layer`: router+top8+real routed+shexp+combine, L0 finite, mixed_out_len=2048). No mesh dispatch.
- B4h: moe-real-forward L0-L2 seed=7.0 PASS ✅ (gates 0.607273/0.519869/0.610615, mixed_out_len=2048, all_finite).
- B4i: prototype mesh real-orientation dispatch (un_expert_real_mesh, separate *_real aliases) + moe-real-mesh-canary command.
- B4j: live mesh real-orientation canary PASS ✅ (L0 E0 seed=7.0, shards=1, out_len=2048, max_err_model=1.141547e-7, all_finite).
- B4k: live mesh real-orientation L0 E0+E1 PASS ✅ (max_err 1.141547e-7 / 1.173627e-7, out_len=2048).
- B4l: moe-real-forward-all hub-only multi-layer reference + xtask PASS ✅ (L0-L2 seed=7.0, all ok/all_finite, mixed_out_len=2048).
- B4m: moe-real-forward-mesh L0 top2 seed=7.0 PASS ✅ (mesh real routed + hub shexp ref, out_len=2048, max_err=1.169442e-7, mixed_out_len=2048).
- B4n: moe-real-forward-mesh L0 top8 seed=7.0 PASS ✅ (full 8 routed experts via mesh + hub shexp ref, out_len=2048, mixed_out_len=2048, gate=0.607273).
- B4o: moe-real-forward-mesh-all command + L0-L1 top2 live PASS ✅ (mesh real routed + hub shexp ref, all_finite, out_len=2048, exit 0).
- B4p: moe-real-forward-mesh-all L0-L1 top8 live PASS ✅ (373.4s, max_err 1.169441e-7/1.186211e-7, gate 0.607273/0.518999, mixed_out_len=2048, all_finite).
- B4r: moe-real-forward-mesh-all L0-L2 top8 live PASS ✅ (575.7s, max_err 1.169441e-7/1.186211e-7/1.191933e-7, gates 0.607273/0.518999/0.611448, mixed_out_len=2048).
- B4s: --out for mesh-all + L3-L5 top8 live PASS ✅ (623.3s, max_err 1.187474e-7/1.169628e-7/1.184127e-7, gates 0.393340/0.488077/0.460380, mixed_out_len=2048).
- B4t: checkpoint/resume in mesh-all + L6-L8 top8 live PASS ✅ (621.8s, max_err 1.181113e-7/1.185749e-7/1.185542e-7, gates 0.606258/0.522570/0.587108, mixed_out_len=2048).
- B4x: L9-L11 top8 mesh real-forward-all PASS ✅ (817.7s, max_err 1.189800e-7/1.191156e-7/1.187669e-7, gates 0.491023/0.527207/0.503267, mixed_out_len=2048).
- B4y: L12-L14 top8 mesh real-forward-all PASS ✅ (744.0s, max_err 1.191116e-7/1.190759e-7/1.185316e-7, gates 0.586798/0.662367/0.465283, mixed_out_len=2048).
- B4z: L15-L17 top8 mesh real-forward-all PASS ✅ (756.4s, max_err 1.184063e-7/1.189885e-7/1.182176e-7, gates 0.585626/0.510592/0.449282, mixed_out_len=2048).
- B4aa: L18-L20 top8 mesh real-forward-all PASS ✅ (833.4s, max_err 1.190947e-7/1.190799e-7/1.191489e-7, gates 0.561186/0.529371/0.626431, mixed_out_len=2048).
- B4ab: L21-L23 top8 mesh real-forward-all PASS ✅ (734.1s, max_err 1.166027e-7/1.182909e-7/1.182632e-7, gates 0.643419/0.562630/0.573200, mixed_out_len=2048).
- B4ac: L24-L26 top8 mesh real-forward-all PASS ✅ (749.1s, max_err 2.282202e-7/1.188191e-7/1.190640e-7, gates 0.562286/0.581856/0.431570, mixed_out_len=2048).
- B4ad: L27-L29 top8 mesh real-forward-all PASS ✅ (812.5s, max_err 1.183321e-7/1.556181e-7/1.164687e-7, gates 0.562373/0.452438/0.461094, mixed_out_len=2048).
- B4ae: L30-L32 top8 mesh real-forward-all PASS ✅ (798.8s, max_err 1.180686e-7/2.259288e-7/1.186531e-7, gates 0.472405/0.514977/0.467103, mixed_out_len=2048).
- B4af: L33-L35 top8 mesh real-forward-all PASS ✅ (865.8s, max_err 1.175629e-7/1.184198e-7/1.191923e-7, gates 0.440269/0.462395/0.453303, mixed_out_len=2048).
- B4ag: L36-L39 top8 mesh real-forward-all PASS ✅ (1530.0s, max_err 1.188928e-7/1.186200e-7/2.251725e-7/1.724552e-7, gates 0.476596/0.459455/0.479715/0.507867, mixed_out_len=2048). **L0-L39 (40/40) complete.**
- B4ah: consolidated L0-L39 report artifacts (QWEN4_VERSUS_L0_L39_REAL_MESH_2026-12-06.json/.md).
- B4ai: L0-L2 top8 with --mesh-shexp PASS ✅ (1122.1s; gate scalars 0.607273/0.518999/0.611448; mixed_out_len=2048). Summary now includes shexp mode/max_err_vs_hub_reference.
- B4aj: block component map + rmsnorm/residual_add reference helpers/tests (prep for block composition; no GDN/QSA yet).
- B4ak: read-only GGUF tensor scan confirms hybrid Qwen4 block (fused attn_qkv_gate, SSM/GDN, HC, PLE) — not plain qwen3moe layout.
- B4al: generic fn_residual_reference helper+test (composition only; no Qwen4 HC/norm/attn semantics).
- B4am: additive fn_residual (hidden+mixed) fields in real_forward_mesh_layer result (generic composition only).
- B4an: mirrored fn_residual in hub reference layer; hub-only smoke moe-real-forward L0 top2 PASS with residual fields.
- B4ao: L3-L5 top8 --mesh-shexp mesh real-forward-all PASS ✅ (1224.8s; max_err_vs_hub_ref 3.198e-8/3.512e-8/2.871e-8, gates 0.393340/0.488077/0.460380, mixed_out_len=2048).
- B4ap: L6-L8 top8 --mesh-shexp mesh real-forward-all PASS ✅ (1033.4s; max_err_vs_hub_ref 2.862e-8/3.297e-8/3.265e-8, gates 0.606258/0.522570/0.587108, mixed_out_len=2048).
- B4aq: L9-L11 top8 --mesh-shexp mesh real-forward-all PASS ✅ (1083.2s; max_err_vs_hub_ref 2.385e-8/2.350e-8/2.209e-8, gates 0.491023/0.527207/0.503267, mixed_out_len=2048).
- B4ar: L12-L14 top8 --mesh-shexp mesh real-forward-all PASS ✅ (1182.5s; max_err_vs_hub_ref 3.424e-8/3.398e-8/2.737e-8, gates 0.586798/0.662367/0.465283, mixed_out_len=2048).
- B4as: L15-L17 top8 --mesh-shexp mesh real-forward-all PASS ✅ (1040.9s; max_err_vs_hub_ref 5.878e-8/1.900e-8/2.566e-8, gates 0.585626/0.510592/0.449282, mixed_out_len=2048).
- B4at: L18-L20 top8 --mesh-shexp mesh real-forward-all PASS ✅ (1253.8s; max_err_vs_hub_ref 5.500e-8/1.890e-8/1.626e-8, gates 0.561186/0.529371/0.626431, mixed_out_len=2048).
- B4au: L21-L23 top8 --mesh-shexp mesh real-forward-all PASS ✅ (1412.7s; max_err_vs_hub_ref 2.763e-8/2.954e-8/4.183e-8, gates 0.643419/0.562630/0.573200, mixed_out_len=2048).
- B4av: L24-L26 top8 --mesh-shexp mesh real-forward-all PASS ✅ (1396.2s; max_err_vs_hub_ref 3.892e-8/1.702e-8/1.676e-8, gates 0.562286/0.581856/0.431570, mixed_out_len=2048).
- B4aw: L27-L29 top8 --mesh-shexp mesh real-forward-all PASS ✅ (1174.1s; max_err_vs_hub_ref 2.603e-8/2.170e-8/2.170e-8, gates 0.562373/0.452438/0.461094, mixed_out_len=2048).
- B4ax: L30-L32 top8 --mesh-shexp mesh real-forward-all PASS ✅ (854.0s; max_err_vs_hub_ref 2.331e-8/2.084e-8/1.684e-8, gates 0.472405/0.514977/0.467103, mixed_out_len=2048).
- B4ay: L33-L35 top8 --mesh-shexp mesh real-forward-all PASS ✅ (871.1s; max_err_vs_hub_ref 1.686e-8/2.125e-8/5.593e-8, gates 0.440269/0.462395/0.453303, mixed_out_len=2048).
- B4az: L36-L39 top8 --mesh-shexp mesh real-forward-all PASS ✅ (1105.3s; max_err_vs_hub_ref 7.091e-8/1.144e-7/4.740e-8/2.176e-8, gates 0.476596/0.459455/0.479715/0.507867, mixed_out_len=2048). **L0-L39 mesh-shexp complete.**
- B4ba: consolidated L0-L39 --mesh-shexp report (QWEN4_VERSUS_L0_L39_MESH_SHEXP_2026-12-06.json/.md).
- B4bb: moe-gguf-tensors read-only GGUF tensor inventory command (no python).
- B4q: moe-shexp-mesh-canary command added (Q8_0 mesh matvec canary). Initial live run blocked by old hub JS/phone cache.
- B4u: mesh Q8_0 shexp gate/up/down canary PASS ✅ after worker reload (peer39, blk.18: gate max_err 5.871079e-8, up 1.079905e-7, down 5.843606e-8; all_finite).
- B4v: shexp_mesh_gated_forward + moe-shexp-mesh-forward PASS ✅ (peer39 blk.18: mesh Q8_0 gate/up/down + local gate_scalar, max_err_vs_hub_reference 5.500424e-8, gate_scalar 0.5611861866156665, out_len=2048).
- B4w: --mesh-shexp wired into eal_forward_mesh_layer/all (default hub ref unchanged). Live L0 top2 PASS ✅ (mesh_q8_0, gate 0.607273, max_err_vs_hub_ref 1.701806e-8, mixed_out_len=2048).

### Still blocked / cross-repo
- Full Qwen4 graph (embeddings/PLE/GDN/QSA/hyperconn/norm/LM head/KV/MTP/tokenizer/sampling) = rusty-engine/llama-rs work.
- C2 llama-rs qwen4_moe sys bump: owner/ECO-8.2 gated.
- No G13/quality claim.

## 8. Steady-state update (2026-12-07, web-researched)

### Correctness check (web + local)
- Web: llama.cpp/ik_llama.cpp convert paths expose MoE experts as stacked GGUF tensors lk.N.ffn_{gate,up,down}_exps.weight (gate/up split from gate_up_proj; expert dimension present). This matches local Qwen4 GGUF inventory.
- Local: lk.0.ffn_gate_exps/up_exps [2048,512,256] Q4_K, lk.0.ffn_down_exps [512,2048,256] Q6_K, shexp Q8_0 [2048,512].
- GSV slicing/orientation is proven by real mesh evidence (L0-L39 routed + L0-L39 mesh-shexp PASS). A temporary manual NaN canary was caused by a bad input vector (same NaN reproduced by GSV reference) and was removed; no layout change.

### Progress (done)
- B4ba: consolidated L0-L39 mesh-shexp report.
- B4bb: moe-gguf-tensors read-only GGUF inventory xtask.
- B4bc: rusty-engine qwen4exp gap audit (structure-only; no forward/serve/gguf path).
- B4bd: rusty-engine R1-R7 next plan.
- B4be/B4bf: rusty-engine qwen4 tensor-contract tests (local ignored) PASS.
- B4bg/B4bh/B4bi: rusty-engine Q4_K/Q8_0 dequant smokes + regression anchors PASS.
- B4bk (R3 parity bridge): GSV reference anchor L0 E208 (seed7/token0) + rusty-engine dequant+matmul parity PASS (`392deaf`, tol 1e-4); evidence `docs/gsv/research/QWEN4_VERSUS_L0_E208_FFN_ANCHOR_2026-12-07.json`.
- B4bl (R3 extend): anchors L1E9/L2E253/L39E224 (seed7/token0) + rusty-engine parity PASS (`3db3e88`); evidence `docs/gsv/research/QWEN4_VERSUS_FFN_ANCHORS_L0_L1_L2_L39_2026-12-07.json`.
- B4bm (R3 extend): anchors L10E77/L20E19/L30E208 + rusty-engine parity PASS (`19112d7`); same evidence JSON updated.
- B4bn (R4 prep): HC oracle semantics note from llama.cpp qwen4exp (uild_hc_mix/build_hc_combine) saved as QWEN4_R4_HC_ORACLE_NOTE_2026-12-07.md; no implementation claim.
- B4bo (R4 formula ref): hc_mix_reference/hc_combine_reference + synthetic test PASS (ormula-only, no real-weight parity).
- B4bp (R4 prep): rusty-engine real HC tensor load smoke PASS (fb98177; norm F32 shard2, attn down/up Q8_0 shard3, ffn up BF16 bytes).
- B4bq (R4 sanity): real-weight HC mix sanity PASS on blk0 fused down_inject (00f4bb2, finite mixed/inject; no oracle parity). Master fused semantics confirmed from llama.cpp source.
- B4br (R5 prep): SSM/GDN oracle note from llama.cpp qwen4exp (uild_layer_attn_linear, fused beta_alpha, qkv/z, norm_gated=sigmoid) saved; no impl claim.
- B4bs (R5 prep): SSM/GDN tensor load smoke PASS (rusty-engine a333adf; blk0 qkv_gate Q8_0, ssm_out Q8_0, beta_alpha BF16, dt/a/conv/norm F32).
- B4bw (R4 sanity+): real-weight HC combine sanity (real inject + synthetic block_out) PASS in rusty-engine (d973485, non-oracle).
- B4bx (R5 sanity): real-weight SSM beta_alpha split sanity PASS in rusty-engine (9672661; 32 beta + 32 alpha, sigmoid beta finite, non-oracle).
- B4by (R5 sanity): real-weight SSM gate formula sanity PASS in rusty-engine (`f7b6e44`; beta=sigmoid, gate=softplus(alpha+dt)*ssm_a, real a/dt; non-oracle).
- B4bz (R4 sanity): real-weight HC FFN mix sanity PASS in rusty-engine (`0353ac3`; bf16 down_inject/up + f32 norm, finite, non-oracle).
- B4ca (R5 sanity): real-weight SSM norm sanity PASS in rusty-engine (ca33e03; ssm_norm F32 [128], rmsnorm finite, non-oracle).
- B4bt/bu/bv (R4/R5 oracle path): 0.1.161 smoke build PASS (43/0) but web-confirmed insufficient for full Qwen4 GGUF oracle (needs llama.cpp >= b12969/PR33626 qwen4 pretokenizer, 2026-12-03). Best plan: keep 0.1.161 as experiment only; real oracle = owner-gated post-b12969 llama-rs vendor/bump on RAM-safe node; parallel non-oracle R4/R5 prep only; no 20GB load on 7.4GB box.

### Next (evidence-gated)
1. **R3 parity bridge (GSV+rusty-engine):** deterministic FFN anchor for one Qwen4 expert/layer using GSV-proven reference (outed_expert_real_reference / real-forward deterministic hidden) and same bytes; record anchor JSON; rusty-engine compares to same expected values.
2. **R4 HC/norm semantics (oracle-required):** confirm hc_* / output_hc_* formulas from llama.cpp/reference before coding.
3. **R5 SSM/GDN (oracle-required):** per-component canaries (conv/dt/a/state/out) against oracle.
4. **R6-R7:** PLE/embeddings/head then greedy decode parity.

### Hard gates
- No Python in GSV. No git add -A. No push. No G13/quality claim.
- Do not guess HC/SSM/GDN layout/semantics; require oracle or reference canary.
