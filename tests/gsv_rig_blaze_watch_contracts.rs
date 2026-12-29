//! T14 Rig/Blaze watch contracts.
//!
//! RS27-5 (owner gate, decided 2026-12-21) keeps Rig and Blaze at
//! **defer**: no Rig dependency in the hub, no Blaze install, no CI
//! flip. T14 is a watch ticket only — it records the upstream state
//! and the re-open triggers, it does not adopt anything. These tests
//! pin that stance so neither tool can slip in as a dependency or a
//! toolchain default without its own owner-gated band.

mod common;

/// Rig stays out of the hub: no `rig`/`rig-*` dependency line in
/// `Cargo.toml` and no `rig`/`rig-*` package in `Cargo.lock`. The
/// only Rig in the ecosystem is the poolAI sandbox (`=0.47.2`, no
/// production wiring); adopting it here needs the RS27-3 owner gate
/// after Rig leaves pre-1.0 churn.
#[test]
fn rig_not_a_hub_dependency_t14() {
    let root = common::kit_root();
    let toml = std::fs::read_to_string(root.join("Cargo.toml")).expect("Cargo.toml");
    for line in toml.lines() {
        let key = line.split('=').next().unwrap_or("").trim();
        assert!(
            key != "rig" && !key.starts_with("rig-") && !key.starts_with("rig_"),
            "rig must not be a hub dependency while RS27-5 defer stands (T14): {line}"
        );
    }
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).expect("Cargo.lock");
    for pkg in lock.split("[[package]]") {
        let Some(name) = pkg.lines().find_map(|l| {
            l.strip_prefix("name = \"")
                .and_then(|r| r.strip_suffix('"'))
        }) else {
            continue;
        };
        assert!(
            name != "rig" && !name.starts_with("rig-"),
            "{name} in Cargo.lock breaks the RS27-5 Rig defer (T14)"
        );
    }
}

/// Blaze stays uninstalled: no `blaze` package in `Cargo.lock` and
/// the toolchain pin keeps floating on stable-gnu (Blaze builds
/// with its own nightly whatever the project pins, so a Blaze flip
/// would silently replace the owner's toolchain — RS27-4 stays
/// owner-gated, and Windows has no Blaze artifact yet).
#[test]
fn blaze_not_installed_or_pinned_t14() {
    let root = common::kit_root();
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).expect("Cargo.lock");
    for pkg in lock.split("[[package]]") {
        let Some(name) = pkg.lines().find_map(|l| {
            l.strip_prefix("name = \"")
                .and_then(|r| r.strip_suffix('"'))
        }) else {
            continue;
        };
        assert!(
            name != "blaze" && !name.starts_with("blaze-"),
            "{name} in Cargo.lock breaks the RS27-5 Blaze defer (T14)"
        );
    }
    let toolchain =
        std::fs::read_to_string(root.join("rust-toolchain.toml")).expect("rust-toolchain.toml");
    assert!(
        !toolchain.to_lowercase().contains("blaze"),
        "rust-toolchain.toml must not reference Blaze while RS27-4 is owner-gated (T14)"
    );
}

/// The watch record itself: the standards doc keeps the RS27-5
/// defer verdicts and the T14 re-open triggers, so the next watch
/// band re-reads upstream against named conditions instead of
/// re-arguing the decision.
#[test]
fn rig_blaze_watch_record_t14() {
    let root = common::kit_root();
    let standards = std::fs::read_to_string(root.join("docs/gsv/GSV_RUST_STANDARDS_2027.md"))
        .expect("GSV_RUST_STANDARDS_2027.md");
    for marker in [
        "T14 watch re-read 2026-12-28",
        "Rig | **defer**",
        "Blaze | **defer/blocked**",
        "0.48.0-rc.3",
        "0.20261222.2",
        "Windows artifact",
    ] {
        assert!(
            standards.contains(marker),
            "standards doc must keep the T14 watch marker: {marker}"
        );
    }
}
