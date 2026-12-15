# Ecosystem → 100 %: навігаційний план (2026-12-13)

**Status:** plan · **Owner ask 2026-12-13:** «плани з ресечем згідно станів проєктів та
екосистеми… навігація доведення розробки до 100 % всіх проєктів».
**State source:** `gsv_products` + `git fetch/status/log` по кожному дереву 2026-12-13
(усі зареєстровані дерева чисті й запушені, крім відміченого нижче).

## Що вважається «100 %»

1. Черга цього репо (його власний NEXT/HANDOFF + борд-рядки продукту) не має
   вільного пункту: усе або `done`, або явно `owner-gated` / `hardware-gated`.
2. Його гейти зелені (`fmt`, `clippy -D warnings`, тести).
3. Owner-gated рядки **не** рахуються як зроблені: вони ведуться окремим списком,
   тому «100 % вільної розробки» ≠ «100 % екосистеми».

## Master-таблиця

| Проєкт | HEAD | Стан | Вільно до 100 % | Owner / hardware gate |
|---|---|---|---|---|
| **GSV** (host) | `90524d2` | чистий, запушений | ES-3-d QSA >8k; ES-3-b overlap; ~~FMT-2~~ **закрито 2026-12-13** (файл `./1` відсутній і не трекається) | ES-5 auth; G13/G19; QWEN4-OWNER-14; PH-406/1206 |
| **poolAI** | `e1f6a797a` | чистий (`.gitignore` M — чужа незакомічена правка, не чіпати) | P6.2 tests rewrite, UIX-8.8, UX-3 — усі **CI-only** на цьому боксі. **CI main червоний з run 1744** (`4e7b5975e`, security advisory cluster dalek/sqlite/lru/url/zip, 2026-12-11); 1747 (ui-core fix) і 1748 (docs-only) теж `failure` на Test Suite ubuntu+windows. Уточнено 2026-12-13 через публічний GitHub API (без токена читаються runs/jobs/steps/annotations, лише логи 403): у 1748 падає **тільки крок `Run tests (default) - Required`** (ubuntu exit 101, windows exit 1) — усі інші job-и зелені (clippy ×3, build ×3, no-features тести, OpenAPI gap, Pa11y-контракт, vision drift, ratio hold). Імена тестів без логів не видно → діагноз локальним `test-ci`, коли RAM звільниться | UIX-4; ES-5 |
| **telenetis** | `b68a43c` | чистий | — | `:9800` relay down; bot-token rotate; reply ownership |
| **llama-rs** | `f75e0e4` | чистий (`?? vendor/` untracked) | ECO-8.2 bump зроблено, але **CI red на HEAD**: run 76 `failure` (job `windows`, крок `Check (xtask)`, 2026-12-12) — публічний API без токена показує job/step, логи 403; **2026-12-14 локальний `cargo xtask check` = exit 0** (fmt, clippy, усі тести + doctest), тож CI-збій локально не відтворюється: потрібні логи GitHub або повторний run | swarm-рядки потребують Pi/телефонів (Pi мертва); QWEN4-LLAMA-09/10 — після Qwen4 |
| **rusty-engine** | `3ceebe4` | чистий, запушений (owner go 2026-12-15) | QSA gather-патч + bitwise тест зроблено; повний A/B чекає вікна; WeightBench v2 WRITE-01/edit-cost зроблено | PH-406/PH-1206; mmproj-ваги відсутні |
| **gsv-fruttyfly** | `3bb67e3` | чистий | наступний бенд | owner pick (черга закрита) |
| **LinFS** | `d62e58c` | чистий | — | **100 %: bands 200–212 ✅** |
| **GSV-WGPU** | `6400b01` | чистий, **без remote** | — | remote створює owner (не пушимо) |
| **CoreBoard_Labs_shop** | `b87c43e` | чистий | B0–B53 `[x]` | нові бенди = owner pick |
| **sport-forcast** | `7f337de` | чистий | сезонні оновлення таблиць: **2026-12-14 живе джерело перевірено** (ekstraklasa.org/tabela/2026-2027 показує вже ~18 турів проти записаного «after round 12»); оновлення потребує повного туру + розкладу наступного туру + i18n ×3 + тестів, тож чекає повного зрізу (зараз тур неповний: 2 команди мають 17 матчів) | — |
| **rebook** | `41fc692` | чистий | RB-черга локально | книга = owner-пріоритет; з GSV-борду RB не claim |
| **ORR_DESKTOP** | `02af22f` | чистий (`master`) | P6 HW-енкодери (головний важіль) | залізо/драйвери |
| **omniroute** | `e0227e5` → `b6347a2` | чистий (`release/v3.8.50`) | ~~CI-3 Release-Green HARD failures~~ **закрито 2026-12-13**: docs-all падав через видалений `llm.txt` (ECO-6 `50808b7`), файл відновлено (`b6347a2`), 42 i18n-дзеркала знову збігаються; CI-4 (tracking-issue step) уже виправлено `e0227e5` | — |
| **adoreble_wifi** | `ea9dedc` | чистий | онбординг пірів (потрібні телефони) | ADO-5 phase 2 AP |
| **mesh-node** | `53bf494` | чистий, **без remote** | — | remote; Pi мертва; не push |
| freebeat.ai / platinoff-profile | `87daf9e` / `5d81430` | чисті | незареєстровані, поза чергою | — |

