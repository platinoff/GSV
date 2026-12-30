# HANDOFF — Muse у екосистемі GSV, канон стандартизації 2027

Дата: 2026-12-25. Власник: Archiebon. Самодостатній handoff:
наступна модель приймає роботу за git фактами, не за контекстом сесії.
Перший рядок звіту приймальника: яка модель реально працювала.

## Хто де працює

- Muse: Linux VM, `~/workspace/ecosystem/`, важкі гейти і банди,
  делегація, ресерч коли не знає, звіти цифрами українською.
- Власник: Windows, MSYS2 bash у OpenCode/Cursor, `S:/rust`,
  toolchain `stable-x86_64-pc-windows-gnu`, лептоп близько 8 ГБ RAM,
  інтерактив перший, важкі збірки не на його машині.
- Muse desktop підключено 2026-12-25: Muse бачить `S:\rust`,
  пише файли прямо на ПК, термінал власника не керує.
- Free AI під Windows без токенів: SubQ прибрано з OpenCode,
  DeepSeek «1214» і Muse Ember вичерпали ліміти 2026-12-25.
  Muse працює замість них, поки власник не скаже інакше.
- Доставка тільки git: гілка, push, власник стягує MSYS2,
  приймає, мерджить. Патчі в чат не скидати як доставку.

## Канон GSV

- GSV = Galaxy StarWalker Vision, Rust-first vision server + VDT kit,
  hub екосистеми. PoolAI генетичний батько, окремий сусідній продукт.
- Rust-first 95–100%, stretch мінімум 96%: runtime/API/tests/benches/
  scripts `.rs`, UI тонкий HTML/CSS/JS glue. Без Python product files,
  без Java, npm/Node не хаб. Формати: `.rs .md .mdc .json .js .wasm`.
- Edition 2021, tokio, axum, serde, tracing. Порт 9999, HTTPS 9443.
  Boxes у `src/boxes/`, MCP `gsv_mcp_openbot`.
- Пошук по коду `rg`. Git: ніколи `git add -A`, не стейджити
  `data/*` крім `.gitkeep`, `.env*`, `*.pem/*.key`, токени не ехоїти.
- Одна банда: до 10 PH-S задач одного проєкту, drain, один коміт,
  band close тести/ratio/vision-sync. Кілька банд в один коміт не звалювати.
- Gate: `cargo fmt -- --check`, `cargo clippy --all-targets`,
  `cargo test`, ratio `--stretch-96`, deny per-graph.
  Одна команда: `cargo xtask gate` / poolAI `cargo gate`.
- Інтерфейс GSV: бокси, не картки, розгортаються, Events всередині,
  кнопки зі значками зліва, клік якорить до боксу, About зі значками,
  зверху feed з PH-номером і останньою дією.
- Терміни точно: wgpu/WebGPU-mesh реальних слабких GPU смартфонів,
  не vGPU, віртуальні тільки шарди задач.
- Атрибуція точно: Muse / SubQ / DeepSeek / Muse Ember не плутати,
  звіряти trailer коміту.
- Ритуал «абракадабра» не нав'язувати, власник його давно забув.
- Порядок добробуту: захист і розблокування, коректність, покращення.
- Схеми: вся екосистема з реєстру, owner-gate/read-only окремо,
  у Messenger PNG, анімовані SVG для GitHub README.

## Канон стандартизації 2027

Джерело: GSV `docs/gsv/GSV_RUST_STANDARDS_2027.md`,
план `docs/superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`.
Стек: Rig, Blaze, Topcoat, Serde, Moka, Hyper.

RS27-5 вирішено власником і записано 2026-12-21, не перевідкривати:
Serde/Hyper adopt, Topcoat/Moka partial, Rig/Blaze defer.
Дефолт кешу ChunkLru: на 256 MiB виграв у Moka
(LRU 0.8460 / 7.16 с, Moka 0.7792 / 25.96 с), Moka тільки optional.
Blaze дав x86_64-linux артефакт, RS27-4 тільки за словом власника,
його хост Windows.

## Реєстр і доступ

16 проєктів: 10 доступних Muse для банд
(GSV, poolAI, LinFS, telenetis, rebook, llama-rs, ORR_DESKTOP,
adoreble_wifi, gsv-fruttyfly, rusty-engine),
6 owner-gate/read-only окремо
(omniroute, CoreBoard, sport-forcast, gsv-wgpu, mesh-node,
gsv-agentportal repo pending).
Owner-gate не чіпати без слова власника і доступу.

## Стан на 2026-12-25

- GSV main рухався DeepSeek docs до `7f5d98e` і далі, звіряти свіжий.
  Реєстрація agentportal: гілка `band/agentportal-registry`,
  remote `e4aeeab`, реєстр 16. Запасна доставка scaffold+tray:
  гілка `agentportal-delivery`, remote `b8e4be3`, папка `agentportal/`.
- poolAI main `c3127f7`: D1–D6 закриті DeepSeek
  (D6a security shell, D6b OAuth2, D6c SAML, D6d policies,
  D6e secret rotate). CI red тільки Playwright admin E2E і Pa11y,
  known-red легасі, запарковано до TC-9d, Test Suite обох ОС success.
- TC-9b monitoring: гілка `band/tc9b-monitoring`, remote `4b50f69`,
  gate PASS 850.1 с, 2462/0, ratio 95.87%. У main ще нема.
- TC-9b RawScript ремонт: гілка `band/tc9b-script-escape`,
  remote `afcfe8d`, 21 script сайтів, 30 сторінок verbatim,
  gate PASS 849.9 с, 2462/0, ratio 95.86%.
  При merge monitoring його RawScript злити з без-cfg варіантом.
- Черга TC-9b: jobs → grid-pricing → updates-compat → topology →
  users → config → home+login останніми → TC-9d зносить легасі.
- gsv-agentportal: proposed 2026-12-21, registered гілкою,
  scaffold built Linux і Windows власником, tray band `6f21ac5`
  файли записані прямо на ПК, тести 18/18, Windows check чистий.
  Connected: ні. Repo `platinoff/gsv-agentportal` не створено,
  GitHub App не має права створювати repo, 403.
  Далі: repo власника або git доставка, tray жива перевірка MSYS2,
  OIDC після реєстрації OAuth-клієнта власником, агентний канал.
- Застарілі гілки не видалені без слова власника:
  GSV `linux-port df6e415`, poolAI `0423e92`, ORR `668ca02`.
- Ранковий брифінг щодня близько 09:32 UTC зі свіжого GitHub/CI.

## MSYS2 прийняття власником

```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN CARGO_TARGET_DIR
cd /s/rust/<project>
git fetch origin && git checkout <band-branch> && git status -sb
cargo gate        # poolAI
cargo xtask gate  # GSV і більшість
```

## Відкриті рішення власника

Візуальна перевірка GSV shell і poolAI `/ui/*`; видалення застарілих
`linux-port`; mkcert/токени і живий тест wgpu кластера; ліцензія
telenetis; genpdf у rebook; API-ключі llama-rs/rusty-engine;
sccache/nextest; ORR MPL-2.0 exception; cargo-deny на Windows;
доступ owner-gate; OAuth-клієнт agentportal; repo agentportal.

## Правила звіту

Українською, цифрами, хешами, чесно що доставлено в remote,
що тільки локально, що заблоковано і чим. Built не дорівнює connected.
Недоставлене називати недоставленим, поки не в remote.
