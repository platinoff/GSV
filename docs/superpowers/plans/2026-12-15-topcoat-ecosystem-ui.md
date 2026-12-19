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
| **GSV (host)** | static `ui/index.html` (51 832 B, one inline-JS Galaxy app) + `assets/mesh-wasm.wasm` (20 KB) + `newyear/`; served by the hub (`:9999`) | **E0 done (pilot) - full UI next** | `TCX-GSV` done; GSV-UI-1..4 |
| poolAI | axum `/ui` strings + wasm helpers; Topcoat shell already behind `topcoat-ui` (11 pages) | E1 (finish TC-9c/TC-9d) | existing TC-9 |
| adoreble_wifi | `crates/adoreble-api/ui/static/index.html` (336 lines, embedded, axum `:9770`) | E2 - wrap done (`319c134`), componentization next | `TCX-ADOREBLE` done |
| LinFS | `ui/index.html` + `app.js` + `style.css`; axum fallback at `crates/linfs-mount/src/fallback.rs` (`:9998`) | E2 - wrap done (`346cc78`), runtime parity pending a mounted image | `TCX-LINFS` done |
| rusty-engine | `ui/index.html`; server in `src/http.rs` (`rusty` bin) | E2 - design band: hand-rolled accept loop, no tower service | `TCX-RUSTY` (blocked) |
| gsv-fruttyfly | `web/index.html` | E2 - wrap done (`316725f`), componentization next | `TCX-FRUIT` done |
| CoreBoard_Labs_shop | `ui/index.html`; axum app (`src/app.rs`, `src/ui.rs`) | E2 - wrap done (`e3efb7f`), Rust pages componentization next | `TCX-COREBOARD` done |
| rebook | `ui/{cover,kdp,products}.html`; axum server `src/web.rs` | E2 - blocked on owner WIP in the tree (Cargo.toml), then wrap + componentize | `TCX-REBOOK` (blocked) |
| telenetis | Askama templates `src/ui/templates/*.html` on the `:9800` axum supervisor | E3 - wrap done (`1f4f7db`): /board via Topcoat + RemoteAddr→ConnectInfo bridge; runtime parity deferred (live bot) | `TCX-TELENETIS` done |

Products without a web UI (llama-rs, mesh-node, ORR_DESKTOP desktop GUI, omniroute, sport-forcast,
gsv-wgpu, platinoff-profile) are out of scope until they grow one.

## Finding 2026-12-15: static single-page UIs are NOT a wrap

**SUPERSEDED the same day by GSV-UI-1:** a `RawHtml` node over the public `NodeViewParts`
trait + `PartsWriter::push_str_unescaped` renders repo-owned markup verbatim, so static
single-page UIs CAN be served through Topcoat (proven byte-identical in GSV, then in
adoreble_wifi `319c134`). Componentization still follows page by page; the wrap is now the
first band for each product.

Original finding (kept for the record): adoreble_wifi (and the same shape in LinFS,
rusty-engine, gsv-fruttyfly, CoreBoard_Labs_shop, rebook) embeds its whole page - HTML + inline
CSS + inline JS - as one string (`include_str!("../ui/static/index.html")`, 336 lines / 17.5 KB
for adoreble). Topcoat 0.12.1's `view!` has no raw-HTML syntax of its own (only internal
unescaped writer methods), so a shell wrap without a custom node cannot serve such a page.
poolAI was the easy case because its pages were already Rust-rendered fragments.
LinFS is the opposite extreme: its `ui/` is static files and the only Rust server is the
`/api/fs/*` axum fallback in `linfs-mount` (no page server), so the LinFS band had to add the
page route itself (done 2026-12-16, `346cc78`).

## Rules per product

- The migration happens **in that product's repo** with its own gates and one commit; the GSV kit
  is never copied into the plugin tree.
- Pin Topcoat exactly per repo (`=0.12.x`); upgrades are separate bands.
- Each product keeps its existing auth/role semantics; write endpoints get a guard inside every
  procedure/shard (design: poolAI `docs/development/TOPCOAT_WRITE_PAGES_AUTH_DESIGN_2026-12-15.md`).
- A product's UI migration is done only when the old UI is deleted and its tests moved or retired.

## GSV full UI (host) - bands

The GSV UI is one 51 832 B `ui/index.html` with inline JS, plus `assets/mesh-wasm.wasm`
(compute - stays) and `newyear/`. Owner directive 2026-12-15: the whole GSV UI goes to Topcoat.

