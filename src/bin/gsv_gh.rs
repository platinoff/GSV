//! `gsv-gh` - run the GitHub CLI with the ecosystem's single git credential.
//!
//! The token is read from the same credential helper `git` uses (never from a
//! repo file or an ambient environment variable), handed to the child only
//! through `GH_TOKEN`, and never printed or persisted. `gh`'s own login store
//! is not touched, so there is exactly one copy of the credential.
//!
//! Usage: `gsv-gh <gh args...>` (built as `target/debug/gsv-gh.exe`).

use std::io::Write;
use std::process::{Command, Stdio};

/// Extracts the `password=` line from `git credential fill` output.
fn parse_password(text: &str) -> Option<String> {
    text.lines()
        .find_map(|line| line.strip_prefix("password="))
        .map(str::trim)
        .filter(|password| !password.is_empty())
        .map(str::to_owned)
}

/// Reads the GitHub token from git's credential helper - the one store the
/// ecosystem already trusts. The token is never echoed.
fn git_credential_token() -> Result<String, String> {
    let mut child = Command::new("git")
        .args(["credential", "fill"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn git: {e}"))?;
    child
        .stdin
        .as_mut()
        .ok_or("git credential stdin unavailable")?
        .write_all(b"protocol=https\nhost=github.com\n\n")
        .map_err(|e| format!("write git credential request: {e}"))?;
    let output = child
        .wait_with_output()
        .map_err(|e| format!("wait git: {e}"))?;
    if !output.status.success() {
        return Err(format!("git credential fill failed ({})", output.status));
    }
    parse_password(&String::from_utf8_lossy(&output.stdout))
        .ok_or_else(|| "git credential helper returned no github.com password".to_string())
}

/// Finds the GitHub CLI: `GH_BIN`, then `gh` on PATH, then the standard
/// Windows install location.
fn gh_bin() -> Result<std::path::PathBuf, String> {
    if let Some(path) = std::env::var_os("GH_BIN") {
        return Ok(path.into());
    }
    let exe = if cfg!(windows) { "gh.exe" } else { "gh" };
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join(exe);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    #[cfg(windows)]
    if let Some(program_files) = std::env::var_os("ProgramFiles") {
        let candidate = std::path::PathBuf::from(program_files)
            .join("GitHub CLI")
            .join("gh.exe");
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err("GitHub CLI not found (set GH_BIN or put gh on PATH)".to_string())
}

fn run() -> Result<i32, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let token = git_credential_token()?;
    let gh = gh_bin()?;
    let status = Command::new(gh)
        .args(&args)
        .env("GH_TOKEN", token)
        // The ambient GITHUB_TOKEN may be stale; the git credential is the
        // single source of truth.
        .env_remove("GITHUB_TOKEN")
        .status()
        .map_err(|e| format!("spawn gh: {e}"))?;
    Ok(status.code().unwrap_or(1))
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(code) => std::process::ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(error) => {
            eprintln!("gsv-gh: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_line_is_extracted_without_neighbours() {
        let text = "protocol=https\nhost=github.com\nusername=platinoff\npassword=ghp_example\n";
        assert_eq!(parse_password(text).as_deref(), Some("ghp_example"));
    }

    #[test]
    fn crlf_and_surrounding_space_are_trimmed() {
        assert_eq!(parse_password("password=abc\r\n").as_deref(), Some("abc"));
        assert_eq!(parse_password("password= abc \n").as_deref(), Some("abc"));
    }

    #[test]
    fn missing_or_empty_password_is_none() {
        assert_eq!(parse_password("protocol=https\nhost=github.com\n"), None);
        assert_eq!(parse_password("password=\n"), None);
        assert_eq!(parse_password(""), None);
    }
}
