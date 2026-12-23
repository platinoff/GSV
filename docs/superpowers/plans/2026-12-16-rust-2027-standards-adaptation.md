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

## RS27-5 owner gate (2026-12-16, brief refreshed 2026-12-18, decision recorded 2026-12-20) — closed

Owner decision 2026-12-20: Serde adopt · Hyper adopt · Topcoat partial ·
Moka partial · Rig defer · Blaze defer/blocked. No code/default/CI/toolchain
change was made in this band beyond recording the decision; the per-tool
follow-ups are listed below the table.

| Tool | Evidence | Measured result | Risk | Suggested default now | Owner decision |
|---|---|---|---|---|---|
| **Serde** | RS27-1 matrix | 15/15 products (13 declared, 2 transitive); GSV `Cargo.lock` on 1.0.230 (current; 1.0.229 is yanked upstream — never pin it) | none | **adopt** — keep as baseline | **adopt** (owner 2026-12-20) |
| **Hyper** | RS27-1 matrix | transitive in 10/15 via axum; 5/15 no web surface; hub hand-rolled WS loop is documented exception | low (already substrate) | **adopt** — keep as baseline substrate | **adopt** (owner 2026-12-20) |
| **Topcoat** | RS27-1 matrix + GSV-UI/TC bands | in 9/15 (`=0.12.1`); GSV hub default-on since GSV-UI-4 (owner option A, `default = ["topcoat-ui"]`); `sport-forcast`, `rebook`, `adoreble_wifi`, `gsv-fruttyfly`, `coreboard_labs_shop`, `linfs`, `telenetis` and `poolai` flipped default-on 2026-12-22; no wrapped product is left default off; `mesh-node` has no web surface | medium (0.x, UI parity) | **partial** — hub default stands; each plugin flips only after its own parity band | **partial** (owner 2026-12-20) |
| **Moka** | RS27-2 (`79d888f`) | real chunk-cache trace (33257 reads / 2995 chunks / 2.88 GB). 256 MiB: LRU 0.8460 / 6.83 s vs Moka 0.7770 / 27.44 s. 8 MiB: LRU 0.5367 / 78.14 s vs Moka 0.6263 / 59.86 s. Windows re-measure 2026-12-21: 256 MiB LRU 0.8460 / 7.16 s vs Moka 0.7792 / 25.96 s; 8 MiB LRU 0.5367 / 77.58 s vs Moka 0.6264 / 58.99 s | low (feature-gated, exact pin `=0.12.16`) | **partial** — do not adopt as default (LRU wins at production budget); keep optional `chunk-cache-moka` for tight-memory experiments | **partial** (owner 2026-12-20) |
| **Rig** | RS27-3 (`4d9690d20`, poolAI) | sandbox compiled+ran (`rig-core`/`rig-agent` `=0.47.2`, test-utils, no HTTP): tool loop OK (4 transcript msgs). poolAI real surface = `ModelInterface`/`ModelManager` (no `OmniRouter` symbol) | high (0.x churn, transitive surface, overlaps lifecycle/metrics) | **defer as a dependency**; adopt idea only (small in-repo tool/agent-loop trait) if/when agentic tool-calling lands | **defer** (owner 2026-12-20) |
| **Blaze** | RS27-4 (`9658425`) | **not measured**: release `v0.20261203.1` has no x86_64 Windows asset (aarch64 mac/linux only); Windows installer PowerShell-only (forbidden by canon) | high (toolchain replacement) | **defer/blocked** until an x86_64 artifact exists (none for Windows or Linux; aarch64 only); no install, no CI | **defer/blocked** (owner 2026-12-20) |

Owner decisions were recorded 2026-12-20 (ticket
`t-1797457446179379000` → `done`). Adopt/partial entries required no
default/CI/AGENTS-ratio-text change beyond this record; any future widening
(e.g. a Topcoat plugin flip) is its own band in that product.

### RS27-5 decision brief (2026-12-18, decided 2026-12-20)

The owner accepted every recommendation in the brief below on 2026-12-20.

What the words mean:

- **adopt** — the tool is a 2027 standard. A follow-up band may flip
  defaults, CI and AGENTS/canon text to match; new code uses it by default.
- **partial** — standard only inside the named scope (one product, one
  feature flag, one surface). No ecosystem-wide default; widening the scope
  needs its own measured band per product.
- **defer** — not a standard now, nothing gets wired. Revisit only when the
  named trigger fires (artifact exists, agentic surface lands, new numbers).

