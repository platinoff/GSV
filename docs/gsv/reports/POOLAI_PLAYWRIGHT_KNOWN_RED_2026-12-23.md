# poolAI Playwright admin E2E — known-red baseline (2026-12-23)

**Статус:** known-red клас **запарковано до TC-9d** (рішення власника 2026-12-23, план
[`2026-12-23-tc9b-depth-and-hygiene.md`](../superpowers/plans/2026-12-23-tc9b-depth-and-hygiene.md) банда D3).
**Тікет:** UX-3 `t-1796152122968391600` (лишається blocked/parked; нотатку не додано — docs-only банда).

## Джерело (останній завершений прогін з доступними логами)

| Поле | Значення |
|---|---|
| Repo | `platinoff/poolAI` |
| CI run | **`51377131835`** (workflow `CI`) — <https://github.com/platinoff/poolAI/actions/runs/51377131835> |
| Commit | `7998cbcb13608d76d8c22c80b01a992c5f5438ac` (`feat(ui): port the admin VM page to Topcoat (TC-9b)`) |
| Час запуску | `2026-12-23T16:06:19Z` |
| Job | `Playwright admin E2E / Playwright admin suite` |
| Підсумок job-а (verbatim з логу) | `46 failed`, `1 skipped`, `34 passed (19.5m)` |
| Логи | доступні: `cargo run --quiet --bin gsv-gh -- run view 51377131835 --repo platinoff/poolAI --log-failed` (не 403) |

**Попереднє спостереження (HANDOFF 2026-12-22):** run `51230692472` на `48f63ab0b` —
`28 passed / 7 flaky`, падіння — ті самі a11y-порушення і завантаження контейнерів на
легасі admin-сторінках. У цьому звіті він не перерозбирався; базою вважається свіжіший
`51377131835`.

**Стан на момент складання звіту (2026-12-24):** run `51553645964` (D2 `13aa620e5`)
ще `in_progress`. Наступна сесія має замінити цю базу найсвіжішим завершеним прогоном,
якщо він дасть новий список (той самий ланцюжок команд).

## Головний факт

Усі падаючі тести біжать на **легасі-сторінках `/ui/admin/*`**, які TC-9d замінює/прибирає
(occurrences у спеках: `admin.spec.ts` 27, `a11y.spec.ts` 23, `visual.spec.ts` 16; жодного
`/admin/*` Topcoat-роуту). Тому клас запарковано до TC-9d, а не лікується зараз; нові
Topcoat-сторінки поки що покриті unit-контрактами `ui::topcoat_ui`.

## Класи падінь (49 унікальних назв тестів з логу)

| Клас | К-сть | Що видно в лозі |
|---|---:|---|
| wait timeout | 26 | `locator.waitFor: Timeout 20000ms exceeded` / `Timed out … expect(locator).toBeVisible()`; напр. `#tenants-list` resolved to hidden `<div id="tenants-list"></div>` |
| strict-mode violation | 9 | readiness-локатор з кількох селекторів (`.admin-table, .admin-fetch-error, .admin-card, …`) матчить >1 елемент: dashboard, updates-compat, raid, seed-inventory |
| CSP `unsafe-eval` | 6 | `page.waitForFunction: EvalError: Refused to evaluate a string as JavaScript because 'unsafe-eval' is not an allowed source of script in … "script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'"` у `waitForAdminAxeReady` (`e2e/tests/helpers.ts:95`): security, network-profiles, instances, libs, users, grid-pricing |
| axe `toEqual([])` mismatch | 3 | знайдено critical/serious порушення: `/ui/admin/monitoring`, `/ui/admin/updates-compat`, `/ui/admin/monitoring` high-contrast |
| jobs badge `toBe(...)` | 3 | lease columns / expired lease / migrating status badge на `/ui/admin/jobs` |
| visual `toHaveScreenshot` | 2 | snapshot dashboard, snapshot topology |

Розбір причин (не виправлялося — код не рухався): легасі admin-сторінки та їхні
E2E-очікування розсинхронізовані з поточним легасі DOM/CSP (hidden-контейнери, кілька
матчів у readiness-локаторах, CSP без `'unsafe-eval'` на частині сторінок); після TC-9d
E2E переписується під Topcoat, тому ці фікси не робимо.

## Повний список (унікальні назви з `--log-failed`)

Нормалізація: прибрано `retry #N` і прогрес-таймер; назви verbatim.

### `admin.spec.ts` — 17

