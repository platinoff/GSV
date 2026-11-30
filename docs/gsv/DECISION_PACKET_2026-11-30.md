# Owner decision packet — 2026-11-30 (залишкові open-рядки)

**Призначення:** критичний шлях після ECO-11 (20/20) і ECO-9.4/9.7 (обидва done).
Жодне рішення тут не прийнято; жоден гейт не відкрито. Достатньо рядка:
`PH-1202 = A (шлях …); G19 = B; 8.4 = A; 7.7 = B; remotes = A; telenetis = B; KDF = B; P6.2 = go; ECO-4 = go`.

| Пункт / ticket | Стан | Рішення A / B | Рекомендація |
|---|---|---|---|
| **PH-1202** vision tower | `t-1792860678736698200` open; structural ViT/prefill уже в `81262f8`→`93c4924` | **A** owner дає шлях до golden-фіксйтів `llama.cpp-omni mtmd` → TDD-реалізація; **B** закрити як задокументований gap | B, доки немає фіксйтів — не вигадувати oracle |
| **G19** patch candidate | `t-1795349626351586200` blocked, безпечного кандидата за G17 немає | **A** обрати кандидата + доступ до canary → staged pack-mint/serve; **B** залишити blocked / deferred | B (ability-gap, не obstacle-gap) |
| **ECO-8.4 `:8091`** | `t-1794211240000000000` open, coordinator down | **A** owner дозволяє рестарт через poolAI tooling + ре-верифікація keep-live; **B** policy-down | B — без tunnel/off-box |
| **ECO-7.7 rebook** | `t-1793990508000000000` open, `workspace/books` gitignored | **A** un-ignore per-book `.sh`; **B** лишати ignored (книги — контент) | B; RB-* на GSV не брати |
| **Remotes** `gsv-wgpu` / `mesh-node` | `6400b01` / `d11c330` локальні коміти, `git remote -v` порожній | **A** owner створює `github.com/platinoff/GSV-WGPU` і `…/mesh-node`, потім push; **B** local-only | A (інакше код не зберегти поза боксом) |
| **Telenetis keep-live** | `alive:false`, `required:true`, `:9800` down | **A** owner рестартує `:9800`; **B** fail-open | B (хаб живий, relay не критичний для аудиту) |
| **poolAI KDF / hard rotation** | ECO-11.6 закрито з `sha256$` + env override; блокування логіну не вмикалось | **A** argon2/bcrypt у `_core/user_manager.rs` + міграція CI-креденшелів; **B** лишати SHA-256 + banner | B — A ламає pa11y/e2e/stand-smoke без окремого drained-band |
| **P6.2 poolAI tests rewrite** | `t-1794882494678007700` open, тільки CI/окремий runner | **go** — взяти перший модуль (orchestrator) окремим drain-ом; або **no** — не брати | go, але тільки CI-authoritative (RAM/EDR забороняє локальний test-ci) |
| **ECO-4 hygiene** | `t-1793795030452014000` open; залишок — owner-review незареєстрованих тек + toolchain/disk | **go** — read-only інвентар + звіт (без видалень); **no** — не чіпати | go (read-only), будь-яке видалення — окремий owner-крок |

## Вже вирішено (не перепитувати)

- 9.4 = **A** → floating GNU + `rustup update` → 1.100.1 (`aa80945`).
- 9.7 = **A** → Binaryen 133 + `cargo xtask wasm-opt`, wasm **20 084 B** (`aa80945`).
- ECO-11 = **20/20 done**; усі plugin-репо clean/pushed; `gsv-wgpu`/`mesh-node` локальні.

## Межі

Жодного image→answer/quality-claim (G13 blocked), жодного підняття `:8091`/`:20128` без go,
жодного `git add -A`, секретів і RB-* тікетів. Кожен вибраний пункт = окремий тікет,
один коміт у дереві продукту, push тільки за законом продукту.

## 8. Owner-відповідь і виконання (2026-11-30)

Owner: **«Рекомендований набір»** — PH-1202/B, G19/B, 8.4/B, 7.7/B, remotes/A,
telenetis/B, KDF/B, P6.2/go, ECO-4/read-only go.

**Закрито B-рядки:** PH-1202 `t-1792860678736698200` (документований gap, без oracle),
G19 `t-1795349626351586200` (deferred), ECO-7.7 `t-1793990508000000000` (workspace лишається
ignored), ECO-8.4 `t-1794211240000000000` (`:8091` policy-down). `owner_gated` прапорець для
двох останніх знято прямим редагуванням `tickets.jsonl` (MCP не має API), що зафіксовано в нотатках.

**Remotes/A — підготовка (створити репо має owner; `gh` на цьому боксі відсутній):**

```bash
git -C /s/rust/GSV-WGPU remote add origin https://github.com/platinoff/GSV-WGPU.git
git -C /s/rust/GSV-WGPU push -u origin main      # HEAD 6400b01
git -C /s/rust/mesh-node remote add origin https://github.com/platinoff/mesh-node.git
git -C /s/rust/mesh-node push -u origin main     # HEAD d11c330
```

**ECO-4a** `t-1796027647990820400` — read-only інвентар:
[`reports/ECO4_READONLY_INVENTORY_2026-11-30.md`](reports/ECO4_READONLY_INVENTORY_2026-11-30.md);
жодного видалення.

**P6.2a** `t-1796029553211388500` — перший модуль (orchestrator) зроблено additive-слайсом:
`tests/p62_orchestrator_parametric.rs` (4 кейси) + FM-рядок `MODULE-P62-ORCH`; пуш
`810d02169` (pre-push vision drift rev 500 green). Батьківський **P6.2 лишається
`in_progress`**: повний `cargo test-ci` і згортання ≥40 ceremony-сьютів — тільки на CI/окремому
вузлі (RAM/EDR), без CI-доказу тести не видаляємо.

**P6.2b** `t-1796044943601361800` — CI run **1719** green (14 ✅ / 0 ❌ / 2 path-filter skips)
для модуля 1; модуль 2 (raid) additive: `tests/p62_raid_wire_contracts.rs` (P62-RAID-01…03) +
FM-рядок `MODULE-P62-RAID`; push `707f785d9` (vision rev 501 drift green).

**P6.2c** `t-1796066814401871200` — CI run **1720** green для модуля 2; модуль 3 (discovery)
additive: `tests/p62_discovery_negative_contracts.rs` (P62-DISC-01…02 — blank `peer_id` → 400)
+ FM-рядок `MODULE-P62-DISC`; push `98492357b` (vision rev 502 drift green, targeted test 1/1).
Залишились модуль 4 (ui-admin) і саме згортання ≥40 ceremony-сьютів — CI-робота.
