# Qwen4 4-bit MoE Versus (Rust/WASM) — execution plan

**Date:** 2026-12-08  
**Ticket:** `t-1796710822000744900` (QWEN4-VERSUS-EPIC-4BIT)  
**Status:** planning (evidence-gated)

## Goal

Зробити Qwen4-35B-A3B робочим у екосистемі GSV через **Rusty engine + Versus**:

- **4-bit MoE only for routed experts** (shexp stays Q8_0, PLE IQ4_NL; no MTP) — P0-1 decided A 2026-12-12.
- **Partially distributed Versus** з mirror (SSD-like paging) по Wi-Fi кластеру.
- **WebGPU hybrid** (browser/phone/PC workers) + CPU fallback.
- Максимум **Rust + WASM** (JS only thin glue where required by browser APIs).
- GSV оркеструє; llama-rs/rusty-engine — локальні плагіни/двигуни.

## Hard constraints

- **MTP FORBIDDEN** (owner). No speculative draft, no `--spec-type draft-mtp`, no MTP head decode path.
- No G13 / no quality claim until full oracle parity + real end-to-end evidence.
- No PH-1206/PH-406/PH-1202/PH-A5/G19 scope creep.
- No Python product files in GSV; no `git add -A`; no blind `cargo update`.
- Source of truth model: local `S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf`.

## No-MTP guard (P0-2)

- CLI/runtime: do not expose or enable MTP/speculative flags for Qwen4 path.
- Tests/docs: any Qwen4 run example must omit MTP; grep guard for `draft-mtp`/`mtp` decode flags in GSV/rusty-engine Qwen4 scripts.
- Oracle smoke: load/infer without MTP only.
- Performance work allowed only via non-MTP methods (paging/cache/4-bit kernels/scheduling).

## Current evidence (facts)

- Routed MoE experts are **Q4_K** (`blk.0.ffn_{gate,up,down}_exps.weight`, ggml_type=12). Shared expert is Q8_0; router F32 (dtype evidence 2026-12-08).
- Versus FFN numerics PASS L0-L39 (routed real mesh + mesh-shexp), no quality claim.
- llama-rs b12969 wiring compiles/tests 43/0; Qwen4 load reached tensor mapping but OOM on 7.4GB node (18.1GB CPU_REPACK). Full oracle needs RAM-safe node.
- Mirror/pack streaming exists (LOAD-0..6, expert-major pack, chunk/range reads).

## Target architecture (Rust/WASM)

```text
GGUF (Q4_K_M, local)
  -> Rust mirror/index/pack builder (GSV xtask/rusty-engine)
  -> L:/mirror packs (SSD-like, immutable source)
  -> Versus hub (Rust, GSV)
       -> paging/cache (hotset LRU, range reads, per-layer stream)
       -> scheduler (no MTP, prefill/decode, proof-gated)
       -> Wi-Fi mesh (HTTP/WS)
            -> WebGPU/WASM workers (browser/phone/PC)
            -> CPU workers (fallback)
  -> Rusty engine block graph (Rust)
       -> token/logits/output
```

## Capability map (borrowed by research; implement in Rust/WASM)

| Source engine | Capability to borrow | GSV/Rusty adaptation | MTP |
|---|---|---|---|
| llama.cpp | mmap/lazy GGUF, tensor metadata, `--no-mmap`/lazy, MoE expert offload/cache | Rust range-read/mmap-like paging from mirror packs; no draft | no |
| llama.cpp ggml | Q4_K dequant/matmul kernels | existing Rust/WASM Q4_K path; keep routed experts 4-bit | no |
| vLLM | paged scheduling idea for KV/block memory | KV block allocator in Rust (future, post-graph) | no |
| SGLang | scheduler/runtime separation | hub scheduler vs worker kernels split | no |
| WebLLM/MLC | WebGPU+WASM browser runtime model | Versus WASM kernels + browser worker protocol | no |
| TensorRT-LLM/FasterTransformer | fused kernels concept only | Rust/WASM fused ops later; correctness first | no |
| llama-rs (local) | oracle/reference runtime | RAM-safe oracle dumps for R4/R5 only | no |

## Phases (tickets)

### P0 Contract (now)
- **P0-1** 4-bit contract: routed experts Q4_K required; **DECIDED A (2026-12-12, owner delegated the pick)**: shexp stays Q8_0 and the contract is scoped to routed MoE experts (60 MiB total difference, see `QWEN4_SHEXP_PLE_4BIT_SCOPE_2026-12-12.md`). (dtype evidence: routed Q4_K, shexp Q8_0, router F32, PLE ggml_type20).
- **P0-2** No-MTP guard: docs/tests/CLI flags reject/avoid MTP path. **DONE (8e5e1dc).**
- **P0-3** Mirror source-of-truth manifest: Qwen4 GGUF + pack hashes + dtype evidence.

