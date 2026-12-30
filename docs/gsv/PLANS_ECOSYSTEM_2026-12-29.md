# Плани екосистеми GSV — сталевий стан 2026-12-29

Оновлення до [`PLANS_2027_REFRESH_2026-12-25.md`](PLANS_2027_REFRESH_2026-12-25.md)
після банд Muse 2026-12-25..29. Факти звірено з git remote і GitHub CI
2026-12-29; локальні доступні дерева fast-forwarded до remote.

RS27-5 не перевідкривається: Serde/Hyper adopt, Topcoat/Moka partial,
Rig/Blaze defer. Реєстр 16 = 10 доступних + 6 owner-gate/read-only окремо.

## 1. Сталевий стан (усі доступні дерева = origin, ahead/behind 0)

| Репо | Гілка | Head | Останній коміт |
|---|---|---|---|
| GSV | main | `65bd158` | T14 Rig/Blaze watch, RS27-5 defer пінить контракт |
| poolAI | main | `c89370b77` | Topcoat i18n EN/UK slice 4 (TC-9d) |
| LinFS | main | `0416ce2` | T8 cargo-deny 0.22.3 |
| telenetis | main | `def9436` | T8 cargo-deny 0.22.3 |
| llama-rs | master | `5bffb89` | T8 cargo-deny 0.22.3 |
| rebook | master | `f09fba1` | T8 cargo-deny 0.22.3 |
| ORR_DESKTOP | master | `3a1abde` | T8 cargo-deny 0.22.3 |
| rusty-engine | main | `4dd71cc` | clippy 1.101 xtask/workspace + T8 |
| gsv-fruttyfly | main | `5d6bd96` | T8 cargo-deny 0.22.3 |
| adoreble_wifi | main | `abb30e1` | T8 cargo-deny 0.22.3 |
| gsv-wgpu | main | `4ca98f9` | owner-gate, без remote |
| mesh-node | main | `53bf494` | owner-gate, без remote |
| omniroute | release/v3.8.50 | `b6347a2` | owner-gate/read-only |
| CoreBoard_Labs_shop | main | `f35032e` | owner-gate/read-only |
| sport-forcast | main | `ee4d9df` | owner-gate/read-only |
| gsv-agentportal | — | repo немає | registered, built, NOT connected |

- Dirty: GSV — лише цей docs-коміт + `HANDOFF_MUSE_GSV_2026-12-25.md`;
  poolAI ` M .gitignore` (owner); llama-rs `?? vendor/` (owner);
  mesh-node (owner-gate). Більше нічого.
- CI: GSV Linux CI runs 109..113 success (останній `65bd158`).
  poolAI CI run `52411566558` (run number 1819, HEAD `c89370b77`):
  15/16 job success — Rust Test Suite ubuntu+windows, Pa11y WCAG 2.2,
  OpenAPI, LOC, features — усе зелене; єдиний failure —
  Playwright admin E2E (job `162124718159`). Попередній run 1818 на
  `498611dd3` був повністю success. Розбір логу job `162124718159`:
  фази smoke 1/0, admin 28/0, a11y 26/0 — усі функціональні перевірки
  зелені; червона лише фаза **visual 5 passed / 24 failed**:
  `toHaveScreenshot` порівнює старі еталони 1020×1920 (легасі-шелл)
  з новим Topcoat-рендером 1248×… (інша ширина/висота, 58–74% пікселів).
  Це застарілі visual-baselines, а не зламаний admin E2E; чесне
  закриття = оновити еталони після візуальної перевірки власником
  (PH-S11/PH-S12), не послаблювати тест.
- Keep-live (перевірено 2026-12-29): gsv `:9999` up (PID 6576, live
  `target/live/gsv-server.exe` від 2026-12-22 21:39, uptime ~7 діб);
  telenetis up; llama-rs/rusty down; omniroute policy-down;
  poolAI `:8091` down (ECO-8.4, owner-gated). `127.0.0.1:9999` тримає
  svchost-портпроксі (PID 6016); hub слухає `192.168.2.238:9999`.

