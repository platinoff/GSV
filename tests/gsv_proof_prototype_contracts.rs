//! Rattle/Blood proof prototype contracts (T3-adjacent band, 2026-12-29).
//!
//! These deterministic property checks run in normal `cargo test` on every
//! platform. The Kani harness in `src/proof_prototype.rs` (`#[cfg(kani)]`)
//! checks the same invariant symbolically where Kani bundles exist.

use gsv::proof_prototype::{effective_shards, plan_ranges, shard_bounds};

#[test]
fn shard_bounds_cover_and_balance_the_whole_range() {
    for total in 1u32..=64 {
        for shards in 1u32..=40 {
            let eff = effective_shards(total, shards);
            assert_eq!(eff, shards.min(total));
            assert!(eff >= 1);

            let ranges = plan_ranges(total, shards);
            assert_eq!(ranges.len() as u32, eff);

            let mut cursor = 0u32;
            let min_len = total / eff;
            let max_len = total.div_ceil(eff);
            for (i, &(start, end)) in ranges.iter().enumerate() {
                assert_eq!(
                    start, cursor,
                    "contiguous at shard {i} (total={total}, shards={shards})"
                );
                assert!(start < end, "non-empty shard {i}");
                assert!(end <= total, "in bounds at shard {i}");
                let len = end - start;
                assert!(
                    len >= min_len && len <= max_len,
                    "balanced shard {i}: {len}"
                );
                assert_eq!(shard_bounds(total, shards, i as u32), (start, end));
                cursor = end;
            }
            assert_eq!(cursor, total, "partition ends at total");
        }
    }
}

#[test]
fn single_shard_is_the_whole_range_and_singletons_are_unit_shards() {
    assert_eq!(effective_shards(1, 1), 1);
    assert_eq!(shard_bounds(1, 1, 0), (0, 1));
    assert_eq!(shard_bounds(1, 32, 0), (0, 1));
    assert_eq!(shard_bounds(7, 1, 0), (0, 7));
    assert_eq!(
        plan_ranges(5, 5),
        vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)]
    );
}
