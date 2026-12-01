# Live lockstep runbook — read-only (C3, 2026-12-01)

**Scope:** how to read "is the live hub current?" without changing anything.
**No auto-apply.** Recopy / restart is an **owner-window** action only.

## 1. Three different signals — do not conflate them

| Signal | Source | Meaning |
|---|---|---|
| `update_available: true` | `gsv_health`, `gsv_update`, `/api/update` | **pending rebuild**: newest `src/` mtime is newer than the live binary mtime. It is NOT a version bump. |
| `version_lag: true` | `gsv_health`, watchdog heartbeat | live server binary version differs from the crate version — real lockstep drift. |
| `debug_newer` / `server_debug_newer` | watchdog heartbeat | a `target/debug` artifact is newer than `target/live`; watchdog may apply on takeover. |
| `github_ahead` | `gsv_update` | remote has newer commits than this checkout — unrelated to local binary freshness. |

**Rule:** `update_available = true` + `version_lag = false` means "source changed, live binary
still runs the old code". Never report a live fact as "current" until after apply+restart.

## 2. Read-only probes (safe in any session)

```bash
# MCP (preferred): gsv_health · gsv_update · gsv_watchdog · gsv_products · gsv_tickets
# HTTP equivalents:
curl -s http://127.0.0.1:9999/api/health
curl -s http://127.0.0.1:9999/api/update
curl -s http://127.0.0.1:9999/api/watchdog
curl -s http://127.0.0.1:9999/mcp   # version + sandbox + tool/resource counts
```

Optional ops snapshots (read-only): `cargo xtask status`, `cargo xtask alive-watch`,
`cargo xtask disk`, `cargo run --bin gsv-http-stand-smoke -- --json`.

## 3. Watchdog apply state (observed 2026-12-01)

The heartbeat can be mid-apply: `lockstep_note: {"applying":true,"ok":true}`,
`last_action: probe-fail`, `consecutive_failures: 1` while a recopy/restart is in flight.
Do **not** interpret a single `probe-fail` as a dead hub; re-probe after the apply settles
and confirm `last_action: probe-ok`, `consecutive_failures: 0`, `alive: true`.

## 4. Rules for live facts

1. A live behavioural fact is valid only if observed **after** the last apply/restart;
   otherwise record it as "observed on pre-apply binary".
2. Board writes from an older live binary can drop `owner_gated` from `tickets.jsonl`
   (the field was added in code later). Re-apply `owner_gated:true` to the affected rows
   **after** the last MCP write and **before** the commit.
3. Never kill `target/live/gsv-server.exe` or start a second `cargo xtask live` before
   `cargo test` / `cargo build`. Only stop `target/debug/gsv-server.exe` if that file is
   the actual listener.
4. Owners apply in their own window: `cargo xtask live` / `POST /api/update/apply`.
   Free lane never applies, never restarts services, never brings up `:8091`.

## 5. Worked example (2026-12-01, illustrative)

```
health:      ok=true, version=0.249.0, version_lag=false, update_available=true
update:      newest_src_mtime=1796144857 > binary_mtime=1796024228, can_apply=true
watchdog:    alive=true, pid=14248, last_action=probe-fail, consecutive_failures=1,
             lockstep_note={"applying":true,"ok":true}
```

Conclusion: source is newer than the live binary (pending rebuild), version is not lagging,
and an owner-window apply was in flight. No live claim should be made from that snapshot.

## 6. Canon

`docs/gsv/GSV_SERVER.md` (apply / update endpoints) · `docs/gsv/GSV_VDT_KIT.md` ·
`docs/gsv/GSV_RULES_CHECK.md` (live check) ·
`docs/superpowers/plans/2026-11-28-steady-state-convergence-bands.md` §3 (C3).
