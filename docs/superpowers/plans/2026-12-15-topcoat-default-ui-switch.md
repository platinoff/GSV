# Topcoat default-UI switch plan (TC-9, 2026-12-15)

**Context:** owner chose full adoption of Topcoat for the poolAI UI (TC-5) after the measured
pilot (TC-2/TC-3, TTFB 4.75 vs 7.91 ms, 698 B vs 200 701 B). TC-7 proved the coexistence shape:
Topcoat outer, the existing axum app mounted inside via `TowerRoute` (+ `StripPrefixLayer`), one
listener. TC-8 migrated 4 read-only pages in the feature-gated pilot bin
(`cargo run -j1 --features topcoat-pilot --bin topcoat-pilot`).

**Goal:** `/ui` served by Topcoat by default in poolAI, axum keeps `/api`, with the old UI as a
feature-gated fallback until the switch is verified.

## Bands

### TC-9a - UI shell in the real server binary (feature `topcoat-ui`, default off)
- Lift the pilot's router shape into the real server entry: Topcoat outer; axum API at `/api`;
  the existing axum UI at `/ui-legacy` (fallback).
- Keep the supervisor/watchdog and every listener rule unchanged (no second public listener).
- Gate: `cargo check -p poolai --lib -j1`; the health endpoint still answers; no `:8091`.

### TC-9b - page batches 2..N
- Batch 2: the remaining read-only pages (`jobs`, `memory`, `discovery`, `rewards`, `ops`,
  `instances`, `topology`, `grid`) as `view!` pages polling the real API.
- Parity contract: every path that exists on `/ui/*` must answer 200 on both the Topcoat page
  and the `/ui-legacy` fallback; payload/TTFB recorded per page in
  `docs/gsv/research/TOPCOAT_UI_RESEARCH_2026-12-15.md`.
- Write pages (workers/libs/raid/vm/memory form/admin) need a design pass first: Topcoat
  `#[procedure]`s must keep poolAI's auth/role semantics (see risks) - do not port them ad hoc.

### TC-9c - flip the default
- `topcoat-ui` on by default; `ui-legacy` becomes the opt-in fallback.
- Update `AGENTS.md` + ratio canon (Rust surface grows, wasm UI surface shrinks) and the FM row.
- Gate: full poolAI `cargo test-ci` verdict on CI (not this box), vision sync, one commit.

### TC-9d - delete the old UI (links TC-6)
- Remove the axum UI handlers and the browser wasm UI helpers from `poolai-ui-core`; record the
  wasm-surface delta (wasm stays for compute).
- The existing UI tests move to the Topcoat pages or are deleted with their page.
- **Path canon (2026-12-23, plan D5):** `/admin/*` (Topcoat) is the canonical admin URL space;
  the legacy `/ui/admin/*` routes are temporary. Before deleting the legacy handlers, add 301
  redirects `/ui/admin/*` -> the matching `/admin/*` path, migrate the Playwright specs and
  bookmarks to `/admin/*`, then delete the legacy routes and their UI tests. The known-red
  Playwright baseline (`docs/gsv/reports/POOLAI_PLAYWRIGHT_KNOWN_RED_2026-12-23.md`) is retired
  at that point - do not carry it over to Topcoat pages.

## Risks the switch must keep honest

1. **Auth/roles.** The current UI writes are role-aware (localStorage role + API tokens).
   Topcoat has its own sessions/cookies; procedures/shard endpoints bypass layout guards
   (documented by Topcoat), so authorization must live inside every procedure.
2. **0.x churn.** `topcoat = "=0.12.1"` stays pinned; upgrades are separate bands with the
   changelog reviewed.
3. **CSRF.** Topcoat form/procedure endpoints need the same CSRF discipline the axum app has.
4. **i18n.** Keep the existing JS `poolaiT` strings; no Fluent migration in this band.
5. **No Tailwind, no npm, no tunnel, no second public listener.**

## Rollback

`topcoat-ui` off (one feature flag) restores the axum UI; `/api` is untouched throughout.

## Results

