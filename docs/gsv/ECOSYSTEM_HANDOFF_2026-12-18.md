# Екосистемний handoff 2026-12-18 — Muse (Linux) → SubQ (Windows)

Власник скаже SubQ: **«продовжуй згідно планів»**. Цей документ — порядок
приймання всієї роботи Muse у Linux за 2026-12-18. Деталі по кожному
проєкту — блок «🔴 ПРИЙМАННЯ 2026-12-18» на початку його
`HANDOFF_NEW_SESSION.md`. Автор: Muse (Linux); Windows-гейт і merge —
SubQ на `S:/rust`, MSYS2 bash, `stable-x86_64-pc-windows-gnu`.

> **Оновлення 2026-12-19 (друга хвиля):** читати останній розділ цього
> документа — «Стан на 2026-12-19 вечір». Він скасовує застарілі місця
> нижче: міст GitHub працює, усі 10 гілок `linux-port` уже в GitHub,
> deny.toml і cursor rules докрито повністю: власні правила у 10 з 10
> (ORR закрито 2026-12-19 після явного «так» власника).

## Міст GitHub (перше, що перевірити)

- OAuth platinoff підключено, але GitHub App не встановлено на репозиторії:
  create_branch дає `403 Resource not accessible by integration`.
- Власник має відкрити https://github.com/apps/meta-muse-ai/installations/new
  залогіненим як platinoff, вибрати проєкти екосистеми, Contents Read & write.
- Після цього Muse пушить гілки `linux-port` (snapshot-push змінених
  UTF-8 файлів), SubQ робить `git fetch` і приймає по таблиці нижче.
- Поки гілок на remote нема — робота існує тільки локально у Muse;
  не вважати її втраченою і не переробляти.

## Порядок приймання (по одному проєкту, одна банда = один merge)

Для кожного: `git fetch && git checkout linux-port` → MSYS2-гейт
`cargo fmt --all -- --check` → `cargo clippy --all-targets -- -D warnings`
→ `cargo test` → ratio loc-audit `--stretch-96` де є → merge `--no-ff` у
базову гілку → push → видалити `linux-port` локально й на remote →
рядок про merge у handoff проєкту. Гейт червоний = не мерджити, першу
помилку в handoff, фікс окремою бандою. `git add -A` заборонено,
`data/*`/`.env*`/ключі не стейджити, Windows-гілки коду дослівно.

| # | Проєкт | База | HEAD linux-port* | Linux-гейт Muse | Головний Windows-ризик |
|---|---|---|---|---|---|
| 1 | GSV | main | 15e55b7 | 1246/0, clippy 0, ratio 99.41%, deny ok/ok/ok обидва графи | cfg(windows) не компілювався на Linux, включно schannel-TLS; jiff windows-граф тільки deny-рівень |
| 2 | poolAI | main | 5448f14 | lib 641/0, clippy 0, ratio 95.78% | повний test-ci тільки CI; chrono лишився (див. нижче) |
| 3 | LinFS | main | 2db55f0 | 54/0, ratio 96%, deny ok/ok | Win32 I/O; ratio впритик |
| 4 | telenetis | main | 017aedc | 333/0, clippy 0, chrono з lock геть | docker build не підтверджено; ліцензія не заявлена |
| 5 | rebook | master | 51629b9 | 169/0 | long-loca subset-розміри PDF; chrono транзитивно через lopdf |
| 6 | llama-rs | master | cf49be9 | 73/0, ratio 99.58%, deny ok/ok | build.rs.patch + libclang |
| 7 | ORR_DESKTOP | master | 36cc7fe | 15/0, deny ok/ok | tray/capture тільки Windows; MPL-2.0 exception (option-ext) — огляд власника |
| 8 | adoreble_wifi | main | c39b768 | 30/0, deny ok/ok (без openssl-бана) | WiFi-специфіка; linux-граф тягне openssl через reqwest native-tls |
| 9 | gsv-fruttyfly | main | 7307599 | 247/0, clippy 0, ratio 95.31%, deny ok/ok | ratio впритик; банда мухи чекає дозволу власника |
| 10 | rusty-engine | main | de93b9e | 416/0, clippy 0, deny ok/ok | звірити кількість тестів на Windows |

\* HEAD після банд добробуту 2026-12-18 (LAN-безпека + dep-health);
docs-коміт цього індексу лягає зверху GSV `linux-port`.

## Банди добробуту 2026-12-18 (коміти поверх handoff-комітів)

