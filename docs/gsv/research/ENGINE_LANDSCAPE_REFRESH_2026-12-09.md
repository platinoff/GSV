# Engine Landscape Refresh — 2026-12-09

**Status:** web research snapshot · **Scope:** GSV / rusty-engine / llama-rs / Versus · numerics-only, no G13/quality claim
**Purpose:** refresh the 2026-12-06 landscape against the current steady state and adapt the Qwen4/Versus/Rusty plan.
**Previous snapshot:** [`ENGINE_LANDSCAPE_2026-12-06.md`](ENGINE_LANDSCAPE_2026-12-06.md) (kept as history).

## Steady-state anchors (local, 2026-12-09)

- **rusty-engine:** Qwen4-35B-A3B split Q4_K_M GGUF streaming forward in `qwen4-greedy`; oracle-anchored parity (France top-5, `2+2=` 8-token sequence, chat ASCII + Cyrillic); QSA indexer + block selection implemented and indexer-validated; ~17–21 s/token release on the 7.4 GiB box, I/O-bound (~2 GB/token at ~128 MB/s; cold expert reads ~54 MB/s); per-layer expert LFU K=16 ≈ 40 % hit, ~14 % faster; batched prefill `RUSTY_BATCH_PREFILL=1` ≈ −7 %.
- **GSV/Versus mesh:** expert pack `L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack`; live fleet #39 bifrost + #44 valhall + #45 pc-wgpu (all ready); Qwen4 `moe-forward` layer 0 over 3 shards `ok=true`, `all_finite=true`, `max_err_model=0.0` (numerics-only).
- **llama.cpp:** pure-C++ oracle on this box works (mmap, `use_extra_bufts=false`); the Rust hybrid link segfaults in MinGW `pthread_once`.
- Boundaries: no G13/quality claim, no PH-1206/PH-406/PH-1202/PH-A5/G19, no owner-gated actions, no Python in GSV.

## Observed (web, 2026-12-09)

