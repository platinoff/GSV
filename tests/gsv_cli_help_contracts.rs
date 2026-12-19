//! CLI surface contracts: `--help` is safe on every operator bin.
//!
//! `--help` must print usage and exit 0 without starting a server, running
//! a report/probe, contacting the hub, or reading stdin (the cursor hook
//! would otherwise block). Each spawn is timeout-guarded so a regression
//! fails the test instead of hanging the suite. `gsv-mcp` additionally
//! rejects unknown arguments with usage + a non-zero exit instead of
//! silently falling back to the default repo root.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Run {
    success: bool,
    stdout: String,
    stderr: String,
}

fn run_bin(path: &str, args: &[&str]) -> Run {
    let mut child: Child = Command::new(path)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn {path}: {e}"));
    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        match child.try_wait().expect("try_wait") {
            Some(status) => break status,
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                panic!("{path} {args:?} did not exit within 15s (--help must be safe)");
            }
            None => std::thread::sleep(Duration::from_millis(25)),
        }
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        let _ = pipe.read_to_string(&mut stdout);
    }
    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut stderr);
    }
    Run {
        success: status.success(),
        stdout,
        stderr,
    }
}

#[test]
fn help_is_safe_and_exits_zero_on_operator_bins() {
    let bins: [(&str, &str); 5] = [
        ("gsv-topcoat-pilot", env!("CARGO_BIN_EXE_gsv-topcoat-pilot")),
        ("gsv-ui-probe", env!("CARGO_BIN_EXE_gsv-ui-probe")),
        ("gsv-apk", env!("CARGO_BIN_EXE_gsv-apk")),
        ("gsv-mds", env!("CARGO_BIN_EXE_gsv-mds")),
        ("gsv-cursor-rules", env!("CARGO_BIN_EXE_gsv-cursor-rules")),
    ];
    for (name, path) in bins {
        let run = run_bin(path, &["--help"]);
        assert!(run.success, "{name} --help must exit 0: {}", run.stderr);
        assert!(
            run.stdout.contains("Usage:") && run.stdout.contains(name),
            "{name} --help must print its usage, got: {}",
            run.stdout
        );
    }
}

#[test]
fn mcp_help_exits_zero_and_unknown_argument_errors_with_usage() {
    let path = env!("CARGO_BIN_EXE_gsv-mcp");
    let help = run_bin(path, &["--help"]);
    assert!(help.success, "gsv-mcp --help: {}", help.stderr);
    assert!(help.stdout.contains("Usage: gsv-mcp"), "{}", help.stdout);

    let bad = run_bin(path, &["--repo-rot", "S:/rust/GSV"]);
    assert!(!bad.success, "unknown argument must not start the server");
    assert!(
        bad.stderr.contains("unknown argument: --repo-rot"),
        "{}",
        bad.stderr
    );
    assert!(bad.stderr.contains("Usage: gsv-mcp"), "{}", bad.stderr);
}
