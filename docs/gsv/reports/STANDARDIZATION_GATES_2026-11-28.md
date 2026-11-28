# Standardization gates sweep — 2026-11-28

**Тікет:** `t-1795904016200746400`. **Вихідний код:** GSV HEAD `91d3b89`.
**Метод:** `target/live/gates-sweep.sh` (MSYS2 bash), кожен виклик окремо, exit code
зафіксовано. Жодного owner-gated тікета не взято, жодного live-рестарту.

| Команда | Exit | Результат |
|---|---|---|
| `cargo xtask record-rust` | 0 | `rust_diagnostics schema=1`, generated 2026-11-28, HEAD `91d3b89`, **warnings=0 errors=0**, history 32 → `docs/vision/rust_diagnostics.json` |
| `cargo xtask record-speed --skip-run` | 0 | `speed_index schema=1`, останній повний `cargo test` **518.0 s ok** (2026-11-16, HEAD `3f00a86`), bench `pick_assignee_squad` median 4 ns, history test_ci=24 / bench=2; write не змінився (skip-run) |
| `cargo xtask rules-check` | 0 | `ok`, git/fingerprint/vision/mirrors/ratio/rustsec/deny/live — hard **ok**; registry — soft |
| `cargo xtask eco-check` | 0 | `pin=stable-x86_64-pc-windows-gnu`, `ok1_100=true`, products=16 / registered=14, FM rows=55, rev 516, next **PH-S3139** |
| `cargo xtask mirrors --check` | 0 | canon `.agents/skills` == `.cursor/skills` + `.opencode/skills` |
| `cargo xtask products --wiring` | 0 | 14 registered, усі `wiring=ok`; host=gsv; freebeat.ai / platinoff-profile unregistered `na` |
| `cargo xtask sync --check` | 0 | drift `ok`, revision 516, next PH-S3139 |
| `cargo xtask fm-xlink` | 0 | FM `ok`, tickets with `fm_ref`: 0, linked 0, **orphans 0** |

## Деталі `rules-check`

- hard ok: git `91d3b89` · fingerprint v0.249.0 записаний (working HEAD відрізняється від
  останнього рядка — pre-commit record, це норма) · vision snapshot clean rev 516 ·
  kit_copy AGI-скіл лишається в GSV · mirrors synced · ratio **99.68%** (77339/77589,
  stretch-96 ok) · sli 58 entries · bench 2026-11-16 · rustsec advisories **0** ·
  deny license err 0 / warn 3, ban err 0 / warn 2 · machete dead-deps **0** ·
  workflow findings 0 · live `/api/watchdog` alive, version 0.249.0 == crate.
- **soft (не ламає exit):** `registry: 14 registered: missing mesh-node/NEXT`.
  Це означає, що `mesh-node` не має власного `NEXT_SESSION_PROMPT.md`; виправлення
  належить до plugin-дерева й не входить у цей GSV-бенд. Зафіксовано як адвайзор.

## Що записано в репо

- `docs/vision/rust_diagnostics.json` — оновлено (`record-rust`).
- `docs/gsv/reports/STANDARDIZATION_GATES_2026-11-28.md` — цей звіт.

## Висновок

Стандартизаційні гейти green без винятків; `#9.4` і `#9.7` лишаються owner-gated і в цій
хвилі не чіпались. Єдина реальна адвайзор-різниця — `mesh-node/NEXT` у plugin-дереві без
remote (owner gate), не в GSV. Повний `cargo test` цієї сесії: **613 passed / 0 failed /
5 ignored** (див. тікет `t-1795902656331432500`).
