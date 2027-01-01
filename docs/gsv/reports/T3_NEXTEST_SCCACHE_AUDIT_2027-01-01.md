# T3 ecosystem audit — nextest security floor + sccache floor (2027-01-01)

**Ticket:** `t-1798597737735315200` (P3 · T3 ecosystem evidence audit, 10/10)
**Product scope:** GSV + 9 accessible ecosystem repos (the 12-29 T3 band).
**Auditor:** OpenCode / Crux-Alpha free lane, MSYS2 Windows host (`S:/rust`).
**Method:** read-only — `git log/status`, `.config/nextest.toml`, `SECURITY.md`,
live crates.io + GitHub release APIs. No per-repo source changes were required.

## Verdict

**10/10 in-scope repos are compliant.** Every one has a committed
`.config/nextest.toml` pinning `nextest-version = "0.9.150"` (the security
floor for RUSTSEC-2026-0412 / GHSA-vc25-qg58-w57c) **and** a `SECURITY.md`
note covering that advisory plus the sccache `0.23.0` floor
(GHSA-cq5h-xgh7-v798 / GHSA-gr75-9mh4-3p26). The audited files have **zero
uncommitted changes** in every repo.

The floor **stays at `0.9.150`**: latest nextest is `0.9.155`, but the
`0.9.151…0.9.155` line carries bugfixes, not a new security advisory, and the
plan explicitly says not to mass-bump the pin without a new vulnerability.
sccache `0.23.0` is a documented floor only — sccache is not installed or
configured inside these repos.

## Evidence table (snapshot 2027-01-01, MSYS2)

| Product | HEAD | T3 pin commit | `nextest-version` | SECURITY note | Audited paths dirty |
|---|---|---|---|---|---:|
| **GSV** | `1cd66cc` | `6ae736f` | `0.9.150` | yes (`SECURITY.md:175`) | 0 |
| **poolAI** | `bc6a0231d` | `bc6a0231d` | `0.9.150` | yes (`:152`) | 0 |
| **LinFS** | `188d29c` | `188d29c` | `0.9.150` | yes (`:89`) | 0 |
| **telenetis** | `bb053d5` | `bb053d5` | `0.9.150` | yes (`:123`) | 0 |
| **llama-rs** | `38e8b66` | `38e8b66` | `0.9.150` | yes (`:122`) | 0 |
| **rebook** | `2b43975` | `2b43975` | `0.9.150` | yes (`:113`) | 0 |
| **ORR_DESKTOP** | `bffe38a` | `bffe38a` | `0.9.150` | yes (`:78`) | 0 |
| **rusty-engine** | `0a485cb` | `0a485cb` | `0.9.150` | yes (`:91`) | 0 |
| **gsv-fruttyfly** | `c557fbd` | `c557fbd` | `0.9.150` | yes (`:80`) | 0 |
| **adoreble_wifi** | `b87703d` | `b87703d` | `0.9.150` | yes (`:112`) | 0 |

`T3 pin commit` = last commit touching `.config/nextest.toml`
(`git log -1 --format=%h -- .config/nextest.toml`). For the nine ecosystem
repos that commit is the current HEAD (the 12-29 T3 band was the latest commit
on each). GSV's pin landed earlier in `6ae736f` (T3 GSV, 12-28); later GSV
commits are other bands/docs.

Working-tree dirt in the wider repos is the already-documented owner/board
state and does **not** touch the audited files: GSV `tickets.jsonl` +
`gsv.code-workspace` + untracked `query`; poolAI owner `.gitignore`;
llama-rs owner `vendor/`.

### 11th local repo — proxifyre (outside the 10/10 scope)

| Product | HEAD | pin commit | pin | SECURITY note |
|---|---|---|---|---|
| proxifyre | `14fd439` | `ae90c56` | `0.9.150` | **missing** |

proxifyre carries the same nextest pin but its `SECURITY.md` has **no**
RUSTSEC-2026-0412 / sccache `0.23.0` note. This is a real but separate
product gap; per one-product-per-band it is **not** fixed in this GSV audit
commit. Fold the identical note into a proxifyre docs slice (PROX-CANON-36/37
bands or a dedicated tiny docs band) with its own `target/gate.sh` gate.

## Live upstream versions (API check, 2027-01-01)

| Component | Latest | Note |
|---|---|---|
| cargo-nextest | **0.9.155** | security floor remains **0.9.150**; newer = bugfixes only |
| cargo-deny | **0.22.3** | config/tool pin in GSV + proxifyre |
| sccache | **v0.23.0** (published 2026-12-23) | security floor `0.23.0`; not installed by the repos |
| wgpu | **31.0.1** | context for T11 inventory (already documented separately) |
| axum | **0.8.9** | context for PROX-CANON-37 |

Sources: `https://crates.io/api/v1/crates/{cargo-nextest,cargo-deny,wgpu,axum}`,
`https://api.github.com/repos/mozilla/sccache/releases/latest`,
GHSA-vc25-qg58-w57c, GHSA-cq5h-xgh7-v798, GHSA-gr75-9mh4-3p26.

## Local tooling honesty (this Windows box)

- **cargo-nextest binary is not installed** (`cargo-nextest` absent from
  `~/.cargo/bin`). The enforced control here is the committed
  `nextest-version` floor — a newer/older nextest reads it and an older one
  refuses (exit 92) — plus the GSV contract test
  `gate::tests::nextest_config_pins_security_floor_t3`, which was **green** in
  the B0 Rust 1.101.0 re-gate (full GSV gate: 1272 passed / 0 failed /
  11 ignored). The GSV gate itself runs `cargo test`, not nextest.
- **Installed `cargo-deny` is 0.20.2** (`~/.cargo/bin/cargo-deny.exe`,
  2026-11-09) while the canon/config targets **0.22.3**. The B0 gate's deny
  step still **PASSED** (30.7 s, both `windows-gnu` + `linux-gnu` graphs,
  license/ban/advisory err 0; warn lic 1 · ban 26 · adv 0) against the
  0.22.3-era `deny.toml` (`unmaintained = "all"`, `unsound = "all"`), so the
  older binary parses the file. Caveat: the 0.22.0 `unsound` scope/default
  semantics may be inert on 0.20.2; to make the local tool match canon run
  `cargo install cargo-deny --version 0.22.3 --locked`. Recorded as
  environment drift, not a repo-policy gap; the gate was not weakened.

## Reproduction

```bash
# pins
rg -n 'nextest-version' /s/rust/*/.config/nextest.toml
# security notes
rg -n 'RUSTSEC-2026-0412|0\.23\.0' /s/rust/*/SECURITY.md
# per-repo commit + cleanliness of the two audited paths
for r in GSV poolAI LinFS telenetis llama-rs rebook ORR_DESKTOP \
         rusty-engine gsv-fruttyfly adoreble_wifi proxifyre; do
  d=/s/rust/$r
  git -C "$d" log -1 --format='%h' -- .config/nextest.toml
  git -C "$d" status --porcelain -- .config/nextest.toml SECURITY.md
done
```

## Outcome

No changes required in the ten audited repositories. This report plus the
status block in `docs/gsv/PLAN_HANDOFF_2027-01-01.md` are the GSV evidence for
`t-1798597737735315200`, which closes **done** with this table. The only
follow-up found is the proxifyre SECURITY-note gap (separate product/band) and
the optional local cargo-deny 0.22.3 tool alignment.
