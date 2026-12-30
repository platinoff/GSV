# План наступних банд екосистеми — 2026-12-29 (з вебресерчем)

**Статус:** активний план після сталого стану 2026-12-29
([`PLANS_ECOSYSTEM_2026-12-29.md`](PLANS_ECOSYSTEM_2026-12-29.md),
[`NEXT_SESSION_PROMPT_2026-12-29.md`](NEXT_SESSION_PROMPT_2026-12-29.md)).
Одна банда = один продукт = один коміт + push + gate цифрами. RS27-5 не перевідкривається.
Owner-gate проєкти й рядки не чіпаються без слова власника.

## 0. Інвайромент (підготовлено 2026-12-29)

- S0 disk: було 7.4 GiB вільно (порушення `GSV_MIN_FREE_DISK_GB=12`), `cargo xtask disk --clean`
  + прибрано `target/debug/{build,incremental,examples,.fingerprint}` і `target/tmp`
  (без `target/live/`). Стало **28–29 GiB вільно** (S: 142G used / 29G free, 84%).
- `gsv_disk`: target 11 GB / max 48 GB / min_free 12 GB / `violation=false`.
- RAM / live хаб не змінювались; live `:9999` — стара збірка 2026-12-22, swap не робився.

## 1. Вебресерч (живі джерела, знято 2026-12-29/30)

| Тема | Факт | Джерело |
|---|---|---|
| nextest security | GHSA-vc25-qg58-w57c / RUSTSEC-2026-0412 (2026-10-26): arbitrary code execution через malicious portable recording (`cargo nextest run --rerun`), affected `>=0.9.125, <0.9.150`, fixed **0.9.150**. Останній `cargo-nextest` — **0.9.155** (crates.io, 2026-12-30). | https://github.com/nextest-rs/nextest/security/advisories/GHSA-vc25-qg58-w57c · https://crates.io/api/v1/crates/cargo-nextest/versions |
| sccache security | GHSA-cq5h-xgh7-v798 і GHSA-gr75-9mh4-3p26 (2026-12-21, critical): `sccache-dist` path traversal (archive_id / overlay builder). Виправлено у **0.23.0** (реліз 2026-12-23); останній `sccache` — **0.23.0**. Локальний `RUSTC_WRAPPER=sccache` не використовує dist, але політика екосистеми — floor ≥ 0.23.0, у репо не встановлюється. | https://github.com/mozilla/sccache/security/advisories · https://github.com/mozilla/sccache/releases/tag/v0.23.0 · https://crates.io/api/v1/crates/sccache |
| wgpu 31 | Останній `wgpu` — **31.0.1** (2026-12-04). v31 breaking: `parking_lot` feature прибрано (завжди `wgpu-sync`), `texture_binding_view_dimension`, нові методи custom-backend трейтів (`RenderBundleEncoderInterface`), строгіший розбір `Dx12Compiler`/`WGPU_DX12_COMPILER`. | https://crates.io/api/v1/crates/wgpu · https://raw.githubusercontent.com/gfx-rs/wgpu/trunk/CHANGELOG.md |
| Kani | Останній **kani-0.69.0** (2026-12-22). Готові бандли лише `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`; Windows — тільки збірка з сорсів. Контрактні клаузи `requires`/`ensures`/`proof_for_contract`; у 0.69 клаузи без side effects, `proof_for_contract` вакуумний harness = fail; перехід на `beta-2026-12-22` (Rust 1.102 beta). | https://github.com/model-checking/kani/releases/tag/kani-0.69.0 · https://model-checking.github.io/kani/install-guide.html |
| Rattle / Blood | research preview (Rattle) / pre-alpha (Blood); Rust-шлях доказу вже є: Kani (bounded) + Verus/Creusot/Prusti. Rattle/Blood — дзеркало специфікації, не переписування екосистеми. | [`RATTLE_BLOOD_PROOF_PROTOTYPE_2026-12-28.md`](RATTLE_BLOOD_PROOF_PROTOTYPE_2026-12-28.md) |

## 2. Що робимо (авто-черга, без owner-gate)

### P1 · T3 follow-up — nextest 0.9.150 + sccache 0.23.0 floor (9 проєктів, по одній банді)
Тікет-батько: `t-1798592551708266700`. Підтікети — по одному на проєкт (product = продукт).
Для кожного: `.config/nextest.toml` з `nextest-version = "0.9.150"`, нотатка в `SECURITY.md`
(nextest floor 0.9.150 / RUSTSEC-2026-0412; sccache лише ≥ 0.23.0, не встановлюється),
проєктний gate, один коміт + push. Без змін Cargo.lock/залежностей.
Проєкти: poolAI, LinFS, telenetis, llama-rs, rebook, ORR_DESKTOP, rusty-engine,
gsv-fruttyfly, adoreble_wifi. Owner-gate 6 не чіпаємо.

### P2 · T11 — wgpu 31 migration inventory (docs-банда, продукт GSV)
Тікет: `t-1798592551970110900`. Інвентар фактів без міграції:
- `wgpu` crate залежність є лише в **GSV-WGPU** (`wgpu = "30"`, `features = ["noop"]`) — owner-gated,
  без remote; у GSV, poolAI, rusty-engine, LinFS/llama-rs/тощо залежності немає.
- `egui`/`eframe` у доступних репо немає → конфлікту немає.
- Телефони використовують браузерний WebGPU (не crate); HTTPS `:9443`/mkcert — owner-gated.
- Окрема міграційна банда GSV-WGPU (30→31) — тільки за словом власника.

### P3 · Rattle/Blood proof prototype (продукт GSV)
Тікет: `t-1798592552550306900`. Чиста функція без I/O (план shard-ів) + специфікація
requires/ensures + Kani harness під `#[cfg(kani)]` + детерміновані property-тести в
звичайному `cargo test`; gate цифрами. Kani на Windows-боксі не має готового бандла —
чесна межа: harness компілюється/перевіряється на Linux (Kani 0.69), на Windows — property-тести.

## 3. Owner-gated (не чіпаємо)

Playwright visual baselines (24 failed, потрібна візуальна перевірка власника PH-S11/PH-S12),
T10 agentportal (repo + OAuth), UIX-8.8/8.1/8.2, telenetis token rotate + group reply,
rebook genpdf, API keys, ORR MPL, HTTPS :9443 mkcert, poolAI :8091, cargo-deny на Windows-боксі,
видалення старих гілок, D7 `.gitignore`, GSV-WGPU міграція wgpu 31.

## 4. Definition of done

- Тікет `done` з evidence (команди + результат + commit hash).
- Один осмислений commit + push у відповідному репо; `git status` чистий (крім owner-рядків).
- Gate цифрами; чесні межі (Windows/Linux, SKIP ≠ PASS).
- Самарі: product · ticket · HEAD · gates · next open.
