//! SLI terminal box — execute whitelisted SLI commands (AI → server).
//!
//! `POST /api/terminal {command}` runs a command through MSYS2 bash (`-lc`) after
//! a whitelist check: the command's first token must be a known SLI tool and no
//! shell metacharacters may appear (sandbox). Results are audited to the Tracker.
//!
//! Execution is bounded by [`EXEC_TIMEOUT`] (the child is killed on expiry) and
//! handlers run it via `tokio::task::spawn_blocking`, so a long `cargo test`
//! never parks a tokio worker. `ls`/`cat` take repo-relative paths only:
//! absolute paths are rejected (`cat` is not whitelisted at all today, the
//! guard keeps it that way if it ever joins).

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::tracker::TrackerRecord;

/// Allowed top-level command tokens (whitelist).
pub const WHITELIST: &[&str] = &[
    "cargo",
    "cargo-clippy",
    "rustc",
    "rustfmt",
    "git",
    "ls",
    "echo",
    "pwd",
    "df",
    "env",
    "telenetis-live",
    "poolai-loc-audit",
    "poolai-vision-sync",
    "poolai-rust-diagnostics",
    "poolai-speed-index",
    "gsv-loc-audit",
    "gsv-vision-sync",
    "gsv-rust-diagnostics",
    "gsv-speed-index",
    "gsv-xtask",
    "gsv-live",
    "gsv-watchdog",
    "gsv-mcp",
    "gsv-mds",
    "gsv-apk",
];

/// `cargo` second token (no `run` / `install` / `publish`).
const CARGO_OK: &[&str] = &[
    "--version",
    "-V",
    "-h",
    "--help",
    "fmt",
    "clippy",
    "check",
    "test",
    "build",
    "xtask",
    "bench",
];

/// Read-oriented `git` second token.
const GIT_OK: &[&str] = &[
    "--version",
    "-v",
    "-h",
    "--help",
    "status",
    "log",
    "diff",
    "rev-parse",
    "branch",
    "show",
];

/// Version/help only (`rustc` / `rustfmt` / `cargo-clippy`).
const VERSION_ONLY: &[&str] = &["--version", "-V", "-v", "-h", "--help"];

/// Hard cap on one terminal execution. Generous enough for a cold
/// `cargo test` on the owner box, finite so a hung child cannot park the
/// blocking thread (and its caller) forever.
pub const EXEC_TIMEOUT: Duration = Duration::from_secs(600);

/// Characters that are never allowed (shell injection guard).
const FORBIDDEN: &[char] = &[
    ';', '&', '|', '`', '$', '\n', '\r', '(', ')', '{', '}', '<', '>', '\\', '~',
];

/// `POST /api/terminal` body.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TerminalRequest {
    pub command: String,
}

/// `/api/terminal` response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalResponse {
    pub command: String,
    pub allowed: bool,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub duration_ms: u128,
}