| Band | What | Parity |
|---|---|---|
| GSV-UI-1 | Topcoat shell for the hub `/` page behind `topcoat-ui`: header/nav/layout as `view!` components, the existing inline JS still runs (same DOM ids/classes) | hub `/` answers 200 from both; no listener change |
| GSV-UI-2 | Galaxy cards in batches: each batch becomes `view!` components with identical ids/classes so the untouched JS keeps working | per-batch DOM-id contract test |
| GSV-UI-3 | Move inline JS logic to Topcoat procedures/signals in batches (with the auth-guard design) | per-batch behavior test |
| GSV-UI-4 | Flip default, delete the inline JS, retire the wasm UI surface (mesh wasm stays for compute) | full `cargo test`, stand smoke, ratio |

**GSV-UI-1 result 2026-12-15:** the whole Galaxy shell is served by Topcoat with
**byte-identical parity** - head 12 822 B and body 38 919 B match `ui/index.html` exactly. The
mechanism is a `RawHtml` node built on the public `NodeViewParts` trait +
`PartsWriter::push_str_unescaped`. This supersedes the earlier "no raw-HTML escape hatch"
finding: every static single-page UI (adoreble_wifi, LinFS, rusty-engine, gsv-fruttyfly,
CoreBoard, rebook) can now be wrapped the same way, and componentization can proceed page by
page. Ticket GSV-UI-1 done.

**GSV-UI-2 result 2026-12-15:** the 35 Galaxy cards are now a parsed `Card` table rendered by
the `card(class, card, group, title, hint, body)` component - typed attributes and heading, the
body kept verbatim. `/galaxy2` normalized body is byte-identical to the original
(`BODY2_PARITY_OK`) with the same `data-card` sequence. Ticket GSV-UI-2 done.

**GSV-UI-3 batch 0 result 2026-12-16:** the pilot pages moved from the bin into the library
module `src/topcoat_ui.rs` (one router shared by the hub and the `gsv-topcoat-pilot` bin) and
the router is mounted **inside the real hub** as the axum root fallback via
`topcoat::router::tower::TowerService` (per the CORRECTION in
[`2026-12-15-topcoat-server-integration-design.md`](2026-12-15-topcoat-server-integration-design.md)).
The fallback is added before the security layers, so the CSRF/body-cap gate and the CSP
headers still wrap every Topcoat reply; the hand-rolled accept loop and the `/api/wgpu/ws`
push channel are untouched. Feature `topcoat-ui` stays default off. Contract tests
(`tests/gsv_topcoat_contracts.rs`, 5/5 with the feature): axum keeps `/`, `/galaxy` head/body
byte-identical to `ui/index.html`, `/galaxy2` normalized parity + same `data-card` order,
security header on the fallback, axum API untouched, unknown path 404. Next batch: the
runtime asset pipeline (`RuntimeLayer` + `.assets(...)`) and the first JS -> procedure move.

**GSV-UI-3 batch 1 result 2026-12-16:** the runtime asset pipeline now works in the hub.
`topcoat_ui::materialize_runtime_assets` recovers the `asset!` declarations from the running
binary (`RawAsset::find_in_binary`), copies the files and writes a `Manifest` into the
gitignored `data/topcoat_assets`; the router registers the bundle with `.assets(...)` plus
`RuntimeLayer`, so `/_topcoat/assets/*` is served by Topcoat itself. `AppState` is registered
in the Topcoat context (`.with(state)`), which lets server-rendered shards use the same boxes
as the axum handlers. First migrated logic: `/galaxy-live` renders the `health` card through a
`#[shard("/galaxy/card")]` whose refresh button bumps a signal and re-runs the shard on the
server; the shard body is asserted to match the axum `/api/ui/card/health` wire. Read-only, so
no auth guard yet - write shards take the header-JWT guard design before their first batch.
Contracts: 7/7 with the feature (asset route 200 + `text/javascript`, shard endpoint 200).

**GSV-UI-3 batch 2 result 2026-12-16:** the group switch moved to the server. `/galaxy-grid`
renders a `grid_live` shard: the group buttons set a group signal and the refresh button
bumps a tick signal, so the shard re-runs on the server and fetches every card of the active
group from the same `card_wire` + `render_card` path the axum routes use (the inline
`setGroup` + `visibleRustCards` + `getText` loop is replaced for that page). Contract: a rerun
carrying the group signal set to `vision` returns the vision cards and drops the sprint ones
(8/8 total with the feature).