## 2. Що закрито після 2026-12-25 (прогрес Muse + синхронізація борду)

### GSV main (`65bd158`)
- `c367e2b` — реєстр 16 + плани 2026-12-25 у main; T5 закрито.
- `a4022cc` — T8 cargo-deny 0.22.3: явно `unmaintained = "all"` +
  `unsound = "all"`, per-graph windows-gnu + linux-gnu.
- `7832ebd` — Rattle/Blood proof prototype підтверджено власником (docs).
- `6ae736f` — T3: `.config/nextest.toml` `nextest-version = "0.9.150"`
  (RUSTSEC-2026-0412), контрактний тест.
- `d1abd00` — T7: toolchain floating `stable-x86_64-pc-windows-gnu`
  оновлено до 1.101.0 (MSRV не піднято), контрактний тест.
- `a32be8c` — T9: hyper 1.13.1 + ambiguous-framing guard у власному
  HTTP/1 loop (`parse_head`), 2 raw-socket контрактні тести.
- `63b4295` — T13: точний пін `topcoat = "=0.12.1"` пінить контракт
  (26 пакетів у Cargo.lock).
- `65bd158` — T14: Rig/Blaze watch; Rig 0.47.2 stable / 0.48.0-rc.3 (defer);
  Blaze 0.20261222.2 Linux x86_64 вже є, Windows артефакту нема (defer/blocked).

### poolAI main (`c89370b77`)
- `2fd2cea9a` — інтеграція всіх TC-9b Topcoat сторінок + фікс T1 telegram тесту.
- `6b3bca1c4` — 301-редиректи `/ui/admin/*` → `/admin/*` (перший слайс TC-9d).
- `59330eee1` — легасі admin-модулі викомпільовано з Topcoat-збірки.
- `a4fd44915` — admin libs + raid сторінки на Topcoat.
- `1f4fe4a1f`, `b898bb847`, `abb8aa7a7`, `c0ac794d3` — e2e селектори
  під Topcoat DOM, анотації failing тестів.
- `3faf6f282`, `0a5904c7f` — Pa11y фази обмежені й паралельні; CI Pa11y зелений.
- `5de454760` — strip symbols у dev/test профілях (ubuntu disk-full).
- i18n EN/UK слайси 1–4: `1e23c6908`, `3745057ed`, `3134fed61`, `c89370b77`.
- `498611dd3` — T8 cargo-deny 0.22.3 у poolAI.
- Тікет TC-9 на борді закрито з evidence (борд-синк 2026-12-29).

### T8 по всій екосистемі (10/10 доступних)
- GSV `a4022cc`, poolAI `498611dd3`, LinFS `0416ce2` (gate PASS 406.2 с
  холодний, 59/0/0, ratio 96%), telenetis `def9436`, llama-rs `5bffb89`,
  rebook `f09fba1` (PASS 147.6 с, 173/0/0), ORR_DESKTOP `3a1abde`
  (PASS 16/0/2), rusty-engine `99bcc1c` + `4b03a81`/`4dd71cc`
  (PASS 36.74 с, 418/0+47 ignored), gsv-fruttyfly `5d6bd96`,
  adoreble_wifi `abb30e1`.

### Борд тікетів (оновлено 2026-12-29)
- Закрито: TC-9 (evidence вище) + три progress-тікети синку
  (Muse GSV T3/T7/T8/T9/T13/T14, T8×9 екосистема, poolAI TC-9d).
- Відкрито в backlog:
  - `t-1798592551708266700` T3 follow-up: nextest 0.9.150 + sccache 0.23.0
    floor для решти 9 доступних проєктів.
  - `t-1798592551970110900` T11: wgpu 31 міграція окремою бандою.
  - `t-1798592552214059700` poolAI Playwright admin E2E remaining red
    на `c89370b77` (run `52411566558`).
  - `t-1798592552550306900` Rattle/Blood proof prototype: чиста Rust-функція +
    Kani harness + gate цифрами.
  - `t-1798592552759313000` T10 gsv-agentportal connected (owner-gated:
    repo + OAuth-клієнт; built ≠ connected).
