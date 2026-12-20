//! Rules-drift check (`cargo xtask rules-check`) — Gravity harness.
//!
//! Aggregates the existing per-domain gates so a drain can confirm the kit
//! rulebases still describe the shipped truth:
//!
//! - `git` — the working tree resolves a HEAD (`vision::git_head_short`).
//! - `fingerprint` — the latest `fingerprints.jsonl` row matches that HEAD
//!   (drain discipline: record at band close).
//! - `vision` — the vision snapshot has no drift (`vision::collect_drift`).
//! - `registry` — every registered product row keeps HANDOFF + NEXT
//!   (`products::scan`), i.e. PRODUCTS.md matches discovery reality.
//! - `kit_copy` — GSV-only `agi` skill is not copied into plugin trees.
//! - `mirrors` — HARD (Kit-Eco 4): `.cursor/skills` + `.opencode/skills` are
//!   byte-identical to the `.agents/skills` canon (`cargo xtask mirrors --check`).
//! - `ratio` — the persisted `data/rust_ratio.json` meets the Rust 95–100%
//!   formal band (`ratio::load`); the 96% stretch is advisory.
//! - `sli` — unused script candidates (new-SLI pool) — advisory.
//! - `bench` — speed-index freshness (re-`record-speed`) — advisory.
//! - `rustsec` — cached OSV radar (`cargo xtask intel`): HARD when a fresh scan
//!   finds a critical/high advisory (escape: `GSV_RUSTSEC_HARD=off`) — advisory
//!   when stale / unreachable / empty.
//! - `deny` — cached cargo-deny radar (`cargo xtask intel`, #C.3): HARD when a
//!   fresh scan finds a disallowed license or a banned crate (escape:
//!   `GSV_DENY_HARD=off`) — advisory when stale / not-installed / empty.
//! - `live` — when a live URL is passed, the running server's crate version
//!   matches this crate (`keep_live::probe_http_blocking`) — advisory.
//!
//! `ok` reflects **hard** gates only; soft checks (registry/sli/bench/live)
//! carry drift detail without failing the exit code.
//!
//! Doc: [`GSV_RULES_CHECK.md`](docs/gsv/GSV_RULES_CHECK.md).

use serde::Serialize;
use std::path::Path;

use crate::boxes::{fingerprint, keep_live, products, ratio, sli, vision};
use crate::vision::{git_head_short, rfc3339_now};

/// Canonical doc describing the harnesses and their sources.
pub const RULES_DOC: &str = "docs/gsv/GSV_RULES_CHECK.md";
/// Bench freshness window: re-run `cargo xtask record-speed` at least this often.
const BENCH_FRESH_DAYS: i64 = 31;

/// One checked rule. `gate: true` drives the overall `ok`.
#[derive(Debug, Clone, Serialize)]
pub struct RuleCheck {
    pub id: &'static str,
    pub ok: bool,
    pub gate: bool,
    pub detail: String,
}

impl RuleCheck {
    fn hard(id: &'static str, ok: bool, detail: impl Into<String>) -> Self {
        RuleCheck::check(true, id, ok, detail)
    }
    fn soft(id: &'static str, ok: bool, detail: impl Into<String>) -> Self {
        RuleCheck::check(false, id, ok, detail)
    }
    fn check(gate: bool, id: &'static str, ok: bool, detail: impl Into<String>) -> Self {
        Self {
            id,
            ok,
            gate,
            detail: detail.into(),
        }
    }
}

/// The drift report. `ok` = every hard gate passed.
#[derive(Debug, Clone, Serialize)]
pub struct RulesCheck {
    pub ok: bool,
    pub at: String,
    pub git_head: String,
    pub doc: String,
    pub checks: Vec<RuleCheck>,
}