**GSV-UI-3 batch 3 result 2026-12-16:** the first **write** procedure, with its guard inside the
procedure (design: poolAI `TOPCOAT_WRITE_PAGES_AUTH_DESIGN_2026-12-15`). GSV has no user
identity, so the authority is the hub lane + origin policy: `require_mutation` reads the Host
header (`security::transport_mode`, tunnel refused) and re-runs `security::gate_post` on
`sec-fetch-site`/`Origin` - the same policy `security_gate` enforces on axum, re-checked
because procedure endpoints are reachable directly. `#[procedure("/api/topcoat/tickets/claim")]`
reuses `tickets::wire_claim`; `/galaxy-tickets` renders open tickets with a claim button per
row whose async handler calls the procedure and bumps the tick signal. A real identity guard
(header JWT) would be an owner decision, like poolAI's Bearer JWT. Contracts: 10/10 with the
feature, on an isolated board - no Host header is refused with no mutation, a same-origin
loopback call flips the row to `in_progress`.

**GSV-UI-3 batch 4 result 2026-12-16:** the rest of the ticket actions - `done`, `error`,
`reclaim` - are procedures with the same `require_mutation` guard, reusing `wire_done`,
`wire_error`, `wire_reclaim`. The tickets shard lists open rows with `claim` and in-progress
rows with `done` / `error` / `reclaim`; every handler calls its procedure and bumps the tick.
Contracts: 11/11 with the feature - on the isolated board claim flips to `in_progress`, done
closes to `done`, error blocks to `blocked`, reclaim returns the row to `open`.

**GSV-UI-3 batch 5 result 2026-12-16:** `reopen` moved behind a guarded Topcoat
procedure (`/api/topcoat/tickets/reopen`, same `require_mutation` + `wire_reopen`
path) and the tickets shard now lists `blocked` rows with a `reopen` button
(handler calls the procedure then bumps tick). No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0
failed.

**GSV-UI-3 batch 6 result 2026-12-16:** `presence` and `next` moved behind
guarded Topcoat procedures (`/api/topcoat/tickets/presence`,
`/api/topcoat/tickets/next`; `require_mutation` + `wire_presence`/`wire_next`
with the same `telegram::last_signal()` source as the HTTP handler). The tickets
shard exposes `presence`/`next` buttons (procedure call + tick bump). No
default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed (one transient parallel FS race
observed on first full run; isolated rerun + full rerun green).

**GSV-UI-3 batch 7 result 2026-12-16:** `ranks review` moved behind guarded
Topcoat procedure `/api/topcoat/ranks/review` (`require_mutation` +
`ranks::wire_post` action=review). No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0
failed.

**GSV-UI-3 batch 8 result 2026-12-16:** `update notify` moved behind guarded
Topcoat procedure `/api/topcoat/update/notify` (`require_mutation`, sets
`update_flag` + emits `update_available` SSE like HTTP handler; no apply/exit).
No default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed (full rerun green).

**GSV-UI-3 batch 9 result 2026-12-16:** `telegram poll` moved behind guarded
Topcoat procedure `/api/topcoat/telegram/poll` (`require_mutation`; honors
dry-run header via `telegram::header_dry_run`, calls `telegram::poll_once` like
HTTP handler). No default/CI change. Evidence: `cargo fmt --all -- --check` OK;
`cargo check --features topcoat-ui` OK; `cargo test --features topcoat-ui
--test gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 10 result 2026-12-16:** `vision sync` moved behind guarded
Topcoat procedure `/api/topcoat/vision/sync` (`require_mutation`; does
`usage::merge_omniroute_pull` + `vision::wire_sync` like GET `/api/vision/sync`).
No default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed (full rerun green).

**GSV-UI-3 batch 11 result 2026-12-16:** `tickets walk` (no-arg) moved behind
guarded Topcoat procedure `/api/topcoat/tickets/walk` (`require_mutation`;
`wire_walk` with empty body). No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0
failed.

**GSV-UI-3 batch 12 result 2026-12-16:** `tickets bench` moved behind guarded
Topcoat procedure `/api/topcoat/tickets/bench` (`require_mutation`;
`wire_bench_post` with `run=true`, same as UI). No default/CI change.
Evidence: `cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui`
OK; `cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11
passed, 0 failed (full rerun green).

**GSV-UI-3 batch 13 result 2026-12-16:** `product select/open` moved behind
guarded Topcoat procedures `/api/topcoat/products/select` and
`/api/topcoat/products/open` (`require_mutation`; same lookup/state/open_folder
logic as HTTP handlers). No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0
failed (full rerun green; transient parallel FS race observed).

