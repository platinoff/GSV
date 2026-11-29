# ORR_DESKTOP CI pattern audit — 2026-11-28

**Тікет:** `t-1795932428576754300`. **Область:** read-only. Не редагував плагін, не міняв
CI, не запускав heavy build. Джерела: `S:/rust/ORR_DESKTOP/.github/workflows/ci.yml`,
`S:/rust/llama-rs/.github/workflows/ci.yml` (патерн ECO-9.9a),
`docs/gsv/ECOSYSTEM_CI_REGISTRY_2026-11-18.md` (канон, `:102-106`),
`docs/superpowers/plans/2026-11-28-rust-1-100-wasm-standards-drain.md` (9.9a/9.9b).

## 1. Порівняння з каноном

| Канон | ORR `ci.yml` | Вердикт |
|---|---|---|
| `actions/checkout` сучасний major (9.9a → **v7**) | `uses: actions/checkout@v4` (`:15`) | **drift** |
| `actions/cache` для cargo registry/target (9.9a → **v6**) | кроку немає | **drift** |
| `permissions: contents: read` (реєстр `:105-106`) | блоку немає | **drift** |
| `concurrency: cancel-in-progress: true` (реєстр `:102`) | блоку немає | **drift** |
| `clippy --all-targets -D warnings` | `cargo clippy --all-targets` (`:30`), без `-D warnings` | **drift** |
| GNU toolchain pin `stable-x86_64-pc-windows-gnu` | `rustup toolchain install …` + `rustup default …` (`:19-20`) — той самий target, але через `rustup default`, а не `dtolnay/rust-toolchain@stable` як у 9.9a (`:40-43`) | частково |
| Додаткові CI secrets відсутні | немає | **ok** |
| Тригери `main + PR` | `push: [master, main]` + `pull_request` (`:4-6`) | **ok** |
| fmt gate | `cargo fmt --all -- --check` (`:27`) | **ok** |
| test gate | `cargo test` (`:33`) | **ok** |

## 2. Контекст

ORR_DESKTOP зареєстрований плагін із remote `origin`, git-стан чистий (`337b2b1`,
`master...origin/master`), HANDOFF/NEXT від 2026-08-23 — застарілі, але це plugin-дерево
і GSV їх не редагує. Реєстр CLASSIFY: «Rust-plugin, remote ✅, gates known —
fmt + check/clippy + ratio, GITHUB_TOKEN (contents:read)». Тобто перераховані вище
розбіжності — не стильова дрібниця, а відхилення від зареєстрованого канону.

## 3. Рекомендація

За планом ECO-9.x: **ORR_DESKTOP CI bump — file on demand, за зразком 9.9a**. Один
майбутній тікет у продукті ORR_DESKTOP має:

1. `checkout@v4 → v7`, додати `actions/cache@v6` з key за `Cargo.lock`.
2. Додати `permissions: contents: read` і `concurrency: cancel-in-progress: true`.
3. `clippy --all-targets -- -D warnings` замість поточного рядка.
4. Зберегти GNU target, MinGW PATH і відсутність секретів без змін.
5. Гейти: `fmt --check`, clippy `-D warnings`, `cargo test`; CI-authoritative, локально
   heavy build не запускати.

**Не зроблено в межах S4:** плагін не змінювався, registry не оновлювався.

## 3a. Виконання після звіту (2026-11-29)

За окремим тікетом `t-1795933396430992700` (продукт `orr_desktop`) рекомендацію виконано:
ORR_DESKTOP `3f20f6a`, запушено в `origin/master`. Зміни: `checkout@v7`, `actions/cache@v6`
з key за `Cargo.lock`, `permissions: contents: read`, `concurrency.cancel-in-progress`,
`clippy --all-targets -- -D warnings`. GNU target, MinGW PATH, нуль секретів, тригери
main+PR, fmt/test gate лишились без змін. Перед додаванням strict-гейту локально
перевірено: `fmt --check` OK, `clippy -D warnings` OK, `cargo test` **33 passed / 0 failed /
2 ignored**. Саме CI на GitHub лишається авторитетним гейтом.

## 4. Межі

Жодного secret, жодного `permissions: write`, жодного `concurrency` зі скасуванням
інших гілок окрім canon-шаблону, жодного live-рестарту. Усі факти зчитано з файлів
користувачем-агентом без змін.
