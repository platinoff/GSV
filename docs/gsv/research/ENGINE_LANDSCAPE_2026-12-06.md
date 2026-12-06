# Engine Landscape — steady-state adaptation (2026-12-06)

**Status:** research snapshot (web + local steady states) · **Scope:** GSV / rusty-engine / llama-rs / poolAI / Versus (numerics-only, no G13 claim)  
**Purpose:** map engines other engineers already ship, and adapt QWEN4/Versus/llama-rs plans into ticketable slices.

## Steady-state anchors (local)

- GSV Versus/MoE mesh: `src/boxes/{moe_pack,moe_forward,wgpu,weight_store}.rs`, expert-pack on `L:`, numerics-only `max_err_model` evidence. Qwen4 35B-A3B Q4_K_M pack smoke L0–L39 PASS on live mesh (2026-12-06, peer39) after dtype fix (`f8ccc65`); split GGUF + sha256 recorded in QWEN4 plan.
- rusty-engine: Rust GGUF runtime/parity oracle (`S:/rust/rusty-engine`), owns `rusty inspect/manifest/serve` path used by GSV pack/forward.
- llama-rs: llama.cpp wrapper (`S:/rust/llama-rs`, pinned `llama-cpp-2/sys-2 =0.1.154`), needs explicit qwen4_moe decision (ECO-8.2 risk).
- poolAI: management/tickets/FM parent; P6.2 open (RAM/CI-gated per handoff).
- Boundaries: no G13/quality claim, no PH-1206/PH-406/PH-1202/PH-A5/G19, no owner-gated actions without go, no push/`git add -A`, no Python in GSV.

## Engine landscape (observed 2026-12-06)

