# Ecosystem problem audit — 2026-11-29

**Тікет-compass:** цей звіт — вхідні дані для тікетів серії **ECO-11.x** на борді GSV.
**Область:** усі 16 проєктів з `cargo xtask products` (host `gsv` + 13 registered plugins +
2 unregistered git trees). **Метод:** read-only — жодного редагування плагінів, жодного
`cargo build/test/clippy` (RAM-box), жодного підняття сервісів. Усі факти зчитано з файлів,
живого хаба `:9999`/`/sys` і публічних джерел.

## 1. S0 + живий стан (факти)

| Перевірка | Результат |
|---|---|
| Disk | `S:` 40 GiB free / 169 GiB, `cargo xtask disk` — `free ~40 GiB` (min 12) ✅ |
| Git | GSV `main...origin/main`, clean, HEAD `610bb37` ✅ |
| Products | 16 рядків; 14 registered `wiring=ok`, 2 unregistered (`freebeat.ai`, `platinoff-profile`) |
| Hub | `gsv_health` ok, `0.249.0`, `version_lag=false`, `disk_ok=true`, 61/61 tools |
| Keep-live | `gsv` **up**; `telenetis` **down** (`required:true`), llama-rs/rusty/omniroute down (fail-open, policy-down). OmniRoute не піднімався |
| Board | 9 активних рядків; presence зафіксовано; нові роботи — `ECO-11.x` (ECO-10 зайнятий MiniCPM mesh) |
| `/sys` (браузер) | 2 alive / 2 known, `ready 1` (#39), 1 phone, 32 done / 0 failed; CPU 36.7 %, RAM **6.5/7.4 GiB (88 %)**, 24 h avg **91.2 %** / max **97 %**, disk 40.8 GiB, console errors **0**; #43 alive but no proof (`n/a`) |

## 2. Що вже закрито/відоме — НЕ створюємо дублів

- Екосистемний repair 22/22 (2026-11-27), Rust 1.100 re-gate, ORR CI alignment `3f20f6a`
  (`checkout@v7`, `cache@v6`, `permissions: contents:read`, `concurrency`, `clippy -D warnings`).
- 9 активних рядків дошки: PH-1202, ECO-4, ECO-7.7, ECO-8.4, P6.2, ECO-9.4, ECO-9.7,
  2 telenetis owner-рядки. Усі перераховані у звіті проблеми звірені з ними.
- Owner-гейти з [`DECISION_PACKET_2026-11-29.md`](../DECISION_PACKET_2026-11-29.md):
  9.4 pin, 9.7 Binaryen, PH-1202 oracle, G19, `:8091`, rebook, gsv-wgpu/mesh-node remotes,
  telenetis keep-live. У звіті вони позначаються, але не беруться в роботу.

## 3. Web-ресерч: рекомендовані ремедіації (/jira evidence)

| Клас проблеми | Рішення (реально застосовне) | Джерело |
|---|---|---|
| CI-дрейф | `permissions: contents: read` + `concurrency: cancel-in-progress: true`; `actions/checkout@v7.0.1`, `actions/cache@v6.1.0` (key by `Cargo.lock`); `dtolnay/rust-toolchain@master`/`@stable`; `cargo fmt --all -- --check && cargo clippy --all-targets -- -D warnings`. SHA-піни — за recommendations GitHub, але тоді Dependabot не працює | [workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax) · [checkout releases](https://github.com/actions/checkout/releases) · [cache releases](https://github.com/actions/cache/releases) · [security hardening](https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions) |
| Залежності / advisory | `cargo audit --deny warnings` (або `rustsec/audit-action@v2`) + `cargo deny check`; оновлення **тільки** `cargo update -p <crate> --dry-run` → `--precise X.Y.Z` → `cargo check --locked && cargo test`. Безutable `cargo update` | [RustSec cargo-audit](https://github.com/RustSec/rustsec/blob/main/cargo-audit/README.md) · [cargo-deny](https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html) · [cargo update](https://doc.rust-lang.org/stable/cargo/commands/cargo-update.html) |
| wasm-size | Binaryen **version_133** (2026-09), crate `wasm-opt` **0.133.0**; на MSYS2 `pacman -S mingw-w64-ucrt-x86_64-binaryen` (НЕ emscripten, НЕ `cargo install` на 7.7 GB); `wasm-opt -Oz --strip-debug --strip-producers in.wasm -o out.wasm` після wasm-bindgen; міряти gzip/brotli, `-Oz` іноді гірший за `-Os` | [Binaryen releases](https://github.com/WebAssembly/binaryen/releases) · [crates.io](https://crates.io/crates/wasm-opt) · [eksperiment](https://zenn.dev/ultrasupara/articles/cef4a06a71cdda) |
| Паніки/незавершений код | `unwrap_used`, `expect_used`, `todo`, `unimplemented` — **allow by default**; вмикати по одному в `[lints.clippy]`, не whole `restriction`; `#[expect(..., reason=...)]` для винятків, `allow-unwrap-in-tests`; MSRV `rust-version = "1.100"` / `msrv` у clippy.toml | [Clippy usage](https://doc.rust-lang.org/stable/clippy/usage.html) · [clippy lints](https://clippy.rust-lang.org/stable/) |
| Секрети / MCP scope | gitleaks **v8.30.1** (MIT, без egress) `gitleaks git --report-format sarif …` з `fetch-depth: 0`; TruffleHog **v3.99.3** (AGPL, verifier за замовчуванням). Folder-scope MCP = least privilege; User-scope просочується в кожне вікно | [gitleaks vs trufflehog](https://particula.tech/blog/gitleaks-vs-trufflehog-vs-betterleaks) · [OWASP MCP Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/MCP_Security_Cheat_Sheet.html) |

**Box caveat:** MSYS2 bash only; жодного паралельного `cargo` на спільний `target/`; важкі
збірки — в CI (RAM 88–97 % за 24 h, історичні тихі смерті хаба під release-LTO).

## 4. Знахідки (read-only, усі перевірені за файлами)

| # | Severity | Проблема + доказ | Рішення |
|---|---|---|---|
| 1 | **high** | **GSV-WGPU grant forgeable.** `src/lib.rs:133-139` — передбачуваний counter-`nonce`, без прив'язки до task; `:159` `let _ = task.max_token_bytes`; `src/dispatch.rs:81-108` приймає зовнішній grant і перевіряє тільки expiry/scope/nonce. Порушує `docs/GSV_WGPU_SPEC.md:5-6,20-23` | Непрозорий/прив'язаний до task grant, enforce обох bounds, тести на forgery/replay (`ECO-11.1`) |
| 2 | **high** | **mesh-node panic на поганому manifest.** `crates/mesh-node/src/main.rs:267-279` (`Vec::with_capacity(t.bytes as usize)`, `per = rows/shards`, `r0 = shard_idx*per`), `:304` unchecked slice; `poll_forever` без `catch_unwind` → агент помирає замість `ok:false` | Валідація bytes/shards/index до алокації, `Err` замість panic, unit-тести (`ECO-11.2`) |
| 3 | **high** | **rusty-engine без CI.** `.github/workflows/*` відсутній; `ECOSYSTEM_CI_REGISTRY:24,78,234` — «CI відсутня, чекає власного drain-циклу». 283 тести перевіряються тільки локально | `ci.yml` з канон-гейтами — **тільки після owner go** (`ECO-11.3`) |
| 4 | medium | **llama-rs CI не strict.** `ci.yml:62` → `xtask/src/main.rs:313` = `cargo clippy --all-targets` без `-D warnings`; немає `permissions`/`concurrency`, хоча checkout@v7 (`:13`) і cache@v6 (`:51`) вже є | Додати блоки + strict clippy, CI-only (`ECO-11.4`) |
| 5 | medium | **poolAI clippy-гейт advisory.** `ci.yml:78,85,91` мають `-D warnings`, але `:79,86,92` = `continue-on-error: true`; `checkout@v6`/`cache@v5` у 6 workflow | Прибрати continue-on-error, bump v7/v6, канон-блоки (`ECO-11.5`) |
| 6 | medium | **poolAI dev-креди в коді.** `src/core/user_manager.rs:82-84` `admin/admin123`, `:129-144` seed на кожному `initialize`, `:311` plaintext порівняння; банер `:317-326` лише інформаційний | Dev-flag + ротація + hash — **owner-gated** (`ECO-11.6`) |
| 7 | medium | **telenetis без CI** при наявному remote і оголошених gates (`PRODUCTS.md:23`, registry `:77,234`) | Мінімальний `ci.yml`, zero secrets (`ECO-11.7`) |
| 8 | low | **telenetis HANDOFF/NEXT брешуть:** `:9800 live` / HEAD `7efad09` vs факт `bc81a69` + `alive:false required:true` | Docs-only у межах telenetis-дрейну (`ECO-11.8`) |
| 9 | medium | **adoreble_wifi:** `ci.yml:28,37` checkout@v6/cache@v5; `adoreble-api/src/lib.rs:458-459` bare `Html(/ui)` без CSP/nosniff/no-store, токен у `localStorage` (`ui/static/index.html:146,149-150`) | Bump majors + заголовки + header-тест (`ECO-11.9`) |
| 10 | medium | **ECO-9.5c незавершений.** `[lints.cargo] unused_dependencies="warn"` є в GSV (`Cargo.toml:139-140`) і LinFS (`:29-32`), відсутній у 7 інших Rust-workspace | Umbrella-інвентар → по одному малому тікету/коміту (`ECO-11.10`) |
| 11 | low | **sport-forcast license metadata:** `Cargo.toml:6` `UNLICENSED` vs proprietary `LICENSE:1-7`; прецедент `LicenseRef-Proprietary` у CoreBoard | Один рядок метаданих (`ECO-11.11`) |
| 12 | low | **ORR_DESKTOP overclaim:** `Cargo.toml:5` «zero external processes» vs `main.rs:271` explorer + `recorder.rs:98,129,157` ffmpeg (legacy carve-out у docs) | Docs/metadata-only звуження опису (`ECO-11.12`) |
| 13 | medium | **RAM-тиск хаба:** `/sys` live 88 %, 24 h avg 91.2 % / max 97 %, commit 18.2/31.4 GiB; історичні тихі смерті при 750–840 MB вільно | Read-only поріг у cycle-watch/sys-history, без auto-kill (`ECO-11.13`); заміна RAM — owner |

**Без нового тікета (вже відомо / не можна як free-lane):** unregistered `freebeat.ai` та
`platinoff-profile` — git-гігієна вже в відкритому ECO-4 (`t-1793795030452014000`), PH-S*
їм не призначаються; `rebook` ECO-7.7, `gsv-wgpu`/`mesh-node` remotes, `:8091`, `:20128`,
rebook RB-*, telenetis token-rotate/group-reply — owner-gated; llama-rs `=0.1.154` = ECO-8.2,
poolAI tokio 1.49 = ECO-7.3, точний toolchain pin = ECO-9.4, Binaryen = ECO-9.7.

## 5. План / тікети (створено на борді, усі `open`)

| Order | Ticket id | Продукт | Lane |
|---|---|---|---|
| 1 | `t-1795943657384872500` | gsv-wgpu | free-lane код, **push owner-gated** (немає remote) |
| 2 | `t-1795943657508850100` | mesh-node | free-lane код, **push owner-gated** (немає remote) |
| 3 | `t-1795943657694624500` | llama-rs | free-lane, CI-only |
| 4 | `t-1795943657803207100` | poolai | free-lane, CI-only |
| 5 | `t-1795943658033215900` | telenetis | free-lane, CI-only |
| 6 | `t-1795943658319972600` | adoreble_wifi | free-lane (CI + UI headers), 1 коміт |
| 7 | `t-1795943658163444200` | telenetis | free-lane, docs-only у межах telenetis-дрейну |
| 8 | `t-1795943658477761800` | gsv | umbrella-планування, далі 7 окремих комітів |
| 9 | `t-1795943658587592600` / `t-1795943658718260800` | sport-forcast / ORR | free-lane, по одному дрібному коміту |
| 10 | `t-1795943658848677700` | gsv | free-lane, read-only сигнал |
| — | `t-1795943657591014300` | rusty-engine | **OWNER-GATED** — не claim без go |
| — | `t-1795943657914305600` | poolai | **OWNER-GATED** — не claim без go |

**Caveat board (історичний):** `gsv_tickets_create` (MCP) не вміє ставити прапорець
`owner_gated`; два рядки були позначені в **title + body** («OWNER-GATED»). Owner дав go
окремою відповідстю «продовжуй» — обидва закрито з нотаткою про це.

**Правила виконання:** presence вже зафіксовано; `claim` тільки через `gsv_tickets_next` /
`gsv_tickets_claim`, чужі `claimed_by` не чіпати; owner-gated рядки лишаються видимими, але
free-lane їх не бере. Один close = один локальний коміт у дереві продукту; `git add -A`
заборонено, push — тільки за законом продукту. CI-зміни авторитетні на GitHub — важкі
збірки локально не запускати (RAM 88–97 %). Жодного image→answer/quality-claim.

## 6. Межі

Жодного image→answer / quality-claim, жодного підняття `:8091`/`:20128`, жодного `git add -A`,
жодного просування owner-gated рядків без явного `go`. Усі виправлення — окремий тікет,
один коміт у дереві продукту, push тільки за законом продукту.

## 7. Виконання 2026-11-29 (результат)

| Ticket | Статус | Коміт / доказ |
|---|---|---|
| ECO-11.1 gsv-wgpu | **done** | `dca119b` (local, no remote) · 20 unit + 7 integration green |
| ECO-11.2 mesh-node | **done** | `d11c330` (local, no remote) · 12/12 green |
| ECO-11.3 rusty-engine CI | **done** (owner go «продовжуй») | `93c4924` pushed · новий `ci.yml`, fmt/clippy `-D`/test; ratio лишається docs-claim (audit-бінарника немає) |
| ECO-11.4 llama-rs | **done** | `a9eb503` pushed · strict clippy + permissions/concurrency |
| ECO-11.5 poolai | **done** | `e818b98eb` pushed · pre-push fmt/vision gate ok |
| ECO-11.6 poolai credentials | **done** (owner go «продовжуй») | `48df9770e` pushed · `sha256$` hash замість plaintext + `POOLAI_BOOTSTRAP_ADMIN_PASSWORD` override, 6/6 targeted tests; hard-rotation policy лишається owner-рішенням |
| ECO-11.7 telenetis CI | **done** | `5a72f31` pushed · новий `ci.yml` |
| ECO-11.8 telenetis docs | **done** | `8f40cd6` pushed · HEAD/`:9800` звірено |
| ECO-11.9 adoreble_wifi | **done** | `ce51265` pushed · 30/30 green, `/ui` headers + тест |
| ECO-11.10 gsv umbrella | **done** | інвентар 7 workspaces; план [`2026-11-29-eco11-ecosystem-hardening.md`](../../superpowers/plans/2026-11-29-eco11-ecosystem-hardening.md); усі 7 спліт-тікетів виконано нижче |
| ECO-11.11 sport-forcast | **done** | `2437215` pushed · `LicenseRef-Proprietary` |
| ECO-11.12 orr_desktop | **done** | `6d9b7fd` pushed · чесний Cargo description |
| ECO-11.13 gsv RAM signal | **done** | `ram_pressure_reason` + `/api/sys/metrics` у cycle-watch, read-only; GSV `cargo test` **615 passed / 0 failed / 5 ignored**, clippy `-D warnings`, loc-audit **99.68 %** |

### Продовження (split ECO-11.10) — `[lints.cargo]` у 7 workspaces

| Ticket | Продукт | Коміт / доказ |
|---|---|---|
| ECO-11.14 | poolai | `9bcf75777` pushed · pre-push fmt/vision gate ok |
| ECO-11.15 | rusty-engine | `db4be31` pushed |
| ECO-11.16 | llama-rs | `0807942` pushed |
| ECO-11.17 | orr_desktop | `7ca9fd0` pushed |
| ECO-11.18 | sport-forcast | `66b5259` pushed |
| ECO-11.19 | coreboard_labs_shop | `2000a70` pushed |
| ECO-11.20 | gsv-wgpu | `6400b01` local (no remote) |

Усі — warn-only `[lints.cargo] unused_dependencies = "warn"`; валідація `cargo metadata
--no-deps --format-version 1` + `git diff --check`. Жодного видалення dep, жодного зміни
owner-gated ECO-9.4 pin.

**Разом:** усі **20** тікетів `ECO-11.x` закрито (18 free-lane + 2 за явним «продовжуй» від owner).
Hard-rotation policy для poolAI (блокування логіну до зміни пароля) і KDF argon2/bcrypt —
окремі owner-рішення, не частина цього закриття.
Усі репо з remote — clean/pushed; `gsv-wgpu` і `mesh-node` — локальні коміти без remote
(owner-gate). Підняття сервісів, `:8091`/`:20128`, релізів і quality-claim не було.
Після split ECO-11.10 усі 7 workspaces мають warn-only cargo lint (GSV/LinFS вже мали).
