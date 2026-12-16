# Topcoat across every project UI (2026-12-15)

**Owner directive (2026-12-15):** "спочатку треба topcoat по ui всіх проектів" - Topcoat has to
cover the UI of every project. Research + measured pilot: [`../../gsv/research/TOPCOAT_UI_RESEARCH_2026-12-15.md`](../../gsv/research/TOPCOAT_UI_RESEARCH_2026-12-15.md).

## Proven pattern (from poolAI, reuse everywhere)

1. `topcoat = { version = "=0.12.x", optional = true, features = ["tower"] }` in the product's
   own `Cargo.toml`, behind a `topcoat-ui` feature (default off).
2. Topcoat outer router; the product's existing server (axum, etc.) mounted inside via
   `TowerRoute::any("/{*rest}", app)`; specific Topcoat pages win over the catch-all.
3. Pages migrated one batch at a time; every batch keeps a parity contract
   (old path still answers 200 through the fallback).
4. wasm stays for **compute** (mesh kernels, dequant); Topcoat replaces **UI rendering**.
5. No npm/Node, no Tailwind in the first pass, no tunnel, no second public listener, no `:8091`.

## Web-UI inventory and phases

| Product | UI today | Phase | Ticket |
|---|---|---|---|
| **GSV (host)** | static `ui/index.html` + assets served by the hub (`:9999`) | **E0 - start here** | `TCX-GSV` |
| poolAI | axum `/ui` strings + wasm helpers; Topcoat shell already behind `topcoat-ui` (11 pages) | E1 (finish TC-9c/TC-9d) | existing TC-9 |
| adoreble_wifi | `crates/adoreble-api/ui` (`:9770`) | E2 | `TCX-ADOREBLE` |
| LinFS | `ui/index.html` | E2 | `TCX-LINFS` |
| rusty-engine | `ui/index.html` | E2 | `TCX-RUSTY` |
| gsv-fruttyfly | `web/index.html` | E2 | `TCX-FRUIT` |
| CoreBoard_Labs_shop | `ui/index.html` | E2 | `TCX-COREBOARD` |
| rebook | `ui/` | E2 | `TCX-REBOOK` |
| telenetis | Mini App dashboard (`:9800`) | E3 | `TCX-TELENETIS` |

Products without a web UI (llama-rs, mesh-node, ORR_DESKTOP desktop GUI, omniroute, sport-forcast,
gsv-wgpu, platinoff-profile) are out of scope until they grow one.

## Finding 2026-12-15: static single-page UIs are NOT a wrap

adoreble_wifi (and the same shape in LinFS, rusty-engine, gsv-fruttyfly, CoreBoard_Labs_shop,
rebook) embeds its whole page - HTML + inline CSS + inline JS - as one string
(`include_str!("../ui/static/index.html")`, 336 lines / 17.5 KB for adoreble). Topcoat 0.12.1 has
no raw-HTML escape hatch in `view!` (only internal unescaped writer methods), so a shell wrap
cannot serve such a page. Those products need a real componentization band: page sections become
`view!` components and the inline JS logic moves to `#[procedure]`s (with the auth guard design).
poolAI was the easy case because its pages were already Rust-rendered fragments.
LinFS is the opposite extreme: its `ui/` is static files with **no Rust server at all**, so a
Topcoat band there first needs a server decision (new axum/Topcoat entry) before any migration.

## Rules per product

- The migration happens **in that product's repo** with its own gates and one commit; the GSV kit
  is never copied into the plugin tree.
- Pin Topcoat exactly per repo (`=0.12.x`); upgrades are separate bands.
- Each product keeps its existing auth/role semantics; write endpoints get a guard inside every
  procedure/shard (design: poolAI `docs/development/TOPCOAT_WRITE_PAGES_AUTH_DESIGN_2026-12-15.md`).
- A product's UI migration is done only when the old UI is deleted and its tests moved or retired.

## E0 (GSV host, this band)

- Add the optional `topcoat-ui` feature to GSV and a loopback-only bin that renders one read-only
  Galaxy page server-side (hub metrics + vision summary) for measurement against the current
  client-rendered page. The hub listener is untouched.

### E0 result 2026-12-15

- GSV feature `topcoat-ui` (default off) + `src/bin/gsv_topcoat_pilot.rs`: a server-rendered
  read-only Galaxy page on `127.0.0.1:38182` reading the hub metrics and the vision manifest.
- Measured: Topcoat page **379 B**, TTFB ~36-39 ms steady (236 ms cold; the data fetch dominates
  - the hub `/api/sys/metrics` itself takes ~479 ms on a sampling call). Baseline hub pages:
  `/sys` 26 132 B ~8 ms, `/` 51 832 B ~8 ms.
- Built at ~929 MB RAM with `-j1` (4 m 48 s). Caching the hub read is the obvious next tuning.