- Лишаються owner-gated/open: UIX-8.8 (блокує UIX-8.1/8.2), QWEN4-OWNER-14,
  telenetis bot token rotate + group reply ownership.

## 3. Черга далі (за добробутом)

### P0 захист/розблокування
1. poolAI Playwright admin E2E (`t-1798592552214059700`): функціональні
   фази (smoke 1/0, admin 28/0, a11y 26/0) уже зелені; лишились 24
   visual-baseline фейли (`visual.spec.ts`, старі 1020×1920 еталони проти
   Topcoat 1248×…). Оновити еталони після візуальної перевірки власником
   (PH-S11/PH-S12), один коміт + push; не послаблювати `toHaveScreenshot`.
2. T3 follow-up по 9 проєктах (`t-1798592551708266700`), по банди.
3. Owner «слово»: візуальна перевірка GSV shell і poolAI `/ui/*` на живому
   хабі; після неї — закриття візуального хвоста.

### P1 коректність
4. Rattle/Blood prototype band (`t-1798592552550306900`).
5. T11 wgpu 31 (`t-1798592551970110900`) — інвентаризація breaking окремо.
6. T10 agentportal (`t-1798592552759313000`) — чекає repo `platinoff/gsv-agentportal`
   і OAuth-клієнт від власника.

### P2 покращення / owner-gated
- Wgpu/WebGPU кластер: HTTPS 9443 mkcert, токени, живий тест телефонів.
- sccache локальний замір на слабкому лептопі (T12), nextest на боксі.
- telenetis ліцензія; rebook genpdf; API-ключі llama-rs/rusty-engine;
  ORR MPL-2.0 exception; cargo-deny на Windows-боксі власника;
  видалення застарілих гілок `linux-port` (лише за словом власника).
- Owner-gate 6 не чіпати без доступу і слова власника.

## 4. Відкриті рішення власника

Візуальна перевірка GSV shell і poolAI `/ui/*`; repo agentportal + OAuth-клієнт;
видалення застарілих `linux-port`/band-гілок; mkcert/токени і живий тест wgpu
кластера; ліцензія telenetis; genpdf rebook; API-ключі llama-rs/rusty-engine;
sccache/nextest на боксі; MPL-2.0 ORR; cargo-deny Windows; доступ owner-gate;
D7 owner `.gitignore` рядок.

## 5. Локальна перевірка 2026-12-29 (ця сесія)

- GSV `cargo xtask gate` на `65bd158` + docs-синк: **PASS 231.5 с**
  (fmt 5.2 с · ratio 99.27% rust 90024 / product 90687, stretch-96 ·
  deny 23.5 с обидва графи license/ban/advisory err 0, warn lic 1 ban 26
  adv 0 · clippy 7.5 с · test 195.1 с), **1270 passed / 0 failed /
  11 ignored**. Windows-хост MSYS2, toolchain floating
  `stable-x86_64-pc-windows-gnu`; перший прогін із холодною збіркою
  перевищив ліміт часу shell (компіляція 381 с + lib 132 с), теплий
  повтор пройшов повністю (перший фейл E0463 на холодній збірці був
  через нестачу RAM ~1 GB при паралельних лінках; `CARGO_BUILD_JOBS=2` +
  `RUST_TEST_THREADS=2` стабілізували).
- Локальні дерева синхронізовані з remote (`git pull --ff-only`),
  ahead/behind 0.
- Живий хаб `:9999` і `/sys` перевірено браузером: shell рендерить
  ліву навігацію з іконками та 40 боксів (Ops/Vision/Sprint/Studio/All,
  feed PH-S1987..PH-S1983, версія 0.249.0, uptime ~167 год, next
  PH-S3139, останній коміт 65bd158); `/sys` Ecosystem Monitor показує
  hub CPU 79.8%, RAM 93%, disk 15.4 GiB free, mesh 0/2 alive, версія
  0.249.0. Хаб живий на старій live-збірці від 2026-12-22 (PID 6576);
  своп live не робився — поточний main перевірено `cargo xtask gate`.
