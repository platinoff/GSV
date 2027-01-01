# План-хендсофф екосистеми — 2027-01-01 (вечір)

**Статус:** активна черга для наступної сесії. Продовжує
[`PLAN_NEXT_BANDS_2026-12-29.md`](PLAN_NEXT_BANDS_2026-12-29.md) (його P1–P4
тікети лишаються в силі); цей документ фіксує зріз 01-01, свіжий вебресерч і
нові proxifyre-банди 36–37. Одна банда = один продукт = один тікет = один
коміт + push + gate цифрами. RS27-5 не перевідкривається. Owner-gate рядки
без слова власника не чіпаються.

Пов'язаний борт-тікет плану: `t-1798597728998298500` (PLAN-12-30).

> **Оновлення пізньої сесії 2027-01-01 (OpenCode / Crux-Alpha): B0 і B1 — done.**
> B0: Rust **1.101.0**, GSV gate **1272/0/11** + proxifyre **56/0**, диск **32G**;
> коміт `0320b00`. B1: T3-аудит **10/10**, звіт
> [`reports/T3_NEXTEST_SCCACHE_AUDIT_2027-01-01.md`](reports/T3_NEXTEST_SCCACHE_AUDIT_2027-01-01.md).
> **B4 уже закрито** раніше: інвентар —
> [`WGPU_31_MIGRATION_INVENTORY_2026-12-29.md`](WGPU_31_MIGRATION_INVENTORY_2026-12-29.md)
> (коміт `1c40a1e`, `fm_ref t11-wgpu31-inventory`); рядок B4 нижче — застарілий дублікат,
> роботу не повторювати. Наступна черга: **B2** (Rattle/Blood Kani) → **B3** (Rig/Blaze watch)
> → proxifyre **B5/B6**; owner-gate рядки без змін.

---

## 1. Сталевий стан (знято 2027-01-01 ~08:10, MSYS2)

### Продукти (git slice)

| Продукт | HEAD | dirty | Примітка |
|---|---|---:|---|
| GSV | `1cd66cc` (зріз 08:10: `d7eb8e2`) | 3 (owner/борд) | dirty лише `docs/gsv/tickets.jsonl` (борд), `gsv.code-workspace`, untracked `query` — **не стейджити**; пізня сесія додала plan-коміти `e2faa6b`+`1cd66cc` |
| proxifyre | `14fd439` | 0 | 35 банд PROX-CANON-1..35; **без remote**; gate 48 lib tests, ratio 95.59% |
| poolAI | `bc6a0231d` | 1 (owner `.gitignore`) | T3 nextest/sccache коміт 12-29; візуальні baseline owner-gate |
| LinFS | `188d29c` | 0 | T3 12-29 |
| telenetis | `bb053d5` | 0 | T3 12-29; 2 owner-gate тікети (token, group reply) |
| llama-rs | `38e8b66` | 1 (owner `vendor/`) | T3 12-29 |
| rebook | `2b43975` | 0 | T3 12-29; RB-книги лише локально |
| ORR_DESKTOP | `bffe38a` | 0 | T3 12-29 |
| rusty-engine | `0a485cb` | 0 | T3 12-29 |
| gsv-fruttyfly | `c557fbd` | 0 | T3 12-29 |
| adoreble_wifi | `b87703d` | 0 | T3 12-29 |

Ahead/behind 0 до upstream у всіх з remote.

### Інфра/живі сервіси

- **Диск S:** 170G / used 150G / **free 20G (89%)** — вище підлоги 12G, але
  після 28–29G на 12-29 proxifyre-збірки з'їли запас; першою бандаю — S0 clean.
- **Rust (Windows MSYS):** `rustc/cargo 1.100.1` (2026-11-25), active
  `stable-x86_64-pc-windows-gnu`; стабільний маніфест
  `channel-rust-stable.toml` датований **2026-12-24** (у нь версія 1.102.x;
  рядок у curl/грепі рендерився обрізано — перевірити через `rustup`).
  Тобто локальний тулчейн **відстає**; CI на floating-pin уже на новішому.
- **GSV live `:9999`:** відповідає, `disk_ok:true, free_mb≈20343`; збірка
  стара (12-22), код GSV після `65bd158` — лише docs-коміти, тому
  функціонально хаб не відстає; swap після візуальної перевірки власником.
