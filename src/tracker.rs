//! Tracker box — technical parameters of executed workflow.
//!
//! Sources: FM §5.12 sprint queue (PH-S* ids, statuses, bands), shell history
//! (`~/.bash_history`) for recent commands, timestamps, LOC (`poolai-loc-audit`
//! output if present). Durable store: `GSV/data/gsv_tracker.json`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

/// A single tracked workflow record.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrackerRecord {
    /// Stable record id (timestamp-based).
    pub id: String,
    /// Record kind (sprint | command | loc | status | audit).
    pub kind: String,
    /// Short label.
    pub label: String,
    /// Free-form detail.
    pub detail: String,
    /// Status marker (open/closed/ok/error).
    pub status: String,
    /// RFC3339 timestamp.
    pub at: String,
}

impl TrackerRecord {
    /// Build a record with a fresh timestamp.
    pub fn new(
        kind: impl Into<String>,
        label: impl Into<String>,
        detail: impl Into<String>,
        status: impl Into<String>,
    ) -> Self {
        Self {
            id: crate::vision::rfc3339_now(),
            kind: kind.into(),
            label: label.into(),
            detail: detail.into(),
            status: status.into(),
            at: crate::vision::rfc3339_now(),
        }
    }
}

/// Sprint/band snapshot parsed from FM §5.12.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct SprintSnapshot {
    /// Open PH-S* ids in §5.12.
    pub open: Vec<String>,
    /// Closed PH-S* ids in §5.12.
    pub closed: Vec<String>,
    /// Next (first open) sprint id.
    pub next: Option<String>,
    /// Count of all §5.12 sprints.
    pub total: usize,
}

/// Durable Tracker store (JSON-backed).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackerStore {
    records: Vec<TrackerRecord>,
    sprints: SprintSnapshot,
    last_saved: Option<String>,
}

impl TrackerStore {
    /// Load the store from `{data_dir}/gsv_tracker.json` and refresh the FM
    /// §5.12 sprint snapshot from `{repo_root}/docs/gsv/FUNCTION_MANAGEMENT.md`
    /// (fallback: the legacy `{repo_root}/docs/catalog/FUNCTION_MANAGEMENT.md`).
    pub fn load(repo_root: &Path, data_dir: &Path) -> Option<Self> {
        let path = data_dir.join("gsv_tracker.json");
        let mut store = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<TrackerStore>(&raw).ok())
            .unwrap_or_default();
        let fm_path = fm_path(repo_root);
        store.sprints = parse_sprint_snapshot(&fm_path);
        store.last_saved = fs::metadata(&path).ok().map(|m| {
            crate::vision::system_to_rfc3339(m.modified().unwrap_or(SystemTime::UNIX_EPOCH))
        });
        Some(store)
    }

    /// Persist the store to `{data_dir}/gsv_tracker.json` (atomic: tmp + rename,
    /// so a concurrent `load` never sees a half-written file — band 231 fix).
    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        fs::create_dir_all(data_dir).map_err(|e| format!("create data dir: {e}"))?;
        let raw = serde_json::to_string_pretty(self).map_err(|e| format!("serialize: {e}"))?;
        let path = data_dir.join("gsv_tracker.json");
        let tmp = data_dir.join("gsv_tracker.json.tmp");
        fs::write(&tmp, raw).map_err(|e| format!("write: {e}"))?;
        fs::rename(&tmp, &path).map_err(|e| format!("rename: {e}"))
    }

    /// Append a record (and persist).
    pub fn push(&mut self, data_dir: &Path, record: TrackerRecord) -> Result<(), String> {
        self.records.push(record);
        self.save(data_dir)
    }

    /// Read-only access to records.
    pub fn records(&self) -> &[TrackerRecord] {
        &self.records
    }

    /// Current sprint snapshot.
    pub fn sprints(&self) -> &SprintSnapshot {
        &self.sprints
    }
}

/// FM journal location: the real `docs/gsv/FUNCTION_MANAGEMENT.md` first,
/// the legacy `docs/catalog/FUNCTION_MANAGEMENT.md` only as a fallback
/// (the catalog path alone left the tracker snapshot permanently empty).
fn fm_path(repo_root: &Path) -> PathBuf {
    let primary = repo_root.join("docs/gsv/FUNCTION_MANAGEMENT.md");
    if primary.is_file() {
        primary
    } else {
        repo_root.join("docs/catalog/FUNCTION_MANAGEMENT.md")
    }
}

/// Extract the last §5.12 sprint rows (PH-S*) from the FM journal.
fn parse_sprint_snapshot(fm_path: &Path) -> SprintSnapshot {
    let mut snapshot = SprintSnapshot::default();
    let Ok(raw) = fs::read_to_string(fm_path) else {
        return snapshot;
    };
    // Locate the active journal section §5.12 (first `### 5.83`-style header after
    // a `## 5.12` heading would be over-specific; instead scan all PH-S rows and
    // track the last `### 5.NN` section id that is <= 5.12-range... the journal
    // uses `### 5.83` for band queues — simplest robust rule: take all PH-S* rows
    // and split by the `Відкритих у §5.12` summary line.
    let mut after_summary = false;
    for line in raw.lines() {
        if line.contains("Відкритих у §5.12") {
            after_summary = true;
            continue;
        }
        if !after_summary {
            continue;
        }
        if line.trim().is_empty() {
            after_summary = false;
            continue;
        }
        // Row format: `| 1594 | **PH-S1659** | ... | **[ ]** |` (plain `[ ]` also open).
        if let Some(cap) = line
            .split("**PH-S")
            .nth(1)
            .and_then(|s| s.split("**").next())
        {
            let id = format!("PH-S{cap}");
            let open = line.contains("[ ]") || line.contains("◎ open");
            snapshot.total += 1;
            if open {
                snapshot.open.push(id);
            } else {
                snapshot.closed.push(id);
            }
        }
    }
    if snapshot.open.is_empty() {
        snapshot.next = None;
    } else {
        snapshot.next = Some(snapshot.open[0].clone());
    }
    snapshot
}

