# gsv_mcp_openbot — GSV as an MCP server

**Status:** Implemented (band **236**, Cursor 3.20.21 kit lockstep · tool/resource counts follow `GET /mcp` (`tool_count`/`resource_count`; do not restate by hand) · band **226**, `gsv_telenetis_health` keep-live peer · `gsv_keep_live` hint + `keep_live_summary` on `GET /mcp` + `gsv_drain` names bands 223-227 · band **223**, `gsv_keep_live` · band **196**, federated `kind:reclaim` · band **195**, federated `kind:done` · band **194**, federated `kind:claim` · band **193**, federated `kind:presence` · band **192**, ranks + no CMD flash · band **189**, Settings Galaxy polish · band **187**, live Godfather member_count · band **186**, solo/squad/jail · band **185**, Cursor catalog restart lockstep · band **184**, MCP session catalog lockstep · band **183**, squad next-action + MCP `tools/list_changed` · band **182**, MCP-readable Godfather envelopes · band **181**, Galaxy glue + S0 disk on health · band **180**, watchdog process lockstep · band **179**, Godfather inbound poller · band **178**, scenario benchmark · band **177**, roadmap/plan hook-up · band **176**, visible MCP session walk · band **175**, MDS scenario band + solo walk · band **174**, solo Telegram tickets · band **173**, vision queue close-lockstep · band **172**, live crate lockstep · band **171**, ticket lease + stale reclaim · band **170**, ticket scenarios + solo/squad · band **169**, Telegram bus · band **168**, ticket board + MCP claim · band **167**, Godfather Telegram bind · band **166**, settings + Godfather secret store · band **165**, watchdog live copy + lockstep observability · band **164**, Cursor 3.16.29 kit lockstep · band **163**, vision queue lockstep + bump auto-advance · band **162**, live crate/version lockstep · band **161**, vision lockstep + disk MiB / `--clean` keep-live · band **160**, GSV sandbox MCP · no User leak · band **159**, Cursor HTTP MCP + session SSE hold · band **158**, live stdio + sync check · band **157**, OmniRouter catalog + quota timers · band **156**, streaming usage · band **155**, session token usage · band **154**, watchdog ops card · band **153**, rust-first xtask · band **152**, `PH-S2159…S2168` ✅ · band **151**, `PH-S2149…S2158` ✅ · band 142 `PH-S2059…S2068` ✅ · band 141 `PH-S2049…S2058` ✅ · band 140 `PH-S2039…S2048` ✅ · band 139 `PH-S2029…S2038` ✅ · band 138 `PH-S2019…S2028` ✅ · band 137 `PH-S2009…S2018` ✅ · band 136 `PH-S1999…S2008` ✅ · band 135 `PH-S1989…S1998` ✅) · **Date:** 2026-08-20
**Deciders:** owner

GSV exposes one MCP server named **`gsv_mcp_openbot`**. OpenCode, Cursor, Grok CLI, and Grok Bot consume the **same** tools. Those products stay **clients** — they are not embedded inside `gsv-server`.

## Landed (band 135–141)

