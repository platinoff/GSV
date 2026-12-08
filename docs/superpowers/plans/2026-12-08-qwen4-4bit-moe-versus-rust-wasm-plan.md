# Qwen4 4-bit MoE Versus (Rust/WASM) — execution plan

**Date:** 2026-12-08  
**Ticket:** `t-1796710822000744900` (QWEN4-VERSUS-EPIC-4BIT)  
**Status:** planning (evidence-gated)

## Goal

Зробити Qwen4-35B-A3B робочим у екосистемі GSV через **Rusty engine + Versus**:

- **4-bit MoE only** (no MTP).
- **Partially distributed Versus** з mirror (SSD-like paging) по Wi-Fi кластеру.
- **WebGPU hybrid** (browser/phone/PC workers) + CPU fallback.
- Максимум **Rust + WASM** (JS only thin glue where required by browser APIs).
- GSV оркеструє; llama-rs/rusty-engine — локальні плагіни/двигуни.

## Hard constraints

- **MTP FORBIDDEN** (owner). No speculative draft, no `--spec-type draft-mtp`, no MTP head decode path.
- No G13 / no quality claim until full oracle parity + real end-to-end evidence.
- No PH-1206/PH-406/PH-1202/PH-A5/G19 scope creep.
- No Python product files in GSV; no `git add -A`; no blind `cargo update`.
- Source of truth model: local `S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf`.

## No-MTP guard (P0-2)

- CLI/runtime: do not expose or enable MTP/speculative flags for Qwen4 path.
- Tests/docs: any Qwen4 run example must omit MTP; grep guard for `draft-mtp`/`mtp` decode flags in GSV/rusty-engine Qwen4 scripts.
- Oracle smoke: load/infer without MTP only.
- Performance work allowed only via non-MTP methods (paging/cache/4-bit kernels/scheduling).

## Current evidence (facts)

- Routed MoE experts are **Q4_K** (`blk.0.ffn_{gate,up,down}_exps.weight`, ggml_type=12). Shared expert is Q8_0; router F32 (dtype evidence 2026-12-08).
- Versus FFN numerics PASS L0-L39 (routed real mesh + mesh-shexp), no quality claim.
- llama-rs b12969 wiring compiles/tests 43/0; Qwen4 load reached tensor mapping but OOM on 7.4GB node (18.1GB CPU_REPACK). Full oracle needs RAM-safe node.
- Mirror/pack streaming exists (LOAD-0..6, expert-major pack, chunk/range reads).

## Target architecture (Rust/WASM)

```text
GGUF (Q4_K_M, local)
  -> Rust mirror/index/pack builder (GSV xtask/rusty-engine)
  -> L:/mirror packs (SSD-like, immutable source)
  -> Versus hub (Rust, GSV)
       -> paging/cache (hotset LRU, range reads, per-layer stream)
       -> scheduler (no MTP, prefill/decode, proof-gated)
       -> Wi-Fi mesh (HTTP/WS)
            -> WebGPU/WASM workers (browser/phone/PC)
            -> CPU workers (fallback)
  -> Rusty engine block graph (Rust)
       -> token/logits/output
```

## Capability map (borrowed by research; implement in Rust/WASM)

| Source engine | Capability to borrow | GSV/Rusty adaptation | MTP |
|---|---|---|---|
| llama.cpp | mmap/lazy GGUF, tensor metadata, `--no-mmap`/lazy, MoE expert offload/cache | Rust range-read/mmap-like paging from mirror packs; no draft | no |
| llama.cpp ggml | Q4_K dequant/matmul kernels | existing Rust/WASM Q4_K path; keep routed experts 4-bit | no |
| vLLM | paged scheduling idea for KV/block memory | KV block allocator in Rust (future, post-graph) | no |
| SGLang | scheduler/runtime separation | hub scheduler vs worker kernels split | no |
| WebLLM/MLC | WebGPU+WASM browser runtime model | Versus WASM kernels + browser worker protocol | no |
| TensorRT-LLM/FasterTransformer | fused kernels concept only | Rust/WASM fused ops later; correctness first | no |
| llama-rs (local) | oracle/reference runtime | RAM-safe oracle dumps for R4/R5 only | no |

## Phases (tickets)