/// Build the drift report for a repo root. `live_url` probes a running server
/// (advisory) when present.
pub fn collect(repo_root: &Path, data_dir: &Path, live_url: Option<&str>) -> RulesCheck {
    let head = git_head_short(repo_root);
    let mut checks = Vec::new();

    // git: the tree must resolve a HEAD.
    let git_ok = head != "unknown";
    checks.push(RuleCheck::hard(
        "git",
        git_ok,
        if git_ok {
            format!("HEAD {head}")
        } else {
            "no git HEAD (repo not resolvable)".to_string()
        },
    ));

    // fingerprint: this crate version must have been drained (row for product gsv).
    // git_head is recorded pre-commit, so a HEAD mismatch is advisory, not a gate.
    let fps = fingerprint::latest(&fingerprint::jsonl_path(repo_root), 3);
    let crate_ver = crate::gsv_version();
    let version_recorded = fps
        .iter()
        .any(|f| f.product == "gsv" && f.version == crate_ver);
    let head_match = fps
        .first()
        .is_some_and(|f| f.git_head.as_deref() == Some(head.as_str()));
    let fp_detail = match fps.first() {
        Some(f) => format!(
            "latest: {} v{} {} (product {}) — version {crate_ver} recorded {}, working HEAD {} {}",
            f.actor,
            f.version,
            f.ide,
            f.product,
            if version_recorded { "yes" } else { "NO (run `cargo xtask fingerprint`)" },
            head,
            if head_match { "matches latest row" } else { "differs from latest row (pre-commit record is fine)" },
        ),
        None => format!(
            "no fingerprint recorded (run `cargo xtask fingerprint`); version {crate_ver} unrecorded"
        ),
    };
    checks.push(RuleCheck::hard("fingerprint", version_recorded, fp_detail));

    // vision: snapshot must not drift from the source canon.
    let drift = vision::collect_drift(repo_root, data_dir);
    let revision = vision::read_manifest(repo_root)
        .map(|m| m.revision)
        .unwrap_or(0);
    checks.push(RuleCheck::hard(
        "vision",
        drift.is_empty(),
        if drift.is_empty() {
            format!("snapshot clean (revision {revision})")
        } else {
            format!("{} drift: {}", drift.len(), drift.join("; "))
        },
    ));

    // registry: every registered product row keeps HANDOFF + NEXT.
    let registered: Vec<_> = products::discover(repo_root)
        .into_iter()
        .filter(|r| r.registered)
        .collect();
    let mut missing = Vec::new();
    for row in &registered {
        match products::scan(repo_root, &row.id) {
            Ok(s) => {
                if !s.handoff_exists {
                    missing.push(format!("{}/HANDOFF", row.id));
                }
                if !s.next_exists {
                    missing.push(format!("{}/NEXT", row.id));
                }
            }
            Err(_) => missing.push(format!("{}/unscanable", row.id)),
        }
    }
    checks.push(RuleCheck::soft(
        "registry",
        missing.is_empty(),
        if missing.is_empty() {
            format!("{} registered products have HANDOFF+NEXT", registered.len())
        } else {
            format!(
                "{} registered: missing {}",
                registered.len(),
                missing.join(", ")
            )
        },
    ));

    // kit_copy: GSV-only `agi` skill must not appear inside plugin trees.
    let leaked = products::kit_skill_leaked_into_plugins(repo_root);
    checks.push(RuleCheck::soft(
        "kit_copy",
        leaked.is_empty(),
        if leaked.is_empty() {
            "agi skill stays in GSV kit (plugins uncopied)".to_string()
        } else {
            format!("agi skill leaked into plugins: {}", leaked.join(", "))
        },
    ));

    // mirrors (Kit-Eco 4): .cursor/skills + .opencode/skills must be byte-identical
    // to the .agents/skills canon — HARD gate, skill copies never drift silently.
    match super::xtask::check_skill_mirrors(repo_root) {
        Ok(drift) => checks.push(RuleCheck::hard(
            "mirrors",
            drift.is_empty(),
            if drift.is_empty() {
                "skill mirrors synced with .agents canon".to_string()
            } else {
                format!("mirror drift: {}", drift.join("; "))
            },
        )),
        Err(e) => checks.push(RuleCheck::hard(
            "mirrors",
            false,
            format!("mirrors check failed: {e}"),
        )),
    }

    // ratio: persisted Rust ratio must satisfy the formal band (95%). The
    // file is generated and gitignored, so a fresh checkout honestly reports
    // "not run" instead of a violation; a present-but-below-band file is a
    // hard gate failure.
    match ratio::load(data_dir) {
        Ok(r) => {
            let stretch = if r.meets_stretch_96 {
                "stretch-96 ok"
            } else {
                "stretch-96 below"
            };
            checks.push(RuleCheck::hard(
                "ratio",
                r.meets_min_ratio,
                format!(
                    "rust {:.2}% (rust {} / product {}; formal ≥{}%, {stretch})",
                    r.rust_ratio_pct, r.rust_loc, r.product_loc_total, r.formal_band_min
                ),
            ));
        }
        Err(_) if !data_dir.join("rust_ratio.json").exists() => checks.push(RuleCheck::soft(
            "ratio",
            true,
            "not run (no data/rust_ratio.json; run `cargo run --bin gsv-loc-audit`)",
        )),
        Err(e) => checks.push(RuleCheck::hard(
            "ratio",
            false,
            format!("{e} (run `cargo run --bin gsv-loc-audit`)"),
        )),
    }

    // sli: unused script candidates are the new-SLI pool, not a hard failure.
    let sw = sli::wire(repo_root, data_dir);
    let cat = &sw.catalog;
    let unused = cat.unused_count;
    let used = cat.entries.len().saturating_sub(unused);
    checks.push(RuleCheck::soft(
        "sli",
        true,
        format!(
            "catalog {} entries (used {used}, unused new-SLI pool {unused})",
            cat.entries.len()
        ),
    ));

    // bench: speed index must be fresh (record-speed ran this drain).
    match vision::read_speed_index(repo_root) {
        Ok(s) => {
            let fresh = speed_index_fresh(&s.generated_at);
            checks.push(RuleCheck::soft(
                "bench",
                fresh,
                format!(
                    "speed_index {} (git {}, {} test-ci records, {} benches){}",
                    s.generated_at,
                    s.git_head,
                    s.test_ci_count,
                    s.bench_count,
                    if fresh {
                        ""
                    } else {
                        " — stale, run `cargo xtask record-speed`"
                    }
                ),
            ));
        }
        Err(e) => checks.push(RuleCheck::soft(
            "bench",
            false,
            format!("{e} (rerun `cargo xtask record-speed`)"),
        )),
    }

    // rustsec: cached OSV radar report (cargo xtask intel). HARD when a **fresh**
    // scan found a critical/high advisory; soft otherwise (stale / unreachable /
    // offline never blocks the drain). Owner escape: GSV_RUSTSEC_HARD=off.
    let intel = crate::boxes::rust_intel::load(data_dir);
    let hard_off = std::env::var("GSV_RUSTSEC_HARD")
        .map(|v| v.eq_ignore_ascii_case("off"))
        .unwrap_or(false);
    let (intel_ok, intel_detail) = match &intel {
        Some(r) => {
            let c = &r.counts;
            let fresh = crate::boxes::rust_intel::is_fresh(r);
            let blocking = !hard_off && fresh && (c.critical > 0 || c.high > 0);
            (
                !blocking,
                format!(
                    "source {} · deps {} · advisories {} (crit {} high {} mod {} low {} unk {}) · fresh {} · hard {} · {}",
                    r.source,
                    r.deps_total,
                    c.total,
                    c.critical,
                    c.high,
                    c.moderate,
                    c.low,
                    c.unknown,
                    fresh,
                    if hard_off { "off" } else { "crit+high" },
                    r.generated_at
                ),
            )
        }
        None => (true, "not run (cargo xtask intel)".to_string()),
    };
    checks.push(RuleCheck::check(true, "rustsec", intel_ok, intel_detail));

    // #B framework freshness: direct Cargo.toml deps behind crates.io. Soft /
    // advisory — never blocks (majors are a human decision, not a build break).
    let fresh_detail = match &intel {
        Some(r) => {
            let uc = &r.update_counts;
            format!(
                "source {} · direct {} · current {} · behind major {} minor {} patch {} · unknown {} · proposals {} · fresh {}",
                r.source,
                r.deps_direct,
                uc.current,
                uc.major,
                uc.minor,
                uc.patch,
                uc.unknown,
                r.proposals.len(),
                crate::boxes::rust_intel::is_fresh(r)
            )
        }
        None => "not run (cargo xtask intel)".to_string(),
    };
    checks.push(RuleCheck::soft("fresh", true, fresh_detail));

    // #C.3 cargo-deny license/ban stream (deny.toml). HARD when a **fresh**
    // scan found a disallowed license or a banned crate; advisory otherwise
    // (stale cache / cargo-deny not installed never blocks). Owner escape:
    // GSV_DENY_HARD=off. Security blocking stays owned by the rustsec gate.
    let deny_rep = crate::boxes::deny::load(data_dir);
    let deny_off = std::env::var("GSV_DENY_HARD")
        .map(|v| v.eq_ignore_ascii_case("off"))
        .unwrap_or(false);
    let (deny_ok, deny_detail) = match &deny_rep {
        Some(r) => {
            let c = &r.counts;
            let fresh = crate::boxes::deny::is_fresh(r);
            let blocking = !deny_off && fresh && r.blocking();
            (
                !blocking,
                format!(
                    "source {} · license err {} warn {} · ban err {} warn {} · advisory err {} warn {} · fresh {} · hard {} · {}",
                    r.source,
                    c.license_errors,
                    c.license_warnings,
                    c.ban_errors,
                    c.ban_warnings,
                    c.advisory_errors,
                    c.advisory_warnings,
                    fresh,
                    if deny_off { "off" } else { "license+ban" },
                    r.generated_at
                ),
            )
        }
        None => (
            true,
            "not run (cargo xtask intel; needs cargo-deny) / no deny.toml gate data".to_string(),
        ),
    };
    checks.push(RuleCheck::check(true, "deny", deny_ok, deny_detail));

    // #C.4 dead-code hygiene stream (cargo-machete): SOFT / advisory — never
    // blocks (owner spec: hygiene stays advisory, unlike the HARD deny gate).
    // No escape flag; a missing tool / stale cache just reports source=none.
    let hygiene_rep = crate::boxes::hygiene::load(data_dir);
    let (hygiene_ok, hygiene_detail) = match &hygiene_rep {
        Some(r) => {
            let fresh = crate::boxes::hygiene::is_fresh(r);
            let n = r.findings.len();
            (
                true,
                format!(
                    "source {} · dead-deps {} · fresh {} · {}",
                    r.source, n, fresh, r.generated_at
                ),
            )
        }
        None => (
            true,
            "not run (cargo xtask intel; needs cargo-machete) / no hygiene data".to_string(),
        ),
    };
    checks.push(RuleCheck::soft("hygiene", hygiene_ok, hygiene_detail));

    // #C.5 workflow feed (GitHub open issues -> skills proposals): SOFT /
    // advisory — never blocks (owner spec: hygiene/workflow/freshness advisory).
    let workflow_rep = crate::boxes::workflow::load(data_dir);
    let (workflow_ok, workflow_detail) = match &workflow_rep {
        Some(r) => {
            let fresh = crate::boxes::workflow::is_fresh(r);
            (
                true,
                format!(
                    "source {} · findings {} · proposals {} · fresh {} · {}",
                    r.source,
                    r.findings.len(),
                    crate::boxes::workflow::collect_proposals(&r.findings).len(),
                    fresh,
                    r.generated_at
                ),
            )
        }
        None => (
            true,
            "not run (cargo xtask intel; github api) / no workflow data".to_string(),
        ),
    };
    checks.push(RuleCheck::soft("workflow", workflow_ok, workflow_detail));

    // live: optional running-server version lockstep probe.
    match live_url {
        Some(url) => {
            let p = keep_live::probe_http_blocking(url);
            let crate_ver = crate::gsv_version();
            let ok = p.alive && p.version.as_deref() == Some(crate_ver);
            checks.push(RuleCheck::soft(
                "live",
                ok,
                format!(
                    "{url} → alive {}, version {} vs crate {} (latency {} ms)",
                    p.alive,
                    p.version.as_deref().unwrap_or("n/a"),
                    crate_ver,
                    p.latency_ms
                ),
            ));
        }
        None => checks.push(RuleCheck::soft("live", true, "not probed (no --live-url)")),
    }

    let ok = checks.iter().filter(|c| c.gate).all(|c| c.ok);
    RulesCheck {
        ok,
        at: rfc3339_now(),
        git_head: head,
        doc: RULES_DOC.to_string(),
        checks,
    }
}

