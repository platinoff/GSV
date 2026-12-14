# OpenCode free agents — екосистема + плагіни

**Status:** ECO-9 · **Date:** 2026-11-08  
**OpenCode 2.x (2026-12-14):** проєктний конфіг у native V2 формі (`skills` array, `mcp.servers`);
V1-форма ще приймається, але V1 plugins у V2 не запускаються. Деталі:
[`GSV_VDT_KIT.md`](GSV_VDT_KIT.md) §«OpenCode 2.x + Grok Build migration».
**Audience:** моделі з **безкоштовними** Zen/Go токенами в OpenCode (і будь-який MCP-агент, що працює з `gsv_mcp_openbot`).  
**Canon host:** `S:/rust/GSV` · MCP stdio `target/live/gsv-mcp.exe` (`opencode.json`).

## Owner preferred free models (каталог звірено 2026-12-13)

The 2026-11-08 rows (`flint40b`, `glm-5.3`, `deepseek-1017`) no longer exist in the live
OpenCode catalog. Live free lane (`tools.opencode.models`, provider `opencode`,
2026-12-13): `muse-ember-1.1-free` · `subq-savant-1.4-free` (beta) ·
`flint-v1.1-free` · `tidepool-alpha-free` · `hy4-flash-free` · `iceman-free` ·
`deepseek-v4.1-flash-free` · `nemotron-3.5-super-vl-free` · `mimo-v2.6-flash-free` ·
`nemotron-3.5-lightning-free` · `big-pickle`.

| Пріоритет | Модель (live id) | Роль |
|-----------|------------------|------|
| 1 | **Flint v1.1 Free** (`opencode/flint-v1.1-free`) | оркестрація drain, Rust/docs, тікети |
| 2 | **SubQ Savant 1.4 Free** (`opencode/subq-savant-1.4-free`, beta; variants low/high/max) | довгі контексти, research, цілісний drain великого репо в одному запиті |
| 3 | **DeepSeek V4.1 Flash Free** (`opencode/deepseek-v4.1-flash-free`) | код-фікси, вузькі патчі |
| fallback | Muse Ember 1.1 · Big Pickle · Mimo v2.6 Flash · Nemotron 3.5 Lightning | коли preferred на 429 |

GLM живе в платному/Go лейні (`opencode-go/glm-5.4`, `opencode-go/glm-5.3-flash`), не в
free-списку. Локальний гібрид — provider `gsv`: `lama-2.8` · `lama-1.5` · `rusty-05` ·
`rusty-omni-1b`.

Якщо ID у Zen UI відрізняється — бери рядок з `GET http://127.0.0.1:9999/api/omni/v1/models` / Zen picker; не вигадуй Omni `model=` для Zen-only рядків. Каталог: [`GSV_OMNI_CATALOG.md`](GSV_OMNI_CATALOG.md).

## SubQ Savant 1.4 (free lane) — що це і як використовувати

