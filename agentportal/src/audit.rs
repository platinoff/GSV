//! Append-only audit log in the data dir (outside the repo).
//!
//! Every pairing action (init, bind, unbind, serve start) lands here with
//! a unix timestamp, so what a paired agent was granted — and when it was
//! revoked — is inspectable after the fact. No secrets are ever logged.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::config::now_unix;

pub fn log(path: &Path, event: &str, detail: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("open {}: {e}", path.display()))?;
    writeln!(file, "{} {} {}", now_unix(), event, detail)
        .map_err(|e| format!("write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_appends_lines() {
        let dir =
            std::env::temp_dir().join(format!("gsv-agentportal-audit-test-{}", std::process::id()));
        let path = dir.join("audit.log");
        log(&path, "bind", "agent=muse workspace=/x").unwrap();
        log(&path, "unbind", "agent=muse").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().count(), 2);
        assert!(text.contains("bind agent=muse"));
        assert!(text.contains("unbind agent=muse"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
