# Register — Standardization & plan convergence (2026-11-28)

**Тікет:** `t-1795902294446624900`. **Область:** docs-only GSV. **Сумісність:** GSV kit
canon (`GSV_VDT_KIT.md`), steady-state plan
[`2026-11-28-steady-state-convergence-bands.md`](2026-11-28-steady-state-convergence-bands.md),
ECO-9.x drain [`2026-11-28-rust-1-100-wasm-standards-drain.md`](2026-11-28-rust-1-100-wasm-standards-drain.md).

**Мета реєстру:** припинити розмноження планів. Кожен план має один статус і один
наступний стан. Новий план не створюється без тікета; існуючий не лишається
«напівзавершеним» — він закривається або явно позначається superseded.

## 1. Словник статусів

| Статус | Що означає | Що робити далі |
|---|---|---|
| `active` | Має відкритий тікет і виконавчий наступний крок | тримати в черзі, не дублювати |
| `done` | Є коміт/HEAD або board `done` з evidence | більше не планувати; лишити як історію |
| `superseded` | Фактично перекритий пізнішим планом/бандом | додати вказівник на заміну, не переписувати текст |
| `owner-gated` | Потрібне рішення або дія власника | не claim-ити; чекати go |
| `archived` | Датований зріз, корисний як контекст | не оновлювати числа |

Правило: **статус змінюється тільки разом із тікетом**. Позначити план `done`
без `gsv_tickets_done` і HEAD-доказу не можна.

## 2. Інвентар `docs/superpowers/plans/` (33 файли)

### done / archived (не плануємо)

| План | Тема | Підстава |
|---|---|---|
| `2026-08-17-always-on-galaxy` | always-on UI, bands 143–147 | «shipped … closed» |
| `2026-08-18-mcp-always-on-catchup` | MCP tools, band 151 | cross-ref band 151 ✅ |
| `2026-08-19-gsv-settings-telegram-tickets` | settings/Telegram, 166–185 | «plan complete» |
| `2026-08-20-gsv-solo-squad-jail` | jail/squad, band 186 | band landed |
| `2026-08-26-telenetis` | Mini App + bot | чекбокси `[x]` |
| `2026-11-08-opencode-free-eco` | free-token lane | канон; черга застаріла → див. §4 |
| `2026-11-08-poolai-wsp-feasibility` | WSP feasibility | verdict 11-09, ECO-9.1 done, MC-6 rollback |
| `2026-11-16-ecosystem-review` | стани 17 репо | done snapshot, HEAD `24ff669` |
| `2026-11-16-conky-telemetry` | `/sys` телеметрія | recon «зроблено 2026-11-16» |
| `2026-11-17-tests-symbiosis` + `-inventory` + `p6-1-gsv-tests-scope` | P6 тести | P6.0–6.6 ✅; P6.2 окремо open |
| `2026-11-18-adoreble-wifi-plan` | Wi-Fi плагін | ADO-0..6 реалізовано → superseded |
| `2026-11-20-format-hygiene-tickets` | format hygiene | 0 actionable |
| `2026-11-19-mesh-polish-automation` | mesh polish | фази виконані |
| `2026-11-20-omniroute-cnv1-wave1` | CNV-1 TS→Rust | Wave 1–22 done |
| `2026-11-21-ecosystem-symbiosis-tuning` | SYM-1..6 | done |
| `2026-11-23-ecosystem-1-100-adaptation` | 1.100 standardization | closed 11-23, synced 11-24 |
| `2026-11-28-rust-1-100-wasm-standards-drain` | ECO-9.x | 10 done + 2 owner-gated |

### superseded / archived (позначити вказівником, не переписувати)