| Tool | State today | Recommendation | If the owner agrees, the next band is |
|---|---|---|---|
| Serde | 15/15 products; lock on 1.0.230, 1.0.229 yanked | adopt | none — baseline already; just never pin the yanked release |
| Hyper | transitive substrate in 10/15 via axum; hub WS loop is the documented exception | adopt | none — no direct dependency, no second server stack |
| Topcoat | `=0.12.1` in 9/15; GSV hub default-on since GSV-UI-4; sport-forcast/rebook/adoreble_wifi/gsv-fruttyfly/coreboard_labs_shop/linfs/telenetis/poolai default-on 2026-12-22; mesh-node has no web surface | partial | per-plugin parity → flip bands (all eight wrapped products flipped 2026-12-22; next = owner visual check, then TC-9d delete the old poolAI UI) |
| Moka | optional `chunk-cache-moka` (`=0.12.16`, default off); loses to LRU at the 256 MiB production budget, wins at 8 MiB | partial | none by default; tight-memory products may opt in with their own trace |
| Rig | sandbox only in poolAI (`=0.47.2`, no production wiring); 0.x churn, overlaps `ModelInterface` | defer (dependency) | if agentic tool-calling lands: small in-repo tool/agent-loop trait first, Rig re-evaluated then |
| Blaze | not installed; no x86_64 artifact for Windows or Linux (aarch64 mac/linux only) | defer/blocked | re-open RS27-4 measurement when an x86_64 artifact ships; never CI default without a new owner gate |

Owner's decision (2026-12-20, one word per line):

```text
Serde:   adopt
Hyper:   adopt
Topcoat: partial
Moka:    partial
Rig:     defer
Blaze:   defer
```

### Linux CI design (enabled 2026-12-20)

After RS27-5 the owner said go (2026-12-20) and the band landed:
`.github/workflows/linux-ci.yml` + `cargo xtask ci` (board ticket
`t-1797807216546622100`). Local verification on the owner's box:
`cargo xtask ci` **PASS 960.3s** (fmt 4.7 · clippy 98.0 · test 832.6 ·
ratio 0.2, rust 99.27% stretch-96 met · deny 24.8, both graphs 0/0/0
errors). First GitHub run exposed a portability bug (rules box treated the
missing generated `data/rust_ratio.json` as a hard gate); fixed in
`2188ff8` (ticket `t-1797810197074546400`) and the next Linux CI run on
`2188ff8` was **success**. The design (kept for reference):

Shape: thin YAML glue, all logic in Rust (`cargo xtask`), matching the
ratio canon — the workflow only checks out, installs the toolchain,
restores cache and calls one xtask command.

- File: `.github/workflows/linux-ci.yml`, the only YAML.
- Triggers: `push` to `main` / `linux-port`, `pull_request`,
  `workflow_dispatch`. `concurrency` group per ref with
  `cancel-in-progress: true`; `permissions: contents: read`; no secrets
  (hermetic tests, no `data/*` needed).
- Runner: `ubuntu-latest` (x86_64 Linux). `rust-toolchain.toml` pins
  `stable-x86_64-pc-windows-gnu` for the owner's MSYS2 box, so CI must
  override, not edit the pin: `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`
  (components `rustfmt`, `clippy`).
- Cache: `Swatinem/rust-cache` (registry + git + `target/`, keyed on
  `Cargo.lock` + toolchain). No sccache until numbers say so.
- One job, fail-fast, logic in `cargo xtask ci` (`src/boxes/gate.rs`,
  `ci_plan`) running in order:
  1. `cargo fmt --all -- --check`
  2. `cargo clippy --all-targets -- -D warnings` (canon warnings-first policy)
  3. `cargo test --locked`
  4. ratio: in-process `ratio::audit` (`--stretch-96`, floor 95%)
  5. `cargo deny check` (both windows-gnu and linux-gnu graphs, per `deny.toml`)
- The YAML stays ~40 lines: checkout → toolchain → cache → cargo-deny →
  `cargo xtask ci`. Step list, flags and ordering live in xtask so the
  same gate runs identically on the owner's box and in CI.
- Rollback = delete the workflow file; nothing else changes.

### Post-decision status (2026-12-22)

RS27-5 stays closed and no default changed since. The movement is Topcoat work
in its own GSV bands:

- GSV hub: 40/40 dashboard cards componentized through `card_body`
  (`src/topcoat_ui.rs`), the `/galaxy*` parity pages removed (`79ea98f`), then
  the parity-only mechanics retired (`e9d3b16`: 10 orphan shards + 23 of 25
  `/api/topcoat/*` procedures; `vision/sync` and `update/notify` stay because
  the live header calls them).
