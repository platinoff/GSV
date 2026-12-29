# AGENTS.md — GSV (Galaxy StarWalker Vision)

Standalone Rust-first vision server **and VDT entry workspace** for registered
Rust products. **Root:** `S:\rust\GSV` (sibling of PoolAI, not a subfolder).

**Kit (rules / skills / `абракадабра` / `abrakadabra` / `agi`):** open **this** folder in Grok Build (the renamed Cursor app, 2026-11-30) / OpenCode / Grok CLI. Canon —
[`docs/gsv/GSV_VDT_KIT.md`](docs/gsv/GSV_VDT_KIT.md). Product code may live in
another tree (`S:\rust\poolAI`, …); the window being GSV does **not** mean the
drain target is GSV — the skill asks first.

## Stack

- Runtime / API / boxes: **Rust** (`edition 2021`, `tokio`, `axum`) in `src/`, `tests/`, `benches/`, `src/bin/`. Product tests/benches/scripts are `.rs` (`cargo xtask`).
- UI: thin HTML/CSS/JS glue in `ui/` (no Python, no Java).
- Ratio canon: Rust **95–100%** / wasm 0–5% — `cargo run --bin gsv-loc-audit -- --stretch-96`.
- Terminal: **MSYS2 bash**, not PowerShell.

```bash
# /c/Users/plati/.cargo/bin is the rustup shim dir. Do NOT build it from
# ${USER:-${USERNAME}}: ${USER} is empty in MSYS bash -> /c/Users//.cargo/bin
# (broken) and PATH falls back to /ucrt64/bin cargo (1.87), bypassing the pin
# in rust-toolchain.toml entirely.
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
# rust-toolchain.toml pins stable-x86_64-pc-windows-gnu (floats 1.99.1 -> 1.100 -> 1.101). Do NOT export
# RUSTUP_TOOLCHAIN here — it overrides the pin.
unset RUSTUP_TOOLCHAIN
cd /s/rust/GSV || cd "S:/rust/GSV"
unset CARGO_TARGET_DIR
```

## Rust 2027 stack

Canon: [`docs/gsv/GSV_RUST_STANDARDS_2027.md`](docs/gsv/GSV_RUST_STANDARDS_2027.md)
(six tools, adoption ladder, per-product matrix). Short form:

- **Topcoat** — default UI framework (`topcoat-ui` on by default in the hub,
  exact pin `=0.12.x` per repo; wasm stays for compute only).
- **Serde** — serialization baseline for every JSON/TOML wire.
- **Hyper** — HTTP substrate via axum/tower; the hub's hand-rolled HTTP/1
  loop is the documented exception, never a second server stack per product.
- **Moka** — optional only: declared `=0.12.16` behind feature
  `chunk-cache-moka` (RS27-2 measured lane), default off.
- **Rig / Blaze** — candidates only (sandbox/measure first, exact pins);
  neither is a default. **RS27-5 decided 2026-12-20:** Serde adopt · Hyper
  adopt · Topcoat partial · Moka partial · Rig defer · Blaze defer/blocked
  (see [`docs/gsv/GSV_RUST_STANDARDS_2027.md`](docs/gsv/GSV_RUST_STANDARDS_2027.md)).
  Widening any default still needs its own measured band.

## Session (`абракадабра` / `abrakadabra` / `agi` — спочатку вибір продукту)

Trigger skill: `.agents/skills/abracadabra/` (same drain). `agi` (`.agents/skills/agi/`) is the same Step 0 **plus** hub keep-live and the ticket board. Вікно GSV ≠ автоматично drain GSV.

1. `cargo xtask products` → AskQuestion (Cursor) / `question` (OpenCode) / numbered plain-text list (Grok) on **those** environment projects (not a hardcoded `gsv | poolai` pair).
2. S0 disk for **that** product → `git fetch` → its HANDOFF.
3. Drain next band (GSV: `docs/gsv/GSV_TECH_ROADMAP.md`; PoolAI: FM §5.12).
4. If **gsv:** do **not** kill `target/live/gsv-server.exe` before `cargo test` / `cargo build`. Only stop `target/debug/gsv-server.exe` if that file is the listener.
5. `cargo fmt --all` → product tests (`cargo test` here; `cargo test-ci` in PoolAI).
6. One commit **in the product repo**. GitHub remote: `origin` → `https://github.com/platinoff/GSV` (create if missing, then `git push`).
7. `gh` (GitHub CLI) без окремого логіна: `cargo run --bin gsv-gh -- <args>` бере той самий токен із git credential helper і передає його лише дочірньому `gh` через `GH_TOKEN` (нічого не зберігає й не друкує).

## OpenCode (Windows)

OpenCode defaults to PowerShell — **this repo forbids that**. All `cargo` / `git` / scripts:

```
C:\msys64\usr\bin\bash.exe -lc 'команда'
```