| Engine | What it is | Qwen4 / MoE / browser signal | Adaptation for us |
|---|---|---|---|
| **llama.cpp / ggml** | C/C++ GGUF reference runtime | Qwen4-35B-A3B merged the day before release; MoE offload first-class: `--cpu-moe`, `--n-cpu-moe N`, `-ot` regex, KV quant, flash-attn; auto-fit (`-fit off`), `-b/-ub` tuning, `GGML_OP_OFFLOAD_MIN_BATCH`; MTP via `--spec-type draft-mtp` (+45–59 % decode on one 24 GB card; nextn head ships in the GGUF, 0.594 GB) | Keep as behavior oracle. Use its placement vocabulary for RAM budgeting. MTP stays owner-gated (we excluded it). |
| **KTransformers (SOSP'25)** | CPU-GPU heterogeneous MoE inference, AMX/AVX-512 kernels, NUMA-aware | Router-aware **hot-expert caching**, Expert Deferral, async CPU/GPU; 1.5–2× decode TPS vs llama.cpp layer-uniform offload; on DeepSeek-V2 2×3090: 9 TPS @45 % VRAM vs 7.5 @95 % (+20 % TPS at half VRAM); integrates with SGLang via `kt-kernel` | Validates our hot-expert direction (mainline llama.cpp still lacks it, feature request #20757 open). The measured gap in Rusty is online frequency estimation, not routing concentration. |
| **vLLM** | Python serving, PagedAttention, continuous batching | Qwen4 day-0 (BF16/FP8, tool/reasoning parsers, MTP knobs); 34 concurrent @1,031 output tok/s on one ZW810E PPU | Reference for serving semantics/metrics only. |
| **SGLang** | Serving engine, structured output, prefix cache | Qwen4 day-0; independent MoE/attention tuning; kt-kernel integration | Reference only. |
| **MLX / mlx-vlm** | Apple Silicon array framework | Qwen4 supported via mlx-vlm; community from-scratch `qwen4-mlx` (Metal kernels, MTP drafting, batched decode, OpenAI server) | Apple-only; borrow ideas, no runtime switch. |
| **mistral.rs** | Rust inference engine on candle | GGUF 2–8 bit, paged attention (default on Metal in v0.9.5), continuous batching, OpenAI + Anthropic-compatible endpoints, `/metrics`, MCP client/server, multimodal; Qwen3.8-27B FP8 GH200: 96.98 vs vLLM 86.00 vs SGLang 89.58 tok/s @1, 4914 vs 4301 vs 4674 @128 | Closest API-shape reference for `rusty serve`; not a Qwen4 oracle. |
| **candle** | Rust tensor library + model zoo | Native GGUF read; WASM examples | Borrow kernel/loading ideas only. |
| **Burn** | Pure-Rust DL framework, WGPU/CUDA via cubecl | Training + inference, backend-agnostic | No new runtime dependency without owner gate. |
| **WebLLM (MLC/TVM)** | Browser WebGPU runtime, curated compiled catalogue | Newest families Gemma 3 and Qwen3.5; default contexts 1–4 K; OpenAI-like API | Not a GGUF path; borrow UX only. |
| **wllama (llama.cpp WASM)** | GGUF in the browser, optional WebGPU in v3 | Any GGUF; **2 GB ArrayBuffer chunk limit**; threads need COOP/COEP (`SharedArrayBuffer`) | Closest browser GGUF lineage; its chunk limit is exactly what our mesh splits around. Record in Versus notes. |
| **Transformers.js v4 / ONNX Runtime Web** | Browser/Node ONNX inference | WebGPU + WASM fallback; broad ONNX catalogue; ~40–60 tok/s vs WebLLM 60–100 | Fallback/UX reference only. |
| **LiteRT-LM.js / Chrome Prompt API** | Browser runtimes (Google / Chrome-managed) | Gemma 4 up to 31B in preview; Chrome built-in | UX reference; no integration. |
| **Ollama / LM Studio / Unsloth** | Productized local runners (mostly llama.cpp) | Ollama 0.40.21 bundles llama.cpp b12973 with Qwen4; Unsloth keeps the MTP head | Packaging/UX reference for GGUF layout. |
| **ExecuTorch** | PyTorch on-device runtime | MLX delegate for Apple GPUs; mobile/embedded | Mobile deployment reference only. |

Qwen4-35B-A3B day-0 support in this snapshot: transformers, llama.cpp, vLLM, SGLang, MLX/mlx-vlm, Ollama, Unsloth, LiteRT-LM, Inference Providers/Endpoints; checkpoints BF16/FP8/OMLX/GGUF.

## Mapping onto our steady state

- **Placement model agrees.** llama.cpp's MoE recipe (attention/dense/shared resident, routed experts on CPU or disk) is the same split Rusty streams and Versus packs. Our I/O-bound profile (cold expert reads ~54 MB/s) is the bottleneck class KTransformers attacks with hot-expert caching plus kernel work.
- **Hot-expert caching is the industry-validated lever we already use.** Our per-layer LFU hits 40 % at K=16 (~14 % faster); KTransformers reports 1.5–2× decode over layer-uniform offload, but most of that is AMX kernels + placement, not caching alone. The offline frequency ceiling on our traces (~98 %) says the remaining gap is online estimation.
- **Browser:** wllama shows the GGUF-in-browser constraints (2 GB chunks, COOP/COEP for threads). Versus stays GGUF/mesh-native and splits around that limit instead of adopting WebLLM's MLC catalogue or ONNX.
- **Rust serving:** mistral.rs is the reference for `rusty serve` shape (OpenAI + Anthropic endpoints, `/metrics`, paged attention, continuous batching).
- **MTP:** excluded by owner constraint, but it is the largest Qwen4 decode lever in llama.cpp (+45–59 %). Keep documented as owner-gated, not forgotten.
- **Oracle:** llama.cpp stays canonical; Qwen4 day-0 in vLLM/SGLang/MLX also gives extra source references for QSA/PLE/MTP semantics when we need a second opinion.

## Adopted / rejected

- **Adopt:** llama.cpp placement vocabulary for RAM-budget docs · router-aware hot-expert caching direction · mistral.rs endpoint checklist for serve · wllama chunk/COOP limits in Versus browser notes.
- **Reject:** WebLLM/MLC or ONNX as the Versus runtime · importing KTransformers (Python/CUDA) · MTP without owner go · new runtime dependencies.

## Plan delta

Recorded as `P3-6w` in [`../../superpowers/plans/2026-12-04-qwen4-35b-a3b-rusty-engine-llama-rs-versus-q4k.md`](../../superpowers/plans/2026-12-04-qwen4-35b-a3b-rusty-engine-llama-rs-versus-q4k.md).
