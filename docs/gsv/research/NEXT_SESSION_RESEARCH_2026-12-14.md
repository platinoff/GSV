# Промпт наступної сесії (2026-12-14) — глибокий вебресерч → оновлення планів → handoff

**Для кого:** нова сесія агента в GSV VDT kit (`S:\rust\GSV`).
**Мета:** глибокий вебресерч за поточним станом екосистеми, оновлення планів, автоматичний
handoff за GSV-правилами і відкриті вкладки браузера.

## 0. Старт сесії (обовʼязково)

1. Прочитай `S:/rust/GSV/AGENTS.md` + [`GSV_AGI_PATH.md`](../GSV_AGI_PATH.md) + цей файл +
   `S:/rust/GSV/docs/HANDOFF_NEW_SESSION.md` + `S:/rust/GSV/docs/NEXT_SESSION_PROMPT.md`.
2. Термінал: **MSYS2 bash**, не PowerShell:
   `C:\msys64\usr\bin\bash.exe -lc '<команда>'` з
   `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN`.
3. S0: `df -h /s` → `cargo xtask disk` (при ⇒5G: `cargo xtask disk --clean`), потім
   `git fetch` + `git status -sb` у кожному дереві з `cargo xtask products --state`.
4. Продукт: `cargo xtask products` → `question` власнику, якщо продукт не названий.

## 1. Стан на кінець сесії 2026-12-14 (факти, не переобирати)

- **rusty-engine `ahead 1`**: локальний commit `dab3f97` (QWEN4 layer-input parity re-run:
  worst rel **3.88%**, шар 0 біт-ідентичний). **Не запушено** спеціально: тікет
  QWEN4-OWNER-14 забороняє `push` і auto-done. Лише owner вирішує, пушити чи ні.
- **ES-черга закрита**: ES-1 batched prefill (64-токенний промпт **320 → 218 s**, I/O
  **133.9 → 73.8 GB**), ES-2 MCP docs, ES-3 Strata review, **ES-3-b negative** (prefetch
  overlap 168→167.5 s ≈ 0.3%, нижче 5%-порогу), **ES-3-c** prompt-state reuse,
  **ES-3-d** QSA >8k (8720 токенів: **17 985 s**, QSA kept **41.48 %**, I/O **9.77 TB**,
  peak RSS ≈ 1.17 GiB; state-cache A/B **6 s**, той самий токен), ES-4 openraft note,
  ES-7 negative, ES-8 KV note. **ES-5** (auth `/raft/*`) owner-gated.
- **WeightBench battery v2**: `src/wsp_bench.rs` + `rusty wsp-battery` (2K control policy,
  ledger); усі треки зіграно: READ-01 (seed 21), FIX-01 (seed 5), META-01 (seed 3),
  SYS-01 (seed 13, 959/1918 ваг).
- **battery_v1**: раннер `rusty battery ... [--compare baseline.jsonl]`; baseline
  2026-12-14 на MiniCPM-1B (`math-2` pass; `math-1`/`uk-fact-1`/`uk-fact-2` fail),
  повтор на 64 токенах не змінив вердикти; patch-канарейка: identity чисто, zero-патч
  спіймано `--compare` (2 регресії). `ua-golden-1..5` pending — **owner еталонів не дає,
  не питати повторно**.
- **Відкриті owner-gated рядки**: QWEN4-OWNER-14, ES-5, UIX-4, telenetis relay/токен/
  ownership, PH-406/PH-1206, G13/G19, mesh-node remote, ADO-5 phase 2, rebook.
- **CI-only**: poolAI P6.2, UIX-8.8, UX-3. poolAI CI main червоний з run 1744
  (security advisory cluster dalek/sqlite/lru/url/zip); у 1748 падає лише
  `Run tests (default) - Required` (ubuntu exit 101, windows exit 1) → діагноз локальним
  `test-ci`, коли RAM звільниться.
- **RAM**: 7560 MB всього. Важкий serve (1B ≈ 730 MB) — лише коли вільно ≥ 1.5 GB; хаб
  мусить вижити (`/api/health` перевіряти до і після).
