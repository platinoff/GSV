# Авто-хендофф промт наступної сесії — 2026-12-29

Самодостатній промт: вставити як перше повідомлення наступної сесії
(OpenCode / Cursor / Grok). Reality-first: спочатку перевір факти з git,
потім працюй. Мова звіту — українська, цифри й хеші обов'язкові.

## Старт (S0, обов'язково перед будь-якою роботою)

```bash
# MSYS2 bash, не PowerShell:
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN CARGO_TARGET_DIR
cd /s/rust/GSV
git fetch origin && git status -sb && git log --oneline -5
git pull --ff-only
cargo xtask products --state
df -h /s | tail -1
```

- Прочитати: [`docs/HANDOFF_NEW_SESSION.md`](../HANDOFF_NEW_SESSION.md) (верхній
  блок 2026-12-29), [`docs/gsv/PLANS_ECOSYSTEM_2026-12-29.md`](PLANS_ECOSYSTEM_2026-12-29.md),
  [`docs/gsv/HANDOFF_MUSE_GSV_2026-12-25.md`](HANDOFF_MUSE_GSV_2026-12-25.md),
  [`docs/gsv/GSV_RUST_STANDARDS_2027.md`](GSV_RUST_STANDARDS_2027.md).
- Диск: мінімум 12 GiB вільно; якщо менше — `cargo xtask disk --clean`
  (не чистити `target/live`) і почистити `target/debug/incremental` по деревах.
- RAM на цьому лептопі ~7.5 GiB: важкі збірки ганяти з
  `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2`, не паралелити два `cargo` на
  один `target/`. Холодний gate може перевищити 580 с ліміту shell —
  писати вивід у `target/gate_*.log`, теплий повтор має вкластись.
- Тікети: `cargo run --quiet --bin gsv-gh -- ...` для GitHub API/CI;
  борд через MCP `gsv_tickets*` (claim → done; `done` вимагає claim).

## Сталий стан на 2026-12-29 (перезвірити)

Усі 10 доступних репозиторіїв = origin, ahead/behind 0:

| Репо | Гілка | Head |
|---|---|---|
| GSV | main | `364ab45` (docs-синк) поверх `65bd158` |
| poolAI | main | `c89370b77` |
| LinFS | main | `0416ce2` |
| telenetis | main | `def9436` |
| llama-rs | master | `5bffb89` |
| rebook | master | `f09fba1` |
| ORR_DESKTOP | master | `3a1abde` |
| rusty-engine | main | `4dd71cc` |
| gsv-fruttyfly | main | `5d6bd96` |
| adoreble_wifi | main | `abb30e1` |

Owner-gate / read-only (не чіпати без слова власника): omniroute `b6347a2`
(release/v3.8.50), coreboard_labs_shop `f35032e`, sport-forcast `ee4d9df`,
gsv-wgpu `4ca98f9` (без remote), mesh-node `53bf494` (dirty owner),
gsv-agentportal — repo `platinoff/gsv-agentportal` не створено (built, NOT
connected).

Dirty очікувані: poolAI ` M .gitignore` (owner), llama-rs `?? vendor/`
(owner), mesh-node (owner-gate). Більше нічого.

Keep-live: gsv `:9999` up (live `target/live/gsv-server.exe` від 2026-12-22,
PID 6576, bind `192.168.2.238:9999`; `127.0.0.1:9999` тримає svchost
portproxy PID 6016) · telenetis up · llama-rs/rusty down · omniroute
policy-down · poolAI `:8091` down (ECO-8.4, owner-gated).

## Що вже закрито (не переробляти)

- **GSV:** реєстр 16 + плани (`c367e2b`), T8 cargo-deny 0.22.3 (`a4022cc`),
  Rattle/Blood docs (`7832ebd`), T3 nextest 0.9.150 (`6ae736f`), T7
  toolchain floating `stable-x86_64-pc-windows-gnu` 1.101.0 (`d1abd00`),
  T9 hyper 1.13.1 + ambiguous-framing guard (`a32be8c`), T13 Topcoat пін
  `=0.12.1` (`63b4295`), T14 Rig/Blaze watch (`65bd158`). Linux CI runs
  109–113 success.
- **T8 по екосистемі 10/10 доступних** (`unmaintained = "all"`,
  `unsound = "all"`, cargo-deny 0.22.3): GSV, poolAI `498611dd3`, LinFS
  `0416ce2`, telenetis `def9436`, llama-rs `5bffb89`, rebook `f09fba1`,
  ORR_DESKTOP `3a1abde`, rusty-engine `99bcc1c` + `4b03a81`/`4dd71cc`,
  gsv-fruttyfly `5d6bd96`, adoreble_wifi `abb30e1`.
- **poolAI:** TC-9b інтеграція, TC-9d 301-редиректи `/ui/admin/*` →
  `/admin/*`, легасі admin викомпільовано, admin libs+raid на Topcoat,
  i18n слайси 1–4. Борд тікет TC-9 закрито.
- **GSV gate 2026-12-29:** PASS 231.5 с: fmt 5.2 с · ratio 99.27%
  (rust 90024 / product 90687, stretch-96) · deny 23.5 с обидва графи err 0
  (warn lic 1 ban 26 adv 0) · clippy 7.5 с · test 195.1 с — 1270 passed /
  0 failed / 11 ignored.
