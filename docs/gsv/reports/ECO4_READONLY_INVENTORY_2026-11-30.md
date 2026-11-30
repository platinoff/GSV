# ECO-4a — read-only hygiene inventory (2026-11-30)

**Тікет:** `t-1796027647990820400` (split відкритого ECO-4 `t-1793795030452014000`).
**Межа:** read-only. Жодного видалення, переміщення, `git push`, retirement toolchain чи зміни remote.
Джерела: `cargo xtask products --state`, `git -C … status/remote/stash list`, `du`, `df`, `rustup toolchain list`.

## 1. Незареєстровані дерева (owner-review, без дій)

| Шлях | Стан | Розмір | Рішення |
|---|---|---|---|
| `S:/rust/freebeat.ai` | git, `## main`, **remote відсутній** | 30 MB | залишити як є; якщо цінне — окремий owner-remote (як GSV-WGPU/mesh-node) |
| `S:/rust/platinoff-profile` | git, `main...origin/main` → `github.com/platinoff/platinoff.git` | 2.4 MB | залишити; не реєструвати в PRODUCTS.md без owner |
| `S:/rust/reebeat.ai` | **не git-репо**, порожня тека | 0 | informational |
| `S:/rust/Tokenomica` | **не git-репо** | 354 KB | informational |
| `S:/rust/poolAI_concept.txt` | звичайний файл (41 KB, 2026-06-13) | 44 KB | залишити на місці; перенесення/архівація — owner |
| `S:/rust/freebeat.ai` великі медіа | `*.mp4` у `.gitignore` (перевірено 2026-11-29) | — | tracked-файлів немає; не чіпати |

## 2. Git-стан зареєстрованих проєктів

`cargo xtask products --state` (2026-11-30): **16 рядків, усі `dirty=0`, ahead/behind відсутні**.
Пуш подужено тільки на remote-репо; `gsv-wgpu` (`6400b01`) і `mesh-node` (`d11c330`) — локальні
коміти без remote (owner-рішення A зафіксоване 2026-11-30: створити GitHub-репо — за owner).

Stashes: GSV `0`, poolAI `0` (вибірково; решта репо не перевірялись — обмежений read-only обсяг).

## 3. Disk / toolchain (інформація для owner, без змін)

| Ресурс | Стан |
|---|---|
| `S:` | 170 GB size / 144 GB used / **27 GB free (85 %)** |
| `C:` | 245 GB size / 233 GB used / **12 GB free (96 %)** |
| Toolchains | `stable-x86_64-pc-windows-gnu` **1.010 GB** (active, 1.100.1) · `stable-x86_64-pc-windows-msvc` **773 MB** |
| `target/` GSV | ~18 GB; `data/*` і `target/live/` не чіпатимем |
| `C:` `.rustup` historical 9.4 GB (запис ECO-4 від 2026-11-04) | заразactive toolchains ~1.8 GB; точний розбір кешу не робився |

**Рекомендація (не виконано):** не видаляти toolchains і не переносити `RUSTUP_HOME`/`CARGO_HOME`
без явного owner-кроку; `C:` має лише 12 GB — пріоритет при build-навантаженні — CI, не локальні release-LTO збірки.

## 4. Що НЕ зроблено (owner/ECO-4 лишається open)

- Видалення junk/кешів, retirement старих toolchain, `git gc`, `cargo clean`.
- Створення GitHub-репо `GSV-WGPU`/`mesh-node` (команди підготовлені в DECISION_PACKET_2026-11-30).
- Зміна `.gitignore` rebook (рішення B), рестарт `:8091`/`:20128`, реєстрація незареєстрованих тек.

## 5. Висновок

Акційних знахідок у межах read-only немає: усі 14 registered репо чисті, секретів у tracked-файлах
не знайдено (попередня звірка 2026-11-29), kit у плагіни не скопійовано. ECO-4 лишається `open`
для owner-рішень з розділів 1–4; цей звіт закриває лише інвентар.