**GSV-UI-3 batch 14 result 2026-12-16:** `ide select` moved behind guarded
Topcoat procedure `/api/topcoat/ide/select` (`require_mutation`; same
IdeSelection/state/SSE emit as HTTP handler). No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0
failed (full rerun green).

**GSV-UI-3 batch 15 result 2026-12-16:** `ticket create` and `from-scenario`
moved behind guarded Topcoat procedures (`/api/topcoat/tickets/create`,
`/api/topcoat/tickets/from-scenario`; `require_mutation` + `wire_create`).
No default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 16 result 2026-12-16:** `tickets hook` moved behind guarded
Topcoat procedure `/api/topcoat/tickets/hook` (`require_mutation`; builds
phrase/source/id body and calls `wire_hook`). No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0
failed.

**GSV-UI-3 batch 17 result 2026-12-16:** `terminal run` moved behind guarded
Topcoat procedure `/api/topcoat/terminal/run` (`require_mutation`; uses
`terminal::run` allowlist + tracker record + SSE emit, same as HTTP handler).
No default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 18 result 2026-12-16:** `tickets walk (scenario id)` moved
behind guarded Topcoat procedure `/api/topcoat/tickets/walk-scenario`
(`require_mutation`; `wire_walk` with `scenario_id` + `create=true`). No
default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 19 result 2026-12-16:** `settings save` moved behind guarded
Topcoat procedure `/api/topcoat/settings/save` (`require_mutation`; parses JSON
patch and calls `settings::wire_post`). No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0
failed.

**GSV-UI-3 batch 20 result 2026-12-16:** wired no-arg Topcoat procedures into
the tickets shard UI (`walk`, `bench` buttons alongside presence/next). No
default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 21 result 2026-12-16:** added `/galaxy-products` Topcoat page
+ shard that lists products and wires `select/open` buttons to guarded
procedures (server-rendered list, tick refresh). No default/CI change.
Evidence: `cargo fmt --all` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0
failed.

**GSV-UI-3 batch 22 result 2026-12-16:** added `/galaxy-ops` Topcoat page+shard
with no-arg guarded procedure buttons (presence/next/walk/bench/ranks
review/update notify/vision sync/telegram poll). No default/CI change.
Evidence: `cargo fmt --all` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0
failed (full rerun green).

**GSV-UI-3 batch 23 result 2026-12-16 (spike):** added `/galaxy-create` page+shard
proving `signal<String> -> guarded ticket_create procedure arg` (button passes
`title.get()` into procedure) and a one-way input bind
(`:value=(expr!(title.get()))`, compiles). Confirms signal->procedure arg and
bind syntax; **browser input -> signal write-back remains unconfirmed** (no
Event target/value surrogate API found in topcoat-runtime 0.12.1). `update apply`
remains intentionally separate (process-exit). Evidence: fmt/check OK;
`gsv_topcoat_contracts` 11 passed, 0 failed.

Evidence note (2026-12-16, topcoat-runtime 0.12.1 source): browser signal has
`set()` (`browser/src/reactivity.ts`), Rust surrogate exposes
`SignalSurrogate::set()` for client exprs (`src/surrogate/signal.rs`);
`data-topcoat-bind:*` is one-way DOM/property binding (`src/bind_attribute.rs`,
`browser/src/dom/binding.ts`). Surrogate `Event` has no target/value accessor,
so “text input -> signal -> procedure arg” needs a confirmed pattern (or a small
runtime-supported API) before wiring forms.

