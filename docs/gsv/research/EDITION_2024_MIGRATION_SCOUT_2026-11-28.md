# Edition 2024 migration scouting — 2026-11-28

**Status:** scouting only. **No `Cargo.toml` edition edits**, no code migration,
no owner go yet. Source: [`RUST_1_100_WASM_STANDARDS_AUDIT_2026-11-28.md`](RUST_1_100_WASM_STANDARDS_AUDIT_2026-11-28.md) §2 item 6,
ticket `t-1795876932081609700` (ECO-9.10). Rust 1.100 is installed; edition 2024
has been stable since 1.85 (2025-02-20).

## 1. Current state (read-only inventory)

| Edition 2024 already (3) | Edition 2021 (11 Rust trees) |
|---|---|
| `rebook`, `ORR_DESKTOP`, `adoreble_wifi` | `GSV` (host), `poolAI`, `LinFS`, `telenetis`, `llama-rs`, `omniroute`, `rusty-engine`, `GSV-WGPU`, `sport-forcast`, `CoreBoard_Labs_shop`, `mesh-node` |

`freebeat.ai` and `platinoff-profile` are git-only trees with no Cargo manifest —
no migration applies. Three repos already prove the toolchain/CI can build 2024
editions, so this is a per-product chore, not a platform blocker.

## 2. What to check per product (not a claim that all apply)

1. **`impl Trait` lifetime capture** — in 2024 RPIT captures all in-scope
   lifetimes. Search for `impl Iterator`/`impl Future` return types that borrow
   inputs; add explicit `+ 'a` where needed.
2. **`unsafe_op_in_unsafe_fn`** is warn-by-default in 2024. `GSV::wgpu_dequant`,
   `rusty-engine::kernel`, `mesh-wasm` and `llama-rs` FFI shims have `unsafe`
   functions — add explicit `unsafe {}` blocks or document an `allow` per site.
3. **`gen` becomes a reserved keyword**. Grep for identifiers named `gen`
   (generators, `gen()` helpers) before bumping.
4. **`if let` / `match` temporary scope** and `format_args!` capture rules can
   change borrow lifetimes; run the full test suite, do not rely on `cargo check`.
5. **Never-type fallback** was already changed globally in Rust 1.100 across
   editions, so it is *not* a new edition-2024 delta for this wave (see ECO-9.5a).
6. **`cargo fix --edition --allow-dirty --allow-staged`** is the recommended
   first pass, followed by manual review of every diff — never accept it blindly
   in the host tree.

## 3. Proposed one-repo-per-band order (owner decision required before execution)

| Band order | Product | Rationale / risk |
|---|---|---|
| 1 | `sport-forcast` | Small crate, 39 tests, no FFI — cheapest proof |
| 2 | `LinFS` | 9-crate workspace, just had Cargo lint cleanup; no live listener |
| 3 | `CoreBoard_Labs_shop` | Single crate, no wasm/FFI |
| 4 | `telenetis` | Small, but has vendored wasm runtime — check JS glue |
| 5 | `mesh-node` | aarch64/Pi build path; verify Pi toolchain before bump |
| 6 | `rusty-engine` | Large lib with SIMD intrinsics + `unsafe` kernels; needs full gate |
| 7 | `poolAI` | Huge workspace + wasm crate; CI authoritative (no local `test-ci`) |
| 8 | `omniroute` | Node-primary + `wasm-bindgen =0.2.108`; wasm CI from ECO-9.9b helps |
| 9 | `GSV-WGPU` | No remote — local commit only, owner gate for push |
| 10 | `llama-rs` | FFI/bindgen-heavy; MSRV/Pi considerations |
| 11 | `GSV` (host) | Last: largest tree, live `target/live` listener; never kill it before tests |

Each band = one ticket, one repo, one commit with `Gsv-* trailers`, push where
allowed, gates: `cargo fmt --all --check`, `cargo clippy --all-targets -D warnings`,
`cargo test` exit 0, `loc-audit --stretch-96`, `cargo xtask sync`. No migration
band may be claimed until the owner approves this order.

## 4. Boundaries

This document does not migrate anything. Toolchain exact-pin policy (ECO-9.4) and
Binaryen/wasm-opt (ECO-9.7) remain owner-gated separately. No quality claim, no
model run, no image→answer claim (G13 blocked).