- **proxifyre `:9788`:** live release band 35, health ok; HKCU Run
  `ProxifyreRust` (control-plane автостарт, env 30/12/prune=1);
  `data/proxies.json` ~291 кандидат (47 online на момент зрізу).
- **ProxiFyreService:** на момент зрізу **STOPPED** (власник протестував
  Disconnect о 08:05). Останній сконфігурований апстрім — London
  `134.209.29.120:1080` (TCP/IPv4); до того NY `192.255.239.135:1080`,
  baseline NL `145.220.227.18:8080`. Увімкнення — кнопка
  **Apply & connect ProxiFyre** (UAC) або
  `target/service-verify/service_ctl.exe start-owner`.

---

## 2. Вебресерч (знято 2027-01-01, API/джерела)

| Компонент | Стан/версія | Джерело |
|---|---|---|
| cargo-nextest | latest **0.9.155**; безпековий floor **0.9.150** (RUSTSEC-2026-0412) | https://crates.io/api/v1/crates/cargo-nextest · GHSA-vc25-qg58-w57c |
| cargo-deny | latest **0.22.3** (пін у GSV/proxifyre актуальний) | https://crates.io/api/v1/crates/cargo-deny |
| wgpu | latest **31.0.1** (31 breaking: прибрано `parking_lot` feature тощо) | https://crates.io/api/v1/crates/wgpu · gfx-rs/wgpu CHANGELOG |
| Topcoat | latest **0.12.1** — пін `=0.12.1` актуальний, оновлення нема | https://crates.io/api/v1/crates/topcoat |
| axum | latest **0.8.9**; GSV/poolAI/telenetis уже на 0.8.9; **proxifyre 0.7.9** | https://crates.io/api/v1/crates/axum + Cargo.lock |
| Kani | latest **0.69.0** (2026-12-22); готові бандли лише Linux/macOS, Windows — збірка з сорсів | https://github.com/model-checking/kani/releases/tag/kani-0.69.0 |
| sccache | floor **0.23.0** (security GHSA-cq5h-xgh7-v798 / GHSA-gr75-9mh4-3p26); у репо не встановлюється | https://github.com/mozilla/sccache/releases/tag/v0.23.0 |
| ProxiFyre | latest **v2.13.1** (2026-12-27, два GUI-fix; schema конфіга без змін) — встановлена саме 2.13.1 | https://github.com/wiresock/proxifyre/releases/latest |
| SOCKS5-джерела | реєстр proxifyre оновлено до **11** 01-01: proxy-free видалено (429, 10/день), додано proxy-monster (~15 хв) + FusionProxies (~30 хв); mzyui 3.69 MB/197k — важкий для 30-хв циклу | [`../../proxifyre/docs/RESEARCH_PROXY_AUTOFETCH_2027-01-01.md`](../../../proxifyre/docs/RESEARCH_PROXY_AUTOFETCH_2027-01-01.md) |

---

## 3. Черга банд наступної сесії (по порядку)

### B0 · S0: диск + дрейф тулчейну (тікет P4 `t-1798597737836915700`)
Продукт: GSV (інфра для всіх). Кроки:
1. `df -h /s`; якщо <12G — `cargo xtask disk --clean`, точково
   `target/debug/{build,incremental,examples,.fingerprint,tmp}` у великих
   репо (GSV, poolAI, proxifyre); **не чіпати `target/live/`**.
2. `rustup toolchain list`; оновити активний
   `stable-x86_64-pc-windows-gnu` (`rustup update stable-x86_64-pc-windows-gnu`),
   зафіксувати нову `rustc --version` (очікувано 1.102.x; не експортувати
   `RUSTUP_TOOLCHAIN` — пін у `rust-toolchain.toml`).
3. Перегнати швидкі гейти на GSV (`cargo xtask gate`, якщо час — повний) і
   proxifyre (`bash target/gate.sh`); якщо новий rustc ламає — зафіксувати
   першу помилку окремим тікетом, не послаблювати гейт.
4. Evidence у тікет: до/після disk, версії, gate totals, commit лише якщо
   змінились файли (інакше тікет done з evidence без коміту).

