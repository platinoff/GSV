# GSV Rust standards 2027

**Owner directive 2026-12-16:** the six tools from the Byte Without Bite video
«6 Rust Libraries & Tools Worth Using in 2027»
(<https://youtu.be/J9UGBvELkwk>) become the ecosystem's 2027 standard set:
**Rig, Blaze, Topcoat, Serde, Moka, Hyper**. Plans are researched first and
executed as board tickets (handoff), never as an untracked dependency sweep.

Plan with sources and phases:
[`../superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`](../superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md).

## The six and their role

| Tool | What it is (verified 2026-12-16) | Role in the ecosystem | Status | Rule |
|---|---|---|---|---|
| **Serde** | Serialization framework (serde-rs, <https://serde.rs/>) | Data interchange baseline: every JSON/TOML wire in every product | In use everywhere | Keep. New types derive `Serialize`/`Deserialize`; no custom wire format without a ticket |
| **Hyper** | HTTP/1+2 library (hyperium, <https://hyper.rs/>) | HTTP substrate under axum/tower | In use via axum | Keep. The GSV hub's hand-rolled HTTP/1 loop is a deliberate, documented exception (WebSocket push on the raw stream). Never a second server stack in one product |
| **Topcoat** | Server-rendered full-stack framework with a JS signals runtime, no wasm for UI (tokio-rs, <https://github.com/tokio-rs/topcoat>) | Standard UI framework for every product web UI | Adopted 2026-12-15/16; GSV hub flipped 2026-12-17 (GSV-UI-4); 2026-12-22 hub fully componentized (40/40 cards) and `/galaxy*` parity pages removed | Pin exactly `=0.12.x` per repo, `topcoat-ui` is the default feature in the GSV hub (`--no-default-features` keeps the legacy monolith), parity before deleting the old UI, wasm stays for compute only |
| **Moka** | Concurrent in-memory cache, W-TinyLFU (moka-rs, <https://github.com/moka-rs/moka>) | Candidate standard for generic in-process caches | Declared-optional in GSV (RS27-2 lane): `moka =0.12.16`, feature `chunk-cache-moka`, default off; RS27-5 decision 2026-12-20: **partial** (no default flip) | Adopt only after a measured comparison in the target product (hit ratio + wall). Domain caches with specialized semantics (ExpertCache hot set, KV state) stay custom |
| **Rig** | LLM agent framework: 20+ providers, tools, RAG, vector stores; 0.x API churn (0xPlaygrounds, <https://rig.rs/>) | Candidate for AI-agent surfaces and provider-abstraction research | Candidate - OmniRouter owns that role today | Sandbox bin first, exact pin, no replacement of OmniRouter without an owner gate |
| **Blaze** | Drop-in cargo/rustc replacement for fast incremental builds, self-claimed up to 92x (indexable-inc, <https://github.com/indexable-inc/blaze>) | Experimental build accelerator | Experimental - not installed | Measure in one repo with the full test suite; never the CI default; rollback = restore the toolchain pin |

## Adoption ladder

0. **Baseline** (already standard): Serde, Hyper, Topcoat for UI.
1. **Measured candidate**: Moka, Rig, Blaze - each one band, one product, one
   benchmark, one rollback story.
2. **Owner gate**: after the numbers exist, the owner decides per tool whether
   it becomes a 2027 standard. No tool becomes a default without that gate.

**RS27-5 (2026-12-16, brief refreshed 2026-12-18, decision recorded
2026-12-20): owner gate closed.** The owner accepted the brief's
recommendation for every tool:

| Tool | Owner decision 2026-12-20 | Effect |
|---|---|---|
| Serde | **adopt** | Baseline standard; never pin the yanked 1.0.229. No change needed. |
| Hyper | **adopt** | Baseline HTTP substrate; hub WS loop stays the documented exception. No change needed. |
| Topcoat | **partial** | Hub default stands (GSV-UI-4); each plugin flips only after its own parity band. No default change now. |
| Moka | **partial** | Keep `chunk-cache-moka` optional; no default flip (LRU wins at the production budget). |
| Rig | **defer** | No dependency; adopt the idea only if agentic tool-calling lands. |
| Blaze | **defer/blocked** | No install, no CI; Linux x86_64 exists since the T14 re-read, re-open RS27-4 only when a Windows artifact exists and the owner gates a measure band. |

RS27 itself flipped no defaults; the one flip so far is Topcoat in the GSV
hub, a separate owner decision (GSV-UI-4, 2026-12-17,
`default = ["topcoat-ui"]`). Remaining follow-up bands are per-product
Topcoat parity flips (other repos) and a future RS27-4 re-measure. Linux
CI was enabled 2026-12-20 after a separate owner go
(`.github/workflows/linux-ci.yml` + `cargo xtask ci`).

Update 2026-12-22: the GSV hub's Topcoat work continued in its own bands -
all 40 dashboard cards componentized through `card_body`, the `/galaxy*`
parity pages removed, and the parity-only shards/procedures retired
(`e9d3b16`). The per-plugin flips run one band per product: `adoreble_wifi`
flipped `topcoat-ui` to default on 2026-12-22 (parity contract + kept axum
security headers, gate PASS); `gsv-fruttyfly` followed the same day (parity
contract, `lang` kept), then `coreboard_labs_shop` (static-page parity +
axum pass-through) and `linfs` (page parity + axum pass-through); `telenetis`
followed (board parity, `no-store` + body class kept); `poolai` closed the
queue (`topcoat-ui` default, `cargo gate` PASS, full `test-ci` on CI). All
wrapped products are now default on; next Topcoat work is the owner visual
check and TC-9d (delete the old poolAI UI) when the owner asks.

### Live version check 2026-12-22 (crates.io API + GitHub release API)

| Tool | Latest upstream | Used here | Verdict |
|---|---|---|---|
| Topcoat | **0.12.1** (2026-11-10) | `=0.12.1` in every wrapped product | current; no upgrade band |
| Moka | **0.12.16** (2026-08-09) | `=0.12.16` behind `chunk-cache-moka` | current; RS27-2 partial stands |
| Rig | **0.47.2** stable; **0.48.0-rc.3** (2026-12-21) | sandbox `=0.47.2`, no production wiring | still 0.x/RC; RS27-3 defer stands |
| Serde | **1.0.230** (2026-12-08; 1.0.229 yanked) | 1.0.230 in the locks | current; never pin 1.0.229 |
| Hyper | **1.13.1** (2026-12-07) | 1.13.1 in the poolAI lock | current |
| Blaze | **v0.20261202.0** (2026-12-03) | not installed | assets are aarch64-apple-darwin / aarch64-unknown-linux-gnu only - **no x86_64**, so RS27-4 stays blocked |

Sources read 2026-12-22: `https://crates.io/api/v1/crates/{topcoat,moka,rig-core,serde,hyper}`
and `https://api.github.com/repos/indexable-inc/blaze/releases/latest`.

Re-read 2026-12-22 evening (after the three GSV perf bands) from the same APIs:
every row is unchanged - Topcoat 0.12.1, Moka 0.12.16, Rig 0.47.2 stable /
0.48.0-rc.3, Serde 1.0.230, Hyper 1.13.1, Blaze v0.20261202.0 (aarch64 assets
only). The local pin inventory across all products also matches: `topcoat
=0.12.1` in every wrapped tree, `moka =0.12.16` optional in GSV, `rig-core
=0.47.2` only in the poolAI sandbox. No RS27 decision changes.

### T14 watch re-read 2026-12-28 (Rig/Blaze, RS27-5 defer stands)

- **Rig:** unchanged — **0.47.2** stable (2026-12-02), **0.48.0-rc.3**
  (2026-12-21) still a release candidate, no 1.0. Pre-1.0 churn is
  documented upstream (breaking minor releases, per-release migration
  sections), so the defer reason stands verbatim. Ecosystem state
  unchanged: `rig-core =0.47.2` only in the poolAI sandbox, no
  production wiring, nothing in the GSV hub (pinned by
  `tests/gsv_rig_blaze_watch_contracts.rs`). **Re-open trigger:** Rig
  ships a stable 1.0 (or an owner-gated agentic tool-calling surface
  lands) — then one sandbox measure band with an exact pin, never a
  silent dependency.
- **Blaze:** moved — the current release line is **0.20261222.2** and
  the installer now covers `macOS(arm64) | Linux(arm64 | x86_64)`, so
  the 2026-12-22 "aarch64 assets only, no x86_64" blocker is gone for
  Linux. **Windows is still not supported** ("Windows. It comes with
  the next release" — upstream README, read 2026-12-28), there is no
  Windows artifact, and Blaze still builds with its own nightly
  whatever the project pins, which would silently replace the owner's
  `stable-x86_64-pc-windows-gnu` toolchain. Verdict unchanged:
  defer/blocked, not installed, never the CI default. **Re-open
  trigger:** a Windows artifact exists **and** the owner gates an
  RS27-4 measure band (one repo, full test suite, rollback = restore
  the toolchain pin). A Linux-only trial on this VM is possible
  earlier only by the owner's word; it proves nothing for the
  Windows box.

Sources read 2026-12-28: Rig release listings (0.47.2 stable
2026-12-02, 0.48.0-rc.3 2026-12-21) and the Blaze repository README
(`indexable-inc/blaze`, platforms and "Not yet" list). No dependency,
install, or CI change in this band.

## Rules

- Every band is a board ticket with evidence (commands + numbers), one commit
  in the product repo.
- Candidate versions are pinned exactly (`=x.y.z`), especially 0.x crates.
- No CI or toolchain flip inside a measurement band; the default changes only
  in the owner-gate band.
- All six are Rust: the ratio canon stays Rust 95-100 %. The Topcoat browser
  runtime is UI chrome served by the framework, not product logic.

## Per-product matrix (RS27-1, verified 2026-12-16; spot-checked 2026-12-22)

Filled from each registered product's own `Cargo.toml` / `Cargo.lock`, not from
memory. `declared` = written in a `Cargo.toml`; `transitive` = present only in
`Cargo.lock` through another crate; `-` = absent from both; Topcoat is an
optional feature (`topcoat-ui`) that is on by default in the GSV hub since
GSV-UI-4 and, since 2026-12-22, in every wrapped plugin product
(`sport-forcast`, `rebook`, `adoreble_wifi`, `gsv-fruttyfly`,
`coreboard_labs_shop`, `linfs`, `telenetis`, `poolai`).

| Product (`cargo xtask products`) | Serde | Hyper | Topcoat | Moka | Rig | Blaze | UI / web note |
|---|---|---|---|---|---|---|---|
| **gsv** (host) | declared | transitive | `=0.12.1`, `topcoat-ui` default | declared-optional `=0.12.16`, `chunk-cache-moka` (RS27-2) | - | - | hub UI; Topcoat is the hub root + axum fallback (GSV-UI-4) |
| **poolai** | declared | transitive | `=0.12.1` optional, `topcoat-ui` **default on** (2026-12-22) | - | sandbox only (`crates/poolai-rig-sandbox`, `=0.47.2`, no production wiring) | - | Topcoat shell + 11 read-only pages + guarded writes (TC-9); axum fallback via `--no-default-features` |
| **linfs** | declared | transitive | `=0.12.1` optional, `linfs-mount` **default on** (2026-12-22) | - | - | - | `/` on Topcoat; axum fallback API inside `TowerRoute`; parity tests |
| **telenetis** | declared | transitive | `=0.12.1` optional **default on** (2026-12-22) | - | - | - | `/board` on Topcoat; axum app inside `TowerRoute` (RemoteAddr bridge); parity tests |
| **llama-rs** | declared | - | - | - | - | - | no hyper in lock -> no axum web surface |
| **rebook** | declared | transitive | `=0.12.1` optional, `topcoat-ui` **default on** (2026-12-22) | - | - | - | All five static pages on Topcoat; axum stays for APIs, `/health`, viewer; API pass-through parity |
| **orr_desktop** | declared | - | - | - | - | - | desktop app; no hyper in lock |
| **omniroute** | declared (`omniroute-compression`) | - | - | - | - | - | no hyper in lock |
| **rusty-engine** | transitive | - | - | - | - | - | inference engine; no hyper in lock |
| **gsv-wgpu** | transitive | - | - | - | - | - | wasm/compute crate; no hyper in lock |
| **sport-forcast** | declared | transitive | `=0.12.1` optional, `topcoat-ui` **default on** (2026-12-22) | - | - | - | Topcoat owns `/`+`/welcome`, axum stays for `/health`; parity tests; `--no-default-features` keeps legacy |
| **gsv-fruttyfly** | declared (workspace) | transitive | `=0.12.1` optional, `fruttyfly-lab` **default on** (2026-12-22) | - | - | - | `/` on Topcoat; axum lab inside `TowerRoute`; parity tests |
| **coreboard_labs_shop** | declared | transitive | `=0.12.1` optional **default on** (2026-12-22) | - | - | - | `/ui` on Topcoat; Rust-rendered pages and API inside `TowerRoute`; parity tests |
| **adoreble_wifi** | declared (workspace) | transitive | `=0.12.1` optional, `adoreble-api` **default on** (2026-12-22) | - | - | - | `/ui` on Topcoat; axum API inside `TowerRoute`; security headers kept by layer; parity tests |
| **mesh-node** | declared | transitive | - | - | - | - | no web surface (native mesh worker agent: std + blocking reqwest) - nothing to wrap |

`platinoff-profile` also appears in `cargo xtask products` but as an
**unregistered `git`-kind** sibling: no `Cargo.toml`, so it is outside this
matrix by construction.

### What the matrix says (2026-12-16)

- **Serde:** 15/15 registered Rust products use it - 13 declared, 2 transitive
  only (`rusty-engine`, `gsv-wgpu`). Baseline holds; nothing to do.
- **Hyper:** transitive in 10/15 (HTTP substrate); absent in `llama-rs`,
  `orr_desktop`, `omniroute`, `rusty-engine`, `gsv-wgpu`. No product declares
  it directly - the hub's hand-rolled HTTP/1 loop stays the documented exception.
- **Topcoat:** optional in 9/15 (`gsv`, `poolai`, `linfs`, `telenetis`,
  `gsv-fruttyfly`, `coreboard_labs_shop`, `adoreble_wifi`, `sport-forcast`, and
  `rebook` since 2026-12-22); `mesh-node` has no web surface (native mesh
  worker agent), so there is nothing to wrap there. Update 2026-12-17 (GSV-UI-4, owner option A): the GSV hub flipped
  `topcoat-ui` on by default; the plugin repos keep it default off
  until their own per-product parity band. Update 2026-12-22:
  `sport-forcast` and `rebook` completed their parity bands and flipped
  `topcoat-ui` to default on (`--no-default-features` keeps the legacy axum
  path), and `adoreble_wifi` followed with `/ui` parity plus its axum
  security headers kept on the Topcoat path; `gsv-fruttyfly` flipped too
  (root `/` parity, `lang` kept), and `coreboard_labs_shop` closed the batch
  (static-page parity + axum pass-through); `linfs` flipped too (page parity +
  axum pass-through), and `telenetis` kept its board contract (`no-store`,
  body class) on the Topcoat path; `poolai` flipped last (TC-9c, `cargo gate`
  PASS, full `test-ci` on CI).
- **Moka:** declared-optional in 1/15 (`gsv`, RS27-2 lane: `moka =0.12.16`
  behind feature `chunk-cache-moka`, default off; update 2026-12-19, the
  2026-12-16 matrix predates the lane). 0/15 default-on / product-adopted -
  the RS27-2 measured comparison is the data point; RS27-5 owner decision
  2026-12-20 = **partial**, no default flip. Windows re-measure 2026-12-21
  (`cargo test --features chunk-cache-moka rs27 -- --nocapture`): 256 MiB
  LRU ratio 0.8460 / 7.16 s vs Moka 0.7792 / 25.96 s; 8 MiB LRU 0.5367 /
  77.58 s vs Moka 0.6264 / 58.99 s - same verdict, LRU wins at the
  production budget.
- **Rig:** 0/15 in production - OmniRouter owns the AI-gateway role today; the
  RS27-3 sandbox lives in poolAI (`crates/poolai-rig-sandbox`, `publish = false`,
  no production wiring). RS27-5 decision 2026-12-20 = **defer** (idea only, no
  dependency).
- **Blaze:** 0/15 and `command -v blaze` = not installed - RS27-4 measures it
  aside the pinned toolchain. RS27-5 decision 2026-12-20 = **defer/blocked**
  until an x86_64 artifact exists.

Evidence commands (2026-12-16, MSYS2 bash): `rg` over every tracked
`Cargo.toml` (target/.git excluded) for `serde|hyper|topcoat|topcoat-ui|moka|mini-moka|rig|rig-core`
in both `name =` and dotted/workspace forms, plus `rg '^name = "..."'` on each
`Cargo.lock`; `command -v blaze`.