| Проєкт | Коміти | Що |
|---|---|---|
| GSV | `3e56286`, `15e55b7` | LAN identity guard + HTTPS :9443; chrono → jiff 1, chrono з lock геть, advisories чисто обидва графи |
| poolAI | `5448f14` | raft shared-secret auth, PBKDF2 паролі, TLS fail-closed |
| LinFS | `2db55f0` | LICENSE (MIT) + deny.toml (OFL-1.1/epaint exception), ok/ok |
| telenetis | `e898814`, `017aedc` | `TELENETIS_HOST` + гучні startup-warning-и; chrono+chrono-tz → jiff 1, chrono з lock геть |
| rebook | `51629b9` | docs: chrono тільки транзитивно через lopdf, виходить із genpdf-бандою |
| llama-rs | `50dbe04`, `cf49be9` | deny.toml ok/ok; opt-in API key + CORS за прапором у llama_serve |
| ORR_DESKTOP | `36cc7fe` | deny.toml ok/ok (BSD-2 openh264; MPL-2.0 scoped exception option-ext — власнику на огляд) |
| adoreble_wifi | `c39b768` | deny.toml ok/ok без openssl-бана: linux-граф реально тягне openssl (reqwest native-tls), TLS-split запропоновано окремою бандою |
| gsv-fruttyfly | `a4d63e7`, `7307599` | LAN-токен 128 біт CSPRNG + constant-time compare; deny.toml ok/ok обидва графи |
| rusty-engine | `fc2d0ff`, `de93b9e` | opt-in `--api-key`/`RUSTY_API_KEY` на rusty serve; deny.toml ok/ok обидва графи |

### Стан chrono (RUSTSEC-2026-0543) і deny.toml

- **chrono вийшов повністю:** GSV, telenetis (обидва на jiff 1, wire
  RFC3339 `Z` замість `+00:00`).
- **chrono лишився:** poolAI — пряма залежність у 4 місцях (112 файлів,
  ~258 посилань) + транзитивно aws-sign-v4/k8s-openapi/teloxide-core;
  план 3–4 банди, повний вихід із lock залежить від апстрімів.
  rebook — тільки транзитивно через lopdf, 0 прямого використання,
  виходить разом із owner-gated genpdf-бандою.
- **deny.toml є:** GSV, LinFS, ORR_DESKTOP, adoreble_wifi, llama-rs,
  gsv-fruttyfly, rusty-engine (усі ok/ok licenses+bans на
  windows-gnu+linux-gnu; adoreble без openssl-бана, див. вище).
- **deny.toml нема:** poolAI (граф ~730 пакетів, allowlist окремою
  бандою), telenetis (можна наступною бандою за зразком GSV після
  відповіді про ліцензію), rebook.

GSV альтернатива: гілка `linux-port-bands` (55e35ff..f3a5d09) — Linux-порт
розрізаний по бандах, але без README/SECURITY (e2ec4c7) і кластера
(9c2e9cc). Канонічна повна — `linux-port`; якщо власник обере банди —
cherry-pick e2ec4c7+9c2e9cc перед merge, другу гілку видалити.

## Owner-gate проєкти (без доступу, не чіпати)

| Проєкт | Стан |
|---|---|
| omniroute | read-only, policy-down за його AGENTS; тільки інвентаризація |
| mesh-node | нема remote/доступу |
| gsv-wgpu | нема remote/доступу |
| CoreBoard (coreboard_labs_shop) | приватний, нема доступу |
| sport-forcast | приватне джерело; публічний тільки sport-forcast-bin |

## Відкриті рішення власника (SubQ не приймає сам)

1. **RS27-5** — adopt/partial/defer по Rig, Blaze, Topcoat, Serde, Moka,
   Hyper. Рекомендації Muse: Serde/Hyper adopt, Topcoat/Moka partial,
   Rig defer як залежність, Blaze defer/blocked (нема x86_64 артефактів).
   Brief у плані `docs/superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`.
   Після RS27-5: Linux CI окремою бандою (дизайн готовий у brief).
2. **Вибір репозиторіїв GitHub App** — без нього пушів нема (див. міст вище).
3. **GSV гілка**: `linux-port` ціла чи `linux-port-bands` розрізана.
4. **Муха (gsv-fruttyfly)**: пряме «дозволяю збірку/тести/git» для банди
   4 покращень (placement/probe/upload/gather) — аудит у її handoff.