### P1 Versus 4-bit MoE data plane (Rust)
- **P1-1** Expert-major Q4_K-only routed pack builder (gate/up/down Q4_K). Shexp handled per P0-1.
- **P1-1b DONE** Routed expert inventory: 40 layers × 3 = 120 routed tensors, all Q4_K; 120 shexp Q8_0.
- **P1-1c/d DONE** Q4_K routed expert packs built on mirror: `L:/gsv_mirror/models/gsv-versus-ai/qwen4-expert-pack/` layers L00-L39, 40/40 manifests+packs, 256 experts/layer, 452984832 bytes/layer, gate_type=12(Q4_K). No MTP. L: 13G free.
- **P1-3 DONE (40/40 sweep)** rebuilt Q4_K routed pack canaries PASS (2026-12-08, no MTP, numerics only, live hub/mesh). L0-L39 all `ok=true`; max_err range `5.645e-11 .. 1.161e-10` (sample: L0 9.167e-11, L1 7.978e-11, L10 8.330e-11, L20 5.713e-11, L30 1.148e-10, L39 1.122e-10).
- **P1-2** SSD-like paging: range-read windows, hotset LRU, per-layer stream, resident budget.
- **P1-3** Proof-gated numerics canary per layer (routed experts only) on Wi-Fi mesh.

### P2 WASM/WebGPU hybrid cluster
- **P2-1** WASM Q4_K matmul kernel parity (routed experts) + JS glue minimization. Kernel + parity done (QWEN4-VERSUS-P2-1a); page wiring feature-detected (P2-1b); artifact rebuild pending (wasm-opt hangs in the agent harness).
- **P2-2** Worker protocol: capability/dtype/proof/latency, chunk fetch from mirror, no MTP. Done: capability wire exposes adapter/device_class/features, dtypes, proofs_fresh/proofs_total and R1 latency_ms (P2-2a/P2-2b); chunk fetch from mirror already existed (octet-stream + sha256 + IndexedDB); no MTP path.
- **P2-3** Hybrid scheduler: CPU fallback, GPU preferred, partial distributed layers. Hub-side covered: `ranked_peers` tiers (fresh EWMA → fresh proofs → stale proofs → probation) + f16 nudge, quota-aware best peer, block ops browser-only, poll fallback to any alive peer, shard groups; anchor `weights_matvec_cpu_fallback_reaches_ready_native_peer`. Page CPU-only WASM worker mode implemented and E2E-verified in the in-app browser (P2-3b, `?cpu=1`: probe ops + hub-verified minilm chain, 19 done / 0 failed).

### P3 Rusty engine full Qwen4 block graph
- **P3-1** HC mix/combine wiring (real layout) with canaries.
- **P3-2** GDN/SSM/linear-attn path (qkv_gate split, conv/state, beta/alpha/dt/a, out/norm).
- **P3-3** PLE/per-layer embeddings + final norm/lm_head.
- **P3-4** Tokenizer/chat-template/decode loop (no MTP), RAM-safe oracle parity.

### P4 Manipulation (LoRA/NanoJev, no-MTP, 4-bit MoE)
- **P4-M0** Manifest/spec only: manipulation contract (no weight mutation). **IN PROGRESS.**
- **P4-M1** Activation steering hook (runtime, reversible, no file mutation), fixed-prompt A/B evidence.
- **P4-M2** Routed-expert LoRA sidecar (Q4_K base immutable; delta in f32 at dequant/matmul boundary; Rust/WASM). **DONE** Rust side `e5da4e1` rusty-engine (`src/lora.rs` `LoraDelta`/`LoraManifest`/`matvec_with_sidecar`, ticket `t-1797080002221076600`) + WASM `mesh_lora_delta` `3329a53` GSV (ticket `t-1797081722362289800`).
- **P4-M3** NanoJev/WSP tiny weight patch only with frozen battery + rollback + hash manifest (owner gate before apply).

### P5 End-to-end (gated)
- **P5-1** RAM-safe node oracle dumps.
- **P5-2** Deterministic parity tests (selected layers/tokens).
- **P5-3** Only after evidence: end-to-end run claim (still no G13 unless owner gate passed).

## Immediate next (this node, safe)

1. Record P0-1 dtype evidence (done for blk0 routed/shexp/router/embed/output/PLE).
2. P0-2 no-MTP guard note (done).
3. P4-M0 manipulation contract/spec (LoRA sidecar + NanoJev/WSP discipline, no weight mutation).
4. P1-1 pack spec for Q4_K routed experts from existing GGUF metadata (no 20GB load).
5. Continue P3 non-oracle structural canaries (qkv_gate/SSM/HC) using local GGUF reads.

## Risks

- 7.4GB node cannot load full 20GB model (oracle smoke blocked).
- Shared expert Q8_0 vs literal "4-bit MoE only" — resolved 2026-12-12 (P0-1 = A: contract scoped to routed experts).
- Qwen4 hybrid graph is larger than MoE FFN: GDN/SSM/HC/PLE required.
- Wi-Fi/WebGPU variability: needs proof-gated scheduling and chunk retries.

## Adaptation 2026-12-08 (engine research + real forward smoke)