**GSV-UI-3 batch 24 result 2026-12-16 (two-way form bind):** resolved the batch 23
blocker by re-checking topcoat-runtime 0.12.1 source: `EventTarget` *does* expose
`value: StringSurrogate` (`src/surrogate/event.rs`) and `SignalSurrogate<String>::set()`
accepts `StringSurrogate`, so the client expr can do `title.set(e.target.value)`.
`/galaxy-create` now wires `@input` -> `title.set(e.target.value)` and the create
button reads the live signal (`title.get()`) inside the async procedure call. No
default/CI change; no new dependency. Evidence: `cargo fmt --all -- --check` OK;
`cargo check --features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed (1 transient parallel FS race on the
first full run, isolated rerun green - same known flake).

**GSV-UI-3 batch 25 result 2026-12-16 (create form fields):** extended `/galaxy-create`
from a single-title spike into a real form using the confirmed two-way pattern:
`title/body/product` are separate signals, each bound with `:value` + `@input` write-back,
and `create` reads all three live values in the guarded `ticket_create` procedure call.
No default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 26 result 2026-12-16 (ops scenario input):** `/galaxy-ops` now has a
`scenario_id` signal with `:value` + `@input` write-back and a `walk scenario` button
that calls the guarded `ticket_walk_scenario` procedure with the live signal value.
Same confirmed two-way pattern; no default/CI change. Evidence: `cargo fmt --all -- --check`
OK; `cargo check --features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 27 result 2026-12-16 (ops terminal input):** `/galaxy-ops` now has a
`term_cmd` signal with `:value` + `@input` write-back and a `run` button that calls the
guarded `terminal_run` procedure with the live command (allowlist/tracker/SSE behavior
unchanged, same procedure as batch 17). No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 28 result 2026-12-16 (ops hook form):** `/galaxy-ops` now has
`hook_phrase/hook_source/hook_id` signals with two-way binds and a `hook` button that calls
the guarded `ticket_hook(phrase,id,source)` procedure with live values. No default/CI change.
Evidence: `cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 29 result 2026-12-16 (scenario/settings forms):** `/galaxy-create` gained a
`scenario_id` signal + two-way bind + guarded `ticket_from_scenario` action; `/galaxy-ops`
gained a `settings_json` signal + two-way bind + guarded `settings_save` action. No default/CI
change. Evidence: `cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 30 result 2026-12-16 (manual ticket actions form):** `/galaxy-ops` gained
`ticket_id` + `ticket_note` signals with two-way binds and guarded manual actions
`claim/done/error/reclaim/reopen` reading live signal values. No default/CI change.
Evidence: `cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 31 result 2026-12-16 (products manual id form):** `/galaxy-products` gained a
`product_id` signal with two-way bind and manual `select/open` actions calling guarded
procedures with the live value. No default/CI change. Evidence: `cargo fmt --all -- --check`
OK; `cargo check --features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 32 result 2026-12-16 (grid "all" group):** `/galaxy-grid` gained an `all`
group option (`cards_in_group` returns full card list when group=`all`) plus an `all` button,
moving more of the Galaxy group-switch behavior into the server-driven shard. No default/CI
change. Evidence: `cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 33 result 2026-12-16 (composed dashboard page):** added `/galaxy-dashboard`
Topcoat page that server-composes existing shards (`ops_live`, `products_live`,
`tickets_live`, `create_live`) into one page (no change to `ui/index.html`). Small step toward
replacing the monolith with composed server-driven pieces. No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 34 result 2026-12-16 (dashboard includes grid):** `/galaxy-dashboard` now also
includes `grid_live("all")` (server-rendered all-group card grid with group/refresh controls)
above the interactive ops/products/tickets/create shards. No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 35 result 2026-12-16 (preview shard):** added `/galaxy-preview` page +
`preview_live` shard that migrates the index "Box preview" JS form to Topcoat: `file` signal
(two-way bind) + render tick, server-side `preview::resolve`/`render` (same box as
`/api/preview`). No default/CI change. Evidence: `cargo fmt --all -- --check` OK;
`cargo check --features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 36 result 2026-12-16 (doc-preview shard):** added `/galaxy-doc-preview` page
+ `doc_preview_live` shard migrating the index "Doc Preview" JS form to Topcoat: `node_id`
signal (two-way bind) + show tick, server-side `vision::wire_doc_preview` rendered to a small
HTML summary. No default/CI change. Evidence: `cargo fmt --all -- --check` OK;
`cargo check --features topcoat-ui` OK; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 11 passed, 0 failed.