5. **rebook genpdf-fallback** видалення (разом із ним виходить
   транзитивний chrono через lopdf). **chrono**: GSV/telenetis уже на
   jiff; лишився poolAI — план міграції 3–4 банди (ui-core/ui-wasm →
   solana-adapter+корінь → тести; транзитивні тримачі чекають апстрімів),
   старт — рішення власника. **Ліцензія telenetis** ніде не заявлена
   (немає LICENSE) — яка? Решта екосистеми MIT. **ORR MPL-2.0
   exception** (option-ext) у deny.toml — огляд/підтвердження.
   **adoreble_wifi TLS-split** (rustls поза Windows за telenetis-патерном)
   — окрема банда за дозволом. **poolAI deny.toml** — окрема банда
   збору allowlist (~730 пакетів).
6. **Кластер HTTPS**: механізм зроблено (банда захисту хаба): HTTPS
   `:9443` того ж роутера, rustls+PEM поза Windows, schannel+PKCS#12 на
   Windows, рецепт mkcert-CA у `SECURITY.md`. Власнику: сертифікат з SAN
   LAN-адреси + CA на обидва смартфони, живий тест
   `https://<lan>:9443/wgpu` за планом у
   `docs/gsv/WGPU_CLUSTER_WEAK_NODES_2026-12-18.md`.

## Безпека: топ відкритих знахідок (деталі — SECURITY.md кожного репо)

1. 🟠 poolAI: raft shared-secret auth, PBKDF2 і TLS fail-closed зроблено
   (`5448f14`); лишилось: дефолтна збірка dev-only (без jwt/https токени
   непідписані, plain HTTP 0.0.0.0:8080) — прод-мінімум у SECURITY.md,
   chrono unmaintained і відсутній deny.toml (див. стан вище).
2. 🟡 GSV: identity-guard зроблено 2026-12-18 — потужні/мутаційні роути
   з LAN вимагають `GSV_HUB_TOKEN` або peer своєї машини, без токена
   fail-closed; читання + кластерний lane відкриті за дизайном, `:9999`
   ніколи в інтернет. Залишок: UI token entry, rate-limit/ротація.
3. 🟡 LAN-поверхні: telenetis :9800 read-API без auth за дизайном
   (host/warning-и зроблено); llama_serve і rusty serve мають opt-in
   API key (увімкнути для пірів — рішення власника); fruttyfly токен
   тепер CSPRNG (query-форма в URL лишилась — рішення власника).
4. ✅ Вже закрито Muse: rebook zip 9.10 (8 vulnerability), adoreble
   constant-time токен, llama-rs AtomicU64 замість static mut, yanked/RUSTSEC
   dep-банди, deny.toml у 7 проєктах, chrono → jiff у GSV і telenetis.
   Секретів у трекед-файлах не знайдено ніде.

## Канон нагадування

Одна банда ≤10 задач одного проєкту → drain → один коміт → гейт
fmt→clippy→test→ratio → vision-sync. Rust 95–100%, stretch ≥96%.
Пошук коду `rg`. Тригер «абракадабра» власник забув і не хоче ритуалу —
делегація і дисципліна банд замість нього.

## Автоматизація гейту 2026-12-18 вечір (Muse Linux)

Власник: «Шукай, автоматизуй» (+ оптимізуй). Тепер у **всіх 10 доступних
проєктах гейт — одна команда** з таймінгами кроків, fail-fast і чесним
PASS/FAIL/SKIP; SubQ під Windows ганяє її замість ручного ланцюжка
(MSYS2, `unset RUSTUP_TOOLCHAIN`, `cd /s/rust/<проєкт>`):

| Проєкт | Команда | Коміт | Гейт Linux |
|---|---|---|---|
| GSV | `cargo xtask gate` (`--quick`) | `e3c3439` | 1249/0, ratio 99.41%, deny err 0 обидва графи |
| poolAI | `cargo gate` (`--quick`, `--test-ci`) | `6c8d7c9` | lib 643/0, ratio 95.79%, deny SKIP (нема deny.toml) |
| LinFS | `cargo xtask gate` | `dbee468` | 54/0, ratio 96% stretch |
| telenetis | `cargo xtask gate` | `0bbaeff` | 333/0, deny SKIP (нема deny.toml) |
| rebook | `cargo xtask gate` | `66807c1` | 169/0, deny SKIP (нема deny.toml) |
| ORR_DESKTOP | `cargo xtask gate` | `03a0c8f` | 15/0, deny ok/ok |
| adoreble_wifi | `cargo xtask gate` (= verify) | `c88de0d` | 30/0, deny ok/ok |
| gsv-fruttyfly | `cargo xtask gate` | `738be9d` | 247/0, ratio 95.34%, deny ok/ok |
| rusty-engine | `cargo xtask gate` | `7ab4474` | 414/0, deny ok/ok |
| llama-rs | `cargo xtask gate` | `8c35257` | 78/0, ratio 99.60%, deny ok/ok |

