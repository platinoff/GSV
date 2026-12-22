# Звіт: тести й швидкості по екосистемі, 2026-12-22

**Сесія:** SubQ Savant 1.4 Free (OpenCode) під Windows, MSYS2 bash.
**Мета:** прогнати власні тести/гейти кожного дерева, зібрати повну таблицю швидкостей, зафіксувати ботлнеки, дослідити причини.
**Середовище:** rustc/cargo **1.100.1** (windows-gnu), `RUST_TEST_THREADS=2`, прогони **послідовні** (один за один, без паралельних cargo на спільних ресурсах).
**Диск:** на старті S: був заповнений на 100% (вільно 23 MB) → `cargo xtask disk --clean` (GSV target 44 GiB → 8.8 GiB, `target/live` збережено) → вільно 31 GiB; під час прогону впало до ~12 GiB, після чистки `debug/incremental` — 13.8 GiB.

## 1. Повна таблиця прогонів

| Дерево | Команда | Результат | Час | Тести |
|---|---|---|---|---|
| GSV | `cargo xtask gate` | PASS | **893 s** (gate 718.7) | 1261 passed, 11 ignored |
| poolAI | `cargo gate` | PASS | **232 s** (gate 222.4) | 647 passed, 1 ignored |
| telenetis | `cargo xtask gate` | PASS | **71 s** (gate 62.9) | 336 passed |
| gsv-fruttyfly | `cargo xtask gate` | PASS | **71 s** (gate 64.0) | 249 passed |
| rebook | `cargo xtask gate` | PASS | **63 s** (gate 54.4) | 172 passed |
| rusty-engine | `cargo xtask gate` | PASS | **56 s** (gate 48.6) | 416 passed, 47 ignored |
| ORR_DESKTOP | `cargo xtask gate` | PASS | **50 s** (gate 42.9) | 34 passed, 2 ignored |
| adoreble_wifi | `cargo xtask gate` (gnu-лейн) | PASS | **45 s** (gate 41.5) | 34 passed |
| LinFS | `cargo xtask gate` | PASS | **44 s** (gate 38.3) | 58 passed |
| llama-rs | `cargo xtask gate` | PASS | **43 s** (gate 39.1) | 79 passed |
| omniroute (Rust workspace) | `cargo test --workspace` (gnu-лейн) | PASS | **30 s** | 98 passed |
| CoreBoard_Labs_shop | `cargo test` | PASS | **10 s** | 526 passed |
| sport-forcast | `cargo test` | PASS | **8 s** | 43 passed |

Разом: **~27 хв** послідовного часу, **3979 тестів passed, 0 failed** (плюс 61 ignored).

**Не запускались (чесно, з причиною):**
- `mesh-node`, `GSV-WGPU` — owner-gate дерева без target/, «не чіпати» за каноном сесії.
- `platinoff-profile` — не Rust-проєкт (немає Cargo.toml).

## 2. Дві відмови й їхній корінь

Перший прогін adoreble_wifi та omniroute-Rust упав за 3–5 s на лінкуванні:

```
error: linking with `link.exe` failed: exit code: 1
= note: link: missing operand after '\377\376'
```

**Корінь:** обидва дерева пінять `channel = "stable"` (host-agnostic, свідомо для msvc-CI), а на цій машині stable-хост = `x86_64-pc-windows-msvc`. У MSYS2 PATH `/usr/bin` стоїть перед MSVC-інструментами, тому cargo викликає coreutils `link.exe` замість MSVC-лінкера. Це відомий клас проблеми (rust-lang/cargo#3687, ilammy/msvc-dev-cmd#25, форуми MSYS2).
**Перевірка:** повторний прогін у gnu-лейні (`RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu`, без зміни файлів репо) — обидва зелені: adoreble 41.5 s, omniroute 30 s. Тобто це не дефект тестів і не ботлнек коду.

## 3. Ботлнеки (зафіксовано)

1. **GSV test 588.4 s** — найбільший блок усього звіту:
   - lib-unittests **168.8 s**
   - `gsv_grid_contracts` **66.8 s**
   - `gsv_eco_check_contracts` **49.7 s**
   - решта контрактів ≤ 7.6 s кожен.
   Сума виконання тестових бінарників менша за 588 s: різниця — компіляція/лінк (прогін після `disk --clean`, тобто холодний). Повторний теплий прогін буде швидшим.
2. **GSV clippy 104.6 s** — повний `--all-targets` після чистки.
3. **poolAI test 121.9 s** (lib 51.0 s + компіляція) і clippy 62.1 s; повний `test-ci` лишається CI-only за політикою власника.
4. **Диск** був справжнім блокером сесії (S: 100%); після чистки запас ~14 GiB, кожен гейт його з'їдає.
5. Другорядні: deny стабільно ~20–23 s у кожному дереві (мережа/ліцензії), fmt 3–6 s.

## 4. Ресерч і рекомендації

- **MSVC/MSYS link.exe:** не «лікувати» репо зміною піна без слова власника (їхній CI на msvc). Для локальних прогонів на цій машині явно ставити `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu` (як зроблено у перегоні). Альтернатива для msvc-лейну: підняти шлях MSVC-лінкера вище `/usr/bin` у PATH.
- **Диск:** тримати ≥12 GiB; регулярний `cargo xtask disk --clean` (зберігає `target/live`) і чистка `target/debug/incremental` інших дерев після прогонів.
- **GSV 588 s:** найбільші точки вже відомі (lib 169 s, grid 67 s, eco 50 s) — наступний крок для прискорення це виміряти теплий прогін і розглянути `--test-threads` та цільові фільтри для циклу розробки; повний прогін лишається гейтом.
- **llama-rs / telenetis / mesh:** теплі прогони швидкі; холодна компіляція домінує, не тести.

## 5. Оновлення бенчмарків GSV

`cargo xtask record-speed` → `record-rust` → `sync` (виконано 2026-12-22, 19:16–19:17Z):

- `docs/vision/speed_index.json`: **test 328.0 s**, ok=true (було 696 s від 2026-12-04).
- `docs/vision/rust_diagnostics.json`: **0 warnings / 0 errors** (було 36 warnings від 2026-12-12).
- `sync`: revision 516, 1261 nodes, 562 edges, 12 feed items, next PH-S3139.

Уточнення про умови: gate у розділі 1 міряв холодніший стан (після `disk --clean`): test-крок 588 s. `record-speed` міряв одразу повторно, теплим: 328 s. Обидва числа чесні, але це різні умови — порівнювати з 696 s треба з цим застереженням.
