# HANDOFF — gsv-agentportal, scaffold band

Self-contained. Addressed to whoever runs on the owner Windows box
(MSYS2) next — derive state from git facts below, not from any previous
session's transcript. First report line: which model actually ran.

## What this is

New ecosystem project (owner Archiebon, proposed 2026-12-21): portal
that pairs Muse or xbot with the local GSV ecosystem workspace —
sign-in via Google/social (design only), git identity mask, explicit
bind, minimize to tray, agent works in the ecosystem environment.
MIT, Rust-first edition 2021, canon 2027 RS27-5 decided (Serde/Hyper
adopt, Topcoat/Moka partial, Rig/Blaze defer — do not reopen).

State ladder: proposed ✅ → registered ✅ (GSV hub band, branch
`band/agentportal-registry`) → **built ✅ (scaffold; Windows build/bind/
test 12+4 confirmed by owner 2026-12-25; tray band after that) →
connected ❌**.
Built is not connected; do not report otherwise.

## Scaffold band contents (one commit)

- CLI bin: `help status init-config bind unbind git-mask serve tray`.
- Binding config JSON + audit log in per-user data dir outside the repo
  (`%APPDATA%\gsv-agentportal` on Windows; `GSV_AGENTPORTAL_DATA_DIR`
  override). Distinct mask per agent, named workspace/repo scope,
  bind/unbind explicit and revocable, audit-logged.
- `git-mask`: read-only checks (version, user.name/email, remotes,
  workspace exists). Never writes git config.
- `serve`: std `TcpListener`, `127.0.0.1:9797` loopback only,
  `GET /` sign-in design page (buttons disabled, honest),
  `GET /health`, `GET /status`.
- Tray (tray band): real `Shell_NotifyIconW` FFI behind
  `#[cfg(windows)]`, zero deps, visible icon, tooltip bound-local-only /
  not connected, right-click Disconnect per bound agent (same unbind +
  audit as CLI) + Quit. `tray --status` prints only. Linux: honest
  status, no fake tray. Compile/clippy-checked for windows-gnu on
  Linux; live icon/menu proof = owner-box run of this band.
- `LICENSE` (MIT), `README.md`, `AGENTS.md`, `deny.toml`, `.gitignore`,
  `rustfmt.toml`, `opencode.json`, `.cursor/rules/gsv-agentportal.mdc`,
  contract tests `tests/contracts.rs`. Zero dependencies.

Linux gate numbers, tray band: `cargo fmt -- --check` clean;
`cargo clippy --all-targets -- -D warnings` 0 warnings (also
`--target x86_64-pc-windows-gnu` check + clippy clean);
`cargo test` **18 passed** (14 unit + 4 contract), 0 failed;
`cargo deny check licenses bans advisories` ok (zero deps).
Smoke verified: init/bind muse+xbot/status/git-mask/serve
`/health`+`/status`+`/`/unbind/audit log.

## Windows acceptance (your job)

Reality first, MSYS2 bash (not PowerShell):

```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN CARGO_TARGET_DIR
cd /s/rust/gsv-agentportal || cd "S:/rust/gsv-agentportal"
git status; git branch -a; git log --oneline -3; git remote -v
```

**Stop condition:** if this tree/repo does not exist on the box, or
`git log` does not show the scaffold commit
(`feat: scaffold gsv-agentportal pairing portal (built, not connected)`)
on the checked-out branch, STOP and report the facts. Do not recreate
the scaffold from scratch, do not build an older baseline. If the
GitHub repo `platinoff/gsv-agentportal` is missing or unreachable,
report that as the blocker — creating it / granting app access is the
owner's step, not yours to work around with tokens.

If present, toolchain `stable-x86_64-pc-windows-gnu`, run the full gate
and report exact numbers:

```bash
rustc --version; cargo --version
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release   # target/release/gsv-agentportal.exe must exist
```

Then smoke on the real box (data dir outside repo):

```bash
./target/release/gsv-agentportal.exe help
./target/release/gsv-agentportal.exe init-config
./target/release/gsv-agentportal.exe bind muse --workspace "S:/rust" --repo "S:/rust/GSV"
./target/release/gsv-agentportal.exe status
./target/release/gsv-agentportal.exe git-mask --workspace "S:/rust/GSV"
./target/release/gsv-agentportal.exe serve --port 9797   # check /health, /, then Ctrl+C
./target/release/gsv-agentportal.exe tray   # icon appears; right-click Disconnect/Quit
./target/release/gsv-agentportal.exe unbind muse
```

Verify: config+audit landed in `%APPDATA%\gsv-agentportal` (not in the
repo), git config unchanged (`git config user.name` same before/after),
sign-in buttons disabled, health says `built-not-connected`.
Report: model name, git facts, gate numbers, smoke results, exe path.
That proves **built on Windows** — still not connected.

## Next bands (in order, one commit each)

1. Register in GSV hub registry (hub repo band, owner-gated access
   status until repo access is confirmed).
2. ~~Windows tray~~ done in tray band (owner-box live proof pending);
   window shell next if the owner wants a visible window, not only tray.
3. Serde adoption for config/wire (delete hand-rolled JSON) when the
   first real wire format lands; Hyper/axum replaces std HTTP then.
4. OIDC sign-in — only after the owner registers a real OAuth client:
   Authorization Code + PKCE, loopback redirect, system browser,
   tokens in Windows Credential Manager. No client secret in repo/bin.
5. Agent connection (Muse/xbot) — only against a real, documented
   interface the owner provides; until then bindings stay
   `bound-local-only`.

## Open owner decisions

- Create/confirm GitHub repo `platinoff/gsv-agentportal` (public, MIT)
  and grant the Muse GitHub App access, if not already done.
- Register the project in the GSV hub registry (band 1 above).
- OAuth client registration (Google/social) before any sign-in band.
- Applying the git identity mask to repos (repo-local only) — yes/no.