Канон deny у гейті: per-graph `cargo deny --target <triple> check
licenses bans` за `[graph] targets` з deny.toml; голий `cargo deny check`
дає фантомні фейли, advisories — зона OSV-радара. Нема інструмента або
deny.toml — чесний SKIP, не фейковий PASS. Linux CI не вмикався: коли
власник дасть слово після RS27-5, CI буде тонким glue поверх цієї команди.

Оптимізація з виміром: rusty-engine `[profile.dev/test] debug=1` —
чиста збірка −19%, target −25% (перший прогін після зміни довгий,
одноразова перекомпіляція). fruttyfly профіль incremental=false/debug=1
виміряно правильний для слабкого заліза, не чіпався. llama-rs debug=1 —
рішення власника (одноразовий CMake C++ rebuild). Ресерч: mold для
Windows не існує (ELF-only), sccache — найперспективніша інсталяція на
бокс власника, nextest — за бажанням (лише прогін тестів, без doctests).

## Доставка в GitHub — 2026-12-19

Власник дав доступ GitHub App. Усі 10 гілок `linux-port` доставлено
snapshot-комітами поверх актуального remote main/master; дерева на GitHub
ідентичні локальним мерджам. Історія банд лишилась у локальних гілках,
SHA вказані у повідомленнях snapshot-комітів.

| Проєкт | Гілка | Snapshot |
|---|---|---|
| GSV | linux-port | 72e81495902c2de1361468baa4c1f95074539d55 |
| poolAI | linux-port | 69ef60f41a2b5102a178f40e9abcd7cfe884c6d4 |
| LinFS | linux-port | c9be07fdcc1df58b657ff93512dfbaf14ec0f7ad |
| telenetis | linux-port | 2a68c96b302d25ca37e95c5823ed426482c4a130 |
| rebook | linux-port | ad4d7ea4fe436c103755e161ca77c4d00de89de6 |
| llama-rs | linux-port | 567d3cdaebb5a6dbad26ef6bf676d59b5afbb1a7 |
| ORR_DESKTOP | linux-port | 2b1e8383369423608cf743c935611df293713a37 |
| adoreble_wifi | linux-port | 68c96a45d40c43042d5ce6c5d9d88cfb208e3c46 |
| gsv-fruttyfly | linux-port | f1d6abf65f52e42abdb0064a22f27f6d36e9fa9b |
| rusty-engine | linux-port | f8c22e187f5778d4772aab5295e38a21f609fc83 |

Виняток: llama-rs `.github/workflows/ci.yml` не доїхав — у GitHub App нема
дозволу workflows (403). SubQ застосовує цю зміну локально або власник
додає дозвіл.

SubQ: fetch, приймай гілки по таблиці, MSYS2-гейт однією командою,
merge у main, видалити linux-port. RS27-5 і owner-gate без власника не чіпати.

## Стан на 2026-12-19 вечір — друга хвиля банд (Muse Linux → SubQ)

Цей розділ — актуальний стан приймання; попередні розділи лишаються
історією. Хеші звірено `git ls-remote` 2026-12-19 перед цим docs-комітом.

- **Усі 10 гілок `linux-port` у GitHub.** SubQ ще не мерджив жодної,
  базові `main`/`master` не рухались (GSV main `fc4314e`).
- **GSV `8f6a5c4`** — оптимізація перемикання груп (паралельний
  wire-fetch, 5-с кеш, миттєвий відгук на клік) поверх фікса вкладок/all;
  SubQ перевіряє швидкість під Windows, приймає першим зі скріншотом
  власнику. Цей docs-коміт лягає зверху тієї самої гілки snapshot-ом.

### Банди 2026-12-19 поверх першої доставки

