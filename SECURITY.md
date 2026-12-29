# Security policy — GSV

GSV is a **local-first** Rust vision server and VDT kit. It is designed to run
on the owner's machine (loopback by default, LAN only on explicit opt-in),
not as a public internet service. This file states the threat model, how to
report a vulnerability, and the honest result of the last audit.

## Supported versions

| Version | Supported |
|---------|-----------|
| Latest `main` / current release line (0.249.x) | ✅ |
| Older tags / forks | ❌ — rebase on `main` first |

## Reporting a vulnerability

- **Do not** open a public issue with exploit details, tokens, or a proof of
  concept against a live instance.
- Use GitHub **private vulnerability reporting** for this repository if it is
  enabled (Security tab → "Report a vulnerability"). If it is not available,
  contact the owner through the GitHub profile
  ([@platinoff](https://github.com/platinoff)) with a short description and
  wait for a private channel before sending details.
- Include: affected version/commit, route or box involved, and the bind mode
  (loopback / `--allow-lan`) needed to reproduce. Redact any real tokens.

## Threat model (what the code actually does)

Verified against the code on 2026-12-18:

- **Identity guard for powerful routes (2026-12-18).** Origin headers are
  spoofable by non-browser LAN clients, so mutating/powerful routes
  (terminal, toolchain build/test/clean, settings, OmniRouter config +
  chat, update apply, vision shutdown/restart, product open, tickets,
  Telegram, `/mcp`, Topcoat write procedures, mesh enqueue/weights
  upload) check the TCP peer: this machine (loopback or its own LAN
  address — the watchdog probes that way) passes unchanged; any other
  peer must present the hub token (`GSV_HUB_TOKEN` env, header
  `x-gsv-hub-token` or `Authorization: Bearer`, constant-time compare).
  With no token configured those routes **fail closed from the LAN**
  (403) — the live supervisor's LAN bind keeps working for reads and
  phones, powerful control stays on-box. `--allow-lan-unauthenticated`
  (env `GSV_ALLOW_LAN_UNAUTHENTICATED=1`) is the explicit opt-out that
  restores the old trusted-LAN behaviour, with a loud startup warning.
  Read routes and the phone cluster lane (peer join/poll/result, report,
  telemetry, console, `/api/wgpu/ws` metrics push) stay LAN-open by
  design: reads are redacted wires, cluster results are golden-x
  verified on the hub. `/api/edge/*` keeps its own per-call edge token.
  Guard status (redacted) is on `GET /api/health` → `hub_guard`.
- **Loopback by default:** `gsv-server` binds `127.0.0.1:9999`
  (`DEFAULT_HOST` / `DEFAULT_PORT`). A non-loopback bind requires
  `--allow-lan` (or `GSV_ALLOW_LAN=1`); `ensure_bind_host` refuses otherwise.
  The live supervisor (`cargo xtask live`) opts into a LAN bind on the
  owner's box — treat that as "trusted LAN only".
- **CSRF / origin gate:** mutating `POST`s pass `security_gate`
  (`Sec-Fetch-Site` / `Origin` check; in LAN mode private-LAN origins are
  allowed). `/mcp` is exempt from the origin gate because IDE MCP clients
  send non-browser origins — the identity guard above covers it instead.
- **Hardening headers + caps:** CSP / `nosniff` / frame-deny / `no-store` on
  every reply; 256 KiB request-body cap (one bounded 16 MiB carve-out for
  mesh weight chunks).
- **Powerful routes exist** (by design, for the owner): SLI terminal
  (command allowlist, no shell metacharacters), toolchain build/test/clean,
  settings, OmniRouter config + chat proxy, update apply, vision
  shutdown/restart, product open. Since 2026-12-18 they are loopback /
  hub-token only (see identity guard); the residual LAN surface is reads
  plus the cluster lane, and `--allow-lan` stays opt-in for the bind.
- **Secrets stay out of git:** `data/*`, `.env*`, `*.pem`, `*.key` are
  gitignored; OmniRouter keys and the Telegram bot token live in gitignored
  `data/` files or env vars and are redacted in every UI/MCP wire
  (`redacted()` / `token_set`, never the value).

**Never** expose `:9999` to the internet (no port-forward, no public
tunnel). The identity guard is a LAN control, not internet hardening:
reads and the cluster lane are unauthenticated, and the hub token is a
single shared secret with no rate limit or rotation story.

## HTTPS for phone WebGPU peers (secure context)

`navigator.gpu` exists only in a secure context, so a phone opening
`http://192.168.x.x:9999/wgpu` sees no WebGPU. The hub can serve the
same router over HTTPS on a second listener (default `:9443`,
`--tls-port` / `GSV_TLS_PORT`); plain HTTP `:9999` stays for loopback
tools and the watchdog. TLS stack follows the existing split: rustls
off Windows (PEM `--tls-cert`/`--tls-key`, env `GSV_TLS_CERT`/
`GSV_TLS_KEY`), native-tls/schannel on Windows (PKCS#12
`--tls-pkcs12`, env `GSV_TLS_PKCS12` + `GSV_TLS_PKCS12_PASSWORD`).
A configured-but-broken certificate fails startup loudly — no silent
HTTP-only fallback. Certificates/keys live outside git (`*.pem`/`*.key`
are gitignored; keep them in `data/` or an owner folder).

Owner recipe (local CA the phones trust, SAN for the LAN address):

```bash
# once: mkcert local CA (https://github.com/FiloSottile/mkcert)
mkcert -install                      # trust CA on this machine
mkcert -cert-file data/hub-cert.pem -key-file data/hub-key.pem        192.168.1.10 localhost 127.0.0.1   # <- your hub LAN address
# Windows/schannel form of the same material:
openssl pkcs12 -export -inkey data/hub-key.pem -in data/hub-cert.pem         -out data/hub.p12            # set a password, export it below
# phone: copy mkcert's rootCA.pem (mkcert -CAROOT) to the phone and
# install it as a user CA (Android: Settings > Security > Install
# certificate > CA certificate; iOS: profile + trust in About settings)
```

Start (env form, so the live supervisor inherits it):

```bash
# Windows
set GSV_TLS_PKCS12=S:/rust/GSV/data/hub.p12
set GSV_TLS_PKCS12_PASSWORD=<password>
# off Windows
export GSV_TLS_CERT=$PWD/data/hub-cert.pem GSV_TLS_KEY=$PWD/data/hub-key.pem
cargo xtask live   # or gsv-server --allow-lan ...
```

Phone then opens `https://192.168.1.10:9443/wgpu` — secure context,
`navigator.gpu` present, push channel upgrades to `wss://` (the page
already picks the scheme from `location.protocol`). If the LAN address
changes, re-mint the cert with the new SAN; a name mismatch is the
browser refusing, not a hub bug. Self-signed certs without the CA
installed on the phone do **not** count as a secure context after a
click-through in every browser — install the CA.

## Audit status — 2026-12-18

Scope: this repo at the `linux-port` branch head. `cargo-audit` is not
installed on the audit machine; `cargo-deny 0.20.2` was run instead, per
graph, exactly as `deny.toml` prescribes.

**T14 update — 2026-12-28:** Rig/Blaze watch re-read, RS27-5 defer
stands for both. Rig is unchanged (0.47.2 stable 2026-12-02,
0.48.0-rc.3 2026-12-21, still pre-1.0 with breaking minor
releases); no `rig`/`rig-*` dependency or lock package enters the
hub. Blaze moved to the 0.20261222.2 line and now ships Linux
x86_64, but there is still no Windows artifact and it builds with
its own nightly whatever the project pins, so it stays uninstalled
and out of CI/toolchain pins. Contract tests
(`tests/gsv_rig_blaze_watch_contracts.rs`, 3 tests) pin the absence
of both and the watch record with its re-open triggers in
`docs/gsv/GSV_RUST_STANDARDS_2027.md`. No dependency, install, or
CI change. Windows/MSYS2 not checked in this band.

**T13 update — 2026-12-28:** Topcoat stays exactly pinned `=0.12.1`
in `Cargo.toml` (RS27-5: Topcoat partial, exact pin `=0.12.x` per
repo); all 26 `topcoat*` packages in `Cargo.lock` are 0.12.1. A
contract test (`topcoat_pin_exact_0_12_1_t13` in
`tests/gsv_topcoat_contracts.rs`) pins both the exact requirement and
every lock entry, so the pin cannot drift by a floating requirement
or a lockfile update. The next upgrade is its own band, only with the
upstream upgrade guide and the owner's visual shell check.
Windows/MSYS2 not checked in this band.

**T9 update — 2026-12-28:** hyper 1.13.0 → 1.13.1 in `Cargo.lock`
(transitive via axum/reqwest; lock diff is the hyper entry only, a
contract test pins 1.13.1). The hub serve loop is the documented
hand-rolled HTTP/1 exception to the hyper substrate, and it had no
ambiguous-framing guard: `Transfer-Encoding` was ignored and an
unparseable `Content-Length` silently became 0. `parse_head` now
rejects any `Transfer-Encoding`, conflicting duplicate
`Content-Length`, and unparseable `Content-Length` (connection
closed, no response); raw-socket contracts in
`tests/gsv_hyper_framing_contracts.rs` pin all four shapes plus a
served control request. Windows/MSYS2 not checked in this band.

**T7 update — 2026-12-28:** Rust toolchain 1.101.0 verified on Linux
(full `cargo xtask gate` green, numbers in the handoff). The pin stays
the floating `stable-x86_64-pc-windows-gnu` channel — no exact-version
pin, MSRV not raised. `net.git-fetch-with-cli` is not set in
`.cargo/config.toml` (checked: no `[net]` section), so cargo keeps its
default libgit2 fetch; a contract test in `src/boxes/gate.rs` pins the
floating channel and the absent fetch override. Windows/MSYS2 re-gate
on 1.101.0 is still pending on the owner box — not claimed here.

**T3 update — 2026-12-28:** `.config/nextest.toml` pins
`nextest-version = "0.9.150"`, the security floor for cargo-nextest
(RUSTSEC-2026-0412 / GHSA-vc25-qg58-w57c: 0.9.125..=0.9.149 allow
arbitrary code execution via a malicious portable recording under the
experimental record feature; fixed in 0.9.150). Older nextest refuses
to run in this repo (exit 92). A contract test in `src/boxes/gate.rs`
pins the floor; it only moves up. sccache, if used, must be 0.23.0+
(security release, dist not enabled before upgrade); sccache is not
installed or configured by this repo.

**T8 update — 2026-12-27:** tool pin is now `cargo-deny 0.22.3`
(`cargo install cargo-deny --version 0.22.3 --locked`). 0.22.0 narrowed
the `advisories.unmaintained` default from `all` to `workspace` and added
`advisories.unsound` defaulting to `workspace`; `deny.toml` now pins both
scopes to `"all"` explicitly so transitive unmaintained/unsound findings
stay visible on both graphs (the collector's `-W unmaintained` keeps
unmaintained warn-only). Per-graph 0.22.3 run: windows-gnu advisories
0 errors / 0 warnings, licenses 0 errors / 1 warning, bans 0 / 13
(duplicates); linux-gnu advisories 0 / 0, licenses 0 / 0, bans 0 / 13.

| Check | Result |
|-------|--------|
| `cargo deny --target x86_64-unknown-linux-gnu check licenses bans advisories` | licenses ✅ · bans ✅ (openssl stack banned) · advisories ✅ (chrono migrated to jiff 2026-12-18) |
| `cargo deny --target x86_64-pc-windows-gnu check licenses bans advisories` | licenses ✅ · bans ✅ · advisories ✅; duplicate-crate warnings only |
| Advisories | **0 unmaintained, 0 vulnerabilities, 0 yanked** (2026-12-18): `chrono 0.4.45` (RUSTSEC-2026-0543) migrated to `jiff 1` (default-features off, std only); chrono is out of the lockfile entirely. RFC3339 wire unchanged (`Z` instead of `+00:00`). |
| Secret scan (tree + tracked names + history filenames) | Clean. No tracked `.pem`/`.key`/`.env`, no token-shaped strings; the only key-shaped hits are redaction code and test fixtures. |
| `unsafe` | ~47 blocks: Windows/POSIX FFI in `src/boxes/sysmon.rs` (+ `mds.rs`, `xtask.rs`, `watchdog.rs`) and the wasm SIMD/FFI surface in `crates/mesh-wasm`. All are platform FFI / raw-pointer kernels, none in HTTP handlers. Gap: no `// SAFETY:` comments yet. |
| `unwrap` / `expect` | ~27 in production paths (mostly MoE/vision forward math), ~1040 in `#[cfg(test)]` code. No `todo!`/`unimplemented!` in `src/`. |
| Network listeners | One: `gsv-server` on `:9999`, loopback unless `--allow-lan`. MCP is HTTP on the same socket or stdio. |
| Auth on routes | Identity guard since 2026-12-18 (see threat model): powerful/mutating = self peer or hub token, fail-closed from LAN; reads + cluster lane open. |

## Recommendations (not yet done)

1. ~~LAN identity guard~~ — done 2026-12-18 (hub token + fail-closed
   LAN, see threat model). Remaining owner calls: Galaxy UI token entry
   for LAN browsers (today LAN UI mutations need the opt-out flag or
   loopback), token rate-limit/rotation, read-route scoping.
2. ~~`chrono` exit plan~~ — done 2026-12-18: swapped to `jiff 1`,
   advisories clean on both graphs (see table above).
3. **`// SAFETY:` comments** on every `unsafe` block, starting with
   `sysmon.rs` FFI and the `mesh-wasm` extern surface.
4. **Install `cargo-audit`** in the gate next to `cargo deny` for a second
   RUSTSEC radar; keep advisories visible, blocking stays with the rustsec
   rules-check gate per `deny.toml`.
5. Keep the defaults: loopback bind, `--allow-lan` explicit, secrets only in
   gitignored `data/` or env, redacted wires.
