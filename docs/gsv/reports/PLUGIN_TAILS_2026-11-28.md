# Plugin tails inventory — 2026-11-28

**Тікет:** `t-1795917500558332600`. **Метод:** `git rev-parse/status -sb/remote -v` по 13
плагінах, наявність і дата `docs/HANDOFF_NEW_SESSION.md` / `NEXT_SESSION_PROMPT.md`,
борд `gsv_tickets` (open/blocked/in_progress). Жодного push, remote, claim чи live-зміни.

## 1. Git-стан плагінів

| Продукт | HEAD | Git | Remote | HANDOFF / NEXT | Open | Blocked |
|---|---|---|---|---|---|---|
| poolAI | `1fb78d485` | clean, main | origin ✅ | **нема / нема** | 2 | 2 |
| LinFS | `19dd53f` | clean, main | origin ✅ | 11-28 / 11-28 | 0 | 0 |
| telenetis | `bc81a69` | clean, main | origin ✅ | 11-17 / 11-16 | 2 | 0 |
| llama-rs | `1b754b4` | clean, master | origin ✅ | 10-15 / **нема** | 0 | 8 |
| rebook | `869bef8` | clean, master | origin ✅ | 10-25 / 10-25 | 1 | 0 |
| ORR_DESKTOP | `337b2b1` | clean, master | origin ✅ | 08-23 / 08-23 | 0 | 0 |
| omniroute | `32b1b08` | clean, release/v3.8.50 | origin ✅ | **нема / нема** | 0 | 0 |
| rusty-engine | `81262f8` | clean, main | origin ✅ | 11-28 / 11-28 | 1 | 3 |
| GSV-WGPU | `9c65f59` | clean, main | **НЕМА** | 11-12 / 11-15 | 0 | 0 |
| sport-forcast | `8ec013c` | clean, main | origin ✅ | 11-28 / 11-28 | 0 | 0 |
| CoreBoard | `a60a446` | clean, main | origin ✅ | 10-11 / 10-11 | 0 | 0 |
| adoreble_wifi | `141ede0` | clean, main | origin ✅ | 11-27 / 11-27 | 0 | 0 |
| mesh-node | `08cf81b` | clean, main | **НЕМА** | **нема / нема** | 0 | 0 |

**Корекція застарілого факту:** попередній інвентар стверджував «llama-rs — локальний коміт
без push». Не відповідає дійсності: `1b754b4` має `## master...origin/master` без ahead,
а тікет ECO-9.9a закритий із нотаткою «pushed to master». Помилка була в інвентарі, не в репо.

## 2. Що реально блокує хвости

| Категорія | Рядки | Чому не береться |
|---|---|---|
| **Owner-рішення** | telenetis token rotate + group reply, ECO-8.4 `:8091`, ECO-9.4 pin, ECO-9.7 Binaryen, ECO-7.7 rebook, GASV-G13 / G19, PH-1206 | потрібне явне go; free lane не має права |
| **CI-only** | poolAI P6.2 (`t-1794882494678007700`) | локальний `test-ci` заборонений RAM/EDR; авторитетний гейт — GitHub Actions |
| **Бракує оракула/даних** | PH-1202 (vision tower) | немає golden-фіксайтів mtmd на диску |
| **Залізо / live-залежність** | llama-rs swarm (Pi мертва, A54 немає), MC-1 / MC-5 (meshes без телефонів), adoreble QR-онбординг, GSV-WGPU bands D…J | environmental, не код |
| **Нема remote** | GSV-WGPU `9c65f59`, mesh-node `08cf81b` | тільки локальні коміти; створення репо — owner gate |

## 3. Документна гігієна (не GSV-смуга)

Відсутні або застарілі HANDOFF/NEXT у: poolAI (нема), omniroute (нема), mesh-node (нема),
ORR (08-23), CoreBoard (10-11), llama-rs (10-15 / нема NEXT), rebook (10-25), telenetis
(11-17/11-16), GSV-WGPU (11-12/11-15). За каноном ці файли належать plugin-дереву;
GSV free lane їх **не редагує** — global-first, локальні правила лишаються в плагіні.
Це не «незавершена справа GSV», а борг plugin-дерева.

## 4. Вердикт

Після C0–C4 і S1–S4 у вільній лінії **не лишилось жодного чистого executable тікета в
плагінах**: усе відкрите й blocked — owner-рішення, CI, оракул або залізо. Подальший
«максимум» — не більше модельного виводу, а конкретні owner-go на `9.4` / `9.7` або
надання даних/заліза для PH-1202 і mesh-хвостів.

## 5. Межі

Не робив: push/remote, живі рестарти, коміти в плагінах, owner-gated claim, RB-*,
`:8091`, жодного quality/image→answer-claim. Усі факти знято 2026-11-28 у MSYS2 bash
і через MCP; після MCP-записів шість прапорців `owner_gated:true` нанесено повторно.
