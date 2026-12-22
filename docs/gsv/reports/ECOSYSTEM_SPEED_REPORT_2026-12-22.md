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

**Спочатку не запускались, потім власник дав слово (pass 2, розділ 6):** `mesh-node` і `GSV-WGPU` (owner-gate дерева без target).
**Досі не запускалось:** `platinoff-profile` — не Rust-проєкт (лише README + assets, немає Cargo.toml). `omniroute` TS-частина — npm/Node на цій машині за каноном не встановлений, її CI авторитет; виміряно лише Rust-workspace.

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

## 6. Другий прохід (owner-gate дерева + бенчмарки)

Після слова власника прогнано раніше пропущені дерева і GSV-бенч:

| Дерево | Команда | Результат | Час |
|---|---|---|---|
| mesh-node | `cargo test` (gnu-лейн) | **PASS** | **43 s** |
| GSV-WGPU | `cargo test` (gnu-пін) | **FAIL — UB-баг, не інфраструктура** | 80 s |
| GSV | `cargo bench --bench gsv_dev` | PASS | 278 s разом зі збіркою (4m26s compile) |

**GSV-WGPU:** `dispatch::tests::g3_dispatch_reaches_compute_lane` панікує на UB-перевірці
`ptr::copy_nonoverlapping` (alignment/overlap/non-null) → non-unwinding panic → abort
`0xc0000409` (STATUS_STACK_BUFFER_OVERRUN). Це справжній дефект у безпечній на вигляд
обгортці. Дерево owner-gate: код не чіпався, лише зафіксовано тут. Решта 20 тестів
до нього пройшли.

### GSV micro-bench (`gsv_dev`, std Instant, 20 кейсів)

| Кейс | Середнє |
|---|---|
| `mds_report` | **415 ms/iter** (8) |
| `solo_walk_mds` | **37.8 ms/iter** (8) |
| `products_tsv` | **20.5 ms/iter** (8) |
| `session_walk_abrakadabra` | 18.5 ms/iter (4) |
| `tickets_create_claim_done` | 4.12 ms/iter (64) |
| `scenario_band_create` | 2.93 ms/iter (16) |
| `weights_matvec_reference` | 1.62 ms/iter (8) |
| `mod5_coalesced_vs_naive_ranges` | 1.00 ms/iter (200) |
| `tickets_next_action` | 696 µs/iter (10 000) |
| `tickets_list` | 308 µs/iter (64) |
| `disk_report` | 39.4 µs/iter (16) |
| `hook_roadmap_band` | 7.5 µs/iter (16) |
| `telegram_envelope` | 2.5 µs/iter |
| `telegram_enqueue_sync` | 1.08 µs/iter |
| `telegram_classify_inbound` | 612 ns/iter |
| `telegram_parse_ticket` | 399 ns/iter |
| `hook_parse_phrase` | 477 ns/iter |
| `pick_assignee_solo/squad` | 2 ns/iter |

Два A/B-сигнали всередині бенчу:
- **MOD-1:** Belady misses=23 проти LRU=32 → 9 уникнених передач експерта: механізм варто тримати.
- **MOD-5:** coalesced 1.98 ms проти naive 0.23 ms (**ratio 0.12×**) → coalescer ~8× повільніший на цьому паттерні; це підтверджує попереднє рішення не вмикати його (не wiring).

### Ботлнеки-кандидати для оптимізації (з нових даних)

1. `mds_report` 415 ms/iter і `solo_walk_mds` 37.8 ms/iter — головні повільні місця бенчу (repeated FS scan + board walk).
2. `products_tsv` 20.5 ms/iter — сканує дерево продуктів на кожен виклик.
3. GSV test-сюїти: lib 168.8 s · `gsv_grid_contracts` 66.8 s · `gsv_eco_check_contracts` 49.7 s.
4. GSV-WGPU UB-баг (owner-gate, чекає слова власника).
5. Диск: тримати ≥12 GiB, чистка `incremental` по деревах.
