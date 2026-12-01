# CI defect scan + logical execution plan — 2026-12-01

**Method:** GitHub Actions API (`/repos/platinoff/{repo}/actions/runs` + `/jobs`),
`cargo xtask products --state`, `cargo xtask rules`, live GSV health/keep-live/tickets.
Read-only; no repo was modified by the scan itself. GSV HEAD at scan: `b933854`.

## 1. Findings (verified defects)

| # | Repo / HEAD | Evidence | Defect |
|---|---|---|---|
| CI-1 | `llama-rs` `08079424` | CI run **#66** (and #65) `conclusion=failure`; job `windows`, step **`Check (xtask)`** | xtask gate red on the current master HEAD |
| CI-2 | `adoreble_wifi` `ce512651` | CI run **#18** (and #17) `conclusion=failure`; job `ubuntu-latest` fails at step **`Clippy`**, job `windows-latest` `success` | Linux-only clippy failure — platform-specific lint/CFG issue |
| CI-3 | `omniroute` `ee851e67` (`release/v3.8.50`) | `Release-Green (continuous)` run **#6**, job `Validate active release branch` failure; validation step uses `set +e` and wrote `exit != 0` to `GITHUB_OUTPUT` (the API still shows that step as `success`) | **real HARD failures** from `scripts/quality/validate-release-green.mjs` on the active release branch |
| CI-4 | `omniroute` same workflow | Follow-up step **`Open / update tracking issue on HARD failure`** also failed; `gh` issue create/update is unreliable on a repo with no issues (public API shows 0 open and 0 all issues) | A NON-BLOCKING drift signal turns into a red job for an infrastructure reason, independently of the gate verdict |

**Important reading of CI-3/CI-4:** the validation step being green in the API does **not**
mean release-green passed — `set +e` deliberately moves the verdict into
`steps.validate.outputs.exit`. That output was non-zero, so the HARD failures are real.
The tracking-issue step failure is a second, separate defect.

## 2. Non-defects and explicit exclusions

- `poolAI` CI **#1723** for the docs-only HEAD `dfa092ab` was `in_progress` at scan time —
  no verdict, no ticket. The authoritative gate for the code HEAD `97656fb12` was run **#1722
  = success** (14/0/2 skips).
- `telenetis` CI #2 and `rusty-engine` CI #1 are green.
- `GSV`, `LinFS` report no workflow runs (host has no CI by design; LinFS CI inactive).
- `GSV-WGPU`, `mesh-node`, `sport-forcast`, `CoreBoard_Labs_shop` return 404 on Actions —
  repos absent/private, not a defect.
- `telenetis :9800` relay down, ECO-4 hygiene, P6.2 collapse, omniroute W31+ — all
  owner/runtime/CI-runner gated and already tracked; **not** re-filed here.
- Local reproduction of CI-1/CI-2 was attempted twice but both background runs were
  cancelled by two consecutive OpenCode server restarts. That is an environment caveat,
  not evidence about the defects; the CI evidence above stands on its own.

## 3. Ticket queue (all `open`, no auto-claim)

| Order | Ticket | Product | Why now | Gate / constraint |
|---|---|---|---|---|
| **P0.1** | `t-1796147172570432900` **CI-2** Ubuntu Clippy | adoreble_wifi | smallest, unblocked, platform-only lint | `cargo clippy --all-targets -- -D warnings` + fmt/test; one commit + push; verify next CI green |
| **P0.2** | `t-1796147172455411300` **CI-1** xtask check | llama-rs | engine gate red on master | reproduce with GNU toolchain; **do not touch llama-cpp-2 `=0.1.154` pin** (ECO-8.2 is owner-gated) |
| **P1** | `t-1796147172719339200` **CI-3** release-green HARD | omniroute | real quality drift on release branch | **CI-runner only**: read HARD list from the CI artifact (`_artifacts/release-green`) via API; no local npm/Node by ecosystem rule; never weaken HARD checks to force green |
| **P2** | `t-1796147172832407900` **CI-4** tracking-issue step | omniroute | workflow robustness | owner-review recommended before changing notification semantics; keep verdict authoritative |

## 4. Definition of done per ticket

1. Root cause identified from an actual failing step/log (not inferred from a red badge).
2. Minimal fix in the **owning product repo**; no kit copy, no cross-product commits.
3. Local gates green: `fmt --check`, `clippy -D warnings`, focused tests; if the toolchain
   cannot reproduce locally, say so explicitly in the done note and rely on CI proof.
4. **One** commit in that repo + push; no `git add -A`, no secrets, no mid-drain push.
5. New GitHub Actions run on the pushed HEAD ends green (or the documented CI proof is
   linked); ticket `done` with run number, HEAD and commands.

## 5. Session rules reminder

MSYS2 bash only; GSV kit stays in `S:/rust/GSV`; plugin repos keep their own `target/`;
do not kill `target/live/` before GSV tests/builds; do not start `:8091` / tunnels /
User-scope MCP; do not claim a row held by another worker; stale rows return to `open`
only via `gsv_tickets_reclaim`.

## 6. CI-2 reproduction attempt (2026-12-01, execution start)

Claimed CI-2 and attempted local reproduction:

- `cargo clippy --all-targets -- -D warnings` with the GNU host toolchain on Windows →
  **green, 0 warnings**. The failure is genuinely Linux-only code.
- Cross-check with `--target x86_64-unknown-linux-gnu` (target installed) fails before
  reaching the crate: `openssl-sys 0.9.118` needs a Linux sysroot / `PKG_CONFIG_SYSROOT_DIR`.
  GitHub logs for the failing job are sign-in gated (API logs endpoint 403), so the exact
  clippy diagnostic is only available on an Ubuntu runner.

**Conclusion:** CI-2 needs an Ubuntu runner (or a prepared Linux sysroot); the ticket was
returned to `open` via `gsv_tickets_reclaim` — no false "fixed" claim. Same constraint
likely applies to CI-1's failing `windows` job (reproduce on the matching host). Execute
those two via a CI-capable environment. CI-3/CI-4 are CI-runner/API-only — no local
npm/Node execution is allowed by the ecosystem rules (global `AGENTS.md`), so the
gate list must be read from the CI artifact and the fix verified by a new CI run.

**Recommended next action:** run CI-2 on an Ubuntu runner / prepared sysroot, then CI-1,
then CI-3/CI-4 with CI-runner access.
