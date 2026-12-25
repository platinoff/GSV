# gsv-agentportal

Portal that pairs an agent (**Muse** or **xbot**) with a local GSV
ecosystem workspace — explicitly, revocably, and with a visible off
switch. Windows/Linux binary (`gsv-agentportal` / `gsv-agentportal.exe`),
MIT, Rust-first (edition 2021), part of the GSV ecosystem
(<https://github.com/platinoff/GSV>).

Owner idea (2026-12-21): launch shows sign-in via Google mail or a social
account, a git identity mask, and binding of Muse or xbot; after binding
the window minimizes to the tray and the paired agent has access to the
ecosystem environment — instead of the owner couriering context between
agents by prompt.

## State ladder (honest, do not collapse)

| State | Meaning | Now |
|---|---|---|
| proposed | owner idea recorded | ✅ 2026-12-21 |
| registered | in the GSV hub registry | ⏳ separate hub band |
| built | scaffold compiles, gate green, CLI/HTTP work locally | ✅ Linux + **Windows confirmed by owner 2026-12-25** (build/bind/test 12+4) |
| connected | a real agent is paired and proven working locally | ❌ **not connected** |

Built is not connected. Nothing in this repo talks to Muse, xbot, Google,
or any identity provider yet, and no authorization is faked.

## What works today (scaffold band)

```bash
cargo run -- help
cargo run -- init-config
cargo run -- bind muse --workspace /path/to/ecosystem --repo /path/to/ecosystem/GSV
cargo run -- bind xbot --workspace /path/to/ecosystem
cargo run -- status
cargo run -- git-mask --workspace /path/to/ecosystem/GSV
cargo run -- serve            # http://127.0.0.1:9797/ loopback only
cargo run -- unbind muse      # revoke / disconnect
cargo run -- tray             # Windows tray icon (right-click Disconnect/Quit)
cargo run -- tray --status    # tray status only
```

- **Binding config** (JSON) and **audit log** live in the per-user data
  dir outside the repo (`%APPDATA%\gsv-agentportal` on Windows,
  `$XDG_DATA_HOME/gsv-agentportal` or `~/.local/share/gsv-agentportal`
  elsewhere; `GSV_AGENTPORTAL_DATA_DIR` overrides). No tokens/secrets in
  config, ever — a contract test pins that.
- **Identity mask**: each agent gets a distinct mask
  (`muse@gsv-agentportal`, `xbot@gsv-agentportal`) so attribution never
  confuses agents with each other or the owner. `git-mask` is a
  **read-only** check (git version, `user.name`/`user.email`, remotes,
  workspace existence); it never writes git config, global or local.
- **Scope**: a binding names exactly one workspace plus optional repos.
  Nothing outside that scope is granted.
- **HTTP**: std `TcpListener`, `127.0.0.1` only, `GET /` (sign-in design
  page, buttons **disabled**), `GET /health`, `GET /status`. Config is
  re-read per request, so bind/unbind show without restart.
- **Audit**: every init/bind/unbind/serve appends a timestamped line.
- **Tray** (tray band): real Win32 `Shell_NotifyIconW` behind
  `#[cfg(windows)]`, hand-written FFI, zero dependencies. Visible icon,
  tooltip shows bound-local-only / not connected, right-click menu =
  Disconnect per bound agent (same unbind + audit code as CLI) + Quit.
  Compile/clippy-checked for `x86_64-pc-windows-gnu` on Linux; the live
  icon/menu still needs the owner-box run to prove. Linux: honest
  status only, no fake tray. A hidden background agent is not the design.

## Sign-in design (integration points only)

Google/social sign-in is **design only** until the owner registers a real
OAuth client. Planned flow, no invented APIs or secrets:

1. OIDC Authorization Code + **PKCE** (public client, no client secret
   in the binary or repo).
2. **Loopback redirect** (`http://127.0.0.1:<ephemeral>/callback`) per
   RFC 8252 for native apps; system browser, never an embedded webview
   password form.
3. Tokens stored in the **OS keychain** (Windows Credential Manager /
   Secret Service / Keychain), never in the repo, config, or audit log.
4. After sign-in, the owner explicitly binds one agent mask to one named
   workspace scope; unbind revokes locally and (once connected) remotely.

## Architecture / canon

- Rust-first 95–100%, edition 2021, zero dependencies in the scaffold
  band (fast gate on a small laptop, nothing to audit yet).
- Canon 2027, RS27-5 decided (do not reopen): **Serde/Hyper adopt,
  Topcoat/Moka partial, Rig/Blaze defer**. First band with a real wire
  format adopts serde/serde_json (deleting the hand-rolled JSON in
  `src/config.rs`) and Hyper/axum replaces the std HTTP loop — never a
  second server stack. Topcoat only if a real web UI is needed.
- Modules: `config` (binding record), `gitmask` (read-only git checks),
  `http` (loopback status), `audit`, `tray` (stub + plan), CLI in
  `main.rs`, contract tests in `tests/contracts.rs`.

## Gate (scaffold band, Linux)

```bash
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo deny check licenses bans advisories   # zero deps: ok
```

Result (tray band): fmt clean, clippy 0 warnings (Linux and
`x86_64-pc-windows-gnu` check), **18 tests passed** (14 unit +
4 contract), 0 failed. Smoke: init/bind muse+xbot/status/git-mask/
serve `/health`+`/status`+`/`/unbind/audit log all verified locally.

## License

MIT — see [LICENSE](LICENSE).
