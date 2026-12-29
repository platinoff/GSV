//! One-command drain gate — `cargo xtask gate [--quick] [--keep-going]
//! [--skip-deny]`.
//!
//! The whole canon gate in one run, cheapest first (fail-fast by default):
//!
//! 1. `fmt`    — `cargo fmt --all -- --check` (no compile)
//! 2. `ratio`  — in-process [`super::ratio::audit`] (the `--stretch-96`
//!    audit; hard floor 95%, stretch 96% reported). In-process on purpose:
//!    shelling `cargo run --bin gsv-loc-audit` would pay a second link of
//!    the lib for a git-tracked LOC count.
//! 3. `deny`   — in-process [`super::deny::collect_live`]: cargo-deny over
//!    BOTH shipping graphs (windows-gnu + linux-gnu, one run per triple —
//!    see `deny.rs` for the phantom-openssl reason). Missing cargo-deny is
//!    an honest `SKIP`, never a fake PASS. `--skip-deny` / `--quick` skip
//!    it explicitly (it may fetch the advisory DB).
//! 4. `clippy` — `cargo clippy --all-targets -- -D warnings`
//! 5. `test`   — `cargo test` (skipped by `--quick`)
//!
//! `--quick` = fmt + ratio + clippy (the compile-check lane; no test run,
//! no deny). Every step is timed; the summary prints PASS/FAIL/SKIP per
//! step and the process exit code is non-zero on any FAIL.
//!
//! `cargo xtask ci` is the thin-workflow entry point (Linux CI design):
//! [`ci_plan`] = fmt -> clippy -> test --locked -> ratio -> deny, fail-fast.
//! `.github/workflows/linux-ci.yml` only calls it.
//!
//! Toolchain: children inherit the environment untouched. On the owner
//! box `rust-toolchain.toml` pins `stable-x86_64-pc-windows-gnu` (MSYS2,
//! `RUSTUP_TOOLCHAIN` unset); on Linux the caller exports
//! `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`. The cargo binary is
//! `$CARGO` when cargo itself launched us, else `cargo` from PATH.
//!
//! Windows note: `cargo xtask` runs `target/debug/gsv-xtask.exe`; the
//! `test` step relinks bins for `CARGO_BIN_EXE_*`. Because the outer
//! `cargo run` just built gsv-xtask from the same sources, cargo sees it
//! fresh and does not try to overwrite the running exe. Editing sources
//! mid-gate can still hit the Windows locked-exe linker error — rerun.

use std::path::Path;
use std::process::Command;
use std::time::Instant;

use super::{deny, ratio};

/// Parsed `cargo xtask gate` flags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GateOptions {
    /// fmt + ratio + clippy only (no test run, no deny).
    pub quick: bool,
    /// Run every step even after a FAIL (default: fail-fast).
    pub keep_going: bool,
    /// Skip the cargo-deny step explicitly.
    pub skip_deny: bool,
}

pub fn parse_args(args: &[String]) -> Result<GateOptions, String> {
    let mut opts = GateOptions::default();
    for arg in args {
        match arg.as_str() {
            "--quick" => opts.quick = true,
            "--keep-going" => opts.keep_going = true,
            "--skip-deny" => opts.skip_deny = true,
            other => {
                return Err(format!(
                    "gate: unknown flag '{other}' — usage: cargo xtask gate [--quick] [--keep-going] [--skip-deny]"
                ))
            }
        }
    }
    Ok(opts)
}

/// One gate step, in execution order (cheapest / most-likely-to-fail first,
/// so a red tree is rejected before the expensive compile lanes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Fmt,
    Ratio,
    Deny,
    Clippy,
    Test,
}

impl Step {
    pub fn name(self) -> &'static str {
        match self {
            Step::Fmt => "fmt",
            Step::Ratio => "ratio",
            Step::Deny => "deny",
            Step::Clippy => "clippy",
            Step::Test => "test",
        }
    }

    /// Human command line shown before the step runs.
    pub fn command_line(self) -> &'static str {
        match self {
            Step::Fmt => "cargo fmt --all -- --check",
            Step::Ratio => "ratio audit in-process (--stretch-96, floor 95%)",
            Step::Deny => "cargo deny check licenses bans advisories (windows-gnu + linux-gnu)",
            Step::Clippy => "cargo clippy --all-targets -- -D warnings",
            Step::Test => "cargo test",
        }
    }
}

/// The ordered step list for these options. Deny stays in the plan even
/// when skipped so the summary can say SKIP out loud.
pub fn plan(opts: GateOptions) -> Vec<Step> {
    if opts.quick {
        vec![Step::Fmt, Step::Ratio, Step::Deny, Step::Clippy]
    } else {
        vec![Step::Fmt, Step::Ratio, Step::Deny, Step::Clippy, Step::Test]
    }
}

