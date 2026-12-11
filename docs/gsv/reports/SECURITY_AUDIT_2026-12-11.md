# Безпековий аудит екосистеми - 2026-12-11

Read-only звірка 17 git-дерев під `S:/rust` + advisory-скан 13 Rust-репо
(`cargo-deny`, RustSec DB). Жодного мутаційного кроку, жодного значення
секрету не виведено.

## 1. Метод і межі

- tracked-файли: підозрілі імена (`.env*`, `*.pem`, `*.key`, `id_rsa*`,
  `.npmrc`, `credentials*`, `*secret*`), pattern-скан (`AKIA…`, `ghp_…`,
  `github_pat_…`, `xox…`, `sk-…`, `AIza…`, Telegram bot token, PRIVATE KEY).
  Хіти перевірено замаскованим контекстом.
- Rust: кількість `unsafe`, `forbid(unsafe_code)`, wildcard-бінди `0.0.0.0`.
- MCP: folder-scope файли в репо; User-scope `~/.cursor/mcp.json`.
- Залежності: `cargo deny check advisories` на кожен `Cargo.lock`; GSV також
  з власним `deny.toml`.
- GSV-канон: `cargo xtask rules-check` (kit_copy, mirrors, ratio, SLI, bench,
  rustsec, fresh, deny, hygiene, workflow, live) - **усе `[ok]`**.
- **Не перевірено:** gitleaks/trufflehog (не встановлені), `npm audit` для
  omniroute (npm на боксі немає), динамічний/runtime-тест, права ACL файлів.

## 2. Секрети

**Реальних секретів у tracked-файлах не знайдено.**

- Усі 10 pattern-хітів - у тестах omniroute (`tests/unit/*`), усі класифіковано
  як навмисні фікстури/redaction-приклади (замаскований контекст).
- `omniroute/.npmrc` tracked, але auth/token-ключів немає (0).
- `GSV data/` містить лише `.gitkeep`.
- `poolAI` файли `*secret*` - це код (`jwt_secrets.rs`, `secret_rotation.rs`,
  тести), не дані.
- Приватних ключів (`BEGIN … PRIVATE KEY`) немає ніде.

## 3. MCP та середовище

- User-scope Cursor MCP: **немає** (`~/.cursor/mcp.json` відсутній).
- Усі репо мають folder-scope wiring (`.cursor/mcp.json` → hub
  `http://127.0.0.1:9999/mcp`, `opencode.json`, `.grok/config.toml`).
- ⚠️ **Git-токен лежить у plaintext** `~/.git-credentials` (2 рядки),
  `credential.helper=store`. Рекомендація (owner): перейти на
  `manager-core` (Windows Credential Manager) і відкликати файл.

## 4. Залежності (RustSec, 2026-12-11)

Спільне для майже всіх 13 Rust-репо:

| Crate | Версія | Advisory | Фікс |
|---|---|---|---|
| `serde_json` | 1.0.154 | RUSTSEC-2026-0649 (RawValue з Map), -0650 (stack overflow), -0659 (bool-ключ) | ≥ 1.0.157 (patch bump) |
| `serde`, `serde_core`, `serde_derive` | 1.0.229 | yanked | `cargo update -p serde` |
| `pin-project-lite` | — | yanked (крім GSV-WGPU) | `cargo update` |

Додатково по репо:

- **poolAI** (найбільший кластер): `curve25519-dalek 4.1.3`
  RUSTSEC-2026-0620 (AVX-512 scalar-mult bug) · `libsqlite3-sys 0.30.1`
  RUSTSEC-2026-0459 (C SQLite CVE-2026-119375) · `lru 0.16.4`
  RUSTSEC-2026-0253 (unsound `pop()`) · `url 2.5.8` RUSTSEC-2026-0592
  (stack overflow) · `zip 7.4.0` (8 advisory) · `chrono 0.4.45`
  RUSTSEC-2026-0543 (unmaintained).
- **rebook**: `zip 0.5.13` + `8.6.0` (16 advisory) · `lopdf 0.26.0`
  RUSTSEC-2026-0187 · `time 0.1.45` RUSTSEC-2020-0071 (segfault) · старі
  unmaintained: `stb_truetype`, `rusttype`, `encoding`, `lzw`, `stdweb`,
  `adler`, `ttf-parser 0.8/0.9`, `rustybuzz`, `chrono`.
- **llama-rs**: `curve25519-dalek 4.1.3` RUSTSEC-2026-0620.
- **LinFS**: unmaintained `ttf-parser`, `zbus_names`, `zvariant(_derive)`.
- **telenetis**: `chrono`, `chrono-tz` unmaintained, `url`.
- **ORR_DESKTOP**: unmaintained `number_prefix`, `proc-macro-error`,
  `ttf-parser`.
- **adoreble_wifi / mesh-node**: + `url` RUSTSEC-2026-0592.
- **GSV-WGPU**: лише yanked `pin-project-lite` - advisories ok.
- **gsv-fruttyfly**: чисто.

## 5. Кодова постава

- `unsafe` (входження): rusty-engine 86 · GSV 49 · ORR 32 · mesh-node 25 ·
  poolAI 12 · adoreble_wifi 12 · LinFS 5 · rebook 5 · gsv-fruttyfly 5 ·
  llama-rs 4 · telenetis 1 · решта 0. `forbid(unsafe_code)` на рівні крейта:
  лише `fruttyfly-core`. Не є вразливістю саме по собі, але без
  `#![deny(unsafe_code)]` там, де unsafe не потрібен, аудит складніший.
- `0.0.0.0`-бінди - **by design band 233 (LAN-first)**: `rusty serve`,
  `llama_serve`, telenetis edge, GSV live/watchdog. Це не баг, але означає
  мережну експозицію в LAN за замовчуванням - тримати firewall/allow-lan
  політику в голові при зміні портів. Ефемерні `UdpSocket 0.0.0.0:0` -
  discovery, не сервіс.

## 6. Стан дерев (не безпека, але важливо)

- `llama-rs`: ahead 1 / behind 9, dirty 4 (`vendor/`, `patches/` -
  ECO-8.2-територія, owner).
- `mesh-node`: untracked `docs/NEXT_SESSION_PROMPT.md`; `poolAI`:
  `.gitignore` modified; `GSV`: борд `tickets.jsonl` (не мій коміт).
- Решта clean, усі remotes без drift.

## 7. Рекомендації за пріоритетом

1. **P1 - serde_json 1.0.154 → 1.0.157 у 13 Rust-репо** (patch-level, free
   lane): по одному репо `cargo update -p serde_json` → `cargo test` →
   один коміт на продукт. Найдешевший реальний виграш.
2. **P1 - poolAI advisory-кластер** (dalek, sqlite, lru, url, zip):
   окремий drain продукту poolAI, не мішати з іншими.
3. **P2 - yanked serde/pin-project-lite**: `cargo update -p <crate>` разом з
   P1-комітом відповідного репо.
4. **P2 - chrono unmaintained (GSV, poolAI, telenetis, rebook)**: рішення
   owner - заміна на time/jiff або прийняття ризику.
5. **P2 - rebook legacy-стек** (zip/time/lopdf/fonts): великий; лише окремим
   бендом.
6. **P3 - plaintext git-токен**: перейти на credential manager, відкликати
   старий токен (owner).
7. **P3 - `forbid(unsafe_code)`** у крейтах без unsafe (GSV-WGPU,
   sport-forcast, CoreBoard вже 0 - можна закріпити лінтом).