**Стан-звірка 2026-12-14 (`cargo xtask products --state`, S0):** GSV `90524d2` ·
rusty-engine `dab3f97` **ahead 1** (owner gate) · poolAI `e1f6a797a` (dirty 1 = чужий
`.gitignore`, не чіпати) · llama-rs `f75e0e4` (dirty 1, давнє) · rebook `41fc692` (dirty 5,
локальна книжкова робота) · mesh-node `53bf494` (dirty 1, без remote) · решта чисті.
S: 24 GiB вільно (поріг 12). Нових вільних рядків ця звірка не дала.

**Ресерч-дайджест 2026-12-14:** [`research/NEXT_SESSION_RESEARCH_2026-12-14.md`](research/NEXT_SESSION_RESEARCH_2026-12-14.md) §7
(8 тем з джерелами: WSP-папери, Qwen4/qwen4exp, QSA Vulkan sparse-prefill issue #33836,
SubQ/Zen lane, openraft 0.10.1 / axum 0.8.8, MTP `eh_proj`, hostapd 4addr, MCP 2026-07-28 /
OpenCode 2.5.1 / Grok Build 2.0.13).

## Ресерч-база

- [`NEXT_SESSION_RESEARCH_2026-12-12.md`](research/NEXT_SESSION_RESEARCH_2026-12-12.md) — стіни сталого стану, Strata/NInfer/EAGLE-4/TurboQuant/KTransformers/openraft, ES-1…ES-8.
- [`STRATA_DESIGN_REVIEW_2026-12-13.md`](research/STRATA_DESIGN_REVIEW_2026-12-13.md) — adopt: overlap-prefetch, CLI state reuse, QSA >8k.
- [`KV_COMPRESSION_NOTE_2026-12-13.md`](research/KV_COMPRESSION_NOTE_2026-12-13.md) — FP8-style KV лишається дефолтом.
- Живі виміри 2026-12-13: ES-1 batched prefill 64-токенного промпту **320 → 218 s**, I/O **133.9 → 73.8 GB**, top5 ідентичний; ES-7 seed **негативно** (0 % vs LFU, дефолти не змінені).

## Черговість до 100 %

**Фаза 1 — вільні дії на цьому боксі (без owner):**
1. **GSV/rusty-engine ES-3-d**: QSA >8k live-прогін на батчованому prefill (ES-1) + state reuse (ES-3-c); зафіксувати tok/s, kept-block ratio, peak RAM. Це єдина відкрита вимірювальна діра нашого стеку.
2. **omniroute CI-3**: розібрати HARD failures release/v3.8.50 (лог CI доступний).
3. **sport-forcast**: оновити записані таблиці ліг після нових турів.
4. **poolAI P6.2 / UIX-8.8 / UX-3**: підготувати локально, злити через CI (на боксі не ганяти повний `test-ci`).

**Фаза 2 — CI-only (потрібен GitHub Actions):**
5. poolAI UIX-8.8 повний інтерфейсний гейт; UX-3 Pa11y/Playwright; P6.2 collapse.

**Фаза 3 — owner-рішення (одне за одним, ніколи не автоматично):**
6. ES-5 `/raft/*` auth; UIX-4 discoverability; telenetis relay/токен/ownership; G13/G19; QWEN4-OWNER-14; PH-406/1206; ADO-5 phase 2; mesh-node remote; rebook book track.

**Фаза 4 — залізо / рантайм (коли є пристрої):**
7. Телефони/піри для mesh (Pi 4 мертва), llama-rs swarm, ORR HW-енкодери на відповідному залізі.

## Правила навігації

- Один продукт на сесію; owner pick через `cargo xtask products`, якщо власник не назвав продукт.
- Перед стартом продукту: його HANDOFF/NEXT (не цей файл як єдине джерело).
- `owner-gated` рядок ніколи не «виконується мовчки»: спершу питання власнику.
- Push: один commit на репо в кінці, `git push origin <branch>` + самарі; без `git add -A`.
