# Plan — Steady-state convergence bands (2026-11-28)

**Тікет:** `t-1795900851258157600` (data-debug + план). **Область:** docs-only у GSV.
**Метод:** живі MCP-заміри (`gsv_health`, `gsv_disk`, `gsv_keep_live`, `gsv_tickets`,
`gsv_ratio`, `gsv_products`), `cargo xtask products --state`, `cargo xtask sync`, git по
14 репо, read-only аудит канону. Жодного owner-gated рядка не взято.

## 1. Сталий стан (перевірено 2026-11-28)

| Вісь | Факт |
|---|---|
| GSV | HEAD `9779592`, `main...origin/main`, crate `0.249.0`, 61 MCP tool, `version_lag=false`, **`update_available=true`** |
| Причина `update_available` | `pending_rebuild()` (найновіший `src/` mtime > mtime бінарника), а не версія — версію для багфіксу не bump-или |
| Борд | 1000 рядків: 968 `done`, 9 `open`, 16 `blocked`, 4 `cancelled`, 2 `skipped`, 1 `in_progress`; 6 open-рядків мають `owner_gated:true` у файлі |
| Продукти | 14 registered, усі clean за `products --state`; remote **нема** лише в `gsv-wgpu` (`9c65f59`) і `mesh-node` (`08cf81b`) |
| HEAD плагінів | poolAI `1fb78d485` · LinFS `19dd53f` · telenetis `bc81a69` · llama-rs `1b754b4` · rusty-engine `81262f8` · omniroute `32b1b08` · sport-forcast `8ec013c` · adoreble_wifi `141ede0` · rebook `869bef8` · ORR `337b2b1` · CoreBoard `a60a446` |
| Keep-live | `gsv` alive; telenetis / llama-rs / rusty / omniroute **down**; omniroute `policy-down` (fail-open, не піднімати) |
| Ресурси | S: 41 GiB вільно, `target/` 18 GiB; ratio **99.68%** (stretch-96 green) |
| Vision | rev **516**, 1261 nodes / 562 edges / 12 feed, next **PH-S3139**, drift `ok` |

Відтворюваний баг інфраструктури: живі бінарники `target/live` старіші за вихідний код,
тож MCP-запис борду (`claim`/`done`/`next`) перезаписує `tickets.jsonl` **без** поля
`owner_gated`. Поля треба наносити після останнього MCP-запису, перед комітом.
Логіка вже виправлена в `9779592` і покрита TDD-тестом; жива поведінка зміниться лише
після `cargo xtask live` + рестарту процесів.

## 2. Data-debug: застарілий канон (file:line → факт)

| Ствердження | Де | Живий факт |
|---|---|---|
| GSV `0bea4e2` | `HANDOFF_NEW_SESSION.md:3`, `NEXT_SESSION_PROMPT.md:4` | `9779592` (+9 комітів ECO-9.x) |
| rusty `bc236ac` / LinFS `33f96d2` / sport `0b29c1c` | `HANDOFF_NEW_SESSION.md:3` | `81262f8` / `19dd53f` / `8ec013c` |
| poolAI `52eb60dbd`, omniroute `82e6fcf` | `HANDOFF_NEW_SESSION.md:14` | `1fb78d485`, `32b1b08` |
| crate `0.244.0`, band 244 | `MEMORY.md:11`, `NEXT:38`, `GSV_TECH_ROADMAP.md:2303-2315` | `Cargo.toml` = `0.249.0` |
| next `PH-S3129` | `GSV_TECH_ROADMAP.md:2364,2366`, `FUNCTION_MANAGEMENT.md:102` | `PH-S3139` (`manifest.json`, `extensions.json`) |
| `telenetis up` | `HANDOFF_NEW_SESSION.md:80` | `alive:false`, `required:true` |
| PH-1202 `in_progress` | `HANDOFF_NEW_SESSION.md:7` | `open` (lease `02d6b00` закінчився) |
| G19 `open` | `HANDOFF_NEW_SESSION.md:3` | `blocked` |
| PH-406 owner-gated | `HANDOFF_NEW_SESSION.md:7` | `done`; blocked — PH-1206 |

Найнебезпечніші: HEAD-и (duplicate work), версія (зламає `bump`/`fingerprint`/`version_lag`),
розбіжна черга PH-S, хибний `telenetis up` для S0, і PH-1202 `in_progress` для повторного claim.

## 3. Як я читаю екосистему (агент POV)

1. **Три шари, не плоский список проєктів.** Ядро — GSV (kit + хаб + дошка); 13 плагінів —
   portable plugin-дерева з власним git/`target/`; третій шар — research/plan-документи. Саме
   третій шар накопичує ентропію: він виглядає як прогрес, але не має коміту з `done`.
