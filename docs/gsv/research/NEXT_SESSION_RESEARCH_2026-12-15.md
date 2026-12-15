# Промпт наступної сесії (2026-12-15) — стан → черга → handoff

**Для кого:** нова сесія агента в GSV VDT kit (`S:\rust\GSV`).
**Побудовано:** зі стану після вебресерч-сесії 2026-12-14/15, не з загальних слів.
Попередній промпт і дайджест: [`NEXT_SESSION_RESEARCH_2026-12-14.md`](NEXT_SESSION_RESEARCH_2026-12-14.md).

## 0. Старт сесії (обовʼязково)

1. Прочитай `S:/rust/GSV/AGENTS.md` + [`GSV_AGI_PATH.md`](../GSV_AGI_PATH.md) + цей файл +
   `S:/rust/GSV/docs/HANDOFF_NEW_SESSION.md` + `S:/rust/GSV/docs/NEXT_SESSION_PROMPT.md`.
2. Термінал — **MSYS2 bash**, не PowerShell:
   `C:\msys64\usr\bin\bash.exe -lc '<команда>'` з
   `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN`.
3. S0: `df -h /s` → `cargo xtask disk` (при <5G: `cargo xtask disk --clean`), `git fetch` +
   `git status -sb`, `cargo xtask products --state`.
4. Продукт: `cargo xtask products` → `question` власнику, якщо продукт не названий.

## 1. Стан-факти на 2026-12-15 (не переобирати)

- **GSV (host):** `origin/main` чистий; останній коміт — цей промпт. Хаб `:9999` v0.249.0 up.
- **rusty-engine:** `3ceebe4` **чистий, запушений** (owner go 2026-12-15). Склад:
  `dab3f97` QWEN4 layer-input parity · `b7d9c46` WeightBench v2 WRITE-01 + `edit_fraction` ·
  `675b748` QSA row-list (gather замість mask-scan) · `3ceebe4` bitwise-тест row-list vs маска
  + CLI `edit_fraction`.
- **Kit:** `opencode.json` у native OpenCode 2.x формі (`skills` array, `mcp.servers`);
  wiring-контракт приймає V1 і V2; канон каже **Grok Build (колишній Cursor)**, шляхи
  `.cursor/*` лишаються. `products --wiring` = 14/14 `ok`. Рантайм ще не перевірено на
  клієнті OpenCode 2.x (бінарників на цьому боксі немає).
- **QSA:** ES-3-d вимір (8720 токенів, kept 41.48 %, 17 985 s, I/O 9.77 TB) і upstream issue
  llama.cpp #33836 (open) пояснюють повільний prompt-reading; наш row-list патч запушено,
  але **повний модельний A/B не запускався** (≈2 s/токен).
- **WeightBench v2:** READ/FIX/META/SYS/WRITE-track з ledger; `battery_v1` baseline +
  `--compare` + patch-канарейка; rerun-рядок потребує другої незалежної моделі.
- **llama-rs:** локальний `cargo xtask check` = exit 0; CI run 76 red не відтворюється;
  логи недосяжні без GitHub auth. Борд: `t-1797277929011214300`.
- **sport-forcast:** записаний зріз «after round 12», живе джерело вже ~R18 і тур неповний;
  оновлення чекає повного туру.
- **Відкриті owner-gated рядки:** QWEN4-OWNER-14 (тепер частково знятий пушем за go),
  ES-5 auth, UIX-4, telenetis relay/токен/ownership, PH-406/PH-1206, G13/G19,
  mesh-node remote, ADO-5 phase 2, rebook, `:8091`.
- **CI-only:** poolAI P6.2, UIX-8.8, UX-3; poolAI CI main червоний (run 1748: лише
  `Run tests (default) - Required`, логи 403).
- **RAM:** ~7.5 GB всього; важкі прогони лише при **≥1.5 GB** вільної фізичної памʼяті
  (RAM-guard), хаб мусить вижити (`/api/health` до і після).