**TC-9b write-page batch 1 result 2026-12-18 (poolAI `d4243dc19`):** first guarded write
procedure `/api/topcoat/memory/register` in `src/ui/topcoat_ui.rs` behind `require_write`
(Bearer JWT via `network::auth::validate_token` + `has_any_permission`, fail-closed
401/403 via `topcoat::router::error::{unauthorized, forbidden}`), with the memory register
form on `/ui/memory`. Reuses the global `MemoryShardStore` and the validation of
`POST /api/v1/memory/shards` (the axum handler keeps its own coverage until TC-9d). Tests:
no header -> 401, Viewer -> 403, Operator -> stored (`memory_register_guards_write_and_mutates`),
the parity test stays green (2/2 in `ui::topcoat_ui`). Gates: fmt, `cargo check -p poolai --lib
-j1 --features topcoat-ui`, clippy `-D warnings`, `poolai-vision-sync --check` ok (rev 514).
Remaining TC-9b: workers/libs/raid/vm/admin write pages; TC-9c flip needs the CI verdict;
TC-9d deletes the old UI.

**TC-9b write-page batch 2 result 2026-12-18 (poolAI `fe5d49d36`):** second guarded write
procedure `/api/topcoat/rewards/create` (`write:all`, same `RewardsService` engine as
`POST /api/v1/rewards`) and `ApiContext` registration in the Topcoat request context
(`topcoat_router(app, Some(ctx))` in `network/mod.rs`; the plain-axum serve path is unchanged).
Procedure args stay strings and are parsed inside the procedure (`base_amount`,
`metadata_json`, `reward_type`, `level`). Tests: no header -> 401, Operator -> 403
(`write:jobs` is not `write:all`), Admin -> reward created and listed
(`reward_create_requires_admin_and_creates`); the module is 3/3. Gates: fmt,
`cargo check -p poolai --lib -j1` default + feature, clippy `-D warnings`,
`poolai-vision-sync --check` ok (rev 514).

**TC-9b write-page batch 3 result 2026-12-18 (poolAI `24522f361`):** third guarded write
procedure `/api/topcoat/jobs/create` (`write:jobs` or `write:all`, `RequireWriteJobs`
semantics) on one shared create path - `create_job` is split into `create_job_impl` plus a
JSON-string entrypoint for the procedure, so store, validation and scheduler stay
single-sourced; the payload is the same JSON body `POST /api/v1/jobs` takes. Tests: no header
-> 401, Viewer -> 403, Operator -> job stored (`job_create_guards_write_and_stores`); the
module is 4/4. Gates: fmt, `cargo check -p poolai --lib -j1` default + feature, clippy
`-D warnings`, `poolai-vision-sync --check` ok (rev 514).

**TC-9b write-page batch 4 result 2026-12-18 (poolAI `3cb232aa6`, push pending network):**
fourth guarded write procedure `/api/topcoat/users/create` (`admin:all`, the same permission
the axum handler checks) on one shared create path - `user_create` is split into
`create_user_impl` plus a positional entrypoint for the procedure, so manager init and error
mapping stay single-sourced. Tests: no header -> 401, Operator -> 403, Admin -> user created
and stored (`user_create_requires_admin_and_creates`); the module is 5/5. Gates: fmt,
`cargo check -p poolai --lib -j1` default + feature, clippy `-D warnings`,
`poolai-vision-sync --check` ok (rev 514).

**TC-9b write-page batch 5 result 2026-12-18 (poolAI `8d8a5c4e9`):** fifth guarded write
procedure `/api/topcoat/jobs/schedule` (`write:jobs` or `write:all`, `RequireWriteJobs`
semantics) reusing the scheduler tick through one shared entrypoint with the axum handler.
Tests: no header -> 401, Viewer -> 403, Operator -> the tick runs
(`job_schedule_guards_write`); the module is 6/6. Gates: fmt, `cargo check -p poolai --lib
-j1` default + feature, clippy `-D warnings`, `poolai-vision-sync --check` ok (rev 514).