**GSV-UI-3 batch 37 result 2026-12-17 (vision-map node search):** added `/galaxy-vision-map`
page + `node_search_live` shard migrating the index "Vision Map" search/filter pair
(`searchVisionNodes` + `toggleMapLayer`): `query` and `layer` signals, L0–L5 filter chips
(layer names read from the manifest, active chip outlined like `markMapFilter`), server-side
`vision::wire_node_search` → `ui::render_node_search` (same wire as `/api/vision/node-search`).
Also fixed batches 33–36: `/galaxy-dashboard`, `/galaxy-preview` and `/galaxy-doc-preview`
(plus their shards) were defined but never registered in the shared router; they are wired now.
No default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check --features
topcoat-ui` OK; `cargo clippy --features topcoat-ui --all-targets` clean; `cargo test --features
topcoat-ui --test gsv_topcoat_contracts` = 13 passed, 0 failed (2 new: node-search layer
filter, batch pages registered).

**GSV-UI-3 batch 38 result 2026-12-17 (sprint-focus shard):** added `/galaxy-sprint-focus`
page + `sprint_focus_live` shard migrating the index "Sprint Focus" form (`loadSprintFocus`):
`sprint` signal (two-way bind) + show tick, server-side `vision::sprint_focus_svg` inlined as
the same SVG the axum route serves. No default/CI change. Evidence: `cargo fmt --all -- --check`
OK; `cargo check --features topcoat-ui` OK; `cargo clippy --features topcoat-ui --all-targets`
clean; `cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 14 passed, 0 failed
(new: sprint-focus shard renders the SVG for the signal).

**GSV-UI-3 batch 39 result 2026-12-17 (RSS ticker shard):** added `rss_ticker_live` shard
(migrating the index `loadRssTicker` inline JS) and composed it into `/galaxy-dashboard`: the
ticker items render on the server from the same `rss-ticker` card wire, inside the real ticker
chrome, with a refresh tick. No default/CI change. Evidence: `cargo fmt --all -- --check` OK;
`cargo check --features topcoat-ui` OK; `cargo clippy --features topcoat-ui --all-targets`
clean; `cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 15 passed, 0 failed
(new: ticker items match the card wire).

**GSV-UI-3 batch 40 result 2026-12-17 (omni test procedure):** added `/galaxy-omni` page +
`omni_live` shard (OmniRouter card from the same omni wire) and the guarded
`/api/topcoat/omni/test` procedure migrating the index `testOmniProvider` inline JS
(`omni::proxy::test_provider`, same as `POST /api/omni/test`). Also fixed the intermittent
parallel-test flake in `gsv_topcoat_contracts`: `isolated_app` named its temp board by pid +
nanosecond clock only, so two parallel tests could collide and one cleanup deleted the other's
board; a process-wide sequence number makes the names unique. No default/CI change. Evidence:
`cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK; `cargo clippy
--features topcoat-ui --all-targets` clean; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 16 passed, 0 failed, stable over 5 consecutive parallel runs (new:
omni page renders + guard fails closed without Host + unknown provider errors without network).

**GSV-UI-3 batch 41 result 2026-12-17 (update notify/apply):** added `/galaxy-update` page +
`update_live` shard (update card from the same wire, notify/apply buttons) and the guarded
`/api/topcoat/update/apply` procedure migrating the index `doUpdate` inline JS
(`update::apply_update`; same 200 ms flush exit outside a cargo test harness as the axum
handler). No default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo clippy --features topcoat-ui --all-targets` clean;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 17 passed, 0 failed (new:
update page renders and guarded apply answers OK under the harness).

**GSV-UI-3 batch 42 result 2026-12-17 (chrome controls):** added `/galaxy-chrome` page +
`chrome_live` shard migrating the header chrome behaviors (`cycleGpuMode` + `powerSoft` /
`powerReload`): `gpu` signal drives the starfield image source server-side, `power_open` bool
signal opens the power menu, soft sync calls the existing vision-sync procedure, reload bumps
the tick. No default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo clippy --features topcoat-ui --all-targets` clean;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 18 passed, 0 failed (new:
chrome shard follows the gpu/power signals).

**GSV-UI-3 batch 43 result 2026-12-17 (interactive node search):** the node-search results
are now `view!` rows with a per-row `open` link to `/galaxy-doc-preview?node=<id>` instead of
raw card HTML with inert buttons, and the doc-preview page reads `?node=` through
`router::parse_query_params` to seed its signal - the `openSearchNode` path without client
state. No default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check
--features topcoat-ui` OK; `cargo clippy --features topcoat-ui --all-targets` clean;
`cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 19 passed, 0 failed
(updated batch-37 contract for the link form; new: doc-preview seeds from the query param).

