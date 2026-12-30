# Промпт наступної сесії (GSV)

## Промпт на наступну сесію (оновлено 2026-12-29: стан синхронізовано, T-черга Muse прийнята, борд/план/handoff узгоджено)

Самодостатній авто-хендофф промт для вставки: [`gsv/NEXT_SESSION_PROMPT_2026-12-29.md`](gsv/NEXT_SESSION_PROMPT_2026-12-29.md).

Reality-first: у GSV `git fetch origin` → `git status -sb` → `git log --oneline -5`, потім `cargo xtask products --state` і звір зі списком нижче. S0: `df -h /s` (мін 12G вільно; інакше `cargo xtask disk --clean` + чистка `target/debug/incremental` по деревах) + останній вердикт CI по poolAI (`cargo run --quiet --bin gsv-gh -- run list --repo platinoff/poolAI --limit 3`).

- **Що зроблено 2026-12-29 (синк після Muse):**
  - усі 10 доступних репозиторіїв fast-forwarded до remote (ahead/behind 0); dirty лише owner-рядки: poolAI `.gitignore`, llama-rs `vendor/`, mesh-node owner-gate; GSV — цей docs-коміт;
  - Muse T-банди прийнято: GSV `c367e2b` реєстр 16 + плани, `a4022cc` T8 cargo-deny 0.22.3, `7832ebd` Rattle/Blood docs, `6ae736f` T3 nextest 0.9.150, `d1abd00` T7 toolchain 1.101.0, `a32be8c` T9 hyper 1.13.1 + ambiguous-framing guard, `63b4295` T13 Topcoat пін `=0.12.1`, `65bd158` T14 Rig/Blaze watch; Linux CI runs 109..113 success;
  - T8 cargo-deny 0.22.3 (`unmaintained = "all"`, `unsound = "all"`) тепер у **10/10** доступних: GSV, poolAI `498611dd3`, LinFS `0416ce2`, telenetis `def9436`, llama-rs `5bffb89`, rebook `f09fba1`, ORR_DESKTOP `3a1abde`, rusty-engine `99bcc1c` + `4b03a81`/`4dd71cc`, gsv-fruttyfly `5d6bd96`, adoreble_wifi `abb30e1`;
  - poolAI main `c89370b77`: TC-9b інтеграція, TC-9d 301-редиректи `/ui/admin/*` → `/admin/*`, легасі admin викомпільовано, admin libs+raid на Topcoat, i18n слайси 1–4; CI run `52411566558` (1819): 15/16 job success — **Pa11y зелений**, Test Suite ubuntu+windows зелені, єдиний failure — Playwright admin E2E; розбір логу: smoke 1/0, admin 28/0, a11y 26/0 **зелені**, червона лише visual-фаза 5 passed / 24 failed (старі еталони 1020×1920 проти Topcoat 1248×…, 58–74% пікселів) — це застарілі visual-baselines, не функціональний регрес;
  - борд синхронізовано: закрито TC-9 (`t-1797386652025751000`) + 3 progress-тікети; відкрито backlog: T3 follow-up `t-1798592551708266700`, T11 wgpu 31 `t-1798592551970110900`, Playwright visual `t-1798592552214059700`, Rattle/Blood `t-1798592552550306900`, T10 agentportal `t-1798592552759313000`;
  - канон оновлено: [`gsv/PLANS_ECOSYSTEM_2026-12-29.md`](gsv/PLANS_ECOSYSTEM_2026-12-29.md) + HANDOFF блок 2026-12-29; живий хаб `:9999` перевірено в браузері (`/` shell і `/sys` монітор рендеряться, версія 0.249.0, uptime ~167 год, mesh 0/2 alive, диск 15.4 GiB free).
- **Сталі стани (2026-12-29, перед стартом перезвірити):** GSV `65bd158` + цей docs-коміт · poolAI `c89370b77` · LinFS `0416ce2` · telenetis `def9436` · llama-rs `5bffb89` · rebook `f09fba1` · ORR_DESKTOP `3a1abde` · rusty-engine `4dd71cc` · gsv-fruttyfly `5d6bd96` · adoreble_wifi `abb30e1` · owner-gate: omniroute `b6347a2`, coreboard `f35032e`, sport-forcast `ee4d9df`, gsv-wgpu `4ca98f9`, mesh-node `53bf494`, gsv-agentportal repo немає (built, NOT connected). Keep-live: gsv `:9999` up (live `target/live/gsv-server.exe` від 2026-12-22, PID 6576) · telenetis up · llama-rs/rusty down · omniroute policy-down · poolAI `:8091` down (owner-gated).
- **Черга (зверху вниз; [auto] = агент сам, [owner] = лише за словом власника):**
  1. **[auto] poolAI Playwright visual baseline** (`t-1798592552214059700`): функціональні фази вже зелені; оновити 24 visual-еталони після візуальної перевірки власником (PH-S11/PH-S12), один poolAI коміт + push, без послаблення `toHaveScreenshot`.
  2. **[auto] T3 follow-up по 9 доступних** (`t-1798592551708266700`): nextest floor `0.9.150` (RUSTSEC-2026-0412) + sccache лише `0.23.0+` документацією, по одному проєкту на банду.
  3. **[auto] Rattle/Blood proof prototype** (`t-1798592552550306900`): чиста Rust-функція без I/O + специфікація + Kani harness, `cargo xtask gate` цифрами, один коміт + push.
  4. **[auto] T11 wgpu 31** (`t-1798592551970110900`): інвентаризація breaking changes окремою бандою; GSV-WGPU owner-gated не чіпати без слова.
  5. **[owner] Візуальна перевірка:** GSV shell `/?group=ops|vision|sprint|studio|all` і poolAI `/ui/*` на живому сервері; після неї закривати visual-хвіст.
  6. **[owner] T10 agentportal** (`t-1798592552759313000`): створити repo `platinoff/gsv-agentportal` + OAuth-клієнт; built ≠ connected.
  7. **[owner] Owner-gated рядки:** UIX-8.8 (блокує UIX-8.1/8.2), QWEN4-OWNER-14, telenetis bot token rotate + group reply ownership, telenetis license, rebook genpdf, TLS/mkcert, API keys, ORR MPL, poolAI `:8091` (ECO-8.4), cargo-deny на Windows-боксі, видалення застарілих гілок `linux-port`/band-*.
- **Канон 2027:** RS27-5 вирішено і не перевідкривається (Serde/Hyper adopt, Topcoat/Moka partial, Rig/Blaze defer). [`gsv/GSV_RUST_STANDARDS_2027.md`](gsv/GSV_RUST_STANDARDS_2027.md).
- **Не чіпати:** owner-рядки (poolAI `.gitignore`, llama-rs `vendor/`, mesh-node untracked файл), `data/*`, `.env*`, ключі; `git add -A` заборонено; owner-gate 6 без доступу і слова власника.

## Промпт на наступну сесію (оновлено 2026-12-23 ніч: перф-черга GSV закрита, TC-9b workers зроблено, live оновлено)

Reality-first: у GSV `git fetch origin` → `git status -sb` → `git log --oneline -5`, потім `cargo xtask products --state` і звір зі списком нижче. S0: `df -h /s` (мін 12G вільно; інакше `cargo xtask disk --clean` + чистка `target/debug/incremental` по деревах) + останній вердикт CI по poolAI (`cargo run --quiet --bin gsv-gh -- run list --repo platinoff/poolAI --limit 5`).

- **Контекст:** ця сесія (SubQ Windows) закрила всю GSV перф-чергу холодних боксів і зробила першу сторінку TC-9b:
  - GSV `546321d` wgpu-cluster (mesh_wire парсить реєстр раз: 971 → 4.9 ms; live 0.87 → 0.013 s) · `dc3a420` keep-live (конкурентні проби: 534 → 270 ms; live 0.53 → 0.28 s) · `77d0dc2` usage (10 s вікно: 419 → 3 ms). Live `:9999` уже на цих бандах.
  - poolAI CI `51202769710` → **success** (усі джоби); poolAI `38b83a84d` TC-9b **workers** page (тікет `t-1797990892291335500`).