## 2. Черга наступної сесії (логічно)

1. **QSA full-model A/B** (лише якщо є вікно кілька годин): 2.5k-токенний промпт ≈ 1.5 год
   на плече, 8.7k ≈ 5 год. Рецепт і очікування: [`QSA_PREFILL_AUDIT_2026-12-14.md`](QSA_PREFILL_AUDIT_2026-12-14.md).
   Прогнати baseline (коміт до `675b748`) vs HEAD, порівняти greedy-вихід біт-у-біт, wall, I/O.
2. **sport-forcast оновлення таблиць** (вільний пункт): дочекатись повного туру →
   ekstraklasa.org таблиця + terminarz → `rank.rs`, каталог фікстур, i18n ×3, тести →
   один commit у sport-forcast + push.
3. **llama-rs CI-логи** (`t-1797277929011214300`): потрібен `gh auth` або повторний workflow-run;
   локально зелено.
4. **poolAI CI red**: діагноз локальним `test-ci` лише коли RAM звільниться, або логи run 1748.
5. **Kit runtime верифікація** (owner): перезапустити OpenCode 2.x і перевірити, що
   `skills` array, `mcp.servers` і `question` працюють; за потреби портувати V1 plugin.
6. **WeightBench rerun-рядок**: коли зʼявиться друга незалежна модель.

## 3. Що ще відкрите в ресерчі (лише це)

- QSA sparse prefill upstream (#33836) — чи змержено maintainer-патч.
- openraft 1.0 — чи знято pre-1.0 статус (міграція чекає owner).
- llama.cpp MTP draft #30696 — чи є фікс (зараз MTP поза скоупом).
- SubQ/Zen free lane — чи змінився каталог/ліміти.

**Звірено 2026-12-15 (веб):** #33836 досі **open** (Backlog) і maintainer-патч не
змержено; виграш підтверджено спільнотою на Radeon 890M/780M/860M/XTX та Arc B70,
патч лишається gist поверх master. openraft **1.0 ще не випущено** — остання версія
`0.10.2` (2026-11-30, crates.io; у нас саме вона). #30696 досі **open**: відтворюється
на Metal/CUDA/Vulkan, guard не злитий, робочий обхід `--spec-type ngram-mod,draft-mtp`.
Zen free lane: **SubQ Savant 1.4 Free** ще безкоштовний (обмежений час, власний денний
ліміт), у каталозі зʼявився `jev-1.13-free`; решта списку без змін.

## 4. Handoff (автоматично наприкінці)

1. Кожен змінений продукт: `cargo fmt --all` → `clippy -D warnings` → тести
   (GSV: повний `cargo test` + `cargo xtask rules-check`).
2. Один осмислений commit на репо (не `git add -A`, не `data/*`, не секрети).
3. `git push` у кінці, якщо тікет/власник це дозволяє.
4. Борд: тікет `done` лише з evidence; борд-файл окремим `chore(board)`.
5. Самарі в чат: product · ticket · HEAD · gates · next open.

## 5. Вкладки браузера (відкрити на старті)

- `/sys` хаб: `http://127.0.0.1:9999/sys`
- муха: `http://127.0.0.1:9781/` (якщо не відповідає:
  `cd /s/rust/gsv-fruttyfly && cargo run -q -p fruttyfly-cli -- lab --port 9781`)
- документи сесії у файловій панелі: цей промпт, `HANDOFF_NEW_SESSION.md`,
  `NEXT_SESSION_PROMPT.md`, `ECOSYSTEM_100_PLAN`.

## 6. Межі

- Нічого owner-gated без явного go (G13/G19, PH-406/1206, ES-5, `:8091`, токени, rebook,
  mesh-node remote, ADO-5 phase 2).
- Без Python, без PowerShell для cargo/git, без кількох `cargo` паралельно.
- RAM-guard: важкі прогони лише з ≥1.5 GB вільної фізичної памʼяті.