| План | Чим перекритий |
|---|---|
| `2026-11-15-minicpm-35b-plan` | streaming FWD/LOAD банди + `VERSUS_WORKING_MODEL_PLAN` |
| `2026-11-16-next-priority-queue` | `2026-11-16-ecosystem-review` (саме назвав себе historical) |
| `2026-11-19-mesh-k8s-maxload-plan` | сам собі OBSOLETE (Pi dead) → contexts-only |
| `2026-11-21-ecosystem-next-tasks` | частково: N12/N15/O7 вже SUPERSEDED, решта ще читається |
| `2026-11-17-tests-symbiosis` (P6.2 частина) | окремий тікет `t-1794882494678007700`, CI-only |

### active / owner-gated (тримати в черзі)

| План | Статус | Наступний крок |
|---|---|---|
| `2026-11-27-ticket-board-logic-reconciliation` | verified-current; superseded-by live board + this register | see reconciliation note in that plan; do not re-close original 2026-11-27 counts |
| `2026-11-28-steady-state-convergence-bands` | active | C1 ✅ **C2 ✅ code-verified 2026-12-11** (`owner_gated` у `/api/tickets` wire, UI badge + claim-refusal, `render_tickets_marks_owner_gated_rows`; live binary вже містить C2 — `update_available=false`, restart не потрібен) C3 ✅ C4b ✅; лишились C4a / C4c / C5 = owner-gated |
| `2026-11-18-p4-protocol-federation` | owner-gated | «no code until owner go» |
| `2026-11-18-poolai-p6-2-rewrite-plan` | open, CI-only | GitHub Actions, не локально (RAM/EDR) |
| `2026-11-15-minicpm-mesh-wsp` | частково superseded | MC-6 rollback; WSP Phase 2 тільки з go |
| `2026-11-21-gsv-versus-ai-wgpu-cluster-skeleton` | done/active | G6/G7/G9/G11 факт звірити з HANDOFF |
| `2026-11-21-gsv-full-4bit-moe-cluster-plan` | active/owner | G10/G12 todo, G13 blocked |
| `2026-08-27-telenetis-live-app`, `2026-08-31-keep-live-unified`, `2026-09-14-hub-vdc-allbgp` | unverified | не оновлювати числа; тільки якщо з'явиться тікет |