- Group switching: parallel box wires + tick-keyed wire cache + rendered-HTML
  cache (`14dd325`), then the busy dim cleared on the shard's in-place morph
  instead of grid identity (`9d141ec`: cold ~1.8-2.0 s, warm 223 ms, same-tab
  26 ms; previously the 30 s fallback).
- Still open per this plan: no Topcoat default flips remain (all wrapped
  products default-on 2026-12-22; TC-9d delete the old poolAI UI awaits the
  owner), Moka stays the optional measured
  lane, Rig stays a sandbox in poolAI, and Blaze waits for an x86_64 artifact
  before RS27-4 can re-open. Update 2026-12-22: `sport-forcast` and `rebook`
  are wrapped and flipped to default on, `adoreble_wifi`, `gsv-fruttyfly`,
  `coreboard_labs_shop`, `linfs`, `telenetis` and `poolai` followed (parity
  contracts, gates PASS); `mesh-node` has no web surface, so nothing to wrap.

## Research refresh 2026-12-22 (live versions, no code change)

Re-read upstream on 2026-12-22 (crates.io API + Blaze release API; full table in the canon doc):

- **Topcoat 0.12.1** is still the latest crate release (2026-11-10) - the exact pins across the ecosystem are current, no upgrade band.
- **Moka 0.12.16** is the latest (2026-08-09) - the RS27-2 lane stays on the measured pin.
- **Rig** has 0.47.2 stable and **0.48.0-rc.3** (2026-12-21) - a release candidate of a 0.x API; RS27-3 stays deferred and the poolAI sandbox keeps `=0.47.2`.
- **Serde 1.0.230** is current and 1.0.229 is yanked (never pin it); **Hyper 1.13.1** is current.
- **Blaze v0.20261202.0** (2026-12-03) still publishes only aarch64 mac/linux assets - no x86_64 Windows/Linux artifact, so RS27-4 stays blocked exactly as recorded.

The RS27 owner decisions do not change. The only Topcoat work left is the owner visual check and TC-9d (delete the old poolAI UI).

Re-checked again 2026-12-22 late (SubQ Windows session, live crates.io + Blaze release APIs): identical versions - Topcoat 0.12.1, Moka 0.12.16, Rig 0.47.2, Serde 1.0.230, Hyper 1.13.1, Blaze v0.20261202.0 (aarch64 mac/linux only). No RS27 decision moves and RS27-4 stays blocked. Note for the research script: crates.io answers 403 without a User-Agent header.

## Speed sweep 2026-12-22 (ecosystem tests + benches, no code change)

One sequential pass over the steady-state trees (full report:
[`../../gsv/reports/ECOSYSTEM_SPEED_REPORT_2026-12-22.md`](../../gsv/reports/ECOSYSTEM_SPEED_REPORT_2026-12-22.md)),
plus the owner-gate trees after the owner's word. 3979+ tests passed, 0 failed;
`mesh-node` 43 s PASS; `GSV-WGPU` fails on a real UB bug (below).