| Piece | Where |
|-------|--------|
| Stdio JSON-RPC (NDJSON) | `src/bin/gsv_mcp.rs` + `src/mcp.rs` · **`target/live/gsv-mcp.exe`** (`cargo xtask live` copies it; do **not** `cargo run --bin gsv-mcp`) |
| Discovery JSON | `GET /mcp` includes `version` + `crate_version` + `version_lag` + `http_url` + **band 185** `catalog_stale` / `catalog_hint` + **band 184** `catalog_notify` / `listed_tool_count` / `session_listed` + **band 226** `keep_live_summary` (always-on kit, 15s cache from `keep_live_cache`). Sessionless `Accept: text/event-stream` still finite-flush. **GET with `Mcp-Session-Id` + SSE holds** the Streamable HTTP stream (Cursor) and queues `notifications/tools/list_changed`. JSON `POST /mcp` **keeps** the notification queue. `POST /mcp` JSON-RPC; **skips browser CSRF**; `initialize` issues `Mcp-Session-Id` and queues `list_changed`; `DELETE /mcp` ends the session; loopback unless `--allow-lan` |
| Auto-register | `.mcp.json` · `opencode.json` `mcp.servers.gsv_mcp_openbot` (native V2 shape) · `.grok/config.toml` spawn **stdio** `target/live/gsv-mcp.exe`. **Cursor** `.cursor/mcp.json` uses **HTTP** `url: http://127.0.0.1:9999/mcp` (same live `gsv-server`, no second AppState) |
| Galaxy card | `GET /api/ui/card/mcp` (`render_mcp`, ops group, `CARD_NAMES` 32) |
| Tools (62; live `tool_count`/`listed_tool_count`; do not restate by hand) | health / tracker / ratio / **ranks** (merit ladder; award on ticket done, demote on error) / sli / toolchain / vision (summary) / vision_{manifest,feed,queue,map,board,progress,speeds,rust,sprint_map,doc_preview,node_search,sync,extensions} / omni_chat (dry-run default) / **omni_route** / ide_sessions / terminal (HTTP allowlist) / hooks_{tests,bench} / update / preview (repo-relative, same confine as HTTP) / products / products_scan / products_select / watchdog / **grid** (ALLBGP poolAI fleet mirror) / sw / fingerprints / xtask / disk / usage / **settings** (redacted read) / **keep_live** (aggregation-only kit supervision; band **226**: hint + latency/uptime per peer, wires `keep_live_summary` into `GET /mcp`) / **telenetis_health** (Telenetis :9800 keep-live peer, band **226**) / **telegram** (Godfather bind status) / **telegram_bus_send** / **telegram_bus_poll** (requires `telegram-relay`; dry-run queue; no webhook) / **telegram_ticket** (`/ticket` ingest; solo MCP auto-claim; requires `telegram-relay` + `ticket-claim`) / **telegram_poll** (one inbound `getUpdates` pass; `gsv-server` loop) / **telegram_decode** (parse Godfather envelope) / **tickets** (list + mode/online/scenarios/next/env jail) / **tickets_claim** `{id}` / **tickets_create** / **tickets_done** / **tickets_error** / **tickets_presence** / **tickets_reclaim** / **tickets_reopen** / **tickets_walk** (solo claim/done + Telegram `kind:sync`; scenario `memory-disk-speed`) / **tickets_hook** (`run mcp bot hook up scenario`) / **tickets_bench** (`abrakadabra-session` Instant timings) / **tickets_next** (A2A-style inbox: hint → tool) / **mds** (light memory/disk/speed report) |
| Resources (16) | `gsv://vision/{manifest,feed,extensions}` · `gsv://docs/{mcp-openbot,handoff,next,fingerprints,post-always-on,rust-dev,omni-catalog,settings-telegram,solo-squad-jail,ranks,rules-check,vdc,agi-path}` — allowlist + `preview::resolve`; unknown / `file://` / `..` → JSON-RPC `-32602` |
| Subscribe | `resources/subscribe` + `resources/unsubscribe` (same allowlist); `initialize` `resources.subscribe: true` |
| Prompts (3) | `gsv_status` · `gsv_vision_brief` · `gsv_drain` |
| Logging | `logging/setLevel` (RFC 5424 levels; process-local on `AppState`; invalid → `-32602`) + `notifications/message` (stdio NDJSON + HTTP SSE, filtered by level) |
| Completions | `completion/complete` for `ref/resource` (`gsv://` URIs) and `ref/prompt` (prompt names); `..` / `file:` rejected |
| Resource updated | `gsv_vision_sync` → `notifications/resources/updated` for **every subscribed** `gsv://` URI (vision + docs) |
| Streamable HTTP | Sessionless GET/POST `Accept: text/event-stream` → finite SSE (`event: message`). **GET with session** holds SSE + keepalive and queues `tools/list_changed`. **Cursor mixed Accept** (`application/json, text/event-stream`) on POST is JSON (queue kept for GET hold). Finite `/mcp` JSON is real HTTP/1 chunked framing via `gsv::server::serve` (`x-gsv-framing: chunked-v1`). A local filter rewrites `Content-Length` on request-target `/mcp` into `Transfer-Encoding: chunked` and leaves the body unframed (`{` instead of a chunk size); curl then exits 56 and Cursor discovery logs `terminated` / 0 tools. Do not prefix the connection (`GSVCONN`) — that is not HTTP. Discovery JSON adds `sse` / `streamable` / `stdio_live` / `http_url` / `version` / `http_csrf: false` / `catalog_notify` / `listed_tool_count` / `catalog_stale` / `catalog_hint` |
| Live stdio | `cargo xtask live` copies `gsv-mcp` next to `gsv-server`; client JSON points at `target/live/gsv-mcp.exe` |
| Sync check | MCP `gsv_xtask` `{task:sync}` is `--check` only (drift); remirror stays `gsv_vision_sync` |
| HTTP sessions | `initialize` on POST `/mcp` issues `Mcp-Session-Id` (process-local, cap 32); unknown id → 404 `{ok:false}`; `DELETE /mcp` ends it; GET JSON discovery stays sessionless |
| Faster cold start | `target/debug/gsv-mcp.exe` after `cargo build --bin gsv-mcp` |

