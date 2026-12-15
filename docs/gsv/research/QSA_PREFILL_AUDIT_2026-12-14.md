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

## Patch (applied 2026-12-15, local only)

`qwen4exp::visible_cells` compacts the mask once; both loops iterate the row list and the
value loop is swapped (each selected K/V row read once). Committed in rusty-engine
**`675b748`** plus **`3ceebe4`** and **pushed 2026-12-15** with explicit owner go
(`origin/main` = `3ceebe4`, clean). Unit tests
`visible_cells_is_the_ascending_row_list` and `row_list_matches_the_mask_scan_bitwise` (on a
real 22-cell selection the row-list softmax + value sum is bit-identical to the mask scan);
fmt, clippy `-D warnings`, all lib tests and the full `cargo test` are green. Bit-identity is
proved on the synthetic selection, not yet on the full model (see below).

The original sketch:

```rust
let selected: Vec<usize> = (0..n_cells).filter(|&t| cell_mask[t]).collect();
```

- score loop → `for &tpos in &selected { … }`, `scores` of `selected.len()`.
- softmax over `scores` (same values, same ascending order).
- value loop → `for &tpos in &selected { let e = exps[j]; for i in 0..256 { … } }` (swap the
  loops so each selected K/V row is read once).

Numerics: mathematically identical (masked exp = 0); iterating `selected` in ascending order
preserves the accumulation order. Expected win is not the dot product (already skipped) but
the removed per-cell mask branches, the full-length softmax vector, and better cache
locality in the value pass.

## Secondary finding (not a bottleneck by itself)

`qsa_cell_mask` sorts **all** completed blocks for every token and every full-attention layer
(`src/qwen4exp.rs:646-652`), and the indexer re-scores every block per token. That is
`O(n² log n)` over the prompt, but the measured ES-3-d wall (17 985 s) and I/O (9.77 TB) are
dominated by weight streaming, so an incremental top-k is only worth it after the gather fix
is measured.

## A/B results (2026-12-15)

### 2.5k tokens

Prompt: first 14 300 bytes of the ES-3-d prompt = **2498 tokens** (over the 2048-cell budget,
so 3.23 % of cells are hidden). Arms: baseline **`b7d9c46`** (mask scan) vs HEAD
**`3ceebe4`** (row list), both release builds from the same tree, same env
(`RUSTY_BATCH_PREFILL=1`, `RUSTY_IO_STATS=1`, `RUSTY_QSA_STATS=1`, state cache off), one
run per arm, sequential, hub up before and after (200/200).

| arm | wall s | I/O read | I/O wait s | QSA kept |
|---|---|---|---|---|
| baseline `b7d9c46` | 3754 | 2 799 619 664 896 B | 1135.3 | 30 204 510 / 31 212 510 (96.77 %) |
| head `3ceebe4` | 3279 | 2 799 619 664 896 B | 1074.5 | 30 204 510 / 31 212 510 (96.77 %) |

- Greedy continuation (`.out`, 14 439 B) and prompt token ids are **bit-identical** on the
  full model, not only on the synthetic selection. Expert cache identical (hits=0,
  misses=799 360); stderr differs only in the I/O wait line.
- I/O wait −60.8 s (−5.4 %), wall −475 s (−12.7 %), single run per arm.

### 8.7k tokens (the full ES-3-d prompt)

Same arms, env and binaries; the 8720-token prompt (58.5 % of cells hidden).

| arm | wall s | I/O read | I/O wait s | QSA kept |
|---|---|---|---|---|
| baseline `b7d9c46` | 15 948 | 9 767 528 555 008 B | 3741.7 | 157 724 400 / 380 235 600 (41.48 %) |
| head `3ceebe4` | 13 142 | 9 767 528 555 008 B | 3788.9 | 157 724 400 / 380 235 600 (41.48 %) |

- Greedy continuation (`.out`, 50 120 B), prompt token ids (8720) and expert cache
  (hits=0, misses=2 790 400) are **bit-identical**; stderr differs only in the I/O wait line.
- wall **−2806 s (−17.6 %)** while I/O wait was **+47 s**: the delta sits in the non-I/O
  part (the per-cell mask branches, the full-length softmax and the value loop), which is
  what the patch removes. Single run per arm.

Caveat: the direction is consistent at both lengths (−12.7 % at 2.5k, −17.6 % at 8.7k) and
the outputs are bit-identical, but with one run per arm the wall figures carry
machine-load noise and are not a repeated benchmark. The historical ES-3-d run (17 985 s,
2026-12-13) was slower than today's baseline (15 948 s) because other work ran in
parallel, so only the same-day pair above is comparable.
