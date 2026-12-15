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
