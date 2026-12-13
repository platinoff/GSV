# Next-session research digest (web, 2026-12-12)

**Purpose:** external state of the art for GSV and its registered products, so the
next session starts from current facts instead of stale assumptions.
Numeric claims below are only what the sources state; no local measurement is claimed.

## QWEN4 / rusty-engine

- **llama.cpp Qwen4 support is upstream and stable**: `qwen4_moe` merged 2026-12-03
  (ggml-org/llama.cpp PR #33626), needs **b12969 or newer**; the official
  `ggml-org/Qwen4-35B-A3B-GGUF` exists and Qwen4 is the same `qwen4exp`
  architecture family as Flash-Next (registration, not a new arch).
  → Our oracle bump decision (`QWEN4_LLAMA_RS_ORACLE_BUMP_DECISION_2026-12-07.md`)
  stays valid; no pin change needed.
- **QSA semantics confirmed upstream**: Qwen4 uses QSA on the 10 full-attention
  layers (30 GDN layers), the indexer compresses keys in 4-token pools, selects
  contiguous blocks and keeps the incomplete trailing block. Our `qsa_cell_mask`
  helper already implements exactly that trailing-block rule (P3-6w).
  llama.cpp still has an open perf issue for sparse flash-attention on prompt
  batches (issue #33836) → QSA on >8k real context remains the open verification
  item; it is a prefill-speed question, not correctness.
- **MoE offloading is an active field**: PagedMoE (cross-precision expert caching,
  arXiv 2611.03173), APRO-MoE (adaptive-precision SSD offload, arXiv 2612.16084),
  FineMoE (EuroSys'26), HF expert-streaming blog, llama.cpp discussion #27149.
  Our LOAD-0..6 + HotExpertSet/LFU path sits in the same design space. Candidate
  ideas (owner-gated before code): keep hot experts at higher precision,
  interleave concurrent requests while experts load, per-disk read queues.

## WSP / NanoJev (P4 manipulation)

- Weight-Space Programming is now a named research field: MIT CSAIL work
  (WeightCode arXiv 2611.25476; WeightBench 2611.18553; Exploring WSP 2611.09382;
  Edits Without Abilities on a small VLM 2611.39858) plus industry write-ups
  (Snowflake, DataCamp). Headline demos edit a tiny fraction of weights and show
  that a patch can change behavior without adding ability.
- Our P4-M3 canary discipline (explicit block bitmap, frozen battery, hash
  manifest, rollback, owner gate) matches the direction of WeightBench-style
  evaluation. Next-session option: read WeightBench's probe design and extend the
  Qwen4 battery accordingly (still numerics-only, no quality claim).

## poolAI (UIX-8 queue)

- Axum authorization consensus: turn each permission into an **extractor type**
  (handler taking `RequireWriteJobs` cannot run without it) or use
  `axum::middleware::from_extractor`; a single auth middleware with on-demand
  checks hides requirements. → Concrete UIX-8.2a shape: `auth_middleware` +
  role/permission extractors on the jobs write routes, contracts in the same PR.
- Reminder: poolAI full tests are CI-only on this box; local work is fmt/clippy/
  targeted `cargo test --lib` in `S:/rust/poolAI/target`.

## GSV MCP hub

- MCP released the **2026-07-28** revision: stateless protocol core, header-based
  routing, Multi Round-Trip Requests; **Roots, Sampling and Logging are
  deprecated**. Our `gsv_mcp_openbot` is a custom JSON-RPC surface (stdio + HTTP
  with `Mcp-Session-Id`), so nothing breaks now, but the `logging/setLevel`
  feature we implemented is on a deprecated path and the session model should be
  re-read against the new spec before the next MCP band.
  Source of record: modelcontextprotocol.io specification + changelog.

## Proposed next-session queue (owner picks)

| Priority | Item | Product | Gate |
|---|---|---|---|
| 1 | UIX-8.2a jobs write auth + permission extractors | poolAI | local targeted tests ok |
| 2 | QSA >8k context real run (prefill speed evidence) | rusty-engine | long run |
| 3 | WeightBench-informed Qwen4 battery extension | GSV + rusty-engine | owner go for P4 |
| 4 | MCP 2026-07-28 alignment note for `gsv://` docs | GSV | docs only |
| 5 | MoE cross-precision cache research note | GSV | owner go before code |

## Post-drain update (2026-12-12, session 2)

Done and **pushed** this session: poolAI **UIX-8.2a** (jobs write auth +
`RequireWriteJobs`), **8.2b** (`/ui/admin/jobs` write forms), **8.3**
(`/ui/memory` register form), **8.4** (`POST /rewards` `write:all` + admin
award form), **8.5** (`/ui/admin/ai-ml` honest disabled/live), **8.7**
(role-aware nav + EN/UK + a11y) — board rows `done`, poolAI `main`
`9df783529`. GSV: MCP 2026-07-28 alignment note + MoE cross-precision note
(`6ef81ac`). OpenCode scratch note: `poolai-ui-core` still has 2
pre-existing red tests at HEAD
(`dashboard_patch_has_matching_en_uk_key_counts_ph_s228`,
`ml::tests::build_metric_history_query_ph_s441`) unrelated to the UIX work.

### UIX-8.6 `raft_rpc` wiring (next poolAI UI ticket) — research

- **axum 0.8 state rule:** `Router::merge` / `nest` need the same state type,
  but `Router::with_state` returns `Router<S2>` with `S2` chosen by the
  caller. A sub-router that already has its own state can therefore be
  merged into an outer `Router<ApiContext>` by annotating the result
  ([axum routing docs](https://docs.rs/crate/axum/latest/source/src/docs/routing/with_state.md)).
  Concrete shape: `create_raft_rpc_routes(node)` supplies the node and lets
  the outer state be inferred, merged only when `AppState::raft_node()` is
  attached.
- **Real blocker:** nothing constructs `RaidRaftNode` at startup today
  (`AppState.raft_node` is only set by `attach_raft_node_for_test`), so
  route wiring alone has no live node. Node construction (cluster config,
  storage, transport) is the actual decision.
- **`async-raft` is unmaintained:** upstream issue #140 (“is async-raft
  still under active development?”) is open since 2022.
  [`openraft`](https://github.com/databendlabs/openraft) **0.10.2**
  (2026-11-30) is the maintained descendant of the same code (MSRV 1.88,
  Rust 2024 edition, API still pre-1.0). Do not deepen the `async-raft`
  integration without an owner call; a migration is its own band.

### QSA >8k live run (rusty-engine)

- llama.cpp [#33836](https://github.com/ggml-org/llama.cpp/issues/33836) is
  still open (updated 2026-12-10): on Vulkan the sparse flash-attention path
  is only chosen for batches of ≤8 tokens; prompt batches scan the whole KV
  cache (CUDA/Metal have the sparse gather path). A community Vulkan patch
  gist exists, not merged. → Expect slow **prefill**, not wrong numbers;
  record prefill tok/s and peak memory as the evidence.

### WeightBench-informed Qwen4 battery

- [WeightBench](https://arxiv.org/abs/2611.18553): 42 WSP tasks in 5 tracks
  (reading, fixing, writing weights, recognizing impossible edits, data-free
  compression), networks from 2K-parameter control policies to 7B language
  models. Frontier result: agents can read small networks and write working
  control policies without running them, but **cannot** patch language
  models, compress them without data, or tell an impossible edit from a hard
  one. → Our battery should start with small control policies + reading
  tasks, include “impossible edit” rows, and never claim LM patching.

### Revised next-session queue

| Priority | Item | Product | Gate |
|---|---|---|---|
| 1 | UIX-8.6 `raft_rpc` wiring — design node construction first | poolAI | `raft` feature + contracts; owner call on cluster config |
| 2 | QSA >8k live run (prefill-speed evidence) | rusty-engine | long run |
| 3 | WeightBench-informed Qwen4 battery (small networks first) | GSV + rusty-engine | owner go for P4 |
| 4 | UIX-8.8 full gate | poolAI | CI (`test-ci`, UX-3) |
| 5 | `poolai-ui-core` 2 pre-existing red tests | poolAI | local fix, no ticket yet |

**Status 2026-12-12 (session 3):** item 1 **done** — owner chose disabled-by-default + env config;
poolAI `raft` startup wiring and `/raft/*` merge landed with `cargo test-raft-ci` green.
Item 5 **done** too — both `poolai-ui-core` red tests fixed (336/336 lib green).
Item 2 **partially done / real run blocked**: `qsa_cell_mask` now has a >8k-cell unit test
(8192 blocks + tail, budget 512 blocks kept), but a real >8k prefill on the 35B model is
I/O-bound: the measured full-40-layer one-token path is ~100 s
(`P3-8b`: 97 s pack / 122 s GGUF), so 8k tokens ≈ days on this 7.5 GB box. Record
prefill tok/s + peak memory when a run is actually possible; do not claim numbers we
have not measured.
Item 3 has a docs-only plan now: [`WEIGHTBENCH_BATTERY_PLAN_2026-12-12.md`](WEIGHTBENCH_BATTERY_PLAN_2026-12-12.md)
(track mapping, battery-v2 rows, owner gate P4). Remaining: UIX-8.8 (CI) and the owner go
for the battery.

---

# Ecosystem steady-state review + upgrade plan (web research, 2026-12-12, session 3)

**Method:** read-only. Sources: the GSV ticket board snapshot (43 open/blocked rows),
HANDOFF/NEXT/FM docs, the Chrome YouTube watch list
(`target/youtube-rust-ai-2026-12-12.md`; **titles only**, no transcripts), and public web
pages fetched this session. No code, no weights, no model runs. Every execution row is
marked with its gate.

## 1. Steady-state walls (snapshot)

| Product | Steady state | Wall / limit |
|---|---|---|
| **GSV** | Rust-first hub + MCP (`gsv_mcp_openbot`), Galaxy UI, vision canon, WSP battery | no dedicated ≥24 GB node; Qwen4 band incomplete; G13 quality gate blocked; QSA >8k unmeasured; MCP protocol drift (2026-07-28) |
| **poolAI** | v0.2.2, axum 0.8, UI queue nearly complete (UIX-8.6 done, UIX-8.8 open) | full `test-ci` is CI-only on this box; `:8091` owner-gated; `async-raft` 0.6.1 unmaintained; `/raft/*` has no auth |
| **rusty-engine** | Qwen4-35B-A3B streaming forward works on a 7.5 GB box; expert packs on L: | I/O-bound (~17–21 s/token release; 97–122 s for a full-40-layer one-token A/B, P3-8b); prefill is token-by-token (batch mode only reorders loops, ~−7 %); PH-1206 needs a dedicated node |
| **llama-rs** | llama-cpp-2 pinned at 0.1.154 | MTP-draft `GGML_ASSERT eh_proj`; Pi 4 build target dead |
| **telenetis** | relay `:9800` | relay down, token rotate, reply ownership — owner decisions |
| **omniroute** | release/v3.8.50 | CI-3 release-green hard failures |
| **adoreble_wifi** | ADO-0…ADO-6 done | none open |
| **mesh-node / gsv-wgpu** | local repos only | no GitHub remote (owner) |

## 2. Excerpts from the watch list (title-level only)

- **Prefill / batching / engines:** "Qwen 4 35B: 191 токен/с без NVIDIA", "Strata vs llama.cpp on 12GB/8GB", "NInfer: 27B on a 16GB GPU at 100K tokens/s", "llama.cpp 1.0 Is Out: Double Your AI Speed Now", "6× Faster Than llama.cpp".
- **MoE offload / expert cache:** "4 Broken Laptops Run an 80B AI Model With No GPU", "This NEW 35B AI Model Runs on Just 3GB of Memory", "China Just Moved AI Memory From RAM to SSD", "Running 78GB Qwen off your SSD (52 tok/s)".
- **KV / long context:** "1M Context In 500MB | DeepSeek V4.1 + TurboQuant", "Qwen3.8-27B on 6GB VRAM", "Qwen 27B Now Fits In 8.4GB".
- **Speculative decode / alternative decoders:** "EAGLE-4 Just Made Qwen3.8-27B 3.6x Faster", "DSpine: A New Way To Make AI 4× Faster", "Looped Qwen 3.8 Flash Next".
- **WSP:** "Can AI Fix Another AI's Brain Without Training? Welcome to weight space programming", "MIT Just Revealed How to Unlock and Reprogram AI's Hidden Brain", "Сжал нейросеть в 3 раза — вот что она потеряла (Q4_K_M)".
- **Rust ↔ AI infrastructure:** "Why AI Infrastructure Is Moving to Rust", "NVIDIA Is Using Rust to Serve AI at Data-Center Scale", "NVIDIA's new way to program GPUs with Rust", "Amazon built a new AI agent runtime in Rust".

## 3. Web-backed findings

1. **Strata** ([repo](https://github.com/Niko1221/Strata), [overview](https://atomic.chat/blog/guides/strata-llm-inference-engine)): MIT local inference engine for large MoE models, released 2026-09-24, ~61.6k stars today. It explicitly supports **Qwen4-35B-A3B** (+ Qwen3.8-Flash-Next, Tencent Hy4-Flash, Inkling 2 Mini), splits MoE across **GPU / RAM / SSD**, and ships OpenAI/Anthropic-compatible APIs plus an MCP server. Same design space as our `qwen4-greedy` streaming + LOAD-0..6. Its minimum hardware (≥12 GB VRAM, 64 GB RAM per the guides) means **we cannot run it on this box**; a read-only design review is the realistic slice.
2. **NInfer** ([repo](https://github.com/Neroued/ninfer), [benchmark writeup](https://rits.shanghai.nyu.edu/ai/ninfer-700-tok-s-on-one-rtx-5090-with-a-rare-honest-audit/)): from-scratch C++/CUDA single-GPU engine, Apache-2.0, NVFP4. The 1.4–2.8× decode / 2.6–4.7× prefill numbers vs llama.cpp are **community claims**, not ours to repeat. The transferable lesson is batched kernels on one device; our path is CPU + streaming, so it is a reference, not a dependency.
3. **EAGLE-4** ([repo](https://github.com/eagle-hq/eagle-4), [deep dive](https://blog.fal.ai/eagle-4-technical-deepdive/)): released 2026-10-20; one adaptive drafter for every batch size; Qwen3.8-27B draft on Hugging Face. Relevant to the owner-gated MTP band as an **alternative** drafter design, not something we can wire without an owner call.
4. **TurboQuant** ([Google Research](https://research.google/blog/turboquant-redefining-ai-efficiency-with-extreme-compression/), [vLLM study](https://vllm.ai/blog/2026-05-11-turboquant), [llama.cpp #20969](https://github.com/ggml-org/llama.cpp/discussions/20969)): KV-cache quantization down to ~3 bits with near-lossless quality; llama.cpp has community implementations. vLLM's study concludes **FP8 KV remains the best default** because TurboQuant dequantizes before attention. Our KV is small relative to streamed weights, so this stays a note until KV is the bottleneck.
5. **KTransformers** ([repo](https://github.com/kvcache-ai/ktransformers), [SOSP'25 paper](https://madsys.cs.tsinghua.edu.cn/publication/ktransformers-unleashing-the-full-potential-of-cpu/gpu-hybrid-inference-for-moe-models/SOSP25-chen.pdf)): hot experts on GPU, cold experts in RAM, **dynamic placement rebalanced after prefill from routing statistics**. That is a concrete idea for our `HotExpertSet` (currently online LFU only). Caveat: our own P3-6x measurement showed expert-cache gains inside run noise, so any retry needs a stricter measurement design.
6. **openraft** ([repo](https://github.com/databendlabs/openraft)): the maintained descendant of `async-raft`, API still unstable pre-1.0 (0.10.2, MSRV 1.88). Migration is a separate owner band; do not deepen `async-raft`.

## 4. Upgrade plan (ranked, ticket-ready)

Legend: **P0** = next session; **P1** = after P0; **OWNER** = needs an explicit owner call before code.
Every ticket follows the board workflow (`gsv_tickets_create` → claim → one commit per product → push → summary).

### ES-1 · P0 · rusty-engine · batched dense prefill
- **Replace:** per-token `matvec_*` calls in the `qwen4-greedy` prefill loop with the existing `kernel::matmul_*` dispatchers over the prompt batch for **stateless dense** projections (attention Q/K/V/O, shared expert, indexer q/k, hyper-connection mixes). Keep per-token order for stateful steps (GDN conv/state, KV append, QSA pooled keys).
- **Why:** prefill today runs `step_layer` once per token (`rusty.rs` prompt pass); `RUSTY_BATCH_PREFILL=1` only reorders loops (~−7 %). The kernels for batched rows already exist (`matmul_q8_0_dispatch`, `matmul_q4_k_dispatch`, `matmul_q5_0_*`).
- **Acceptance:** 64-token prompt gives the same final top-5 as token-outer; measured prefill tok/s and peak RAM before/after; no regression on `cargo test`; this is what makes the QSA >8k measurement affordable.
- **Effort:** L · **Gate:** none (code).

### ES-2 · P0 · GSV · MCP 2026-07-28 alignment slice
- **Update:** stop routing optional features through deprecated `logging/setLevel`; document the session model against the 2026-07-28 revision (stateless core, header routing, MRTR) in `gsv://docs/mcp-openbot`; no protocol rewrite.
- **Why:** our MCP surface is custom JSON-RPC, so nothing breaks now, but the deprecated path should not grow.
- **Acceptance:** docs updated, `gsv_xtask sync` clean, tool count unchanged; no code path removed without a test.
- **Effort:** S · **Gate:** none.

### ES-3 · P0 · GSV + rusty-engine · Strata design review (read-only)
- **Replace:** nothing yet; produce a note comparing Strata's MoE GPU/RAM/SSD placement, expert scheduling and MCP server against our `LOAD-0..6` + `HotExpertSet` + `qwen4_pack`.
- **Why:** same model target (Qwen4-35B-A3B) and same constraint (consumer hardware); it is the closest external design to ours. It is MIT, so ideas can be re-implemented in Rust.
- **Acceptance:** one research note with adopt/reject per mechanism + a ticket candidate list; zero code, zero copied files.
- **Effort:** M · **Gate:** none (read-only).

### ES-4 · P0 · poolAI · openraft migration decision
- **Replace (decision only):** `async-raft` 0.6.1 with `openraft` 0.10.2, or keep `async-raft` frozen.
- **Why:** `async-raft` is unmaintained (upstream #140 open since 2022); `openraft` is its maintained descendant. The raft RPC is now wired (UIX-8.6), so the decision has real impact.
- **Acceptance:** comparison note (API surface touched, storage/state-machine port cost, tests to port, estimate) + owner recommendation; no code until owner picks.
- **Effort:** M (doc) · **Gate:** OWNER for the migration itself.

### ES-5 · P0 · poolAI · `/raft/*` authentication
- **Update:** add a shared-secret header (from env) validated by the raft RPC handlers and sent by `HttpRaftTransport`, or mTLS if the owner prefers.
- **Why:** the routes are now merged into the server and accept append-entries/vote from anyone who can reach the port.
- **Acceptance:** 401 without the header, 200/4xx with it; transport tests updated; raft stays disabled by default.
- **Effort:** M · **Gate:** OWNER for mechanism choice (token vs mTLS).

### ES-6 · P1 · rusty-engine · EAGLE-4 vs MTP feasibility
- **Replace:** nothing; decide which drafter to pursue for `qwen4-greedy` decode.
- **Why:** EAGLE-4's adaptive drafter is a maintained alternative to the MTP draft that is blocked by `GGML_ASSERT eh_proj`; decode is I/O-bound here so accepted tokens per weight read is the metric that matters.
- **Acceptance:** note + acceptance-rate measurement plan (draft model size, tokens/step, expected wall gain); no code without owner go.
- **Effort:** M · **Gate:** OWNER (MTP/speculation band).

### ES-7 · P1 · rusty-engine · post-prefill expert placement (bounded)
- **Update:** after prefill, record the routing histogram per layer and reseed `HotExpertSet` with the top-K experts (KTransformers-style) instead of relying only on online LFU.
- **Why:** web evidence is strong for routing-skew-driven placement; our P3-6x run showed cache gains inside noise, so this is a **bounded** retry.
- **Acceptance:** A/B on the same prompt, identical outputs, wall-time delta reported; **abort and record negative** if <5 % gain.
- **Effort:** M · **Gate:** none for the experiment, owner for any default change.

### ES-8 · P1 · GSV · KV-compression note (TurboQuant vs FP8)
- **Update:** note only. Default stays FP8-style KV (vLLM study); revisit TurboQuant when a >8k run shows KV as the bottleneck rather than weights.
- **Acceptance:** short note in `docs/gsv/research/`; no code.
- **Effort:** S · **Gate:** none.

## 5. What we deliberately do not do

- Re-tune expert cache without a stricter measurement design (P3-6x: noise-level).
- Import Strata/llama.cpp/KTransformers code; design ideas only, re-implemented in Rust.
- Adopt TurboQuant before KV is the bottleneck.
- Claim LM patching from WSP canaries (WeightBench confirms frontier models cannot patch LMs).
- Push model weights or personal watch history; the watch doc stays in `target/`.

## 6. Next-session execution order

1. Create the P0 tickets on the board via `gsv_tickets_create` (ES-1…ES-5), keeping ES-4/ES-5 owner-gated.
2. Claim **ES-1** first (no owner gate, biggest speedup, unblocks QSA >8k), then ES-3, ES-2.
3. Gates per product: `cargo fmt --check` → `cargo clippy --all-targets -D warnings` → targeted tests → one commit → push → summary.
4. Bring the owner the two decisions (openraft migration, raft RPC auth) before touching them.


