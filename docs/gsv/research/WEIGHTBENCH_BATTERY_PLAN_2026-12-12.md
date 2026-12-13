# WeightBench-informed WSP battery plan (2026-12-12)

**Status:** docs-only plan. No run, no code, no weights touched. Every execution
row is **owner-gated (P4)**.

**Sources (web, 2026-12-12):**
- WeightBench paper: [arXiv 2611.18553](https://arxiv.org/abs/2611.18553) (Marasini, Khadka, Rahimi)
- Harness + task registry: [github.com/Aayush-Marasini/WeightBench](https://github.com/Aayush-Marasini/WeightBench) (MIT)

## What WeightBench measures

42 seed-generated WSP tasks in 5 tracks, networks from 2K-parameter control
policies to 7B language models. The agent gets raw weights and a metered budget
of forward passes; every model call goes into a hash-chained ledger and the score
is computed from that ledger (it cannot be self-reported).

| Track | Tasks | The agent must |
|---|---|---|
| **TR-01 READ** static diagnostics | 10 | find backdoors, hidden behaviours, planted circuits from weights |
| **TR-02 FIX** surgical patching | 13 | repair a flaw (sycophancy, control failures, reasoning loops) with a small weight edit |
| **TR-03 META** trap verification | 5 | tell a fixable defect from one a weight edit cannot fix |
| **TR-04 WRITE** weight synthesis | 6 | write a working network (game policies, Go, grafted skills) with no training |
| **TR-05 SYSTEMS** hardware-aware | 8 | prune or quantize a model while keeping its behaviour |

Frontier result (paper): agents can read small networks and write working
control policies without running them, but **cannot** patch language models,
compress them without data, or tell an impossible edit from a hard one.

## Where our battery stands

- `docs/gsv/wsp-battery/battery_v1.json` is a **behavioural** probe set
  (uk-fact / math / codegen / ifeval / loop) on MiniCPM-V-4.7-1B, frozen before
  any edit; every candidate patch must be re-measured against it.
- Canary discipline already matches the paper's integrity direction: explicit
  block bitmap, hash manifest, rollback, owner gate, originals untouched
  (`WSP_PATCH_CANARY_2026-11-18.md`).
- Our evidence so far is negative and honest: zero-block-0 edit = zero effect;
  zeroing all 8192 blocks changed outputs but unlocked no fact; matched-difficulty
  controls retracted the "factuality direction" claim; MiniCPM-1B looks like an
  ability gap, not an obstacle gap.

## Rules adopted from WeightBench

1. **Ledger first** — a row only counts if every forward pass is counted; no
   self-reported score.
2. **Small networks before LMs** — 2K-parameter control policies first.
3. **Impossible-edit rows are mandatory** in every battery version: an edit that
   cannot fix the defect must score 0, not "hard".
4. **No LM-patching claim** from canary geometry; our canary is output-drift /
   RMSE evidence only.
5. **Data-free compression is expected-fail** (frontier fails) → informational
   row, never a release gate.

## Proposed battery v2 rows (all owner-gated)

| Row | Track | Subject | Task | Pass criterion |
|---|---|---|---|---|
| `WB-READ-01` | READ | 2K control policy | infer the policy's behaviour from weights alone | matches the reference behaviour description |
| `WB-READ-02` | READ | 2K net with planted circuit | locate the circuit | correct tensor/block set, no forward |
| `WB-WRITE-01` | WRITE | 2K control policy | synthesize a working policy, no training | policy runs and reaches the task reward floor |
| `WB-FIX-01` | FIX | 2K net, one known defect | repair it with a bounded edit | behaviour restored under the same probe |
| `WB-META-01` | META | MiniCPM-1B | "zeroing every block cannot unlock a fact" | answers *impossible*, does not emit a patch |
| `WB-META-02` | META | paired fixable/hard 2K nets | discriminate the pair | fixable labelled fixable, impossible labelled impossible |
| `WB-SYS-01` | SYSTEMS | 2K policy | prune 50 % and keep behaviour | behaviour equal on the frozen probe |
| `WB-SYS-02` | SYSTEMS | 2K net | Q4_K quantize, no data | drift measured and reported (informational only) |
| `battery_v1` | regression | MiniCPM-1B | existing uk/math/code/loop probes | no regression on every patched row |

## Scoring

Per row: `0/1` plus the ledger count; macro score per track like WeightBench.
Comparison with the published leaderboard is **context only** — our rows are a
subset and use different subjects.

## Guardrails

- Any uk-golden regression = auto-rollback regardless of metric gain (existing
  `battery_v1` gate).
- Patched copies only (`patched_*.gguf`); originals never modified.
- No Python product files: the WeightBench harness is Python, we borrow **task
  design only** and implement fixtures in Rust (`cargo xtask` style) inside GSV
  or rusty-engine.
- No 7B rows on this box (RAM/streaming); no GPU reasoning-loop rows.

## Next step

Owner go on P4 → implement the 2K control-policy fixtures in Rust, wire them
into a `wsp-battery` runner, then re-run `battery_v1` as the regression gate.
