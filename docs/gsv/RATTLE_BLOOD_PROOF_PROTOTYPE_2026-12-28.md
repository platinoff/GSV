# Rattle/Blood proof prototype (2026-12-28)

Статус: власник підтвердив прототип згідно канону 2027. Docs-банда, коду не чіпає, RS27-5 не перевідкриває.

## Ідея
Математично доводити функціонал екосистеми: модель вчиться на доказах і контрприкладах, не на словах. GSV — хаб і полігон, poolAI — черга задач, wgpu-кластер смартфонів — розподіл перевірок, LoRA/nanotechnology — тільки на перевірених парах.

## Факти
- Rattle — Anthropic, Rust-like, dependent types, контракти requires/ensures, research preview, не production.
- Blood — Anomaly/OpenCode, pre-alpha, ownership/effects, контракти й model checking; Blood Oath доводить еквівалентність референсу.
- Rust-шлях уже є: Kani (bounded), Verus/Creusot/Prusti (unbounded specs). Rattle/Blood — дзеркало специфікації, не переписування екосистеми.

## Прототип (1 банда, після лімітів)
1. Чиста функція без I/O: wgpu shard планування / poolAI lease / fruttyfly tick.
2. Специфікація requires/ensures + інваріанти, pinned oath.
3. Kani harness першим; Verus тільки якщо треба unbounded.
4. Датасет LoRA: (код, специфікація, доказ/контрприклад, gate) — тільки перевірені приклади.
5. Критерій: доказ або контрприклад цифрами, gate зелений, один коміт однієї банди.

## Межі
Pre-alpha інструменти не production; специфікацію не послаблювати заради зеленого доказу; wgpu timing/distributed цими інструментами не доводиться. Реєстр 16 = 10 доступних + 6 owner-gate/read-only окремо.
