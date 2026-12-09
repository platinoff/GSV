# Qwen4-35B-A3B — engine/mode research (2026-12-08)

**Scope:** what engines already support Qwen4-35B-A3B (qwen4exp), which modes exist, what maps to GSV/Rusty/Versus. No MTP. No G13/quality claim.

## Sources (web, 2026-12-08)
- HuggingFace Qwen/Qwen4-35B-A3B model card (engine links: llama.cpp, ollama, unsloth, mlx-vlm, LiteRT-LM; vLLM PR #34330, SGLang PR #18467 for image/vision params).
- Unsloth docs unsloth.ai/docs/models/qwen4: llama.cpp mainline from ggml-org/llama.cpp PR #33626 (b12969+). Recommends --load-mode mmap --lazy-mode on -ot per_layer_token_embd=CPU; reasoning on/off (--reasoning off for instruct/no-think), image via mmproj-BF16.gguf.
- AtomicChat guide: upstream llama.cpp support since b12969; GGUF LoRA adapter load (--lora-scaled ...:1.1) works; LoRA targets include ssm_out, ttn_q/k/v/output, shared expert fn_gate_shexp/up/down_shexp.
- Framework/Strix Halo notes (Sebastien Chandonnet): b13006+ needed for MTP fixes; Gufo/MTP faster; Halogen 0.22.0 added Qwen4-35B-A3B (text-only, own 4-bit weights).
- Local GGUF evidence (this repo): arch qwen4exp, 40 layers, 2048 embd, 16 heads/2 kv, 256 experts/8 used, ffn 512, HC4, PLE present, rope 64/10M/[11,11,10,0], split 3-shard Q4_K_M.

## Modes / features in the wild
| Mode | Engines observed | Notes for our ecosystem |
|---|---|---|
| Text generation (thinking on) | llama.cpp, vLLM, SGLang, ollama, MLX | Default target for Rusty smoke. |
| Text generation (thinking/reasoning off) | llama.cpp (--reasoning off), vLLM/SGLang parser knobs (Qwen3.5-style) | Useful deterministic smoke mode. |
| Tool calling | vLLM/SGLang (qwen3_coder parser pattern in 3.5; Qwen4 card lists same engine family) | Out of scope until base generation stable. |
| Vision (image/video) | llama.cpp mtmd/mmproj, vLLM/SGLang | Not in scope now; no image->answer claim. |
| MTP speculative | vLLM qwen3_next_mtp, llama.cpp b13006+ fixes | **Explicitly out of scope** (owner rule). |
| GGUF LoRA | llama.cpp --lora-scaled | Maps to M2 LoRA sidecar plan (routed/shared expert + attn/ssm_out). |
| mmap/lazy/CPU offload | llama.cpp | Maps to 7.4GB-node survival (no 20GB load). |

## What this means for GSV/Rusty/Versus
1. **Oracle/reference path is clear:** llama.cpp b12969+ (b13006+ for MTP fixes, but we don't use MTP). Use as parity oracle on RAM-safe node; local 7.4GB smoke needs mmap/lazy/CPU offload.
2. **Our differentiator stays valid:** Wi-Fi distributed/WebGPU/WASM streamed 4-bit MoE experts (Versus) is not what these engines provide; keep routed-expert Q4_K range-streaming path.
3. **Quality blockers (confirmed by our smoke):** missing RoPE pos>0 (IMRoPE/mRoPE sections [11,11,10,0], rope dim 64), missing PLE, no weight cache/mmap (slow), output/head already fixed partially.
4. **LoRA is feasible in-ecosystem:** GGUF LoRA targets match Qwen4-35B-A3B structure (ssm_out/attn_*/ffn_*_shexp). Fits M2 sidecar (base immutable).
5. **Vision/MTP:** do not pull into scope; MTP forbidden, vision owner-gated.

## Plan adaptation (next)
- P3-6i: implement RoPE pos>0 for qwen4exp full-attn (mrope sections, rope_dim 64, head_dim 256) + recurrent q/k if source requires (verify).
- P3-6j: implement PLE (per-layer hash embedding + ple_key/value/norm/conv) minimal path.
- P3-6k: weight cache/mmap (small tensor cache done; add large read-only cache/mmap strategy within RAM budget).
- P3-6l: chat-template generation smoke with EOS/stop and correct prompt formatting.
- P3-7: oracle parity on RAM-safe node (llama.cpp b12969+ mmap/lazy) for 1-token logits.