| Проєкт | Remote `linux-port` | Що додано | Linux-гейт |
|---|---|---|---|
| poolAI | `b3be2da` | `deny.toml` + per-graph cargo-deny у gate; chrono ignore RUSTSEC-2026-0543 з планом міграції | PASS 643/0, ratio 95.82% |
| telenetis | `6e81c4b` → `7b1194c` | deny.toml; потім власні cursor rules | 333/0 |
| rebook | `9bb7fb8` | deny.toml, 6 ignore ланцюжка genpdf/lopdf | 169/0 |
| adoreble_wifi | `b4cf916` → `6561624` | TLS-split (openssl поза обома графами); потім cursor rules | 30/0 |
| LinFS | `1058ca8` | власні cursor rules | 54/0, ratio 96% |
| llama-rs | `7a4e000` | власні cursor rules | 78/0, ratio 99.60% |
| rusty-engine | `899d09f` | власні cursor rules | 414/0 |
| gsv-fruttyfly | `b3097b9` | власні cursor rules | 247/0, ratio 95.34% |
| ORR_DESKTOP | `2b1e838` → `668ca02` | власні cursor rules (сесія/банда/гейт + рекордер), власник сказав «так» | PASS 15/0, deny ok/ok |
| GSV | `8f6a5c4` (+ цей docs) | фікс вкладок/all + оптимізація перемикання груп | PASS (див. HANDOFF) |

- **deny.toml тепер у всіх 10 доступних проєктах.** Власні cursor rules
  тепер у **10 з 10**.
- **ORR_DESKTOP cursor rules — закрито 2026-12-19:** власник явно сказав
  «Так, продовжуй в ORR_DESKTOP»; два власні `.mdc`
  (`orr-session`, `orr-recorder`) закомічено локально `f186c85`,
  snapshot у `linux-port` — `668ca02`, гейт PASS 15/0. Автоматизація
  правил по екосистемі завершена.
- **Owner-gate/read-only без змін:** omniroute — policy-down, тільки
  інвентаризація; coreboard_labs_shop і sport-forcast — private, без
  доступу; gsv-wgpu і mesh-node — без remote. Не чіпати без власника.

### Порядок приймання SubQ («продовжуй згідно планів»)

1. `git fetch` усіх 10 репозиторіїв; звірити `linux-port` з таблицею вище.
2. **GSV першим:** MSYS2-гейт однією командою `cargo xtask gate`, живий
   сервер, перевірка швидкості перемикання груп, скріншот власнику.
3. Далі по одному проєкту: гейт однією командою проєкту (poolAI —
   `cargo gate`, решта — `cargo xtask gate`) → merge у базову гілку →
   push → видалити `linux-port` локально й на remote → рядок про merge
   у handoff проєкту. Одна банда = один merge, кілька проєктів в один
   коміт не звалювати.
4. Гейт червоний = не мерджити; першу помилку в handoff проєкту, фікс
   окремою бандою. `git add -A` заборонено, `data/*`/`.env*`/ключі не
   стейджити.
5. **cargo-deny має бути встановлений на Windows-боксі SubQ**, інакше
   deny-крок чесно SKIP — а SKIP не є прийманням deny-банд.

### Відкриті рішення власника (SubQ сам не приймає)

1. **RS27-5:** шість слів adopt/partial/defer (Rig, Blaze, Topcoat,
   Serde, Moka, Hyper); після них Linux CI — го чи ні.
2. **Ліцензія telenetis** — яка (LICENSE досі нема).
3. **rebook:** видалення genpdf (разом виходить транзитивний chrono
   через lopdf і 6 deny-ignore).
4. **Кластер:** mkcert/CA на смартфони + `GSV_HUB_TOKEN` /
   `POOLAI_RAFT_SECRET` (значення не в git, не в чат).
5. **API-ключі llama-rs / rusty-engine:** обов'язкові чи opt-in.
6. **sccache / nextest** на боксі власника; **llama-rs `debug=1`**
   (одноразовий CMake C++ rebuild).
7. **ORR_DESKTOP:** MPL-2.0 exception (option-ext) у deny.toml
   (cursor rules закрито, «так» отримано 2026-12-19).
8. **Доступ до owner-gate проєктів** (omniroute, coreboard_labs_shop,
   sport-forcast, gsv-wgpu, mesh-node).
9. **cargo-deny на Windows-боксі SubQ** — встановити, інакше deny SKIP
   не приймання (див. порядок вище).

## План гріду екосистеми 2026-12-19 (Muse Linux, docs-банда)

- `docs/gsv/ECOSYSTEM_GRID_PLAN_2026-12-19.md` — ролі вузлів
  (лептоп Windows MSYS2 + SubQ, смартфони WebGPU, Muse Linux,
  GitHub шина), делегація, гілки/приймання, sccache/nextest,
  Linux CI після RS27-5, mkcert/токени/LAN, порядок автоматизації,
  рішення власника окремо. Код GSV не рухався, поки SubQ міряє
  швидкість; порядок приймання гілок без змін, GSV першим.

## wgpu-вузол і ресурси 2026-12-19, перейменовано 2026-12-20 (Muse Linux, docs-банда)