Звірено 2026-12-13 з [docs.subq.ai](https://docs.subq.ai/using-the-api/models),
[subq.ai launch](https://subq.ai/introducing-subq-savant),
[Vercel AI Gateway](https://vercel.com/changelog/subq-savant-1-4-now-available-on-ai-gateway) і
[Sulat review](https://news.sulat.com/2026/12/07/subq-savant).

- **Що**: reasoning-модель від Subquadratic, провайдер-сторона id `subq-savant-1.4`
  (alias `subq-savant-latest`); в OpenCode безкоштовно як `opencode/subq-savant-1.4-free`
  (beta) і `opencode-go/subq-savant-1.4-free`.
- **Контекст**: до **4M токенів** разом для входу й виходу; SSA (Subquadratic Sparse
  Attention) обирає позиції за змістом, тож кількість обчислень зростає лінійно, а не
  квадратично (вендор: 575× менше prefill-FLOPs на attention-шар при 4M проти dense GQA).
- **Поведінка**: завжди reasoning перед відповіддю (effort `low`/`high`/`max`, дефолт
  `high`; вимкнути не можна), temperature фіксована на `1`, приймає текст, зображення й PDF,
  віддає текст; підтримує function calling і structured outputs; OpenAI-сумісний API.
- **Вендор-бенчмарки**: RULER@4M **92.6**, AA-LCR **84.5**, LongBench V2 **68**, DeepSWE
  **66.4**, Fin-RATE 52.2, GPQA Diamond **92.4**; TTFT 45 s при 4M (вендор).
- **Незалежний огляд** (Sulat, 2026-12-07): усі сховані факти знайдено на 128K…3.5M; виміряна
  швидкість **57–109 tok/s** проти заявлених 386 і TTFT **47 s** при 1M проти заявлених 10 s.
- **Для drain-у**: кидати весь релевантний контекст (HANDOFF, план, диф, довгу історію)
  одним запитом замість стиснення; довгі reasoning-обміни коштують як output.
- **Одна умова**: безкоштовний промо-період вендора закінчився 2026-12-13; станом на
  2026-12-14 модель усе ще безкоштовна в OpenCode Zen, але з власним денним лімітом
  запитів (дата кінця не оголошена). 12M-контекст із FAQ — дослідницький результат,
  не ліміт API (4M). Провайдер не тренує на даних, але запити можуть зберігатись і
  переглядатись для детекції зловживань ([docs.subq.ai FAQ](https://docs.subq.ai/using-the-api/savant-faq)).

**Cooldown:** на Zen free `429` / `FreeUsageLimitError` → одразу switch на наступну preferred/fallback. Не крути той самий host.

## Обов’язковий старт сесії (кожна free-модель)

1. `gsv_health` + `gsv_disk` — якщо `free_mb < 12288` → спочатку `cargo xtask disk --clean` (або owner), **не** `cargo test`.
2. `gsv_keep_live` — зафіксуй alive/down (fail-open; не піднімай OmniRoute / `:8091` без owner).
3. `gsv_products` → **питай продукт** (не хардкодити GSV). Вікно GSV ≠ продукт.
4. `gsv_tickets_presence` → `gsv_tickets` / `gsv_tickets_next` → **один** open тікет `claim`.
5. Читай HANDOFF **того** продукту + цей файл + [`GSV_AGI_PATH.md`](GSV_AGI_PATH.md).

Shell: лише `C:\msys64\usr\bin\bash.exe -lc '…'` (не PowerShell).

## Що можна робити без owner

| Дозволено | Заборонено |
|-----------|------------|
| Claim/done ECO / PH тікетів з борду | Піднімати `:8091`, tunnels, User-scope MCP |
| Docs/plans/tickets у kit або вибраному плагіні | Комітити `workspace/`, book content (rebook) |
| Patch-level dep / clippy / тести в **claim** product | `git add -A`; секрети; parallel `cargo` на один `target/` |
| Один commit у product repo + push **лише якщо** тікет каже push або owner «пуш» | Сліпий `cargo update` на `llama-cpp-2` pin |
| CRLF-шум → `git checkout -- <file>` | Видаляти example/fixture без тікета |

## Черга (логічний порядок)

1. **ECO-8.5** poolAI clippy-debt → gates green (блокер ECO-7.3).
2. **ECO-7.3** poolAI tokio 1.49→1.53 (після 8.5).
3. **ECO-8.2** llama-rs sys bump (окремий бенд, не змішувати).
4. **ECO-8.3** dep-sweep решти плагінів (по одному продукту).
5. **ECO-9.1** poolAI WSP feasibility (план нижче) — **docs-only** до owner go на код.
6. **ECO-7.4** Rust 1.100 re-gate — не раніше **2026-11-12**.
7. Owner-gated: ECO-8.4 (`:8091`), ECO-7.7 (rebook books track), token rotate.

**Rebook book tickets (RB-\*) на хаб-борді GSV не беруть.** Книжкова робота — лише в `S:/rust/rebook` локально; не claim з free OpenCode на GSV.

## WSP / RL (poolAI)

Гіпотеза owner: замінити або гібридизувати класичний RL / on-policy Decision (NanoJev-like) на **Weight-Space Programming** (MIT CSAIL–style точкове патчення ваг) для дрібних моделей у grid.

- План + промпт дослідження: [`../superpowers/plans/2026-11-08-poolai-wsp-feasibility.md`](../superpowers/plans/2026-11-08-poolai-wsp-feasibility.md)
- PoolAI brief: `S:/rust/poolAI/docs/development/WSP_WEIGHT_SPACE_PROGRAMMING_BRIEF.md`
- Тікет: **ECO-9.1** (feasibility % + blockers + hybrid) → потім **ECO-9.2** (архітектура лише якщо 9.1 ≥ порогу owner).

Flint/GLM: виконуй 9.1 як **строго технічний** feasibility (формат вердикту в плані). Код у `rusty-engine` / `llama-rs` **не** чіпати в 9.1.

## Definition of done (free drain slice)

- Тікет `done` з коротким evidence (команди + результат).
- `git status` чистий у **тому** репо **або** один осмислений commit.
- HANDOFF/NEXT **не** обов’язкові на кожен мікро-слайс; оновлюй лише якщо змінився сталий стан (HEAD, keep-live, черга).
- Самарі в чат: product · ticket · HEAD · gates · next open.

## Anti-noise

- Не чіпай `AGENTS.md` плагінів «для порядку» — це майже завжди CRLF-шум.
- Не відкривай нові RB/book тікети на `docs/gsv/tickets.jsonl`.
- Не мішай кілька продуктів в одному коміті.