- **Браузер:** живий хаб `http://192.168.2.238:9999/` рендерить shell
  (ліва навігація з іконками, 40 боксів: Ops 20 / Vision 4 / Sprint 5 /
  Studio 11, feed PH-S1987..PH-S1983, 0.249.0, uptime ~167 год);
  `/sys` Ecosystem Monitor — CPU 79.8%, RAM 93%, disk 15.4 GiB free,
  mesh 0/2 alive. Live-збірка стара (2026-12-22), своп не робився.
- **poolAI CI run `52411566558` (1819, `c89370b77`):** 15/16 job success —
  Pa11y WCAG 2.2 зелений, Test Suite ubuntu+windows зелені, OpenAPI/LOC/
  features зелені. Єдиний failure — Playwright admin E2E job
  `162124718159`: smoke 1/0, admin 28/0, a11y 26/0 **зелені**, visual
  5 passed / 24 failed (старі еталони 1020×1920 проти Topcoat 1248×…,
  58–74% пікселів). Це застарілі visual-baselines, не функціональний
  регрес. Попередній run 1818 на `498611dd3` був повністю success.

## Черга наступної сесії (зверху вниз)

[auto] = агент робить сам; [owner] = лише за явним словом власника.

1. **[owner] Візуальна перевірка:** GSV shell
   `/?group=ops|vision|sprint|studio|all` і poolAI `/ui/*` на живому
   сервері. Це розблоковує закриття Playwright visual-хвоста (PH-S11/PH-S12).
2. **[auto] poolAI Playwright visual baseline** (тікет
   `t-1798592552214059700`): після owner OK оновити 24 еталони
   `visual.spec.ts` під Topcoat DOM, один poolAI коміт + push; не
   послаблювати `toHaveScreenshot`.
3. **[auto] T3 follow-up по 9 доступних** (тікет `t-1798592551708266700`):
   nextest floor `0.9.150` (RUSTSEC-2026-0412) + sccache лише `0.23.0+`
   документацією; по одному проєкту на банду, gate, один коміт + push.
4. **[auto] Rattle/Blood proof prototype** (тікет
   `t-1798592552550306900`): за
   [`gsv/RATTLE_BLOOD_PROOF_PROTOTYPE_2026-12-28.md`](RATTLE_BLOOD_PROOF_PROTOTYPE_2026-12-28.md) —
   чиста Rust-функція без I/O + специфікація + Kani harness (Verus лише за
   потреби), `cargo xtask gate` цифрами, один коміт + push.
5. **[auto] T11 wgpu 31** (тікет `t-1798592551970110900`): інвентаризація
   breaking changes окремою бандою; GSV-WGPU owner-gated не чіпати.
6. **[owner] T10 agentportal** (тікет `t-1798592552759313000`): створити
   repo `platinoff/gsv-agentportal` + OAuth-клієнт; built ≠ connected.
7. **[owner] Owner-gated рядки:** UIX-8.8 (блокує UIX-8.1/8.2),
   QWEN4-OWNER-14, telenetis bot token rotate + group reply ownership,
   telenetis license, rebook genpdf, TLS/mkcert `:9443`, API-ключі,
   ORR MPL-2.0, poolAI `:8091` (ECO-8.4), cargo-deny на Windows-боксі,
   видалення застарілих гілок `linux-port`/band-*, D7 owner-рядок
   `.gitignore`.

## Правила роботи (канон)

- Одна банда = один проєкт, один коміт, gate цифрами, тікет на борді
  (`claim` → `done` з evidence), push. Не звалювати кілька банд в один коміт.
  Доставка тільки git push; патчі в чат не вважаються доставкою.
- Ніколи `git add -A`; не стейджити `data/*` (крім `.gitkeep`), `.env*`,
  `*.pem`/`*.key`; секрети не ехоїти. Owner-dirty файли не чіпати.
- MSYS2 bash (`C:\msys64\usr\bin\bash.exe -lc ...`), не PowerShell;
  складні команди — скриптом під `target/` (gitignored).
- Пошук — `rg`. Формати: `.rs .md .mdc .json .js .wasm` (+ винятки
  `.toml/.html/.svg/.jsonc` шаблони). Rust-first 95–100%, stretch 96%.
- **RS27-5 вирішено і не перевідкривається:** Serde/Hyper adopt,
  Topcoat/Moka partial, Rig/Blaze defer (Blaze Windows-артефакту нема).
- Gate GSV: `cargo xtask gate` (fmt → ratio stretch-96 → deny обидва графи
  windows-gnu+linux-gnu → clippy `--all-targets -D warnings` → test).
  Gate poolAI (D4): `cargo fmt --all` · `cargo check -p poolai --lib -j1`
  default і `--features topcoat-ui,enterprise` · `cargo clippy --all-targets
  --features topcoat-ui,enterprise -- -D warnings` · `cargo test -p poolai
  --lib ui::topcoat_ui --features topcoat-ui` і
  `--features topcoat-ui,enterprise,test-utils` · `cargo run --quiet --bin
  poolai-vision-sync -- --check`.
- Тікет `done` з evidence: команди + результат. `git status` чистий у
  тому репо (або один осмислений commit). HANDOFF/NEXT оновлювати лише
  якщо змінився сталий стан.
- Самарі в чат: product · ticket · HEAD · gates · next open.

## Definition of done для наступної сесії

- Стан перевірено reality-first; розбіжності з цим промтом зафіксовано.
- Виконано щонайменше одну auto-банду з черги (або чесно зафіксовано
  блокер власника, якщо все впирається в [owner]).
- Gate зелений цифрами, один коміт + push у product repo, тікет `done`.
- Оновлений короткий звіт українською: product · ticket · HEAD · gates ·
  next open.