**S3 execution note (ticket `t-1796175537099468800`, 2026-12-02):** superseded pointers are already recorded in §2; no historical plan text is rewritten. Additional verified current facts: poolAI UIX-6.5..6.7 read-only pages done in poolAI `b0ed5b9d4`, poolAI closeout docs `f91a5d5a1`, GSV ticket `t-1796175536773089600` blocked only on unrelated poolAI full `cargo test --lib` failures. Historical counts in `2026-11-27-ticket-board-logic-reconciliation.md` are not current board truth. **S4 execution note (ticket `t-1796175537277481800`, 2026-12-02):** ORR_DESKTOP `.github/workflows/ci.yml` verified read-only: `permissions: contents: read`; concurrency cancel-in-progress; no secrets; `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; no ORR_DESKTOP changes.

## 3. Стандартизація: що вже execute-но (ECO-9.x)

12 тікетів, **10 `done`**, 2 `open` owner-gated. Board і Execution status збігаються.

| Ticket | Статус | HEAD |
|---|---|---|
| 9.3a GSV canon / 9.3b poolAI exports | done | `5bd5171` / `d3319b78d` |
| 9.5a GSV Cargo lints / 9.5b LinFS | done | `c18a118` / `19dd53f` |
| 9.6a GSV prose / 9.6b poolAI prose | done | `3da97c5` / `53ec21f4d` |
| 9.8a poolAI wasm-bindgen 0.2.130 | done | `1fb78d485` |
| 9.9a llama-rs CI / 9.9b omniroute pin+wasm | done | `1b754b4` / `32b1b08` |
| 9.10 edition-2024 scouting | done | `b075e9f` |
| **9.4** точний pin 1.100.1 vs floating | **owner-gated, open** | — |
| **9.7** Binaryen / wasm-opt | **owner-gated, open** | — |

Канон аудиту [`RUST_1_100_WASM_STANDARDS_AUDIT_2026-11-28.md`](../../gsv/research/RUST_1_100_WASM_STANDARDS_AUDIT_2026-11-28.md):
never export `RUSTUP_TOOLCHAIN`; rust-toolchain.toml wins except CI `stable`; SIMD128 +
JS fallback, **no relaxed SIMD** (ламає біт-ідентичну parity); wasm-opt тільки після
9.6a; edition 2024 — по одному репо на band, GSV останнім.

## 4. Залишкова стандартизаційна черга

### Вільна лінія (можна брати без owner)

| Бенд | Що | Гейт |
|---|---|---|
| S1 | C2 зі steady-state плану: exposed `owner_gated` у ticket wire/UI + unit-тест | fmt, clippy `-D warnings`, cargo test, sync |
| S2 | Refresh `record-rust` / `record-speed --skip-run` після останніх код-змін | xtask writers, sync |
| S3 | Позначити плани з §2 як superseded вказівниками (без переписування текстів) | diff-check, sync |
| S4 | Read-only перевірка ORR_DESKTOP CI-pattern за зразком 9.9a/9.9b | docs-only, без локального heavy build |

### Owner-рішення (не планувати до go)

| Рядок | Рішення |
|---|---|
| 9.4 | `rustup update stable-gnu` (floating) або точний `channel = "1.100.1-…"`; далі per-product re-gate |
| 9.7 | встановити Binaryen → wasm-opt `-Oz --enable-simd` → Q4_K golden → size/md5 |
| Edition 2024 | 11 дерев ще на 2021; один репо на band; GSV host останнім |
| ORR / `global-min-publish-age` / MSRV-коментарі / 9.3c / 9.8b | не оформлені тікети — створити тільки після owner-пріоритету |
| P6.2, `:8091`, rebook, RB-*, G13/PH-406/PH-1206 | окремі власні правила, у цій черзі не містяться |

## 5. Граф залежностей

```
9.6a (done) ──► 9.7 (owner) ──► golden parity ──► size/md5 docs
9.4 (owner) ──► per-product re-gate (усі gnu-дерева)
edition-2024 (owner) ──► 1 repo / 1 band ──► GSV host last
live recopy (owner window) ──► C2/S1 observable наживо
9.9a/9.9b (done) ──► ORR CI pattern (S4, read-only)
```

Критичний шлях — **не код, а owner-рішення**: 9.4 і 9.7 блокують цілу хвилю re-gate.
Тому вільна лінія має йти паралельно через S1–S4, не чекаючи їх.

## 6. Шаблон бенда (кожен рядок вище)

1. `gsv_tickets_presence` → `gsv_tickets_create` → auto-claim (solo) або `gsv_tickets_claim`.
2. Один продукт = один коміт = push за законом продукту; не `git add -A`.
3. Гейти продукту: fmt `--check`, clippy `--all-targets -D warnings`, тест/ci за законом,
   GSV loc-audit `--stretch-96`, `cargo xtask sync`.
4. `gsv_tickets_done` з evidence: команди + exit codes, файли, HEAD, wasm-hash якщо ребілд.
5. Після MCP-записів повторно нанести 6 прапорців `owner_gated:true` — живий бінарник
   старіший за вихідний код і зкидає поле.
6. План, який бенд закриває, отримує статус `done` або `superseded` **у тому ж коміті**.

## 7. Definition of done для цього реєстру

- 33 плани мають статус або `unverified` із явним підписом «не оновлювати без тікета».
- 5 застарілих планів мають явний вказівник-заміну (§2), а не тихо переписаний текст.
- Жодного owner-gated тікета не взято; G13/PH-406/PH-1206/RB-* не змінено.
- Один docs-коміт у GSV + push; evidence у тікеті; sync rev не знизився.

## 8. Наступна дія

**S1 / C2** — вивести `owner_gated` у wire/UI карточці борду з unit-тестом.
Далі — owner-go на 9.4 або 9.7; без нього standardization-хвиля стоїть чесно,
а не «почата».
