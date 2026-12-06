# Browser/WebGPU Engine Notes — GGUF mesh vs WebLLM/Transformers.js/wllama (2026-12-06)

**Status:** docs-only research note · **Ticket:** `t-1796553878238910700`  
**Scope:** GSV Versus (`src/boxes/wgpu.rs`, `moe_pack.rs`, `moe_forward.rs`, `weight_store.rs`) numerics-only path. No G13/quality claim.

## Our steady state (what exists)

- **Model format:** GGUF (split) + derived expert-pack (`manifest-Lxx.json` + `experts-Lxx.pack`) on mirror; content-addressed chunks (`wgpu_weights` store).
- **Execution:** hub schedules `weights_matvec` shards to mesh peers; browser/phone peers run WGSL/JS fallback path; hub verifies/combines numerics (`max_err_model`, finite checks).
- **Evidence style:** numerics-only (sha256, golden, max_err, finite). No answer-quality/image claim.
- **Current proven slice:** Qwen4-35B-A3B Q4_K_M expert FFN tensors (gate/up/down Q4_K) packed and L0–L39 single-layer smoke PASS on live mesh (peer39), `max_err_model` ~`5.6e-11..1.16e-10`.

## External engines (what they are)

| Engine | Runtime/model packaging | Strengths | Constraint vs our path |
|---|---|---|---|
| **WebLLM (MLC/TVM)** | Prebuilt MLC model packages + WebGPU kernels; OpenAI-like chat API in browser. | Fast browser chat UX, good WebGPU packaging, streaming API. | Not GGUF-native; requires MLC-compiled model artifacts. Would duplicate model packaging and bypass our mesh/weight-store proof path. |
| **Transformers.js v4 (ONNX Runtime Web)** | ONNX models, WebGPU + WASM fallback, browser/Node/Deno/Bun. | Broad task coverage, fallback behavior, mature device selection (`device/dtype`). | ONNX pipeline, not GGUF expert-pack mesh. Useful as UX reference only. |
| **wllama / llama.cpp-WASM** | GGUF in WASM/WebGPU-ish browser stack (llama.cpp lineage). | Closest GGUF-in-browser lineage. | Single-runtime browser execution model; not our hub+mesh shard/proof architecture; memory pressure for large GGUFs remains hard. |
| **ONNX Runtime Web / WebGPU** | Generic operator/runtime layer. | Portable fallback/runtime primitives. | Low-level; would require rebuilding model loader/graph/op parity. |

## What not to import

- Do **not** replace GGUF/`moe_pack`/`weight_store` with MLC or ONNX model packaging.
- Do **not** route Qwen4 proof path through browser chat runtimes (WebLLM/Transformers.js) as "equivalent evidence".
- Do **not** claim model quality from browser engine demos; GSV evidence stays numerics-only.
- Do **not** add Python/Node build toolchains to GSV for model conversion; conversions live outside GSV or as explicit owner-gated tooling.
- Do **not** collapse mesh proof/dispatch into single-browser full-model execution for 35B-class models.

## What to borrow (safe)

- **Capability/fallback UX:** explicit WebGPU/WASM/CPU capability reporting (similar to Transformers.js `device`/dtype clarity).
- **Memory-first messaging:** show model/package size, split, and device limits before load (wllama/WebGPU reality).
- **Packaging discipline:** keep split/manifest/checksum explicit (we already do with GGUF split + pack manifests + sha256).
- **Operator knobs:** expose cache/batch/offload knobs as evidence-backed settings only when measured.

## Adaptation for QWEN4/Versus

1. Keep Versus source of truth = GGUF split + derived expert-pack + `max_err_model` evidence.
2. Treat WebLLM/Transformers.js/wllama as reference engines only (UX/perf envelope), not runtime dependencies.
3. For browser path, prioritize: pack dtype correctness, finite/non-finite guards, peer capability telemetry, and shard evidence. 
4. Any "real Qwen4 in browser" claim remains blocked by full graph/runtime scope (PLE/GDN/QSA/MTP/hyperconn) and existing owner gates; do not frame as done.

## Evidence

- Local: QWEN4 plan + L0–L39 smoke PASS (2026-12-06) recorded in `docs/superpowers/plans/2026-12-04-qwen4-35b-a3b-rusty-engine-llama-rs-versus-q4k.md`.
- Web landscape: `docs/gsv/research/ENGINE_LANDSCAPE_2026-12-06.md`.