| Engine | What it is (already made) | Qwen4 / MoE / GGUF signal | Fit for our steady states | Adaptation |
|---|---|---|---|---|
| **llama.cpp (ggml-org)** | C/C++ reference GGUF runtime; de-facto local standard. | Qwen4 support merged (`qwen4_moe`, PR #33626-era line); split Q4_K_M/Q8_0, mmproj, MTP sidecars; `--n-cpu-moe/-ncmoe`, KV quant, flash-attn. | Canonical oracle for rusty-engine parity and llama-rs runtime. | Keep as behavior oracle only; track Qwen4 tensor/rope/chat-template deltas via `rusty inspect` + targeted parity tests. |
| **vLLM** | Python serving engine (PagedAttention, continuous batching). | Qwen4-35B-A3B day-0 recipe (BF16/FP8, tool/reasoning parsers, MTP/speculative knobs). | Not our runtime; useful reference for expected serving knobs/metrics. | Borrow config semantics (reasoning/tool parser, cache/indexer knobs) as checklist, not code. |
| **SGLang** | Serving engine with structured output/prefix optimizations. | Qwen4 listed as day-0 ecosystem support. | Reference only. | No integration ticket now; note for poolAI API behavior parity later. |
| **mistral.rs (EricLBuehler)** | Rust inference engine (candle/burn), GGUF+HF, ISQ/UQFF, PagedAttention, OpenAI/Anthropic API, vision. | Broad model support; strong Rust ergonomics; not a Qwen4 oracle by itself. | Design reference for Rust serving/API and quant loading; competitor/reference to rusty-engine/llama-rs API shape. | Evaluate as reference for API/tooling patterns only; do not replace llama.cpp oracle or GSV Versus path. |
| **candle / candle-vllm** | Rust ML framework / inference stack. | Rust-native model implementations; useful for architecture experiments. | Reference for Rust kernels/quant math patterns. | Only borrow ideas; no new runtime dependency without owner gate. |
| **Ollama / LM Studio / Unsloth runtime path** | Productized local runners (often llama.cpp-backed). | Qwen4 day-0 GGUF consumption path for users. | UX/reference; validates GGUF packaging expectations. | Keep GGUF artifact naming/split/mmproj/mtp compatibility in mind. |
| **WebLLM (MLC/TVM)** | Browser WebGPU LLM runtime, OpenAI-like API, prebuilt model packages. | Good WebGPU chat path; model-pack format is MLC-specific (not GGUF). | Reference for browser/WGPU UX; not drop-in for our GGUF Versus. | Borrow perf/UX ideas only; Versus remains GGUF/weight-store/mesh-native. |
| **Transformers.js v4 / ONNX Runtime Web** | Browser/Node/Deno/Bun WebGPU+WASM inference (multi-task). | Broad device/browser coverage; ONNX path, not GGUF MoE mesh. | Reference for fallback/device capability UX. | Use as benchmark for WebGPU capability checks and CPU/WASM fallback messaging. |
| **wllama / llama.cpp-WASM** | GGUF in browser/wasm via llama.cpp-derived stack. | Closest browser GGUF lineage. | Relevant reference for GGUF-in-browser constraints. | Compare memory/split-gguf limits vs our mesh/offload approach (docs-only). |
| **exo / distributed local inference** | Peer/device distributed inference (different architecture). | Useful for topology/control-plane ideas. | Reference only; our Versus already has mesh proof path. | Borrow placement/readiness ideas, not protocol rewrite. |
| **KTransformers / MoE offload engines** | MoE CPU+GPU offload research/serving systems. | Relevant to expert offload/placement. | Strong reference for Versus/P6/P7 planning. | Convert into GSV tickets for expert-cache/offload evidence (numerics-only). |

## Gaps vs our steady states

1. **Qwen4 MoE pack path (GSV):** validated for expert tensors (L0–L39 numerics-only). Still missing: router/PLE/MTP/hyperconn/GDN/QSA-aware end-to-end model path (owner-gated / separate slices).
2. **rusty-engine Qwen4 parity:** inspect/manifest works for split GGUF; full qwen4_moe graph parity and golden evidence still pending.
3. **llama-rs:** pinned llama.cpp sys; qwen4_moe runtime requires explicit bump/patch decision (ECO-8.2 risk, no blind bump).
4. **Versus engine productization:** we have evidence path, but not a user-facing "engine selection/adaptation" matrix in tickets.

## Adapted plan (ticketable)

### P-ENG-1 (docs/research, GSV) — this snapshot
- Keep engine landscape factual, tied to steady states and boundaries.
- Output: this doc + ticket links.
- Ticket: `t-1796553877970459100` **ENG-1** (done).

### P-ENG-2 (GSV/Versus, numerics-only)
- Add Qwen4 engine-adaptation checklist to QWEN4 plan: oracle (`llama.cpp`) vs rusty-engine vs Versus responsibilities; evidence required per slice.
- Ticket: follow-up in GSV board as needed (next open: `t-1796553878238910700` covers browser/engine notes slice).

### P-ENG-3 (rusty-engine, read-only first)
- Capture `rusty inspect/manifest` tensor-name matrix for Qwen4 (router/expert/shared/PLE/MTP/vision) and compare to llama.cpp expected names.
- Ticket: `t-1796553878079784500` (open).

### P-ENG-4 (llama-rs, decision-gated)
- Prepare bump decision note for qwen4_moe (llama-cpp-sys-2) with rollback/checklist; no code bump in ticket unless owner go.
- Ticket: `t-1796553878160804600` (open, owner/ECO-8.2 gate).

### P-ENG-5 (Versus/browser reference)
- Compare GGUF mesh path vs WebLLM/Transformers.js/wllama constraints (memory split, model packaging, WebGPU limits) and record what *not* to import.
- Ticket: `t-1796553878238910700` (open).

## Evidence rule (all tickets)

- Evidence must include commands/paths + artifact ids/hashes/max_err when numeric.
- No "works for users / quality improved" claims.
- No G13, no image->answer.
- Respect product boundaries (GSV kit global; plugin code stays in plugin repos). 