/// CI plan per the Linux CI design (canon plan §Linux CI design):
/// fmt -> clippy -> test --locked -> ratio -> deny, fail-fast. The test lane
/// runs before the ratio/deny reports so a red suite fails fastest.
pub fn ci_plan() -> Vec<Step> {
    vec![Step::Fmt, Step::Clippy, Step::Test, Step::Ratio, Step::Deny]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
    Skip,
}

impl Verdict {
    pub fn label(self) -> &'static str {
        match self {
            Verdict::Pass => "PASS",
            Verdict::Fail => "FAIL",
            Verdict::Skip => "SKIP",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StepResult {
    pub step: Step,
    pub verdict: Verdict,
    pub secs: f64,
    pub note: String,
}

/// Overall gate verdict: any FAIL fails; SKIP never does.
pub fn overall_ok(results: &[StepResult]) -> bool {
    results.iter().all(|r| r.verdict != Verdict::Fail)
}

fn cargo_bin() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// Run a child cargo command in the repo root, inheriting stdio so the
/// owner sees the real compiler/test output, not a digest.
fn run_cargo(root: &Path, args: &[&str]) -> (Verdict, String) {
    match Command::new(cargo_bin())
        .args(args)
        .current_dir(root)
        .status()
    {
        Ok(status) if status.success() => (Verdict::Pass, String::new()),
        Ok(status) => (
            Verdict::Fail,
            match status.code() {
                Some(code) => format!("exit code {code}"),
                None => format!("{status}"),
            },
        ),
        Err(e) => (Verdict::Fail, format!("spawn cargo: {e}")),
    }
}

fn run_step(root: &Path, step: Step, opts: GateOptions, test_args: &[&str]) -> StepResult {
    let started = Instant::now();
    let (verdict, note) = match step {
        Step::Fmt => run_cargo(root, &["fmt", "--all", "--", "--check"]),
        Step::Clippy => run_cargo(root, &["clippy", "--all-targets", "--", "-D", "warnings"]),
        Step::Test => {
            let mut args = vec!["test"];
            args.extend_from_slice(test_args);
            run_cargo(root, &args)
        }
        Step::Ratio => match ratio::audit(root) {
            Ok(report) => {
                let note = format!(
                    "rust {:.2}% (rust {} / product {}), stretch-96 {}",
                    report.rust_ratio_pct,
                    report.rust_loc,
                    report.product_loc_total,
                    if report.meets_stretch_96 {
                        "met"
                    } else {
                        "NOT met (advisory)"
                    }
                );
                if report.rust_ratio >= ratio::DEFAULT_MIN_RATIO {
                    (Verdict::Pass, note)
                } else {
                    (
                        Verdict::Fail,
                        format!(
                            "{note} — below {:.0}% floor",
                            ratio::DEFAULT_MIN_RATIO * 100.0
                        ),
                    )
                }
            }
            Err(e) => (Verdict::Fail, format!("ratio audit: {e}")),
        },
        Step::Deny => {
            if opts.quick {
                (Verdict::Skip, "--quick".to_string())
            } else if opts.skip_deny {
                (Verdict::Skip, "--skip-deny".to_string())
            } else {
                let report = deny::collect_live(root);
                let c = &report.counts;
                match report.source.as_str() {
                    "deny" => {
                        let note = format!(
                            "both graphs: license err {} · ban err {} · advisory err {} (warn lic {} ban {} adv {})",
                            c.license_errors,
                            c.ban_errors,
                            c.advisory_errors,
                            c.license_warnings,
                            c.ban_warnings,
                            c.advisory_warnings
                        );
                        if report.blocking() || c.advisory_errors > 0 {
                            (Verdict::Fail, note)
                        } else {
                            (Verdict::Pass, note)
                        }
                    }
                    "not-installed" => (
                        Verdict::Skip,
                        "cargo-deny not installed (cargo install cargo-deny --version 0.22.3 --locked)"
                            .to_string(),
                    ),
                    other => (
                        Verdict::Fail,
                        format!("cargo-deny source={other}: {}", report.hints.join("; ")),
                    ),
                }
            }
        }
    };
    StepResult {
        step,
        verdict,
        secs: started.elapsed().as_secs_f64(),
        note,
    }
}

/// Run the gate, printing progress + a timed summary. Returns overall ok.
pub fn run(root: &Path, opts: GateOptions) -> bool {
    run_plan(root, plan(opts), opts, &[], "gate")
}

/// `cargo xtask ci` — the thin-workflow entry point (Linux CI design):
/// [`ci_plan`] with `cargo test --locked`, fail-fast. Same PASS/FAIL/SKIP
/// rendering as [`run`]; the workflow YAML only calls this.
pub fn run_ci(root: &Path) -> bool {
    run_plan(root, ci_plan(), GateOptions::default(), &["--locked"], "ci")
}

fn run_plan(
    root: &Path,
    steps: Vec<Step>,
    opts: GateOptions,
    test_args: &[&str],
    label: &str,
) -> bool {
    println!(
        "{label}: {} step(s){} — fail-fast{}",
        steps.len(),
        if opts.quick { " (--quick)" } else { "" },
        if opts.keep_going {
            " off (--keep-going)"
        } else {
            ""
        }
    );
    let gate_started = Instant::now();
    let mut results: Vec<StepResult> = Vec::new();
    for (i, step) in steps.iter().enumerate() {
        println!(
            "{label} [{}/{}] {}: {}{}",
            i + 1,
            steps.len(),
            step.name(),
            step.command_line(),
            if *step == Step::Test && !test_args.is_empty() {
                format!(" {}", test_args.join(" "))
            } else {
                String::new()
            }
        );
        let result = run_step(root, *step, opts, test_args);
        println!(
            "{label} {} {} ({:.1}s){}",
            result.step.name(),
            result.verdict.label(),
            result.secs,
            if result.note.is_empty() {
                String::new()
            } else {
                format!(" — {}", result.note)
            }
        );
        let failed = result.verdict == Verdict::Fail;
        results.push(result);
        if failed && !opts.keep_going {
            let remaining = steps.len() - i - 1;
            if remaining > 0 {
                println!("{label}: fail-fast — {remaining} step(s) not run (use --keep-going for the full picture)");
            }
            break;
        }
    }
    let total = gate_started.elapsed().as_secs_f64();
    let ok = overall_ok(&results);
    println!("{label} summary:");
    for r in &results {
        println!(
            "  {:<7} {:<4} {:>6.1}s",
            r.step.name(),
            r.verdict.label(),
            r.secs
        );
    }
    println!(
        "{label} {} in {:.1}s",
        if ok { "PASS" } else { "FAIL" },
        total
    );
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parse_args_defaults_and_flags() {
        assert_eq!(parse_args(&[]).unwrap(), GateOptions::default());
        let o = parse_args(&args(&["--quick", "--keep-going"])).unwrap();
        assert!(o.quick && o.keep_going && !o.skip_deny);
        assert!(parse_args(&args(&["--bogus"])).is_err());
    }

    #[test]
    fn plan_full_is_cheap_first_and_quick_drops_test() {
        assert_eq!(
            plan(GateOptions::default()),
            vec![Step::Fmt, Step::Ratio, Step::Deny, Step::Clippy, Step::Test]
        );
        let quick = plan(GateOptions {
            quick: true,
            ..Default::default()
        });
        assert!(!quick.contains(&Step::Test));
        assert!(quick.contains(&Step::Clippy));
        // Deny stays visible in the plan so the summary reports SKIP.
        assert!(quick.contains(&Step::Deny));
    }

    #[test]
    fn ci_plan_matches_the_linux_ci_design_order() {
        assert_eq!(
            ci_plan(),
            vec![Step::Fmt, Step::Clippy, Step::Test, Step::Ratio, Step::Deny]
        );
    }

    #[test]
    fn nextest_config_pins_security_floor_t3() {
        // T3: RUSTSEC-2026-0412 fixed in cargo-nextest 0.9.150; the repo
        // config must keep refusing older nextest. Floor only moves up.
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".config/nextest.toml");
        let text = std::fs::read_to_string(&path).expect(".config/nextest.toml must exist");
        assert!(
            text.contains("nextest-version = \"0.9.150\""),
            "nextest security floor 0.9.150 missing in {}",
            path.display()
        );
    }

    #[test]
    fn toolchain_floats_stable_gnu_without_fetch_override_t7() {
        // T7: Rust 1.101.0 verified on Linux; the pin stays the floating
        // stable-gnu channel (no exact version, MSRV not raised) and
        // net.git-fetch-with-cli stays unset (cargo default libgit2).
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let toolchain =
            std::fs::read_to_string(root.join("rust-toolchain.toml")).expect("toolchain file");
        assert!(
            toolchain.contains("channel = \"stable-x86_64-pc-windows-gnu\""),
            "floating stable-gnu channel missing"
        );
        let cargo_config =
            std::fs::read_to_string(root.join(".cargo/config.toml")).expect("cargo config");
        assert!(
            !cargo_config.contains("git-fetch-with-cli"),
            "git-fetch-with-cli override must stay unset (T7)"
        );
    }

    #[test]
    fn skip_never_fails_the_gate_but_fail_does() {
        let mk = |verdict| StepResult {
            step: Step::Deny,
            verdict,
            secs: 0.0,
            note: String::new(),
        };
        assert!(overall_ok(&[mk(Verdict::Pass), mk(Verdict::Skip)]));
        assert!(!overall_ok(&[mk(Verdict::Pass), mk(Verdict::Fail)]));
        assert!(overall_ok(&[]));
    }
}