/// Validate a command against the whitelist.
pub fn validate(command: &str) -> Result<(), String> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return Err("empty command".to_string());
    }
    if trimmed.contains("..") {
        return Err("forbidden path traversal".to_string());
    }
    for ch in FORBIDDEN {
        if trimmed.contains(*ch) {
            return Err(format!("forbidden character: {ch}"));
        }
    }
    let mut parts = trimmed.split_whitespace();
    let first = parts.next().unwrap_or_default();
    // `ls`/`cat` read the filesystem: repo-relative paths only. Absolute
    // paths (POSIX `/…`, MSYS `/s/…`, drive `S:/…`) point outside the repo
    // sandbox, so they are rejected before the whitelist check — `cat`
    // stays unwhitelisted, this only makes its absolute form explicit.
    if first == "ls" || first == "cat" {
        for arg in trimmed.split_whitespace().skip(1) {
            if is_absolute_path_token(arg) {
                return Err(format!(
                    "absolute paths are not allowed for {first}: {arg} (use a repo-relative path)"
                ));
            }
        }
    }
    if !WHITELIST.contains(&first) {
        return Err(format!("command not in whitelist: {first}"));
    }
    match first {
        "cargo" => {
            if let Some(sub) = parts.next() {
                if !CARGO_OK.contains(&sub) {
                    return Err(format!("cargo subcommand not allowed: {sub}"));
                }
            }
        }
        "git" => {
            if let Some(sub) = parts.next() {
                if !GIT_OK.contains(&sub) {
                    return Err(format!("git subcommand not allowed: {sub}"));
                }
            }
        }
        "rustc" | "rustfmt" | "cargo-clippy" => {
            if let Some(sub) = parts.next() {
                if !VERSION_ONLY.contains(&sub) {
                    return Err(format!("{first} only allows version/help flags"));
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// True for an absolute path token: POSIX/MSYS `/…` or a Windows drive
/// `S:/…` / `S:…` (backslashes are already forbidden characters).
fn is_absolute_path_token(arg: &str) -> bool {
    if arg.starts_with('/') {
        return true;
    }
    let bytes = arg.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// Run a prepared child to completion under `timeout`, capturing stdout and
/// stderr on reader threads (a full pipe must not deadlock the wait). On
/// expiry the child is killed and reaped; output collected so far is kept
/// best-effort (a grandchild still holding the pipe cannot hang the caller:
/// the readers get a short grace, then are left detached).
fn run_with_timeout(
    mut cmd: Command,
    timeout: Duration,
    unavailable: &str,
) -> (Option<i32>, String, String) {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(_) => return (None, String::new(), unavailable.to_string()),
    };
    let (tx, rx) = mpsc::channel::<(bool, Vec<u8>)>();
    for (is_stdout, pipe) in [
        (
            true,
            child
                .stdout
                .take()
                .map(|p| Box::new(p) as Box<dyn Read + Send>),
        ),
        (
            false,
            child
                .stderr
                .take()
                .map(|p| Box::new(p) as Box<dyn Read + Send>),
        ),
    ] {
        if let Some(mut pipe) = pipe {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let _ = pipe.read_to_end(&mut buf);
                let _ = tx.send((is_stdout, buf));
            });
        }
    }
    drop(tx);
    let deadline = Instant::now() + timeout;
    let (exit, timed_out) = loop {
        match child.try_wait() {
            Ok(Some(status)) => break (status.code(), false),
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                break (None, true);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
            Err(e) => return (None, String::new(), format!("wait failed: {e}")),
        }
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    // Normal exit: both pipes hit EOF with the child, so this is instant.
    // Timeout with grandchildren holding a pipe: grace, then move on.
    let grace_deadline = Instant::now() + Duration::from_secs(2);
    for _ in 0..2 {
        let wait = grace_deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(wait) {
            Ok((true, buf)) => stdout = String::from_utf8_lossy(&buf).to_string(),
            Ok((false, buf)) => stderr = String::from_utf8_lossy(&buf).to_string(),
            Err(_) => break,
        }
    }
    if timed_out {
        if !stderr.is_empty() && !stderr.ends_with('\n') {
            stderr.push('\n');
        }
        stderr.push_str(&format!(
            "terminal command timed out after {}s and was killed",
            timeout.as_secs()
        ));
    }
    (exit, stdout, stderr)
}

/// Point the child at an explicit working directory (the repo root) and keep
/// the MSYS2 login profile from `cd`-ing to `$HOME`: without `CHERE_INVOKING`,
/// `bash -lc` starts in `/home/<user>`, so repo-relative `ls`/`cat` and cargo
/// runs would silently see the wrong tree.
fn prepare(mut cmd: Command, dir: Option<&Path>) -> Command {
    if let Some(dir) = dir {
        cmd.current_dir(dir);
    }
    if cfg!(windows) {
        cmd.env("CHERE_INVOKING", "1");
    }
    cmd
}

/// Execute a whitelisted command via MSYS2 bash (best effort), relative to
/// `dir` when given; returns stderr when bash is unavailable. Bounded by
/// [`EXEC_TIMEOUT`].
pub fn execute_in(dir: Option<&Path>, command: &str) -> (Option<i32>, String, String) {
    execute_with_timeout(dir, command, EXEC_TIMEOUT)
}

/// [`execute_in`] with an explicit cap (tests use a short one).
fn execute_with_timeout(
    dir: Option<&Path>,
    command: &str,
    timeout: Duration,
) -> (Option<i32>, String, String) {
    // cargo via hidden terminal must not fall back to default.bash (which flashes).
    // Run cargo directly via absolute path with CREATE_NO_WINDOW, no bash involved.
    let trimmed = command.trim_start();
    if trimmed.starts_with("cargo") {
        let cargo_exe = if cfg!(windows) {
            "C:/Users/plati/.cargo/bin/cargo.exe"
        } else {
            "cargo"
        };
        let args_str = trimmed.strip_prefix("cargo").unwrap_or_default().trim();
        let mut cmd = crate::vision::command(cargo_exe);
        if !args_str.is_empty() {
            // Split on whitespace for simple cargo subcommands (no shell metachars per validate).
            for a in args_str.split_whitespace() {
                cmd.arg(a);
            }
        }
        return run_with_timeout(prepare(cmd, dir), timeout, "cargo exe not available");
    }
    let bash = if cfg!(windows) {
        "C:/msys64/usr/bin/bash.exe"
    } else {
        "/bin/bash"
    };
    let wrapped = if cfg!(windows) {
        format!(
            "export PATH=\"/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH\"; {}",
            command
        )
    } else {
        command.to_string()
    };
    let mut cmd = crate::vision::command(bash);
    cmd.arg("-lc").arg(wrapped);
    // Windows wording stays verbatim; only the Linux twin differs.
    let unavailable = if cfg!(windows) {
        "msys2 bash not available for SLI terminal"
    } else {
        "bash not available for SLI terminal"
    };
    run_with_timeout(prepare(cmd, dir), timeout, unavailable)
}

/// Full terminal run in `repo_root`: validate → execute → respond.
pub fn run_in(repo_root: &Path, command: &str) -> TerminalResponse {
    let started = Instant::now();
    let validated = validate(command);
    let (allowed, (exit, stdout, stderr)) = match validated {
        Ok(_) => {
            let r = execute_in(Some(repo_root), command);
            (true, r)
        }
        Err(msg) => (false, (None, String::new(), msg)),
    };
    let duration_ms = started.elapsed().as_millis();
    TerminalResponse {
        command: command.trim().to_string(),
        allowed,
        stdout,
        stderr,
        exit_code: exit,
        duration_ms,
    }
}

/// [`run`] plus the Tracker audit the HTTP/Topcoat handlers record.
/// Blocking (child process + file IO): async handlers must call this via
/// `tokio::task::spawn_blocking`, never inline on a tokio worker.
pub fn run_and_audit(
    command: &str,
    repo_root: &std::path::Path,
    data_dir: &std::path::Path,
) -> TerminalResponse {
    let resp = run_in(repo_root, command);
    let mut tracker = crate::tracker::TrackerStore::load(repo_root, data_dir).unwrap_or_default();
    let status = if resp.allowed && resp.exit_code == Some(0) {
        "closed"
    } else if resp.allowed {
        "error"
    } else {
        "blocked"
    };
    let _ = tracker.push(
        data_dir,
        TrackerRecord::new(
            "command",
            command.to_string(),
            format!("exit={:?} ms={}", resp.exit_code, resp.duration_ms),
            status,
        ),
    );
    resp
}

/// Audit a terminal run into the tracker store (best effort).
pub fn audit(resp: &TerminalResponse, data_dir: &std::path::Path) {
    let mut store = crate::tracker::TrackerStore::default();
    let status = if resp.allowed && resp.exit_code == Some(0) {
        "ok"
    } else if resp.allowed {
        "error"
    } else {
        "blocked"
    };
    let record = TrackerRecord::new(
        "command",
        resp.command.clone(),
        format!("exit={:?} ms={}", resp.exit_code, resp.duration_ms),
        status,
    );
    let _ = store.push(data_dir, record);
    let _ = store;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_accepts_echo_and_rejects_injection() {
        assert!(validate("echo hello").is_ok());
        assert!(validate("cargo --version").is_ok());
        assert!(validate("cargo test").is_ok());
        assert!(validate("cargo fmt -- --check").is_ok());
        assert!(validate("git status").is_ok());
        assert!(validate("ls -la").is_ok());
        assert!(validate("echo hi; rm -rf /").is_err());
        assert!(validate("$(rm -rf /)").is_err());
        assert!(validate("rm -rf /").is_err());
        assert!(validate("").is_err());
        assert!(validate("bash").is_err());
        assert!(validate("cat README.md").is_err());
        assert!(validate("cargo run").is_err());
        assert!(validate("cargo xtask products").is_ok());
        assert!(validate("cargo bench").is_ok());
        assert!(validate("git push").is_err());
        assert!(validate("echo ../secret").is_err());
    }

    #[test]
    fn run_echo_is_allowed() {
        let resp = run_in(Path::new("."), "echo gsv");
        assert!(resp.allowed);
        assert_eq!(resp.exit_code, Some(0));
        assert!(resp.stdout.contains("gsv"));
    }

    #[test]
    fn validate_rejects_absolute_paths_for_ls_and_cat() {
        assert!(validate("ls -la").is_ok());
        assert!(validate("ls docs/gsv").is_ok());
        assert!(validate("ls .").is_ok());
        for cmd in [
            "ls /etc",
            "ls /s/rust/poolAI",
            "ls S:/rust/poolAI",
            "ls -la /etc",
            "cat /etc/passwd",
            "cat S:/rust/poolAI/Cargo.toml",
        ] {
            let err = validate(cmd).expect_err(cmd);
            assert!(err.contains("absolute paths"), "{cmd}: {err}");
        }
        // Relative `cat` is still simply not whitelisted.
        assert!(validate("cat README.md")
            .expect_err("cat relative")
            .contains("not in whitelist"));
    }

    #[test]
    fn execute_times_out_and_kills_the_child() {
        // `sleep` is not whitelisted; execute_with_timeout is the raw runner
        // under run(), exercised directly with a short cap.
        let started = Instant::now();
        let (exit, _stdout, stderr) =
            execute_with_timeout(None, "sleep 30", Duration::from_millis(200));
        assert_eq!(exit, None);
        assert!(stderr.contains("timed out"), "{stderr}");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "timeout must not wait for the child: {:?}",
            started.elapsed()
        );
    }

    #[test]
    fn run_injection_is_blocked_without_execution() {
        let resp = run_in(Path::new("."), "echo safe; echo bad");
        assert!(!resp.allowed);
        assert!(resp.stderr.contains("forbidden"));
    }
}