Two trees pin the host-agnostic `channel = "stable"` (`adoreble_wifi`,
`omniroute`) and therefore built for the MSVC host, where MSYS2's coreutils
`link.exe` shadows the MSVC linker (`link: missing operand`, rust-lang/cargo#3687).
Re-run green in the `stable-x86_64-pc-windows-gnu` lane (41.5 s / 30 s); no repo
pin was changed - their CI is msvc.

Measured walls (gate totals): gsv 893 s (test 588 s cold, 328 s warm via
`record-speed`), poolai 232 s, telenetis 71, gsv-fruttyfly 71, rebook 63,
rusty-engine 56, ORR_DESKTOP 50, adoreble_wifi 45, LinFS 44, llama-rs 43,
omniroute Rust 30, CoreBoard 10, sport-forcast 8, mesh-node 43.

GSV micro-bench (`cargo bench --bench gsv_dev`) slowest cases: `mds_report`
415 ms/iter, `solo_walk_mds` 37.8 ms, `products_tsv` 20.5 ms,
`session_walk_abrakadabra` 18.5 ms, `tickets_create_claim_done` 4.12 ms.
Two A/B signals: MOD-1 Belady 23 misses vs LRU 32 (9 avoided - keep);
MOD-5 coalesced 1.98 ms vs naive 0.23 ms (0.12x - keep the coalescer unwired).

Optimization queue (each item measured first, one band per product):

1. **GSV-WGPU UB bug** (owner-gate): `dispatch::tests::g3_dispatch_reaches_compute_lane`
   aborts on the `ptr::copy_nonoverlapping` precondition (0xc0000409). Fix only
   on the owner's word; no code touched in this sweep.
2. **Topcoat**: owner visual check, then TC-9d (delete the old poolAI axum UI +
   wasm UI helpers, record the wasm delta). No default flips remain.
3. **GSV hot spots** (from the bench): `mds_report` and `products_tsv` are
   done (three perf bands 2026-12-22 evening, see below); remaining:
   `solo_walk_mds` / `session_walk_abrakadabra`; test suites `lib` (168.8 s),
   `gsv_grid_contracts` (66.8 s), `gsv_eco_check_contracts` (49.7 s).
4. **RS27-2/3/4 stay parked**: Moka optional (`=0.12.16`), Rig deferred
   (0.48.0-rc.3 is an RC - not taken), Blaze blocked (aarch64-only).
5. **Disk hygiene**: keep >= 12 GiB free; clean `target/debug/incremental`
   across trees after sweeps (freed ~3.9 GiB this session).

## Perf bands 2026-12-22 evening (GSV, measured and pushed)

Three bands, each: measure -> minimal fix -> `cargo xtask gate`
(`RUST_TEST_THREADS=2`) -> one commit -> board ticket -> push. Tickets
`t-1797969312336668700`, `t-1797970434962061100`, `t-1797971253667746400`.

| Band | Commit | gsv_dev before -> after |
|---|---|---|
| disk scan: `DirEntry::file_type` instead of a second stat per entry | `ce92cd4` | mds_report 205.4 -> 50.0 ms/iter |
| products discovery: one canonicalize per row, one PRODUCTS.md read | `3fe7218` | products_tsv 14.3-22.2 -> 3.5-7.9 ms/iter |
| parallel target walk (rayon, already a dependency) | `b0a53a2` | mds_report 50.0 -> 15.9 ms/iter (205 -> 15.9 overall) |

Gates: PASS 584.8 s / 489.3 s / 518.8 s. The bench is noisy (+-30 % between
runs on this box): compare a series, not a single run. Remaining candidates:
`solo_walk_mds` / `session_walk_abrakadabra` (claim_with re-runs
reclaim_stale per ticket after solo_walk already reclaimed at entry) and the
long test suites.

## Live version re-check 2026-12-23 (canon loop, no code change)

Fetched from the live APIs (crates.io + GitHub releases):

| Tool | Latest | State |
|---|---|---|
| Topcoat | 0.12.1 | unchanged, default UI |
| Moka | 0.12.16 | unchanged, optional only (RS27-2 parked) |
| Rig | 0.47.2 stable (`0.48.0-rc.3` is an RC) | unchanged, RS27-3 parked |
| Serde | 1.0.230 (1.0.229 yanked) | unchanged, adopted |
| Hyper | 1.13.1 | unchanged, adopted |
| Blaze | `v0.20261222.2` | **new: ships `x86_64-unknown-linux-gnu` now** (plus aarch64 mac/linux) |

Blaze note: RS27-4 was blocked on "no x86_64 artifact". The x86_64
criterion is now technically met, but the artifact is Linux-only and this
host is Windows - re-open RS27-4 only on owner word (WSL/container lane,
or wait for a windows build). No default changes.

## Optimization continuation 2026-12-23

The hub cold-price queue is closed: three more measured bands on
2026-12-22 late (each gate PASS, pushed, in HANDOFF): wgpu-cluster
`546321d` (mesh wire parses the tensor registry once: 971 -> 4.9 ms
debug; live 0.87 -> 0.013 s), keep-live `dc3a420` (concurrent probes:
534 -> 270 ms; live 0.53 -> 0.28 s), usage `77d0dc2` (10 s re-pull
window: 419 -> 3 ms). The same registry fix removes the per-push parse
from the ws push loop.

The active optimization track is now the Topcoat migration in poolAI
(TC-9b pages -> TC-9d legacy removal, plan
`2026-12-15-topcoat-default-ui-switch.md`), then RS27-2/3/4 only when
their blockers move (Moka optional, Rig on agentic tool-calling, Blaze on
the owner's platform word).

## Constraints

- One product per band, one commit, evidence numbers in the ticket.
- No toolchain flip, no CI change, no default change before RS27-5
  (sole exception, already taken: the GSV-hub Topcoat flip under the
  separate GSV-UI-4 owner decision, 2026-12-17).
- Blaze and Rig are 0.x/high-blast-radius: exact pins, sandbox or measurement
  only, rollback documented in the ticket before starting.
- Topcoat work continues in its own bands (GSV-UI-3/4, TC-9); this plan only
  declares it the UI standard.
