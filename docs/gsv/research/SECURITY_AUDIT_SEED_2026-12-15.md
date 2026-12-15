# Security audit seed (2026-12-15)

**Owner plan (2026-12-15):** ecosystem security research, then the check runs as GSV
tickets (board, claim/done, evidence) before any code change. This note is the read-only
groundwork done on 2026-12-15 while other work ran in the background. No secrets are
printed, only paths and classifications.

## Scope covered today (read-only, no cargo)

1. **Tracked trees** of all 15 registered repos: secret-like filenames
   (`.env`, `id_rsa`, `*.pem`, `*.key`, `*.p12`, `*.pfx`, `*.jks`, `secrets.*`) and
   `BEGIN … PRIVATE KEY` markers.
2. **Path history** (`git log --all --diff-filter=A`) for cert/key/`.env` paths.

## Results

**Tracked trees:** 12 repos clean. Three show only non-secrets:
- GSV: `docs/superpowers/plans/2026-11-20-format-hygiene-tickets.md` mentions
  `BEGIN PRIVATE KEY` as a grep pattern in the SEC-2 plan row.
- poolAI: two cloud test files embed dummy PEMs (`openssl pkey` cannot parse them).
- omniroute: four TS tests embed truncated fake PEMs for the secret-masking gate.

**Path history:**
- **poolAI:** `certs/key.pem` + `certs/cert.pem` (real self-signed key, expired
  2026-07-19, reachable from `origin/main`) and a vendored pip CA bundle (public certs).
  Local certs were rotated 2026-12-15 and stay gitignored; a history rewrite is
  owner-only (PH-SVC36).
- **omniroute:** historical `.env.example` / `.env.homolog.example` (added `f11d883`).
  Values are placeholders except two that do not look like placeholders
  (`MACHINE_ID_SALT`, `QUOTA_STORE_DRIVER`) — verify in the audit, do not assume a leak.
- All other repos: no cert/key/.env paths ever added.

## Not covered yet (the next session's work)

- Blob-level history scan for real secret **content** (token shapes `ghp_`, `sk-`,
  `bot_token`, passphrases) across all revisions.
- GitHub Actions secrets, release artifacts, and locally gitignored material
  (`certs/`, `data/`, `sponsors.txt`).
- Whether any historical key is still usable (the poolAI one is expired).
- Anything owner-gated: history rewrite, token rotation, making a repo public.

## Proposed ticket shape (per GSV process)

- One umbrella ticket `SEC-AUDIT-2026-12` with this note as the seed.
- A child ticket per repo **only when a scan finds something**; each finding gets its own
  fix ticket (rotate / untrack / ignore / rewrite-with-owner-go).
- Evidence in tickets: command + path list + classification, never the value.
- Gates: no owner-gated action silently; `cargo` gates per repo before a fix commit.

## Results 2026-12-15 (blob-level scan, second session)

**Scanner:** ephemeral Rust std-only tool (`target/sec-audit/sec_scan.rs`, gitignored, not a
product file). It walks every blob in each repo's object database (reachable and
unreachable), matches token shapes / PEM / bot-token / cred-assignment classes, and prints
only blob sha + path + class + count + hint. Values are never printed; single-line
inspection prints the left-hand key and the right-side kind (ENV-EXPR / TYPE /
STRING-LITERAL len=N placeholder=… masked shape).

**Repos scanned (15 registered):** gsv, poolAI, LinFS, telenetis, llama-rs, rebook,
ORR_DESKTOP, omniroute, rusty-engine, GSV-WGPU, sport-forcast, gsv-fruttyfly,
CoreBoard_Labs_shop, adoreble_wifi, mesh-node.

**Classification (no new leaks found):**

| Repo | Non-generic classes | Verdict |
|------|--------------------|---------|
| poolAI | private-key-pem=10, aws-key-id=1 | Only `certs/key.pem` (`6905b883f`) is a real key: cert expired 2026-07-19, key unencrypted and pubkey matches (openssl `Key is valid`). All other PEM blobs: openssl INVALID (header constants / dummy fixtures). AKIA match sits inside a 3832-char pure-base64 search-index segment -> coincidence. |
| omniroute | sk-token=71, machine-id-salt=179, quota-store-driver=15, private-key-pem=4, aws-key-id=2, github-token=1, telegram-bot-token=1 | Docs examples (`export OPENAI_API_KEY=...` placeholder shapes), test fixtures, env-var mentions. `.env.example` MACHINE_ID_SALT / QUOTA_STORE_DRIVER are human-readable config defaults with inline comments, unchanged since `f11d883` -> not secrets. |
| rusty-engine, CoreBoard_Labs_shop, adoreble_wifi | generic-cred-assign only | Field names / env expressions / human-readable default literals (masked shapes). No token shapes. |
| GSV | generic-cred-assign=1 | `token: String` / `config.bot_token.clone()` field code. |

The remaining 9 repos are class-clean. All `generic-cred-assign` review rows sampled
across repos resolve to field names, env reads or default literals.

**GitHub Actions:** secret names only (poolAI `GITHUB_TOKEN`; omniroute integration
tokens). No literal values at HEAD.

**Locally gitignored material:** poolAI `certs/` rotated 2026-12-15 (valid to
2027-12-15, `certs/README.md` is the only tracked file). GSV `data/` runtime files are
ignored. `sponsors.txt` is not present in GSV.

**Hardening note (no ticket):** DONE 2026-12-15 — ORR_DESKTOP `c0de9ee`, llama-rs
`8fc0969` (both pushed), GSV-WGPU `4ca98f9` (local, no remote yet); rebook `.gitignore`
edited but left uncommitted (repo has unrelated WIP) for its next drain. `*.pem`/`*.key`
now ignored everywhere.

**Tickets:** umbrella `t-1797370038887309000` done; poolAI finding
`t-1797371549483426500` done (classification) and the owner decision
`t-1797371571400192900` closed 2026-12-15: ACCEPT the risk, keep history (no
rewrite, PH-SVC36 not needed).