- **Сталі стани (перед стартом перезвірити):** gsv = цей docs-коміт поверх `ce6c008` · poolAI `c3127f7ac` (pushed; dirty 1 = owner `.gitignore`) · решта дерев як у блоці нижче (LinFS `12d28da` · telenetis `a804224` · llama-rs `169d2bb` · rebook `706435e` · ORR `1bc82a8` · omniroute `b6347a2` · rusty-engine `75bc761` · GSV-WGPU `4ca98f9` · sport-forcast `ee4d9df` · fruttyfly `d9113f1` · coreboard `f35032e` · adoreble_wifi `de9ddb3` · mesh-node `53bf494`). Keep-live: gsv up · telenetis `:9800` up · llama-rs/rusty down · omniroute policy-down · poolAI `:8091` down (ECO-8.4, owner-gated).
- **Черга (зверху вниз; [auto] = агент сам, [owner] = лише за словом власника):**
  0. **[auto] План глибини/гігієни (2026-12-23):** [`superpowers/plans/2026-12-23-tc9b-depth-and-hygiene.md`](superpowers/plans/2026-12-23-tc9b-depth-and-hygiene.md) + готовий промпт [`gsv/PROMPT_TC9B_DEPTH_2026-12-23.md`](gsv/PROMPT_TC9B_DEPTH_2026-12-23.md) - виконувати перед новими сторінками серії. **D1 ✅** (`31fa80295` таблиці через `wires_script`/`wire_renderer_script`, seats+advisories переюзають); **D2 ✅** (`13aa620e5` `/admin/instances` row-actions еталон: View/Delete у рядках, create через guarded процедуру, нова `/api/topcoat/instances/delete` auth-only); **D3 ✅** (звіт [`gsv/reports/POOLAI_PLAYWRIGHT_KNOWN_RED_2026-12-23.md`](gsv/reports/POOLAI_PLAYWRIGHT_KNOWN_RED_2026-12-23.md): CI run `51377131835`, 46 failed/1 skipped/34 passed, 49 назв усі на легасі `/ui/admin/*`, baseline діє до TC-9d); **D4/D5/D8 ✅** (рецепт гейта в poolAI `209c21654` AGENTS.md + цей NEXT; канон `/admin/*` і 301 з `/ui/admin/*` у Topcoat-плані §TC-9d; контекстний протокол нижче); **D6 ✅** (інвентар security у плані: 4 вкладки, 19 API-викликів, бар read=без auth / write=auth+`admin:all`; **D6a ✅** poolAI `64c8c3c11` `/admin/security` shell + read wires, enterprise-gated, тікет `t-1798104476559558900`, CI run `51557137957`; **D6b ✅** poolAI `8884d1fe3` OAuth2 write форми + guarded `/api/topcoat/security/oauth2/create|update|delete` (`admin:all`), тікет `t-1798104476726607600`, CI run `51558896524` — failure лише на запаркованих легасі-джобах Playwright admin E2E + Pa11y (усі Rust-сюїти ubuntu+windows зелені); **D6c ✅** poolAI `a3bc04cc9` SAML write форми + guarded `/api/topcoat/security/saml/create|update|delete` (`admin:all`), тікет `t-1798104476913216500`, CI runs `51788189561`/`51788189563`; **D6d ✅** poolAI `5eea7b13b` policies write форми + guarded `/api/topcoat/security/policies/create|update|delete` (`admin:all`), контракт звірено (create `{name, policy}`, update плоский `SecurityPolicy`, delete ім'я), тікет `t-1798104477084327300`, CI runs `51789692680`/`51789692423`; **D6e ✅** poolAI `c3127f7ac` rotation таблиця + Rotate row-action + guarded `/api/topcoat/secrets/rotate` (`admin:all`, `SecretKind::parse` + `run_rotation`), тікет `t-1798104477258562200`, CI runs `51791865452`/`51791865519`; **D6 security-банда повна (D6a..D6e)**), D7 owner `.gitignore`.
  1. **[auto] TC-9b далі: `admin` — це СЕРІЯ** (~20 сторінок у `src/ui/admin/`, 9.2k рядків: dashboard · tenants · security · audit · monitoring · ai-ml · vm · workers · jobs · grid-pricing · updates · payout…), по одній сторінці на банду; після неї `home`+`login` останніми (пара сесії). Уже портовано: workers · libs · vm · raid · help · admin dashboard · admin audit · admin tenants · admin ai-ml · admin telegram-seats · admin seed-inventory · admin security-advisories · admin grid-verification · admin grid-replication-pricing · admin payout-batch · admin network-profiles · admin vm · admin instances (row-actions еталон) · admin security (shell+read wires D6a + OAuth2 writes D6b + SAML writes D6c + policies writes D6d + secret rotate D6e). Рецепт: [`superpowers/plans/2026-12-15-topcoat-default-ui-switch.md`](superpowers/plans/2026-12-15-topcoat-default-ui-switch.md) §«TC-9d unblock order» + гейт нижче. Кожна банда: page `view!` + guarded `#[procedure]` (бар = точний бар axum-роута, без вигаданих дозволів), тести 401/403/ok, `cargo fmt --all`, `cargo check -p poolai --lib -j1` default і `--features topcoat-ui,enterprise`, `cargo clippy --all-targets --features topcoat-ui,enterprise -- -D warnings`, `cargo test -p poolai --lib ui::topcoat_ui --features topcoat-ui` і `--features topcoat-ui,enterprise,test-utils` (підмножина `test-ci`), `poolai-vision-sync --check`, один poolAI коміт, тікет на борді з run id CI після push.
  2. **[auto] TC-9d (повний) після останньої сторінки:** видалити легасі axum UI-хендлери + їх тести, записати wasm-delta, закрити тікет TC-9.
  3. **[auto] poolAI CI на новому HEAD**: основний CI на `b417177e3` → success. **Відкритий red-клас:** Playwright admin E2E (job у CI) — known-red baseline зафіксовано в [`gsv/reports/POOLAI_PLAYWRIGHT_KNOWN_RED_2026-12-23.md`](gsv/reports/POOLAI_PLAYWRIGHT_KNOWN_RED_2026-12-23.md) (run `51377131835` на `7998cbcb1`: 46 failed / 1 skipped / 34 passed; усі 49 назв — легасі `/ui/admin/*`). Рішення власника (2026-12-23): **запарковано до TC-9d**; нові фейли поза baseline-списком — справжні регресії, лікувати причиною. Після push банди (D6e runs `51791865452` CI / `51791865519` Documentation — queued/pending на момент закриття; D6d Documentation `51789692423` success, CI `51789692680` був in_progress; D6c Documentation `51788189563` success, CI `51788189561` був in_progress; D6b run `51558896524` failure лише на запаркованих легасі-джобах Playwright admin E2E + Pa11y, усі Rust-сюїти зелені; D6a run `51557137957` cancelled) дочекатись останнього вердикту CI по poolAI і записати run id у тікет.
  4. **[owner] Owner check:** Topcoat `/ui/*` сторінки poolAI (сервер підняти лише за словом власника) і GSV shell `/?group=ops|vision|sprint|studio|all` на live.
  5. **[parked] RS27-2/3/4 не чіпати, доки блокери стоять:** Moka - optional · Rig - лише з agentic tool-calling (**0.48.0-rc.3 не брати**) · Blaze - **2026-12-23: x86_64-unknown-linux-gnu артефакт з'явився** (`v0.20261222.2`; хост Windows → RS27-4 лише за словом власника: WSL/контейнер чи чекати windows-збірку). Ресерч: crates.io API (без User-Agent = 403) + `api.github.com/repos/indexable-inc/blaze/releases/latest`.
  6. **[owner] omniroute CI:** `TS2307` на `@huggingface/transformers` - власник ще не вирішив, не чіпати.
  7. **[owner] Owner-gated рядки:** UIX-8.1 (блокує UIX-8.8), telenetis license, rebook genpdf, TLS/mkcert, API keys, ORR MPL, poolAI `:8091` (ECO-8.4).
- **Контекстний протокол (D8, 2026-12-23):** зупиняйся на межі банди — незавершена банда не залишається в дереві; одна банда = гейт + один коміт + тікет + push; якщо контекст спливає, зафіксуй стан у HANDOFF/NEXT і заверши поточну банду, нову не починай.
- **Гейт TC-9b admin-банд (D4):** `cargo fmt --all` · `cargo check -p poolai --lib -j1` default і `--features topcoat-ui,enterprise` · `cargo clippy --all-targets --features topcoat-ui,enterprise -- -D warnings` · `cargo test -p poolai --lib ui::topcoat_ui --features topcoat-ui` і `--features topcoat-ui,enterprise,test-utils` · `poolai-vision-sync --check`; run id CI — у нотатку тікета, S0 наступної сесії перевіряє останній вердикт CI по poolAI. Записано в poolAI `AGENTS.md` (`209c21654`).
- **Канон 2027 перед код-бандою:** [`gsv/GSV_RUST_STANDARDS_2027.md`](gsv/GSV_RUST_STANDARDS_2027.md) + план [`superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`](superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md). Rust-first 95-100% (stretch 96), Topcoat - дефолт UI, npm/Node не використовуються.
- **Не чіпати:** owner-рядки (poolAI `.gitignore`, llama-rs `vendor/`, mesh-node untracked файл), `data/*`, `.env*`, ключі; `git add -A` заборонено; без vbs/HKCU Run.

## (виконано 2026-12-22 ніч) Промпт на наступну сесію: RS27-план звірено зі станами, черга автоматизована

Reality-first: у GSV `git fetch origin` → `git status -sb` → `git log --oneline -5`, потім `cargo xtask products --state` і звір зі списком нижче. S0: `df -h /s` (мін 12G вільно; інакше `cargo xtask disk --clean` + чистка `target/debug/incremental` по деревах).

- **Контекст:** ця сесія (SubQ Windows) закрила: **ide** box (перф) · **poolAI CI** фікс · **RS27-ресерч**:
  - **`5584f85` perf(gsv): ide box scan** - `collect_jsonl` робив `fs::metadata` на кожен запис двох дерев (~9k записів, кеп 2000/дерево), щоб лише відрізнити файл від теки; на Windows тип уже є в прочитаному каталозі. `/api/ui/card/ide` на dev :9998 (5 семплів): медіана **0.218 → 0.049 s** (4.4×); live холодний був 1.14 s. Live swap ЩЕ НЕ робився.
  - **poolAI `b417177e3` fix(ci): retire the PH-S1001 admin-wasm canon pin** - run `51193578230` (HEAD `46e3e70a9`) червоний на ubuntu: `galaxy_horizon_bands_01` чекав `tests/multi_module_admin_wasm_regression.rs`, який видалили разом з browser wasm UI (`69747b1a0`). Пін прибрано з `MULTI_MODULE_BAND35_CANON` (з поясненням), testing-policy рядок веде на `cargo test -p poolai-ui-core`. Локально: ui-core 330/0 · horizon bands_01 10/10 · stand-smoke audit 1/1. Новий прогін **`51202769710`**.
  - **RS27 ресерч (живі API, 2026-12-22 ніч):** Topcoat **0.12.1** · Moka **0.12.16** · Rig **0.47.2** · Serde **1.0.230** · Hyper **1.13.1** · Blaze **v0.20261202.0** (лише aarch64) - без змін, рішення RS27-5 не рухаються, RS27-4 лишається blocked.
- **Сталі стани (2026-12-22 ніч, `cargo xtask products --state` + `gsv_keep_live`; перед стартом перезвірити):** gsv `162ad9e` (цей docs-коміт ляже поверх) · poolAI `b417177e3` (dirty 1 = owner `.gitignore`) · LinFS `12d28da` · telenetis `a804224` · llama-rs `169d2bb` (dirty 1 = untracked `vendor/`) · rebook `706435e` · ORR_DESKTOP `1bc82a8` · omniroute `b6347a2` (release/v3.8.50) · rusty-engine `75bc761` · GSV-WGPU `4ca98f9` (owner-gate, без remote) · sport-forcast `ee4d9df` · gsv-fruttyfly `d9113f1` · coreboard_labs_shop `f35032e` · adoreble_wifi `de9ddb3` · mesh-node `53bf494` (owner-gate, dirty 1 = owner untracked) · platinoff-profile `5d81430` (не зареєстрований). Ahead/behind нуль усюди. Keep-live (перевірено): gsv up (11 ms) · telenetis `:9800` up (45 ms) · llama-rs/rusty down · omniroute policy-down · poolAI `:8091` down (ECO-8.4, owner-gated).
- **Черга (виконувати зверху вниз; [auto] = агент сам, [owner] = лише за словом власника):**
  1. **[auto] poolAI CI** run `51202769710` (HEAD `b417177e3`): дочекатись вердикту; якщо знову червоний - перший не-owner фейл лікувати спільним lock/актуальними даними, не послабленням; один коміт у poolAI + тікет на борді.
  2. **[auto] GSV перф-черга холодних цін боксів (по одному: вимір → мінімальний фікс → `cargo xtask gate` (`RUST_TEST_THREADS=2`) → один коміт → тікет → push):** наступний **wgpu-cluster** - вимір 2026-12-22: ~0.95 s і холодний, і теплий (live 0.945/0.937; dev card 0.89-0.94, `/api/wgpu/mesh` 0.94-1.06) ⇒ це НЕ диск, а сам `mesh_wire`. Підозри для виміру таймерами: 16 груп × повторний парс реєстру тензорів (`reduce_groups` → `tensor_entry` → `read_tensors` на кожен виклик) і безумовний `matvec_reference()` (262k операцій) навіть коли всі групи prechecked. Потім keep-live **0.73 s** · usage **0.51 s**.
  3. **[auto] live swap після перф-черги:** live-збірка старша за `5584f85`; backup `target/live/gsv-server.exe.bak-prev`, рестарт ЛИШЕ з `--host 192.168.2.238 --allow-lan` (`127.0.0.1:9999` тримає svchost-портпроксі, інакше AddrInUse); після swap `/api/health` 200 + повторний вимір холодних цін.
  4. **[auto] Topcoat TC-9b: порт легасі-сторінок poolAI** (це те, що розблоковує TC-9d): Topcoat зараз = 11 read-only сторінок + 13 write procedures; легасі ще тримає **home · login · workers · libs · vm · raid · help · admin**. По одній сторінці на банду; порядок і рецепт - у [`superpowers/plans/2026-12-15-topcoat-default-ui-switch.md`](superpowers/plans/2026-12-15-topcoat-default-ui-switch.md) §«TC-9d unblock order».
  5. **[auto] TC-9d (повний) після п.4:** видалити легасі axum UI-хендлери + його тести; записати wasm-delta; тікет TC-9 закрити.
  6. **[owner] Owner check (не агент):** Topcoat-сторінки poolAI `/ui/*` (сервер підняти лише за словом власника) і shell `/?group=ops|vision|sprint|studio|all` на live.
  7. **[done 2026-12-22 ніч] GSV-WGPU UB - розслідувано за словом власника, не відтворюється:** 33 прогони (threads=1 і 8, повна сюїта) зелені; аудит коду readback-у: усі буфери рівно 16 B, `chunks(4)` точний, OOB/unaligned місця нема. Єдине падіння - зі sweep-звіту 2026-12-22 (`ptr::copy_nonoverlapping` UB-check → abort `0xc0000409`), без репро. Код GSV-WGPU не змінювався; якщо повториться - зняти повний вивід з `RUST_BACKTRACE=1` і відкрити банду заново.
  8. **[parked] RS27-2/3/4 не чіпати, доки блокери стоять:** Moka - optional (0.12.16 актуальна; LRU виграє на робочому бюджеті) · Rig - лише коли з'явиться agentic tool-calling (**0.48.0-rc.3 не брати**) · Blaze - лише коли є x86_64 артефакт (2026-12-22: нема), тоді RS27-4. Ресерч кожної сесії: `https://crates.io/api/v1/crates/{topcoat,moka,rig-core,serde,hyper}` (без User-Agent = 403!) + `https://api.github.com/repos/indexable-inc/blaze/releases/latest`.
  9. **[owner] omniroute CI:** `TS2307` на `@huggingface/transformers` у `src/lib/memory/embedding/transformersLocal.ts:32`. Власник 2026-12-22: «не мій проект, але адаптував під себе - не знаю чи треба» → не чіпати, доки не вирішить.
  10. **[owner] Owner-gated рядки:** UIX-8.1 (блокує UIX-8.8), telenetis license, rebook genpdf, TLS/mkcert, API keys, ORR MPL, poolAI `:8091` (ECO-8.4).
- **Канон 2027 перед код-бандою:** [`gsv/GSV_RUST_STANDARDS_2027.md`](gsv/GSV_RUST_STANDARDS_2027.md) + план [`superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`](superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md). Rust-first 95-100% (stretch 96), Topcoat - дефолт UI, npm/Node не використовуються.
- **Не чіпати:** owner-рядки (poolAI `.gitignore`, llama-rs `vendor/`, mesh-node untracked файл), `data/*`, `.env*`, ключі; `git add -A` заборонено; без vbs/HKCU Run.

## Промпт на наступну сесію (оновлено 2026-12-22 пізній вечір: сюїти/борд-перфи закрито, wasm UI прибрано, live оновлено)

Reality-first: у GSV `git fetch origin` → `git status -sb` → `git log --oneline -5`, потім `cargo xtask products --state` і звір зі списком нижче. S0: `df -h /s` (мін 12G вільно; інакше `cargo xtask disk --clean` + чистка `target/debug/incremental` по деревах).

- **Контекст:** ця сесія (SubQ Windows) закрила решту не-owner-gated черги й оновила live:
  - **GSV `e61dd4c`** walk/band-create: reclaim один раз на walk (`claim_no_reclaim`/`try_dispatch_no_reclaim`) + один board write на банду (`create_many_with_workflow`) - `scenario_band_create` 2.59→0.95 ms, `session_walk_abrakadabra` 19.6→13.8 ms, `solo_walk_mds` 37.9→31.6 ms · **`7227e27`** test-сюїти: `gsv_grid_contracts` 74.6→4.25 s, `gsv_eco_check_contracts` ~30→0.01 s (ring-тест більше не платить 72×900 ms таймауту мертвого порту; eco-фікстури під `target/test-scratch` замість системного Temp).
  - **poolAI:** browser wasm UI видалено (`69747b1a0`, canon sync `705ed0c8f`) - crate `poolai-ui-wasm`, `wasm_static.rs`, `build-ui-wasm.sh`, wasm32 target, 5 browser-only ui-core модулів; легасі axum HTML UI лишається за рішенням власника, JS-fallback `src/ui/admin_ui_helpers.js`; lib-сюїта PBKDF2 під `cfg(test)` 210k→1k (`46e3e70a9`): **72.7→2.9 s**.
  - **Live `:9999` оновлено** ручним swap-ом на поточну debug-збірку (була від 09:53 і не мала сьогоднішніх перф-банд): холодний ops **4.36→1.14 s**, теплі групи 110–220 ms. Backup `target/live/gsv-server.exe.bak-prev`; рестарт лише з `--host 192.168.2.238 --allow-lan` (127.0.0.1:9999 тримає svchost-портпроксі).
  - Диск почищено: **31 GB вільно**.
- **Сталі стани (2026-12-22 пізній вечір, `cargo xtask products --state`; перед стартом перезвірити):** gsv `f81da6b` (цей docs-коміт ляже поверх) · poolAI `46e3e70a9` (dirty 1 = owner `.gitignore`) · LinFS `12d28da` · telenetis `a804224` · llama-rs `169d2bb` (dirty 1 = untracked `vendor/`) · rebook `706435e` · ORR_DESKTOP `1bc82a8` · omniroute `b6347a2` (release/v3.8.50) · rusty-engine `75bc761` · GSV-WGPU `4ca98f9` (owner-gate, без remote) · sport-forcast `ee4d9df` · gsv-fruttyfly `d9113f1` · coreboard_labs_shop `f35032e` · adoreble_wifi `de9ddb3` · mesh-node `53bf494` (owner-gate, dirty 1 = owner untracked файл) · platinoff-profile `5d81430` (не зареєстрований). Ahead/behind нуль усюди. Keep-live: gsv up · telenetis `:9800` up · llama-rs/rusty down · omniroute policy-down · poolAI `:8091` down (ECO-8.4, owner-gated).
- **Черга (виконувати зверху вниз):**
  1. **poolAI CI:** run `51193578230` (HEAD `46e3e70a9`, включає wasm-прибирання) - перевірити вердикт; попередній прогін скасувала concurrency. Флейк лікувати спільним lock/актуальними даними, не послабленням.
  2. **Холодні ціни боксів на live (по одному: вимір → мінімальний фікс → gate → один коміт → тікет → push):** ide **1.13 s** (скан Cursor-чатів) · wgpu-cluster **1.0 s** (mesh-проба) · keep-live **0.73 s** · usage **0.51 s**; решта ~0.1–0.2 s. Теплі групи вже 110–220 ms - чіпати лише холодний шлях.
  3. **TC-9d повний - лише коли Topcoat покриє сторінки легасі UI:** зараз Topcoat має 11 read-only сторінок + 13 write procedures, а легасі має home/login/workers/libs/vm/raid/help/admin; власник 2026-12-22 дозволив прибрати поки лише wasm. План: [`superpowers/plans/2026-12-15-topcoat-default-ui-switch.md`](superpowers/plans/2026-12-15-topcoat-default-ui-switch.md).
  4. **Owner check (не агент):** Topcoat-сторінки poolAI `/ui/*` (сервер зараз не запущений - підняти локально лише за словом власника) і shell груп `/?group=ops|vision|sprint|studio|all` на live.
  5. **GSV-WGPU UB (owner-gate, лише за словом власника):** `dispatch::tests::g3_dispatch_reaches_compute_lane` - overlap/alignment у `ptr::copy_nonoverlapping`, мінімальний фікс, `cargo test`, один коміт у GSV-WGPU.
  6. **RS27-2/3/4 не чіпати, доки блокери стоять:** Moka - optional (0.12.16 актуальна), Rig - лише коли з'явиться agentic tool-calling (**0.48.0-rc.3 не брати**), Blaze - лише коли є x86_64 артефакт, тоді RS27-4.
  7. **omniroute CI (owner-gated):** `TS2307` на `@huggingface/transformers` у `src/lib/memory/embedding/transformersLocal.ts:32`; брати лише за словом власника.
  8. **Owner-gated рядки - лише за словом власника:** UIX-8.1 (блокує UIX-8.8), telenetis license, rebook genpdf, TLS/mkcert, API keys, ORR MPL, poolAI `:8091` (ECO-8.4).
- **Опція для live:** зараз live - debug-збірка; release (31.6 MB) був би швидшим, але зміна профілю деплою - рішення власника.
- **Канон 2027 перед код-бандою:** [`gsv/GSV_RUST_STANDARDS_2027.md`](gsv/GSV_RUST_STANDARDS_2027.md) + план [`superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`](superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md). Rust-first 95-100% (stretch 96), Topcoat - дефолт UI, npm/Node не використовуються. Кожна банда: вимір → мінімальний фікс → `cargo xtask gate` (`RUST_TEST_THREADS=2`) → один коміт → тікет → push.
- **Не чіпати:** owner-рядки (poolAI `.gitignore`, llama-rs `vendor/`, mesh-node untracked файл), `data/*`, `.env*`, ключі; `git add -A` заборонено; без vbs/HKCU Run.


## Промпт на наступну сесію (оновлено 2026-12-22 ніч: три перф-банди GSV, вебресерч без змін)

Reality-first: у GSV `git fetch origin` → `git status -sb` → `git log --oneline -5`, потім `cargo xtask products --state` і звір зі списком нижче. S0: `df -h /s` (мін 12G вільно; інакше `cargo xtask disk --clean` + чистка `target/debug/incremental` по деревах).

- **Контекст:** ця сесія (SubQ Windows) - три виміряні перф-банди в GSV, кожна з повним `cargo xtask gate` (`RUST_TEST_THREADS=2`) і пушем: `ce92cd4` disk scan через `DirEntry::file_type` замість другого stat (**mds_report 205.4 → 50.0 ms/iter**) · `3fe7218` products discovery: один canonicalize на рядок + один read PRODUCTS.md (**products_tsv 14.3–22.2 → 3.5–7.9 ms**) · `b0a53a2` паралельний target walk через rayon (**mds_report 50.0 → 15.9 ms/iter**; разом 205 → 15.9, ~13×). Живий вебресерч версій повторено 2026-12-22 ввечері (crates.io API + Blaze release API): без змін - Topcoat 0.12.1, Moka 0.12.16, Rig 0.47.2 stable (**0.48.0-rc.3 не брати**), Serde 1.0.230 (1.0.229 yanked), Hyper 1.13.1, Blaze v0.20261202.0 досі aarch64-only → **RS27-4 blocked**. Локальний інвентар пінів по всіх продуктах: `topcoat =0.12.1` усюди, `moka =0.12.16` optional (GSV), `rig-core =0.47.2` лише sandbox (poolAI).
- **Сталі стани (2026-12-22 після перф-банд, `cargo xtask products --state`; перед стартом перезвірити):** gsv `6714681` (цей docs-коміт ляже поверх) · poolAI `a3a3ea0f0` (dirty 1 = owner `.gitignore`) · LinFS `12d28da` · telenetis `a804224` · llama-rs `169d2bb` (dirty 1 = untracked `vendor/`) · rebook `706435e` · ORR_DESKTOP `1bc82a8` · omniroute `b6347a2` (release/v3.8.50) · rusty-engine `75bc761` · GSV-WGPU `4ca98f9` (owner-gate, без remote) · sport-forcast `ee4d9df` · gsv-fruttyfly `d9113f1` · coreboard_labs_shop `f35032e` · adoreble_wifi `de9ddb3` · mesh-node `53bf494` (owner-gate, dirty 1 = owner untracked файл) · platinoff-profile `5d81430` (не зареєстрований). Ahead/behind нуль усюди.
- **Черга (виконувати зверху вниз):**
  1. **Owner check (не агент):** візуальна перевірка shell `/?group=ops|vision|sprint|studio|all` і Topcoat-сторінок продуктів (sport-forcast `:9741`, rebook `:8090`, adoreble `:9770/ui`, gsv-fruttyfly `:9781`, telenetis `:9800/board`, poolAI `/ui/*`, coreboard/LinFS у їхніх конфігах).
  2. **TC-9d (лише після п.1 і слова власника):** видалити старий poolAI axum UI + browser wasm UI helpers (`poolai-ui-core`), перенести/видалити його тести, записати wasm-delta; один коміт у poolAI + тікет. План: poolAI TC-9 / [`superpowers/plans/2026-12-15-topcoat-default-ui-switch.md`](superpowers/plans/2026-12-15-topcoat-default-ui-switch.md).
  3. **Решта оптимізаційної черги (по одному: вимір → мінімальний фікс → gate → один коміт → тікет → push):** `solo_walk_mds` / `session_walk_abrakadabra` (вимір уже показав дублювання: `claim_with` робить `reclaim_stale` на кожен тікет, хоч `solo_walk` реклеймив на старті; `tickets_create_claim_done` - та сама родина O(ops × board)) і test-сюїти `lib` / `gsv_grid_contracts` / `gsv_eco_check_contracts`. Бенч шумить ±30% - порівнювати серію прогонів, не один.
  4. **GSV-WGPU UB (owner-gate, лише за словом власника):** `dispatch::tests::g3_dispatch_reaches_compute_lane` - знайти overlap/alignment у `ptr::copy_nonoverlapping`, мінімальний фікс, `cargo test`, один коміт у GSV-WGPU.
  5. **RS27-2/3/4 не чіпати, доки блокери стоять:** Moka - optional (0.12.16 актуальна), Rig - лише коли з'явиться agentic tool-calling (**0.48.0-rc.3 не брати**), Blaze - лише коли є x86_64 артефакт, тоді RS27-4.
  6. **poolAI CI:** нові пуші - стежити; флейк лікувати спільним lock/актуальними даними, не послабленням.
  7. **omniroute CI (owner-gated):** `TS2307` на `@huggingface/transformers`; брати лише за словом власника.
  8. **Owner-gated рядки - лише за словом власника:** UIX-8.1, telenetis license, rebook genpdf, TLS/mkcert, API keys, ORR MPL, poolAI `:8091` (ECO-8.4).
- **Канон 2027 перед код-бандою:** [`gsv/GSV_RUST_STANDARDS_2027.md`](gsv/GSV_RUST_STANDARDS_2027.md) + план [`superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`](superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md). Rust-first 95-100% (stretch 96), Topcoat - дефолт UI, npm/Node не використовуються.
- **Не чіпати:** owner-рядки (poolAI `.gitignore`, llama-rs `vendor/`, mesh-node untracked файл), `data/*`, `.env*`, ключі; `git add -A` заборонено; без vbs/HKCU Run.

## Промпт на наступну сесію (оновлено 2026-12-22 пізній вечір: ecosystem speed sweep + GSV benches)

Reality-first: у GSV `git fetch origin` → `git status -sb` → `git log --oneline -5`, потім `cargo xtask products --state` і звір зі списком нижче. S0: `df -h /s` (мін 12G вільно; інакше `cargo xtask disk --clean` + чистка `target/debug/incremental` по деревах).

- **Контекст:** ця сесія (SubQ Windows) - повний послідовний прогін тестів/гейтів по екосистемі + бенчі. Результат: **3979+ тестів passed, 0 failed**; mesh-node 43 s PASS; **GSV-WGPU FAIL** - справжній UB у `dispatch::tests::g3_dispatch_reaches_compute_lane` (`ptr::copy_nonoverlapping` precondition → abort `0xc0000409`; owner-gate, код не чіпався); adoreble_wifi та omniroute-Rust зелені лише в gnu-лейні (їхній пін `stable` = MSVC-хост, а MSYS `link.exe` перекриває MSVC-лінкер). Звіт: [`gsv/reports/ECOSYSTEM_SPEED_REPORT_2026-12-22.md`](gsv/reports/ECOSYSTEM_SPEED_REPORT_2026-12-22.md).
- **Швидкості (gate totals):** gsv 893 s (test 588 s холодний після disk clean; теплий `record-speed` 328 s) · poolai 232 s · telenetis 71 · gsv-fruttyfly 71 · rebook 63 · rusty-engine 56 · ORR_DESKTOP 50 · adoreble_wifi 45 · LinFS 44 · llama-rs 43 · mesh-node 43 · omniroute-Rust 30 · CoreBoard 10 · sport-forcast 8.
- **Бенч-ботлнеки (`gsv_dev`):** mds_report 415 ms/iter · solo_walk_mds 37.8 ms · products_tsv 20.5 ms · session_walk_abrakadabra 18.5 ms · tickets_create_claim_done 4.12 ms. MOD-1 Belady 23 проти LRU 32 (9 уникнених, тримати) · MOD-5 coalesced 1.98 ms проти naive 0.23 ms (0.12x, НЕ вмикати). Найдовші test-сюїти: lib 168.8 s · gsv_grid_contracts 66.8 s · gsv_eco_check_contracts 49.7 s.
- **Сталі стани (2026-12-22, `cargo xtask products --state`; перед стартом перезвірити):** gsv `f471312` (цей docs-коміт ляже поверх) · poolAI `a3a3ea0f0` (dirty 1 = owner `.gitignore`) · LinFS `12d28da` · telenetis `a804224` · llama-rs `169d2bb` (dirty 1 = untracked `vendor/`) · rebook `706435e` · ORR_DESKTOP `1bc82a8` · omniroute `b6347a2` (release/v3.8.50) · rusty-engine `75bc761` · GSV-WGPU `4ca98f9` (owner-gate, без remote) · sport-forcast `ee4d9df` · gsv-fruttyfly `d9113f1` · coreboard_labs_shop `f35032e` · adoreble_wifi `de9ddb3` · mesh-node `53bf494` (owner-gate, dirty 1 = owner untracked файл) · platinoff-profile `5d81430` (не зареєстрований). Ahead/behind нуль.
- **Черга (виконувати зверху вниз):**
  1. **Owner check (не агент):** візуальна перевірка shell `/?group=ops|vision|sprint|studio|all` і Topcoat-сторінок продуктів (sport-forcast `:9741`, rebook `:8090`, adoreble `:9770/ui`, gsv-fruttyfly `:9781`, telenetis `:9800/board`, poolAI `/ui/*`, coreboard/LinFS у їхніх конфігах).
  2. **TC-9d (лише після п.1 і слова власника):** видалити старий poolAI axum UI + browser wasm UI helpers (`poolai-ui-core`), перенести/видалити його тести, записати wasm-delta; один коміт у poolAI + тікет. План: poolAI TC-9 / [`superpowers/plans/2026-12-15-topcoat-default-ui-switch.md`](superpowers/plans/2026-12-15-topcoat-default-ui-switch.md).
  3. **GSV-WGPU UB (owner-gate, лише за словом власника):** `dispatch::tests::g3_dispatch_reaches_compute_lane` - знайти overlap/alignment у `ptr::copy_nonoverlapping`, мінімальний фікс, `cargo test`, один коміт у GSV-WGPU.
  4. **Оптимізаційні кандидати (спершу вимір, потім мінімальний фікс; кожен окремою бандою):** `mds_report` / `solo_walk_mds` / `products_tsv` / `session_walk_abrakadabra`; GSV test-сюїти lib/grid/eco.
  5. **poolAI CI:** нові пуші - стежити; флейк лікувати спільним lock/актуальними даними, не послабленням.
  6. **RS27-2/3/4 не чіпати, доки блокери стоять:** Moka - optional (0.12.16 актуальна), Rig - лише коли з'явиться agentic tool-calling (**0.48.0-rc.3 не брати**), Blaze - лише коли є x86_64 артефакт, тоді RS27-4.
  7. **omniroute CI (owner-gated):** `TS2307` на `@huggingface/transformers`; брати лише за словом власника.
  8. **Owner-gated рядки - лише за словом власника:** UIX-8.1, telenetis license, rebook genpdf, TLS/mkcert, API keys, ORR MPL, poolAI `:8091` (ECO-8.4).
- **Канон 2027 перед код-бандою:** [`gsv/GSV_RUST_STANDARDS_2027.md`](gsv/GSV_RUST_STANDARDS_2027.md) + план [`superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`](superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md). Rust-first 95-100% (stretch 96), Topcoat - дефолт UI, npm/Node не використовуються. Кожна банда: вимір → minimal fix → `cargo xtask gate` (`RUST_TEST_THREADS=2`) → один коміт → тікет → push (Linux CI).
- **Не чіпати:** owner-рядки (poolAI `.gitignore`, llama-rs `vendor/`, mesh-node untracked файл), `data/*`, `.env*`, ключі; `git add -A` заборонено; без vbs/HKCU Run.

## Промпт на наступну сесію (оновлено 2026-12-22 ввечері: RS27 research refresh - версії актуальні, далі TC-9d)

Reality-first: у GSV `git fetch origin` → `git status -sb` → `git log --oneline -5`, потім `cargo xtask products --state` і звір зі списком нижче. S0: `df -h /s` (мін 12G вільно; інакше `cargo xtask disk --clean`).

- **Контекст:** GSV main = `3bb76e8` (= origin на момент запису; цей docs-коміт ляже поверх). Live `:9999` - ручний swap: `127.0.0.1:9999` тримає svchost-портпроксі (iphlpsvc), сервер слухає `192.168.2.238:9999` з `--host 192.168.2.238 --allow-lan`; watchdog/supervisor не запущені (apply-шлях лишив би хаб мертвим).
- **Що вже зроблено по канону 2027 (не повторювати):** Serde/Hyper - baseline; **Topcoat - default у ВСІХ обгорнутих продуктах** (GSV-хаб 40/40 карток; flips 2026-12-22: sport-forcast, rebook, adoreble_wifi, gsv-fruttyfly, coreboard_labs_shop, linfs, telenetis, poolai - кожен зі своїм parity-контрактом і гейтом); mesh-node - web surface немає; Moka - RS27-2 виміряно (LRU виграє на робочому бюджеті), RS27-5 partial; Rig - sandbox у poolAI, defer; Blaze - blocked.
- **Живий ресерч версій 2026-12-22 (crates.io API + Blaze release API):** Topcoat **0.12.1** і Moka **0.12.16** - останні (оновлювати нічого); Rig **0.47.2** stable / **0.48.0-rc.3** (RC - не брати) - defer стоїть; Serde **1.0.230** (1.0.229 yanked - ніколи не пінити), Hyper **1.13.1**; Blaze **v0.20261202.0** досі лише aarch64 mac/linux -> **RS27-4 blocked**. Таблиця й джерела: [`gsv/GSV_RUST_STANDARDS_2027.md`](gsv/GSV_RUST_STANDARDS_2027.md) §Live version check.
- **Сталі стани (2026-12-22, `cargo xtask products --state`; перед стартом перезвірити):** gsv `3bb76e8` · poolAI `a3a3ea0f0` (dirty 1 = owner `.gitignore`) · LinFS `12d28da` · telenetis `a804224` · llama-rs `169d2bb` (dirty 1 = untracked `vendor/`) · rebook `706435e` · ORR_DESKTOP `1bc82a8` · omniroute `b6347a2` (release/v3.8.50) · rusty-engine `75bc761` · gsv-fruttyfly `d9113f1` · sport-forcast `ee4d9df` · coreboard_labs_shop `f35032e` · adoreble_wifi `de9ddb3` · gsv-wgpu `4ca98f9` (owner-gate, без remote) · mesh-node `53bf494` (owner-gate, dirty 1 = owner untracked `docs/NEXT_SESSION_PROMPT.md`) · platinoff-profile `5d81430` (не зареєстрований). Ahead/behind нуль усюди. Keep-live: gsv up · telenetis `:9800` up · llama-rs/rusty down · omniroute policy-down · poolAI `:8091` down (ECO-8.4, owner-gated).
- **Черга (виконувати зверху вниз):**
  1. **Owner check (не агент):** shell `/?group=ops|vision|sprint|studio|all` на live, sport-forcast `:9741`, rebook `:8090`, adoreble `:9770/ui`, gsv-fruttyfly `:9781`, telenetis `:9800/board`, poolAI `/ui/*`, а також coreboard та LinFS у їхніх локальних конфігах - усі тепер Topcoat-за-замовчуванням. Розбіжності - окремою бандою в тому продукті.
  2. **TC-9d (лише після п.1 і слова власника):** видалити старий poolAI axum UI + browser wasm UI helpers (`poolai-ui-core`), перенести/видалити його тести, записати wasm-delta; один коміт у poolAI + тікет. План: poolAI TC-9 / [`superpowers/plans/2026-12-15-topcoat-default-ui-switch.md`](superpowers/plans/2026-12-15-topcoat-default-ui-switch.md).
  3. **poolAI CI:** run `51103909721` для flip-коміту `a3a3ea0f0` - success (ubuntu 41m, windows 2h5m; Playwright/Pa11y skipped by paths-filter). Нові пуші - стежити; флейк лікувати спільним lock/актуальними даними, не послабленням.
  4. **RS27-2/3/4 не чіпати, доки блокери стоять:** Moka - рішення власника після нового виміру (0.12.16 актуальна), Rig - лише коли з'явиться agentic tool-calling (0.48.0-rc.3 не брати), Blaze - лише коли є x86_64 артефакт (станом на 2026-12-22 нема), тоді RS27-4.
  5. **omniroute CI (owner-gated):** run `46511308029` червоний - `TS2307` на `@huggingface/transformers` у `src/lib/memory/embedding/transformersLocal.ts:32`; брати лише за словом власника.
  6. **Owner-gated рядки - лише за словом власника:** UIX-8.1 (блокує UIX-8.8), telenetis license, rebook genpdf, TLS/mkcert, API keys, ORR MPL, poolAI `:8091` (ECO-8.4).
- **Канон 2027 перед код-бандою:** [`gsv/GSV_RUST_STANDARDS_2027.md`](gsv/GSV_RUST_STANDARDS_2027.md) + план [`superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`](superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md). Rust-first 95-100% (stretch 96), Topcoat - дефолт UI, npm/Node не використовуються. Кожна банда: вимір → minimal fix → `cargo xtask gate` (`RUST_TEST_THREADS=2`) → один коміт → тікет → push (Linux CI).
- **Не чіпати:** owner-рядки (poolAI `.gitignore`, llama-rs `vendor/`, mesh-node untracked файл), `data/*`, `.env*`, ключі; `git add -A` заборонено; без vbs/HKCU Run.

## Промпт на 2026-12-22 вечір (після банд: хедер/термінал + швидкість)

Reality-first: у GSV `git fetch origin` → `git status -sb` → `git log --oneline -5`, потім `cargo xtask products --state` і звір зі списком нижче. S0: `df -h /s` (мін 12G вільно; інакше `cargo xtask disk --clean`).

- **Контекст:** Topcoat 40/40 і parity-сторінки `/galaxy*` закрито раніше. Ця сесія: `186ea0b` (зореполе повернуто на рівень body - `backdrop-filter` хедера стискав fixed-шар у 80px-смугу; SLI-термінал піниться в `repo_root` + `CHERE_INVOKING`) і `14dd325` (швидкість перемикання груп: poolAI refresh 5 GET паралельно, connect-таймаут 250ms, toolchain-проби паралельно, wire-кеш 30s + кеш відрендереного HTML). **GSV main = `14dd325` (= origin); live `:9999` на цій же збірці** - ручний swap: `127.0.0.1:9999` тримає svchost-портпроксі, сервер слухає `192.168.2.238:9999` з `--allow-lan`; watchdog/supervisor не запущені (apply-шлях лишив би хаб мертвим).
- **Заміряно (тепло):** vdc 4.96→0.92 · keep-live 2.73→0.54 · toolchain 1.10→0.42; групи: Vision 125ms, All повтор 545ms, Ops повтор 564ms (до: Ops 3.04s, All 5.18s). Наступні підлоги: Telegram getMe (зовнішня мережа), 900ms таймаут poolAI коли він down, ~0.5s складання Topcoat-view + 40 nav-чіпів.
- **Сталі стани (2026-12-22, перед стартом перезвірити):** gsv `14dd325` · poolAI `da72c7234` (dirty 1 = owner `.gitignore`) · LinFS `3f6cdcb` · telenetis `ec2acf1` · llama-rs `169d2bb` (dirty 1 = untracked `vendor/`) · rebook `f075138` · ORR_DESKTOP `1bc82a8` · omniroute `b6347a2` (release/v3.8.50) · rusty-engine `75bc761` · gsv-fruttyfly `0ef6b23` · sport-forcast `3798780` · coreboard_labs_shop `e3efb7f` · adoreble_wifi `547edfe` · gsv-wgpu `4ca98f9` (owner-gate, без remote) · mesh-node `53bf494` (owner-gate, dirty 1) · platinoff-profile `5d81430` (не зареєстрований). Ahead/behind нуль усюди.
- **Черга:**
  1. Візуальна перевірка власником shell `/?group=ops|vision|sprint|studio|all` (після reload - хаб перезапущено).
  2. Owner-say: parity-only механіка без сторінок - 10 orphan shard-ів (`/galaxy/tickets|products|ops|create|preview|doc-preview|node-search|sprint-focus|omni|update`) + 23 з 25 `/api/topcoat/*` процедур; `vision/sync` і `update/notify` лишаються (їх викликає живий chrome/header). Один коміт після гейту.
  3. Швидкісна черга (спершу виміряти, не вгадувати): Telegram getMe кеш; `refresh_if_stale` замість `refresh` на кожен vdc; кеш nav-чіпів shell.
  4. poolAI CI: нові флейки - спільний lock/актуальні дані, не послаблення.
  5. Owner-gated: UIX-8.1, telenetis license, rebook genpdf, TLS/mkcert, API keys, ORR MPL, RS27-4 (Blaze x86_64).
- **Канон 2027 перед код-бандою:** [`gsv/GSV_RUST_STANDARDS_2027.md`](gsv/GSV_RUST_STANDARDS_2027.md) - RS27-5: Serde adopt · Hyper adopt · Topcoat partial · Moka partial · Rig defer · Blaze defer/blocked. Rust-first 95-100% (stretch 96), Topcoat - дефолт UI, npm/Node не використовуються. Порядок банди: вимір → minimal fix → `cargo xtask gate` (`RUST_TEST_THREADS=2`) → один коміт → тікет → push (Linux CI).
- **Не чіпати:** owner-рядки (poolAI `.gitignore`, llama-rs `vendor/`, mesh-node untracked файл), `data/*`, `.env*`, ключі; `git add -A` заборонено; без vbs/HKCU Run.

## Промпт на 2026-12-22 (після завершення Topcoat-міграції)

Reality-first: `git status`, `git branch -a`, `git log --oneline -5`, `git fetch origin` у GSV; потім `cargo xtask products --state` і звір із таблицею нижче.

- **Контекст:** Topcoat-компонентизація завершена 2026-12-22: усі **40/40** dashboard-карток рендеряться через `card_body` (`src/topcoat_ui.rs`), parity-контракт `shell_migrated_cards_match_the_legacy_card_routes` покриває всі. Parity-сторінки `/galaxy*` видалено; shard-ендпоінти лишились, бо саме через них Topcoat runtime перерендерює live-shell за сигналами. Live `:9999` задеплоєно з `79ea98f`, GSV `main = 79ea98f` (= origin).
- **Сталі стани проєктів (2026-12-22, `cargo xtask products --state`):** gsv `79ea98f` · poolAI `da72c7234` (dirty 1 = owner-рядок `.gitignore`) · LinFS `3f6cdcb` · telenetis `ec2acf1` · llama-rs `169d2bb` (dirty 1 = untracked `vendor/`) · rebook `f075138` · ORR_DESKTOP `1bc82a8` · omniroute `b6347a2` (release/v3.8.50) · rusty-engine `75bc761` · gsv-fruttyfly `0ef6b23` · sport-forcast `3798780` · coreboard_labs_shop `e3efb7f` · adoreble_wifi `547edfe` · gsv-wgpu `4ca98f9` (owner-gate, без remote) · mesh-node `53bf494` (owner-gate, dirty 1) · platinoff-profile `5d81430` (не зареєстрований). Ahead/behind = нуль усюди.
- **Черга:**
  1. Візуальна перевірка власником shell `/?group=ops|vision|sprint|studio|all`.
  2. За бажанням owner: прибрати parity-only механіку, що лишилась без сторінок (orphan shard-и `/galaxy/tickets`, `/galaxy/products`, `/galaxy/ops`, `/galaxy/create`, `/galaxy/preview`, `/galaxy/doc-preview`, `/galaxy/node-search`, `/galaxy/sprint-focus`, `/galaxy/omni`, `/galaxy/update` і `/api/topcoat/*` процедури) одним комітом після гейту.
  3. poolAI: слідкувати за CI; нові флейки лікувати тим самим підходом (спільний lock / актуальні дані, не послаблення).
  4. Owner-gated: UIX-8.1, telenetis license, rebook genpdf, TLS/mkcert, API keys, ORR MPL, RS27-4 (Blaze x86_64-артефакт).
- **Не чіпати:** poolAI `.gitignore` owner line, llama-rs `vendor/`, mesh-node (owner-gate), `data/*`, `.env*`, ключі; `git add -A` заборонено; без vbs/HKCU Run автозапусків (owner 2026-12-21).

## Промпт на 2026-12-22 (продовження після сесії 2026-12-21)

Reality-first: спочатку `git status`, `git branch -a`, `git log --oneline -5`, `git remote -v`, `git fetch origin` у кожному репо, яке береш. Потім `cargo xtask products --state` у GSV.

- **Контекст:** приймання `linux-port` 9/9 завершено (гілки видалено); poolAI CI зелений (#1776); llama-rs CI зелений (#82); RS27-5 вирішено (Serde/Hyper adopt · Topcoat/Moka partial · Rig/Blaze defer/blocked); Linux CI увімкнено і зелений (`cargo xtask ci` + `.github/workflows/linux-ci.yml`).
- **Черга:**
  1. **Topcoat-компонентизація:** мігрувати решту 27 з 40 dashboard-карток по патерну `card_body` у `src/topcoat_ui.rs` (кожна картка = один match-arm + рядок у parity-списку `shell_migrated_cards_match_the_legacy_card_routes` у `tests/gsv_topcoat_contracts.rs`). Вже зроблено 13: sw, update, health, watchdog, fingerprints, ranks, sli, toolchain, hooks-tests, hooks-bench, preview, terminal, sprint-focus. Решта йде через legacy `render_card` до своєї банди.
  2. Кожна банда: `cargo xtask gate` → один коміт у GSV → тікет на борді → Linux CI success.
  3. Після міграції: live-деплой поточної збірки в `target/live` (зараз `:9999` = ручна збірка від 19 грудня) і візуальна перевірка власником → видалення parity-сторінок `/galaxy*`.
- **Owner-gated, не чіпати без слова власника:** UIX-8.1 (blocked на борді), telenetis license, rebook genpdf, TLS/mkcert, API keys, ORR MPL, RS27-4 (Blaze x86_64-артефакт).
- **Не чіпати:** poolAI `.gitignore` owner line, llama-rs `vendor/`, mesh-node (owner-gate), `data/*`, `.env*`, ключі. `git add -A` заборонено.

## Промпт на 2026-12-20 (сталий стан: GSV закрито; Muse на ліміті до 25-го)

Reality-first: спочатку `git status`, `git branch -a`, `git log --oneline -5`,
`git remote -v`, `git fetch origin` у кожному репо, яке береш.

- **GSV закрито 2026-12-20:** `main` = `86a7506` (local + origin), `linux-port`
  видалено. Гейт PASS 664.7 s, доки: [`HANDOFF_NEW_SESSION.md`](HANDOFF_NEW_SESSION.md).
- **Muse недоступний до 2026-12-25** (ліміт) — нових `linux-port` комітів до того
  не буде; не чекати на них.
- **Брати по одному проєкту** з таблиці
  [`gsv/ECOSYSTEM_HANDOFF_2026-12-18.md`](gsv/ECOSYSTEM_HANDOFF_2026-12-18.md)
  (розділ «Стан на 2026-12-20»): poolAI → telenetis → rebook → adoreble_wifi →
  LinFS → llama-rs → rusty-engine → gsv-fruttyfly → ORR_DESKTOP.
  Кожен: fetch → звірити head → **гейт однією командою** (poolAI `cargo gate` з
  повним suite, решта `cargo xtask gate`) → зелений: merge + push + видалити
  `linux-port` + рядок у handoff; червоний: стоп, перша помилка дослівно.
- **RS27-5 вирішено 2026-12-20:** Serde adopt · Hyper adopt · Topcoat partial ·
  Moka partial · Rig defer · Blaze defer/blocked. Linux CI увімкнено
  2026-12-20 (`cargo xtask ci` + `.github/workflows/linux-ci.yml`). Не чіпати:
  owner-gate проєкти (omniroute, coreboard_labs_shop, sport-forcast, gsv-wgpu,
  mesh-node), `data/*`, `.env*`, ключі. `git add -A` заборонено. Термін —
  wgpu/WebGPU-вузол.

Нижче — історія попередніх промптів (не переписую).

**План наступної сесії (owner, 2026-12-15):** security-ресерч по станах проєктів
екосистеми → як правильно вести перевірку безпеки тікетами за GSV-процесом (борд,
claim/done, evidence) → лише потім код. Контекст: історія poolAI містить справжній
прострочений `certs/key.pem` (`6905b883f`), локальні сертифікати ротовано 2026-12-15
(gitignored), rewrite історії = owner (PH-SVC36).

**Оновлення 2026-12-15 (продовження):** QSA row-list A/B на 2.5k виконано (біт-ідентичний
вихід, wall 3754 → 3279 s одним прогоном на плече; деталі в
[`gsv/research/QSA_PREFILL_AUDIT_2026-12-14.md`](gsv/research/QSA_PREFILL_AUDIT_2026-12-14.md))
і sport-forcast картка Польщі оновлена до 19-ї черги (`3798780`). Повний 8.7k A/B теж
зроблено: wall 15 948 → 13 142 s (−17.6 %), біт-ідентичний вихід.

**Оновлення 2026-12-15 (закриття вебресерч-сесії):** дайджест 8 тем з URL+датами і
результатами сесії — [`gsv/research/NEXT_SESSION_RESEARCH_2026-12-14.md`](gsv/research/NEXT_SESSION_RESEARCH_2026-12-14.md) §7–7.10.
Запушено: kit native V2 (`opencode.json`, wiring V1+V2, Cursor→Grok Build), WeightBench v2
`WB-WRITE-01` + `edit_fraction` (rusty-engine `b7d9c46`), QSA row-list патч + bitwise тест
(`675b748`, `3ceebe4`; rusty-engine `origin/main` чистий за owner go). QSA повний A/B,
sport-forcast оновлення таблиць і llama-rs CI-логи лишились owner/вікно-gated.
Промпт нової сесії: [`gsv/research/NEXT_SESSION_RESEARCH_2026-12-15.md`](gsv/research/NEXT_SESSION_RESEARCH_2026-12-15.md).

**Навігація екосистеми → 100 % (актуальна, 2026-12-13):**
[`gsv/ECOSYSTEM_100_PLAN_2026-12-13.md`](gsv/ECOSYSTEM_100_PLAN_2026-12-13.md) — стан усіх
15 зареєстрованих дерев, master-таблиця «вільно до 100 % / owner-gated», черговість
фаз 1–4. Відкривати цей план перед product pick.

**Оновлення 2026-12-13 (ES-1 закрито):** батчований dense-prefill у `qwen4-greedy`
(rusty-engine, opt-in `RUSTY_BATCH_PREFILL`) — HC mix + stateless-проєкції уваги/indexer
одним matmul по рядках промпту; GDN/conv/KV/QSA/MoE лишаються token-ordered. A/B на
реальному 35B split GGUF, 64-токенний промпт: top5 ідентичний `[561 733 1061 271 357]`,
wall **320 → 218 s**, I/O **133.9 → 73.8 GB**. **ES-3 закрито**: read-only огляд Strata
([`gsv/research/STRATA_DESIGN_REVIEW_2026-12-13.md`](gsv/research/STRATA_DESIGN_REVIEW_2026-12-13.md))
— adopt: prefetch-overlap (ES-3-b), CLI prompt-prefix KV reuse (ES-3-c), QSA >8k вимір (ES-3-d);
reject: pin-all RAM, expert skipping. **ES-2 закрито**: аудит показав, що `logging/setLevel`
не гейтить жодної опційної фічі (лише legacy `notifications/message` + discovery/UI), docs
оновлено, sync ok, 62==62. **ES-4 note зроблено** (poolAI
`docs/development/ES4_OPENRAFT_MIGRATION_DECISION_2026-12-13.md`): рекомендація тримати
async-raft до openraft 1.0 / реального multi-node; сама міграція чекає owner. **ES-8
закрито**: KV-compression note ([`gsv/research/KV_COMPRESSION_NOTE_2026-12-13.md`](gsv/research/KV_COMPRESSION_NOTE_2026-12-13.md))
— FP8-style KV лишається дефолтом, TurboQuant лише коли >8k прогін покаже KV як боттлнек.
**ES-7 експеримент закрито негативно**: K=16 кеш дає 3.3% wall (151→146 s), seed після
prefill — 0% (146→146 s), вихід ідентичний; без зміни дефолтів (rusty-engine `ef2a5b2`).
**ES-3-c закрито**: opt-in prompt-state reuse у `qwen4-greedy` (`RUSTY_QWEN4_STATE_DIR`,
rusty-engine `30d6a1e`) — повторний промпт пропускає prefill, продовження біт-ідентичне.
Далі: ES-3-b (prefetch overlap) або ES-3-d (QSA >8k вимір) або owner pick; ES-5 owner-gated.

**Підготовка наступної сесії (веб-ресерч 2026-12-12, після дренажу):** ця сесія закрила poolAI UI-чергу UIX-8.2a/8.2b/8.3/8.4/8.5/8.7 (усі `done`, запушено) і додала GSV-нотатки MCP 2026-07-28 + MoE cross-precision. Повний дайджест з джерелами та оновленою чергою:
[`gsv/research/NEXT_SESSION_RESEARCH_2026-12-12.md`](gsv/research/NEXT_SESSION_RESEARCH_2026-12-12.md).
Черга наступної сесії: 1) **UIX-8.6** `raft_rpc` wiring (спершу дизайн побудови `RaidRaftNode`; axum 0.8 дозволяє merge станів через `with_state`-інференс; `async-raft` не підтримується, `openraft` 0.10.2 — окремий бенд), 2) **QSA >8k live-прогін** (очікуй повільний prefill: llama.cpp #33836 ще open, Vulkan sparse FA лише ≤8 токенів), 3) **WeightBench-informed Qwen4 battery** (спершу малі control policies + reading, not LM patching), 4) **UIX-8.8** повний гейт (потрібен CI), 5) ~~2 давні червоні тести `poolai-ui-core`~~ — **вже зелені** (poolAI `ae2587ca8`; `cargo test -p poolai-ui-core` 336/0, звірка 2026-12-14).

**Оновлення 2026-12-12 (сесія 3):** **UIX-8.6 закрито** в poolAI — raft-вузол вимкнений за замовчуванням, конфіг `POOLAI_RAFT_*`, `/raft/*` мержаться лише з прикріпленим вузлом; `cargo test-raft-ci` + `raft_integration` green, live `/raft/vote` 404→422. Черга далі: **QSA >8k**, **WeightBench battery**, **UIX-8.8** (CI), 2 червоні тести `poolai-ui-core`.

**План оновлень екосистеми (веб-ресерч, 2026-12-12, сесія 3):** [`gsv/research/NEXT_SESSION_RESEARCH_2026-12-12.md`](gsv/research/NEXT_SESSION_RESEARCH_2026-12-12.md) розділ «Ecosystem steady-state review + upgrade plan» — стіни сталого стану по продуктах, виписки з YouTube-списку (лише назви), веб-джерела (Strata, NInfer, EAGLE-4, TurboQuant, KTransformers, openraft) і тікет-черга **ES-1…ES-8**. P0: **ES-1** батчований dense-prefill у `qwen4-greedy` (заміна per-token `matvec_*` на `matmul_*`; розблоковує вимір QSA >8k), **ES-3** read-only дизайн-огляд Strata, **ES-2** MCP 2026-07-28 зріз. Owner-gated: **ES-4** міграція на openraft, **ES-5** auth для `/raft/*`. Наступна сесія створює тікети на борді й виконує по одному з push+самарі.

**Сесія 2026-12-12 (free drain: FF-34..FF-42 + QWEN4 P3-6w/P2-1c):** gsv-fruttyfly -
тюнінг-черга FF-34..FF-37 закрита (value-ordered blind fallback, чесна нагорода
compile-раунду, 3 епізоди + in-flight кнопка; повторний вимір: rounds `[4,5,4,4,4]`
без змін, rewards `[4.0,4.0,4.0,3.9,4.0]`) і completeness band FF-38..FF-42
(seed+toggle навчання в лабі, FlyWire import CLI, bench-панель, connectome
export/validate, checkpoint export/import) - **246 тестів**, усі тікети закрито.
QWEN4: P3-6w (`3fbfa5a`, QSA cell-mask helper + 6 тестів) і P2-1c (`94286e8`,
артефакт `mesh-wasm.wasm` 21 154 B прийнято в контракт; live `:9999` уже віддавав
його). Відкрито на борді: **CLN-1** clippy-борг `moe_forward.rs` (перший safe
пункт наступної сесії) і старі owner-gated `QWEN4-OWNER-14` / P6.2. Усі репо
clean/pushed.

**Сесія 2026-11-30 (AGI-12 — сталевий стан + хендсофф, product pick GSV):** живий аудит
MCP/MSYS2: хаб `:9999` **up** v0.249.0 (`version_lag=false`, 62/62 tools), watchdog pid 8592
alive, S: **24.3 GiB free** / target 30 GiB, **16/16 репо чисті** без ahead/behind (GSV
`20ef7be`, poolAI `98492357b`), `cargo clippy --all-targets` **0 warnings**. keep-live: gsv up,
**telenetis (required relay) down** — owner обрав **fail-open**; llama-rs/rusty down,
omniroute policy-down, poolAI `:8091` down (ECO-8.4, owner-gate). Борд: P6.2 module 1–3
`done` з CI-доказом (runs 1719/1720), лишились module 4 (ui-admin) + ≥40-suite collapse.
Хендсофф-канон: [`gsv/reports/STEADY_STATE_HANDOFF_2026-11-30.md`](gsv/reports/STEADY_STATE_HANDOFF_2026-11-30.md),
план [`2026-11-21-ecosystem-next-tasks.md`](superpowers/plans/2026-11-21-ecosystem-next-tasks.md)
отримав RECONCILED-блок. Тікети-наступники (усі `open`): `t-1796069074573518000` (P6.2
module 4, **CI-only**), `t-1796069074739681100` (telenetis relay, **owner-gated**),
`t-1796069074862894600` (omniroute CNV-1 W22). Board `next` = ECO-4
`t-1793795030452014000` (решта — owner-рішення). Сесійний тікет `t-1796069061668321300`.
Межа: не піднімати `:8091`/тунелі, не крутити токени, не `git add -A`, не вбивати
`target/live` перед тестами. Наступний drain = **P0 ECO-4** або за явним owner-піком.

**Закриття сесії 2026-11-30 (пізній зріз):** усі хендсофф-рядки виконано — omniroute
**W29** (`7885e01`) + **W30** (`ee851e6`), poolAI **P6.2 module 4** (`97656fb12`, FM
MODULE-P62-UIADMIN, vision rev 503), GSV-board `64a4bab`. Усі три репо чисті; хаб up,
62/62 tools, 23.3 GiB free. CI run **1722** для poolAI `success` (14 ✅ / 0 ❌ / 2 skips) — FM MODULE-P62-UIADMIN = CI green.
Більше розблокованих рядків немає: PH-S3139 = лише покажчик черги, W31+ — owner-пріоритет,
решта — owner/runtime-gated. Нова сесія починається зі свіжого product pick, не з
неявного продовження. Фінальний зріз: [`gsv/reports/STEADY_STATE_HANDOFF_2026-11-30.md`](gsv/reports/STEADY_STATE_HANDOFF_2026-11-30.md) §6.

**Оновлено:** 2026-11-28 — GSV `5d6d058` / rusty-engine `81262f8` / LinFS `19dd53f` / sport-forcast `8ec013c` / adoreble_wifi `141ede0` · crate `0.249.0` (звірка C1); GASV G32–G49 done; **ecosystem repair 22/22 закрито** (див. окремий абзац нижче); **новий steady state: streaming 4-bit MoE гілка FWD-1…8 + LOAD-0…6 + SCALE-1a + PEER-1 ЗАВЕРШЕНА** — див. нижче. Канон дебагінгу — `docs/gsv/GSV_DEBUG_CANON.md`; root-cause 588-col Q4_K сегментного референсу знайдено й виправлено (`tensor_raw_range` block-alignment), Phone-кеш/WebGPU гіпотези спростовані. Другий root cause (huge-expert `g-7360` `max_err~795`) = субнормальний f16 у WASM `mesh_dequant_q4_k` (`e=0` замість bias-1 `113`); виправлено + golden parity, `.wasm` 28 035 B (FIX-3 `ce5a4bb`, md5 `30bd74ad…`) задеплоєно з `no-store`. BENCH/STREAM: `cargo xtask moe-bench` (artifact-backed Q4_K `weights_matvec` → `data/moe_bench.jsonl`); план `docs/gsv/research/GASV_STREAMING_MOE_PLAN_2026-11-26.md` — 21 ГБ стрімиться з дзеркала range-read+sha256; expert-aware forward orchestrator **реалізовано** (`moe_forward.rs`), головний блокер 40-layer — environmental (2 flapping peers, concurrency=1), не код; реалістично <1 tok/s на 2 пірах. BENCH-2 (sweep 8 shard × gate/up/down) частково: gate `g-7363` PASS 130.98 MFLOPS, up `g-7364` PASS 187.06 MFLOPS (max_err 3.47e-18); down заблокований від'єднанням телефонів. Знайдено TTL-баг 300 c на 220 МБ Q6_K шард → 1200 c для `cols>200_000`. Огляд ландшафту двигунів (llama.cpp/vLLM/Strata/PolyStrata/WebGPU P2P/k8s) + скетч `moe_forward.rs`: [`gsv/research/GASV_ENGINE_LANDSCAPE_MOE_ADAPTATION_2026-11-26.md`](gsv/research/GASV_ENGINE_LANDSCAPE_MOE_ADAPTATION_2026-11-26.md). `PolyStrata` = union-backend, не кластерний планувальник; «спілка» як артефакт не існує. Повні Q4_K vision forwards на кластері: 23/23 (2304), 27/27 (2048), 27/27 4-токенний (1024 × 4); інструменти `--image/--out/--checkpoint/--resume/--image-tokens`, `vision-chat`, result bus. rusty-engine: PH-1204 `--vision-prefix [--vision-at N]`, PH-1205 multimodal wire `vision_prefix_b64`. Automation видалено (ціль досягнута); RAM блокер знято після ребусту хоста. G13 blocked, G19 blocked (без безпечного кандидата; звірка 2026-11-28). Гейти: cargo test 0 failed · loc-audit 99.68% · rules-check 5/5 · MCP tool_count 61. Жодного image→answer/quality-claim — потрібне навчене вирівнювання. Пріоритезований беклог (історичний): [`docs/superpowers/plans/2026-11-21-ecosystem-next-tasks.md`](superpowers/plans/2026-11-21-ecosystem-next-tasks.md). Симбіоз/доналаштування: [`docs/superpowers/plans/2026-11-21-ecosystem-symbiosis-tuning.md`](superpowers/plans/2026-11-21-ecosystem-symbiosis-tuning.md).
**Сесія 2026-11-28 (екосистемний drain):** GSV `0bea4e2`, rusty-engine `bc236ac`, LinFS `33f96d2`, sport-forcast `0b29c1c` — усі clean/pushed. Через MCP закрито PH-1203/1204/1205, ECO-8.3 LinFS і sport-forcast; **PH-1202 лишається `in_progress`** (structural + реальні BF16 mmproj-ваги зроблені, але golden-фіксайтів mtmd на диску немає). rusty-engine: A1 expert-range loader, A2 q35moe topology, ViT + 4×/16× compressor, dense `prefill_with_vision`, `messages[].images` (P6 PPM/BMP), `rusty-vision` heartbeat-gated row у GSV-каталозі. Гейти: fmt `--check`, clippy `--all-targets -D warnings`, `cargo test` 0 failed у всіх репо; loc-audit **99.68%**, vision sync rev **516**, next **PH-S3139**. Межа: жодного image→answer/quality-claim; PH-406/1206 owner-gated (G13 blocked). Борд-коміти GSV `432e8a3`/`0bea4e2`, каталог `5622796`. **Аудит Rust 1.100 / Wasm 3.0:** [`gsv/research/RUST_1_100_WASM_STANDARDS_AUDIT_2026-11-28.md`](gsv/research/RUST_1_100_WASM_STANDARDS_AUDIT_2026-11-28.md) — recommendation-only, proposed ECO-9.3…9.10, owner gates marked; PH-1202 рядок повернуто в `open` закінченням lease (`02d6b00`).

**Сесія 2026-11-30 (owner go 9.4 = A / 9.7 = A):** rustc/cargo **1.100.1** (floating GNU
channel без зміни `rust-toolchain.toml`), Binaryen 133 + `cargo xtask wasm-opt`;
`mesh-wasm.wasm` **20 084 B** (було 28 035), sha256 `96e250bd…76360`, живий `:9999` віддає
новий артефакт, Q4_K golden green, GSV `cargo test` **616/0**.

**Сесія 2026-11-29 (ECO-11, 20/20 тікетів закрито):** read-only аудит 16 проєктів → звіт
[`docs/gsv/reports/ECOSYSTEM_PROBLEM_AUDIT_2026-11-29.md`](gsv/reports/ECOSYSTEM_PROBLEM_AUDIT_2026-11-29.md)
і план [`docs/superpowers/plans/2026-11-29-eco11-ecosystem-hardening.md`](superpowers/plans/2026-11-29-eco11-ecosystem-hardening.md).
Виправлено: gsv-wgpu grant forgery + bounds, mesh-node manifest panic, CI llama-rs/poolai/telenetis/adoreble,
`/ui` headers, `LicenseRef-Proprietary`, чесний ORR description, RAM-сигнал у cycle-watch (read-only), warn-only `[lints.cargo]` у 7 workspaces (ECO-11.14…11.20).
Усі remote-репо clean/pushed; `gsv-wgpu`/`mesh-node` — локальні коміти (remote owner-gated).
Обидва gated рядки закрито за явним owner «продовжуй»; лишаються окремі owner-рішення:
hard-rotation policy для poolAI та argon2/bcrypt замість SHA-256.

**Локальні моделі/ролі:** GGUF (omni/local-hybrid, bunke-rock/rusty) — Granite A800M, MiniCPM-V 1B/35B, Inkling 2 Mini UD-Q4_K_M (+mmproj) у `S:\rust\rusty-engine\data\models\`; Q4_K vision companions у `L:/gsv_mirror/models/gsv-versus-ai/`: `gsv-versus-ai-vision-q4k.gguf` (2048), `inkling2-vision-q4k.gguf` (2304), `minicpm1b-vision-q4k.gguf` (1024); `gsv-versus-ai-full-q4k.gguf` 733 tensors, канон F32 `25fadfbb…` не змінено. NanoJev — **safetensors eval/research** (не GGUF serve), перевірено `nanojev inspect` → **322 tensors**. Деталі: [`gsv/LOCAL_MODEL_ROLES_2026-11-21.md`](gsv/LOCAL_MODEL_ROLES_2026-11-21.md) · [`gsv/GSV_OMNI_CATALOG.md`](gsv/GSV_OMNI_CATALOG.md).
**Steady state — streaming 4-bit MoE (FWD-1…7 + LOAD-0…6, усі тікети done, GSV `d9e4730`):** `src/boxes/moe_forward.rs` = per-expert byte-range адресація + router/top-8 + `swiglu`/`combine` + 1-layer coherent forward + `routing_stats`/Gini + `HotExpertSet` (динамічний LRU + watermark) + **LOAD-4 паралельні експерти (Semaphore 2)**. Data plane: `weight_store.rs` LOAD-0 memo+batched accounting, LOAD-2 bounded cache 256 МБ з counters, LOAD-3 coalescing helper; `server/mod.rs` LOAD-5 octet-stream chunk GET + `x-gsv-key`; `moe_pack.rs` LOAD-1 expert-major pack (4096-aligned gate|up|down + sidecar manifest, sha256 fail-closed), LOAD-6 pack підключено до forward через `--pack <dir>`. **Pack на дзеркалі:** `L:/gsv_mirror/models/gsv-versus-ai/expert-pack/` — 40 шарів × 522 190 848 B = **20 ГБ**, 40 `.pack` + 40 `manifest-LNN.json`; L: 6.6 ГБ вільно; source 21 ГБ GGUF immutable. CLI: `cargo xtask moe-bench | moe-expert-canary | moe-forward [--pack] | moe-routing-profile | moe-hotset | moe-pack`. Живі факти: LOAD-4 wall **101–134 c** (було 270–282 c); LOAD-2 cache hits=1/misses=1/589824 B; 64-токенний профіль `hot_count 8`, gini 0.969; hotset 15.6 МБ/256 МБ; LOAD-6 A/B pack 101 c vs GGUF 103 c, обидва `max_err 5.35e-11` і біт-ідентичний output; **semantics fix:** down бере реальний SwiGLU-вектор (був onehot). Gate/up sweep 130.98/187.06 MFLOPS (3.47e-18). Флот **`#43` + `#39`** (valhall `#44` owner забрав). Канон: [`gsv/research/GSV_STREAMING_OFFLOAD_RESEARCH_2026-11-26.md`](gsv/research/GSV_STREAMING_OFFLOAD_RESEARCH_2026-11-26.md) + [`GASV_ENGINE_LANDSCAPE_MOE_ADAPTATION_2026-11-26.md`](gsv/research/GASV_ENGINE_LANDSCAPE_MOE_ADAPTATION_2026-11-26.md). **PARKED:** LOAD-1 повний pack ✅ зроблено; SCALE-1 in-memory registry — до реального ≥10 active пірів. **Межа:** numerics/orchestration тільки — жодного image→answer/quality-claim; G13 blocked.

**Ecosystem repair (2026-11-27, ЗАВЕРШЕНО — усі репо clean/pushed):** GSV `f02d9ea` DOC-1 · `98e7cc7` MOD-1 (Belady 23 vs 32 transfers) · `fb8a361` MOD-2 · `37703e3` MOD-4 (prefill 8 / decode 4) · `ce5a4bb` FIX-3 (SIMD Q4_K wasm 28 035 B) · `8c60dfd` naming · `a149130` MOD-5 (**coalescer 9× slower → не wiring**) · `3e1daef`/`51b1512` plan; rusty-engine `4082a98` (cache 22.37 ms vs resident 62.09 ms — чесно повільніший); LinFS `cb28eda` LFS-1 + `9d75038` LFS-2; adoreble_wifi `eb471e3` ADO-5 phase 1. omniroute W25–W28 вже були done (інвентар stale); poolAI VM spawn = deferred by design. **Поза межею:** MOD-3 `wasm-opt` (потребує `pacman -S binaryen`), ADO-5 phase 2 AP, owner-gated G13/G19/SCALE-1/remotes/`:8091`/rebook/token rotate. PH-405/407 **закрито як superseded** за рішенням власника 2026-11-27 («пійшли іншим шляхом далеко, можна прибрати»): живого oracle не запускали; покриття — PH-405b + numeric golden + PH-405c (`6ed0cc0`) + synthetic bench `4082a98`. Якщо власник знову відкриє quality-трек — створити новий тікет з наданою моделлю, не воскрешати ці. **FWD-5 закрито логічною звіркою** (тікет `t-1795725845907114700`): Gini/histogram, lookahead/Belady+watermark, concurrency decision+Semaphore(2) вже в `moe_forward.rs` з тестами `fwd5_*`; окремого патча не потрібно. Канон: [`gsv/research/ECOSYSTEM_REPAIR_AND_MODERNIZATION_PLAN_2026-11-27.md`](gsv/research/ECOSYSTEM_REPAIR_AND_MODERNIZATION_PLAN_2026-11-27.md).

**Versus на мінімалках (VER-MIN, 2026-11-27):** [`gsv/research/VERSUS_MINIMAL_CLUSTER_FEASIBILITY_2026-11-27.md`](gsv/research/VERSUS_MINIMAL_CLUSTER_FEASIBILITY_2026-11-27.md) — numerics-only FFN-chain **можлива** на hub + 1 WebGPU-піер (#43) + стрімінг 20 ГБ pack з L: (A/B `max_err 5.35e-11`); **реальний forward неможливий** (немає attention/GDN/norm, PH-406/1206 open, G13). RAM 0.58 ГБ вільно, L: 7.3 ГБ — другий pack і BENCH-2 не робити.

**План до робочої моделі (VERS-PLAN):** [`gsv/research/VERSUS_WORKING_MODEL_PLAN_2026-11-27.md`](gsv/research/VERSUS_WORKING_MODEL_PLAN_2026-11-27.md) — A0 numerics green → **A1** чистий expert-range loader у rusty-engine (без вузла, перший код) → owner-gated PH-406/1206/1306 → G13. Today's gates: synthetic bench resident 25.69 ms vs cache 77.80 ms; gini 0.969; hotset prefill 8 / decode 4. PH-405/407 roadmap checkbox звірено.

**Наступне за логікою (2026-11-27):** (1) ~~multi-layer forward~~ FWD-8 ✅ реалізовано (`moe-forward-all --layers N --start-layer --pack`), живо 2-layer proof PASS + 3 шари в resume; 40-layer безперервно блокується environmental (2-flapping peers + concurrent=1 + stale-claimed single slot) — SCALE-1 територія, не код; (2) G13 (owner-gated runtime/quality) або PH-1204 навчене вирівнювання 4 × 1024 vision-токенів → реальні image bytes у PH-1205 wire → G13. G19 — не стартувати. BENCH-2 down — повторити, коли телефони стабільно онлайн (environmental). SCALE-1 — лише при реальному ≥10 active пірів. Хаб стабільний, WSH/VBS вотчер adoreble_wifi замінено на тихий Rust-watch. Історичний беклог SYM-1/SYM-6/SYM-4/SYM-2 та CNV-1 W23 лишається в планах, але не є поточним пріоритетом GASV.
**Стан середовища (оператор):** GSV хаб/канон `:9999`, live `target/live` не чіпати перед тестами/білдом; Pi 4 **мертва** (SD), 35B full-forward на цьому хабі **не** планується; mesh hot path — AP 2.4 GHz (див. `docs/gsv/MESH_ROADMAP_TASKS_2026-11-19.md`, `docs/gsv/MESH_FAILOVER_2026-11-20.md`, `docs/gsv/MESH_PWA_KEEPALIVE_2026-11-20.md`). Hygiene: actionable 0/0 (recheck 2026-11-20). mesh-node локальні коміти готові, remote **owner-gate**.
**Операторські канони:** [`HANDOFF_NEW_SESSION.md`](HANDOFF_NEW_SESSION.md) · [`gsv/SESSION_PRESET.md`](gsv/SESSION_PRESET.md) · [`gsv/MESH_ROADMAP_TASKS_2026-11-19.md`](gsv/MESH_ROADMAP_TASKS_2026-11-19.md) · [`gsv/GSV_OPENCODE_FREE_AGENTS.md`](gsv/GSV_OPENCODE_FREE_AGENTS.md) · [`gsv/GSV_AGI_PATH.md`](gsv/GSV_AGI_PATH.md).
**Правила:** MSYS2 bash, Rust-first, 1 commit/репо + push + самарі після зелених гейтів, без `git add -A`, без секретів/`rebook/**`/ваг, CNV-1 additive/opt-in, poolAI повні тести = CI.

---

## Історичні нотатки (pre-2026-11-21, не канон поточної черги)

Нижче збережено попередні оновлення/стани для контексту; для актуальної черги використовувати блок вище та `docs/superpowers/plans/2026-11-21-ecosystem-next-tasks.md`.

**Оновлено:** 2026-11-16 (закриття після Pi4) — **GSV `4650cb1`** · crate **0.248.0** · live `:9999` · **15 продуктів за `products --state` чисті** (mesh-node новий локальний плагін, без remote — owner створити GitHub repo). Зроблено **2026-11-16**: **PH-A1 gate ✅** · **PH-A2 placement API ✅** · **PH-A4 `products --state` ✅** · **автопіринг пірів ✅** · **робоча група 3/3 (PC-wgpu + 2 телефони)** → ** + Pi4 mesh-node як четвертий пір** (`pi4-cpu` **#36**, `arm/cortex-a72`, 4 ядра, 3 GB, **Wi-Fi внутрішній `wlan0` UP `192.168.2.168/24`** — self-boot з флешки; SSH user `pi` / ключ `mesh-node/images/debug_key.pem` (змінити на персональний); `ready_proofs=3`; **натест 35B ✅ — blk.1 ffn_gate_shexp g-98 shards=4: Pi виконав mt-98-1/mt-98-3, `max_err_model ≈ 2.2e-7`/`3.4e-7`**) · **35B blk.0 + blk.1 shared-expert LIVE** (`g-73..g-76` · `g-84..g-86`) · **hub падав ≥7 разів за 15–16.11 (RAM)** — хаб сьогодні піднімався щонайменше 5 разів вручну, watchdog піднято · держава RAM критична (750 MB вільних під навантаженням) · **/sys UX ✅** (sticky vitals bar, Mesh першим). Плани й стани адаптовано: [`superpowers/plans/2026-11-16-ecosystem-review.md`](superpowers/plans/2026-11-16-ecosystem-review.md), [`GSV_TECH_ROADMAP.md`](gsv/GSV_TECH_ROADMAP.md) ECO-10, HANDOFF шапка. **Наступні задачі (за логікою, owner):** (1) **RAM/EDR** — інакше хаб падатиме; (2) **Pi4 SSH key rotate** + персональний ключ/hostname; (3) ~~Pi4 weights_matvec~~ ✅ виконано; (4) **mesh-node repo remote** — owner створити GitHub repo platinoff/mesh-node → запушу; (5) **PH-A5 dedicated node** — тільки власник; (6) **ECO-8.2** (llama-rs sys bump, окремим бендом); (7) **chat-template fix** у rusty-serve (тікет `t-1794778713443485500`); (8) **WSP Phase 2** — лише з явного go. **Canon** [`gsv/GSV_AGI_PATH.md`](gsv/GSV_AGI_PATH.md). last PH-S3088 next PH-S3089.

**Оновлено:** 2026-11-16 (пізній дренаж, закриття) — **GSV `5ced1a7`** · crate **0.248.0** · live `:9999` · **усі 14 продуктів чисті й запушені** (`cargo xtask products --state` = чисто; CoreBoard `91480c2` запушено). Зроблено **2026-11-16**: **PH-A1 readiness gate ✅ завершений** (dispatch gate: heavyweight `weights_matvec` лише на ready-пірів у enqueue + poll; probe-операції відкриті для bootstrap; unit тест; live `mt-87` → #35) · **PH-A2 placement API ✅** (`GET /api/mesh/placement?model=…`; greedy fail-loud; blk.0/blk.1 shexp → #28/#35) · **PH-A4 `products --state` ✅** · **автопіринг пірів ✅** (`device_key` → same id; auto-prune; 34→30 rows) · **робоча група 3/3 (PC-wgpu + 2 телефони)** · **35B blk.0 + blk.1 shared-expert LIVE** (`g-73..g-76` · `g-84..g-86`; `max_err_model ≈ 1e-6`; валхал #35) · **/sys UX ✅** (sticky vitals bar, Mesh першим, peers згорнуто). Плани й стани адаптовано: [`superpowers/plans/2026-11-16-ecosystem-review.md`](superpowers/plans/2026-11-16-ecosystem-review.md), [`GSV_TECH_ROADMAP.md`](gsv/GSV_TECH_ROADMAP.md) ECO-10, HANDOFF шапка. **Наступні дії (owner):** PH-A5 dedicated ≥24 GB node (від нього залежить повний 35B forward + PH-A3/EAM) · звільнення RAM (hub падав ~6 разів за 15–16.11) · WSP Phase 2 лише після явного go. **Canon** [`gsv/GSV_AGI_PATH.md`](gsv/GSV_AGI_PATH.md). last PH-S3088 next PH-S3089.

**Оновлено:** 2026-11-16 (ревʼю екосистеми) — стани 17 репо знято (усі чисті; єдиний **ahead** — CoreBoard 1, запушено пізніше цього дня) · CRLF-шум відкочено (`AGENTS.md` ×4 + WSP brief) · ресерч подібних екосистем (exo/Mesh LLM ring × RAM-weighted partition · llama.cpp RPC <5 ms LAN · MoE-Infinity EAM + expert-cache prioritization · vLLM/Codeflare readiness-gate) — **висновки:** readiness перед placement, est-shard = ½ browser-reported GB, EAM-trace до PH-404, placement API — детермінована fail-loud. Новий адаптований план [`superpowers/plans/2026-11-16-ecosystem-review.md`](superpowers/plans/2026-11-16-ecosystem-review.md); кандидати **PH-A1..A5** (readiness gate · placement API · activation trace · `products --state` · 35B dedicated node). **Owner free-lane качається GLM/MiniMax; автопілот не бери.** Canon [`gsv/GSV_AGI_PATH.md`](gsv/GSV_AGI_PATH.md). last PH-S3088 next PH-S3089.

**Оновлено:** 2026-11-16 — **MiniCPM mesh + ECO-7.4 + `/sys` live**. Master: 35B-A3B на диску (verified), 1B=демонстрація. **Що сталося 15–16.11:** serve bugfixes UTF-8 `ae39cb5` · gpt2 `7f7c1ad` · **MC-2 LIVE ✅** (Android phones, g-72, real weights, `max_err ≈ 1e-6`) · **MC-6 ✅ done — ROLLBACK** (Inkling-as-candidate; trial 01 l23 FFN → collapse; trial 02 l15 attn_out → 43→33) · **ECO-7.4 ✅ done** (Rust 1.100.0 re-gate, 1048/1048, record-speed 518s) · **Monitor `/sys` ✅** (btop/nvtop панель, hub CPU/RAM/Disk + mesh peers, refresh 200ms–2s, peers self-report cores+GB — коміт `cc38004`) · **35B-A3B on disk ✅** (21.2 GiB Q4_K_M + mmproj, sha256 match HF; mesh live `g-73/74/75/76` SwiGLU shared-expert на Android phones; PH-1201-b `rusty validate` qwen35moe✅ `d7eb58a`). **MC-5** bench blocked by MC-1/35B. **MC-1** ExpertParallelDispatch тільки 35B-трек. **Хаб 4 тихі смерті** (памʼять); /sys live але RAM 87% — **звільніть RAM до наступної збірки**. Serve bugfixes `ae39cb5` · `7f7c1ad` · Serve chat template gap — тікет `t-1794778713443485500`. **Деп.:** WSP-G1 · WSP-G1-rusty ✅ · WSP-3 · PH-1202→1206 · PH-404/405/407. keep-live: gsv+telenetis up (перезапускався вручну щоразу); llama/rusty/omniroute down. **Canon** [`gsv/GSV_AGI_PATH.md`](gsv/GSV_AGI_PATH.md). last PH-S3088 next PH-S3089.

**S0 disk (2026-11-15 чистка):** S: з 4.7 GiB → **114 GiB**. Причина: GSV `target/` 60 G + poolAI 49 G (deps+incremental). Почищені всі реєстрових репо `debug/{deps,incremental,build,examples,.fingerprint,tmp}`, `target/live/` збережено; live-сервіси (gsv `:9999` + telenetis `:9800`) живі весь час. Канон — [`gsv/GSV_HYGIENE_DECISIONS_2026-11.md`](gsv/GSV_HYGIENE_DECISIONS_2026-11.md) §«target/ bloat incident».

**Стан 2026-11-15 (коротко):** GSV `5bdd365` (= origin/main), crate **0.248.0**, live `:9999` ok, watchdog lockstep false; ratio **99.59%**; **усі бенди GSV-WGPU D–J закриті** (band J — capacity planner + quotas); MiniCPM-V 4.7-1B генерує на runner35; PH-1305/1306 done. Free lane: **Flint 40B → GLM 5.3 → DeepSeek 1017** (429 → switch). Owner-gated: 8.4 `:8091` · 7.7 rebook; 7.4 date 2026-11-12. Не claim **RB-\***.

**Оновлено:** 2026-11-08 вечір — **OpenCode free lane** + **poolAI WSP** prep. Crate **0.244.0**, live `:9999`. Моделі з фрі токенами: **Flint 40B → GLM 5.3 → DeepSeek 1017** (fallback Zen free). Обов’язково читай [`gsv/GSV_OPENCODE_FREE_AGENTS.md`](gsv/GSV_OPENCODE_FREE_AGENTS.md) → `gsv_disk` / `gsv_keep_live` / `gsv_products` / presence / **один** claim. Черга: **ECO-8.5** (poolAI clippy WIP) → **7.3** tokio → **8.2** llama-rs → **8.3** dep-sweep → **ECO-9.1 WSP feasibility** (промпт у [`superpowers/plans/2026-11-08-poolai-wsp-feasibility.md`](superpowers/plans/2026-11-08-poolai-wsp-feasibility.md); RL/Decision → weight-space hybrid для малих моделей). Owner-gated: 8.4 `:8091`, 7.7 rebook books. **Не claim RB-\*** (cancelled з хаб-борду). keep-live зараз: gsv+telenetis up; llama/rusty/omniroute down. **Canon** [`gsv/GSV_AGI_PATH.md`](gsv/GSV_AGI_PATH.md). last PH-S3088 next PH-S3089.

**Оновлено:** 2026-10-27 (crate **0.244.0**, live `:9999` `version_lag=false`, MCP 60/60; keep-live gsv+telenetis(0.2.0)+llama_rs+**rusty** up, omniroute policy-down). `rusty serve` PID on `0.0.0.0:8090` (`qwen2.5-0.5b-q4_k_m`); `127.0.0.1:8090` is `rust_book.exe` — хаб ходить на LAN. Cursor live **3.27.14** (per-user `AppData\Local\Programs\cursor`); `Program Files\cursor` лишається **3.22.12** і не запущений — інсталятор `target/live/cursor-setup-3.23.exe` старіший, не запускати. OpenCode plugin **1.19.4** (stay 1.x unless `--major`). Vision MCP: mtime/`Arc` cache for ~360 KiB `manifest.json` + file-backed `git_head` (no spawn on hot path). **PH-1305** `in_progress` (lease OpenCode) — не забирати. Folder MCP `type: http` unchanged. **Canon** [`gsv/GSV_AGI_PATH.md`](gsv/GSV_AGI_PATH.md). last PH-S3088 next PH-S3089. — *історичний блок; актуальний — абзац вище*

> **Скан 2026-10-24 (історичний; актуальний стан — абзац вище):** GSV `f6f00e6` (= `origin/main`; + board/docs
> коміт цієї сесії), crate 0.244.0, live 60/60 tools; дошка **711 done / 14 open (8 owner-gated + 5 B12 vision + 1 B13 `PH-1306`) + 1 in_progress (`PH-1305` — orchestrator grok-4.7, lease) / 8 blocked**;
> rusty-engine `7afad27` (= `origin/main`, WIP `src/bin/rusty.rs` +51 — `rusty tokenize` для `PH-1305`, 244 тестів +7 ignored, Rust 99.0 %), prefill 961 tok
> **5.3–6.4 s**, rusty serve **up** (heartbeat → keep-live). **Наступний крок:** rusty-engine — `PH-203s`
> (attention онлайн-softmax + exp-таблиця) і **`PH-203t`** (matmul `w_rows=4` quad-pass + NT-store)
> **обидва виміряно й відкинуто 2026-10-24** (`benches/attn.rs`, `benches/kquant.rs` wrows-свіпи +
> interleaved t48/t96): продакшн = PH-203o/PH-203r біт-у-біт, golden не рухався; perf-черга закрита
> до NEON. **`PH-1201` spike зроблено** (ваги MiniCPM-V 4.7-1B у `data/models/`, `rusty inspect` з KV-дампом):
> text-core = **`qwen35`-гібрид** (18 GDN + 6 full-attn, QK-norm, zyxt-rope, vocab 248 094) → новий бенд
> **B13 `PH-1301..1304` закрито** (`model.rs` LayerKind+config/validate; `src/gdn.rs` — delta-rule
> стан 16×128², O(1) decode; `src/q35.rs` — QK-norm + q-gate `σ` + partial NeoX 64/256; zyxt =
> M-RoPE слоти за llama.cpp PR #29416, text-дегенерація точна; prefill==steps біт-у-біт;
> `src/runner35.rs`+`TextRunner35`+CLI — **реальний MiniCPM-V-4.7-1B генерує детерміновано**
> (7 ток. = 2.4 s; конвенції гейтів — pin-пара `PH-1305`);
> бонус: `nextn_predict_layers=1` — dspark head); **`PH-1305` узятий у роботу** (in_progress; WIP `rusty.rs`: `rusty tokenize` — pin-пара)
> (оракул `llama.cpp-omni`: pin-пара greedy + golden-файкстури + batched-prefill perf); vision = clip-548M
> **BF16(30)** (dtype-фікс улитий). Екосистема №1
> (`rusty-serve` у `routing.fallback_order`) — у коді GSV (default config) і провайдер живий. **Модельна
> політика owner 2026-10-24: цільова модель rusty-engine = MiniCPM-V 4.7** (official-GGUF, без Python;
> бенд **B12** — `src/vit.rs`, 4×/16× compressor, image-prefix, multimodal serve; тікети `PH-1201..1206`
> на борді + сценарій `rusty-engine-vision`; Qwen3-30B-A3B / Mixtral з цілей прибрано, Qwen2.5 = оракул). **Скан станів 2026-10-24:** llama-rs `70f1e3a` запушено (ahead 1→0), telenetis чистий (відкочено 70 файлів CRLF-шуму),
> rebook `1aae973` (dirty 1), omniroute `4835b9c` (10435 CRLF-файлів відкочено → залишилось dirty 5 реальних) і rusty-engine WIP `rusty.rs` — чужа робота, не чіпати. GSV: тільки
> owner-gated тікети або явний вибір owner (`cargo xtask products` → питання).

**Бокси (2026-10-21):** `cargo test` **480 s ok** (41 `gsv_watchdog_contracts`), clippy **0/0**, speed/rust
JSON перезаписані на `36e5eca`, vision `rev 516`, drift `ok`. Продукти: GSV запушено (`a35e7f4`) ·
rusty-engine 35 комітів запушено (`a4976e7`) · llama-rs ahead 1 + dirty 1 · telenetis dirty 70 ·
omniroute dirty 10440. **Рантайм:** rusty + telenetis були down → піднято windowless, keep-live
gsv + telenetis 0.2.0 + llama_rs + rusty 0.1.0 up (omniroute policy-down).

**Workspace:** відкрити Cursor на **`S:\rust\GSV`** або `gsv.code-workspace`. Не PoolAI як єдиний корінь.
Канон: [`gsv/GSV_VDT_KIT.md`](gsv/GSV_VDT_KIT.md) · реєстр [`gsv/PRODUCTS.md`](gsv/PRODUCTS.md).

```
agi
```

`agi` = drain **плюс** keep-live хаба. **Немає фіксованого піку:** питати продукт зі скану
(`cargo xtask products`), якщо власник не назве його прямо. Telenetis тепер **sibling plugin**
(`S:/rust/telenetis`, свій репо/`target/`), а не вкладена тека.

або

```
абракадабра
```

або

```
abrakadabra
```

`agi` = той самий drain **плюс** keep-live хаба (GSV / Telenetis / llama-rs / grid; OmniRoute policy-down) і тікет-борд.

**Порядок:** `cargo xtask products` → якщо власник не назвав продукт, **AskQuestion/question** по скану →
**S0 диск** у дереві продукту → HANDOFF того репо → drain (**без** mid-push) →
**один** commit у продукті → **`git push` + самарі**.

**Черга власника (2026-10-21): екосистема + двигуни.**
1. *Екосистема:* `rusty-serve` у `routing.fallback_order` (`src/boxes/omni/config.rs:30-63`) — провайдер
   `rusty-05` вже в `/api/omni/v1/models` (`http://<LAN>:8090/v1`); далі `catalog::host_ready`
   (model + `target/live/rusty_heartbeat.json` ≤ 60 s), keep-live картка, OmniRoute policy.
2. *Двигуни:* `S:/rust/rusty-engine` — після PH-203f/g/h (decode 10.9 tok/s, prefill 961 tok 23.5 s)
   наступний зріз **q8_0 kernel** (int8 dots; серійний matvec ≈1.5 GMAC/s) або matmul throughput;
   зміна численної схеми = окремий зріз з oracle + golden (`RUSTY_CAPTURE_GOLDEN=1`) і
   `cargo test --release -- --ignored` після будь-якої правки `src/forward.rs`.

Якщо **gsv:** always-on Galaxy (**bands 143–147 ✅**) + SW cache (**band 148 ✅**) + omniroute/semver (**band 149 ✅**) + live watchdog (**band 150 ✅**) + MCP catch-up (**band 151 ✅**) + MCP products select (**band 152 ✅**) + rust-first xtask (**band 153 ✅**) + watchdog ops card (**band 154 ✅**) + session token usage (**band 155 ✅**) + streaming usage / VDT git / owner tunnel (**band 156 ✅**) + OmniRouter catalog / quota timers (**band 157 ✅**) + live MCP stdio / sync check (**band 158 ✅**) + Cursor HTTP MCP / session SSE hold (**band 159 ✅**) + GSV sandbox MCP / no User leak (**band 160 ✅**) + vision lockstep + disk MiB (**band 161 ✅**) + live crate/version lockstep (**band 162 ✅**) + vision queue lockstep + bump auto-advance (**band 163 ✅**) + Cursor 3.16.29 kit lockstep (**band 164 ✅**) + watchdog live copy + lockstep observability (**band 165 ✅**) + settings / Godfather (**band 166 ✅**) + Telegram bind (**band 167 ✅**) + ticket board + MCP claim (**band 168 ✅**) + Telegram bus (**band 169 ✅**) + ticket scenarios / solo-squad (**band 170 ✅**) + ticket lease / stale reclaim (**band 171 ✅**) + live crate lockstep (**band 172 ✅**) + vision queue close-lockstep (**band 173 ✅**) + solo Telegram tickets (**band 174 ✅**) + MDS scenario band / solo walk / Telegram sync (**band 175 ✅**) + visible MCP session walk (**band 176 ✅**) + roadmap/plan hook-up (**band 177 ✅**) + scenario benchmark (**band 178 ✅**) + Godfather inbound poller (**band 179 ✅**) + watchdog process lockstep (**band 180 ✅**) + Galaxy glue + S0 disk on health (**band 181 ✅**) + MCP-readable Godfather envelopes + Galaxy MCP signal (**band 182 ✅**) + squad next-action + MCP catalog lockstep (**band 183 ✅**) + MCP session catalog lockstep (**band 184 ✅**) + Cursor catalog restart lockstep (**band 185 ✅**) + solo/squad/jail (**band 186 ✅**) + live Godfather member_count (**band 187 ✅**) + README SMIL presentations + docs tidy (**band 188 ✅**) + Settings Galaxy polish (**band 189 ✅**) + Galaxy About + type/fullscreen chrome (**band 190 ✅**) + channel roles + GitHub origin lockstep (**band 191 ✅**) + ranks + no CMD flash (**band 192 ✅**) + federated `kind:presence` (**band 193 ✅**) + federated `kind:claim` (**band 194 ✅**) + federated `kind:done` (**band 195 ✅**) + federated `kind:reclaim` (**band 196 ✅**) + logic-audit fixes (**band 197 ✅**) + logic-audit fixes II (**band 198 ✅**) + logic-audit fixes III — omni persist contention / fingerprint tail UTF-8 / version key match (**band 199 ✅**) + logic-audit fixes IV — ranks TG override thread-scope / tickets board write races (**band 200 ✅**) + logic-audit fixes V — products parse_cargo_name / usage SSE tail flush (**band 201 ✅**) + logic-audit fixes VI — ui esc attribute-quote hardening / vision git_head test contract (**band 202 ✅**) + logic-audit VII tests sweep — vacuous-assertion hunt, verdict clean (**band 203 ✅**) are closed.
**Next drain = owner pick** after a warnings-first scan. Spec [`GSV_SETTINGS_TELEGRAM.md`](gsv/GSV_SETTINGS_TELEGRAM.md) · [`GSV_SOLO_SQUAD_JAIL.md`](gsv/GSV_SOLO_SQUAD_JAIL.md).
Canon [`GSV_OMNI_CATALOG.md`](gsv/GSV_OMNI_CATALOG.md) · [`GSV_RUST_DEV.md`](gsv/GSV_RUST_DEV.md) · [`GSV_POST_ALWAYS_ON.md`](gsv/GSV_POST_ALWAYS_ON.md).
`cargo xtask git commit --file comitmsg/<name>.md` then `cargo xtask git push`. Grok Bot tunnel: `cargo xtask tunnel` (not on by default).
Always-on canon stays [`GSV_ALWAYS_ON_UI.md`](gsv/GSV_ALWAYS_ON_UI.md).
Speeds/Rust: `cargo xtask record-speed` + `cargo xtask record-rust`. Disk: `cargo xtask disk` (`--clean` keeps live).
Close: `cargo xtask bump --band N` (semver **and** vision queue **close of N**: last of N / first of N+1) then `cargo xtask fingerprint` in the same commit.

**⚠️ Canon run is `cargo xtask live` (`target/live/gsv-server.exe`) plus `cargo xtask watchdog`.** Do not kill the live copy before `cargo test`/`build`. Only stop `target/debug/gsv-server.exe` if it is the listener. After apply, the supervisor recopies and rebinds :9999; the watchdog respawns if that process is gone.

## Band стан

- **band 102** (PH-S1659…S1668) ✅ — GSV migration (bin, бокси, docs).
- **band 108** (PH-S1719…S1728) ✅ — roles/ratio canon: `GSV/docs/GSV_ROLES.md`; `gsv-loc-audit`
  (95.52% gate ✅); `tests/gsv_ratio_contracts.rs` (7); Ratio box + `GET /api/ratio` + UI card;
  `GSV/docs/{MEMORY,HANDOFF,NEXT,README}`; FM §5.12 §5.89; poolAI docs parity + HANDOFF/NEXT; vision-sync rev 458.
- **band 109** (PH-S1729…S1738) ✅ — Vision box: `GSV/src/boxes/vision.rs` (manifest/feed serde +
  read/save/load/wire/sync/drift); `gsv-vision-sync` bin (`--check`); `GET /api/vision*`; Vision UI card;
  `tests/gsv_vision_contracts.rs` (7); `GSV/docs/VISION.md` + `GSV_MIGRATION.md` rows ✅; poolAI vision
  README parity; FM §5.12 §5.90; GSV tests **101** (95.45% gate ✅); vision-sync rev 459.
- **band 110** (PH-S1739…S1748) ✅ — Vision map UI: `map_report`/`wire_map` → `GET /api/vision/map`
  (layers L0..L5 z-sorted + edge kinds); `GSV/ui/vision.svg` порт + `GET /assets/vision.svg` (audit
  Ignored, ratio-neutral); Vision Map card; `?status=` feed filter; contracts **106**; GSV ratio
  **96.01%** gate ✅; poolAI vision rev **461**; FM §5.12 §5.91.
- **band 111** (PH-S1749…S1758) ✅ — Sprint map + doc-preview: `sprint_map_report`/`wire_sprint_map`
  → `GET /api/vision/sprint-map` (sprint-scope/queue/session-tracks links + modules + kinds);
  `doc_preview`/`wire_doc_preview` → `GET /api/vision/doc-preview?id=` (node + 1-hop neighbors);
  Sprint Map + Doc Preview UI cards; contracts **113** (14 vision); GSV ratio **95.77%** gate ✅;
  poolAI vision rev **462**; FM §5.12 §5.92.
- **band 112** (PH-S1759…S1768) ✅ — Vision auto-sync + sprint-queue planning:
  `Extensions` mirror (read/save/load + `gsv_extensions.json` snapshot + `wire_extensions`
  → `GET /api/vision/extensions`); `wire_sync` → `GET /api/vision/sync` (re-mirror + drift gate);
  `sprint_queue_report`/`wire_sprint_queue` → `GET /api/vision/sprint-queue` (entries ∪ active plan);
  Vision Sync + Sprint Queue UI cards; contracts **118** (19 vision); GSV ratio **95.56%** gate ✅;
  poolAI vision rev **463**; FM §5.12 §5.93.
- **band 113** (PH-S1769…S1778) ✅ — Galaxy UI: node search + interactive map:
  `node_search`/`wire_node_search` → `GET /api/vision/node-search?q=&layer=` (case-insensitive
  id/label/path/sections, top-N 25 layer-z-sorted, links_out/in tallies); Vision Map card inline
  `assets/vision.svg` + layer filter chips + search → doc-preview deep-link; contracts **122**
  (22 vision + 19 server); poolAI vision rev **465**; FM §5.12 §5.94.
- **band 114** (PH-S1779…S1788) ✅ — GSV Sprint-board + progress UI:
  `sprint_board_report`/`wire_sprint_board` → `GET /api/vision/sprint-board` (open/closed/planned
  columns + `progress_pct` = closed/total); `sprint_progress_report`/`wire_sprint_progress`
  → `GET /api/vision/sprint-progress` (status counts + per-layer `node_count`/`linked_count`
  distribution, z-ascending); Sprint Board + Sprint Progress UI cards; contracts **140**
  (38 vision + 21 server); GSV ratio **95.02%** gate ✅; poolAI vision rev **467**; FM §5.12 §5.95.
- **band 115** (PH-S1789…S1798) ✅ — GSV migration completion (legacy vision supersession):
  `GET /api/vision/speeds` (`SpeedIndexReport` — latest test-CI + bench + history counts,
  mirror `gsv_speed_index.json`, empty-tolerant) та `GET /api/vision/rust-diagnostics`
  (`RustDiagnosticsReport` — latest warnings/errors/top_codes + history count, mirror
  `gsv_rust_diagnostics.json`, empty-tolerant); Speed Index + Rust Diagnostics UI cards;
  `GSV/docs/LEGACY_PARITY.md` audit (Speeds + Rust — єдині прогалини, закрито;
  `vision.js`/`vision.css` superseded); contracts **150** (40 vision + 23 server);
  GSV ratio **95.04%** gate ✅; poolAI vision rev **468**; FM §5.12 §5.96.
- **band 116** (PH-S1799…S1808) ✅ — GSV history charts (speed/rust analytics):
  typed `SpeedTestCiRecord`/`SpeedBenchRecord`/`RustDiagRecord` + `test_ci_history`/
  `bench_history`/`history` через wire (`read_speed_index`/`read_rust_diagnostics`,
  source fallback unchanged); `speed_index_chart_svg` → `GET /api/vision/speeds.svg`
  (Rust-rendered SVG: test-CI wall bars green ok / red fail, ≤24 runs, footer latest bench) та
  `rust_diagnostics_chart_svg` → `GET /api/vision/rust-diagnostics.svg` (warnings orange +
  errors red grouped bars, command footer); `<img>` charts у Speed Index + Rust Diagnostics
  cards; vision tests **153** (67 unit + 40 vision + 23 server); GSV ratio **95.26%** gate ✅;
  stand smoke: обидва SVG → 200 `image/svg+xml`; `poolai-ui-wasm` defer; poolAI vision rev
  **469**; FM §5.12 §5.97.
- **band 117** (PH-S1809…S1818) ✅ — GSV legacy vision deactivation:
  `GSV/docs/vision/index.html` → GSV pointer page (no `vision.js`/`vision.css` refs);
  `vision.js`/`vision.css` DEACTIVATED banner (band 117, архів — не видаляємо);
  `GSV/docs/vision/README.md` deactivation note; live link retarget: poolai-vision-sync feed +
  GSV `vision.rs` sample links → `http://127.0.0.1:8891/#b-sprint-board`;
  RUN_LOCAL/GSV_SERVER/docs-gsv README/SPEED_INDEX/RUST_DIAGNOSTICS → GSV;
  legacy test retirement (`poolai_vision_sync.rs` unit ×4, `galaxy_horizon_s1011/s1019/s1039`,
  e2e `vision.spec.ts`/`a11y.spec.ts` → deactivated pointer state; `VISION_MAP_BAND40_ROWS`);
  `LEGACY_PARITY.md`/`GSV_MIGRATION.md` band 117; GSV ratio **95.26%** gate ✅;
  poolAI vision rev **470**; FM §5.12 §5.98.
- **band 118** (PH-S1819…S1828) ✅ — GSV sprint UI migration (theme + focus map):
  `SprintThemeReport`/`sprint_theme_report`/`wire_sprint_theme` → `GET /api/vision/sprint-theme`
  (sprint `#a78bfa`/next `#c4b5fd`, pill/chip/queue colors, layer L0–L5 + edge-kind palettes);
  `sprint_token_matches`/`path_matches_glob`/`nodes_for_sprint`/`sprint_focus_svg`
  → `GET /api/vision/sprint-focus.svg?sprint=` (sprint-dim: in-scope accent, out-of-scope
  opacity 0.22/text 0.28, edges tinted; default active sprint; empty-state);
  Sprint Focus card + `--sprint*` CSS-змінні + sprint-pill/queue chips у Sprint Queue/Board
  cards; contracts **163** (44 vision + 25 server); GSV ratio **95.35%** gate ✅;
  poolAI vision rev **471**; FM §5.12 §5.99.
- **band 119** (PH-S1829…S1838) ✅ — GSV Galaxy UI full parity (colors + box behaviors):
  `GalaxyPalette` struct + `wire_palette` → `GET /api/vision/palette` (повний legacy `:root`
  palette: bg-deep/bg/panel/panel-solid/border/border-bright/text/muted/accent/accent-2/glow/
  sidebar-w, layers+layers_dim L0–L5, edge-docs/code/toml, ext-md/rs/json/toml, sprint,
  bg-tone, galaxy-bg-opacity + `ok`/`revision`); `starfield_svg(mode)` (deterministic LCG:
  eco sparse/static, fx dense+glow, ms medium) → `GET /api/vision/starfield.svg?mode=eco|fx|ms`;
  `galaxy_svg()` (radial nebula + spiral arms) → `GET /api/vision/galaxy.svg`; header chrome
  (RSS ticker `loadRssTicker`, GPU mode button Eco/FX/Ms cycle → `body.vision-(eco|fx|ms)`,
  power menu soft sync/reload/force offline); panel dock + Esc-fullscreen (`syncDock`,
  `.card.fullscreen`); contracts **183** (50 vision + 29 server); GSV ratio **95.18%** gate ✅;
  poolAI vision rev **472**; FM §5.12 §5.100.
- **band 120** (PH-S1839…S1848) ✅ — GSV Ratio 96% stretch:
  `gsv-loc-audit --stretch-96` advisory (`ratio.rs` `STRETCH_96_TARGET`/`stretch_target`/
  `meets_stretch_96`, `#[serde(default)]` compat) → **96.51%** (rust 10027 / product 10390) ✅;
  `boxes/ui.rs` (`esc`/`tab`/`bar` + 12 Rust card renderers + `render_card` + `CARD_NAMES` 12) →
  `GET /api/ui/card/{name}`; `ui/index.html` thin glue (`getText` → `rustCards` 12, 8 JS renderers
  видалено); contracts **204** (95 unit + 30 server + 6 ui); FM §5.12 §5.101.
- **band 121** (PH-S1849…S1855) ✅ — GSV OmniRouter box parity:
  `boxes/ui.rs` `render_omni` (summary/routing + recommended + providers table + models table +
  `format_number` grouping) + `render_card`/`CARD_NAMES` 13 + 2 unit tests →
  `GET /api/ui/card/omni` (`server/mod.rs` `"omni"` → `boxes::omni::wire`);
  `ui/index.html` `renderOmni` JS видалено, `rustCards` 13, `resync()` url drop;
  contracts **207** (97 unit + 30 server + 7 ui); ratio **96.73%** (rust 10191 / product 10536) ✅;
  FM §5.12 §5.102.
- **band 125** (PH-S1889…S1898) ✅ — GSV Vision/UI polish (a11y/error/offline/stand contracts):
  `boxes/ui.rs` 13 renderers error/empty-state HTML маркери (`err_html`/`empty_html`/`not_ok`,
  `<span class='err'>` + «— no data», no panic) + `gsv_ui_contracts` stand contracts for all 13
  (`RUST_CARDS` + error/empty markers) + a11y (`role=status`/`aria-live`/`aria-label`/`alt`/
  `aria-haspopup`) + offline-stable (`data-card` hooks, `getText` keep-last-good, `.card-status`
  badge на fetch fail); `server/mod.rs` canonical JSON error shape `{ok:false,error}` (`err_json`
  → preview/ui-card/ui-path/data-file/error-response/omni-test/spawn_cargo) +
  `gsv_server_contracts` canonical-shape contracts; `boxes/vision.rs` `wire_summary`
  empty-tolerant (`degraded` flag, error тільки при fallback) + consistent `ok`/`error` across
  `/api/vision*` (`gsv_vision_contracts` wire-shape contracts);
  contracts **221** (102 unit + 8 omni + 7 ratio + 32 server + 12 ui + 8 update + 52 vision);
  ratio **96.87%** (rust 11176 / product 11537) ✅; vision rev **492**; FM §5.12 §5.106.
- **band 126** (PH-S1899…S1908) ✅ — GSV stand smoke + ops canon:
  `gsv-http-stand-smoke` bin (`src/bin/gsv_http_stand_smoke.rs`, мірор poolAI
  `poolai-http-stand-smoke`): CLI `--base-url`/`--json`, `SmokeCaseResult`/`SmokeReport`,
  `check_ok`/`check_json`/`check_status`/`check_card`, `CARDS` 20, 48 live checks
  (core boxes + vision* ok-gate + SVG status + 20 ui cards non-empty html), exit 1 при FAIL,
  3 bin unit tests; `Cargo.toml` `[[bin]]`; `tests/gsv_stand_smoke_contracts.rs` (6):
  vision ok-gate (15) + struct-wire JSON (5) + status-only 200 (5) + cards render ok+html +
  report shape + card-list registry parity; docs canon (GSV_SERVER stand-smoke section,
  GSV_BOXES row, README 230 tests / structure / endpoints / status, roadmap band 126);
  contracts **230** (102 unit + 3 bin + 8 omni + 7 ratio + 32 server + 6 stand-smoke +
  12 ui + 8 update + 52 vision); ratio **96.87%** (rust 11176 / product 11537) ✅;
  vision rev **493**; FM §5.12 §5.107.
  **band 127** (PH-S1909…S1918) ✅ — GSV VDT kit (точка входу): `GSV_VDT_KIT.md` Accepted;
  `.agents/skills/` (abracadabra host + marketplace, без `poolai-documentation`);
  generic `.cursor/rules/` (session/roles/MSYS2/git/rust/cursor baseline);
  client mirrors `.cursor/skills/` + `.opencode/skills/`; `docs/gsv/PRODUCTS.md`;
  `gsv.code-workspace`; PoolAI thin pointer kit=GSV; `AGENTS.md` + `GSV_ROLES.md` entry-point.
  **band 128** (PH-S1919…S1928) ✅ — kit ops + grouped Galaxy UI: disk/git/speed/diagnostics
  scripts+bins; OpenCode AGENTS + `.opencode/package.json`; `GET /api/ui/layout` + sidebar
  groups; 27 Rust cards incl. health/update/ide/vision*; IDE jsonl preview; GitHub `platinoff/GSV`.
  **band 129** (PH-S1929…S1938) ✅ — canon port 9999 (`live_ui_url`, feed/pointer retarget) +
  `CARD_NAMES` 30 (`preview`/`terminal`/`sprint-focus`) + `rustCards` 23 + sidebar chip jump.
  **band 130** (PH-S1939…S1948) ✅ — chrome shell: real `/api/ui/card` wires + Rust RSS ticker HTML +
  `GET /api/ui/layout` `chrome` (7).
  **band 131** (PH-S1949…S1958) ✅ — Rust shell: layout nav HTML + live palette/theme CSS
  (`/api/ui/load-palette`, `/api/ui/load-theme`); JS CSS-var mappers removed.
  **band 132** (PH-S1959…S1968) ✅ — Rust header chrome HTML (`layout.header` + `data-action`) +
  node-search table from `/api/ui/card/node-search`; JS `tab` helper removed.
  **band 133** (PH-S1969…S1978) ✅ — localhost security: `--allow-lan` bind, CSRF POST gate,
  terminal cargo/git allowlists, `/data/{file}` allowlist, preview canonicalize.
  **band 134** (PH-S1979…S1988) ✅ — HTTP response hardening: CSP / nosniff / DENY / no-store,
  POST body cap 256 KiB.
  **band 135** (PH-S1989…S1998) ✅ — `gsv_mcp_openbot`: `gsv-mcp` stdio + `GET`/`POST /mcp`;
  box tools; auto-register `.mcp.json` / `.cursor/mcp.json` / `opencode.json`.
  **band 136** (PH-S1999…S2008) ✅ — MCP Galaxy UI (`/api/ui/card/mcp`, `CARD_NAMES` 32) +
  remaining read tools (19) + `.grok/config.toml`.
  **band 137** (PH-S2009…S2018) ✅ — MCP vision completeness (`gsv_vision` + sprint-map /
  doc-preview / node-search / sync / extensions / preview) → **26** tools.
  **band 138** (PH-S2019…S2028) ✅ — MCP resources + prompts (`gsv://` allowlist +
  `gsv_status` / `gsv_vision_brief` / `gsv_drain`) + `abrakadabra` trigger alias.
  **band 139** (PH-S2029…S2038) ✅ — MCP logging + completions (`logging/setLevel` +
  `completion/complete` for `gsv://` URIs and prompt names).
  **band 140** (PH-S2039…S2048) ✅ — MCP resource subscribe + logging notifications
  (`resources/subscribe`+`unsubscribe` + `notifications/message` + `notifications/resources/updated`).
  **band 141** (PH-S2049…S2058) ✅ — MCP HTTP SSE / streamable notifications
  (`Accept: text/event-stream` on GET/POST `/mcp`).
  **band 142** (PH-S2059…S2068) ✅ — MCP HTTP sessions (`Mcp-Session-Id` on
  initialize; `DELETE /mcp`; unknown id → 404).
  **band 143** (PH-S2069…S2078) ✅ — Galaxy chrome + type/chart (power menu stack,
  exclusive fullscreen, collapse-to-dock, `--fs-*`, SVG 168).
  **band 144** (PH-S2079…S2088) ✅ — live copy + apply (`scripts/gsv-live.sh`,
  `POST /api/update/apply`, UI offline until SSE `onopen`).
  **band 145** (PH-S2089…S2098) ✅ — VDT products picker (discover / select / open / scan).
  **band 146** (PH-S2099…S2108) ✅ — version bump + fingerprints (`gsv-bump-version.sh`,
  `docs/gsv/fingerprints.jsonl`, `GET /api/fingerprints`, ops card).
  **band 147** (PH-S2109…S2118) ✅ — README polish leftovers (`gsv-live.sh` Quick start,
  density tokens, live-copy architecture note, stand-smoke leftover contracts).
  **band 148** (PH-S2119…S2128) ✅ — Service Worker shell cache (`GET /sw.js` Rust-rendered,
  precache `/` + live CSS, skip `/events` `/mcp`, ops card `sw`).
  **band 149** (PH-S2129…S2138) ✅ — OmniRoute PRODUCTS.md (node, `npm test`) +
  semver minor = band (`gsv-bump-version.sh --band N` → `0.149.0`).
  **band 150** (PH-S2139…S2148) ✅ — live watchdog (`gsv-watchdog` probes `/api/health`,
  respawns `target/live/`; `GET /api/watchdog`; install HKCU Run / schtasks).
  **band 151** (PH-S2149…S2158) ✅ — MCP catch-up (5 tools + 2 `gsv://` resources).
  Spec [`GSV_POST_ALWAYS_ON.md`](gsv/GSV_POST_ALWAYS_ON.md).
  **band 152** (PH-S2159…S2168) ✅ — MCP `gsv_products_select` + scan-without-id (**32** tools).
  **band 153** (PH-S2169…S2178) ✅ — rust-first `cargo xtask` (**34** tools · **9** resources).
  **band 154** (PH-S2179…S2188) ✅ — watchdog ops card (`CARD_NAMES` 36) + fingerprint `model` (env then Cursor session).
  **band 155** (PH-S2189…S2198) ✅ — session token usage (OmniRouter + MCP bot + OmniRoute + vision-sync; `CARD_NAMES` 37, **35** tools).
  **band 156** (PH-S2199…S2208) ✅ — streaming OmniRouter usage + fullscreen chart imgs + `cargo xtask git` / `tunnel`.
  **band 157** (PH-S2209…S2218) ✅ — OmniRouter shared catalog + quota timers.
  **band 158** (PH-S2219…S2228) ✅ — live MCP stdio + POST `/mcp` CSRF skip + `gsv_xtask` `sync` `--check`.
  **band 159** (PH-S2229…S2238) ✅ — Cursor HTTP MCP + session SSE hold.
  **band 160** (PH-S2239…S2248) ✅ — GSV sandbox MCP / no User leak.
  **band 161** (PH-S2249…S2258) ✅ — vision lockstep PH-S2249 + disk MiB + `disk --clean` keep-live.
  **band 162** (PH-S2259…S2268) ✅ — live crate/version lockstep (health/update `crate_version`; watchdog apply when debug newer).
  **band 163** (PH-S2269…S2278) ✅ — vision queue lockstep (`PH-S2269` / last `PH-S2268`) + `cargo xtask bump --band N` auto-advance.
  **band 164** (PH-S2279…S2288) ✅ — Cursor 3.16.29 kit lockstep (rules / toolchain `cursor` / folder MCP `type:http` / sync).
  **band 165** (PH-S2289…S2298) ✅ — watchdog live copy + lockstep observability (`lockstep-fail`, live `gsv-watchdog`, oneshot apply).
  **band 166** (PH-S2299…S2308) ✅ — Settings + Godfather secret store. Spec [`GSV_SETTINGS_TELEGRAM.md`](gsv/GSV_SETTINGS_TELEGRAM.md).
  **band 167** (PH-S2309…S2318) ✅ — Telegram Godfather channel bind (dry-run). Spec [`GSV_SETTINGS_TELEGRAM.md`](gsv/GSV_SETTINGS_TELEGRAM.md).
  **band 168** (PH-S2319…S2328) ✅ — ticket board + MCP claim. Spec [`GSV_SETTINGS_TELEGRAM.md`](gsv/GSV_SETTINGS_TELEGRAM.md).
  **band 169** (PH-S2329…S2338) ✅ — Telegram bus between MCP bots (after 168).
  **band 170** (PH-S2339…S2348) ✅ — ticket scenarios + solo/squad MCP
  (registered product create, presence, done/error events, `gsv_dev` bench).
  **band 171** (PH-S2349…S2358) ✅ — ticket lease + stale reclaim
  (`lease_until`, presence renew, `gsv_tickets_reclaim`).
  **band 172** (PH-S2359…S2368) ✅ — live crate lockstep
  (watchdog successor, dead-peer takeover, `lockstep-wait`).
  **band 173** (PH-S2369…S2378) ✅ — vision queue close-lockstep
  (`bump --band N` = last of N / first of N+1).
  **band 174** (PH-S2379…S2388) ✅ — solo Telegram tickets
  (`gsv_telegram_ticket` · `/ticket` ingest · **48** tools).
  **band 175** (PH-S2389…S2398) ✅ — MDS scenario band + solo walk + Telegram sync
  (`memory-disk-speed` · `gsv-mds` · `gsv_tickets_walk` · **50** tools).
  **band 176** (PH-S2399…S2408) ✅ — visible MCP session walk
  (solo / squad / `gsv_dev` bench → Godfather lines).
  **band 177** (PH-S2409…S2418) ✅ — roadmap/plan hook-up
  (`run mcp bot hook up scenario` · `gsv_tickets_hook` · **51** tools).
  **band 178** (PH-S2419…S2428) ✅ — scenario benchmark
  (`gsv_tickets_bench` · `GET`/`POST /api/tickets/bench` · **52** tools).
  **band 179** (PH-S2429…S2438) ✅ — Godfather inbound poller
  (`gsv_telegram_poll` · `POST /api/telegram/poll` · **53** tools).
  **band 180** (PH-S2439…S2448) ✅ — watchdog process lockstep
  (`debug_newer_server` · hop successor · stop stale peer).
  **band 181** (PH-S2449…S2458) ✅ — Galaxy glue + S0 disk on health
  (`selectProduct` / `reclaimTicket` · `/api/health` `disk_ok`).
  **band 182** (PH-S2459…S2468) ✅ — MCP-readable Godfather envelopes
  (`gsv_telegram_decode` · Galaxy MCP signal · **54** tools).
  **band 183** (PH-S2469…S2478) ✅ — squad next-action + MCP catalog lockstep
  (`gsv_tickets_next` · `tools.listChanged` · **55** tools).
  **band 184** (PH-S2479…S2488) ✅ — MCP session catalog lockstep
  (JSON POST keeps `list_changed` for SSE hold · `listed_tool_count`).
**band 185** (PH-S2489…S2498) ✅ — Cursor catalog restart lockstep
  (`catalog_stale` · Galaxy restart Cursor — agent refresh does not re-list).
  **band 186** (PH-S2499…S2508) ✅ — solo/squad/jail (`jail.id` · squad_cap = channel members · join env).
  Spec [`GSV_SOLO_SQUAD_JAIL.md`](gsv/GSV_SOLO_SQUAD_JAIL.md).
  **band 187** (PH-S2509…S2518) ✅ — live Godfather member_count (`getChatMemberCount` fills `tickets.member_count`).
  **band 188** (PH-S2519…S2528) ✅ — README SMIL presentations + docs tidy (install / what-to-do).
  **band 189** (PH-S2529…S2538) ✅ — Settings Galaxy polish (labeled form, `squad_cap_override`, dark scrollbars).
  **band 190** (PH-S2539…S2548) ✅ — Galaxy About + type/fullscreen chrome.
  **band 191** (PH-S2549…S2558) ✅ — channel roles + GitHub origin lockstep.
  **band 192** (PH-S2559…S2568) ✅ — ranks + no CMD flash.
  **band 193** (PH-S2569…S2578) ✅ — federated `kind:presence` (remote jails on host board).
  **band 194** (PH-S2579…S2588) ✅ — federated `kind:claim` (remote jail claims host-board ticket).
  **band 195** (PH-S2589…S2598) ✅ — federated `kind:done` (finisher closes the claimed host-board row; ranks process-local).
   **band 196** (PH-S2599…S2608) ✅ — federated `kind:reclaim` (lease sweep / explicit release posts the reclaim; peer boards back to `open`; ranks process-local — lifecycle presence → claim → done → reclaim complete).
   **band 201–206** ✅ — logic-audit V–X sweeps (src / bins+ui / tests / cosmetic notes / non-Rust surfaces).
    **band 207** (PH-S2709…S2718) ✅ — logic-audit XI MCP protocol surface: re-initialize session reuse, batch initialize marks issued id, notifications-only POST → 202 Accepted, tracker single-snapshot payload, honest completion paging (+4 contracts, 712 tests).
    **band 212** (PH-S2755…S2765) ✅ — telenetis to 100%: security wiring (limit_layer + security_headers_middleware), HTTP status checks (gsv/client + bot/telegram), webhook reply, `From<reqwest::Error>` + `Display`, bus_queue cap 1000, graceful shutdown, +13 tests (55 total).
    **band 214** (PH-S27573…S27578) ✅ — telenetis Mini App initData HMAC-SHA256 verify (P0 of band-213 plan): `security/initdata.rs` real handshake verification (parse → sort signable → secret key HMAC key `WebAppData` → expected hash → constant-time hex compare; `auth_date` freshness + `user` presence), placeholder `csrf_check` replaced with a real verifier, `GET /api/verify` HTTP surface, deps `hmac` 0.12 + `sha2` 0.10, 14 new tests pinned vs independent OpenSSL reference vectors → telenetis **105** (91 → 105), version 0.214.0.
    **band 215** (PH-S27579…S27586) ✅ — telenetis Mini App Telegram-native layer (plan P1): `src/ui/miniapp.rs` (Platform classify/body-class, injection-safe `ThemeVar` for `--tg-theme-*`, en/uk/ru `t()` i18n table), `GET /api/mini-app/i18n?lang=`, JS `whereAmI()`/`applyTheme()`/`themeChanged`/BackButton/haptics/safe-area `--tg-viewport-stable-height` (never `100vh`) + `data-i18n`; 12 new tests → telenetis **117** (105 → 117); version **0.215.0**; `cargo xtask bump --band 215` re-synced vision lockstep (was drifted from band-214 close).
    **band 216** (PH-S27587…S27592) ✅ — telenetis live stream primacy (plan P2): `stream/backoff.rs` (`ReconnectPolicy` base 1s/cap 30s/max 6 exponential backoff + deterministic jitter), `stream/ws.rs` server keep-alive heartbeat (`{"type":"ping"}` every 25s) + broadcast `Lagged` drop-tolerance, `GET /api/live/config` server-authoritative schedule (`state::live_reconnect`), `app.js` exponential-backoff WS reconnect + SSE `/events` fallback after max_attempts (unified `renderFlow` + `data-feed` WS/SSE/offline badge); 9 new tests → telenetis **126** (117 → 126); version **0.216.0**.
     **band 217** (PH-S27593…S27598) ✅ — telenetis cold start (plan P3): `GET /api/snapshot?lang=` consolidated bundle (status+tickets+flows+workers+i18n+live in ONE round-trip; shared `wire_tickets`/`wire_workers`/`wire_flows`), skeleton screens in all 5 templates (`.skeleton` shimmer rows per `data-area` + `aria-busy` + preload hint), `app.js` `bootstrap()` = early `connectWS()` + `fetchSnapshot` → `hydrateFromSnapshot` clears skeletons and renders status/tickets/board/workers/roles/flows, `/start` server-side prefetch `bot/webhook.rs` `warm_start()` (best-effort GSV sync + `cold_start` flow, offline fallbacks `fetchI18n()`/`loadLiveConfig()`); 11 new tests → telenetis **137** (126 → 137); version **0.217.0**.
     **band 218** (PH-S2828…S2828) ✅ — telenetis Mini App board actions (plan P4): `src/actions.rs` `BoardAction` enum (Claim/Done/Error) + payload parsing + i18n keys + GSV forward; GSV `client.rs` `post_json` + `board_action`; `/api/board/claim|done|error` POST routes (initData HMAC verify → parse body → forward to GSV `/api/tickets/claim|done|error`); Mini App board Actions column buttons (`claim`/`done`/`error` with haptics + busy/ok states) wired via `app.js` `postBoardAction`, i18n keys `board.actions` + action.* in en/uk/ru; 18 new tests → telenetis **155** (137 → 155); version **0.218.0**.
     **band 219** (PH-S2829…S2829) ✅ — telenetis Mini App ticket lifecycle UX (plan P4 remaining P-scope): `BoardAction::Reclaim` + `available_actions(&str)` (open → [Claim]; in_progress → [Done, Error, Reclaim]; terminal/unknown → []) ; `POST /api/board/reclaim` (initData HMAC → parse → forward to GSV `/api/tickets/reclaim`); snapshot wires server-authoritative `actions` + ticket `body`; board detail row (`.ticket-detail` expand/collapse) + offline/error empty states + i18n coverage of remaining strings (`action.reclaim*`, `status.*`, `board.detail`/`no_description`/`no_actions`/`offline`); `app.js` renders buttons from `tk.actions` (fixed `renderTicketRows` 7-vs-6 column bug); 12 new tests → telenetis **167** (163 lib + 4 integration; 155 → 167); version **0.219.0**.
     **band 220** (GSV-hosted, owner pick) ✅ — GSV ranks + messaging polish (the deferred telenetis plan "ranks + messaging polish"): reason-bearing Godfather lines (`done … +1` / `error … −1`, ` (grace-held)` on held demotion — never a bare `+1`), `RankMove` returned from award/demote/apply/on-ticket-done/on-ticket-error, **demotion grace** (`GRACE_SECS` 1 h → held, event `grace-held`) + **top-tier host decay** (level ≥ 14, `HOST_DECAY_SECS` 14 d no-move → −1 on `wire()`, earned marshal never decays) + **peak snapshot** (`RosterRow.peak` high-water mark + `last_move_ts` RFC3339) in `src/boxes/ranks.rs`; `done`/`error_ticket` return `(Ticket, RankMove)`, `WalkStep.rank_delta`/`rank_held`, `solo_walk` threads Δ; `telegram.rs` polished line carries the reason; federation stays rank-free; 2 new tests → GSV 296 lib + contracts green; clippy 0; **GSV_RANKS.md**; version **0.220.0**. (`ui_card_tracker_renders_table_markers` pre-existing — tracker records absent from test store — fails identically on clean 551f61e, unrelated.)
     **band 221** (telenetis prod ops, owner pick) ✅ — telenetis prod deploy: `telenetis/Dockerfile` (multi-stage rust→debian-slim, non-root, 9800, `HEALTHCHECK /health`, plain `--bin telenetis` graceful SIGTERM), `docker-compose.yml` (`restart: unless-stopped`, `9800:9800`, `env_file .env`, `telenetis_data` volume, GSV `host.docker.internal:9999`), `.env.example` (env matrix — `PUBLIC_URL`/`WEBHOOK_URL`/`TUNNEL_ENABLED=0`), `deploy/systemd/telenetis.service` (systemd hardening, `EnvironmentFile`), `scripts/telenetis-boot-verify.sh` (5 surfaces, **7/7 live pass**), `docs/telenetis/ops.md` + README link; clippy 0 · 167 tests · version **0.221.0**. Closes PH-S2745/2746 prod-deploy intent.
**band 222** (telenetis bus bridge + hardening, owner pick) ✅ — fixed the **confirmed dead** telenetis↔GSV bus bridge: GSV `/api/telegram/bus` returns `{ok:true, messages:[…]}` (`src/boxes/telegram.rs:2540-2569`, `:2705-2751`) but telenetis `src/gsv/poll.rs` `spawn_poll_loop` read `envelopes`/bare array → presence/flow/forwarding never fired; now `extract_messages` reads the GSV `messages` key (legacy bare-array tolerated, reject logged at `warn!`), `post_bus_envelope` 5s timeout, 5 contract tests. Webhook secret-token auth: `TELENETIS_WEBHOOK_SECRET` → Telegram `setWebhook` `secret_token`; inbound `/webhook` must echo it in `X-Telegram-Bot-Api-Secret-Token` (constant-time `ct_eq`) else **403** (hermetic forged-update test). initData freshness on the server clock (`freshness_now` = `Utc::now()`, `authDate` ignored in prod). Outbound timeouts: `GsvClient` 5s/3s, `TelegramBot` 65s/10s. Ops: `.env.example` + README/ops + boot-verify secret support. clippy 0 · **177** tests (173 lib + 4 integration; was 167) · version **0.222.0**.
             **band 231** (framework refresh wave 1, owner pick) ✅ — inventory (Cargo.toml × crates.io, 6 Rust products) + research (Rust 1.98.1, reqwest 0.13 rustls/aws-lc NASM trap → **native-tls=schannel**, query-feature split) → GSV reqwest 0.13/toml 1.1/tokio 1.53/axum 0.8.9 zero API drift + **mimalloc** in gsv-server/gsv-mcp; telenetis reqwest 0.13 + sort_by_key fixes; **TrackerStore::save atomic tmp+rename** + tracker card test isolated (live-data half-write race gone). Plan `GSV_FRAMEWORK_REFRESH_PLAN.md`. clippy 0 · **820/0** · 99.48% · **0.231.0** · probe js_errs=0.
       **band 232** (perf wave 2, owner pick) ✅ — rayon `aggregate()` in `ratio::audit`: parallel per-file read/count, ordered collect+reduce (byte-identical BTreeMap; first read error preserved — 2 unit tests; `CategoryLoc` += PartialEq/Eq). Measured loc-audit median **222→194 ms (−13%)**. clippy 0 · cargo test **822/0** · stretch-96 99.48% · record 88s · version **0.232.0**.
       **band 230** (Firefox UI interactivity, owner pick) ✅ — real headless-Firefox click-through via new SLI bin **`gsv-ui-probe`** (geckodriver in `target/live/`, no npm): observers inject, 4 groups walked, every safe `data-action` clicked, destructive never; report+PNG to `target/live/`. Fixes from findings: `src/boxes/ui_errors.rs` ring + `POST /api/ui/error` / `GET /api/ui/errors` + health `client_errors` row + UI `sendBeacon`; **aria-busy** feedback on async clicks; **notify-update targeted** (39→2 fetch); scenario **`#tixScenario` select + 3 buttons** (72→3); fullscreen un-collapses. Plan `GSV_UI_INTERACTIVITY_PLAN.md`; re-probe `js_errs=0` ring `count=0`. 7 ui contracts + 5 ring unit + 3 probe unit → lib **320**; clippy 0; stretch-96 **99.47%**; version **0.230.0**; queue last PH-S2946 next PH-S2947.
       **band 229** (rules-drift check, owner pick) ✅ — `cargo xtask rules-check` = aggregated rules-vs-live drift report (`src/boxes/rules.rs`, new box): hard gates `git` (HEAD resolvable) · `fingerprint` (crate version recorded for product `gsv`) · `vision` (`collect_drift` clean) · `ratio` (≥ 95% via `data/rust_ratio.json`); soft `registry` (rows keep HANDOFF+NEXT) · `sli` (new-SLI pool) · `bench` (`speed_index_fresh` ≤ 31 d, date-only tolerant) · `live` (watchdog version == crate). CLI `rules-check` (`--no-live`/`GSV_LIVE_URL`, exit 0/1) + MCP read-only task `rules` (MCP_TASKS 5); doc `GSV_RULES_CHECK.md` + MCP resource `gsv://docs/rules-check` (doc-URI 11). 5 rules tests → lib **315**; clippy 0; stretch-96 **99.48%**; version **0.229.0**; queue last PH-S2938 next PH-S2939.
      **band 226** (MCP tool 58, owner pick) ✅ — `gsv_telenetis_health`: telenetis keep-live peer as a first-class MCP tool. `src/boxes/keep_live.rs` `telenetis_wire()` (blocking, fail-open `ok:true`) + `telenetis_wire_async()` (tokio spawn_blocking twin) → `{ok, hint, telenetis}`; `src/mcp.rs` `gsv_telenetis_health` (tools_list / TOOL_NAMES / dispatch / contract list / gsv_drain prompt). 57→**58** tools; contracts ranks/tickets/telegram counts; unit `telenetis_wire_stays_ok_when_down`. clippy 0 · lib **309** · full `cargo test` green · version **0.226.0**.
      **band 223** (keep-live health aggregation, owner pick) ✅ — GSV now supervises the always-on kit (GSV :9999 + Telenetis :9800 + llama-rs + OmniRoute). `src/boxes/keep_live.rs`: `KeepLiveReport { gsv, telenetis, llama_rs, omniroute }` each `{ alive, url, version?, lag? }`, **aggregation only** (no respawn), `ok` stays true when a peer is down (like `disk_ok` band 181); env overrides `GSV_KEEP_LIVE_GSV_URL` / `GSV_KEEP_LIVE_TELENETIS_URL` / `OMNIROUTE_URL` / `LLAMA_HEARTBEAT_PATH`; llama_rs liveness = fresh heartbeat file (age ≤ 60s, path `S:/rust/llama-rs/target/live/llama_heartbeat.json`; llama-rs does **not** write it yet — band 225); routes `GET /api/keep-live` + `GET /api/health { keep_live }` (async `wire_async`, no blocking); MCP `gsv_keep_live` read-only → **57** tools; Galaxy `keep-live` studio card (`CARD_NAMES` **43**, 4-peer table peer/alive/url/version); `src/bin/gsv_http_stand_smoke.rs` CARDS 43; contracts `tests/gsv_keep_live_contracts.rs`. Fixed **recursive `cargo test` hang**: `terminal_cargo_test_allowed` ran a nested `cargo test` (deadlock on the build lock) → now `terminal_cargo_version_allowed` (`cargo --version`) + whitelist unit assert. Global rules: `AGENTS.md` **`## Formats + local rules`** section (allowed `.rs/.md/.mdc/.json/.js/.wasm`, Rust 95–100%/wasm 0–5%, product local rules stay in product trees). clippy 0 · **782** tests green · version **0.223.0**.
      **band 237** (hub edge-proxy, owner pick) ✅ — `boxes/edge.rs` single-entry onto poolAI `:8091` edge plane: token (`GSV_EDGE_TOKEN` / `settings.edge.token`), 20/s, allowlist, JSON redact; `GET /api/edge` + `GET`/`POST /api/edge/{*path}`; health `edge_proxy`; VDC card line. clippy 0 · stretch-96 **99.50%** · **0.237.0**. Follow-up: Telenetis service-account ticket.
       **band 239** (host close, agi) ✅ — `sli` usage detection wired (`used_count` no longer 0/unused 34) + `gsv_grid` mirror dedupes `discovered-*` workers by `node_id`; env keep-live lockstep probe + clippy-1.92 drift. **0.239.0**.
       **band 240** (rust-intel #A core, agi) ✅ — `src/boxes/rust_intel.rs` OSV querybatch over Cargo.lock → `data/gsv_rustsec.json` (atomic, fail-open); `cargo xtask intel` (+`--dry-run`/`--json`); rules-check SOFT `rustsec`; +6 unit tests. **0.240.0**.
       **band 241** (rust-intel #A.2a, agi) ✅ — CVSS v3.1 base-score (enrich `/v1/vulns/{id}`, ENRICH_CAP 40); `rustsec` → HARD (crit+high fails, `GSV_RUSTSEC_HARD=off`); MCP `gsv_rust_updates` (59→60 tools) + `GET /api/rust-intel`. **0.241.0**.
       **band 242** (rust-intel #A.2b, agi) ✅ — Galaxy card `rust-intel` (`CARD_NAMES` 44→45, `GET /api/ui/card/rust-intel`). **0.242.0**.
       **band 243** (rust-intel #B, agi) ✅ — framework freshness: crates.io `max_stable_version` for direct deps, `semver_kind`, rules-check SOFT `fresh` gate + card. **0.243.0**.
       **band 244** (rust-intel #C, agi) ✅ — gated cadence tick (`GSV_RUSTSEC_TICK=1`) + patch-proposals (`cargo update` hints); `cargo-deny` deferred (#C.3). **0.244.0**.
       **post-244** (Kit-Eco 1–9 + Telenetis sibling) ✅ — ecosystem wiring (global `opencode.jsonc`, per-plugin Cursor/Grok MCP, `wiring_status`, `mirrors --check` HARD gate, multi-window canon, MCP close discipline, keep-live required/optional + rusty peer, tickets/ranks canon); Telenetis extracted to sibling `S:/rust/telenetis` (watchdog `telenetis_crate_dir`, `:9800` take-over, `/health` **0.2.0**). crate stays **0.244.0**.
       **Наступний drain:** owner pick after a warnings-first scan (`cargo xtask rules-check` — hard/soft drift summary — before coding).

## Канон GSV

- Rust **95–100%** / wasm 0–5%, без Python/Java; bins — лише `src/bin/`. Ratio: `cargo run --bin gsv-loc-audit`.
- Ролі/сесія: [`GSV/docs/GSV_ROLES.md`](GSV_ROLES.md) · пам'ять: [`GSV/docs/MEMORY.md`](MEMORY.md).
- Архітектура: [`GSV/docs/gsv/`](gsv/README.md) · TechPreroadMap: [`GSV_TECH_ROADMAP.md`](gsv/GSV_TECH_ROADMAP.md).
- OmniRouter dry-run у тестах — `X-Omni-Dry-Run: 1` (жодного реального запиту).

## Не повторювати

Band 107 ✅ (poolAI Ratio96 docs canon) · band 106 ✅ (Ratio96 loc-audit) · band 105 ✅ (Ratio96 stand smoke) ·
band 104 ✅ (Ratio96 admin/ops) · band 103 ✅ · band 102 ✅ (GSV migration) · band 109 ✅ (GSV vision sync) ·
band 110 ✅ (GSV vision map UI) · band 111 ✅ (GSV sprint-map + doc-preview) · band 112 ✅ (GSV vision auto-sync + sprint-queue) ·
band 113 ✅ (GSV node search + interactive map) · band 114 ✅ (GSV sprint-board + progress UI) ·
band 115 ✅ (GSV migration completion — legacy vision supersession) · band 116 ✅ (GSV history charts — speed/rust analytics) ·
band 117 ✅ (GSV legacy vision deactivation) · band 118 ✅ (GSV sprint UI migration — theme + focus map) ·
band 119 ✅ (GSV Galaxy UI full parity — colors + box behaviors) · band 120 ✅ (GSV Ratio 96% stretch) ·
band 121 ✅ (GSV OmniRouter box parity) · band 125 ✅ (GSV Vision/UI polish — a11y/error/offline/stand contracts) ·
band 126 ✅ (GSV stand smoke + ops canon) ·
band 127 ✅ (GSV VDT kit — точка входу) ·
band 128 ✅ (kit ops + grouped Galaxy UI) ·
band 129 ✅ (canon port 9999 + dashboard card registry) ·
band 130 ✅ (chrome shell — real wires + Rust RSS ticker) ·
band 131 ✅ (Rust shell — live CSS + layout nav HTML) ·
band 132 ✅ (Rust header chrome HTML + node-search fragment) ·
band 133 ✅ (localhost security — bind + CSRF + terminal + data allowlist) ·
band 134 ✅ (HTTP response hardening — CSP / nosniff / no-store / POST 256 KiB) ·
band 135 ✅ (`gsv_mcp_openbot` — stdio `gsv-mcp` + `/mcp`) ·
band 136 ✅ (MCP Galaxy UI + remaining read tools) ·
band 137 ✅ (MCP vision completeness — 26 tools) ·
band 138 ✅ (MCP resources + prompts — 6 `gsv://` + 3 prompts) ·
band 139 ✅ (MCP logging + completions — setLevel + complete) ·
band 140 ✅ (MCP resource subscribe + logging notifications) ·
band 141 ✅ (MCP HTTP SSE / streamable notifications) ·
band 142 ✅ (MCP HTTP sessions / `Mcp-Session-Id`) ·
band 143 ✅ (Galaxy chrome + type/chart scale) ·
band 144 ✅ (always-on live copy + update apply) ·
band 145 ✅ (VDT products picker — list / select / open / scan) ·
band 146 ✅ (version bump + fingerprints — patch + JSONL + trailers) ·
band 147 ✅ (README polish leftovers — live.sh Quick start + density tokens) ·
band 148 ✅ (Service Worker shell cache — `/sw.js` + `/api/sw` + ops card) ·
band 149 ✅ (omniroute PRODUCTS.md + semver minor = band) ·
band 150 ✅ (live watchdog — health probe + respawn live copy) ·
band 151 ✅ (MCP catch-up — products/watchdog/sw/fingerprints tools) ·
band 152 ✅ (MCP products select + scan-without-id) ·
band 153 ✅ (rust-first cargo xtask) ·
band 154 ✅ (watchdog ops card + fingerprint model) ·
band 155 ✅ (session token usage — MCP + OmniRoute + sync) ·
band 156 ✅ (streaming usage + VDT git + owner tunnel) ·
band 157 ✅ (OmniRouter catalog + quota timers) ·
band 158 ✅ (live MCP stdio + sync check) ·
band 159 ✅ (Cursor HTTP MCP + session SSE hold) ·
band 160 ✅ (GSV sandbox MCP · no User leak into PoolAI) ·
band 161 ✅ (vision lockstep PH-S2249 + disk MiB + `--clean` keep-live) ·
band 162 ✅ (live crate/version lockstep · watchdog apply when debug newer) ·
band 163 ✅ (vision queue lockstep + bump auto-advance) ·
band 164 ✅ (Cursor 3.16.29 kit lockstep — rules / tools / MCP / sync) ·
band 165 ✅ (watchdog live copy + lockstep observability) ·
band 166 ✅ (settings + Godfather secret store) ·
band 167 ✅ (Telegram Godfather channel bind) ·
band 168 ✅ (ticket board + MCP claim) ·
band 170 ✅ (ticket scenarios + solo/squad MCP) ·
band 171 ✅ (ticket lease + stale reclaim) ·
band 172 ✅ (live crate lockstep) ·
band 173 ✅ (vision queue close-lockstep) ·
band 174 ✅ (solo Telegram tickets) ·
band 175 ✅ (MDS scenario band + solo walk + Telegram sync) ·
band 176 ✅ (visible MCP session walk) ·
band 177 ✅ (roadmap/plan hook-up) ·
band 178 ✅ (scenario benchmark) ·
band 179 ✅ (Godfather inbound poller) ·
band 180 ✅ (watchdog process lockstep) ·
band 181 ✅ (Galaxy glue + S0 disk on health) ·
band 182 ✅ (MCP-readable Godfather envelopes) ·
band 183 ✅ (squad next-action + MCP catalog lockstep) ·
band 184 ✅ (MCP session catalog lockstep) ·
band 185 ✅ (Cursor catalog restart lockstep) ·
band 186 ✅ (solo/squad/jail — federated join + Git worktrees + Telegram caps) ·
band 187 ✅ (live Godfather member_count — getChatMemberCount) ·
band 188 ✅ (README SMIL presentations + docs tidy) ·
band 189 ✅ (Settings Galaxy polish — labeled form / override / scrollbars) ·
band 190 ✅ (Galaxy About + type/fullscreen chrome) ·
band 191 ✅ (channel roles + GitHub origin lockstep) ·
band 192 ✅ (ranks + no CMD flash) ·
band 193 ✅ (federated kind:presence) ·
band 194 ✅ (federated kind:claim) ·
band 195 ✅ (federated kind:done) ·
band 196 ✅ (federated kind:reclaim) ·
band 201 ✅ (logic-audit fixes V — products parse_cargo_name + usage SSE tail flush) ·
band 202 ✅ (logic-audit fixes VI — ui esc attribute-quote hardening + vision git_head test contract) ·
band 203 ✅ (logic-audit VII tests sweep — vacuous-assertion hunt over all tests/*.rs, verdict clean, docs-only close) ·
band 204 ✅ (logic-audit VIII — src sweep complete; SseUsageTap byte-boundary chunk-drop fix) ·
band 205 ✅ (logic-audit IX — cosmetic-notes close: quota lanes union · config atomic apply · github prerelease semver · preview backslash-run scanner · watchdog TR quoting; +7 regressions) ·
band 206 ✅ (logic-audit X — non-Rust surfaces sweep: ui/index.html glue + benches/gsv_dev.rs; offline-badge truth · hook guard · bench honesty; +2 contracts) ·
band 207 ✅ (logic-audit XI — MCP protocol surface: re-initialize session reuse · batch initialize marks issued id · notifications-only POST → 202 · tracker single-snapshot · completion honest paging; +4 contracts) ·
band 221 ✅ (telenetis prod ops/deploy — Dockerfile/compose/.env.example/systemd/boot-verify/ops.md; clippy 0 · 167 tests · 0.221.0; closes PH-S2745/2746) ·
band 222 ✅ (telenetis↔GSV bus wire-contract fix — reads GSV `messages` key, `warn!` reject, 5s post timeout, 5 contract tests · webhook secret-token 403 auth `ct_eq` · server-clock initData freshness · outbound timeouts; clippy 0 · 177 tests · 0.222.0) ·
band 223 ✅ (keep-live health aggregation — `boxes/keep_live.rs` 4 peers GSV/Telenetis/llama-rs/OmniRoute aggregation-only fail-open `ok:true`; `/api/keep-live` + `/api/health {keep_live}` wire_async; MCP `gsv_keep_live` → 57 tools; Galaxy `keep-live` card `CARD_NAMES` 43; env overrides; fixed recursive `cargo test` hang (`terminal_cargo_version_allowed`); AGENTS.md `Formats + local rules` section; clippy 0 · 782 tests · 0.223.0) ·
band 226 ✅ (MCP tool 58 — `gsv_telenetis_health` keep-live peer; `keep_live.rs` `telenetis_wire`/`_async` fail-open; `mcp.rs` tool+dispatch+prompt; 57→58; clippy 0 · lib 309 · full tests green · 0.226.0) ·
band 225 ✅ (llama-rs keep-live + OmniRouter local provider — llama-rs writes `target/live/llama_heartbeat.json` (`GSV_LIVE=1`/`LLAMA_RS_HEARTBEAT=1`, 15s tick, PH-S2868); catalog `bunke-rock`/`lama-2.8` kind `local` gated on model file exists (`host_ready`, closes `t-1788009924340776700`, PH-S2869); route task=rust picks it when prefer_free; `products::scan` heartbeat enrichment (PH-S2870); keep-live llama file probe + bunke-rock in contracts (PH-S2871); clippy 0 · full tests green · 0.223.0, commits `6099d2e`+`608dfc9`) ·
band 237 ✅ (hub edge-proxy — `/api/edge` token+rate+allowlist+redact; never expose `:8091`; 0.237.0) ·
наступний drain = **owner pick** ·
не комітити `data/gsv_settings.json` / bot token ·
не комітити kit-only в PoolAI як «замість» GSV drain ·
staging `GSV/data/*` / `certs/*.pem` /
`.env` · mid-push · `cargo test` while `target/debug/gsv-server.exe` is the listener · обхід ratio-смуги Rust-кодом замість compact UI ·
перенесення legacy `vision.js`/`vision.css` у `GSV/ui/` (знищило б ratio canon).

## Qwen4-35B-A3B (QWEN4 band, 2026-12-04)

`docs/superpowers/plans/2026-12-04-qwen4-35b-a3b-rusty-engine-llama-rs-versus-q4k.md`; `QWEN4-*`; `QWEN4-RESEARCH-01` done; `QWEN4-OWNER-14` owner-gated not claimed. Replace MiniCPM-V-4.7-35B-A3B 35B target with Qwen4-35B-A3B Apache-2.0 qwen4_moe/Qwen4MoeForConditionalGeneration/qwen4exp; keep MiniCPM-V-4.7-1B qwen35. No local Qwen4 GGUF; no invented numbers; numerics-only; no G13/PH-1206/PH-406/PH-1202/PH-A5/G19; PH-S3139; sync rev=516; 62==62; no git add -A; no push.
