# `gsv-versus-ai` 4-bit Q4_K `qwen35moe` on what we have (~7.4 GB total / ~806 MB free + SSD + partial experts + minimal cluster) — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: `superpowers:subagent-driven-development` (recommended) or `superpowers:executing-plans`. `- [ ]` tracking. **Read-only research has been done; this plan does NOT execute, does NOT claim a runnable model, does NOT unblock `G13`, does NOT push.** 

**Goal (honest):** Run what is actually achievable for `gsv-versus-ai-full-q4k.gguf` (`qwen35moe`, Q4_K/Q6_K 733 tensors, ~21.2 GiB, `runnable=false`) on what we have (**not 24 GB; ~7.4 GB total / ~806 MB free** `gsv_mds`; no big node), **partial expert loading + SSD offloading**, **one hub laptop + proof-bearing peers**, **numerics-only**; and honestly scope what requires **owner-gated `PH-406` + `PH-1206` + `PH-1202` + `G13`**. **`no token; no image→answer; no product-quality; no quality claim.`**

**Premise (user):** **not 24 GB; no such hardware; no big node; `PH-A5` closed**; actual `gsv_mds` ~**7.4 GB total / ~806 MB free**; ~28 GB disk free; need `gsv-versus-ai` 4-bit quant; **partial expert loading + SSD**; **even one hub laptop in a cluster**; research correct methods in **other engines today**; plan.

**Architecture:** 
- **Non-expert + attention + GDN + router + embedding + output + KV + `ssm.*` resident; routed experts `top_k=8/256` streamed;** shared expert resident. 
- **`gsv-versus-ai-full-q4k.gguf` source immutable; derived `gasv.expert-pack.v1` 4096 `expert-major` pack on L:; no re-quant; no second pack.** 
- **byte-range + `gguf` `data_start` + `tensor_offset` + `expert*stride`; sha256 fail-closed; `register_tensor`; `register_expert_range`; `read_chunk_artifact`; `read_ranges_coalesced`; `weight_store`.** 
- **SSD: range-read + bounded cache + prefetch + pin + watermark; Windows no `io_uring`/`madvise`/large-pages; mmap optional NOT relied upon; `O_DIRECT` only A/B; no `cargo clean`; no `target/live` kill.** 
- **`weights_matvec` + `golden-x` + `proof_gate` + `PH-A1` + `PH-A2` + `SCALE-1a` + `PEER-1` + `Semaphore(2)` + `proof bootstrap matmul64`;** one lap per token; batch prefill; not EP/all-to-all on WiFi. 
- **minimal cluster:** hub `:9999` + **one** proof-bearing peer (VERS-MIN); `concurrent_limit=1`; `concurrent=1`; `SCALE-1 parked`; no `:8091`; no `:20128`. 

**Tech Stack:** Rust **1.100.1** `stable-x86_64-pc-windows-gnu`, `cargo xtask`, `tokio`, `serde`, `sha2`, `memmap2`(optional, not relied on), `wgpu`/WebGPU/WASM `mesh-wasm`, `rusty-engine`, **GSV `moe_forward`/`moe_pack`/`weight_store`/`wgpu`**, `L:/gsv_mirror`, `gasv.expert-pack.v1`, Q4_K/Q6_K, `weights_matvec`, `ExpertCache`, `HotExpertSet`, `mesh-wasm`, **MSYS2 bash**. **No Python; no Node hub.** 

**Spec:** research `GSV_STREAMING_OFFLOAD_RESEARCH_2026-11-26`, `GASV_ENGINE_LANDSCAPE_MOE_ADAPTATION_2026-11-26`, `VERSUS_MINIMAL_CLUSTER_FEASIBILITY_2026-11-27`, `VERSUS_WORKING_MODEL_PLAN_2026-11-27`, `docs/superpowers/plans/2026-11-21-gsv-full-4bit-moe-cluster-plan`, `2026-11-21-gsv-versus-ai-wgpu-cluster-skeleton`, `rusty-engine` `PH-406/1206`, **external engines** (this plan §8). 