- Хаб `:9999` v0.249.0 up; free-model lane: `docs/gsv/GSV_OPENCODE_FREE_AGENTS.md`
  (оновлено 2026-12-13).

## 2. Глибокий вебресерч (головна робота сесії)

Кожен пункт: знайти живі джерела (URL + дата), звірити з нашим станом, записати лише те,
що підтверджено. **Жодних вигаданих чисел.** Тематика за станом:

1. **WSP / weight-space patching** — WeightBench (arXiv 2611.18553), WeightCode
   (2611.25476), Exploring WSP (2611.09382): нові треки/метрики → оновити
   `WEIGHTBENCH_BATTERY_PLAN`.
2. **Qwen4-35B-A3B / qwen4_moe / MoE streaming** — картка моделі, підтримка `qwen4exp` у
   llama.cpp, MoE-Infinity / KTransformers: чи є кращий prefetch/placement дизайн
   (ES-3-b показав 0.3%, ES-7 negative).
3. **QSA / sparse attention >8k** — llama.cpp #33836, Vulkan sparse FA, Strata, TurboQuant
   vs FP8 KV: чи не змінився оптимальний KV-дефолт після 41.48% kept.
4. **OpenCode Zen free lane / SubQ Savant** — актуальний каталог безкоштовних моделей
   (docs.subq.ai, opencode.ai/zen): чи змінились id/обмеження.
5. **poolAI** — openraft 1.0 статус (ES-4), axum 0.8 нотатки, Pa11y/Playwright гейти;
   чи не випущено фікс для run 1748.
6. **llama-rs** — `llama-cpp-sys-2` 0.1.156/0.1.161 vs MTP-draft `GGML_ASSERT(eh_proj)`:
   чи є upstream фікс.
7. **adoreble_wifi** — WinRT TetheringManager, nl80211/hostapd 4addr: ADO-5 phase 2.
8. **GSV kit** (OpenCode/Cursor/Grok/MCP) — лише якщо є новий реліз або зміна API.

## 3. Оновлення планів (після ресерчу)

- `docs/gsv/ECOSYSTEM_100_PLAN_<дата>.md` — master-таблиця з новими HEAD/станами.
- `docs/gsv/research/NEXT_SESSION_RESEARCH_<дата>.md` — дайджест з джерелами.
- Per-product `docs/NEXT_SESSION_PROMPT.md` / `HANDOFF_NEW_SESSION.md` там, де стан
  реально змінився.
- Нові вільні пункти → борд-рядки (`gsv_tickets_create`), owner-gated — не чіпати мовчки.

## 4. Handoff (автоматично наприкінці)

1. Кожен змінений продукт: `cargo fmt --all` → `clippy -D warnings` → тести (GSV: повний
   `cargo test` + `cargo xtask rules-check`).
2. Один осмислений commit на репо (не `git add -A`, не `data/*`, не секрети).
3. `git push` у кінці (крім QWEN4-OWNER-14 і owner-gated репо без дозволу).
4. Борд: тікет `done` лише з evidence; борд-файл закомітити окремим `chore(board)`.
5. Самарі в чат: product · ticket · HEAD · gates · next open.

## 5. Вкладки браузера (відкрити на старті)

- `/sys` хаб: `http://127.0.0.1:9999/sys`
- муха: `http://127.0.0.1:9781/` (якщо не відповідає:
  `cd /s/rust/gsv-fruttyfly && cargo run -q -p fruttyfly-cli -- lab --port 9781`)
- документи сесії у файловій панелі: цей промпт, `HANDOFF_NEW_SESSION.md`,
  `NEXT_SESSION_PROMPT.md`, `ECOSYSTEM_100_PLAN`.

## 6. Межі

- Нічого owner-gated без явного go (G13/G19, PH-406/1206, ES-5, QWEN4-OWNER-14, :8091,
  токени, rebook, push для owner-тікетів).
- Без Python, без PowerShell для cargo/git, без кількох `cargo` паралельно.
- RAM-guard: важкі прогони лише з ≥1.5 GB вільної фізичної памʼяті.
