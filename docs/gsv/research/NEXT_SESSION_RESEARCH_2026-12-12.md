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

