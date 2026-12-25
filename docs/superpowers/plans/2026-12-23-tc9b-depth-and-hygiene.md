# TC-9b depth + ecosystem hygiene (2026-12-23)

**Context:** після 12 admin-сторінок, портованих на Topcoat (`/admin` · audit · tenants ·
ai-ml · telegram-seats · seed-inventory · security-advisories · grid-verification ·
grid-replication-pricing · payout-batch · network-profiles · vm), сесія власника зафіксувала
сім тривог. Цей план закриває кожну окремою маленькою бандою з тим самим протоколом:
одна банда = гейт + один коміт + тікет + push.

**Goal:** до TC-9d Topcoat-сторінки мають бути не гірші за легасі функціонально, CI-сигнал
має бути чесним, а сесійні обмеження - формалізовані.

## Bands

### D1 [auto] - таблиці замість JSON у read-only сторінках
- **Проблема 1 плану:** порти мінімальні (JSON `<pre>`), TC-9d видалить легасі й зручність
  просне.
- **Що:** у `src/ui/topcoat_ui.rs` розширити `wires_script`: якщо wire - масив об'єктів,
  рендерити `<table>` (колонки = ключі першого об'єкта, клітинки через `textContent`);
  якщо об'єкт - таблиця key/value; інакше - `<pre>` як зараз. Жодних stylesheet-залежностей.
- **Гейт:** `cargo check -p poolai --lib -j1` (topcoat-ui і topcoat-ui+enterprise) ·
  clippy `--all-targets -D warnings` · `ui::topcoat_ui` сюїта (існуючі тести лишаються
  зеленими; додати один тест, що скрипт містить table-рендерер).
- **Done:** усі snapshot-сторінки (telegram-seats окремо, якщо не перейде на helper)
  рендерять таблиці; тікет закрито.

### D2 [auto] - дії в рядках на еталонній сторінці
- **Проблема 1 (продовження):** row-level дії (Edit/Delete/Usage/Quota) зараз лише через
  окремі форми по id.
- **Що:** вибрати одну сторінку-еталон (`/admin/instances` - list + create/delete) і зробити
  повний патерн: таблиця з кнопками в рядках, кнопки викликають наявні guarded процедури
  (або нові з точним баром axum). Це референс для решти сторінок.
- **Гейт:** як D1 + тест 401/403/ok для кожної нової процедури (якщо додаються).
- **Done:** еталон у HANDOFF описано як патерн для серії.

### D3 [auto] - known-red baseline для Playwright (UX-3)
- **Проблема 2:** червоний E2E без базового прогону. Запарковано до TC-9d, але «червоне
  без списку» маскує нові регресії.
- **Що:** витягнути список падаючих тестів останнього прогону (CI run `51230692472` або
  найсвіжіший), записати в `docs/gsv/reports/POOLAI_PLAYWRIGHT_KNOWN_RED_2026-12-23.md`
  і в нотатку тікета UX-3 `t-1796152122968391600` (error-нотатка не пройде - тікет уже
  blocked; тоді лише docs). Нові фейли поза списком = справжні регресії.
- **Гейт:** docs-only; жодного коду.
- **Done:** файл зі списком + датою прогону; якщо логів не дістати (403), чесно записати це.

### D4 [auto] - локальний гейт ближче до test-ci
- **Проблема 3:** локальний «зелений» ≠ CI-вердикт.
- **Що:** у рецепті банди (NEXT + AGENTS poolAI) зафіксувати: для enterprise-gated сторінок
  тести запускати з `--features topcoat-ui,enterprise,test-utils` (підмножина test-ci),
  після push записати run id у нотатку тікета, наступна сесія на S0 перевіряє останній
  вердикт по poolAI.
- **Гейт:** docs-only.
- **Done:** рецепт оновлено в `docs/NEXT_SESSION_PROMPT.md`; перший наступний drain по ньому.

### D5 [auto] - канон шляхів для TC-9d
- **Проблема 4:** `/admin/*` (Topcoat) і `/ui/admin/*` (легасі) живуть паралельно.
- **Що:** записати рішення в Topcoat-план §TC-9d: канон = `/admin/*`; перед видаленням
  легасі додати 301 з `/ui/admin/*` на відповідні `/admin/*`, E2E і закладки перевести,
  потім видалити. Docs-only зараз, виконується в TC-9d.
- **Гейт:** docs-only.
- **Done:** рядок у `docs/superpowers/plans/2026-12-15-topcoat-default-ui-switch.md` §TC-9d.

### D6 [auto] - інвентар `security` перед портом
- **Проблема 5:** security - 1165 рядків, найбільший залишок.
- **Що:** прочитати `src/ui/admin/security.rs` один раз і скласти таблицю: вкладки/секції,
  кожен API виклик (method + шлях + auth бар хендлера), які з них read / write. Розбити на
  банду D6a (shell + read wires) і D6b… (кожна write-дія окремо). Код у цій банді не рухати.
- **Гейт:** docs-only.
- **Done:** інвентар у цьому плані (дописаний нижче) + тікети на кожну підбанду.

### D7 [owner] - один рядок у `.gitignore` poolAI
- **Проблема 6:** вічно dirty дерево.
- **Питання власнику:** рядок навмисний (закомітити) чи прибрати? Одне слово - і дерево
  знову чисте.

### D8 [auto] - формалізувати контекстний протокол
- **Проблема 7:** глибокі сесії впираються в контекст.
- **Що:** правило вже працює (одна банда = коміт + push), записати його явно в NEXT:
  «зупиняйся на межі банди; незавершена банда не залишається в дереві».
- **Гейт:** docs-only.
- **Done:** рядок у NEXT.

## Порядок

D1 → D2 → D3 → D4/D5/D8 (docs, можна однією docs-бандою) → D6 → решта admin-серії
(security, monitoring, jobs, grid-pricing, updates-compat, libs, raid, instances, topology,
users, config) → home/login → TC-9d. D7 - коли власник скаже.

## Decisions this plan fixes
- **Depth target:** read-only сторінки рендерять таблиці (D1), write-сторінки зберігають форми
  + row-actions за патерном D2.
- **Red-class policy:** запарковано до TC-9d, але known-red baseline фіксується (D3).
- **Gate policy:** локальний гейт = check (default + enterprise) + clippy all-targets +
  lib-тести з `topcoat-ui,enterprise,test-utils`; вердикт CI - наступна сесія (D4).
- **Path canon:** `/admin/*` канон, `/ui/admin/*` - 301 до видалення в TC-9d (D5).

## D6 inventory — `security` page (2026-12-23, docs-only)

Джерело: `poolAI/src/ui/admin/security.rs` (1165 рядків) + `src/network/enterprise_api/{mod,security}.rs` +
`src/network/api/admin.rs`. Легасі-роут `/ui/admin/security`; API під `/api/enterprise/*` існує лише
з фічею `enterprise` → Topcoat-сторінка `/admin/security` реєструється під `#[cfg(feature = "enterprise")]`.
Усі read-хендлери без auth-middleware; усі write-хендлери мають `auth_middleware` (401 без JWT) і
`check_permission(&claims, "admin:all")` у хендлері (403 без ролі) → бар процедур = **auth + `admin:all`**.
Легасі UI додатково перевіряє `getUser().role === 'Admin'` лише на клієнті (не бар сервера).

### Вкладки/секції

| Секція | Що рендерить |
|---|---|
| Shell / header | 2 badges: `#sso-store-badge` (`GET /api/enterprise/security/sso/store`), `#policy-store-badge` (`GET /api/enterprise/policy/store`) — mode/configured/durable_path |
| Tab `oauth2` (default) | таблиця Name / Client ID / Authorization URL / Status / Actions (Refresh, Register Provider, Edit, Delete) |
| Tab `saml` | таблиця Name / Entity ID / SSO URL / Status / Actions (Refresh, Register Provider, Edit, Delete) |
| Tab `policies` | таблиця Name / Description / MFA Required / Session Timeout / Max Failed Attempts / Actions (Refresh, Create Policy, Edit, Delete) |
| Tab `rotation` | `poolaiRenderSecretRotationPanel(rows)` з `GET /api/v1/admin/secrets/rotation`; кнопка rotate на рядок (`kind`) |

### API-виклики

| Секція | Дія | Method + шлях | Хендлер | Auth бар | Тип |
|---|---|---|---|---|---|
| Header | SSO store wire | `GET /api/enterprise/security/sso/store` | `sso_store_wire_handler` | без auth | read |
| Header | Policy store wire | `GET /api/enterprise/policy/store` | `policy_store_wire_handler` | без auth | read |
| OAuth2 | список | `GET /api/enterprise/security/oauth2/providers` | `security_oauth2_providers_handler` | без auth | read |
| OAuth2 | один (заповнення edit-форми) | `GET /api/enterprise/security/oauth2/providers/{name}` | `security_oauth2_provider_get_handler` | без auth | read |
| OAuth2 | створити | `POST /api/enterprise/security/oauth2/providers` | `security_oauth2_provider_register_handler` | auth + `admin:all` | write |
| OAuth2 | оновити | `PUT /api/enterprise/security/oauth2/providers/{name}` | `security_oauth2_provider_update_handler` | auth + `admin:all` | write |
| OAuth2 | видалити | `DELETE /api/enterprise/security/oauth2/providers/{name}` | `security_oauth2_provider_delete_handler` | auth + `admin:all` | write |
| SAML | список | `GET /api/enterprise/security/saml/providers` | `security_saml_providers_handler` | без auth | read |
| SAML | один (edit-форма) | `GET /api/enterprise/security/saml/providers/{name}` | `security_saml_provider_get_handler` | без auth | read |
| SAML | створити | `POST /api/enterprise/security/saml/providers` | `security_saml_provider_register_handler` | auth + `admin:all` | write |
| SAML | оновити | `PUT /api/enterprise/security/saml/providers/{name}` | `security_saml_provider_update_handler` | auth + `admin:all` | write |
| SAML | видалити | `DELETE /api/enterprise/security/saml/providers/{name}` | `security_saml_provider_delete_handler` | auth + `admin:all` | write |
| Policies | список | `GET /api/enterprise/security/policies` | `security_policies_handler` | без auth | read |
| Policies | один (edit-форма) | `GET /api/enterprise/security/policies/{name}` | `security_policy_get_handler` | без auth | read |
| Policies | створити | `POST /api/enterprise/security/policies` | `security_policy_create_handler` | auth + `admin:all` | write |
| Policies | оновити | `PUT /api/enterprise/security/policies/{name}` | `security_policy_update_handler` | auth + `admin:all` | write |
| Policies | видалити | `DELETE /api/enterprise/security/policies/{name}` | `security_policy_delete_handler` | auth + `admin:all` | write |
| Rotation | статус | `GET /api/v1/admin/secrets/rotation` | `admin_secrets_rotation_status_handler` | без auth | read |
| Rotation | ротація | `POST /api/v1/admin/secrets/rotate` (`{kind}`) | `admin_secrets_rotate_handler` | auth + `admin:all` | write |

Тіла: OAuth2 create `{name, config:{client_id, client_secret, authorization_url, token_url, redirect_uri, scopes}, enabled}`,
update `{config, enabled}`; SAML create `{name, config:{entity_id, sso_url, slo_url?, certificate, attribute_mapping}, enabled}`,
update `{config, enabled}`; policy create `{name, policy:{name, description, allowed_ip_ranges, require_mfa, session_timeout, max_failed_attempts}}`,
update — легасі UI шле `{policy:{...}}`, а хендлер приймає `Json<SecurityPolicy>` (плоский об'єкт) → під час D6d
звірити контракт (не вигадувати новий бар/ендпоінт); rotate `{kind}` → відповідь `{success,...}`.

Додаткові факти для порту:
- `POST /api/enterprise/security/policies/validate` (без auth) існує для smoke, легасі security-сторінка його не кличе.
- `GET .../providers/{name}` повертає повний `config` включно з `client_secret` (легасі edit-форма кладе його в password-поле); у Topcoat-формі не виводити секрет у текст/стан, лише в password-полі, як легасі.
- Іменування процедур Topcoat: `/api/topcoat/security/oauth2/create|update|delete`, `.../saml/create|update|delete`, `.../policies/create|update|delete`, `/api/topcoat/secrets/rotate` (кожна з `require_mutation` + `admin:all`).

### Підбанди (тікети створено на борді)

| Банда | Зміст | Оцінка | Стан |
|---|---|---|---|
| **D6a** | shell `/admin/security` (enterprise): header badges + 4 вкладки, read wires: sso/policy store, oauth2 list/get, saml list/get, policies list/get, secret rotation status | 1 банда | ✅ poolAI `64c8c3c11` · тікет `t-1798104476559558900` |
| **D6b** | OAuth2 write: create / update / delete (3 guarded процедури, бар auth + `admin:all`) | 1 банда | ✅ poolAI `8884d1fe3` · тікет `t-1798104476726607600` |
| **D6c** | SAML write: create / update / delete | 1 банда | ✅ poolAI `a3bc04cc9` · тікет `t-1798104476913216500` |
| **D6d** | Security policies write: create / update / delete (+ звірити PUT-тіло з хендлером) | 1 банда | ✅ poolAI `5eea7b13b` · тікет `t-1798104477084327300` (контракт: create `{name, policy}` як `SecurityPolicyCreateRequest`, update плоский `SecurityPolicy` + name-vs-path check, delete за ім'ям) |
| **D6e** | Secret rotation: `POST /api/topcoat/secrets/rotate` (+ refresh статусу) | 1 банда | ✅ poolAI `c3127f7ac` · тікет `t-1798104477258562200` (той самий `admin:all` бар, `SecretKind::parse` + `run_rotation`, звіт JSON; сторінка декодує Topcoat JSON-string return) |
