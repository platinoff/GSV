//! Git identity-mask checks, read-only.
//!
//! The portal reports what git would attribute work to in the bound
//! workspace (version, `user.name`, `user.email`, remotes, workspace
//! existence). It never writes git config — global or local — in this
//! band; applying a per-agent mask (repo-local `user.name`/`user.email`
//! only, never `--global`) is a later band behind an explicit owner yes.

use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitMask {
    pub git_version: Option<String>,
    pub user_name: Option<String>,
    pub user_email: Option<String>,
    pub remotes: Vec<(String, String)>,
    pub workspace_exists: bool,
    pub workspace_is_git_repo: bool,
}

/// `git --version` output -> bare version, e.g. `2.50.0`.
pub fn parse_git_version(output: &str) -> Option<String> {
    output
        .trim()
        .strip_prefix("git version ")
        .map(|v| v.split_whitespace().next().unwrap_or(v).to_string())
}

/// `git remote -v` output -> (name, url) pairs, fetch lines only,
/// de-duplicated in first-seen order.
pub fn parse_remotes(output: &str) -> Vec<(String, String)> {
    let mut remotes: Vec<(String, String)> = Vec::new();
    for line in output.lines() {
        let mut parts = line.split_whitespace();
        let (Some(name), Some(url)) = (parts.next(), parts.next()) else {
            continue;
        };
        if parts.next() == Some("(push)") {
            continue;
        }
        let pair = (name.to_string(), url.to_string());
        if !remotes.contains(&pair) {
            remotes.push(pair);
        }
    }
    remotes
}

fn git_output(args: &[&str], cwd: Option<&Path>) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// Inspect the mask git presents in `workspace` (or the current dir when
/// `None`). Read-only: `git config` is only ever queried, never set.
pub fn inspect(workspace: Option<&Path>) -> GitMask {
    let workspace_exists = workspace.map(|w| w.is_dir()).unwrap_or(false);
    // A named-but-missing workspace must not fall back to the process cwd:
    // that would report another repo's identity/remotes as the mask.
    let missing = workspace.is_some() && !workspace_exists;
    let cwd = workspace.filter(|w| w.is_dir());
    GitMask {
        git_version: git_output(&["--version"], None).and_then(|out| parse_git_version(&out)),
        user_name: if missing {
            None
        } else {
            git_output(&["config", "user.name"], cwd)
        },
        user_email: if missing {
            None
        } else {
            git_output(&["config", "user.email"], cwd)
        },
        remotes: if missing {
            Vec::new()
        } else {
            git_output(&["remote", "-v"], cwd)
                .map(|out| parse_remotes(&out))
                .unwrap_or_default()
        },
        workspace_exists,
        workspace_is_git_repo: cwd.map(|w| w.join(".git").exists()).unwrap_or(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_git_version() {
        assert_eq!(
            parse_git_version("git version 2.50.0\n").as_deref(),
            Some("2.50.0")
        );
        assert_eq!(
            parse_git_version("git version 2.43.0.windows.1").as_deref(),
            Some("2.43.0.windows.1")
        );
        assert_eq!(parse_git_version("not git"), None);
    }

    #[test]
    fn parses_remotes_fetch_only_deduped() {
        let out = "origin\thttps://github.com/platinoff/gsv-agentportal.git (fetch)\n\
                   origin\thttps://github.com/platinoff/gsv-agentportal.git (push)\n\
                   upstream\tgit@github.com:example/up.git (fetch)\n";
        assert_eq!(
            parse_remotes(out),
            vec![
                (
                    "origin".to_string(),
                    "https://github.com/platinoff/gsv-agentportal.git".to_string()
                ),
                (
                    "upstream".to_string(),
                    "git@github.com:example/up.git".to_string()
                ),
            ]
        );
        assert!(parse_remotes("").is_empty());
    }

    #[test]
    fn inspect_missing_workspace_is_honest() {
        let mask = inspect(Some(Path::new("/definitely/not/a/workspace")));
        assert!(!mask.workspace_exists);
        assert!(!mask.workspace_is_git_repo);
        assert!(mask.remotes.is_empty());
    }
}