**TC-9b write-page batch 6 result 2026-12-18 (poolAI `afcd154bf`):** sixth guarded write
procedure `/api/topcoat/vm/create` (`write:all` or `write:vm`, the same permissions the axum
handler checks) calling the same `VmService` path. The test attaches a `VmManager` through
the `test-utils` helper (`create_instance` is bookkeeping only, no process spawn) and covers
401 / 403 (operator lacks `write:vm`) / admin stores the instance
(`vm_create_guards_write_and_stores`); the module is 7/7 with `topcoat-ui,test-utils`.
Gates: fmt, `cargo check -p poolai --lib -j1` default + feature, clippy `-D warnings`,
`poolai-vision-sync --check` ok (rev 514).

**TC-9b write-page batch 7 result 2026-12-18 (poolAI `0ebc89b42`):** seventh and eighth
guarded write procedures `/api/topcoat/jobs/lease` and `/api/topcoat/jobs/lease/renew`
(`write:jobs` or `write:all`) reusing the axum handlers' business logic through shared impl
fns (`acquire_lease_impl`, `renew_lease_impl`), so the conflict mapping stays
single-sourced. Tests: 401, Viewer -> 403, Operator -> lease acquired and renewed with the
stored epoch (`job_lease_procedures_guard_and_drive_store`); the module is 8/8 with
`topcoat-ui,test-utils`. Gates: fmt, `cargo check -p poolai --lib -j1` default + feature,
clippy `-D warnings`, `poolai-vision-sync --check` ok (rev 514).

**TC-9b write-page batch 8 result 2026-12-18 (poolAI `fe78a75db`):** ninth guarded write
procedure `/api/topcoat/jobs/patch` (`write:jobs` or `write:all`) reusing the axum handler via
`patch_job_impl`, so the lease CAS, the status transition checks and the migrate prefetch
hook stay single-sourced. Tests: 401, Viewer -> 403, Operator -> Submitted to Scheduled
applied (`job_patch_guards_write_and_updates`); the module is 9/9 with `topcoat-ui,test-utils`.
Gates: fmt, `cargo check -p poolai --lib -j1` default + feature, clippy `-D warnings`,
`poolai-vision-sync --check` ok (rev 514).

**TC-9b write-page batch 9 result 2026-12-18 (poolAI `fba4feeb5`):** tenth guarded write
procedure `/api/topcoat/raid/artifact/create`. The API route is auth-only today, so the
procedure keeps exactly that bar through a new `require_auth` helper (`require_write` now
builds on it) - no invented permission; the missing server-side checks stay with
UIX-8.1/8.2. Same validations and `RaidService::put_artifact` call as the axum handler; the
test attaches a `RaidManager` on a tempdir base path and covers 401 / any authenticated
role (documented gap) / artifact stored (`raid_artifact_create_requires_auth_and_stores`);
the module is 10/10 with `topcoat-ui,test-utils`. Gates: fmt, `cargo check -p poolai --lib
-j1` default + feature, clippy `-D warnings`, `poolai-vision-sync --check` ok (rev 514).

**TC-9b remaining-write inventory 2026-12-18:** a read-only inventory of the legacy UI found
62 browser write calls across the `/ui` pages. 17 lack a server-side permission guard today:
4 are fully unauthenticated (`POST /api/v1/memory/shards`, `PUT /api/v1/grid/network-profiles/{id}`,
`POST /api/v1/raid/distributed/artifacts/sync`, `POST /api/enterprise/tenants/{id}/quota`), 10
accept any authenticated role (workers POST/DELETE, libraries install, instance POST/DELETE,
raid artifacts POST/DELETE, tenants create/delete) and 3 are session endpoints unguarded by
design (login, refresh x2). The 10 Topcoat procedures above cover the locally testable
writes; the remaining pages need manager-backed integration tests (pool, library with real
archives, instance, enterprise) and the unguarded API rows feed UIX-8.1/8.2.

**TC-9b write-page batch 10 result 2026-12-18 (poolAI `a7849a8bb`):** eleventh guarded write
procedure `/api/topcoat/instances/create` keeping the auth-only bar of the API route
(`require_auth`, no invented permission) and calling the same `InstanceService` path; the
test attaches an `InstanceManager` and covers 401 / any authenticated role (documented gap) /
instance stored (`instance_create_requires_auth_and_stores`); the module is 11/11 with
`topcoat-ui,test-utils`. Gates: fmt, `cargo check -p poolai --lib -j1` default + feature,
clippy `-D warnings`, `poolai-vision-sync --check` ok (rev 514).