Grok Bot tunnel of `/mcp` to the public internet remains an **owner opt-in**. Do not port-forward in v1.

**Qwen4-35B-A3B band (`QWEN4-*`):** MCP sandbox stays GSV; no `:8091`; no push via MCP; no secrets. `QWEN4-DOCS-GSV-02` updates docs + `PH-S3139` + sync rev **516** + `62==62`; replace **MiniCPM-V-4.7-35B-A3B** 35B target with **Qwen4-35B-A3B** (`qwen4_moe`/`qwen4exp`); keep **MiniCPM-V-4.7-1B `qwen35`**; numerics-only; no G13; owner-gated not claimed. `QWEN4-VERSUS-*` uses `weight_store`/`moe_pack`/`moe_forward`/`wgpu` on GSV + `L:/gsv_mirror`; no local Qwen4 proof. See `docs/superpowers/plans/2026-12-04-qwen4-35b-a3b-rusty-engine-llama-rs-versus-q4k.md`.

## Research (what actually exists)

| Client | What it is | How it talks MCP | Fit for GSV |
|--------|------------|------------------|-------------|
| **OpenCode** | Local coding agent already in this repo (`opencode.json`, `.opencode/`) | `opencode.json` → `mcp.servers.<name>` (native V2 shape) `type: local` (stdio command) or `type: remote` (URL) | **Client.** Already used for VDT. Wire `gsv_mcp_openbot` as a local stdio server. |
| **Cursor** | IDE agent (this window) | `.cursor/mcp.json` `url` → live `http://127.0.0.1:9999/mcp` | **Client.** HTTP to always-on Galaxy. Stdio is the OpenCode/Grok path. |
| **Grok CLI** | xAI Grok in the terminal | `grok mcp add`; `~/.grok/config.toml`; project `.grok/config.toml`; also **loads** `.cursor/mcp.json` and project `.mcp.json` | **Client.** Ship `.mcp.json` in this repo so `grok inspect` sees `gsv_mcp_openbot`. |
| **Grok Bot** (SpaceXAI, 2026-08-11, beta) | Cloud teammate with **its own computer**; Cursor Ultra / SuperGrok Heavy | Follows **Cursor MCP policy**. Plugins + MCP. Cloud bot cannot reach `127.0.0.1` unless you tunnel. Can also run commands on the **member’s local computer** after consent. | **Client, not a library.** Do not try to “install Grok Bot into GSV”. Give it the same MCP server. Local stdio via the member’s machine is the safe default; public HTTP is a later opt-in. |