- `docs/gsv/WGPU_NODE_FORMAT_2026-12-19.md` — інвентар wgpu
  ресурсів за реєстром і mesh-доками, чесно зламане/невідоме
  (Pi 4 SD dead, бекап образу на боксі; «5.4»/Iceman — питання
  власнику), формат wgpu/WebGPU-вузла одним envelope для смартфона,
  слабкого Wi-Fi хоста і майбутніх native-агентів. Код GSV не
  рухався до замірів SubQ; порядок приймання без змін, GSV першим.

## Стан на 2026-12-20 (SubQ Windows) — GSV закрито, Muse на ліміті до 25-го

- **GSV прийнято й закрито:** `main` = `86a7506` (локально і `origin`),
  `linux-port` видалено на remote, accept-гілка локально; дерево чисте.
  Гейт: **`cargo xtask gate` PASS 664.7 s** (fmt 5.6 · ratio 99.27 % ·
  deny обидва графи 0/0/0 · clippy 8.1 · test 625.6).
- **Швидкість груп** (`:9999`, холодний/повторний, с): Ops 2.14/2.62 ·
  Vision 0.23/0.26 · Sprint 0.44/0.65 · Studio 6.31/6.98 · All 6.74/10.75.
  Миттєвий відгук вкладки працює; All = 40 боксів; консоль без
  `@click`-помилок. Повторні кліки не швидші: TTL кешу 5 с < рендер.
- **Muse недоступний до 2026-12-25** (ліміт): нових `linux-port` комітів
  до того не буде. Приймання решти 9 не чекає на нього — гілки вже
  в GitHub; порядок нижче незмінний (poolAI першим серед решти,
  повний suite `cargo gate`).
- **ORR_DESKTOP cursor rules закрито:** власник дав «так» 2026-12-19,
  обидва `.mdc` у `linux-port` (`668ca02`), 10/10. Рядок «ORR rules
  open» у попередньому стані застарілий.
- Owner-gate без змін: omniroute, coreboard_labs_shop, sport-forcast,
  gsv-wgpu, mesh-node; RS27-5 не чіпався. Термін — wgpu/WebGPU-вузол.

## Приймання `linux-port` 2026-12-20 (SubQ Windows, MSYS2) — 8 проєктів прийнято, rebook відкладено

Тікет борди **`t-1797783565292286700`** (ECO-ACCEPT 2026-12-20) → `done`.
Усі гейти — на Windows-боксі власника (MSYS2 bash, PATH
`/c/Users/plati/.cargo/bin:…`, `unset RUSTUP_TOOLCHAIN`; `cargo-deny 0.20.2`
встановлено, тож deny-кроки справді виконувались, не SKIP). Кожен проєкт:
`git checkout origin/linux-port` → `cargo xtask gate` (або `cargo gate` у
poolAI) → `--no-ff` merge у базову гілку → push → `linux-port` видалено
локально й на remote → рядок у handoff проєкту (окремим комітом, запушено).
`git add -A` не використовувався; `data/*`, секрети, RS27-5 і owner-gate
проєкти не чіпалися.

| Проєкт | База | Merge SHA | Handoff HEAD | Гейт (Windows) |
|---|---|---|---|---|
| poolAI | `main` | `bce804c18` | `6a6a2cba9` | PASS 249.0s — fmt 6.6 · ratio 95.83% (floor ok) · deny обидва графи ok · clippy 79.8 · lib test 639/0/1 ignored; vision canon sync `9b48a8d5e`/`19ab9088c` (manifest rev 515; FM 514→515) |
| LinFS | `main` | `0dd302f` | `3f6cdcb` | PASS 167.3s — fmt 3.3 · clippy 57.0 · test 72.9 (усі крейти 0 failed) · deny ok/ok 13.1 · loc-audit 96% stretch |
| telenetis | `main` | `6d4c843` | `ec2acf1` | PASS 121.5s — fmt 3.5 · clippy 53.3 · test 333/0 (317 lib + 16 integration) · deny ok/ok 9.9+9.9 |
| llama-rs | `master` | `f3a682a` | `80184a6` | **PASS 37.50s warm** (холодна: clippy 476.58s + test-компіляція 480.89s) — fmt 3.24 · clippy 6.57 · test 5.97 (78/0: 43+11+4+4+9+6+1 doctest) · deny 21.66 ok/ok · ratio 99.50% (rs 6401 + js/json 32) |
| ORR_DESKTOP | `master` | `2e3c9c0` | `1bc82a8` | PASS 144.6s — fmt 4.1 · clippy 96.7 · test 20.4 (34/0 + 2 ignored perf probes; реальні WGC/GDI/OpenH264/muxide тести) · deny ok/ok 10.0+10.2 |
| adoreble_wifi | `main` | `0c216fe` | `547edfe` | **PASS 163.8s** повторно з `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu` — fmt 3.8 · clippy 58.9 · test 77.9 (31/0) · deny ok/ok 10.4+9.5 |
| gsv-fruttyfly | `main` | `7ff944f` | `0ef6b23` | PASS 129.96s — fmt 3.22 · clippy 38.12 · test 66.47 (247/0) · deny 22.15 ok/ok · ratio 95.34% (gate ≥ 95%) |
| rusty-engine | `main` | `7685df6` | `75bc761` | PASS 81.64s — fmt 4.10 · clippy 22.71 · test 32.60 (416/0 + 47 ignored real-model/pack evidence) · deny 22.23 ok/ok |