**GSV-UI-3 batch 44 result 2026-12-17 (header meta/trail):** added `/galaxy-header` page +
`header_live` shard migrating `refreshMeta` + `refreshTrail`: the meta line (name, version,
uptime, fingerprint), the vision trail (revision, next sprint, git head) and the update badge
render on the server from the same `server::health` and `vision::wire_summary` wires
(`health` is now `pub(crate)`). No default/CI change. Evidence: `cargo fmt --all -- --check` OK;
`cargo check --features topcoat-ui` OK; `cargo clippy --features topcoat-ui --all-targets`
clean; `cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 20 passed, 0 failed
(new: header shard matches `/api/health` version and `/api/vision` next sprint).

**GSV-UI-3 batch 45 result 2026-12-17 (assembled shell):** added `/galaxy-shell`, the first
page that composes the migrated pieces end to end: RSS ticker, header meta/trail, chrome
controls (gpu/power) and the group-driven Galaxy grid in one Topcoat document (the candidate
for the GSV-UI-4 flip). No default/CI change. Evidence: `cargo fmt --all -- --check` OK;
`cargo check --features topcoat-ui` OK; `cargo clippy --features topcoat-ui --all-targets`
clean; `cargo test --features topcoat-ui --test gsv_topcoat_contracts` = 21 passed, 0 failed
(new: the shell carries every migrated marker and stays on the sprint group).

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

## Program status 2026-12-16

| Product | Ticket | Wrap | Verification | Next |
|---|---|---|---|---|
| GSV (host) | GSV-UI-1/2 done | Topcoat serves the whole Galaxy shell; cards table-driven | byte-identical head/body parity | hub mount + runtime assets + group shard + guarded ticket actions done 2026-12-16; next shard batches, then GSV-UI-4 flip |
| poolAI | TC-3/7/8 done | Topcoat shell in the real server (`topcoat-ui`), 11 pages | parity test on an ephemeral port; full lib 1002/0/1 | TC-9c flip (CI verdict), TC-9d delete old UI + wasm helpers |
| adoreble_wifi | TCX-ADOREBLE done | `/ui` via RawHtml, axum inside | HEAD/BODY parity on `:9770` | componentize the page |
| CoreBoard_Labs_shop | TCX-COREBOARD done | `/ui` via RawHtml, axum inside | HEAD/BODY parity; `/` 200 | componentize the Rust pages |
| gsv-fruttyfly | TCX-FRUIT done | `/` via RawHtml, axum inside | HEAD/BODY parity; `app.js` 200 | componentize |
| LinFS | TCX-LINFS done | `/` via RawHtml, `/api/fs` inside | unit test + compile | runtime parity needs a mounted image |
| telenetis | TCX-TELENETIS done | `/board` via RawHtml; RemoteAddr -> ConnectInfo bridge | compile + unit test | runtime parity (avoid the live bot), port remaining templates |
| rebook | TCX-REBOOK blocked | - | - | owner WIP commit first |
| rusty-engine | TCX-RUSTY blocked | - | - | upstream embeddable router |

## GSV-UI-4 readiness inventory (2026-12-17)

After batches 0-45 the Topcoat hub (`topcoat-ui`, default off) covers:

| Area | Topcoat equivalent |
|---|---|
| Shell | `/galaxy` serves `ui/index.html` verbatim, `/galaxy2` the card table, `/galaxy-shell` the assembled migrated shell |
| Cards | `/galaxy/card` shard for any card wire; `/galaxy/grid` group shard with the group switch (`all` included) |
| Header chrome | `/galaxy/header` (meta, vision trail, update badge); `/galaxy/chrome` (gpu mode, power menu soft sync/reload) |
| Ticker | `/galaxy/rss-ticker` composed into the dashboard and the shell |
| Ticket actions | claim/done/error/reclaim/reopen/presence/next/walk/walk-scenario/bench/create/from-scenario/hook |
| Other actions | ranks review, update notify/apply, telegram poll, vision sync, terminal run, settings save, product select/open, IDE select, Omni provider test |
| Pages | tickets, products, ops, create, dashboard, preview, doc-preview (seeded from `?node=`), vision-map, sprint-focus, omni, update, chrome, header, shell |
| Navigation | node-search rows link to the doc-preview page instead of client state |

Remaining inline-JS behaviors and why they cannot be a server shard as-is:

| Behavior | Why client-only | Option |
|---|---|---|
| Type scale (`applyUi`, `uiSize`, localStorage) | DOM + localStorage state | server setting or small retained JS |
| Auto-refresh timer (`toggleAuto`) | client timer | drop (shards refresh on events) or meta refresh |
| Card collapse/dock/fullscreen (`collapseCard`, `syncDock`, `placeFullscreen`) | DOM classes | drop or URL/page state |
| Tooltips (`bindTips`) | pointer events | native `title` attribute |
| SSE reconnect (`connectSse`) | EventSource | small retained JS or polling shard |
| Group restore from hash/localStorage | client persistence | group path per URL or small retained JS |
| Offline toggle / transport badge | client-only view state | drop or small retained JS |
| Update badge live toggle | SSE event | badge renders from the health wire on refresh |

**Flip options for GSV-UI-4 (owner decision):**

- **A (recommended) small retained chrome JS:** Topcoat owns all data and actions; a ~2-3 KB
  `ui/chrome.js` keeps type scale, tooltips, SSE and group persistence. Delete the rest of the
  inline JS and the wasm UI surface. Smallest UX risk.
- **B zero JS:** cut the client-only features (auto-refresh, type-scale persistence,
  collapse/dock/fullscreen, SSE, hash restore). Simplest, visible UX loss.
- **C settings-backed:** move type scale and auto-refresh into server settings (new guarded
  procedures), drop the DOM-only ones. More work, keeps the persistent features.

Acceptance for GSV-UI-4 is unchanged: `topcoat-ui` default on, `/` serves the Topcoat shell,
inline JS deleted, wasm UI surface retired (mesh wasm stays for compute), full `cargo test` +
stand smoke + loc-audit ratio, AGENTS/ratio canon updated.

**Owner decision 2026-12-17: flip option A** - keep a small retained chrome JS; Topcoat owns
all data and actions.

**GSV-UI-3 batch 46 result 2026-12-17 (retained chrome JS):** added `ui/assets/chrome.js`
(client-only chrome: text size + localStorage, tooltips, card collapse/dock/fullscreen,
toast/offline badge, SSE link status; every hook guarded) served at `/chrome.js`
(`server::CHROME_JS` + `api_chrome_js`) and loaded by `/galaxy-shell`. Group switching, GPU
mode, power actions, ticket actions and card refresh stay server shards and are not
duplicated; group persistence and the SSE ready-resync return with the flip wiring. No
default/CI change. Evidence: `cargo fmt --all -- --check` OK; `cargo check --features
topcoat-ui` OK; `cargo clippy --features topcoat-ui --all-targets` clean; `cargo test
--features topcoat-ui --test gsv_topcoat_contracts` = 22 passed, 0 failed (new: shell loads
/chrome.js and the route serves it as text/javascript).

**GSV-UI-3 batch 47 result 2026-12-17 (group from query):** `/galaxy-grid` and
`/galaxy-shell` seed the grid group from `?group=` (`group_from_query`; unknown values fall
back to sprint), so the active group persists in the URL without client storage - the
server-side half of the group-persistence item in the option A list. No default/CI change.
Evidence: `cargo fmt --all -- --check` OK; `cargo check --features topcoat-ui` OK; `cargo
clippy --features topcoat-ui --all-targets` clean; `cargo test --features topcoat-ui --test
gsv_topcoat_contracts` = 23 passed, 0 failed (new: grid reads ?group=, unknown falls back).

**GSV-UI-4 result 2026-12-17 (flip, owner option A):** `topcoat-ui` is the default
feature (`default = ["topcoat-ui"]`); the hub root `/` is the assembled Topcoat shell
(`home` = `shell_page`, `?group=` seeded) and the axum `/` monolith route remains only under
`--no-default-features`. The monolith inline JS is deleted from `ui/index.html` (now a
single `<script src="/chrome.js"></script>`); `ui/assets/chrome.js` gained the SW registration
and the UI error beacon (the two client-only pieces the inline script still owned) and is
served at `/chrome.js`. The pilot page moved to `/pilot`. GSV's wasm is compute-only
(mesh kernels; `ui/newyear` is an unwired static toy), so no UI wasm surface is loaded by
the Galaxy UI. Contracts updated to the new homes (`/galaxy` keeps the monolith DOM,
`/chrome.js` owns the retained client glue, Topcoat procedures own the actions).
Full `cargo test` green; loc-audit **99.40%** (chrome.js is the only new non-Rust product
file). Stand smoke **87/87** against the flipped `target/live` hub (2026-12-18); GSV-UI-4
closed on the board.

**GSV-UI-4 runtime repair 2026-12-18:** the flipped shell threw `Failed to compile event
@click` at load - the shell event handlers were `Expr` values passed through the template
form `@click=(expr)`, while the browser runtime only compiles inline runtime expressions
`@click=$(|_e| ...)` (topcoat-view-grammar distinguishes template and runtime values).
Rewrote the shell handlers inline and dropped the now-unused `expr!` bindings. Verified in
the in-app browser: console clean after reload (only the favicon 404 remains), Topcoat
contracts 23/23, full `cargo test` green.