Sources: [OpenCode MCP](https://dev.opencode.ai/docs/mcp-servers/), [Grok MCP servers](https://docs.x.ai/build/features/mcp-servers), [Grok Bot intro](https://x.ai/news/introducing-grok-bot), [Grok Bot teams MCP policy](https://docs.x.ai/grok-bot/teams-and-enterprises).

## Decision — best fit

**A. GSV owns the MCP server (accepted).**

New Rust bin `gsv-mcp` (stdio) + optional Streamable HTTP route on `gsv-server` (`/mcp`), both wrapping **existing** boxes. Server id: `gsv_mcp_openbot`.

Why this wins:

1. GSV is already the local ops/vision process (`127.0.0.1:9999`, OmniRouter, Tracker, SLI, terminal allowlists).
2. One tool surface → four clients. No second daemon.
3. Matches localhost security (band 133–134): default **stdio on loopback**, not a public bot runtime.
4. OpenCode stays a client (IDE box already reads its sessions). Grok Bot stays a cloud client.

**B. Embed Grok Bot inside GSV (rejected).** Cloud product, own computer, not an SDK we vendor.

**C. Embed OpenCode as a child of `gsv-server` (rejected).** Duplicates the IDE box; OpenCode is the agent host, GSV is the tool host.

**D. Only HTTP `/mcp` on port 9999 (rejected as the only transport).** Fine as an extra for tunneled Grok Bot; stdio is the automatic local path.

## Automatic wiring (what “openbot” means)

When band 135 lands, `gsv_mcp_openbot` should appear **without** the owner pasting JSON by hand:

| File | Client |
|------|--------|
| `.mcp.json` (repo root) | Grok CLI + anything that reads project MCP (stdio live copy) |
| `.cursor/mcp.json` | Cursor folder **GSV** — HTTP `http://127.0.0.1:9999/mcp`. **Do not** copy into `%USERPROFILE%/.cursor/mcp.json` (User scope leaks into PoolAI windows). |
| `opencode.json` → `mcp.servers.gsv_mcp_openbot` | OpenCode local stdio (native V2 shape; user-scope template: `templates/opencode.global.jsonc`) |
| `.grok/config.toml` | Grok CLI project overlay (`[mcp_servers.gsv_mcp_openbot]`) stdio |

Cursor (band **160**: folder GSV only, never User MCP):

```json
{
  "mcpServers": {
    "gsv_mcp_openbot": {
      "type": "http",
      "url": "http://127.0.0.1:9999/mcp"
    }
  }
}
```

Stdio clients (OpenCode / Grok — live copy, `cargo xtask live` must have run once):

```json
{
  "mcpServers": {
    "gsv_mcp_openbot": {
      "command": "S:/rust/GSV/target/live/gsv-mcp.exe",
      "args": ["--repo-root", "S:/rust/GSV"],
      "cwd": "S:/rust/GSV"
    }
  }
}
```

OpenCode equivalent (native V2 shape — servers nest under `mcp.servers`,
not directly under `mcp`):

```json
{
  "mcp": {
    "servers": {
      "gsv_mcp_openbot": {
        "type": "local",
        "command": ["S:/rust/GSV/target/live/gsv-mcp.exe", "--repo-root", "S:/rust/GSV"],
        "cwd": "S:/rust/GSV"
      }
    }
  }
}
```

Unknown `gsv-mcp` CLI arguments are a hard error (usage on stderr, exit 2),
never a silent fall-back to the default repo root.

Do **not** `cargo run --bin gsv-mcp` from the client: it is slow, takes the cargo file lock, and is a second `AppState` that dies on every drain `cargo test`.

## Tools (wrap boxes — do not invent a second product)

| Tool | Existing GSV surface |
|------|----------------------|
| `gsv_health` | `GET /api/health` |
| `gsv_tracker` | Tracker box |
| `gsv_sli` | SLI catalog |
| `gsv_toolchain` | Toolchain inventory |
| `gsv_ratio` | Ratio / `gsv-loc-audit` |
| `gsv_ranks` | Merit ranks (IT + army mix), earned only: +1 on ticket done / −1 on ticket error (both to the claimer); `review` + `tests_ok: false` demotes the fingerprint owner behind `git_head` once. Direct award/demote removed. Redacted Telegram tails; store `data/gsv_ranks.json` (gitignored) |
| `gsv_vision_*` | summary / manifest / feed / sprint-queue / map / board / progress / speeds / rust-diagnostics / sprint-map / doc-preview / node-search / sync / extensions |
| `gsv_preview` | Box preview (`file` repo-relative; same confine as `GET /api/preview`) |
| `gsv_hooks_*` | tests + bench hooks (read `target/`, no rebuild) |
| `gsv_update` | Update box (binary vs source mtime) |
| `gsv_omni_chat` | OmniRouter `POST /api/omni/v1/chat/completions` (empty model auto-picks; live completions increment `/api/usage`) |
| `gsv_omni_route` | OmniRouter `GET /api/omni/route` — skip cooling free hosts until `reset_secs` |
| `gsv_usage` | Session token totals (`GET /api/usage`) — OmniRouter + MCP session + OmniRoute pull |
| `gsv_settings` | Godfather settings (redacted `token_set`; never `bot_token`; no MCP write) |
| `gsv_telegram` | Godfather bind status (redacted; never `bot_token`) |
| `gsv_telegram_bus_send` | Bus envelope send (`from`,`to?`,`ticket_id?`,`body`; `kind` = bus/sync/presence/claim/done/reclaim — claim/done/reclaim need `ticket_id`; requires `telegram-relay`; cap 2 KiB; never `bot_token`). Identity: `from` must be your presence identity (`solo`/`squad`/local jail/online name) or a numeric Telegram id, else an exact `allowed_user_ids` match — unknown names are rejected |
| `gsv_telegram_bus_poll` | Bus envelope poll (`limit?`; dry-run in-memory queue; no webhook) |
| `gsv_telegram_ticket` | Ingest `/ticket` or `{kind:ticket}` as a board row; solo MCP auto-claims |
| `gsv_telegram_poll` | One inbound `getUpdates` pass (`/ticket` / hook / bus JSON incl. presence/claim/done/reclaim, dual session+envelope) |
| `gsv_telegram_decode` | Parse a Godfather body into `hint` / `next` / `data` (compact JSON, `GSV1 `, or line+JSON). Never `bot_token` |
| `gsv_tickets` | Ticket board list (`docs/gsv/tickets.jsonl`) plus `mode` / `online` / `scenarios` / `events` |
| `gsv_tickets_claim` | Claim ticket `{id}` (requires `ticket-claim`; unknown id is a tool error) |
| `gsv_tickets_create` | Create `{title,body?,product?}` or `{scenario_id}` (a scenario with `tickets[]` places a band; single-ticket scenarios still auto-assign) |
| `gsv_tickets_done` | `in_progress` → `done` + event `kind:done` |
| `gsv_tickets_error` | `in_progress` → `blocked` + event `kind:error` |
| `gsv_tickets_presence` | Heartbeat this MCP as online (TTL 120s); renews your leases. Flow: presence → claim → done/error, heartbeat at least every 5 min or leases auto-reclaim to open. New workers refused when online ≥ squad_cap |
| `gsv_tickets_reclaim` | Stale/explicit `in_progress` → `open` + `kind:reclaimed` |
| `gsv_tickets_reopen` | `blocked` → `open` (unblock) + `kind=reopened`, claim cleared, no rank change |
| `gsv_tickets_walk` | Walk open tickets (optional `scenario_id` creates the band); Godfather dual line+JSON envelopes (`hint`/`next`); live sendMessage 1/s |
| `gsv_tickets_hook` | Parse `run mcp bot hook up scenario <id|band N|plan stem> [walk]` and place ≤10 tickets from catalog / roadmap / plan |
| `gsv_tickets_bench` | Read or run Instant `abrakadabra-session` create+walk; persist `docs/gsv/scenario_bench.json` |
| `gsv_tickets_next` | Standardized inbox: `hint` → next MCP tool (`gsv_tickets_claim` / `done` / `walk` / `bench`) |
| `gsv_mds` | Light memory / disk / speed report (`gsv-mds`) |
| `gsv_xtask` | Read-only `catalog` / `products` / `disk` / `sync` (`--check` drift) / `rules` (drift report; doc `GSV_RULES_CHECK.md`) / `fm-xlink` (FM↔tickets advisory cross-links; doc `GSV_ECOSYSTEM_SYMBIOSIS.md`). Remirror is `gsv_vision_sync`. |
| `gsv_ide_sessions` | IDE box (OpenCode + Cursor sessions, read) |
| `gsv_terminal` | SLI terminal **same allowlist** as HTTP (no extra shell) |

### Resources (`resources/list` · `resources/read`)

Allowlisted `gsv://` URIs only. Read uses `preview::resolve` (no traversal, no absolute, no `file://`).

| URI | File |
|-----|------|
| `gsv://vision/manifest` | `docs/vision/manifest.json` |
| `gsv://vision/feed` | `docs/vision/feed.json` |
| `gsv://vision/extensions` | `docs/vision/extensions.json` |
| `gsv://docs/mcp-openbot` | `docs/gsv/GSV_MCP_OPENBOT.md` |
| `gsv://docs/handoff` | `docs/HANDOFF_NEW_SESSION.md` |
| `gsv://docs/next` | `docs/NEXT_SESSION_PROMPT.md` |
| `gsv://docs/fingerprints` | `docs/gsv/fingerprints.jsonl` |
| `gsv://docs/post-always-on` | `docs/gsv/GSV_POST_ALWAYS_ON.md` |
| `gsv://docs/rust-dev` | `docs/gsv/GSV_RUST_DEV.md` |
| `gsv://docs/omni-catalog` | `docs/gsv/GSV_OMNI_CATALOG.md` |
| `gsv://docs/settings-telegram` | `docs/gsv/GSV_SETTINGS_TELEGRAM.md` |
| `gsv://docs/ranks` | `docs/gsv/GSV_RANKS.md` |
| `gsv://docs/solo-squad-jail` | `docs/gsv/GSV_SOLO_SQUAD_JAIL.md` |

### Prompts (`prompts/list` · `prompts/get`)

| Name | Use |
|------|-----|
| `gsv_status` | Health + ratio + vision revision |
| `gsv_vision_brief` | Sprint map + extensions + drift |
| `gsv_drain` | Next PH-S* band (no mid-drain push) |

### Logging (`logging/setLevel`)

RFC 5424 levels: `debug` · `info` · `notice` · `warning` · `error` · `critical` · `alert` · `emergency`.
Default is `info` (process-local on `AppState`). Unknown level → JSON-RPC `-32602`.
`GET /mcp` reports the current `log_level`.

### Completions (`completion/complete`)

| `ref.type` | Completes |
|------------|-----------|
| `ref/resource` | Allowlisted `gsv://` URIs whose prefix matches `argument.value` |
| `ref/prompt` | Prompt names whose prefix matches `argument.value` |

Traversal (`..`), `file:`, and `\\` prefixes → `-32602` (same confine as `resources/read`). Unknown `ref.type` → `-32602`. At most 100 values; `hasMore` is always false for this allowlist.

### Subscribe (`resources/subscribe` · `resources/unsubscribe`)

Same allowlist as `resources/read`. `initialize` advertises `resources.subscribe: true`.
Unknown / `file://` / `..` → `-32602`. Subscriptions are process-local on `AppState`.
`GET /mcp` reports `subscribe`, `subscription_count`, and `subscriptions`.

After `gsv_vision_sync`, the server queues `notifications/resources/updated` for each
subscribed `gsv://` URI (vision snapshots **and** docs such as handoff/next). Subscribe/unsubscribe also queue
`notifications/message` at `info` (skipped when `logging/setLevel` is above that).

Stdio (`gsv-mcp`) writes pending notifications as extra NDJSON lines **before** the
JSON-RPC response. HTTP `POST /mcp` with `Accept: text/event-stream` returns the
same queue as SSE `event: message` frames (notifications, then the RPC result).
`GET /mcp` with that Accept flushes pending notifications as a finite SSE body.
Without `text/event-stream`, POST stays JSON-RPC (queue drained) and GET stays
discovery JSON (`sse` / `streamable` / `sessions` / `session_count` true) for the Galaxy
card and stand-smoke. HTTP `initialize` sets `Mcp-Session-Id`; later POST/GET/DELETE
with an unknown id return 404 `{ok:false,error}`. Missing header stays allowed so
Galaxy discovery and stand-smoke keep working. Stdio does not issue HTTP sessions.

No secrets in tool output (`omni.toml` keys stay redacted). POST body cap and CSRF do not apply to stdio; HTTP `/mcp` stays loopback unless `--allow-lan`.

## MCP 2026-07-28 alignment note (docs-only, 2026-12-12)

The **2026-07-28** revision (previous: 2025-11-25) reshapes MCP around a stateless core. This server declares `PROTOCOL_VERSION = "2025-03-26"` (`src/mcp.rs`) and speaks the classic handshake, so nothing breaks today; the point of this note is that the next MCP band must not build on features the revision removed. Source of record: [modelcontextprotocol.io specification](https://modelcontextprotocol.io/specification/2026-07-28) + changelog (SEPs 2567, 2575, 2322, 2663, 2549, 2243, 2577).

What changes upstream:

- **Stateless core.** `initialize` / `notifications/initialized` handshake removed; every request carries the protocol version and client capabilities in `_meta` (`io.modelcontextprotocol/protocolVersion`, `io.modelcontextprotocol/clientCapabilities`, `clientInfo`), servers identify themselves in result `_meta` (`serverInfo`), and a version mismatch returns `UnsupportedProtocolVersionError`.
- **`server/discover`** is now a MUST RPC (supported versions, capabilities, identity).
- **Streamable HTTP:** `Mcp-Session-Id` removed; the `GET` endpoint and `resources/subscribe` / `resources/unsubscribe` are replaced by **`subscriptions/listen`** (one long-lived POST-response stream, opt-in notification types, tagged with `subscriptionId`).
- **Removed:** `ping`, `logging/setLevel`, `notifications/roots/list_changed`. Log level is per request via `_meta` `io.modelcontextprotocol/logLevel`; servers MUST NOT emit `notifications/message` for requests that did not include it.
- **Multi Round-Trip Requests (MRTR)** replace server-initiated requests; every result carries `resultType` (`complete` | `input_required`).
- **Minor but wiring-relevant:** required `Mcp-Method` / `Mcp-Name` POST headers (+ `x-mcp-header`), `ttlMs` / `cacheScope` on list/read results, no SSE `Last-Event-ID` redelivery, and the error-code split `-32020` HeaderMismatch / `-32021` MissingRequiredClientCapability / `-32022` UnsupportedProtocolVersion.
- **Deprecated (12-month window):** Roots, Sampling, Logging; also the HTTP+SSE transport.

Our surface against that:

| Ours | 2026-07-28 | Next MCP band action |
|---|---|---|
| `PROTOCOL_VERSION 2025-03-26` + `initialize` handshake | removed for the new revision | add a stateless path; keep legacy negotiation for current Cursor / OpenCode / Grok |
| `Mcp-Session-Id`, session `GET` SSE hold, `DELETE /mcp` | removed | legacy-only; new path stateless; subscriptions via `subscriptions/listen` |
| `logging/setLevel` + `notifications/message` | Logging deprecated, method removed | read per-request `_meta.logLevel`; keep the legacy method during the deprecation window |
| `resources/subscribe` / `unsubscribe` | replaced | mount `subscriptions/listen` beside the legacy methods |
| `ping` | removed | drop in the new path |
| custom JSON-RPC, no SDK | `resultType` + `_meta` tightened | add `resultType: "complete"` + `serverInfo` `_meta` on the new path |

This note lives in `gsv://docs/mcp-openbot`; no new `gsv://` URI was added, so the tool/resource surface is unchanged (`62==62`).

**ES-2 audit (2026-12-13, code check):** `mcp_log_level` is read only by the
`notifications/message` emitter (`src/mcp.rs` `push_log` filter) and by the `GET /mcp`
discovery field + Galaxy UI card. No optional feature, tool or subscription is gated on
`logging/setLevel`, so nothing had to be un-routed; the legacy method stays until the
deprecation window ends and the new path reads `_meta.logLevel` per request.

## Security

- Default bind remains `127.0.0.1`. `/mcp` must not widen LAN without `--allow-lan`.
- Sandbox is the GSV crate (`S:/rust/GSV`): preview + `gsv://` confine; terminal = HTTP SLI allowlist (no `git push` / extra shell).
- VDT products (`poolai`, `omniroute`, …) only via `gsv_products_*` discovered ids. No MCP `products/open`, `update/apply`, or tunnel.
- Cursor MCP is **folder GSV** (`.cursor/mcp.json`). User-scope `%USERPROFILE%/.cursor/mcp.json` leaks the bot into PoolAI windows — do not install it there.
- **Kit-Eco 7:** when the server grows/renames tools, agent refresh does **not** re-list them — the Cursor window must be restarted until `GET /mcp` reports `listed_tool_count == tool_count`. Drain close checks `gsv_health` + `/mcp`: `version_lag` → recopy (`cargo xtask live` / `/api/update/apply`) in the **owner window** only, never mid-drain.
- Terminal tool = existing cargo/git allowlists (band 133).
- POST `/mcp` skips the browser Origin / `Sec-Fetch-Site` CSRF gate (bots are not the Galaxy UI). Body cap still applies. Other POSTs stay gated.
- Grok Bot cloud: `cargo xtask tunnel` is the **owner-opt-in** public hop (`cloudflared tunnel --url http://127.0.0.1:9999`). Not on by default. `/mcp` on that URL is world-reachable until you Ctrl+C. Do not add an MCP tool that starts the tunnel.
- MCP auth tokens never land in `data/` git.

## Solo/squad messaging + identity rules (teach)

How workers talk, and what the bot enforces:

1. **Heartbeat first.** `gsv_tickets_presence` puts you online (TTL 120 s) and renews your leases. Claim and act only as the identity you beat with — never somebody else's `from`.
2. **Leases, not locks.** Claimed rows carry 5-min leases; stop beating and the row auto-reclaims to open (+ federated `kind:reclaim`). One worker per ticket; reclaim stale rows instead of waiting.
3. **Bus identity is checked.** `gsv_telegram_bus_send` accepts `solo` / `squad` / the local jail id / an online presence name / a numeric Telegram id — or an exact `godfather.allowed_user_ids` match. Unknown sender names are rejected (spoofing). Guests are muted on live send.
4. **Ranks are earned.** +1 lands on `done`, −1 on `error`, always to the claimer. No direct grants (removed). `review` + `tests_ok: false` demotes whoever owns the `git_head` fingerprint — report truthfully, it lands on a real identity, not on the reporter's pick.
5. **Redact always.** `bot_token` never appears in tool I/O; Telegram ids show as tails; `gsv_settings` is read-only (tokens via owner `POST /api/settings`).

## Non-goals (band 135)

- Running Grok Bot’s cloud computer inside this repo.
- Auto-generating a second Galaxy UI for OpenCode.
- Python MCP adapters.

## Horizon (band 160+)

Band **188** README SMIL presentations + docs tidy (root README install / what-to-do). Band **187** live Godfather member_count (`getChatMemberCount` fills `tickets.member_count` / derived `squad_cap`; dry-run stub n=3 does not persist). Band **186 ✅** solo/squad/jail (`jail.id` · `squad_cap` = channel members · join `env` · `gsv://docs/solo-squad-jail`) — [`GSV_SOLO_SQUAD_JAIL.md`](./GSV_SOLO_SQUAD_JAIL.md). Band **166–171 ✅** settings · Godfather bind · tickets · Telegram bus · ticket scenarios/solo-squad · ticket lease/reclaim — [`GSV_SETTINGS_TELEGRAM.md`](./GSV_SETTINGS_TELEGRAM.md). Band **185** Cursor catalog restart lockstep (`catalog_stale` when a session exists but `tools/list` never ran; Galaxy warns **restart Cursor** — agent refresh only resubscribes resources). Band **184** MCP session catalog lockstep (JSON POST keeps `list_changed` for the GET hold; `listed_tool_count` 0 means Cursor never re-listed). Band **183** squad next-action (`gsv_tickets_next`) + MCP `tools/list_changed` (Cursor must re-list after live recopy). Band **182** MCP-readable Godfather envelopes (`gsv_telegram_decode`). Band **179 ✅** Godfather inbound poller (`gsv_telegram_poll`). Band **178 ✅** scenario benchmark (`gsv_tickets_bench`). Band **177 ✅** roadmap/plan hook-up (`gsv_tickets_hook`). Band **175 ✅** MDS scenario band + solo walk (`gsv_tickets_walk` · `gsv_mds`). Band **174 ✅** solo Telegram tickets (`gsv_telegram_ticket`). Band **173 ✅** vision queue close-lockstep (`bump --band N` = last of N / first of N+1). Still **not** on MCP: `products/open`, `update/apply`, starting Cloudflare tunnel. Next drain: owner pick after a warnings-first scan.

Band **236** lockstepped the kit to Cursor desktop **3.20.21** (was 3.16.29 at band 164): folder `.cursor/mcp.json` stays Streamable HTTP `type: http` + loopback `url`; never write `type: streamable-http` (`cursor-agent` drops the whole file). Never User MCP. Do not Origin-host this kit. Cursor **Projects** (cloud coordinator, Sep 2026), Origin repos, and cloud `/goal` swarms are **not** the VDT board — drain stays `абракадабра` / `abrakadabra` / `agi` + GSV tickets + marshal-orchestrator on this box. Tools/sync unchanged (`gsv_xtask` `{task:sync}` is `--check`; remirror is `gsv_vision_sync`). Catalog truth: **62** tools (`gsv_grid`, `gsv_tickets_reopen` included; `listed_tool_count==tool_count`, `catalog_stale=false`, `version_lag=false`) + **16** `gsv://` resources (`rules-check`, `vdc`).

Band **164** lockstepped the kit to Cursor desktop **3.16.29**: folder `.cursor/mcp.json` stays Streamable HTTP `type: http` + loopback `url`; toolchain inventories `cursor` from `package.json`; never User MCP; do not Origin-host this kit. Tools/sync unchanged (`gsv_xtask` `{task:sync}` is `--check`; remirror is `gsv_vision_sync`).

Band **160** scoped Cursor MCP to folder **GSV** (`S:/rust/GSV` sandbox; VDT products via allowlist). Do not install User MCP. Still **not** on MCP: `products/open`, `update/apply`, starting the tunnel.

Band **159** attached Cursor to the live Galaxy HTTP MCP (`url` in `.cursor/mcp.json`), advertised `version`/`http_url` on `GET /mcp`, and held session GET SSE so Streamable HTTP stays up. Recopy `target/live/gsv-server.exe` after a drain or HTTP tools lag the crate. Still **not** on MCP: `products/open`, `update/apply`, starting the tunnel.

Spec: [`GSV_POST_ALWAYS_ON.md`](./GSV_POST_ALWAYS_ON.md). Plan: [`docs/superpowers/plans/2026-08-18-mcp-always-on-catchup.md`](../superpowers/plans/2026-08-18-mcp-always-on-catchup.md). Next drain spec: [`GSV_SETTINGS_TELEGRAM.md`](./GSV_SETTINGS_TELEGRAM.md).

## See also

- Roadmap sprints: [`GSV_TECH_ROADMAP.md`](./GSV_TECH_ROADMAP.md) band 135–142 ✅ · **151–166 ✅** · **167–169 queued** (full PH-S in the plan; next **167**)
- Server: [`GSV_SERVER.md`](./GSV_SERVER.md)
- Boxes: [`GSV_BOXES.md`](./GSV_BOXES.md)
