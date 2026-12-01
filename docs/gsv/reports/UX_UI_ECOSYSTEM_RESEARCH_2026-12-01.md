# UX/UI ecosystem research + debug/fix plan — 2026-12-01

**Method:** live Lighthouse + console through the in-app OpenCode browser against the
GSV hub (`:9999`), plus read-only scan of FM/roadmap/plan docs in GSV, poolAI,
omniroute, adoreble_wifi and telenetis. No npm/Node used (ecosystem rule).

## 1. Live measurements (GSV)

| Page | Accessibility | Best practices | SEO | Console |
|---|---:|---:|---:|---|
| Galaxy UI `/` | **1.00** | 1.00 | 0.80 | clean |
| Ecosystem monitor `/sys` | **1.00** | 1.00 | 0.75 | clean |
| Mesh worker `/wgpu` | **0.86** | 1.00 | 0.75 | clean |

SEO 0.75–0.80 is expected for local ops pages (no meta description) and is **not**
a defect for this ecosystem. The real defect is `/wgpu` accessibility.

**Axe findings on `/wgpu` (exact):**
- `color-contrast` on `body > div.sticky > button#wjoin` — white text on `#16a34a`
  = **3.29:1**, required **4.5:1** (serious).
- `landmark-one-main` — document has no `<main>` landmark.
- `meta-description` — SEO only, intentionally not scheduled.

`/wgpu` is generated in Rust (`src/boxes/wgpu.rs`), so the fix is in GSV Rust code
plus a contract test — not in a JS framework. Tracked as **UX-1** (`t-1796152122778702800`):
`.sticky button.go` → `#15803d` (~5:1) and a closed `<main>` wrapper; TDD test
`page_a11y_contrast_and_main_landmark` in `tests/gsv_wgpu_contracts.rs`.
**Live re-check is owner-window work**: the deployed `target/live` binary must be
recopied/restarted before Lighthouse on the real hub reflects the source fix.

## 2. What the docs say (FM/concept/plan baseline)

| Product | Canon UX/UI state | Gap / watch item |
|---|---|---|
| **GSV** | band 125 a11y/error/offline contracts (PH-S1894/1895), `ui/index.html` thin glue + all Rust cards; `/sys` sticky vitals + top Mesh block; `/wgpu` mobile-first PWA with persistent IDB cache (R3) | `/wgpu` contrast + landmark (UX-1); no live a11y gate in normal `cargo test` — only source contracts |
| **poolAI** | FM-013/014/015 admin JSON contracts, FM-018 skip links/focus-visible/aria-live/aria-current, FM-019 pa11y+axe, FM-031 21 pa11y URLs, FM-045 design tokens, PH-S14 high-contrast theme | GitHub run 1722 (UI-adjacent module 4) had **2 path-filter skips**: Pa11y WCAG 2.2 + Playwright admin E2E → no current browser verdict; **UX-3** (`t-1796152122968391600`), CI-runner only |
| **omniroute** | CNV-1 W29/W30 added Rust ports and opt-in napi/wasm/adapter; admin UI remains TS runtime (source of truth) | No a11y measurement for admin UI in this ecosystem lane; TS epic is owner-gated, no npm locally |
| **adoreble_wifi** | ADO-4 single-file dark `/ui` (Overview / Adapters / Settings / Join-QR / Logs), SSE logs; no external deps | No axe/Lighthouse run recorded; plugin owns its UI rules |
| **telenetis** | PH-S2829 ticket lifecycle UX: `available_actions`, reclaim, offline/empty states, i18n en/uk/ru, 12 tests | UI needs live phones/relay — currently down (fail-open), owner-gated |
| **rusty-engine / LinFS / others** | No browser UI surface in this environment | No action |

## 3. Prioritized debug/fix bands

| Priority | Band | Product | Trigger evidence | Gate | Owner? |
|---|---|---|---|---|---|
| **P0** | UX-1 — `/wgpu` a11y | gsv | Lighthouse 0.86, two exact axe nodes | fmt/clippy/cargo test + source contract; live Lighthouse after apply | live apply — **owner window** |
| **P1** | UX-3 — a11y/E2E verdict | poolai | run 1722 path-filter skips | authorized CI dispatch of `a11y.yml`/`e2e.yml`; link run numbers | CI-runner only (no local npm) |
| **P2** | UX-2 — this research + plan | gsv | docs/FM sweep | docs-only, diff-check, sync | no |
| **P3** | plugin UI audits (adoreble `/ui`, omniroute admin, telenetis Mini App) | plugins | no live measurement yet | each plugin runs its own gates; no kit copy into plugins | owner/live environment |

## 4. Debug checklist for future UI fixes (Rust-first)

1. Measure first: Lighthouse/snapshot/console on the **live** page; save score + failing node IDs.
2. Locate the generator: GSV pages are Rust-generated — fix `src/boxes/*.rs` and pin with a
   contract test; never patch built HTML in `target/live`.
3. TDD: failing assertion → minimal fix → green contract; include the before/after contrast ratio.
4. Rust gates: `cargo fmt --all -- --check`, `cargo clippy --all-targets`, `cargo test`,
   `gsv-loc-audit -- --stretch-96`, `cargo xtask sync --check`.
5. Live proof requires an owner-window recopy/restart (`cargo xtask live` / apply); only then
   re-run Lighthouse and call the fix verified. Do not kill `target/live` before tests.
6. Plugin UIs keep their own rules and `target/`; GSV kit/docs are never copied into them.

## 5. Out of scope

SEO meta descriptions on local ops pages; `:8091` bring-up; npm/Node execution; rebook books;
RB-\* tickets; any image→answer/quality claim (G13 blocked).