1. `admin.spec.ts:13:7 › PoolAI admin E2E (S27–S34, PH-S23) › tenants page loads list container`
2. `admin.spec.ts:31:7 › PoolAI admin E2E (S27–S34, PH-S23) › security page loads secret rotation tab (PH-S27)`
3. `admin.spec.ts:42:7 › PoolAI admin E2E (S27–S34, PH-S23) › security page loads OAuth2 tab panel`
4. `admin.spec.ts:103:7 › PoolAI admin E2E (S27–S34, PH-S23) › topology page loads stats, graph, and nodes table`
5. `admin.spec.ts:123:7 › PoolAI admin E2E (S27–S34, PH-S23) › jobs page loads list and store badge (PH-S53)`
6. `admin.spec.ts:133:7 › PoolAI admin E2E (S27–S34, PH-S23) › jobs page shows lease columns when present (PH-S96, PH-S152 wasm)`
7. `admin.spec.ts:185:7 › PoolAI admin E2E (S27–S34, PH-S23) › jobs page shows expired lease badge (PH-S105, PH-S152 wasm)`
8. `admin.spec.ts:205:7 › PoolAI admin E2E (S27–S34, PH-S23) › jobs page shows migrating status badge (PH-S141)`
9. `admin.spec.ts:237:7 › PoolAI admin E2E (S27–S34, PH-S23) › updates compatibility page shows protocol and doc blocks (PH-S93, PH-S197 wasm)`
10. `admin.spec.ts:271:7 › PoolAI admin E2E (S27–S34, PH-S23) › grid pricing page fetches snapshot query (PH-S82, PH-S151/PH-S152 wasm)`
11. `admin.spec.ts:312:7 › PoolAI admin E2E (S27–S34, PH-S23) › payout batch panel loads (PH-S564)`
12. `admin.spec.ts:326:7 › PoolAI admin E2E (S27–S34, PH-S23) › network profiles upsert PUT round-trip (PH-S596)`
13. `admin.spec.ts:348:7 › PoolAI admin E2E (S27–S34, PH-S23) › seed inventory panel loads (PH-S584)`
14. `admin.spec.ts:362:7 › PoolAI admin E2E (S27–S34, PH-S23) › vm page creates instance via modal (PH-S03, PH-S45)`
15. `admin.spec.ts:430:7 › PoolAI admin E2E (S27–S34, PH-S23) › admin dashboard loads overview panels (PH-S23)`
16. `admin.spec.ts:479:7 › PoolAI admin E2E (S27–S34, PH-S23) › instances page loads list and create action (PH-S23)`
17. `admin.spec.ts:490:7 › PoolAI admin E2E (S27–S34, PH-S23) › topology refresh keeps graph visible (PH-S22/PH-S23)`

### `a11y.spec.ts` — 16

1. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/audit — no critical/serious violations`
2. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/instances — no critical/serious violations`
3. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/jobs — no critical/serious violations`
4. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/libs — no critical/serious violations`
5. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/monitoring — no critical/serious violations`
6. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/network-profiles — no critical/serious violations`
7. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/payout-batch — no critical/serious violations`
8. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/security — no critical/serious violations`
9. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/tenants — no critical/serious violations`
10. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/updates-compat — no critical/serious violations`
11. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/vm — no critical/serious violations`
12. `a11y.spec.ts:77:9 › axe accessibility (S33, FM-031) › admin /ui/admin/workers — no critical/serious violations`
13. `a11y.spec.ts:93:9 › axe high-contrast color-contrast (PH-S14) › /ui/admin/jobs high-contrast — no critical/serious contrast violations`
14. `a11y.spec.ts:93:9 › axe high-contrast color-contrast (PH-S14) › /ui/admin/monitoring high-contrast — no critical/serious contrast violations`
15. `a11y.spec.ts:93:9 › axe high-contrast color-contrast (PH-S14) › /ui/admin/tenants high-contrast — no critical/serious contrast violations`
16. `a11y.spec.ts:93:9 › axe high-contrast color-contrast (PH-S14) › /ui/admin/users high-contrast — no critical/serious contrast violations`

### `visual.spec.ts` — 16

1. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot audit`
2. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot dashboard`
3. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot jobs`
4. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot libs`
5. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot raid`
6. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot security`
7. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot seed-inventory`
8. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot tenants`
9. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot topology`
10. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot updates-compat`
11. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot vm`
12. `visual.spec.ts:118:9 › PoolAI admin visual regression (PH-S11) › snapshot workers`
13. `visual.spec.ts:205:11 › PoolAI theme/i18n visual matrix (PH-S12) › admin dashboard dark en`
14. `visual.spec.ts:205:11 › PoolAI theme/i18n visual matrix (PH-S12) › admin dashboard dark uk`
15. `visual.spec.ts:205:11 › PoolAI theme/i18n visual matrix (PH-S12) › admin dashboard light en`
16. `visual.spec.ts:205:11 › PoolAI theme/i18n visual matrix (PH-S12) › admin dashboard light uk`

**Примітка про числа:** job-підсумок Playwright каже `46 failed`, тоді як нормалізованих
унікальних назв з логу — 49 (у логі є retry-блоки й обрізані заголовки; обидва числа
наведено як є). Для регресій дивитися на множину назв, а не на лічильник.

## Політика

- Будь-який **новий** фейл поза списком вище = справжня регресія (не ховати за baseline).
- Після TC-9d (видалення легасі `/ui/admin/*`, 301 на `/admin/*`, перепис E2E під Topcoat)
  цей baseline **виводиться з обігу** — не переносити його на Topcoat-сторінки.
- Поки триває серія TC-9b, Topcoat-сторінки перевіряються гейтом
  `cargo test -p poolai --lib ui::topcoat_ui --features topcoat-ui,enterprise,test-utils`
  (див. D4 у NEXT).