`абракадабра` / `abrakadabra` / `agi` in OpenCode uses the `question` tool (not AskQuestion). Skills: `.agents/skills` (`opencode.json` → `skills` array, native V2 shape). Plugin host: `.opencode/package.json` (`@opencode-ai/plugin`; V1 plugin SDK — V1 plugins do not run in OpenCode 2.x, port them first). **Do not auto-generate a product UI** — live Galaxy UI is `gsv-server` at `http://<local-addr>:9999/` (`127.0.0.1:9999` on this box; band 233 LAN-first, [`docs/gsv/GSV_ROUTES.md`](docs/gsv/GSV_ROUTES.md)).

**Free-token ECO lane (owner 2026-11-08):** prefer OpenCode Zen **Flint 40B → GLM 5.3 → DeepSeek 1017** (then Zen free fallbacks). Start card: [`docs/gsv/GSV_OPENCODE_FREE_AGENTS.md`](docs/gsv/GSV_OPENCODE_FREE_AGENTS.md). `opencode.json` `instructions` load that file + HANDOFF. Never claim cancelled rebook RB-\* from the hub board. poolAI WSP/RL hybrid study = ticket **ECO-9.1**.

Grok Build (formerly Cursor) ↔ OpenCode ↔ Grok CLI: AskQuestion = OpenCode `question`; Grok asks in plain text (numbered list, no question tool). Grok Build still reads the `.cursor/*` paths (rules `.mdc`, skills, folder MCP) — the path names did not change with the rename. Shared kit git-canon is this repo; copy (not symlink) to `.cursor/skills/` and `.opencode/skills/` via `cargo xtask mirrors`; Grok reads the `.agents/skills/` canon directly (`[skills] paths` in `.grok/config.toml`, no copy).

Grok Build: reads `AGENTS.md` + root `.mcp.json` natively; stdio MCP + skills paths live in `.grok/config.toml`; verify discovery with `grok inspect`. Same MSYS2 bash rule — never PowerShell.

## MCP (`gsv_mcp_openbot`)

One MCP server serves Cursor / OpenCode / Grok — same tools, one surface. Canon: [`docs/gsv/GSV_MCP_OPENBOT.md`](docs/gsv/GSV_MCP_OPENBOT.md); live server state: `GET /mcp` (if `version_lag` > 0, recopy: `cargo xtask live`).

- **Transport per client:** Grok Build (formerly Cursor) = Streamable HTTP `http://127.0.0.1:9999/mcp` (folder-scoped `.cursor/mcp.json`, never User MCP); OpenCode = stdio `opencode.json → mcp.servers.gsv_mcp_openbot`; Grok CLI = stdio `.grok/config.toml` (live copy `target/live/gsv-mcp.exe`). Do **not** `cargo run --bin gsv-mcp` (slow, cargo lock, second AppState).
- **Sandbox = this GSV repo:** preview/terminal/vision/xtask stay inside it; `gsv_products_*` is VDT-product allowlist only — no `products/open`, no tunnel, no User-scope Cursor MCP.
- **Resources:** `gsv://vision/{manifest,feed,extensions}` + `gsv://docs/{mcp-openbot,handoff,next,fingerprints,post-always-on,rust-dev,omni-catalog,settings-telegram,solo-squad-jail,ranks,rules-check,vdc,agi-path}` (allowlist; `..` / `file://` → `-32602`). `gsv_vision_sync` notifies every subscribed `gsv://` URI.
- **Prompts:** `gsv_status` · `gsv_vision_brief` · `gsv_drain`.
- **Read rules:** `gsv_xtask {task:sync}` is `--check`-only drift; terminal = HTTP SLI allowlist; `gsv_settings`/`gsv_telegram*` redact `token_set`/`bot_token` — never echo secrets.
- `абракадабра` / `abrakadabra` / `agi` in OpenCode/Cursor: product discovery via `cargo xtask products` **or** `gsv_products` → `question`/AskQuestion. `agi` then `gsv_keep_live` + `gsv_tickets`.

## Speeds + Rust panel (GSV drain)

After tests: `cargo xtask record-speed` (or `--skip-run`) and `cargo xtask record-rust`. Writers: `gsv-speed-index` / `gsv-rust-diagnostics` → `docs/vision/*.json`. Then `cargo xtask sync`.

## Defaults

| Flag | Default |
|------|---------|
| `--repo-root` | this crate (`S:/rust/GSV`) |
| `--data-dir` | `{repo-root}/data` |
| `--port` | **9999** (8765 is Hyper-V reserved) |
| bind (band 233) | live supervisor `cargo xtask live` binds `0.0.0.0` (auto `--allow-lan`); peers address services by the **local (LAN) address** (`GSV_LOCAL_ADDR` override), not `127.0.0.1`; loopback still works on-box. Routes canon: [`docs/gsv/GSV_ROUTES.md`](docs/gsv/GSV_ROUTES.md) |
| Vision sources | `docs/vision/{manifest,feed,extensions,speed_index,rust_diagnostics}.json` |

