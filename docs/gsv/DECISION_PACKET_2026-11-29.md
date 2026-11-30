# Owner decision packet — 2026-11-29

**Тікет:** `t-1795932561295846300`. **Призначення:** зробити критичний шлях (owner-рішення)
виконуваним за одну коротку відповідь. Жодне рішення тут не прийнято, жоден owner-gated тікет
не взято. Після go вільна лінія виконує зазначену дію одним тікетом/комітом.

## 1. Рішення, що блокують standardization

| Пункт | Рядок на борді | Потрібне рішення | Варіанти A / B |
|---|---|---|---|
| **9.4 pin** | `t-1795876931344528300` (open, owner-gated) | Який toolchain-канон далі | **A** залишити floating `stable-x86_64-pc-windows-gnu` + `rustup update`; **B** точний `channel = "1.100.1-x86_64-pc-windows-gnu"` у GNU-деревах |
| **9.7 Binaryen** | `t-1795876931763500500` (open, owner-gated) | Чи встановлювати Binaryen у контрольованому середовищі | **A** встановити + `wasm-opt -Oz --enable-simd`, потім Q4_K golden і size/md5; **B** лишити parked (MOD-3 вже був з цієї причини) |

**Факти:** локально 1.100.0, upstream 1.100.1 доступний і виправляє iterator-inference
регресію. `9.6a` (size/md5) уже `done` — передумова для 9.7 виконана.
**Після go:** A/B → per-product re-gate (fmt `--check`, clippy `-D warnings`, cargo test),
один коміт на продукт, push за законом продукту. `RUSTUP_TOOLCHAIN` не експортувати.
**Заборона:** relaxed SIMD globally — ламає біт-ідентичну pack/GGUF parity.

## 2. Рішення, що блокують якість/модель

| Пункт | Стан | Варіанти |
|---|---|---|
| **PH-1202** vision tower | `t-1792860678736698200` open; немає golden-фіксайтів mtmd | **A** owner надає шлях до golden/oracle → TDD-реалізація в rusty-engine; **B** закрити як задокументований gap (структурний код уже є в `81262f8`) |
| **GASV-G19** patch candidate | `t-1795349626351586200` blocked, немає безпечного кандидата за G17 | **A** обрати кандидата + дати доступ до NanoJev/Min canary → staged pack-mint/serve; **B** лишити blocked або закрити deferred |

**Межа:** жодного image→answer чи quality-claim без G13; PH-406/PH-1206 не чіпати.

## 3. Інфраструктура й репо

| Пункт | Стан | Варіанти |
|---|---|---|
| **ECO-8.4 `:8091`** | open, owner-gated; coordinator down | **A** owner дозволяє рестарт через poolAI tooling + перевірка keep-live-матриці; **B** лишити policy-down. Без tunnel/off-box |
| **ECO-7.7 rebook** | open, workspace/books gitignored | **A** лишити ignored (книги — контент); **B** un-ignore per-book `.sh`. RB-* не брати |
| **gsv-wgpu / mesh-node remote** | `9c65f59` / `08cf81b`, `git remote -v` порожній | **A** owner створює `github.com/platinoff/GSV-WGPU` і `…/mesh-node`, далі push локальних HEAD; **B** лишити local-only з явним owner-gate |
| **telenetis keep-live** | `alive:false`, `required:true` | **A** owner рестартує `:9800`; **B** прийняти fail-open (хаб лишається up) |

## 4. Не owner-gated, але потребує пріоритету черги

| Пункт | Що знайдено | Дія |
|---|---|---|
| **ORR CI bump** | `ci.yml`: `checkout@v4`, немає `cache@v6` / `permissions: contents: read` / `concurrency`, clippy без `-D warnings` (звіт `docs/gsv/reports/ORR_CI_PATTERN_AUDIT_2026-11-28.md`) | file on demand за зразком 9.9a; CI-only, локальний heavy build не запускати |
| **P6.2 poolAI** | open, тільки GitHub Actions | черга CI, не локальна RAM/EDR лінія |

## 5. Що вже не потребує рішення

C0–C4 і S1–S4 закриті; живий бінарник перекопійовано (`update_available:false`),
6 owner-gated рядків позначені й видно в UI як badge; борд перезаписується без втрати
невідомих полів завдяки `#[serde(flatten)]`. Подальший прогрес = ці відповіді, а не новий
обсяг модельного виводу.

## 6. Формат відповіді

Достатньо рядка на кшталт: «9.4 = A; 9.7 = B; PH-1202 = A, шлях …; ремоти = A».
Кожен вибраний пункт стає окремим тікетом з одним комітом і доказами.

## 7. Прийняті рішення (2026-11-29, owner через `question`)

- **9.4 = A** — лишаємо floating `stable-x86_64-pc-windows-gnu`; локально виконано
  `rustup update stable-x86_64-pc-windows-gnu` → `rustc/cargo 1.100.1` (було 1.100.0).
  Точний pin у `rust-toolchain.toml` НЕ вводимо; `RUSTUP_TOOLCHAIN` не експортуємо.
- **9.7 = A** — Binaryen встановлено (`pacman -S mingw-w64-ucrt-x86_64-binaryen`,
  `wasm-opt version 133`). Додано `cargo xtask wasm-opt` (post-build `mesh-wasm` → `ui/assets`),
  `-Oz --enable-simd --strip-debug`, без relaxed SIMD. Артефакт: **20 084 B**
  (було 28 035 B), sha256 `96e250bd23e1ad23205db196f7e62d56c99d74d248a431138563870a2b769360`.
  JS fallback і Q4_K native golden без змін; live-застосування — окремий крок `POST /api/update/apply`.
- PH-1202 / G19 / `:8091` / rebook / ремоти / telenetis restart — **рішень не оголошено**,
  рядки лишаються відкритими.
