# Qwen4 shexp/PLE 4-bit scope — owner decision brief (P0-1)

**Date:** 2026-12-12 · **Ticket:** `t-1797086878893460900`
**Status:** brief only — the decision stays owner-gated. No requant was run, no weights were touched.
**Decision (2026-12-12):** option **A** chosen after the owner delegated the pick ("обирай найлогічніше"):
keep shexp Q8_0, scope the 4-bit contract to routed MoE experts; PLE stays IQ4_NL.

## Why this is open

The 4-bit MoE contract says "4-bit MoE only". The local Qwen4-35B-A3B Q4_K_M ships:

| surface | shipped ggml type | is it "MoE routed"? |
|---|---|---|
| `blk.N.ffn_{gate,up,down}_exps.weight` (routed) | Q4_K (12) | yes |
| `blk.N.ffn_{gate,up,down}_shexp.weight` (shared) | Q8_0 (8) | no — dense shared path |
| `blk.N.ffn_gate_inp_shexp.weight` | F32 | no |
| `per_layer_token_embd` (PLE) | 20 (IQ4_NL class) | no |

So "4-bit MoE only" is already true for routed experts; the shared expert is the only
higher-precision MoE-adjacent surface, and PLE is already a 4-bit class format.

## Real size arithmetic (shipped shapes, no invented measurements)

Qwen4 shexp shapes: hidden `2048`, shared intermediate `512`; three tensors per layer =
`3 × 2048 × 512 = 3 145 728` values.

- **Q8_0** (34 B / 32 values): `3 145 728 / 32 × 34 = 3 342 336 B` per layer →
  **133 693 440 B (127.5 MiB)** over 40 layers.
- **Q4_K** (144 B / 256 values): `3 145 728 / 256 × 144 = 1 769 472 B` per layer →
  **70 778 880 B (67.5 MiB)** over 40 layers.
- **Difference: 62 914 560 B = 60 MiB total (1.5 MiB per layer).**

Context: one layer of the routed Q4_K pack is `452 984 832 B`, so the whole 40-layer
shexp saving is ~0.7 % of a single layer's routed pack. The routed experts are where the
memory and bandwidth go.

## Options

**A. Keep shexp Q8_0; scope the contract to routed MoE experts (recommended).**
Zero artifact work, GGUF source untouched, dense hot path keeps its precision.
The 4-bit claim stays honest if written as "routed MoE experts are 4-bit".

**B. Requantize shexp to Q4_K in a derived artifact.**
Saves 60 MiB total but needs a new full GGUF artifact (`llama-quantize` outside GSV,
source immutable, ~30 GB disk), owner go, and re-validation of every shexp canary.
Numeric risk lands on the dense shared path that is read every token.

**C. Hybrid wording.**
Keep Q8_0 and explicitly document shexp as a non-routed exception in the contract
(same bytes as A, more paper trail).

## Recommendation to the owner

**A** (or C for wording). The 60 MiB win does not justify a 30 GB derived artifact and a
re-validation sweep, and the source GGUF must stay immutable. PLE already ships as a
4-bit class format (IQ4_NL), so no PLE action is implied either.

## Boundaries

- No requant, no weight mutation, no MTP, no G13/quality claim.
- This brief does not decide: the owner picks A/B/C.
