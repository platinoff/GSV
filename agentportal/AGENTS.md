# AGENTS.md — gsv-agentportal

Pairing portal (Muse / xbot) for the GSV ecosystem. Sibling tree of GSV
(`S:/rust/gsv-agentportal` on the owner box), own repo, own `target/`.
Hub canon: `S:/rust/GSV/AGENTS.md` + `docs/gsv/GSV_RUST_STANDARDS_2027.md`
in the GSV repo. This file is product specifics only.

## State

Proposed 2026-12-21 → registered (GSV hub band) → **built (scaffold +
Windows tray band; Windows build/bind/test confirmed by owner
2026-12-25), not connected**.
Registered = separate GSV hub-registry band. Connected = a real agent
paired and proven on the owner box. Never collapse these states in a
report, README, or handoff.

## Stack

- Rust-first 95–100%, edition 2021. Runtime/API/tests in `.rs`; UI is
  thin HTML/CSS/JS glue. No Python/Java product files; npm/Node is not
  the hub. Allowed source formats: `.rs .md .mdc .json .js .wasm`
  (+ `.toml` config, `.html` glue exceptions per hub canon).
- Scaffold band is std-only, zero dependencies. Canon 2027 RS27-5 is
  decided, do not reopen: Serde/Hyper adopt, Topcoat/Moka partial,
  Rig/Blaze defer. First real wire format → serde/serde_json; real API
  → Hyper/axum replaces the std `TcpListener` loop, never a second stack.
- Windows: MSYS2 bash, not PowerShell; toolchain
  `stable-x86_64-pc-windows-gnu`. Search with `rg`, not grep.

## Honest boundaries (hard rules)

- Never invent a Muse/xbot API, OAuth secret, or fake authorization.
  Google/social sign-in = design + integration points only until the
  owner registers a real OAuth client: OIDC Authorization Code + PKCE,
  loopback redirect, system browser, tokens in the OS keychain, never
  in repo/config/audit log/chat.
- Pairing is explicit and revocable; one distinct identity mask per
  agent (`muse@gsv-agentportal`, `xbot@gsv-agentportal`); scope = the
  named workspace/repos only; tray/background state visible with a clear
  disconnect; every pairing action audit-logged.
- Config + audit log live in the per-user data dir outside the repo
  (`GSV_AGENTPORTAL_DATA_DIR` override). Never stage them.
- `git-mask` is read-only. Applying a mask (repo-local
  `user.name`/`user.email` only, never `--global`) needs its own band
  and an explicit owner yes.
- HTTP binds `127.0.0.1` only. No LAN bind, no tunnel, without an owner
  decision recorded in the handoff.

## Bands and gate

- One band (≤10 tasks, this project only) = one commit. Stage files by
  name, never `git add -A`; never stage `data/*` (except `.gitkeep`),
  `.env*`, `*.pem`/`*.key`, `config.json`, `audit.log`.
- Gate, in order, full suite, report numbers:
  `cargo fmt -- --check` → `cargo clippy --all-targets -- -D warnings`
  → `cargo test` (→ `cargo deny check licenses bans advisories` when
  dependencies exist).
- Delivery only through git: branch → push → Windows-side model pulls,
  reruns the MSYS2 gate, merges. Local-only commits are not delivered.
- Update `HANDOFF_NEW_SESSION.md` in the same band as the code.
