# Plan — ECO-11 ecosystem hardening (2026-11-29)

**Status 2026-11-29:** усі **20** тікетів закрито — фази 0–3 для 18 free-lane плюс
ECO-11.3 (rusty-engine CI) і ECO-11.6 (poolAI credentials) за явним owner go «продовжуй».
Деталі й застереження (hard-rotation/KDF) — розділ 7 звіту. Per-product `[lints.cargo]` з ECO-11.10 — усі 7 спліт-тікетів (ECO-11.14…11.20)
виконано; warn-only, без видалення залежностей і без зміни ECO-9.4 pin.

**Input:** [`docs/gsv/reports/ECOSYSTEM_PROBLEM_AUDIT_2026-11-29.md`](../../gsv/reports/ECOSYSTEM_PROBLEM_AUDIT_2026-11-29.md)
(16 проєктів, read-only аудит + web-ресерч). **Board:** 13 тікетів `ECO-11.x`.
**Law:** `AGENTS.md` + `GSV_VDT_KIT.md` §Multi-window — presence → claim → drain у дереві
продукту → gates → **один коміт** → push за законом продукту → `done`. MSYS2 bash only,
жодного `git add -A`, жодного mid-drain push, жодного паралельного `cargo` на один `target/`.

## Phase 0 — adapt plans/docs (GSV)

1. Append ECO-11 addendum to `docs/gsv/GSV_TECH_ROADMAP.md`.
2. Keep the audit report as the evidence source; update its status as tickets close.
3. Short ECO-11 line in `docs/NEXT_SESSION_PROMPT.md` + `docs/HANDOFF_NEW_SESSION.md`
   тільки якщо змінився сталий стан (HEAD/черга). Не переписувати історичні блоки.
4. Закрити umbrella `ECO-11.10` після інвентаризації; у звіті — посилання на план.

## Phase 1 — free-lane code (найвищий ризик спочатку)

| Ticket | Product | Зміна | Gate |
|---|---|---|---|
| ECO-11.1 | gsv-wgpu | opaque/task-bound grant + enforce `max_work_items`/`max_token_bytes`, forgery/replay tests | fmt, clippy `-D warnings`, `cargo test -j 1`; **local commit only** (немає remote) |
| ECO-11.2 | mesh-node | bounds-check manifest bytes/shards/index, `Err` замість panic, malformed-task tests | fmt, clippy, `cargo test -j 1` на ПК; Pi selftest; **local commit only** |
| ECO-11.13 | gsv | RAM-free поріг у cycle-watch/sys-history (read-only alert, без auto-kill) + unit test | GSV fmt/clippy/test, loc-audit |

## Phase 2 — CI-only (GitHub-authoritative; локально важкі збірки не запускати)

| Ticket | Product | Зміна |
|---|---|---|
| ECO-11.4 | llama-rs | strict clippy (`-D warnings`) + `permissions`/`concurrency` |
| ECO-11.5 | poolai | прибрати `continue-on-error` з 3 clippy-кроків, `checkout@v7`/`cache@v6`, канон-блоки |
| ECO-11.7 | telenetis | новий `ci.yml` з канон-гейтами, zero secrets |
| ECO-11.9 | adoreble_wifi | `v6→v7`/`v5→v6`, `/ui` CSP/nosniff/no-store + header-тест |

## Phase 3 — дрібні docs/metadata

| Ticket | Product | Зміна |
|---|---|---|
| ECO-11.8 | telenetis | HANDOFF/NEXT → `bc81a69`, `:9800` down fail-open; owner-рядки зберегти |
| ECO-11.11 | sport-forcast | `license = "LicenseRef-Proprietary"` |
| ECO-11.12 | orr_desktop | звузити Cargo description до native record path + legacy carve-out |

## Не входить у виконання (потрібен окремий go власника)

- `ECO-11.3` rusty-engine CI — registry прямо відкладає до власного drain-циклу.
- `ECO-11.6` poolAI dev-креди — залежить від pa11y/e2e/stand-smoke (`admin123`).
- Усі попередні owner-gated рядки (9.4 pin, 9.7 Binaryen, PH-1202 oracle, `:8091`,
  rebook, remotes, telenetis restart, G19) — не відкривати/не закривати.

## Definition of done

- Кожен free-lane тікет: `done` з нотаткою (команди + результат + HEAD).
- Кожен product repo: clean/pushed (крім gsv-wgpu/mesh-node — локальні коміти, remote owner-gated).
- GSV: один коміт із board+docs (і кодом ECO-11.13), push в `origin/main`.
- Межі: жодного image→answer/quality-claim, жодного secret у тікетах/логах,
  жодного підняття `:8091`/`:20128`, CRLF-шум відкочувати `git checkout -- <file>`.