### P0 Contract (now)
- **P0-1** 4-bit contract: routed experts Q4_K required; decide shexp (Q8_0 keep or requant-to-4-bit) with owner. (dtype evidence: routed Q4_K, shexp Q8_0, router F32, PLE ggml_type20).
- **P0-2** No-MTP guard: docs/tests/CLI flags reject/avoid MTP path. **DONE (8e5e1dc).**
- **P0-3** Mirror source-of-truth manifest: Qwen4 GGUF + pack hashes + dtype evidence.

### P1 Versus 4-bit MoE data plane (Rust)
- **P1-1** Expert-major Q4_K-only routed pack builder (gate/up/down Q4_K). Shexp handled per P0-1.
- **P1-1b DONE** Routed expert inventory: 40 layers × 3 = 120 routed tensors, all Q4_K; 120 shexp Q8_0.
- **P1-1c/d DONE** Q4_K routed expert packs built on mirror: `L:/gsv_mirror/models/gsv-versus-ai/qwen4-expert-pack/` layers L00-L39, 40/40 manifests+packs, 256 experts/layer, 452984832 bytes/layer, gate_type=12(Q4_K). No MTP. L: 13G free.
- **P1-3 DONE (canary)** `moe-forward` on rebuilt pack PASS (2026-12-08, no MTP, numerics only): L0 `9.167e-11`; sampled L1 `7.978e-11`, L10 `8.330e-11`, L20 `5.713e-11`, L30 `1.148e-10`, L39 `1.122e-10` (all ok).
- **P1-3c IN PROGRESS** full 40/40 sweep running (remaining layers 2-9,11-19,21-29,31-38) on live mesh.
- **P1-2** SSD-like paging: range-read windows, hotset LRU, per-layer stream, resident budget.
- **P1-3** Proof-gated numerics canary per layer (routed experts only) on Wi-Fi mesh.

### P2 WASM/WebGPU hybrid cluster
- **P2-1** WASM Q4_K matmul kernel parity (routed experts) + JS glue minimization.
- **P2-2** Worker protocol: capability/dtype/proof/latency, chunk fetch from mirror, no MTP.
- **P2-3** Hybrid scheduler: CPU fallback, GPU preferred, partial distributed layers.

### P3 Rusty engine full Qwen4 block graph
- **P3-1** HC mix/combine wiring (real layout) with canaries.
- **P3-2** GDN/SSM/linear-attn path (qkv_gate split, conv/state, beta/alpha/dt/a, out/norm).
- **P3-3** PLE/per-layer embeddings + final norm/lm_head.
- **P3-4** Tokenizer/chat-template/decode loop (no MTP), RAM-safe oracle parity.

### P4 Manipulation (LoRA/NanoJev, no-MTP, 4-bit MoE)
- **P4-M0** Manifest/spec only: manipulation contract (no weight mutation). **IN PROGRESS.**
- **P4-M1** Activation steering hook (runtime, reversible, no file mutation), fixed-prompt A/B evidence.
- **P4-M2** Routed-expert LoRA sidecar (Q4_K base immutable; delta in f32 at dequant/matmul boundary; Rust/WASM).
- **P4-M3** NanoJev/WSP tiny weight patch only with frozen battery + rollback + hash manifest (owner gate before apply).

### P5 End-to-end (gated)
- **P5-1** RAM-safe node oracle dumps.
- **P5-2** Deterministic parity tests (selected layers/tokens).
- **P5-3** Only after evidence: end-to-end run claim (still no G13 unless owner gate passed).

## Immediate next (this node, safe)

1. Record P0-1 dtype evidence (done for blk0 routed/shexp/router/embed/output/PLE).
2. P0-2 no-MTP guard note (done).
3. P4-M0 manipulation contract/spec (LoRA sidecar + NanoJev/WSP discipline, no weight mutation).
4. P1-1 pack spec for Q4_K routed experts from existing GGUF metadata (no 20GB load).
5. Continue P3 non-oracle structural canaries (qkv_gate/SSM/HC) using local GGUF reads.

## Risks

- 7.4GB node cannot load full 20GB model (oracle smoke blocked).
- Shared expert Q8_0 conflicts with literal "4-bit MoE only" unless scoped.
- Qwen4 hybrid graph is larger than MoE FFN: GDN/SSM/HC/PLE required.
- Wi-Fi/WebGPU variability: needs proof-gated scheduling and chunk retries.