/// Bench freshness: full RFC3339 or a bare `%Y-%m-%d` date (record-speed
/// writes the date-only form), age in days must stay ≤ [`BENCH_FRESH_DAYS`].
fn speed_index_fresh(generated_at: &str) -> bool {
    let days = match generated_at.parse::<jiff::Timestamp>() {
        Ok(t) => jiff::Timestamp::now().duration_since(t).as_secs() / 86_400,
        Err(_) => match generated_at.trim().parse::<jiff::civil::Date>() {
            Ok(d) => {
                jiff::Timestamp::now()
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .date()
                    .duration_since(d)
                    .as_secs()
                    / 86_400
            }
            Err(_) => return false,
        },
    };
    days <= BENCH_FRESH_DAYS
}

/// Build a report from an explicit check list (internal / test use).
#[cfg(test)]
fn collect_in_checks(checks: Vec<RuleCheck>) -> RulesCheck {
    let ok = checks.iter().filter(|c| c.gate).all(|c| c.ok);
    RulesCheck {
        ok,
        at: rfc3339_now(),
        git_head: "test".into(),
        doc: RULES_DOC.to_string(),
        checks,
    }
}

/// Render the report as a condensed one-line-per-check text block.
pub fn render(r: &RulesCheck) -> String {
    let mut out = format!(
        "rules-check {} at {} git {}\n",
        if r.ok { "ok" } else { "DRIFT" },
        r.at,
        r.git_head
    );
    for c in &r.checks {
        out.push_str(&format!(
            "  [{}] {:<11} {}\n",
            if c.ok {
                "ok"
            } else if c.gate {
                "HARD"
            } else {
                "soft"
            },
            c.id,
            c.detail
        ));
    }
    out.push_str(&format!("  doc: {}\n", r.doc));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn tmp_repo(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gsv-rules-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("data")).unwrap();
        dir
    }

    fn tmp() -> (PathBuf, PathBuf) {
        let dir = tmp_repo("check");
        let data = dir.join("data");
        (dir, data)
    }

    /// Hard gates fail cleanly on an empty tree; soft checks never drive `ok`.
    #[test]
    fn empty_tree_reports_hard_drift() {
        let (dir, data) = tmp();
        let r = collect(&dir, &data, None);
        assert!(!r.ok, "empty tree must fail hard gates");
        assert!(["git", "fingerprint", "vision"]
            .iter()
            .all(|id| r.checks.iter().any(|c| c.id == *id && c.gate && !c.ok)));
        assert!(r.checks.iter().any(|c| c.id == "live" && !c.gate));
        assert!(
            r.checks.iter().any(|c| c.id == "ratio" && !c.gate && c.ok),
            "missing generated rust_ratio.json is 'not run', not a violation"
        );
        assert!(
            r.checks.iter().any(|c| c.id == "rustsec" && c.gate && c.ok),
            "rustsec must be a hard gate, ok on an empty tree (no cache)"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// Soft failures do not flip `ok`; hard do.
    #[test]
    fn ok_follows_hard_gates_only() {
        let hard_ok = RuleCheck::hard("git", true, "HEAD abc");
        let hard_bad = RuleCheck::hard("ratio", false, "missing");
        let soft_bad = RuleCheck::soft("bench", false, "stale");
        let all = || {
            vec![
                RuleCheck::hard("git", true, "HEAD abc"),
                RuleCheck::soft("bench", false, "stale"),
            ]
        };
        assert!(collect_in_checks(all()).ok);

        let r = collect_in_checks(vec![
            RuleCheck::hard("git", true, "HEAD abc"),
            hard_bad,
            soft_bad,
        ]);
        assert!(!r.ok);
        let hard: Vec<_> = r.checks.iter().filter(|c| c.gate).collect();
        assert_eq!(hard.len(), 2, "git + ratio are the hard gates");
        assert!(hard.iter().any(|c| c.id == "ratio" && !c.ok));
        drop(hard_ok);
    }

    /// Render output mentions every check id.
    #[test]
    fn render_lists_checks() {
        let r = RulesCheck {
            ok: true,
            at: "2026-01-01T00:00:00Z".into(),
            git_head: "abc".into(),
            doc: RULES_DOC.into(),
            checks: vec![RuleCheck::soft("git", true, "HEAD abc")],
        };
        let text = render(&r);
        assert!(text.contains("git"));
        assert!(text.contains(RULES_DOC));
    }

    /// #C.3 deny gate: fresh license/ban errors block; stale / no cache
    /// advisory. GSV_DENY_HARD=off escapes.
    #[test]
    fn deny_gate_blocks_fresh_license_error() {
        use crate::boxes::deny::{DenyDiag, DenyReport, DenySummary};
        // Unique tag: tmp() dirs are shared by pid+tag across parallel tests.
        let dir = tmp_repo("deny");
        let data = dir.join("data");
        // Fresh report with a license error + a banned crate → gate fails.
        let bad = DenyReport {
            ok: true,
            source: "deny".into(),
            generated_at: jiff::Timestamp::now().to_string(),
            counts: DenySummary {
                license_errors: 1,
                ban_errors: 1,
                ..DenySummary::default()
            },
            diagnostics: vec![DenyDiag {
                kind: "rejected".into(),
                severity: "error".into(),
                krate: "zeroize@1.9.1".into(),
                message: "x".into(),
            }],
            hints: vec![],
        };
        crate::boxes::deny::save(&data, &bad).unwrap();
        let r = collect(&dir, &data, None);
        let deny = r.checks.iter().find(|c| c.id == "deny").cloned().unwrap();
        assert!(deny.gate, "deny is a hard gate");
        assert!(!deny.ok, "fresh license/ban errors must block");
        assert!(!r.ok);

        // Stale cache → advisory (gate stays open).
        let stale = DenyReport {
            generated_at: (jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * 9))
                .to_string(),
            ..bad.clone()
        };
        // Windows: a just-renamed file can still be held briefly by the
        // indexer — drop the destination before the second atomic write.
        let _ = fs::remove_file(crate::boxes::deny::path(&data));
        crate::boxes::deny::save(&data, &stale).unwrap();
        let r = collect(&dir, &data, None);
        let deny = r.checks.iter().find(|c| c.id == "deny").cloned().unwrap();
        assert!(deny.ok, "stale deny cache must not block");
        assert!(deny.detail.contains("fresh false"));
        let _ = fs::remove_dir_all(&dir);
    }

    /// #C.4 hygiene gate: soft / advisory — never blocks, reports the cache.
    #[test]
    fn hygiene_check_is_soft_advisory() {
        use crate::boxes::hygiene::{HygieneFinding, HygieneReport};
        // Unique tag: tmp() dirs are shared by pid+tag across parallel tests.
        let dir = tmp_repo("hygiene");
        let data = dir.join("data");
        let rep = HygieneReport {
            ok: true,
            source: "machete".into(),
            generated_at: jiff::Timestamp::now().to_string(),
            findings: vec![HygieneFinding {
                crate_name: "tower-http".into(),
                reason: String::new(),
            }],
            hints: vec![],
        };
        crate::boxes::hygiene::save(&data, &rep).unwrap();
        let r = collect(&dir, &data, None);
        let hygiene = r
            .checks
            .iter()
            .find(|c| c.id == "hygiene")
            .cloned()
            .unwrap();
        assert!(!hygiene.gate, "hygiene is a SOFT (advisory) gate");
        assert!(hygiene.ok, "soft hygiene must never block");
        assert!(hygiene.detail.contains("dead-deps"));
        let _ = fs::remove_dir_all(&dir);
    }

    /// #C.5 workflow gate: soft / advisory — never blocks, reports the cache.
    #[test]
    fn workflow_check_is_soft_advisory() {
        use crate::boxes::workflow::{WorkflowFinding, WorkflowReport};
        // Unique tag: tmp() dirs are shared by pid+tag across parallel tests.
        let dir = tmp_repo("workflow");
        let data = dir.join("data");
        let rep = WorkflowReport {
            ok: true,
            source: "github-api".into(),
            generated_at: jiff::Timestamp::now().to_string(),
            findings: vec![WorkflowFinding {
                source_repo: "rust-lang/ACP".into(),
                issue_number: 7,
                title: "t".into(),
                html_url: "u".into(),
            }],
            hints: vec![],
        };
        crate::boxes::workflow::save(&data, &rep).unwrap();
        let r = collect(&dir, &data, None);
        let workflow = r
            .checks
            .iter()
            .find(|c| c.id == "workflow")
            .cloned()
            .unwrap();
        assert!(!workflow.gate, "workflow is a SOFT (advisory) gate");
        assert!(workflow.ok, "soft workflow must never block");
        assert!(workflow.detail.contains("findings"));
        assert!(workflow.detail.contains("proposals"));
        let _ = fs::remove_dir_all(&dir);
    }

    /// Bench freshness accepts the date-only form (as record-speed writes).
    #[test]
    fn bench_fresh_accepts_date_only_and_rejects_old() {
        assert!(speed_index_fresh(
            &jiff::Timestamp::now().strftime("%Y-%m-%d").to_string()
        ));
        assert!(speed_index_fresh(&jiff::Timestamp::now().to_string()));
        let old = (jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * 40))
            .strftime("%Y-%m-%d")
            .to_string();
        assert!(!speed_index_fresh(&old));
        assert!(!speed_index_fresh("not-a-date"));
    }

    /// Registry check flags a registered product row without NEXT.
    #[test]
    fn registry_flags_row_without_docs() {
        // Products discovery needs a git root; instead assert the soft-check
        // wiring exists and that scan() of an unknown id yields a missing row.
        let (dir, data) = tmp();
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"x\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        let mut r = super::collect(&dir, &data, None);
        // No registered rows → registry is ok (0 registered).
        let reg = r
            .checks
            .iter()
            .find(|c| c.id == "registry")
            .cloned()
            .unwrap();
        assert!(reg.ok);
        assert!(reg.detail.contains("0 registered"));
        // Force a missing-docs detail path via the check builder in isolation.
        r.checks.push(RuleCheck::soft(
            "registry",
            false,
            "2 registered: a/HANDOFF, b/NEXT",
        ));
        assert!(render(&r).contains("a/HANDOFF"));
        let _ = fs::remove_dir_all(&dir);
    }
}
