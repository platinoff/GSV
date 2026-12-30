//! Rattle/Blood proof prototype: a pure, I/O-free shard planner with a
//! formally stated contract (`requires`/`ensures`) and a Kani harness.
//!
//! Prototype band per `docs/gsv/RATTLE_BLOOD_PROOF_PROTOTYPE_2026-12-28.md`:
//! pure function without I/O, specification with requires/ensures and
//! invariants, Kani harness first (bounded proof), Verus only if an
//! unbounded proof is needed later. Normal `cargo test` property checks
//! run on every platform (Kani prebuilt bundles are Linux/macOS only).
//!
//! The function mirrors the planner needed by the wgpu shard / pool lease
//! lanes: split a work range `0..total` into balanced contiguous shards.

/// Number of non-empty shards actually produced for `total` items.
///
/// Contract: `total >= 1`, `shards >= 1`; `1 <= result <= min(shards, total)`.
pub fn effective_shards(total: u32, shards: u32) -> u32 {
    debug_assert!(total >= 1);
    debug_assert!(shards >= 1);
    shards.min(total)
}

/// Bounds `[start, end)` of shard `index` for `total` items split into
/// `min(shards, total)` balanced contiguous shards.
///
/// Requires:
/// - `total >= 1`
/// - `shards >= 1`
/// - `index < effective_shards(total, shards)`
///
/// Ensures:
/// - `start < end <= total`
/// - `index == 0` implies `start == 0`
/// - `index + 1 == effective_shards(total, shards)` implies `end == total`
/// - adjacent shards are contiguous: `end(index) == start(index + 1)`
/// - every shard length differs by at most one (`total / effective` or +1)
#[cfg_attr(kani, kani::requires(total >= 1))]
#[cfg_attr(kani, kani::requires(shards >= 1))]
#[cfg_attr(kani, kani::requires(index < effective_shards(total, shards)))]
#[cfg_attr(kani, kani::ensures(|result: &(u32, u32)| {
    let (start, end) = *result;
    start < end && end <= total
}))]
pub fn shard_bounds(total: u32, shards: u32, index: u32) -> (u32, u32) {
    let eff = effective_shards(total, shards);
    assert!(index < eff, "shard index out of range");
    // u64 math keeps the intermediate product inside u64 for any u32 input.
    let start = ((total as u64 * index as u64) / eff as u64) as u32;
    let end = ((total as u64 * (index as u64 + 1)) / eff as u64) as u32;
    (start, end)
}

/// Full partition of `0..total` into balanced contiguous shards.
///
/// Requires: `total >= 1`, `shards >= 1`.
/// Ensures: every returned range is non-empty, ranges are contiguous from 0
/// to `total`, and the count is `effective_shards(total, shards)`.
pub fn plan_ranges(total: u32, shards: u32) -> Vec<(u32, u32)> {
    let eff = effective_shards(total, shards);
    (0..eff).map(|i| shard_bounds(total, shards, i)).collect()
}

/// Kani bounded proof (prebuilt bundles: Linux/macOS x86_64/aarch64; on the
/// Windows owner box run through WSL/VM or build Kani from source).
#[cfg(kani)]
mod kani_proofs {
    use super::*;

    #[kani::proof]
    fn shard_bounds_is_a_balanced_contiguous_partition() {
        let total: u32 = kani::any();
        let shards: u32 = kani::any();
        let index: u32 = kani::any();
        kani::assume(total >= 1 && total <= 8);
        kani::assume(shards >= 1 && shards <= 8);
        let eff = effective_shards(total, shards);
        kani::assume(index < eff);

        let (start, end) = shard_bounds(total, shards, index);
        assert!(start < end);
        assert!(end <= total);
        if index == 0 {
            assert!(start == 0);
        }
        if index + 1 == eff {
            assert!(end == total);
        } else {
            let (next_start, _) = shard_bounds(total, shards, index + 1);
            assert!(end == next_start);
        }
        // Balance invariant: every shard length is floor or ceil of total/eff.
        let len = end - start;
        let lo = total / eff;
        let hi = lo + u32::from(total % eff != 0);
        assert!(len == lo || len == hi);
    }
}
