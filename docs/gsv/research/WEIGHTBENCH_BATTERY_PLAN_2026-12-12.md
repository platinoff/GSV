# WeightBench-informed WSP battery plan (2026-12-12)

**Status:** docs-only plan. No run, no code, no weights touched. Every execution
row is **owner-gated (P4)**.

**Sources (web, 2026-12-12):**
- WeightBench paper: [arXiv 2611.18553](https://arxiv.org/abs/2611.18553) (Marasini, Khadka, Rahimi)
- Harness + task registry: [github.com/Aayush-Marasini/WeightBench](https://github.com/Aayush-Marasini/WeightBench) (MIT)

**Sources added 2026-12-14 (re-verified):**
- WeightCode: [arXiv 2611.25476](https://arxiv.org/abs/2611.25476) (v1 2026-11-19,
  v2 2026-11-26) · [Gen-Verse/WeightCode](https://github.com/Gen-Verse/WeightCode)
- Exploring Weight-Space Programming: [arXiv 2611.09382](https://arxiv.org/abs/2611.09382)
  (2026-11-06) · [wsp-scope.github.io](https://wsp-scope.github.io/)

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

## 2026-12-14 research update (WeightBench v2 played, three papers re-read)

**Where we are now:** `src/wsp_bench.rs` + `rusty wsp-battery` in rusty-engine
already play READ-01, FIX-01, META-01 and SYS-01 on the 1918-parameter MLP with a
hash-chained ledger, and `battery_v1` has a live baseline, `--compare` and a
patch canary (`docs/gsv/wsp-battery/battery_patch_canary_2026-12-14.md`).
Confirmed by the papers: our negative canary result is the normal state, not a
bug in our setup.

**What the papers add that we do not have yet:**

| Gap | Paper evidence | Proposed row / change |
|---|---|---|
| WRITE track | WeightBench TR-04: agents can synthesize working 2K policies; WeightCode installs new capabilities with weight programs (0→99.8% exact match, +8.84…17.62 ImageNet points) | `WB-WRITE-01`: synthesize a 2K bandit policy from the spec only, no training, reward floor on the frozen probe |
| Paired META | WeightBench TR-03: telling an impossible edit from a hard one is a separate skill, mostly open | `WB-META-02`: paired fixable/impossible nets; both must be labelled correctly |
| Structural edit cost | WeightBench score uses `u_edit` = min(L0 fraction, rank fraction), plus `D_col` collateral damage | ledger row records edited-param fraction and rank; a patch that exceeds its budget scores 0, not "hard" |
| Rerun discipline | WeightCode: the same program rerun on 5 independent ViTs keeps 83–110% of the gain; copied fixed edits gain nothing | when a second independent model exists, the same edit program must rerun and keep ≥50% of the gain |
| Held-out selection | Exploring WSP: 6/16 trajectories kept original weights; 9B Math +29.69 dev → −0.35 held-out | `battery_v1` stays mandatory before any edit is kept (already our rule) |

**Do not add:** 7B subjects, GPU reasoning-loop rows, data-free compression as a
release gate (WeightBench itself expects it to fail and we have no spare RAM).

**Реалізація 2026-12-15 (rusty-engine `b7d9c46`, локально, без push):**
`WB-WRITE-01` (`WriteFixture` — spec-only синтез політики, reference-конструкція доводить
розвʼязність, random fail) і `RowScore.edit_fraction` (L0-частка на кожному FIX-рядку,
включно з over-budget). `WB-META-02` уже був реалізований як `MetaFixture` (пара
fixable/impossible + sampled-search guard). `battery_v1` лишається обовʼязковим
held-out гейтом; rerun-рядок чекає другої незалежної моделі.