> **✅ B0 виконано (пізня сесія 2027-01-01, OpenCode / Crux-Alpha).**
> - **Диск:** 20G free (89%) → **32G free (82%)** після точкового чищення
>   `target/debug/{build,incremental,examples}` + `target/tmp` у GSV/poolAI/proxifyre
>   (GSV через `gsv-xtask disk --clean`: target 17.8→10.8 GiB, `kept_live=true`;
>   `target/live` не торканий, живий хаб PID 6576).
> - **Тулчейн:** `rustc/cargo/clippy/rustfmt 1.100.1` → **1.101.0** (маніфест
>   2026-12-24; прикидка плану «1.102.x» не справдилась — `rustup` показав 1.101.0);
>   `RUSTUP_TOOLCHAIN` не експортовано, пін floating `stable-gnu`; таргети
>   wasm32/linux-gnu збережені. Усі 11 HEAD таблиці перезвірені з живим git.
> - **GSV gate** (`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 cargo xtask gate`):
>   **PASS 805.4 s** — fmt 5.4 · ratio 0.2 (**99.27%**, rust 90163 / product 90826,
>   stretch-96) · deny 30.7 (windows+linux графи err 0/0/0; warn lic 1 · ban 26 · adv 0)
>   · clippy 185.6 (0 warnings під `-D warnings`, нових лінтів 1.101) · test 583.4 —
>   **1272 passed / 0 failed / 11 ignored** (lib 663 + integration 609).
> - **proxifyre gate** (`bash target/gate.sh`, той самий тулчейн): **GATE OK** —
>   fmt · clippy `-D warnings` (2m49s) · test **56 passed / 0 failed** (48 lib +
>   5 canon + 2 loc-audit + 1 api) · loc ratio **95.59%** (rust 4463 / product 4669)
>   · `--no-default-features` check PASS.
> - **Записи:** `record-rust` оновив `docs/vision/rust_diagnostics.json`
>   (warnings=0 errors=0, head `1cd66cc`, history 32); `record-speed --skip-run`
>   лише надрукував індекс (без дифу); `sync` — no-op (rev 516, next PH-S3139).
> - **Чесні нюанси:** локальний `cargo-deny` **0.20.2** проти канон-піна **0.22.3**
>   (gate deny PASS; але 0.22-специфічний `unsound` scope може бути неактивний —
>   вирівняти `cargo install cargo-deny --version 0.22.3 --locked`); nextest-бінарник
>   локально не встановлений (працює конфіг-підлога 0.9.150 + contract test).
> - **Диск після гейта (важливо наступній сесії):** холодний gate (clippy + test +
>   `record-rust` + повторні контракт-прогони) відростив `target/debug/build` до **23G**
>   (GSV target 10.8→**35G**) і впустив вільне місце до **9.4G (<12G, хаб показав
>   `disk_ok:false`)**; proxifyre додав ще ~2.1G. Після завершення всіх перевірок
>   повторно запущено `gsv-xtask disk --clean` (+ той самий cache-clean у proxifyre):
>   GSV target **35→10G**, вільно **9.4→32G**, хаб знову `disk_ok:true` (31 GiB).
>   Висновок: після холодного гейта на цьому боксі чисти `target/debug/{build,incremental}`
>   ще раз; `target/live` і `target/release` не чіпати.

### B1 · P3: T3 ecosystem audit 10/10 (тікет `t-1798597737735315200`)
Реалізація вже в комітах 12-29 у 9 продуктах (див. таблицю). Аудит без
нових змін за замовчуванням:
- у кожному з 9 репо перевірити `.config/nextest.toml`
  (`nextest-version = "0.9.150"`) і SECURITY-нотатку про RUSTSEC-2026-0412 +
  sccache floor 0.23.0;
- зібрати таблицю `product · commit · nextest pin · security note`;
- якщо десь пропуск — окрема маленька банда в тому репо з gate;
- nextest 0.9.155 — лише спостереження: безпековий floor уже 0.9.150,
  масовий bump піна без нової вразливості не робити;
- закрити тікет evidence-таблицею.

