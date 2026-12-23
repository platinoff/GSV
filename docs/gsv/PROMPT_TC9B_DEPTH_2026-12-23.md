# Промпт наступної сесії: TC-9b depth + hygiene

Скопіюй цей файл у нову сесію як перший запит (або рядок `абракадабра` + цей текст).

---

Продовжуй admin-серію poolAI за планом
[`superpowers/plans/2026-12-23-tc9b-depth-and-hygiene.md`](../superpowers/plans/2026-12-23-tc9b-depth-and-hygiene.md).

Reality-first S0 (MSYS2 bash, не PowerShell):
1. `df -h /s` (мін 12G) → за потреби `cargo xtask disk --clean`.
2. У GSV: `git fetch origin` → `git status -sb` → `git log --oneline -3`; у poolAI те саме.
3. `cargo xtask products --state` → звір зі станами в [`NEXT_SESSION_PROMPT.md`](NEXT_SESSION_PROMPT.md).
4. Прочитай [`HANDOFF_NEW_SESSION.md`](HANDOFF_NEW_SESSION.md) верхній блок + план вище.

Робота по бандах, строго по одній, кожна: гейт → один коміт у poolAI → тікет на борді →
docs у GSV → push. Зупинись на межі банди, якщо контекст глибокий.

1. **[auto] D1** - таблиці замість JSON у `wires_script` (`src/ui/topcoat_ui.rs`):
   масив об'єктів → `<table>` (textContent, без CSS-залежностей), об'єкт → key/value,
   інакше `<pre>`. Гейт: `cargo fmt --all` · `cargo check -p poolai --lib -j1` і те саме
   `--features topcoat-ui,enterprise` · `cargo clippy --all-targets --features topcoat-ui,enterprise -- -D warnings` ·
   `cargo test -p poolai --lib ui::topcoat_ui --features topcoat-ui,enterprise,test-utils`.
2. **[auto] D2** - еталон row-actions на `/admin/instances`.
3. **[auto] D3** - known-red baseline Playwright у
   `docs/gsv/reports/POOLAI_PLAYWRIGHT_KNOWN_RED_2026-12-23.md` (без коду).
4. **[auto] D4/D5/D8** - одна docs-банда: рецепт гейта, канон шляхів для TC-9d,
   контекстний протокол.
5. **[auto] D6** - інвентар `security` (docs-only, поділ на підбанди).

Правила:
- Бар процедури = точний бар axum-роута; без вигаданих дозволів; пропущені перевірки - UIX-8.1/8.2.
- `git add -A` заборонено; owner-рядки (poolAI `.gitignore`, llama-rs `vendor/`, mesh-node) не чіпати.
- data/*, .env*, ключі - не чіпати; без vbs/HKCU Run.
- Push - останній крок кожної банди (обидва репо, якщо був docs-коміт).
- Наприкінці: короткий підсумок product · ticket · HEAD · gates · next open.
