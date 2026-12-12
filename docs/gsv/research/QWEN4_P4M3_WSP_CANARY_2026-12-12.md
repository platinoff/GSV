# Qwen4 P4-M3 WSP canary: frozen battery + hash manifest + rollback

**Date:** 2026-12-12
**Plan:** `docs/superpowers/plans/2026-12-08-qwen4-4bit-moe-versus-rust-wasm-plan.md` (P4-M3)
**Contract:** `QWEN4_MANIPULATION_CONTRACT_M0_2026-12-08.md` (M3 discipline)
**Owner go:** 2026-12-12 (explicit, in-session)

## Hypothesis

A single-block WSP patch on one routed-expert tensor (the only allowed
manipulation surface, Q4_K) is applied through the block-bitmap lane, leaves the
frozen greedy anchors unchanged, and rolls back cleanly: the base model file is
never modified and the patched copy is deleted after measurement.

This is the **canary control** patch (one block, explicit tensor + index), not a
NanoJev-proposed weight fix: there is no Qwen4 hypothesis with evidence yet, and
no quality claim is made.

## Patch

| Field | Value |
|---|---|
| Tensor | `blk.0.ffn_gate_exps.weight` (Q4_K, 256 experts) |
| Block | `0` (144 bytes, 256 elements) |
| Base block sha256 | `c23dcadb7043eafa62b98bb9fe117fbe2913a025affc7c5fd20ec60b9f5902b8` |
| Replacement | all-zero block (canary control) |
| Patched block sha256 | `81c611f35bff79491538b2f7cf201c7597a661a5c549633541c62bdc8af1613f` |
| WSP pack (`zero.wsp`) sha256 | `f8a385db231ab48daed003aaace57cb17b45d11ef15a0b44dff767c30fce0a9d` |

## Hash manifest

| Artifact | Size | sha256 |
|---|---|---|
| Base `Qwen4-…-00002-of-00003.gguf` | 27 989 660 224 | `5adee87dac6970b651dae0221d822f8ffbe99f3dbd49b9f654c750ae091a0634` |
| Patched shard 2 copy | 27 989 660 224 | `ba7bb994408421bb1217164f01a5f699b5db2c022c2ea893ee0fe7ec441bac84` |

Base hash is the recorded mirror-manifest value
(`QWEN4_MIRROR_MANIFEST_2026-12-12.md`); the patched hash was measured. Staging
took 1 m 29 s (streaming splice, `rusty patch-stage`).

## Frozen battery + result

Battery: deterministic greedy probes, frozen against the oracle-verified anchors
(`tests/qwen4_parity.rs`, rusty-engine HEAD `97430f2`/`1a9ff3c`). Base column =
frozen anchor values; patched column = measured on the patched copy.

| Probe | Prompt | Base (frozen) | Patched (measured) |
|---|---|---|---|
| france-1 | `The capital of France is` (ids `[760, 6511, 314, 9338, 369]`), 1 token | next=`11751`, top5=`[11751, 3750, 1259, 31586, 7201]`, top1 score 16.746 | next=`11751`, top5 identical, top1 score 16.748 |
| math-1 | `2+2=` (ids `[17, 10, 17, 28]`), 2 tokens | ids `[20, 364, 2663, …]` (8-token anchor) | ids `[20, 364]` |

Both anchors are unchanged in rank order; only the logit magnitude moved by
~2e-3 on top1. The single-block perturbation is bounded and does not flip any
greedy choice.

## Rollback

- Command: `rm -rf S:/rust/GSV/target/live/qwen4_p4m3/patched`
- The base shard is opened read-only by `stage_patch`; only the destination copy
  is written. After rollback S: returned from 11 GB to 37 GB free and the base
  sha256 is unchanged by construction (never opened for write).
- Instant rollback surface: drop the WSP pack → base bytes.

## Boundary

Numerics-only. No G13, no quality/image→answer claim, no MTP. A real (non-canary)
NanoJev/WSP patch still requires a concrete hypothesis with evidence before it
is minted.
