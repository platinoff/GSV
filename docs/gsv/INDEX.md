# docs/gsv — навігаційний індекс (порядок, 2026-11-19)

**Мета:** один файл, звідки видно що де лежить. Не переносимо історичні файли (там посилань багато), а даємо карту.

## Живі документи (читати першими)

| Файл | Що це |
|---|---|
| [`../HANDOFF_NEW_SESSION.md`](../HANDOFF_NEW_SESSION.md) | Сесійний HANDOFF — актуальний стан усієї екосистеми |
| [`../NEXT_SESSION_PROMPT.md`](../NEXT_SESSION_PROMPT.md) | Промпт для нової сесії |
| [`ECOSYSTEM_100_PLAN_2026-12-13.md`](ECOSYSTEM_100_PLAN_2026-12-13.md) | Навігація екосистеми → 100 %: master-таблиця станів, owner-gated рядки, черговість фаз |
| [`SESSION_PRESET.md`](SESSION_PRESET.md) | Стислий операторський пресет: стан, команди, endpoints, відновлення хаба |
| [`MESH_ROADMAP_TASKS_2026-11-19.md`](MESH_ROADMAP_TASKS_2026-11-19.md) | Список можливих завдань у планах (scope: хаб + bifrost #38; A–H, owner-гейти) |
| [`MESH_FAILOVER_2026-11-20.md`](MESH_FAILOVER_2026-11-20.md) | Failover / dead-days & rejoin: proof_gate, HTTP, UI, rejoin checklist (#39) |
| [`MESH_PWA_KEEPALIVE_2026-11-20.md`](MESH_PWA_KEEPALIVE_2026-11-20.md) | PWA keep-alive для #39: Android налаштування (Unrestricted/Screen-on), soak-check, client-fix (2-й фланг) |
| [`MESH_CAPACITY_2026-11-19.md`](MESH_CAPACITY_2026-11-19.md) | Виміри каналів + бенчмарк меша + тюнінг-рекомендації |
| [`../superpowers/plans/2026-11-19-mesh-polish-automation.md`](../superpowers/plans/2026-11-19-mesh-polish-automation.md) | План полірування + автоматизації (Pi dead; хаб + bifrost; phases 1–4) |
| [`MESH_PI_BOOT_INCIDENT_2026-11-19.md`](MESH_PI_BOOT_INCIDENT_2026-11-19.md) | Пі boot failure — root-cause (4L7S після cmdline edit) + recovery-правила |
| [`MESH_STRESS_2026-11-19.md`](MESH_STRESS_2026-11-19.md) | Стрес-тест: 248/248 OK, failed=0, hub стабільний під burst |
| [`WGPU_CLUSTER_WEAK_NODES_2026-12-18.md`](WGPU_CLUSTER_WEAK_NODES_2026-12-18.md) | WGPU-кластер слабких вузлів: інвентар доступних дерев, backpressure/dead-letter банда, дизайн-brief і план після mesh-node/gsv-wgpu |
| [`ECOSYSTEM_CI_REGISTRY_2026-11-18.md`](ECOSYSTEM_CI_REGISTRY_2026-11-18.md) | CI-реєстр по всіх репо (poolAI детально, решта — станом) |
| [`ECOSYSTEM_2026_11_18_PLAN.md`](ECOSYSTEM_2026_11_18_PLAN.md) | P0/P1 план екосистеми |
| [`PRODUCTS.md`](PRODUCTS.md) | Реєстр продуктів/плагінів (drain-кандидатів) |
| [`GSV_AGI_PATH.md`](GSV_AGI_PATH.md) | AGI-path: GSV як хаб, плагіни як супутники |
| [`GSV_MCP_OPENBOT.md`](GSV_MCP_OPENBOT.md) | MCP-поверх (tools/resources/prompts) |
| [`GSV_TECH_ROADMAP.md`](GSV_TECH_ROADMAP.md) | Band-roadmap GSV |
| [`GSV_OPENCODE_FREE_AGENTS.md`](GSV_OPENCODE_FREE_AGENTS.md) | Free-token агенти (live каталог 2026-12-13: SubQ Savant 1.4 / Flint v1.1 / DeepSeek V4.1 Flash) + правила |

## Порядок усередині `docs/`

| Шлях | Призначення |
|---|---|
| `docs/gsv/` | GSV-kit документи, реєстри, плани, висновки (живі) |
| `docs/gsv/wsp-battery/` | WSP battery v1 + аудит/контролі/канаря (закрито) |
| `docs/gsv/reports/` | Звіти mesh (`cargo xtask report`): `MESH_REPORT_2026-11-19.md` |
| `docs/superpowers/plans/` | Плани-всякі (adoreble-wifi, poolAI WSP, …) |
| `docs/archive/2026-11/` | Архів плоских доків (архів-смуга 2026-11) · [HANDOFF_ARCHIVE_2026-11-19.md](../archive/2026-11/HANDOFF_ARCHIVE_2026-11-19.md) — історія bands/боків |
| `docs/vision/` | Vision JSON-снепшоти (lockstep з `cargo xtask sync`) |

## Свіжі акценти (тиждень)

- **adoreble_wifi** — ADO-0…ADO-3 live (хотспот GSV-Peers-6442, QR-ofбординг, /sys WAN/LAN).
- **poolAI CI** — ubuntu cloud-sdk non-blocking (винесено на windows); pa11y a11y WCAG 2.2 AA фікси; Documentation 1416/1417 green.
- **GSV /sys** — disk scale/speed read probe, WAN Wi-Fi row, LAN rows, peer mini-bars, telemetry 5 s, mesh fresh-row bugfix.
- **mesh** — усі піри alive/ready; #37 зробив перші задачі; маршрутизація EWMA працює.

## Правила порядку

1. Нова жива сесія → оновити `HANDOFF_NEW_SESSION.md` + цей індекс, якщо документи додано/перейменовано.
2. Архівні/одноразові висновки → `docs/archive/<YYYY-MM>/` за дати, не видаляти.
3. Плани-всякі зберігаються у `docs/superpowers/plans/` з датою в назві.