> **✅ B1 виконано (та сама пізня сесія).** Аудит **10/10** — повна таблиця
> `product · HEAD · pin-коміт · nextest pin · SECURITY note`, живі версії та
> чесні межі: окремий звіт
> [`reports/T3_NEXTEST_SCCACHE_AUDIT_2027-01-01.md`](reports/T3_NEXTEST_SCCACHE_AUDIT_2027-01-01.md).
> Коротко: усі 10 репо (GSV + 9) мають закомічений `nextest-version = "0.9.150"`
> і SECURITY-нотатку RUSTSEC-2026-0412 + sccache 0.23.0; обидва файли чисті
> (`git status -- .config/nextest.toml SECURITY.md` = 0). Floor лишається
> **0.9.150** (latest 0.9.155 — без нового advisory; масовий bump не робимо).
> Знайдено лише прогалину **proxifyre** (пін `ae90c56` є, SECURITY-нотатки нема)
> — винести в окрему proxifyre-доку / B5-B6 банду, не мішати в GSV-коміт.

### B2 · P1: Rattle/Blood proof band 2 (тікет `t-1798597737532242700`, GSV)
Чистa функція планування шардів (`shard_range`/`weights_shard_range`) +
контракти `requires/ensures` + Kani harness під `#[cfg(kani)]` +
детерміновані property-тести в звичайному `cargo test`. Дизайн і межі —
[`RATTLE_BLOOD_PROOF_PROTOTYPE_2026-12-28.md`](RATTLE_BLOOD_PROOF_PROTOTYPE_2026-12-28.md).
Чесна межа Windows: Kani 0.69 без готового Windows-бандла — harness
перевіряється на Linux (CI/VM), на Windows зелені property-тести; у PR/коміті
це явно написати. Gate цифрами + один коміт.

### B3 · P2: Rig/Blaze watch refresh (тікет `t-1798597737638113100`, GSV docs)
Живий речек `crates.io/api/v1/crates/rig-core` (або `rig`) і
`github.com/.../blaze` releases. Останні за попереднім зрізом: Rig
0.47.2 stable / 0.48.0-rc.3; Blaze v0.20261222.0 (Windows-артефакту нема,
лише aarch64 mac/linux). Оновити
[`GSV_RUST_STANDARDS_2027.md`](GSV_RUST_STANDARDS_2027.md) рядок дати/версій
і тригери перевідкриття; RS27-5 (Rig defer, Blaze defer/blocked) не
перевідкривати без факту Windows-артефакту або stable 1.0 Rig.

### B4 · T11: wgpu 31 inventory (тікет `t-1798592551970110900`, GSV docs)
Інвентар без міграції: wgpu 31.0.1 latest; crate `wgpu="30", features=["noop"]`
є лише в owner-gated **GSV-WGPU** (без remote); у доступних 10 продуктах
crate-залежності нема; телефони — браузерний WebGPU. Оновити
[`WGPU_NODE_FORMAT_2026-12-19.md`](WGPU_NODE_FORMAT_2026-12-19.md) /
roadmap нотаткою про 31.0.1 і закрити тікет як docs-інвентар. Міграція
GSV-WGPU 30→31 — окремий owner-gated тікет.

### B5 · PROX-CANON-36: async Apply + interception status (тікет `t-1798808165134856400`, proxifyre)
Проблема зафіксована на живому прогоні 01-01: UAC схвалили через години,
HTTP-полінг 180 c уже помер, але елеватований процес завершився ок і записав
`ctl-result.json`. Реалізація:
- `POST /api/interception/apply|stop` → одразу `202 {pending:true}` після
  запуску елевації (без довгого полінгу);
- `GET /api/interception/status` → `detect_proxifyre()` + останній
  `data/service/ctl-result.json` + цільовий endpoint;
- UI: після кліку опитувати status кожні 2 c до `ok/error/timeout`;
- перевести stop на той самий `--service-ctl stop` (result-файл), прибрати
  runtime-залежність від scratch `target/service-verify/service_ctl.exe`;
- тести без UAC (парсинг result, status з відсутнім файлом); gate
  `bash target/gate.sh`; коміт + оновити HANDOFF proxifyre.

