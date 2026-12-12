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
