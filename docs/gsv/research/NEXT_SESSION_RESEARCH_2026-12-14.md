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

## 7. Дайджест вебресерчу (виконано 2026-12-14)

Правило: лише те, що підтверджено джерелом; числа взяті з джерела, не оцінені. Кожен
пункт: джерела (URL + дата) → факти → що це означає для нас.

### 7.1 WSP: WeightBench · WeightCode · Exploring WSP

**Джерела:**
- [WeightBench, arXiv 2611.18553](https://arxiv.org/abs/2611.18553) (2026-11-13) ·
  harness [Aayush-Marasini/WeightBench](https://github.com/Aayush-Marasini/WeightBench)
- [WeightCode, arXiv 2611.25476](https://arxiv.org/abs/2611.25476) (v1 2026-11-19,
  v2 2026-11-26; fetched 2026-12-14) · [Gen-Verse/WeightCode](https://github.com/Gen-Verse/WeightCode)
- [Exploring Weight-Space Programming, arXiv 2611.09382](https://arxiv.org/abs/2611.09382)
  (2026-11-06) · [wsp-scope.github.io](https://wsp-scope.github.io/)

**Факти:**
- WeightBench: 42 задачі, 5 треків (10 READ · 13 FIX · 5 META · 6 WRITE · 8 SYSTEMS),
  сабджекти від 2K-параметрних control policies до 7B. Композитний бал
  `S_WB = S⁺ · e^(−α·D_col) · (1−κ·u_edit) · (1−β·E/E_budget)`, α≈2.23, κ=β=0.1, де
  `u_edit` = менша з L0-частки та rank-частки правки. Усе через hash-chained ledger,
  metered NumPy, sandbox; підозрілі прогони → quarantine (0 до людського ревʼю).
  На 42 задачах Claude Opus 5.5 = 0.535 macro, Sonnet 5.5 = 0.466, Haiku 5.5 = 0.402,
  DeepSeek v4-flash = 0.215; GPT-6.1-sol = 0.568 на 38 спільних.
- Exploring WSP: 16 edit-траєкторій, 7 бенчмарків, Qwen3.5-0.8B і 9B. Held-out приріст до
  **+29.45 MATH-500, +4.42 GPQA-D, +36.72 IFEval, +17.11 SciBench**. Найменша збережена
  правка — **1 023 BF16-значення в одній колонці** → +29.45 pp. **6 із 16** траєкторій
  зрештою обрали оригінальні ваги; 9B Math мав +29.69 pp на dev, але **−0.35** на held-out.
  Перенос між задачами нерівний (Math→GPQA/IFEval/SciBench позитивно, SciCode = 0).
- WeightCode: frozen LLM пише виконувані weight-програми, які встановлюють нову здібність
  без градієнтного тренування і працюють далі без LLM: нові команди **0 → 99.8 %** exact
  match, новий pickup **0 → 98.4 %**, старі здібності збережені. ImageNet: **+8.84…+17.62**
  пункти, краще за найкращий з 8 fine-tuning методів за тих самих прикладів/перевірок/
  retention. Ті самі програми на 5 незалежно натренованих ViT тримають **83–110 %** з
  вихідного приросту; на вже відредагованій мережі 6 програм додали +5.23…+14.50 pp і
  зберегли попередній приріст.

**Для нас:** `wsp_bench` уже має ledger і 4 треки на 1918-параметричному MLP. Чого немає
проти WeightBench: **WRITE-трек**, **парний META** (у нас один), **structural edit cost**
(L0/rank-частка) і **collateral-damage** член. Пропозиція: додати WRITE-01 (синтез політики
з нуля), META-02 (пара fixable/impossible), записувати edit cost у ledger-рядок.
Методологічне попередження паперів збігається з нашими канарейками: dev-приріст ≠ held-out
приріст, тому `battery_v1` лишається обовʼязковим гейтом перед збереженням правки.
WeightCode дає ціле для pack-підходу: програма правки має відтворюватись на іншому
чекпойнті (rerun-дисципліна) — рядок на майбутнє, коли буде друга незалежна модель.

### 7.2 Qwen4-35B-A3B / qwen4_moe / MoE streaming

**Джерела:** [Qwen/Qwen4-35B-A3B](https://huggingface.co/Qwen/Qwen4-35B-A3B)
(config.json + README, fetched 2026-12-14) · llama.cpp PR
[#33626](https://github.com/ggml-org/llama.cpp/pull/33626) (merged 2026-12-03) ·
release [v1.1.1](https://github.com/ggml-org/llama.cpp/releases/tag/v1.1.1) (2026-12-04) ·
[src/models/qwen4exp.cpp](https://github.com/ggml-org/llama.cpp/blob/master/src/models/qwen4exp.cpp) ·
[Tokios Qwen4 setup](https://docs.tokios.com/models/qwen4) (last verified 2026-12-12) ·
[MoE-Infinity configuration](https://github.com/EfficientMoE/MoE-Infinity/blob/main/docs/configuration.md) ·
[KTransformers expert placement](https://ktransformers.net/en/docs/optimization-techniques/expert-placement).

**Факти:**
- Qwen4-35B-A3B: Apache-2.0; HF `model_type: qwen4_moe`, архітектура
  `Qwen4MoeForConditionalGeneration`; GGUF-арх `qwen4exp`. 40 шарів, hidden 2048,
  35B total / 3B active + 20B n-gram embedding + 2B MTP. Гібрид: GatedDeltaNet на 3 з 4
  шарів, full attention кожен 4-й; hyper-connections (HC), QSA, PLE n-gram (опційний),
  256 експертів × top-8 + shared expert, MTP-блок.
- llama.cpp day-0: PR #33626 merged 2026-12-03 (перший nightly b12969, перший stable
  v1.1.1 2026-12-04). `qwen4exp` loader вимагає `hc_mult > 1`, ненульові SSM dt-rank/group,
  а PLE-шар мусить бути linear-attention.
- MoE-Infinity: кеш гріється з request-level activation trace (`replace_cache_candidates`
  + `enqueue_prefetch`), нативний router лишається єдиним джерелом масок. KTransformers:
  стратегії початкового placement `uniform/frequency/front-loading/random` + динамічний
  апдейт.

**Для нас:** геометрія Qwen4 збігається з upstream (40 шарів, 2048). Наш HotExpertSet
(LRU + watermark + lookahead) у тому ж класі; нові ідеї — frequency-placement при
завантаженні pack і cross-layer prediction. ES-7 (LFU-подібний) і ES-3-b (overlap)
уже дали негатив на цьому диску, тож дефолт не змінюємо; frequency-placement на старті
сесії лишається дешевим кандидатом, не обіцянкою.

### 7.3 QSA / sparse attention >8k / KV

**Джерела:** llama.cpp issue
[#33836](https://github.com/ggml-org/llama.cpp/issues/33836) (opened 2026-12-05, станом на
2026-12-14 open/backlog) · PR [#33007](https://github.com/ggml-org/llama.cpp/pull/33007) →
release [b13156](https://github.com/ggml-org/llama.cpp/releases/tag/b13156) ·
[vLLM TurboQuant study](https://vllm.ai/blog/2026-05-11-turboquant) (2026-05-11) ·
[PolyStrata BasinKV](https://github.com/simplexai-labs/PolyStrata/blob/main/docs/BASINKV.md) ·
наша канон-нотатка `KV_COMPRESSION_NOTE_2026-12-13.md`.

**Факти:**
- #33836: на Vulkan prompt-батчі не заходять у sparse-шлях. 2048-токенний батч на 64k
  контексті: **3 503 ms** у flash attention проти **64 ms** на depth 0 (≈80 % усього
  уповільнення). QSA обирає **≈2 051** cell на токен і передає як `n_kv_max` hint, але
  GQA-layout вмикається лише для `N <= 8`. Спільнотний патч: **+27–56 %** prompt reading
  на 32k–128k (Radeon 890M), пізніше **+33–67 %** на 118k (7900 XTX); break-even
  ≈12.5k KV на 860M; KLD у межах шуму ре-батчингу. Maintainer PR ще немає.
- PR #33007 (merged): QSA-вибір віддається через K/V row lists; CUDA вже gather-ить
  sparse-рядки під час prompt reading.
- TurboQuant (vLLM, перше комплексне дослідження): **FP8 KV лишається найкращим
  дефолтом** за якістю/швидкістю; TurboQuant виграє лише коли потрібно >2× стиснення
  (наприклад `turboquant_k8v4` = 2.6× з +1.17 % PPL).

**Для нас:** наші 41.48 % kept і 17 985 s prefill узгоджуються з upstream-картиною
«sparse-шлях не застосовується до prompt-батчів». Напрям «sparse prefill» валідований
вимірами спільноти, не обіцянкою. Після ES-3-d варто **аудитом перевірити наш власний
QSA prefill**: чи ми gather-имо обрані рядки, чи скануємо всі cell-и. KV-дефолт — без
змін (FP8-style підтверджено).

**Аудит виконано (2026-12-14):** [`QSA_PREFILL_AUDIT_2026-12-14.md`](QSA_PREFILL_AUDIT_2026-12-14.md) —
наш prefill робить **mask-scan**, не gather (`src/bin/rusty.rs:1905-1934`): dot-product
для прихованих cell-ів пропускається, але всі клітинки обходяться двічі на head, а value-цикл
перевіряє маску 256×n разів. Патч-скетч (compact `selected` + swapped loops, очікувано
біт-ідентично) готовий, але не застосований: rusty-engine `ahead 1` під QWEN4-OWNER-14.

### 7.4 OpenCode Zen free lane / SubQ Savant

**Джерела:** [docs.subq.ai models](https://docs.subq.ai/using-the-api/models) ·
[Savant FAQ](https://docs.subq.ai/using-the-api/savant-faq) (fetched 2026-12-14) ·
[opencode.ai console models](https://opencode.ai/docs/console/models/) ·
[LLM Price Index](https://llmpriceindex.smelterlabs.ai/free-access/opencode-zen-free) (2026-12-13) ·
наш `GSV_OPENCODE_FREE_AGENTS.md` (2026-12-13).

**Факти:** `subq-savant-1.4` в early access: **4M токенів спільно для входу й виходу**,
завжди reasoning перед відповіддю, приймає текст/зображення/PDF; 12M-контекст у FAQ
названо research result, ще в розробці. В OpenCode безкоштовно обмежений час з окремим
денним лімітом запитів; провайдер не тренує на даних, але запити можуть зберігатись і
переглядатись для детекції зловживань. Попередні id `flint40b/glm-5.3/deepseek-1017` у
живому каталозі відсутні (наша таблиця це вже фіксує).

**Для нас:** таблиця в `GSV_OPENCODE_FREE_AGENTS.md` лишається правильною; додати лише
факт «4M shared in/out» і денний ліміт. Жодних вигаданих нових id.

### 7.5 poolAI: openraft · axum · Pa11y/Playwright

**Джерела:** [openraft docs](https://databendlabs.github.io/openraft/) +
[releases](https://github.com/databendlabs/openraft/releases) (0.10.1, Nov 2026) ·
[axum 0.8.8 CHANGELOG](https://docs.rs/crate/axum/0.8.8/source/CHANGELOG.md) ·
[MCP spec 2026-07-28](https://blog.modelcontextprotocol.io/posts/2026-07-28).

**Факти:** openraft досі pre-1.0 (API нестабільний, останній 0.10.1); axum 0.8:
`Router::with_state` більше не конструктор (конвертує в `RouterService`), тип стану
дефолтиться у `()`, доданий `Router::inherit_state`; MCP 2026-07-28 перейшов на
stateless core.

**Для нас:** рішення ES-4 (тримати async-raft до openraft 1.0 / реального multi-node)
підтверджене, дій не треба. Нотатка UIX-8.6 про merge станів через `with_state`-інференс
узгоджується з 0.8. Статус Pa11y/Playwright для run 1748 з вебу не перевіряється
(приватні CI-логи) — це лишається локальним/CI-кроком, без claim.

### 7.6 llama-rs: `llama-cpp-sys-2` і MTP draft `GGML_ASSERT(eh_proj)`

**Джерела:** [crates.io llama-cpp-sys-2](https://crates.io/crates/llama-cpp-sys-2) (0.1.161,
≈1 місяць тому) · llama.cpp issue
[#30696](https://github.com/ggml-org/llama.cpp/issues/30696) (qwen4exp MTP draft-only
export segfault) · [#23294](https://github.com/ggml-org/llama.cpp/issues/23294) (MTP +
tensor split assert).

**Факти:** 0.1.161 — остання опублікована версія sys-crate. Upstream досі має падіння
MTP draft-only: `graph_mtp` ассертить саме на `nextn.{eh_proj, enorm, hnorm,
hc_head_norm}`, тобто на класі тензорів, який нам дає `eh_proj`-assert. Підтвердженого
фіксу в нашому піні немає.

**Для нас:** ECO-8.2 лишається заблокованим; перед наступним bump перевірити
резолюцію #30696. Сліпий bump заборонений.

**Локальна звірка 2026-12-14:** ECO-8.2 bump уже зроблено 2026-12-12 (`llama-rs/Cargo.toml`
`llama-cpp-sys-2 = "=0.1.161"`, патчі в `patches/llama-cpp-sys-2-0.1.161/`), а MTP draft
E2E явно **поза скоупом** за Qwen4 no-MTP law. Отже наш `eh_proj` assert належить до того
самого upstream-класу (#30696: null trunk tensors у draft-only MTP graph), upstream фіксу
немає, але локально це вже не блокер: MTP не використовується. Якщо owner колись
поверне MTP: обхід з issue — `--spec-type ngram-mod,draft-mtp` (тримає `load_mtp=true`),
а guard перетворює segfault на типізовану помилку. Жодних змін у llama-rs не робив.

### 7.7 adoreble_wifi: WinRT TetheringManager / nl80211 4addr

**Джерела:**
[NetworkOperatorTetheringSessionAccessPointConfiguration](https://learn.microsoft.com/en-us/uwp/api/windows.networking.networkoperators.networkoperatortetheringsessionaccesspointconfiguration?view=winrt-28000) ·
[hostapd.conf `wds_sta`](https://github.com/usnistgov/hostap/blob/master/hostapd/hostapd.conf) ·
[hostapd Linux docs](https://wireless.docs.kernel.org/en/latest/en/users/documentation/hostapd.html) ·
[4addr bridge note](https://obeita.com/2026/10/15/bridging-ethernet-clients-over-wi-fi-check-the-four-address-requirement) (2026-10-15).

**Факти:** WinRT має per-session AP-конфігурацію; hostapd з `driver=nl80211` підтримує
`wds_sta=1` + `wds_bridge=br0` для 4-address bridging пера станцій.

**Для нас:** ADO-5 phase 2 (AP) лишається owner-gated і вимагає заліза; на Windows наша
поточна WinRT-тетерингова гілка 4addr-bridging не виставляє, на Linux AP-шлях
реалістичний. Сьогодні жодного коду.

### 7.8 GSV kit / IDE fleet

**Джерела:** [MCP spec 2026-07-28](https://blog.modelcontextprotocol.io/posts/2026-07-28) ·
[OpenCode changelog v2.5.1](https://opencode.ai/changelog) (2026-12-09) ·
[OpenCode migrate V1→V2](https://opencode.ai/docs/migrate-v1/) ·
[Grok Build changelog 2.0.13](https://cursor.com/docs/cli/changelog) (2026-12-05) ·
[Cursor is now Grok Build](https://www.testmuai.com/blog/cursor-is-now-grok-build/) (rename announced 2026-11-30).

**Факти:** чинна специфікація MCP — 2026-07-28 (stateless core); OpenCode вже на 2.x
(v2.5.1) і має офіційний V1→V2 migration guide з breaking changes у plugins/server API/TUI
config; Grok Build 2.0.13; кілька незалежних джерел повідомляють, що десктоп-застосунок
Cursor перейменовано в Grok Build 2026-11-30 (CLI-шлях `.cursor/rules/*.mdc` продовжує
читатись).

**Для нас:** це єдине реальне kit-рішення цієї сесії: наші документи досі описують
OpenCode 1.x plugin-ланцюг і «Cursor» як Cursor. Міграція на OpenCode 2.x і перейменування
рядків у каноні — **owner decision**, не мовчазна правка. Створюю один owner-рядок на
борді.

### 7.9 Підсумок: що реально змінилось

| Де | Зміна | Дія |
|---|---|---|
| WeightBench plan | нові метрики (edit cost, collateral), WRITE/META-02 треки | оновлено `WEIGHTBENCH_BATTERY_PLAN` |
| QSA | upstream sparse-prefill виміри підтверджують напрям | новий борд-рядок: аудит нашого prefill gather |
| KV | FP8 лишається дефолтом | без змін |
| openraft | досі pre-1.0 | без змін |
| llama-rs | MTP eh_proj — upstream-клас багів | без bump; борд-рядок на перевірку |
| adoreble | 4addr можливий на Linux AP | owner-gated як був |
| Kit | OpenCode 2.x / Cursor→Grok Build | owner-gated борд-рядок |
| Zen/SubQ | 4M shared in/out, денний ліміт | факти вільні, таблиця вже правильна |

### 7.10 Результати сесії 2026-12-14/15 (після дайджесту)

- **Kit мігровано** (owner go): `opencode.json` native V2 (`skills` array, `mcp.servers`),
  wiring-контракт приймає V1+V2, Cursor→Grok Build у каноні, `products --wiring` 14/14 ok.
  Рантайм-перевірка на боці власника (бінарників opencode/grok на цьому боксі немає).
- **WeightBench v2**: `WB-WRITE-01` (`WriteFixture`) + `RowScore.edit_fraction` у rusty-engine
  `b7d9c46`; `WB-META-02` уже був `MetaFixture`; `battery_v1` лишається held-out гейтом.
- **QSA prefill аудит**: наш шлях робить mask-scan, не gather. Row-list патч + bitwise
  еквівалентний тест запушено в rusty-engine `675b748`, `3ceebe4` (owner go 2026-12-15,
  `origin/main` чистий). Повний модельний A/B ще чекає вікна.
- **llama-rs CI**: локальний `cargo xtask check` = 0, run 76 не відтворюється; борд
  `t-1797277929011214300` (логи недосяжні без auth).
- **sport-forcast**: живе джерело ~R18 проти записаного R12; тур неповний, оновлення чекає
  повного зрізу.
- **openraft/axum/llama.cpp/KV** після звірки: без зміни дефолтів.