### Evidence
- Engines supporting Qwen4-35B-A3B already: llama.cpp b12969+ (PR #33626), vLLM/SGLang/Ollama/MLX-VLM/Unsloth/LiteRT-LM (per model card/docs). MTP fixes need b13006+ (we keep MTP out of scope).
- Rusty local real-GGUF smoke (split 3-shard Q4_K_M, 7.4GB node, streaming reads): 40/40 layers finite; output HC fix + shared-expert sigmoid gate give semantically related first-token logits for "Hello" (greetings/nihao/saludo seen in top-10). Greedy multi-token loop works but drifts (no RoPE pos>0, no PLE, no mmap/cache).

### Plan delta (P3-6..P3-8)
- [ ] P3-6i RoPE pos>0 for qwen4exp (mrope sections [11,11,10,0], rope dim 64 of head_dim 256). Verify text-only position form from llama.cpp source before coding.
- [ ] P3-6j PLE minimal path (ple_key/value/norm/conv, per-layer where present).
- [ ] P3-6k Weight cache/mmap strategy (safe for 7.4GB): mmap GGUF/read-only cache, keep experts streamed.
- [ ] P3-6l Chat-template + EOS + greedy smoke on prompt tokens.
- [ ] P3-7 Oracle parity (RAM-safe node): llama.cpp b12969+ mmap/lazy --reasoning off logits/tensor dump vs Rusty.

- [ ] P3-8 Versus hybrid: wire streamed 4-bit experts into Rusty forward path (reuse packs/range reads). **P3-8a DONE** `df720c6` rusty-engine (Qwen4 expert-pack reader + sha256 fail-closed, ticket `t-1797083667363785600`); **P3-8b DONE** `762946d` + `63ee500` rusty-engine (`RUSTY_EXPERT_PACK_DIR` in `qwen4-greedy`, live A/B identical next token/top5 on the real model; full 40/40-layer A/B identical; 1-token run pack 97 s vs GGUF 122 s wall, single run, no benchmark claim; ticket `t-1797085014908336800`); **P3-6w DONE** `3fbfa5a` rusty-engine (QSA cell-mask selection extracted to `qwen4exp::qsa_cell_mask` + 6 unit tests, NaN-safe stable ordering; ticket `t-1797096337442983000`).

### Constraints unchanged
No MTP. No G13/quality claim. No 20GB full load on 7.4GB node. Owner-gated: P0-1 4-bit scope for shexp/PLE, oracle node, ECO-8.2 upstreaming.

## State 2026-12-12 (drain session)

The P3-6 checkboxes above are historical: P3-6i..v are done in rusty-engine
(`6b459c2` RoPE pos>0, `6d6c314` PLE, `ac4a68f` cache/AVX2, `c383a08` tokenizer,
`e30dc27` sequence parity, `58088aa` op dumps, `123be34` head skip, `ac33d5e`,
`6855b5e`, `6d47629`, `9763e1e`, `fce7bb7`, `9bb6d3f`) plus P3-6w (`3fbfa5a`, QSA
helper + tests). P3-8a/b and P4-M0..M2 are done; P2-1c (`94286e8`) adopted the
mesh-wasm artifact. Remaining: owner-gated (P4-M3, P5).
Full history: rusty-engine `docs/HANDOFF_NEW_SESSION.md`.

### CLN-1 + P5 evidence (2026-12-12, owner go)

- **CLN-1 done** in GSV `f3ca7de`: `moe_forward.rs` lint debt (`unnecessary_cast`,
  `needless_range_loop`, `manual_div_ceil`, `useless_vec`, `chunks_exact` → `as_chunks`,
  `#[allow(too_many_arguments)]` on the reference/mesh kernels) + xtask range patterns.
  `cargo clippy --all-targets -- -D warnings` clean; `cargo test` exit 0 (629 lib).
- **P5 evidence re-run** (read-only, owner go 2026-12-12): rusty-engine HEAD `97430f2`,
  `cargo test --release --test qwen4_parity -- --ignored` — France top-5 anchor **ok**
  (119.67 s) and `2+2=` 8-token sequence anchor **ok** (141.14 s). Numerics-only;
  no G13/quality claim. **P5-3 claim stays gated** (P4-M3 weight patch not attempted).
- **P5-2 deterministic layer parity** in rusty-engine `1a9ff3c`:
  `layer_inputs_match_llama_cpp_oracle` (`#[ignore]`, `--release`) runs the llama.cpp
  oracle and rusty on the France prompt and compares the `[token][layer][n_embd]`
  residual streams (layer 0 bit-identical; 5% relative max-error budget for the
  llama.cpp q8_1 activation quantization). Measured worst rel **3.9%** (layer 35),
  40/40 layers under budget; `cargo xtask check` green.
- **P4-M3 canary** (owner go 2026-12-12): frozen battery + hash manifest + rollback
  proven with a single-block zero canary on `blk.0.ffn_gate_exps.weight` (shard 2)
  via the new `rusty patch-stage` CLI. Anchors unchanged (France top5 and math ids
  identical; top1 score 16.746 → 16.748). Patched copy deleted after measurement,
  base sha256 untouched (mirror manifest value). Evidence + manifest:
  `docs/gsv/research/QWEN4_P4M3_WSP_CANARY_2026-12-12.md`. A non-canary NanoJev
  patch still needs a concrete hypothesis with evidence.