## Global Constraints

- **Honest boundary.** `gsv-versus-ai-full-q4k` `runnable=false`. **`numerics_only`; `no_quality_claim`; `not a model forward`**; `handoff_hidden` no attention/GDN/residual/RMSNorm; `no KV` (GSV lane); no oracle; **no `image→answer`; no `G13`; no `PH-1202/406/1206`; no `G19`; no `PH-A5`.** **`G13 blocked`.** No `blocked→open`, `blocked→done`, no no-start. 
- **`PH-406`, `PH-1206`, `PH-1306`, `PH-A3`, `PH-A5`, `PH-1202`, `PH-1204`, `PH-1205`, `PH-404` NVMe, `SCALE-1`, `BENCH-2`, `G19`, `G13`, `PH-A5`** are **owner-gated**. Do not execute. 
- **Owner-closed hardware.** `PH-A5` `closed forever`; no extra hardware; **not 24 GB; ~7.4 GB total / ~806 MB free**; `S0 disk gate`; no target/live kill; no `cargo clean`. 
- `stable-x86_64-pc-windows-gnu`; `1.100.1`; `unset RUSTUP_TOOLCHAIN`; `unset CARGO_TARGET_DIR`; `MSYS2 bash`. 
- **No `git add -A`, no no-verify, no `git push` mid-drain, no `git push` MCP, no `data/*`, no `.env`, no keys, no secrets, no `target/live` kill, no `rebook`, no `:8091`, no `:20128`, no OmniRoute start, no tunnel, no `products/open`, no `products/open` MCP.** 
- **`numerics-only` evidence `max_err_model < 1e-4`, `golden-x`, sha256, `all_finite`, no NaN/Inf.** No `quality`. 
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo xtask sync`, `mirrors`, `rules-check`, `fingerprint`, `gsv-loc-audit`, no no-verify. 
- **Don't pad; no TBD; no placeholders; no invented facts; no `PH-*` invented.** 

---

## 0. Correct-method findings (research summary)

### Our repo canon

- `moe_forward.rs`: `ExpertAddr`, `ExpertRole`, `byte_range`, `manifest_offsets`, `register_expert_range`, `register_expert_if_absent`, `registered_aliases`, `router_logits`, `top8_experts`, `swiglu`, `combine`, `run_expert`, `report_one_layer`, `report_all_layers`, `handoff_hidden`, `HotExpertSet`, `should_prefetch`, `prefetch_policy`, `concurrency_decision`, `Semaphore(2)`, `numerics_only`, `no_quality_claim`. 
- `moe_pack.rs`: `gasv.expert-pack.v1`, `PACK_ALIGN=4096`, `role_len`, `pack_layer`, `pack_expert_ranges`, `read_pack_entry`, sha256 once, immutable source, **`q4k_gate_up_q6k_down`**. 
- `weight_store.rs`: `CentralWeightStore`, `register_tensor`, `read_chunk`, `read_chunk_artifact`, `read_ranges_coalesced`, `ChunkCache 256MiB`, `LOAD-0..6`, `wgpu_weights`, `ARTIFACT_SOURCES`, `mirror_inventory`. 
- `wgpu.rs`: `weights_matvec`, `weights_matvec_reference[_segment]`, `golden-x`, `max_err_model`, `MAX_FLOPS`, `MAX_CONCURRENT`, `proof_gate`, `PH-A1`, `PH-A2`, `SCALE-1a`, `PEER-1`, `Semaphore(2)`, `WGPU_VERIFY_PERMITS`, `register_tensor`, `register_expert_range`, `chunk raw`, `x-gsv-key`. 
- `rusty-engine`: `moe_layer_forward_cached`, `moe_block_forward`, `PH-403b`, `PH-404`, `PH-404a/b`, `ExpertCache`, `PH-405/405b/405c/407`, `moe_expert_loader` **A1**, `q35moe_topology` **A2**, `PH-406 pure half`, `PH-1206 pure prep`, **no runner `arch=qwen35moe`**, `model.rs` `is_moe`, `q35`/`gdn`, `Q35Runner` dense, `output head`, `PH-1202` no golden. 
- `VERS-MIN`: numerics-only FFN **YES**; real model forward **NO**; `VERS-GGUF-MIN2` recipe; `PH-406/1206/PH-A5/G13`. 
- `VERS-PLAN`: **A0/A1/A2** safe; **B1 PH-406 / B2 PH-1206 / B3 PH-1306 / B4 G13** owner. 

### External engines today (research, not canon, no endorsement of `:8091`/`:20128`)

- **SGLang Paged Experts** `--enable-paged-experts`, `--paged-experts-num-resident K|auto`, `--paged-experts-enable-disk`, `--paged-experts-host-memory-gb`, `expert_pack`; K-slot GPU table; host pinned; NVMe third tier; **never write back; O_DIRECT; no CPU in step; bit-identical; prefill reads whole tier; single-chunk prefill;** `Marlin` noise; `--enable-deterministic-inference`. 
- **llama.cpp** `mmap`, `--no-mmap`, `--cpu-moe`, `--n-cpu-moe`, `-ot`, `--fit`, `--moe-cache-mib`/`--moe-cache`, `-ngl`, `-ncmoe`, `--load-mode dio`/`none`, `--mlock`, `ggml-rpc-server` `--rpc`, `-sm`, `--tensor-split`, `llama.cpp-WebGPU`, `llama.cpp-omni mtmd`, `Q4_K/Q6_K`, `qwen35moe`, `GDN`, `MTP` (not adopted), `ggml`. **PR #25294 stream MoE routed experts from disk; PR #31469 `--moe-direct-io` + `--moe-pack-dir` + `MOE_DROP_MMAP` + `io_uring` + `KICK`/`WAIT`.** 
- **MoE-Infinity** EAM + prefetch + caching + 3-tier. **KTransformers `kt-kernel`.** **PowerInfer** activation-sparsity + hot-expert. **Strata/PolyStrata** expert-pack + slot pool + `grouped_mm` + adaptive cache + router-lookahead + readahead + prefetch threads + `MADV_SEQUENTIAL` (N/A Windows) + hot profile. **SGLang/vLLM EP** all-to-all **rejected on WiFi**. **exo** RAM-weighted/topology **ideas only; no Windows; no verification; no exo**. **llama.cpp RPC** `:50052` **unauthenticated fragile; trusted LAN only; reject**. **vLLM `--cpu-offload-gb --cpu-offload-params experts` no cache/disk** vs SGLang paged. **Transformers/Accelerate whole-expert-bank no cache** reject. **Ray/KubeRay/Kthena k8s** owner-gated N/A. 
- **Principles.** stream only routed experts; bound cache; prefetch; pinned; pack contiguous; sha256; **bit-identical/`max_err`**; **proof before ready**; one network lap/device/token; batch prefill; no EP on WiFi; **runnability not speed; SSD-bound; compare output only with same placement; no quality unless G13.** 

### Correct method for `gsv-versus-ai`

1. Keep artifact `L:.../gsv-versus-ai-full-q4k.gguf` immutable. Build/use `gasv.expert-pack.v1` `expert-pack`. 
2. Address per `(layer,expert,role)`. `data_start`. `stride`. `len`. `ggml_type`. `Q4_K 144/256`, `Q6_K 210/256`, `gate/up 589824`, `down 860160`, `expert 2,039,808`, `layer 522,190,848`. 
3. sha256 fail-closed. register. bound cache. prefetch. pin shared. no re-quant. no second pack. no weights in git. 
4. `weights_matvec` for expert matvec + `golden-x` + `proof_gate`. **Current GSV lane reuses its own reference, not rusty `moe_layer_forward_cached`.** 
5. `numerics-only` until **PH-406 + PH-1206** + **PH-1202/G13**. 

---

## Sub-projects

### SP-V0 — Honest baseline + inventory (non-owner; read-only first)

**Files:** `docs/HANDOFF_NEW_SESSION.md`, `docs/NEXT_SESSION_PROMPT.md`, `docs/gsv/GSV_AGI_PATH.md`, `docs/gsv/GSV_TECH_ROADMAP.md`, `docs/gsv/FUNCTION_MANAGEMENT.md`, `docs/gsv/research/*`, `docs/gsv/tickets.jsonl`, `S:\rust\rusty-engine\docs\roadmap.md`, `L:/gsv_mirror/...`. **Test:** `cargo xtask sync`, `mirror-inventory`, `rules-check`, `cargo test`.

- [ ] **V0.1** Read canon + confirm `G13`,`PH-A5`,`PH-406`,`PH-1206`,`PH-1202`,`G19`,`PH-1306`,`numerics-only`,`runnable=false`. 
- [ ] **V0.2** `cargo xtask mirror-inventory [--verify] [--data-dir L:/gsv_mirror/wgpu_weights]`; `cargo xtask mirror-inventory --data-dir L:/gsv_mirror/models/gsv-versus-ai/expert-pack`. 
- [ ] **V0.3** Verify artifact `qwen35moe`, **733**, F32/Q4_K/Q6_K, ~21,166,255,488 B, `runnable=false`, sha256 `2f37d609...01383`, `n_kv=53`, `n_vocab`, `n_experts`, `top_k`, `n_layers`, `full_attention_interval`, `recurrent_layers`. `rusty inspect`, `rusty validate`, `rusty manifest`, `rusty artifact-report`. 
- [ ] **V0.4** `cargo test`, `clippy -D`, `fmt`, `sync`. `cargo run --bin gsv-loc-audit`. 
- [ ] **V0.5** Record **no `:8091`, no `:20128`, no `:9800`, no target/live kill, no `git add -A`, no no-verify, no `cargo clean`, no no-start, no no-quality`.** 

### SP-V1 — Artifact + derived expert-pack (`gasv.expert-pack.v1`)

**Files:** `src/boxes/moe_pack.rs`, `src/boxes/moe_forward.rs`, `L:/gsv_mirror/...`. 

- [ ] **V1.1** `cargo xtask moe-pack --artifact L:/gsv_mirror/models/gsv-versus-ai/gsv-versus-ai-full-q4k.gguf --out L:/gsv_mirror/models/gsv-versus-ai/expert-pack --layer N` (all 40; `experts-LNN.pack` + `manifest-LNN.json`). 
- [ ] **V1.2** Verify `PACK_ALIGN=4096`, `payload_bytes`, `len`, `offset`, `sha256`, `schema`, `quant_layout`, `256`, `experts`, per-layer `522,190,848`, total `20,887,633,920`. 
- [ ] **V1.3** **Don't assume "full-q4k".** `ffn_down_exps` mixed Q4_K/Q6_K; `moe_pack` uniform `q4k_gate_up_q6k_down`; `moe-forward` no-pack uses manifest `ggml_type`. Verify both paths. **No re-quant; no re-write source.** 
- [ ] **V1.4** `cargo test -p gsv` `moe_pack`, `moe_forward`. `fmt/clippy`. 

### SP-V2 — Byte-range + SSD offloading + `weight_store` (partial expert loading)

**Files:** `src/boxes/moe_forward.rs`, `moe_pack.rs`, `weight_store.rs`, `wgpu_dequant.rs`, `wgpu.rs`, `server/mod.rs`. 

- [ ] **V2.1** `ExpertAddr::byte_range`, `manifest_offsets`, `rusty manifest`. 
- [ ] **V2.2** `read_chunk_artifact`, `register_tensor`, `register_expert_range`, `read_chunk`, `read_ranges_coalesced`, `merge_sources`. 
- [ ] **V2.3** sha256 fail-closed. `source=artifact`. `dtype`. `ggml_type`. `bytes`. `dims`. `total_bytes==expected`. 
- [ ] **V2.4** `LOAD-0`, `LOAD-1`, `LOAD-2` `GSV_WGPU_CHUNK_CACHE_MB=256`, `LOAD-5`, `LOAD-6`, `x-gsv-key`. `chunk raw`. 
- [ ] **V2.5** `LOAD-3` `read_ranges_coalesced` **do NOT wire** (MOD-5 9× slower); measure first. **LOAD-4 done**; `MOD-5` no. 
- [ ] **V2.6** **SSD correct:** sorted gap-merged pread; parallel readers; persisted pack; `4096`; no reliance on mmap page cache; no `io_uring`/`madvise`/large-pages on Windows; `O_DIRECT`/`SEQUENTIAL_SCAN` only A/B; **no no-start.** 
- [ ] **V2.7** `mirror-inventory`. tests. 

### SP-V3 — `ExpertCache` + `HotExpertSet` + prefetch + watermark

**Files:** `rusty-engine/src/cache.rs`, `moe.rs`, `S:/rust/GSV/src/boxes/moe_forward.rs`, `moe_pack.rs`, `weight_store.rs`. 

- [ ] **V3.1** `ExpertCache` `get_or_load`, `prefetch`, `put`, `set_pinned`, `evict_to`, `evict_next_use`, `get_or_load_with_hints`. 
- [ ] **V3.2** `HotExpertSet` `EXPERT_BYTES=2,039,808`, `pin`, `LRU`, `Belady`, `MOD-1`, `MOD-4`, `should_prefetch`, `prefetch_policy`, `watermark`. 
- [ ] **V3.3** `routing_stats`, `hot_experts`, `gini`, `entropy`, `routing_lookahead`, `next_use`, `routing_profile`, `moe-routing-profile`, `moe-hotset`. 
- [ ] **V3.4** **Honest:** cache **equivalent output** but `cache 3.03x slower when all fit RAM`; hot-cache pays if concentrated; `PH-404 NVMe` NOT done (=`PH-406`); `SCALE-1` parked. 
- [ ] **V3.5** hot-set sizing `top-8`, `16 hot`, `256`, `prefill 8/decode 4`, `256MiB`; budget to fit what we have (~7.4 GB total / ~806 MB free; not 24 GB). 

### SP-V4 — `weights_matvec` + proof + minimal cluster + concurrency

**Files:** `src/boxes/wgpu.rs`, `src/server/mod.rs`, `src/boxes/moe_forward.rs`. 

- [ ] **V4.1** `weights_matvec`, `x_spec`, `x`, `shards`, `group`, `partial`, `row_start/end`. 
- [ ] **V4.2** `golden-x` `weights_matvec_reference_segment`, `max_err_model < 1e-4`, `all_finite`, no NaN/Inf. 
- [ ] **V4.3** `proof_gate`, `PH-A1`, `PH-A2`, `proof bootstrap matmul64`, `within_quota`, `measured`, `proofs_fresh`, `readiness_hint`, `probation`, `no lockout`. 
- [ ] **V4.4** `SCALE-1a`, `PEER-1`, `FW-7`, `FWD-8 retry3`, `PH-A1`, `PH-A2`. 
- [ ] **V4.5** `Semaphore(2)`, `MAX_TASKS=32`, `MAX_PEERS=50`, `concurrent=1`, `max_inflight=2`, `GSV_WGPU_MAX_CONCURRENT_PER_PEER`. 
- [ ] **V4.6** **VERS-MIN recipe:** `target/live`, `:9999`, **one proof-bearing peer**, `matmul64`, `--shards`, `--pack`, `--wait-secs`, `moe-forward`, `moe-forward-all --layers 2..4`, `moe-expert-canary`, `max_err<1e-4`, stable hub, no `target/live` kill, no second pack, no re-quant, no `git add -A`. 
- [ ] **V4.7** **no EP/all-to-all on WiFi**; no `:50052` unauth RPC; no `exo`; no `k8s`; no `PH-A5`. 

### SP-V5 — numerics-only streaming 4-bit MoE FFN (what already works; NOT model)

**Files:** `src/boxes/moe_forward.rs`. 

- [ ] **V5.1** `moe-forward`, `moe-forward-all`, `moe-expert-canary`, `moe-bench`, `moe-pack`, `moe-routing-profile`, `moe-hotset`. 
- [ ] **V5.2** evidence `numerics_only`, `no_quality_claim`, `max_err`, `golden-x`, `bit-identical`, `sha256`. 
- [ ] **V5.3** `moe-forward-all` `handoff=zero_padded_512_to_2048_no_attention_no_norm`, **no KV**, no attention/GDN/norm; **do not call it model forward.** 
- [ ] **V5.4** `cargo test`, `clippy`, `sync`. 

### SP-V6 — Research correct methods in other engines today

**Files:** `docs/gsv/research/...`. 

- [ ] **V6.1** Compare **SGLang Paged Experts**, **llama.cpp** `mmap/cpu-moe/moe-cache/PR#25294/PR#31469`, **MoE-Infinity**, **KTransformers**, **PowerInfer**, **Strata/PolyStrata**, **exo**, **llama.cpp RPC**, **vLLM EP**, **SGLang EP**, **Ray/k8s**, **Transformers/Accelerate**, **llama.cpp-WebGPU**. 
- [ ] **V6.2** Note **Windows** no `io_uring`/`madvise`/large-pages; `mmap` caution; `O_DIRECT`; `SEQUENTIAL_SCAN`. 
- [ ] **V6.3** Reject **EP/all-to-all on WiFi**, unauth RPC, `exo`, `MTP`, `NVFP4/FP4`, `k8s`, **no quality without G13**, `no silent changes`. 
- [ ] **V6.4** docs. no changes. 

### SP-V7 — [OWNER-GATED] `PH-406` real GGUF/pack expert binding

**Files:** `rusty-engine/src/moe.rs`, `moe_expert_loader.rs`, `cache.rs`, `src/bin/rusty.rs`. 

- [ ] **V7.1** Wire `moe_expert_loader::load_expert_gguf` / `pack_expert_ranges` into `moe_layer_forward_cached` `load`. Real `ExpertWeights`. `arch=qwen35moe`. 
- [ ] **V7.2** `ExpertCache` + `set_pinned` + `evict_next_use` + `get_or_load_with_hints`. **PH-404 NVMe**; **SSD**. 
- [ ] **V7.3** `register_expert_range` + `read_chunk_artifact` + `weight_store`. 
- [ ] **V7.4** real-tensor canary vs golden `max_err<1e-4`. 
- [ ] **V7.5** **owner-go.** Not started here. `PH-404 done; PH-406 owner-gated.` 

### SP-V8 — [OWNER-GATED] `PH-1206` `qwen35moe` runner + `PH-1306`

**Files:** `rusty-engine/src/runner35.rs`, `model.rs`, `q35.rs`, `gdn.rs`, `forward.rs`, `moe.rs`, `q35moe_topology.rs`, `bin/rusty.rs`, `serve.rs`, `src/bin/gsv_xtask.rs`. 

- [ ] **V8.1** `arch=qwen35moe` dispatch. 
- [ ] **V8.2** Compose `MoeBlockTopology` + `q35` + `gdn` + `moe_layer_forward_cached` + **shared** + `ffn_gate_inp_shexp` + `RMSNorm`/`residual` + embedding + **output head** + **KV + GDN state** + `argmax`. 
- [ ] **V8.3** `active_experts`. `rusty serve`. `PH-1306`. 
- [ ] **V8.4** **greedy parity vs `llama.cpp-omni` `qwen35moe` oracle** (`PH-1206`); **`PH-1305` dense NOT transfer**. `PH-403b`. 
- [ ] **V8.5** **owner-go.** `PH-1206 permanently owner-gated`. `PH-A5 closed`. Not started. 

### SP-V9 — [OWNER-GATED] `PH-1202` oracle + `PH-1204/1205`

- [ ] **V9.1** `llama.cpp-omni mtmd` `qwen35moe`/vision **golden on disk**; `PH-1202`. 
- [ ] **V9.2** trained image→text alignment; `<image>`; `PH-1204`; `PH-1205`; no image→answer. 
- [ ] **V9.3** **owner.** `PH-1202` not unblocked. 

### SP-V10 — [OWNER-GATED] `G13`

- [ ] **V10.1** `G13` `blocked`. 
- [ ] **V10.2** `load/infer smoke`, `NaN/Inf`, `quality eval`, `parity`, **owner-approved runtime + RAM/node**. 
- [ ] **V10.3** `runnable full LLM` **only after G13 green**. No silent unblock; no `blocked→done`. `numerics-only` until then. 

---

## 8. External-engine comparison table

| Engine / method | What it does | Safe to borrow? | Not to claim |
|---|---|---|---|
| **GSV (this repo)** `moe_forward`/`moe_pack`/`weight_store`/`wgpu` | byte-range + sha256 + pack + `weights_matvec` + `golden-x` + `proof_gate` + `HotExpertSet` + `Semaphore(2)` + **numerics-only FFN** | **yes** | full model, `G13`, `PH-406/1206` |
| **SGLang Paged Experts** | K-slot + host + NVMe + never-write-back + bit-identical + disk `O_DIRECT` | ideas; not adding SGLang | unpatched bit-identical for Marlin; `:20128`; `:8091`; EP |
| **llama.cpp `mmap`/`cpu-moe`/`n-cpu-moe`/`-ot`/`fit`/`moe-cache`/`ggml-rpc`** + **#25294/#31469** | page cache / CPU experts / expert cache / out-of-core `io_uring` pack | ideas; we are Rust+WGPU+mesh | `:50052` unauth; `mmap` reliance; `cargo clean` |
| **MoE-Infinity** | EAM + prefetch + caching + 3-tier | ideas `PH-A3/PH-404` | claim MoE-Infinity; `PH-A5` |
| **KTransformers** | `kt-kernel`, router-aware hot-expert, CPU/GPU offload | ideas `PH-404` | add dependency; no repo here |
| **PowerInfer** | activation-sparsity + hot-expert prefetch | ideas | claim PowerInfer |
| **Strata/PolyStrata** | expert-pack + slot + `grouped_mm` + readahead + prefetch + hot profile + `MADV_*` | ideas | claim Strata; CUDA; Windows `madvise`; `qwen35moe` G13; no `@` (separate artifact) |
| **exo** | topology-aware, `--no-worker`, `exo` LAN | placement only `PH-A1/PH-A2` | exo; no Windows; no verify; `:52415`; no `:8091` |
| **llama.cpp RPC** `ggml-rpc-server` | pooled RAM + `tensor-split` + `rpc` | capacity research | `:50052` unauth fragile; **no EP on WiFi**; `:8091`/`:20128` |
| **vLLM EP** + `cpu-offload` | expert-parallel + DP; `cpu-offload` experts | research `PH-A1`; `PH-1206` reference | EP on WiFi; `:20128`; `:8091`; claim vLLM; no cache vs SGLang |
| **SGLang EP** | `expert_pack`; `--enable-paged-experts` | compare | claim SGLang; `:20128`; `:8091`; no verify |
| **Ray/KubeRay/k8s/Kthena** | orchestration | owner research | no k8s here; `:8091`; no no-start |
| **Transformers/Accelerate** | module offload whole expert bank | reject for MoE | claim |
| **llama.cpp-WebGPU** | browser GPU | research | claim; our `mesh-wasm` separate; no quality |
| **`llama.cpp-omni` `mtmd`** | vision oracle | `PH-1202` | no golden on disk; no image→answer |

---

## Honest verdict

- **Feasible now (no owner):** numerics-only **streaming 4-bit MoE FFN** + **expert-pack** + **partial expert loading** + **SSD range-read + sha256** + **bounded cache + prefetch + pin** + **`weights_matvec` + `golden-x` + `proof_gate`** + **one hub + one proof peer** + **`numerics-only`**. 
- **Already implemented in GSV/rusty-engine** (see `VERSUS...`, `GSV_STREAMING...`, `PH-404`, **A1**, **A2**, **LOAD-***, `VERS-MIN`). 
- **NOT feasible now as stated:** **full runnable `gsv-versus-ai-full-q4k` `qwen35moe`**, **full model forward**, **image→answer**, **quality**, **`G13`**, **`PH-1202`**, **`PH-406`**, **`PH-1206`**, **`PH-A5`**, **`PH-1306`**. **`runnable=false`.** 
- **What we have + SSD + partial experts + minimal cluster is enough for `numerics-only` streaming** (not 24 GB; ~7.4 GB total / ~806 MB free), but **not** for unproven full `qwen35moe` + quality without **owner + `PH-406` + `PH-1206` + `PH-1202` + `G13` + `PH-A5` reality + `SCALE-1`**. **`PH-A5` closed.** 
- **Your premise (partial expert loading + SSD + even one hub + minimal cluster) is correct** for the **numerics-only** lane and matches **SGLang Paged Experts + llama.cpp `--moe-direct-io` + MoE-Infinity + KTransformers + Strata + our `moe_forward`**; it does **not** by itself create model semantics or `G13`. 

**Correct order:** **SP-V0 → SP-V1 → SP-V2 → SP-V3 → SP-V4 → SP-V5 → SP-V6**; then **owner-gated SP-V7 → SP-V8 → SP-V9 → SP-V10.** 

**Bottom line.** Do not claim `gsv-versus-ai` is runnable. On what we have + SSD + partial expert loading + minimal cluster (not 24 GB; ~7.4 GB total / ~806 MB free), the honest deliverable today is **numerics-only streaming 4-bit `qwen35moe` FFN evidence**, which **GSV already implements**. Full model + quality + `G13` require **owner-gated `PH-406`/`PH-1206`/`PH-1202`/`G13` + `PH-A5` + oracle + RAM**. 

**Sources.** repo + `GSV_STREAMING_OFFLOAD_RESEARCH`, `GASV_ENGINE_LANDSCAPE`, `VERSUS_*`, `G13`, `PH-*`, `moe_*`, `weight_store`, `wgpu`, `moe_expert_loader`, `q35moe_topology`, `cache`, `moe`, `model`, `runner35`, `q35`, `gdn`, `forward`, `infer`, `quant`, `qmat`, `PolyStrata`, `STREAM-1`, `GSV plan 2026-11-21`, `L:/gsv_mirror`; **external SGLang Paged Experts; llama.cpp mmap/`cpu-moe`/`moe-cache`/`ggml-rpc`/`llama.cpp-WebGPU`/`omni`/`mtmd`/PR#25294/PR#31469; MoE-Infinity; KTransformers; PowerInfer; Strata/PolyStrata; exo; llama.cpp RPC; vLLM; SGLang; Ray/k8s; Transformers.** No changes made; no execution; no `:8091`; no `:20128`; no `git push`; no `git add -A`; no no-verify; no secrets; no `cargo clean`; no `target/live` kill; no no-start; no `PH-*` invented; **no `G13`; no `PH-A5`; no `PH-406`; no `PH-1206`; no `PH-1202`; no `G19`; no `PH-1306`; no `PH-404 NVMe`; no `SCALE-1`; no `BENCH-2`.**