**Чесні примітки по двох перших FAIL (не зміни гілки, обидва задокументовано в handoff проєктів):**
- **llama-rs:** перший прогін упав на `xtask` тесті `loc_ratio_counts_the_rust_share`
  (17.51% → 29.75%): локальний walk рахує pre-existing gitignored/untracked
  робочі дерева `vendor/` (203 MB, 2026-12-07, `llama-cpp-2 0.1.162`/`sys 0.1.161`,
  не в Cargo.lock: lock пінить `0.1.156`/`0.1.161`) і `llama.cpp-master/`
  (walk пропускає лише `target/.git/.llvm/.cmake`). Гейт повторено з обома,
  тимчасово перенесеними в `target/accept-local-backup` (потім повернуті на
  місце, обидва на диску). Окрема банда (не ця): додати `vendor`/`llama.cpp-master`
  у skip-list `loc_ratio` або прибрати локальні копії. `.github/workflows/ci.yml`
  свідомо не входив у snapshot (GitHub App без workflows дозволу).
- **adoreble_wifi:** перший прогін упав на лінкуванні (`link.exe` exit 101):
  `rust-toolchain.toml` має host-agnostic `channel = "stable"`, а дефолтний
  rustup-host боксу — `x86_64-pc-windows-msvc` без MSVC build tools. Файл гілка
  не змінювала; історично проєкт збирається на gnu. Повторено з
  `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu` — PASS. Власнику: або MSVC
  build tools, або gnu toolchain (як у GSV).

**rebook прийнято 2026-12-21 (останній з 9):** owner WIP закомічено як
`86e1721` (zip 8.6→9.9, адаптація epub/shelf/viewer; fmt чисто, clippy без
помилок, `cargo test` 167/0), потім merge `origin/linux-port` (`998c626`) —
`f075138`. 5 конфліктних WIP-файлів вирішено на користь гілки: вона несе ту
саму zip-адаптацію на **9.10**, вже гейтовану на Linux. `cargo xtask gate`
**PASS 85.8s** (fmt · clippy · test · deny ok). `master` запушено,
`origin/linux-port` видалено.

**Відкладено:**
- Owner-рішення без змін: telenetis license, rebook genpdf, TLS/mkcert,
  API keys, ORR MPL exception.
- poolAI: локальна незакомічена строка власника в `.gitignore`
  (`+data/poolai-8091.log`) не чіпалась і не стейджилась.

## Пост-приймальний CI-аудит і фікс 2026-12-20 (SubQ Windows)

Після merge-ів перевірено GitHub Actions усіх прийнятих репо (API, токен із
`git credential fill`, `gh` не встановлено):
- **Зелено:** telenetis #7 (`ec2acf128`), ORR_DESKTOP #17 (`1bc82a8b1`),
  adoreble_wifi #24 (`547edfeee`), gsv-fruttyfly #11 (`0ef6b232a`),
  rusty-engine #44 (`75bc76174`). LinFS не має `.github/` (Actions 0 runs).