**TC-9b write-page batch 11 result 2026-12-18 (poolAI `aa7e16ded`):** twelfth guarded write
procedure `/api/topcoat/vm/delete` (`delete:all` or `write:vm`, the same permissions the axum
handler checks) calling the same `VmService` path; the test creates the instance on the
attached manager and covers 401 / 403 (operator) / admin removes it
(`vm_delete_guards_write_and_removes`); the module is 12/12 with `topcoat-ui,test-utils`.
Gates: fmt, `cargo check -p poolai --lib -j1` default + feature, clippy `-D warnings`,
`poolai-vision-sync --check` ok (rev 514).

**TC-9b write-page batch 12 result 2026-12-18 (poolAI `3d2db51b5`):** thirteenth guarded write
procedure `/api/topcoat/vm/action` (start, stop, restart; `write:all` or `write:vm`) reusing
the same `VmService` calls as the axum handlers; the test creates the instance on the attached
manager and covers 401 / 403 (operator) / admin starts it, status Running
(`vm_action_guards_write_and_starts`); the module is 13/13 with `topcoat-ui,test-utils`.
Gates: fmt, `cargo check -p poolai --lib -j1` default + feature, clippy `-D warnings`,
`poolai-vision-sync --check` ok (rev 514).
**TC-9d wasm slice result 2026-12-22 (SubQ Windows, poolAI `69747b1a0`):** owner decision after the TC-9c flip - remove the browser wasm UI now, keep the legacy axum HTML UI until Topcoat covers its pages (Topcoat today = 11 read-only pages + 13 write procedures). Removed `crates/poolai-ui-wasm` (1107-line lib), `src/ui/wasm_static.rs`, `bin/build-ui-wasm.sh`, the wasm32 target config and 5 browser-only `poolai-ui-core` modules (admin_dom, api_error, grid_verification, lease, updates_compat; 426 lines; `prometheus` stays for `stand_smoke_metrics`). Legacy admin pages keep working through plain-JS fallbacks (`src/ui/admin_ui_helpers.js`, no .wasm served); wasm-only renderer strips simply no longer render. Vision canon rev 517, FM footer updated. Gate: `cargo gate` PASS 161.8s (fmt / ratio 95.83% / deny both graphs / clippy / lib 644 passed 0 failed 1 ignored), `clippy --features enterprise -D warnings` clean, `galaxy_horizon_bands_02` 93/93 with `--test-threads=1`; full `cargo test-ci` verdict stays on GitHub Actions. Ticket TC-6 done.

## TC-9d unblock order (2026-12-22 late, SubQ Windows)

TC-9d waits until Topcoat serves every page the legacy axum UI still owns. Topcoat
today: 11 read-only pages + 13 write procedures; legacy still owns **home, login,
workers, libs, vm, raid, help, admin**. One page per band, least risk first:

1. `workers` - list page + POST/DELETE procedures.
2. `libs` - list + install; the test needs a real archive fixture.
3. `vm` - instance list + create/delete; `VmManager` attached through `test-utils`.
4. `raid` - artifacts list/create/delete.
5. `admin` - users/tenants/quotas (`admin:all` where the axum handler checks it).
6. `help` - static page, trivial.
7. `home` + `login` - the session pair LAST (cookies/JWT); port only after the write pages.

Honesty rule for every procedure: it keeps **exactly the axum route's current bar**
- some legacy routes are auth-only or unauthenticated today; do not invent
permissions, and leave the missing server-side checks to UIX-8.1/8.2 (they are
listed in the remaining-write inventory above).

Per-band gate (same as the batches above): page `view!` + guarded `#[procedure]`
per write (auth/role semantics inside the procedure, never layout-only), tests
(401 / 403 / ok), `cargo check -p poolai --lib -j1` default + feature, clippy
`-D warnings`, `poolai-vision-sync --check`, one poolAI commit, a ticket on the
GSV board. After the last page: TC-9d deletes the legacy handlers + their tests,
the wasm delta is recorded, and the TC-9 ticket closes.
