# Topcoat UI adoption research (2026-12-15)

**Status:** research + plan only. No Topcoat code is wired into any product yet.
**Trigger:** owner saw Topcoat described as faster than wasm and asked for a sourced
analysis against our steady states, a plan, and GSV tickets.
**Product window:** GSV (`S:/rust/GSV`). Pilots target poolAI/GSV UI surfaces only.

## 1. What Topcoat is (sourced facts)

- `tokio-rs/topcoat` (GitHub, MIT): "a batteries-included framework for building web apps",
  by the Tokio team. Server-rendered HTML written in Rust via the `view!` macro; async
  components; module-based routing; asset pipeline; Tailwind support without Node; htmx and
  Datastar integrations; sessions/cookies; Fluent l10n; mail; OpenAPI.
  <https://github.com/tokio-rs/topcoat> (read 2026-12-15)
- Reactivity without a wasm bundle: a `$(...)` expression is type-checked Rust that Topcoat
  evaluates on the server for the first render and also translates to JavaScript for browser
  updates. `#[shard]` components re-render on the server when their arguments change and the
  new HTML is swapped in. `#[procedure]` exposes async server functions to the browser.
  `live!`/`emit!` stream HTML over one WebSocket per tab. (README, same source)
- Version line: docs.rs shows `topcoat 0.7.0`; the LogRocket walkthrough uses `v0.10.0`
  (MSRV Rust 1.98) and measures the shared browser runtime at **15,160 bytes gzipped**.
  <https://blog.logrocket.com/building-with-topcoat-the-rust-framework-that-skips-webassembly-entirely/>
  (published 2026-11-03, read 2026-12-15)
- Stability: the README says "Early-stage and experimental. Expect breaking changes."
  v0.10.0 documents six known Rust↔JS expression mismatches (e.g. early `return` inside a
  runtime `if`, non-finite captured floats).
- Comparison table (LogRocket, v0.10 vs Leptos 0.8 / Dioxus 0.7 / Loco 1.2 / Cot 0.7):
  Topcoat = server-rendered with `$(...)`-to-JS; Leptos/Dioxus = Rust compiled to wasm
  (Dioxus also LiveView); Loco = Tera templates; Cot = Askama templates.

## 2. Why "faster than wasm" is only partly true

- Topcoat's win is **startup and payload**: no wasm download/instantiate, HTML first paint,
  one tiny shared JS runtime that interprets embedded expressions. That is the comparison the
  articles make when they say it beats wasm UI frameworks.
- Counterpoint kept honest: wasm's value proposition is **write once**, not raw speed
  (<https://nickb.dev/blog/the-webassembly-value-proposition-is-write-once-not-performance/>,
  read 2026-12-15). For compute-heavy browser work wasm remains the right tool.
- Therefore: Topcoat can win on **UI rendering/interactivity**; it does not replace wasm for
  **compute** (our mesh kernels, dequant, tensor ops).

## 3. Our steady states (what Topcoat has to fit into)

| Product | UI today | Steady-state rule |
|---|---|---|
| GSV (hub) | thin HTML/CSS/JS glue in `ui/`; axum server on `:9999` | Rust 95–100% / wasm 0–5%; thin js glue allowed; no npm/Node; max Rust architecture |
| poolAI | Rust-rendered HTML strings in `src/ui/mod.rs` + JS glue + `poolai-ui-core` wasm helpers | same ecosystem rule; no npm; axum |
| mesh-wasm | wasm dequant/matmul kernels on phones | wasm is **compute**, stays |
| telenetis | Telegram Mini App dashboard (`:9800`) | Telegram WebView constraints; HTMX-style plan |
| APK (planned) | native Rust-ratio phone client | server-rendered Topcoat is not the APK |

## 4. Where Topcoat wins / loses (per surface)

| Surface | Verdict | Why |
|---|---|---|
| poolAI admin/read-only UI | **WIN candidate (pilot)** | Largest hand-written HTML-string surface; typed `view!` components replace string concat; `poolai-ui-core` browser wasm helpers could collapse into server-rendered Rust + JS expressions (wasm UI surface → 0) |
| GSV Galaxy UI | **PILOT candidate** | Thin glue today; Topcoat would make pages typed Rust. But the hub is axum and the ratio is already Rust-first, so the win is smaller |
| mesh-wasm compute | **NO** | Topcoat is a UI framework; browser compute stays wasm |
| telenetis Mini App | **LATER** | Topcoat has an htmx integration and SSR fits, but Telegram WebView chrome + `:9800` supervisor stay; not a first pilot |
| APK client | **NO** | Native Rust app; Topcoat is server-rendered web |

## 5. Risks