- **poolAI CI #1773** (run 50650858360, `main` `6a6a2cba9`): FAIL на блокуючому
  `Lint with clippy (cloud-sdk feature)` обох ОС — `src/cloud/providers/aws.rs`
  від банди chrono→jiff 6 передавав jiff `UtcTimestamp` у `AwsSign::new`
  (`aws-sign-v4 0.3` вимагає `chrono::DateTime<Utc>`, E0308) і кликав
  `Timestamp::format` (у jiff немає, E0599). **Виправлено** тікетом
  `t-1797786888418327400` → `done`: first-party SigV4 signer
  `src/cloud/providers/aws_sigv4.rs` (jiff + `hmac`/`sha2`/`hex`/`reqwest::Url`),
  `aws-sign-v4` прибрано з `Cargo.toml`/фічі `cloud-sdk`/`Cargo.lock` (−118
  рядків), `X-Amz-Date` через `strftime`, `deny.toml`-коментар і cloud-доки
  оновлені; коміти `de6b09196` (фікс) + `948771bd4`/`3c1629f06` (vision canon
  rev 516). Верифікація Windows: `cargo check --lib --features cloud,cloud-sdk`
  PASS 475s · `cargo clippy --all-targets --features cloud,cloud-sdk -- -D warnings`
  PASS 440s · SigV4-тести 2/2 (документований AWS-вектор) · `cargo gate` PASS
  199.2s (fmt 6.3 · ratio 95.83% floor PASS · deny обидва графи PASS · clippy
  54.2 · lib 639/0/1 ignored). Новий CI run 50659951590 (#1774) на `3c1629f06`:
  `Check Features (cloud,cloud-sdk)` success, `Test Suite` ubuntu+windows крок
  `Lint with clippy (cloud-sdk feature)` пройдено (перейшли до `Build cloud-sdk`),
  тести ще йшли на момент запису — фінальний результат звірити в Actions.
- **Пре-існуючі червоні (не від merge, окремі банди):** poolAI #1771
  (`3d2db51b5`) — clippy no-features + Playwright admin E2E; llama-rs #79/#77
  — windows job `Check (xtask)` падає на лінкуванні `llama-cpp-sys-2 0.1.161`
  (`ggml_abort`/`ggml_time_us`/`ggml_backend_*` undefined у `json.cpp.obj` тощо).
- **#1774/#1775 після приймання (`t-1797793901589155800` → `done`):** #1774 ubuntu впав на
  (1) гонці метрик `galaxy_pricing_oracle` — три тести бампали process-global
  fresh/stale-лічильники без спільного `global_state_lock`; (2) контракті band
  s940, який вимагає `migration_advisory_mode` при від'ємному `e2e_ts_loc_reduction`
  — `rust_ratio.json` перегенеровано без `--migration-advisory`. Виправлено й
  запушено (`60b464cfa` + canon `efbb71c41`, `cargo gate` PASS 150.7s).
  #1775 (на тому ж коміті) показав ще два падіння: `job_scheduler_pool_binding`
  (401 без Bearer-токена після UIX-8.2a auth) і гонку `grid_envelope_lease_integration`
  (спільний job-store). Перевірка GitHub check-runs на pre-merge `3d2db51b5`:
  **обидва Test Suite job-и вже були `failure` до merge** ⇒ це пре-існуючі червоні,
  не регресії приймання. Обидва тести полагоджено (`da72c7234`: токен у запиті;
  `global_state_lock` на 5 інтеграційних тестах), таргетні прогони 5/5 і 1/1.
  **Фінальний CI #1776 на `da72c7234`: success** (усі 16 job-ів; ubuntu Test
  Suite success 20:22–20:54, windows Test Suite success) — перший зелений повний
  poolAI CI після низки червоних.
- **Фолоу-ап llama-rs (`t-1797790795977872700` → `done`, `master` `339c4d5`):**
  `xtask loc_ratio` skip-list тепер скіпає untracked/gitignored `vendor` і
  `llama.cpp-master` (додано юніт-тест `loc_ratio_skips_untracked_vendor_checkouts`);
  `cargo xtask gate` PASS 46.58s з обома каталогами на місці (ratio 99.50%,
  xtask unit 5/5, deny ok/ok). Пре-існуючий CI #79/#77 windows `Check (xtask)`
  лінк-фейл (`llama-cpp-sys-2 0.1.161` undefined `ggml_*` у `llama.cpp/src/**`)
  лишається окремою бандою.
- **llama-rs CI-лінк-фейл розібрано й закрито 2026-12-21 (`t-1797859030374344700` → `done`):**
  корінь — застарілий `patches/llama-cpp-sys-2-0.1.161/build.rs.patch` без ggml-rename хунка
  (CI збирав без нього → `extract_lib_names` викидав ggml-архіви → undefined `ggml_*`).
  Патч перегенеровано (`llama-rs` `169d2bb`, round-trip проти pristine доведено), CI #82 = success.
- **Відкладено без змін:** owner-gate (omniroute, coreboard_labs_shop,
  sport-forcast, gsv-wgpu, mesh-node).