Optional: `--repo-root S:/rust/poolAI` to scan PoolAI FM / `bin/` / `scripts/` from this server.

PoolAI vision canon (after the split) lives in **PoolAI** at `docs/vision/`. This repo keeps its own `docs/vision/` snapshot.

## Formats + local rules (global, session-independent)

These globals hold in **every** session and **every** registered product, whatever the IDE/model:

- **Rust folder is the host.** GSV kit + `gsv-server` live in that tree. Every other git tree is a **portable plugin** (own repo, own `target/`, own rules). Discovery does not copy the kit and does not widen MCP sandbox. Canon: [`docs/gsv/GSV_AGI_PATH.md`](docs/gsv/GSV_AGI_PATH.md) (`gsv://docs/agi-path`). Session law: `agi`.
- Global scope is the GSV kit only: MCP toolchains, environment flows (terminal, `rustup`, env), IDE/Cursor/OpenCode/Grok lockstep, model life & communications with connected release apps (`gsv-server` live). Plugin code and its local rules stay in the plugin repo — GSV never absorbs them.
- **Environment security first.** Folder MCP only (never User-scope). Preview/terminal/vision/xtask stay inside this crate. No tunnel, no `products/open` on MCP. No `:8091` off-box. Never echo tokens. Work stays inside the Rust environment (the repo tree + `target/`). No roaming to Windows temp/tmp (`C:\...\temp`, `C:\tmp`, `/tmp`, `%TEMP%`, `%TMP%`) for scratch files, downloads, or intermediate tooling. Anything extra needed (docs, references, drafts) lives inside the open repo or under `target/live/` — never outside the workspace.
- Allowed source formats: `.rs`, `.md`, `.mdc`, `.json`, `.js`, `.wasm`. Registered format exceptions (registry: [`docs/gsv/FORMAT_EXEMPTIONS.md`](docs/gsv/FORMAT_EXEMPTIONS.md)): `.toml` (Cargo/toolchain config), `.html` (thin UI glue in `ui/`), `.svg` (docs assets), `.jsonc` (user-config templates in `docs/gsv/templates/` only). Everything else is **not** allowed except production output of a registered pipeline. Ratio stays Rust-first (Rust **95–100%** / wasm 0–5%); `.wasm`/`.js`/`.json`/`.md` count toward the audited ratio per product row. **Maximum Rust architecture** — runtime/API/tests/benches/scripts in `.rs` (`cargo xtask`); npm / Node is not the hub.
- Rust toolchain only for what is needed in this kit. **npm / Node is not installed and not used here** — anything needed is done with Rust (`.rs`, `cargo`, `cargo xtask`, `cargo run --bin …`) and MSYS2 bash. npm-based plugin hooks/gates belong to the plugin repo, not to the global kit.
- **Search with ripgrep.** Prefer `rg` (ripgrep) over `grep` / `find | xargs grep` for file-content search whenever it is available in the shell (the OpenCode `grep` tool is ripgrep-backed). Fall back to `grep` only where `rg` is not installed.
- Local rules (`AGENTS.md` / `CLAUDE.md` / `.cursorrules` / `rules/`) live **in each registered plugin tree** and must not affect globals. `S:\rust\GSV\AGENTS.md` is the only global rule file; no other plugin's rules are placed inside the GSV tree.
- **Global first.** In any plugin window, read this file + [`docs/gsv/GSV_AGI_PATH.md`](docs/gsv/GSV_AGI_PATH.md) before product HANDOFF. Local rules cover **product specifics only**. Template: [`docs/gsv/PLUGIN_AGENTS.md`](docs/gsv/PLUGIN_AGENTS.md).
- **PoolAI is the genetic parent** for multi-agent workflow DNA (roles, PH-S* bands, FM journal, session iteration, marshal/squad). When that pattern dominates relevance, copy the **idea** from `S:/rust/poolAI` — not PoolAI product files into GSV or other plugins.
- **IDE-agnostic auto-wire.** Open `gsv.code-workspace` (GSV first) so hub MCP, tickets, bands, and sprints stay wired regardless of which plugin is focused. Cursor folder MCP only (never User-scope). On this machine a Cursor user hook (`gsv-cursor-rules`, `sessionStart`) also inlines this file and `.cursor/rules/` into any window whose roots sit under the rust folder `S:/rust` and do not already include GSV. Folders outside that environment are left alone. OpenCode / Grok: stdio `target/live/gsv-mcp.exe`.

## Do not

- Stage `data/*` (except `.gitkeep`), `.env*`, `*.pem` / `*.key`.
- Run `git add -A`.
- Add Python product files.
- Push mid-drain.