### B6 · PROX-CANON-37: axum 0.7.9 → 0.8.9 (тікет `t-1798808165315682100`, proxifyre)
Екосистема (GSV/poolAI/telenetis) уже на 0.8.9. Міграція за axum 0.8
changelog (path syntax, rejection/Query/Json сигнатури, сумісні tower).
**Спочатку перевірити сумісність `topcoat = "=0.12.1"` з axum 0.8**
(`cargo check` з оновленим axum у окремому коміті/гілці): якщо Topcoat
тримає axum 0.7 через TowerRoute — **не форсувати**, залишити 0.7.9 і
зафіксувати блокер + дату перевірки в тікеті та
[`../../proxifyre/docs/HANDOFF_NEW_SESSION.md`](../../../proxifyre/docs/HANDOFF_NEW_SESSION.md).
Якщо сумісно — повний gate, один коміт, GSV PRODUCTS.

### B7 · proxifyre якість пулу (backlog-специфікація, тікет створити якщо беруть)
Після B5: адаптивний probe-budget (зараз 12/цикл × 30 хв; ~291 кандидат,
47 online), пріоритет свіжих source-ів, можливо 15-хв цикл у першу годину
після Fetch; метрики source success/parsed/added уже є у fetch-звіті —
додати персистентну source-health таблицю. Тільки реальні проби, без
симуляції; не роздувати UI (ratio 95.59% — нові UI-рядки компенсувати
Rust-тестами).

---

## 4. Owner-gated / не чіпати без слова власника

- **PROX-CANON-13** (`t-1798768106738415000`): ліцензія proxifyre
  (upstream AGPL-3.0; репо без LICENSE, `publish=false`).
- ProxiFyre: рішення про **boot auto-start** служби (зараз DEMAND_START;
  control-plane автостарт уже є через HKCU Run); політика авто-синку
  ProxiFyre endpoint з поточним best-проксі (зараз Apply — ручна дія).
- poolAI Playwright visual baselines (24 failed = застарілі еталони
  1020×1920 vs Topcoat 1248-ширина) — потрібна візуальна перевірка
  власника PH-S11/PH-S12; тест не послаблювати.
- T10 gsv-agentportal (repo + OAuth клієнт), UIX-8.8/8.1/8.2 poolAI,
  telenetis token rotate + group reply ownership, QWEN4-OWNER-14,
  GSV-WGPU 30→31, HTTPS `:9443` mkcert на телефони, poolAI `:8091`,
  видалення старих remote-гілок, poolAI `.gitignore` / llama-rs `vendor/`.
- Жодних `git add -A`; `docs/gsv/tickets.jsonl` не комітити в ручних
  docs-комітах (борд пише через MCP); не пушити proxifyre (нема remote).

## 5. Канон виконання

- Shell лише `C:\msys64\usr\bin\bash.exe -lc '…'`; PATH
  `/c/Users/plati/.cargo/bin:/usr/bin:/ucrt64/bin:/c/Windows/System32:$PATH`;
  `unset RUSTUP_TOOLCHAIN` у proxifyre/GSV (піни в rust-toolchain).
- Gate: GSV `cargo xtask gate`; proxifyre `bash target/gate.sh`
  (fmt → clippy `-D warnings` → test → loc-audit ≥95% → no-default-features).
- Один осмислений коміт у продуктовому репо з файлами банди; GSV
  PRODUCTS/HANDOFF оновлювати окремим docs-комітом і пушити `origin main`.
- Тікет `done` лише з evidence: команди, gate totals, commit hash,
  чесні межі (SKIP ≠ PASS; Linux-only Kani; UAC-таймаут).
- Самарі в чат: `product · ticket · HEAD · gates · next open`.

## 6. Джерела (відкриті 2027-01-01)

- https://crates.io/api/v1/crates/cargo-nextest · /cargo-deny · /wgpu · /topcoat · /axum · /kani-verifier
- https://static.rust-lang.org/dist/channel-rust-stable.toml
- https://github.com/wiresock/proxifyre/releases/latest
- https://github.com/nextest-rs/nextest/security/advisories/GHSA-vc25-qg58-w57c
- https://github.com/mozilla/sccache/releases/tag/v0.23.0
- https://github.com/model-checking/kani/releases/tag/kani-0.69.0
- https://raw.githubusercontent.com/gfx-rs/wgpu/trunk/CHANGELOG.md
- proxifyre: `docs/RESEARCH_PROXY_AUTOFETCH_2027-01-01.md`,
  `docs/HANDOFF_NEW_SESSION.md`, `docs/NEXT_SESSION_PROMPT.md`
