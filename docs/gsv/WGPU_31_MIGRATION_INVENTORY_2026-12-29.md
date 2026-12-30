# T11 — wgpu 31 migration inventory (2026-12-29)

Тікет: `t-1798592551970110900`. Це **інвентар** (docs-банда, код не змінювався);
сама міграція — окрема банда, owner-gated (GSV-WGPU).

## Вебресерч (2026-12-29/30)

- Останній `wgpu` на crates.io — **31.0.1** (2026-12-04), https://crates.io/api/v1/crates/wgpu.
- CHANGELOG v31 (https://raw.githubusercontent.com/gfx-rs/wgpu/trunk/CHANGELOG.md):
  - `parking_lot` feature прибрано; `std` тепер завжди тягне `wgpu-sync` (locking через parking_lot).
  - `TextureDescriptor`/view: `texture_binding_view_dimension` для cube-в'ю тощо.
  - Custom backends: нові методи `RenderBundleEncoderInterface` (і `TextureInterface`) — ламає
    лише власні backend-реалізації (у нас їх немає).
  - `WGPU_DX12_COMPILER` / `Dx12Compiler::from_str` — строгіший розбір (лише fxc/dxc/dynamicdxc/staticdxc).
  - Інші дрібні API-додатки (`as_core`/`from_core`, `StagingBelt::discard_free_chunks`).

## Інвентар по деревах (факти з Cargo.toml/Cargo.lock, 2026-12-29)

| Репо | wgpu crate | egui/eframe | Примітка |
|---|---|---|---|
| GSV | немає | немає | браузерний mesh: WASM SIMD (`crates/mesh-wasm`), не wgpu crate; телефони — браузерний WebGPU |
| GSV-WGPU (owner-gated, без remote) | **`wgpu = "30"`**, `features = ["noop"]` | немає | єдиний користувач wgpu crate; `src/{compute,dispatch,probe,provider}` — compute-only, `noop` backend |
| poolAI | немає | немає | — |
| rusty-engine | немає | немає | — |
| LinFS | немає (у lock wgpu відсутній) | **eframe 0.28.1 / egui 0.28.1** (`linfs-gui`, features `glow`, не wgpu) | конфлікту з wgpu 31 немає: glow-бекенд, окремий lock-граф |
| LinFS/інші | немає | немає | — |

- `egui`/`eframe` конфлікт-чек: єдиний запис — LinFS `linfs-gui` (glow, не wgpu). Жодного крейта,
  який тягне wgpu 30 і egui одночасно, немає.
- Windows/DX12 і Linux/Vulkan прогони для wgpu 31: **не виконувались** (міграційна банда
  потребує owner go на GSV-WGPU; попередній UB-репро у GSV-WGPU не відтворювався, 33 прогони зелені).
- Телефони: браузерний WebGPU (не crate); secure context потребує HTTPS `:9443` + mkcert —
  owner-gated (сертифікат/CA на телефони). Fallback на CPU/WASM — уже в `/wgpu` сторінці.

## Що робити в окремій міграційній банді (owner-gated)

1. `GSV-WGPU`: `wgpu = "31"` (або `=31.0.1` exact pin після виміру), `features = ["noop"]`;
   перевірити `compute.rs`/`dispatch.rs` на `parking_lot`/`wgpu-sync` і сигнатури v31;
   зібрати й прогнати `cargo test` на Windows (DX12/noop) і Linux (Vulkan), gate цифрами.
2. Окремою бандою не змішувати з іншими продуктами; owner-gate лишається.
3. LinFS `linfs-gui` не чіпати (glow, не wgpu); якщо колись перейде на wgpu-бекенд eframe —
   тоді ревізія сумісності eframe↔wgpu 31.

## Висновок

Міграція wgpu 30→31 зачіпає рівно один owner-gated репозиторій `GSV-WGPU`; у решті доступних
дерев wgpu crate відсутній, egui-конфлікту немає. Інвентар закриває підготовчу частину T11;
сам bump — окремий тікет/банда за словом власника.
