# Strata design review (ES-3, read-only)

**Status:** done · **Date:** 2026-12-13 · **Ticket:** `t-1797127074120586900`
**Sources (fetched 2026-12-13):**
[Strata repo](https://github.com/Niko1221/Strata) (README, `AGENTS.md`, `docs/HOW_IT_WORKS.md`) ·
[Atomic Chat overview](https://atomic.chat/blog/guides/strata-llm-inference-engine).

**Boundary:** zero code, zero copied files. Strata is MIT; only design ideas are compared,
to be re-implemented in Rust if adopted. No quality claim, no G13.

## 1. What Struts is

MIT local inference engine for large MoE models on consumer PCs (released 2026-09-24,
~62k stars). It supports a small set of model families with dedicated engines
(Qwen4-35B-A3B among them), splits MoE work across GPU / RAM / SSD, and ships
OpenAI/Anthropic-compatible APIs plus an MCP server. Its documented minimum (≥12 GB VRAM,
64 GB RAM) means **we cannot run it on this box**; this review compares mechanisms only.

## 2. Mechanism-by-mechanism comparison

| # | Strata mechanism | Our analog | Verdict | Why |
|---|------------------|------------|---------|-----|
| 1 | **VRAM expert cache** that adapts to the conversation; attention/mixers, routers, shared experts, head, MTP draft, KV stay resident | Hub has no GPU; mesh phones run WebGPU. `HotExpertSet` (LRU + watermark, Gini routing stats) in GSV, `ExpertCache` per layer (LFU + Belady next-use, pinning, prefetch) in rusty-engine | **Adapt** | Our P3-6x cache gain was inside run noise; any retry needs a stricter A/B design. Adaptive placement itself is already covered by planned **ES-7** (post-prefill routing histogram), not a new ticket. |
| 2 | **All experts pinned in RAM**; the CPU computes non-resident experts in place, concurrently with the GPU | Hub streams a 33 GB model on a 7.4 GiB box; LOAD-4 runs experts in parallel (Semaphore 2); phones take mesh shards | **Reject pin-all / adopt overlap** | Pin-all cannot fit here by design. The overlap idea (CPU compute while another engine works) maps to prefetch/read-ahead, see #5. |
| 3 | **SSD n-gram lookup table** (28.8 GB), a few rows per token through the OS cache | PLE n-gram embedding rows read per token from the GGUF on disk; expert pack on `L:` | **Already aligned** | Same pattern (small per-token row reads, OS page cache as the buffer). No action. |
| 4 | Expert cache **learns while you chat** | Per-layer LFU+LRU online, plus Belady when a next-use trace exists | **Adapt (no new work)** | Our offline/next-use eviction is already stronger than plain online LFU where traces exist; online adaptation stays as the fallback. |
| 5 | **Next-layer experts stream over PCIe while the current layer's attention runs** | `should_prefetch`/`prefetch_policy` + `HotExpertSet` watermark, `ExpertCache::prefetch`, LOAD-4 parallel experts — but `qwen4-greedy` reads an expert only after the layer's attention finishes | **Adopt** | Pure overlap, no numerics change. Candidate **ES-3-b**: read-ahead of the next layer's predicted hot experts while the current layer computes; A/B on wall + I/O, abort below 5 % gain. |
| 6 | **Speculative decode**: MTP drafts ≤3, prompt lookup ≤5, only where measured acceptance pays | MTP band owner-gated; no prompt lookup | **Defer** | Already queued as **ES-6** (EAGLE-4 vs MTP feasibility). Prompt lookup is a note for that ticket, not a separate band. |
| 7 | **Conversation KV reuse** (only new tokens are read) | Serve slot prompt cache (`prompt_cache_matches_live_prefix`) covers serve; the `qwen4-greedy` CLI re-prefills every run | **Adopt for the CLI** | Candidate **ES-3-c**: prompt-prefix KV reuse in `qwen4-greedy` (same proof as slot cache: bit-exact continuation after restore). |
| 8 | Long texts read in pieces up to **8192 tokens** (batched prefill) | ES-1 batched dense prefill landed 2026-12-13; QSA >8k never run | **Adopt as a target** | Candidate **ES-3-d**: the QSA >8k measurement is now affordable; keep it as a measurement ticket, not a rewrite. |
| 9 | **MCP server** exposing launch/install steps as tools | GSV hub MCP is the control plane (products, tickets, xtask, settings); `rusty serve` has no own MCP | **No port** | Scope differs: Strata's MCP wraps its terminal setup; our hub already is the MCP surface and the product API stays HTTP. |
| 10 | **Expert skipping** and a faster routing mode (accuracy trade, later made optional) | Exact top-8 routing; G13 blocked, no quality claim | **Reject** | Quality is traded for speed and was measured by third parties as divergent answers. Our gate stays exact routing; no unmeasured quality claim. |
| 11 | Dedicated engine per model family | Generic GGUF path with per-architecture modules (`qwen4exp`, `qwen35`, `qwen35moe`, …) | **Reject specialization** | GGUF-first multi-arch is our design goal; a dedicated engine per family does not scale to the product set. |

## 3. Ticket candidates

- **ES-3-b** · rusty-engine · overlap expert read-ahead with current-layer compute in the
  streamed forward (bounded A/B; abort < 5 %). No numerics change.
- **ES-3-c** · rusty-engine · prompt-prefix KV reuse for the `qwen4-greedy` CLI (mirror the
  serve slot-cache proof: bit-exact continuation).
- **ES-3-d** · measurement · QSA >8k live run on the ES-1 batched prefill (record tok/s,
  kept-block ratio, peak RAM). Already in the GSV queue as "QSA >8k live-прогін".
- Covered elsewhere, no new row: adaptive placement → **ES-7**; drafter choice → **ES-6**.

## 4. Explicit non-goals

- Do not import Strata, ggml or any C++ code; Rust re-implementation only.
- Do not adopt expert skipping or any accuracy-trading switch.
- Do not attempt to run Strata on this box (64 GB RAM documented minimum).
- No default change to the expert cache without a stricter measurement design (P3-6x).
