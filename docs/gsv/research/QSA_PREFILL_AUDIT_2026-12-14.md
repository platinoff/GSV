# QSA prefill audit (2026-12-14)

**Ticket:** `t-1797256140004787600` · **Product:** rusty-engine (read-only audit; no code change)
**Question:** during `qwen4-greedy` prefill, do we gather the QSA-selected K/V rows per query
row, or scan the whole cell set with a boolean mask?

## Verdict: mask-scan, not gather

Code path: `S:/rust/rusty-engine/src/bin/rusty.rs`, per-token attention inside the layer
function (shared by the prompt pass and decode):

| Step | Lines | What it does |
|---|---|---|
| mask | 1864–1865 | `qsa_cell_mask(&idx_scores, 4, 2048, n_cells)` → `Vec<bool>` per layer per token |
| indexer scores | 1851–1862 | loop over every pooled block (4 cells), 4 heads, dot per block |
| QK scores | 1905–1917 | `for (tpos, entry) in kv_k[layer].iter().enumerate()`; if `!cell_mask[tpos]` push `-inf` and `continue`; else dot |
| softmax | 1918–1923 | exp over the **full-length** vector (all `-inf` masked cells become 0), sum, divide |
| value accumulate | 1924–1934 | `for i in 0..256 { for tpos in 0..kv_v.len() { if !cell_mask[tpos] { continue } … } }` |

So the dot product is skipped for hidden cells (compute is saved), but:

1. every head still **iterates all cells** twice (score + value),
2. the value loop re-checks the mask `256 × n_cells` times per head,
3. softmax allocates and normalises a full-length vector.

This is exactly the upstream pattern issue [#33836](https://github.com/ggml-org/llama.cpp/issues/33836)
(open, 2026-12-05) describes: "the sparse path requires … otherwise it scans all cache cells per
token". Upstream's row-list direction ([#33007](https://github.com/ggml-org/llama.cpp/pull/33007))
converts the mask to a compact index list once and attends only to those rows; community
measurements there report +27–67 % prompt reading at 32k–128k, break-even ≈12.5k KV.

## Proposed patch (owner-gated, not applied)

Inside the same layer/token scope, after `cell_mask`:

```rust
let selected: Vec<usize> = (0..n_cells).filter(|&t| cell_mask[t]).collect();
```

- score loop → `for &tpos in &selected { … }`, `scores` of `selected.len()`.
- softmax over `scores` (same values, same ascending order).
- value loop → `for &tpos in &selected { let e = exps[j]; for i in 0..256 { … } }` (swap the
  loops so each selected K/V row is read once).

Numerics: mathematically identical (masked exp = 0); iterating `selected` in ascending order
preserves the accumulation order, so the output should be bit-identical. Expected win is not
the dot product (already skipped) but the removed per-cell mask branches, the full-length
softmax vector, and better cache locality in the value pass.

## Secondary finding (not a bottleneck by itself)

`qsa_cell_mask` sorts **all** completed blocks for every token and every full-attention layer
(`src/qwen4exp.rs:646-652`), and the indexer re-scores every block per token. That is
`O(n² log n)` over the prompt, but the measured ES-3-d wall (17 985 s) and I/O (9.77 TB) are
dominated by weight streaming, so an incremental top-k is only worth it after the gather fix
is measured.

## Why no patch today

rusty-engine is `ahead 1` (`dab3f97`) with `QWEN4-OWNER-14` forbidding push; adding another
local commit would grow the owner's unpushed stack. The audit is the deliverable; the patch
needs an explicit owner go and a fresh measurement (same 8720-token prompt, A/B wall + I/O +
`max_err` on the greedy output).