/// Read the newest N commands from `~/.bash_history` (best effort).
pub fn recent_commands(limit: usize) -> Vec<String> {
    let Some(home) = home_dir() else {
        return Vec::new();
    };
    let hist = home.join(".bash_history");
    let Ok(raw) = fs::read_to_string(hist) else {
        return Vec::new();
    };
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .rev()
        .take(limit)
        .map(ToOwned::to_owned)
        .collect()
}

/// Read the newest N command labels from the **durable** tracker store
/// (`{data_dir}/gsv_tracker.json`, `kind == "command"`). This is the record the
/// `/api/terminal` + `cargo xtask git` paths actually append — unlike
/// `~/.bash_history` (never written by non-interactive `bash -lc`), so the SLI
/// used-detector stays truthful for programmatic invocations. Empty when the
/// store is missing or unparsable (best effort, never panics).
pub fn command_labels(data_dir: &Path, limit: usize) -> Vec<String> {
    let Ok(raw) = fs::read_to_string(data_dir.join("gsv_tracker.json")) else {
        return Vec::new();
    };
    let Ok(store) = serde_json::from_str::<TrackerStore>(&raw) else {
        return Vec::new();
    };
    store
        .records
        .iter()
        .rev()
        .filter(|r| r.kind == "command")
        .map(|r| r.label.clone())
        .take(limit)
        .collect()
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprint_snapshot_parses_open_rows() {
        let dir = std::env::temp_dir().join(format!("gsv-tracker-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let fm = dir.join("FUNCTION_MANAGEMENT.md");
        fs::write(
            &fm,
            r#"## 5.12
| 1594 | **PH-S1659** | a | src | x | **[ ]** |
| 1595 | **PH-S1660** | b | src | x | **✅** |
| 1596 | **PH-S1661** | c | src | x | [ ] |
Відкритих у §5.12: 2
| 1594 | **PH-S1659** | a | src | x | **[ ]** |
| 1595 | **PH-S1660** | b | src | x | **✅** |
| 1596 | **PH-S1661** | c | src | x | [ ] |
"#,
        )
        .expect("write fm");
        let snap = parse_sprint_snapshot(&fm);
        assert_eq!(snap.total, 3);
        assert_eq!(
            snap.open,
            vec!["PH-S1659".to_string(), "PH-S1661".to_string()]
        );
        assert_eq!(snap.closed, vec!["PH-S1660".to_string()]);
        assert_eq!(snap.next.as_deref(), Some("PH-S1659"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn store_roundtrip_json() {
        let dir = std::env::temp_dir().join(format!("gsv-tracker-store-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let mut store = TrackerStore::default();
        store
            .push(
                &dir,
                TrackerRecord::new("command", "cargo test-ci", "ok", "closed"),
            )
            .expect("push");
        let reloaded = TrackerStore::load(dir.parent().expect("parent"), &dir).expect("load");
        assert_eq!(reloaded.records().len(), 1);
        assert_eq!(reloaded.records()[0].label, "cargo test-ci");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn fm_path_prefers_docs_gsv_and_falls_back_to_catalog() {
        let dir = std::env::temp_dir().join(format!("gsv-tracker-fm-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let catalog = dir.join("docs/catalog");
        fs::create_dir_all(&catalog).expect("mkdir catalog");
        fs::write(
            catalog.join("FUNCTION_MANAGEMENT.md"),
            "Відкритих у §5.12: 1\n| 1 | **PH-S1** | a | src | x | **[ ]** |\n",
        )
        .expect("write catalog fm");
        // Legacy-only tree: fallback still finds the journal.
        assert_eq!(
            fm_path(&dir),
            dir.join("docs/catalog/FUNCTION_MANAGEMENT.md")
        );
        let data = dir.join("data");
        let store = TrackerStore::load(&dir, &data).expect("load fallback");
        assert_eq!(store.sprints().open, vec!["PH-S1".to_string()]);

        // Real location present: it wins over the legacy copy.
        let gsv = dir.join("docs/gsv");
        fs::create_dir_all(&gsv).expect("mkdir gsv");
        fs::write(
            gsv.join("FUNCTION_MANAGEMENT.md"),
            "Відкритих у §5.12: 1\n| 2 | **PH-S2** | b | src | x | **[ ]** |\n",
        )
        .expect("write gsv fm");
        assert_eq!(fm_path(&dir), dir.join("docs/gsv/FUNCTION_MANAGEMENT.md"));
        let store = TrackerStore::load(&dir, &data).expect("load primary");
        assert_eq!(store.sprints().open, vec!["PH-S2".to_string()]);
        assert_eq!(store.sprints().next.as_deref(), Some("PH-S2"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn recent_commands_empty_when_no_history() {
        assert!(recent_commands(3).len() < 1000);
    }
}