1. **0.x churn** — breaking changes expected; pin exact versions and review release notes.
2. **Framework ownership** — `topcoat::start(router)` owns the server entry; coexistence with
   our axum hub in one process is unproven. Pilots must run as separate loopback-only bins,
   never a second public listener and never a tunnel.
3. **Expression mismatches** — avoid early return/break/continue inside runtime `if`, and
   capture only finite floats (documented v0.10 issues).
4. **i18n model differs** — Topcoat l10n is Fluent; our UI i18n is JS `poolaiT`. A pilot should
   keep the existing strings and not migrate i18n.
5. **Tailwind pipeline** — Topcoat's Tailwind support needs no Node, but it adds asset-build
   steps; our CSS is plain, so a pilot should use plain CSS first.
6. **MSRV** — v0.10 needs Rust 1.98; we pin `stable-x86_64-pc-windows-gnu` (1.100.x), OK.

## 6. What would count as "Topcoat wins" (measurable gates)

For an identical read-only page rendered both ways:

1. **Client payload**: wasm helper bundle + glue vs Topcoat runtime + inline expressions
   (expected Topcoat smaller; must be measured, not assumed).
2. **TTFB and first interaction** on LAN loopback (median of N runs, same machine).
3. **LOC and test count** for the same page (Rust ratio from `gsv-loc-audit`).
4. **No regressions**: existing page tests stay green; no npm; no tunnel; no `:8091`.

Adoption only if payload is smaller **and** LOC/tests are not worse **and** all gates are green.
Otherwise the plan records a documented "defer".

### Measured 2026-12-15 (TC-2, poolAI pilot bin `topcoat-pilot`)

Run: `cargo run -j1 --features topcoat-pilot --bin topcoat-pilot` (loopback only:
Topcoat on `127.0.0.1:38180/`, the real axum UI router on `127.0.0.1:38181/help`), 20 requests
each, debug build, medians:

| Metric | Topcoat `/` | axum `/ui/help` |
|---|---|---|
| TTFB | **4.75 ms** | 7.91 ms |
| total | **5.18 ms** | 8.38 ms |
| HTML payload | **698 B** | 200 701 B |

Static UI asset surface today: 6 JS glue files **73 780 B** + UI wasm **108 392 B** JS bindings +
**599 704 B** `.wasm` (≈708 KB raw) vs the Topcoat shared runtime **15 160 B gzip**
(v0.10.0, external measurement in §1).

Gate verdict for this pilot: payload smaller ✅, TTFB smaller ✅, existing page tests untouched ✅.
Caveats kept honest: one machine, loopback, debug build; the axum page carries the full inline
common JS (that is the real page) while the Topcoat page is static (its runtime is not loaded);
Topcoat is 0.x. LOC: the pilot bin is ~65 lines including the axum comparator server; the help
page itself is ~25 lines vs the Topcoat page ~30 (no i18n keys). The final adopt/partial/defer
call stays with the owner (TC-5).

### Decision 2026-12-15 (TC-5, owner)

Owner chose **adopt full poolAI UI**. Architecture note from the Topcoat 0.12.1 source:
`topcoat::router::tower::TowerRoute` mounts any tower service (i.e. the existing axum app) inside a
Topcoat router, so the supported migration is **Topcoat as the outer server** with axum kept for
`/api` while `/ui` pages move over page by page. The other direction is not supported:
Topcoat's `RouterService` is `Service<Request<Incoming>>` (hyper server level), so Topcoat cannot
be mounted inside axum directly. Topcoat stays pinned at 0.12.1 (0.x); wasm compute (mesh
kernels) is unaffected. Migration band: TC-7 (coexistence spike) and TC-8 (read-only batch 1);
AGENTS/ratio-canon updates land with TC-7/TC-8.

### TC-7 spike result 2026-12-15 (coexistence proven)

The existing axum UI router is mounted inside Topcoat with
`TowerRoute::any("/legacy/{*rest}", legacy)` + `StripPrefixLayer::new("/legacy")` on ONE
loopback listener (`topcoat-pilot`, feature `topcoat-pilot`). `axum::Router` satisfies the
`TowerRoute` service bounds (compiled and served). Measured single runs:

| Route | Status | Payload | TTFB |
|---|---|---|---|
| Topcoat `/` | 200 | 698 B | 6.0 ms |
| axum `/legacy/help` via Topcoat | 200 | 200 701 B | 8.8 ms |
| axum `/legacy/workers` via Topcoat | 200 | 216 134 B | 8.7 ms |

Payloads are byte-identical to the standalone axum server; the extra Topcoat hop costs ~1–3 ms
of TTFB on loopback. This is the migration vehicle for the full-adopt decision.

### TC-8 batch-1 result 2026-12-15

Four read-only pages are Topcoat `view!` pages in the pilot bin while the existing axum API
(`/api/*`) and UI (`/legacy/*`) run inside it:

| Page | Topcoat payload | axum payload (legacy path) |
|---|---|---|
| `/status` | 588 B | 198 653 B |
| `/health` | 588 B | 198 653 B |
| `/metrics` | 591 B | 198 658 B |
| `/help` (`/`) | 703 B | 200 701 B |

TTFB: Topcoat pages ~4.9–6.3 ms; axum pages ~8.1–8.4 ms. The axum API answers
`/api/v1/status` through Topcoat (49 B JSON). `<script>` content renders verbatim (Topcoat treats
it as raw text), so the polling JS stays intact. The old axum handlers stay as the `/legacy`
fallback until Topcoat becomes the default UI; deleting them is the follow-up when the feature
flips to default.

### TC-9a result 2026-12-15

- Route precedence proven in the pilot first: a specific Topcoat page wins over the
  `TowerRoute` catch-all (`/legacy/probe` 200 while `/legacy/help` still reaches axum).
- poolAI: feature `topcoat-ui` (default off) wraps the plain-HTTP serve path with Topcoat.
  `/ui/status`, `/ui/health`, `/ui/metrics` are Topcoat pages; everything else falls through to
  the unchanged axum app. TLS serve (`axum_server`) is untouched.
- Gates: `cargo check -p poolai --lib -j1` green for the default (36 s) and with the feature
  (2 m 40 s). poolAI `7e05a8722`; FM row `MODULE-TOPCOAT-UI`; poolAI vision rev 512.

### TC-9b batch 2 result 2026-12-15

- The Topcoat shell now serves **11** read-only pages: status, health, metrics, jobs, memory,
  discovery, rewards, ops, instances, topology, grid.
- Parity test `migrated_pages_answer_200_and_fallbacks_reach_axum` serves the shell on an
  ephemeral loopback port and asserts 200 for every migrated page plus a marker path reaching
  the unchanged axum fallback: 1/1 green under `cargo test --lib --features topcoat-ui`.
  poolAI `442666920`; vision rev stays 512.
- Still open in TC-9: the flip to default (TC-9c, needs the full CI verdict) and deletion of the
  old handlers + wasm UI helpers (TC-9d/TC-6).
- Write pages: authorization design pass recorded at
  `poolAI/docs/development/TOPCOAT_WRITE_PAGES_AUTH_DESIGN_2026-12-15.md` - header-JWT guard
  inside every Topcoat procedure/shard (layout guards are bypassed), fail-closed 401/403 with the
  same `AUTH_*` codes, 401/403/allowed tests per procedure, no cookie-CSRF model while auth is
  header-based. poolAI `2e13b004b`.

## 7. Bands (tickets on the GSV board)

| Band | What | Product |
|---|---|---|
| **TC-1** | This research doc + roadmap band + tickets (done with this file) | gsv |
| **TC-2** ✅ | Measured micro-benchmark: same help page in Topcoat vs current axum string render; numbers in §6 (TTFB 4.75 vs 7.91 ms, payload 698 B vs 200 701 B) | poolai |
| **TC-3** ✅ | poolAI pilot behind a feature flag: `/ui/help` clone in a loopback-only Topcoat bin (`topcoat-pilot`, feature `topcoat-pilot`); existing app untouched | poolai |
| **TC-4** ⏸ | GSV pilot: one Galaxy read-only page in a loopback-only Topcoat bin for measurement only (hub stays axum) | gsv |

Deferred 2026-12-15: GSV's UI is a single static `ui/index.html` (51 832 B) plus assets, entirely client-rendered JS - there is no Rust-rendered page to compare like-for-like. The measured answer already comes from the poolAI pilot (TC-2/TC-3).
| **TC-5** ✅ | Decision gate: 2026-12-15 owner chose **adopt full poolAI UI** (numbers in §6); migration band TC-7/TC-8 opened, TC-6 stays for the wasm surface | gsv |
| **TC-6** | If adopted: remove the corresponding browser wasm UI helpers from `poolai-ui-core` and record the wasm-surface delta | poolai |
| **TC-7** | Coexistence spike: Topcoat outer + the existing axum UI mounted via `TowerRoute` on one loopback listener | poolai |
| **TC-8** | Read-only page batch 1 (help/status/health/metrics) migrated to Topcoat behind the feature, old handlers deleted after both suites are green | poolai |
| **TC-9** | Default-UI switch band: plan [`../../superpowers/plans/2026-12-15-topcoat-default-ui-switch.md`](../../superpowers/plans/2026-12-15-topcoat-default-ui-switch.md) - 9a shell in the real server · 9b page batches · 9c flip default · 9d delete old UI + wasm helpers | poolai |

**Not in scope:** replacing axum, touching mesh-wasm compute, Telegram Mini App rewrite,
APK changes, any npm/Node toolchain, any tunnel or off-box listener.
