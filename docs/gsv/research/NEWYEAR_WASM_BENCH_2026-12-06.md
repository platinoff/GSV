# New Year WASM benchmark (Rust/WebAssembly) — 2026-12-06

**Ticket:** `t-1796557568480117900`  
**Goal:** animated New Year bauble + Christmas tree + snow in web page (Rust/WASM), with FPS/frame-time benchmark overlay.

## Artifact

- `ui/newyear/newyear.rs` — Rust source (no wasm-bindgen, raw linear memory RGBA buffer).
- `ui/newyear/newyear.wasm` — built wasm (`4.7K`, `wasm32-unknown-unknown`, `-O -C opt-level=z -C lto=fat -C strip=symbols -C panic=abort`).
- `ui/newyear/newyear.js` — JS glue (`requestAnimationFrame`, draws `ImageData`).
- `ui/newyear/index.html` — benchmark page (FPS, avg frame ms, WASM step ms, min/max frame ms, frames).

## Run

```bash
cd /s/rust/GSV
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
rustc --edition 2021 --target wasm32-unknown-unknown -O -C strip=symbols -C lto=fat -C opt-level=z -C panic=abort --crate-type=cdylib ui/newyear/newyear.rs -o ui/newyear/newyear.wasm
# Відкрити ui/newyear/index.html через будь-який статичний HTTP server (без Python/Node).
# Або віддати каталог ui/ через існуючий GSV static/UI route, якщо доступний.
```

## Benchmark method (reinforced web research)

- Measure **frame time** (avg/min/max) and **FPS** over rolling window; report WASM `step()` time separately (Rust/WASM book time-profiling pattern).
- Keep JS↔WASM boundary small: one `step()` call per frame, shared linear memory buffer, no per-pixel JS calls (avoids wasm-bindgen copy overhead noted in Rust WASM demos).
- Use `requestAnimationFrame` for animation pacing; FPS counter via `performance.now()` deltas (Game of Life tutorial pattern).
- For fair comparisons, record browser/CPU/GPU, canvas size, and whether work is CPU pixel fill vs GPU draw (WASM vs JS comparisons can invert on small workloads due boundary overhead).
- WebGPU/browser-inference context (for Versus): WebLLM/Transformers.js/wllama show WebGPU/WASM browser path is viable for small models/UX, but our Versus remains GGUF mesh numerics path (see `ENGINE_LANDSCAPE_2026-12-06.md`).

## Versus checks (2026-12-06)

- `cargo test --quiet --lib moe_pack` PASS (3 passed).
- `cargo test --quiet --lib moe_forward` PASS (22 passed, 2 ignored).
- Live numerics-only smoke: `moe-forward --pack ... --layer 0 --shards 1 --seed 1.0` PASS on hub (`127.0.0.1:9999`, peer39), `max_err_model=9.167409713295438e-11`, `all_finite=true`.

## Boundaries

- Numerics-only evidence for Versus; no G13/quality claim.
- No Python product code added to GSV; local static server command is only a run hint.
- No push / no `git add -A`.
