# Rust 2027 standards adaptation plan

**Owner directive 2026-12-16:** standardize the ecosystem on the six tools from
«6 Rust Libraries & Tools Worth Using in 2027» (Byte Without Bite,
<https://youtu.be/J9UGBvELkwk>) in the most correct adaptation to GSV and the
environment projects, with researched plans and ticket-driven execution.

Canon: [`../../gsv/GSV_RUST_STANDARDS_2027.md`](../../gsv/GSV_RUST_STANDARDS_2027.md).

## Research log (read 2026-12-16)

| Tool | Source (URL) | Facts taken |
|---|---|---|
| Rig | <https://rig.rs/> · <https://github.com/0xplaygrounds/rig> · <https://encore.dev/articles/best-rust-framework-for-building-ai-agents> | MIT; agents + tools + RAG + vector stores over 20+ providers; `cargo add rig` facade over `rig-core`/`rig-agent`; still 0.x with API churn (third-party guide cites 0.45.0, 2026-10-19) -> exact pin, sandbox only |
| Blaze | <https://github.com/indexable-inc/blaze> · <https://news.ycombinator.com/item?id=50835017> | Drop-in cargo/rustc replacement, self-claimed up to 92x faster incremental builds; Apache-2.0 per the repo listing; replaces the toolchain -> high blast radius |
| Topcoat | <https://tokio.rs/blog/2026-07-22-announcing-topcoat> · <https://github.com/tokio-rs/topcoat> | Entirely server-rendered; reactivity through signals and a shipped JS runtime, no wasm; already adopted here (GSV-UI-1..4, TC-9) |
| Serde | <https://serde.rs/> · <https://github.com/serde-rs/serde> | Serialization framework; already the wire standard in every product |
| Moka | <https://github.com/moka-rs/moka> · <https://docs.rs/moka/latest/moka/> | Concurrent cache; TinyLFU admission (LFU admission + LRU eviction) is the default policy; `mini-moka` for single-threaded |
| Hyper | <https://hyper.rs/> · <https://github.com/hyperium/hyper> | HTTP/1 and HTTP/2 library; already the substrate under axum; GSV's hand-rolled hub loop bypasses hyper deliberately for the WS push channel |

## Phases and tickets

| Ticket | Product | Band | Goal | Gate |
|---|---|---|---|---|
| RS27-1 | gsv | baseline + matrix | Fill the per-product matrix of the canon doc (which of the six each registered product already uses), verified from each `Cargo.toml`/lock, not memory | Every registered product has a row or an explicit "no web/UI surface" note |
| RS27-2 | gsv | Moka | Measured comparison on one GSV cache (weight-store chunk cache or the ExpertCache hot set): current LRU vs Moka W-TinyLFU on a real workload | Numbers recorded (hit ratio, wall); adopt only if better and the tests stay green |
| RS27-3 | poolai | Rig | Feature-gated sandbox bin that builds one agent with `rig-core` against a local provider and compares its provider/tool traits with OmniRouter | Sandbox compiles and runs; a written verdict (adopt idea / ignore); no production wiring |
| RS27-4 | gsv | Blaze | Install Blaze aside the pinned toolchain, build + full test in GSV, measure wall time and verify the test results match the cargo baseline | Same test outcomes as cargo, wall delta recorded, no CI change |
| RS27-5 | gsv | owner gate | 2027 review: per tool, the numbers from RS27-2..4 and an owner adopt/partial/defer decision; update the canon doc and the ratio/AGENTS text if adopted | Owner decision recorded on the board |

Order: RS27-1 first (declares reality), then RS27-2/3/4 in parallel (separate
products/targets), RS27-5 last (needs all numbers).

## RS27-2 results (2026-12-16)

Measured on the hub's own chunk-read audit (`data/wgpu_weights_audit.jsonl`:
33,257 recorded reads over 2,995 unique chunks, 2.88 GB universe), replayed
against the current LRU and Moka W-TinyLFU at the same byte budgets
(`cargo test --features chunk-cache-moka --lib rs27 -- --nocapture`, debug
test profile, 5 passes). The trace is committed as test-only constants in
`src/boxes/rs27_trace.rs` with its provenance header.

| Budget | Policy | Hit ratio | Wall | Notes |
|---|---|---|---|---|
| 256 MiB (production default) | LRU (current) | 0.8460 | 6.83 s | 25,196 evictions |
| 256 MiB | Moka `=0.12.16` | 0.7770 | 27.44 s | 463 entries, 268,416,068 B resident |
| 8 MiB (tight) | LRU (current) | 0.5367 | 78.14 s | 77,023 evictions |
| 8 MiB | Moka `=0.12.16` | 0.6263 | 59.86 s | 22 entries, 8,303,684 B resident |

Verdict: at the production budget the current LRU keeps a 6.9 pp higher hit
ratio and is ~4x faster on this workload; Moka wins only when the budget is
much smaller than the working set. **Not adopted by default** - the numbers go
to RS27-5 owner gate. Moka stays an exact-pinned optional feature
(`chunk-cache-moka`, default off); rollback = revert this commit.

## RS27-3 verdict (2026-12-16): measured sandbox, no production wiring

Measured in poolAI (`S:\rust\poolAI`, crate `crates/poolai-rig-sandbox`,
`publish = false`, no production wiring). Exact pins: `rig-core = "=0.47.2"` and
`rig-agent = "=0.47.2"` (`default-features = false`, `test-utils`; no HTTP
provider). Evidence: `cargo check -p poolai-rig-sandbox` OK; `cargo run -p
poolai-rig-sandbox` OK with local scripted mock
(`MockCompletionModel`/`MockAddTool`) -> output `The sum is 5.`, transcript 4
messages (user -> tool_call add(2,3) -> tool_result 5 -> final text), no
network.

Comparison target in poolAI is `ModelInterface` + `ModelManager`
(`src/core/model_interface.rs`); there is no `OmniRouter` symbol in poolAI
`src/`. Rig separates provider/model handle, tool trait, and agent tool-loop;
poolAI collapses generation+lifecycle+metrics into one trait with no tool-call
surface.

Verdict: **adopt the idea, not the dependency**. Do not wire Rig into
production (0.x churn, large transitive surface, partial overlap). If agentic
tool calling is needed, add a small in-repo tool/agent-loop trait next to
`ModelInterface`, inspired by Rig's shape. Full write-up:
`S:/rust/poolAI/docs/development/RS27_RIG_SANDBOX_VERDICT.md`. Rollback = remove
the sandbox crate + workspace member.

## RS27-4 verdict (2026-12-16): blocked on the upstream artifact

Not measured - there is no Blaze build for this machine. Release
`v0.20261203.1` (stable channel = canary at the time) publishes only
`aarch64-apple-darwin` and `aarch64-unknown-linux-gnu` assets, checked in
<https://blaze-releases.ix.dev/v0.20261203.1/SHA256SUMS> and the GitHub release
API. The README lists Windows x86-64 as experimental, but no
`x86_64-pc-windows-msvc` asset is published, and the Windows installer is
PowerShell-only, which the GSV shell canon forbids. No toolchain change was
made and nothing was installed: rollback is a no-op. Re-open when an x86-64
Windows asset exists (board ticket goes `blocked`, not `done`).

## Constraints

- One product per band, one commit, evidence numbers in the ticket.
- No toolchain flip, no CI change, no default change before RS27-5.
- Blaze and Rig are 0.x/high-blast-radius: exact pins, sandbox or measurement
  only, rollback documented in the ticket before starting.
- Topcoat work continues in its own bands (GSV-UI-3/4, TC-9); this plan only
  declares it the UI standard.