2. **Атом прогресу — не документ і не «робота», а закритий тікет.** Дошка = A2A-координатор,
   git = черга злиття. `998→1000` рядків із 968 `done` означає, що механіка здорова;
   хвороба — у розмноженні «початих» артефактів без фінішу.
3. **Owner-gate — це критичний шлях, а не перешкода.** 6 із 9 open-рядків чекають рішення,
   не код. Планувати треба від рішень, а не від бажань моделі «щось зробити».
4. **Слабка ланка — live/source lockstep.** `version_lag` не бачить багфіксів без bump;
   `pending_rebuild` бачить, але лише як прапорець. Поки немає безпечного apply, будь-який
   «живий» висновок треба позначати як знятий до/після рекопіювання.
5. **Модель має бути обмежена механікою, не обіцянкою.** Тому `owner_gated` — поле в коді,
   а не фраза в HANDOFF: борд фізично не дає free-lane взяти чужe рішення.

## 4. Бенди (порядок виконання)

Кожен бенд = **один тікет = один продукт = один коміт** (push — за законом продукту).
Хвиля C вже почалася: C0 = цей data-debug + план.

| Бенд | Продукт | Обсяг | Гейт | Owner? |
|---|---|---|---|---|
| **C0** ✅ | gsv | data-debug + цей план | `git diff --check`, `xtask sync`, один docs-коміт | ні |
| **C1** | gsv | Звірити HANDOFF/NEXT/MEMORY/ROADMAP/FM з table §2: HEAD, версію, next PH-S, telenetis, PH-1202/G19/PH-406. Historical archives не переписувати | `git diff --check`, `xtask sync`, loc-audit | ні |
| **C2** | gsv | Expose `owner_gated` у wire карточки `/api/tickets` і UI (щоб борд показував *чому* рядок не беруть), з unit-тестом; після — `cargo xtask live` + рестарт у owner-вікно | fmt, clippy `-D warnings`, cargo test, sync | рестарт — owner |
| **C3** | gsv | Read-only runbook живого lockstep: `pending_rebuild` vs `version_lag`, точні команди рекопіювання, правило «живий факт = після рестарту». Без auto-apply | docs-only, diff-check | ні |
| **C4a** | llama-rs | локальний коміт `1b754b4` → push + закрити ECO-8.2 (або чесно залишити blocked з причиною MTP `GGML_ASSERT eh_proj`) | fmt/clippy/check; push | bump — owner |
| **C4b** | gsv-wgpu / mesh-node | Інвентар bands D…J і локальних комітів; remote **не створювати** | docs-only у GSV | remote — owner |
| **C4c** | telenetis / adoreble_wifi | T23.1/T26.1/T32.1 і QR-онбординг пірів — тільки з живими телефонами; без них чесно `blocked` | live-перевірка | телефони — owner |
| **C5** | owner | ECO-9.4 pin, ECO-9.7 Binaryen, `:8091`, rebook RB-*, PH-1202 oracle, G19, PH-1206 | рішення власника, не планується | **так** |

**Звірка 2026-12-01:** **C1 ✅** (MEMORY plugin HEADs/disk звірено з `products --state`),
**C2 ✅** (wire/UI `owner_gated` присутній живо — перевірено `GET /api/tickets`),
**C3 ✅** (`docs/gsv/GSV_LIVE_LOCKSTEP_RUNBOOK.md`),
**C4b ✅** (`docs/gsv/FORWARD_PLUGIN_LOCAL_COMMITS_INVENTORY.md`; remote **не** створювався),
C4a — HEAD `08079424` уже запушено, MTP-блок ECO-8.2 лишається; C4c — без живих телефонів;
C5 — owner. Кожен виконаний бенд = окремий тікет і коміт у GSV.

## 5. Definition of done (кожен бенд)

- `gsv_tickets_done` з evidence: команди + exit codes, змінені файли, HEAD, artifact hash якщо wasm.
- Один коміт із trailers `Gsv-Actor`/`Gsv-Ide`/`Gsv-Model`; `git status` чистий; push де дозволено.
- Після MCP-записів — повторно нанести `owner_gated:true` на 6 рядків **до** коміту.
- Жодного quality/image→answer-claim, G13/PH-406/PH-1206 не чіпати, RB-* не брати.

## 6. Явно поза межею

Нові research-документи без `done`, `:8091`, tunnel/User-scope MCP, token rotate, реbook
книжки, `git add -A`, два cargo на один `target/`, і будь-який «живий» висновок без
позначення часу зняття.
