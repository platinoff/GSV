//! VDT products picker — environment discovery, select, confined open, scan.
//!
//! Same merge as `cargo xtask products` (workspace folders ∪ sibling git ∪ kit).
//! Open path is an id in the discovered set.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// One discovered environment project (same columns as `cargo xtask products`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProductRow {
    pub id: String,
    pub name: String,
    pub path: String,
    pub kind: String,
    pub registered: bool,
    pub source: String,
    pub git: bool,
    pub cargo: bool,
    /// `host` = this GSV crate (the rust-folder brain). `plugin` = every other tree.
    pub role: String,
    /// Plugin nested under the kit (historical Telenetis layout; the tree now
    /// lives at `S:/rust/telenetis` as a sibling).
    pub nested: bool,
    /// Cargo `target/` for this tree. Drain uses this dir; never share with another plugin.
    pub target_dir: String,
    /// Host-only live copy (`target/live/`). Do not kill before GSV `cargo test`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_dir: Option<String>,
}

/// Auto-parse of a selected product (no `cargo test`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProductScan {
    pub ok: bool,
    pub id: String,
    pub git_head: String,
    pub git_status_short: String,
    pub kind: String,
    pub registered: bool,
    pub handoff_exists: bool,
    pub next_exists: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cargo_name: Option<String>,
    /// Keep-live heartbeat file (llama-rs only); `heartbeat_alive` mirrors age ≤ 60s.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heartbeat_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heartbeat_alive: Option<bool>,
    pub role: String,
    pub nested: bool,
    pub target_dir: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_dir: Option<String>,
}

/// Display path as `S:/rust/...` (`/` not `\`).
pub fn display_path(p: &Path) -> String {
    let raw = p.to_string_lossy();
    let stripped = raw.strip_prefix("\\\\?\\").unwrap_or(&raw);
    stripped.replace('\\', "/")
}

fn canon_key(p: &Path) -> String {
    fs::canonicalize(p)
        .map(|c| display_path(&c).to_lowercase())
        .unwrap_or_else(|_| display_path(p).to_lowercase())
}

fn slug_of(path: &Path) -> String {
    path.file_name()
        .map(|s| {
            s.to_string_lossy()
                .to_lowercase()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect()
        })
        .unwrap_or_default()
}

/// Per-`discover` constants: the kit's canonical key and the lowercased
/// PRODUCTS.md text. Rebuilt once per call instead of once per row.
struct DiscoverCtx {
    kit_key: String,
    products_md: String,
}

fn discover_ctx(kit_root: &Path) -> DiscoverCtx {
    DiscoverCtx {
        kit_key: canon_key(kit_root),
        products_md: fs::read_to_string(kit_root.join("docs/gsv/PRODUCTS.md"))
            .unwrap_or_default()
            .to_ascii_lowercase(),
    }
}

/// Plugin ids that contain the GSV-only `agi` skill (kit must not copy into plugins).
pub fn kit_skill_leaked_into_plugins(kit_root: &Path) -> Vec<String> {
    discover(kit_root)
        .into_iter()
        .filter(|r| r.role == "plugin")
        .filter_map(|r| {
            let p = PathBuf::from(&r.path);
            if p.join(".agents/skills/agi").is_dir() || p.join(".cursor/skills/agi").is_dir() {
                Some(r.id)
            } else {
                None
            }
        })
        .collect()
}

fn is_registered(ctx: &DiscoverCtx, id: &str) -> bool {
    let needle = format!("| **{id}**").to_ascii_lowercase();
    ctx.products_md.contains(&needle)
}

fn has_git(path: &Path) -> bool {
    let g = path.join(".git");
    g.is_dir() || g.is_file()
}

fn workspace_paths(kit_root: &Path) -> Vec<PathBuf> {
    let text = fs::read_to_string(kit_root.join("gsv.code-workspace")).unwrap_or_default();
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    let Some(folders) = v.get("folders").and_then(Value::as_array) else {
        return Vec::new();
    };
    folders
        .iter()
        .filter_map(|f| f.get("path").and_then(Value::as_str))
        .filter(|rel| !rel.is_empty())
        .map(|rel| {
            if rel == "." {
                kit_root.to_path_buf()
            } else {
                kit_root.join(rel)
            }
        })
        .collect()
}

fn sibling_git_dirs(kit_root: &Path) -> Vec<PathBuf> {
    let Some(parent) = kit_root.parent() else {
        return Vec::new();
    };
    let Ok(rd) = fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = rd
        .flatten()
        .filter(|e| {
            let p = e.path();
            // file_type comes from the enumeration; only symlinks pay a stat.
            let is_dir = match e.file_type() {
                Ok(ft) if ft.is_symlink() => p.is_dir(),
                Ok(ft) => ft.is_dir(),
                Err(_) => false,
            };
            is_dir && has_git(&p)
        })
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

fn push_row(
    ctx: &DiscoverCtx,
    path: &Path,
    source: &str,
    seen: &mut HashSet<String>,
    out: &mut Vec<ProductRow>,
) {
    if !path.is_dir() {
        return;
    }
    // One canonicalize per row: the dedup key, display path, role/nested test
    // and target/live dirs all reuse it (previously ~6 canonicalize calls).
    let canon = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let key = display_path(&canon).to_lowercase();
    if !seen.insert(key.clone()) {
        return;
    }
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "unknown".into());
    let id = slug_of(path);
    let git = has_git(path);
    let cargo = path.join("Cargo.toml").is_file();
    let node = path.join("package.json").is_file();
    let kind = if cargo {
        "rust"
    } else if node {
        "node"
    } else if git {
        "git"
    } else {
        "folder"
    };
    let role = if key == ctx.kit_key { "host" } else { "plugin" };
    let nested = role == "plugin" && key.starts_with(&format!("{}/", ctx.kit_key));
    out.push(ProductRow {
        registered: is_registered(ctx, &id),
        id,
        name,
        path: display_path(&canon),
        kind: kind.into(),
        source: source.into(),
        git,
        cargo,
        role: role.into(),
        nested,
        target_dir: display_path(&canon.join("target")),
        live_dir: (role == "host").then(|| display_path(&canon.join("target/live"))),
    });
}

/// Discover environment projects (workspace → siblings → kit). Dedup by path.
/// Kit-wiring audit (Kit-Eco 3): a registered plugin window must load the GSV
/// kit from its root `opencode.json` — `instructions[0]` = `S:/rust/GSV/AGENTS.md`,
/// kit skills (native V2 `skills` array or V1 `skills.paths`), and
/// `mcp.gsv_mcp_openbot` (native V2 `mcp.servers` or V1 flat `mcp`) stdio on
/// `target/live/gsv-mcp.exe --repo-root S:/rust/GSV`. Kit-Eco 2 adds the other
/// two clients: `.cursor/mcp.json` (hub HTTP :9999/mcp; Grok Build kept the
/// `.cursor` paths after the 2026-11-30 rename) and `.grok/config.toml`
/// (hub stdio + kit skills). Returns `ok`, `missing`,
/// or `drift:<why>`; the host row and nested plugins are audited as `na` by the
/// caller (the kit itself is the canon — the former nested Telenetis now lives
/// in its own sibling plugin tree and is audited like every other plugin).
pub fn wiring_status(root: &Path) -> String {
    let file = root.join("opencode.json");
    let Ok(text) = fs::read_to_string(&file) else {
        return "missing".to_string();
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return "drift:opencode.json unparseable".to_string();
    };
    let mut why: Vec<String> = Vec::new();
    let norm = |s: &str| s.replace('\\', "/");
    if v.get("instructions")
        .and_then(|i| i.get(0))
        .and_then(|s| s.as_str())
        .map(norm)
        .as_deref()
        != Some("S:/rust/GSV/AGENTS.md")
    {
        why.push("instructions[0] != S:/rust/GSV/AGENTS.md".to_string());
    }
    let skills = v.get("skills");
    let skills_ok = skills
        .and_then(|s| s.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str())
                .any(|s| norm(s) == "S:/rust/GSV/.agents/skills")
        })
        .unwrap_or(false)
        || skills
            .and_then(|s| s.get("paths"))
            .and_then(|p| p.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str())
                    .any(|s| norm(s) == "S:/rust/GSV/.agents/skills")
            })
            .unwrap_or(false);
    if !skills_ok {
        why.push("skills lacks GSV kit (V2 array or V1 skills.paths)".to_string());
    }
    let mcp = v.get("mcp");
    let mcp_node = mcp.map(|m| m.get("servers").unwrap_or(m));
    let cmd: Vec<String> = mcp_node
        .and_then(|m| m.get("gsv_mcp_openbot"))
        .and_then(|m| m.get("command"))
        .and_then(|c| c.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str())
                .map(norm)
                .collect::<Vec<String>>()
        })
        .unwrap_or_default();
    let exe_ok = cmd
        .first()
        .map(|c| c.ends_with("target/live/gsv-mcp.exe") && c.contains("S:/rust/GSV"))
        .unwrap_or(false);
    let repo_ok = cmd.iter().any(|a| a == "--repo-root") && cmd.iter().any(|a| a == "S:/rust/GSV");
    if !(exe_ok && repo_ok) {
        why.push(format!("mcp.gsv_mcp_openbot {:?}", cmd));
    }
    // Kit-Eco 2: Cursor folder MCP (hub HTTP) + Grok overlay (stdio + kit skills).
    let cursor = fs::read_to_string(root.join(".cursor/mcp.json")).unwrap_or_default();
    if !cursor.contains("127.0.0.1:9999/mcp") {
        why.push(".cursor/mcp.json lacks hub http://127.0.0.1:9999/mcp".to_string());
    }
    let grok = fs::read_to_string(root.join(".grok/config.toml")).unwrap_or_default();
    if !(grok.contains("gsv-mcp.exe") && grok.contains("S:/rust/GSV/.agents/skills")) {
        why.push(".grok/config.toml lacks hub stdio / kit skills".to_string());
    }
    if why.is_empty() {
        "ok".to_string()
    } else {
        format!("drift:{}", why.join("; "))
    }
}

pub fn discover(kit_root: &Path) -> Vec<ProductRow> {
    let ctx = discover_ctx(kit_root);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for p in workspace_paths(kit_root) {
        push_row(&ctx, &p, "workspace", &mut seen, &mut out);
    }
    for p in sibling_git_dirs(kit_root) {
        push_row(&ctx, &p, "sibling", &mut seen, &mut out);
    }
    push_row(&ctx, kit_root, "kit", &mut seen, &mut out);
    out
}

/// Find a discovered row by id.
pub fn lookup<'a>(rows: &'a [ProductRow], id: &str) -> Option<&'a ProductRow> {
    rows.iter().find(|r| r.id == id)
}

fn git_capture(cwd: &Path, args: &[&str]) -> String {
    crate::vision::command("git")
        .current_dir(cwd)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn parse_cargo_name(toml: &Path) -> Option<String> {
    let text = fs::read_to_string(toml).ok()?;
    let mut in_package = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_package = t == "[package]";
            continue;
        }
        if in_package {
            if let Some(rest) = t.strip_prefix("name") {
                // Only a plain `name = "…"` key — not `name.workspace`,
                // `namespaced`, … (mirror of fingerprint PH-S2633).
                if !rest.starts_with([' ', '\t', '=']) {
                    continue;
                }
                let rest = rest.trim().trim_start_matches('=').trim();
                let name = rest.trim_matches('"').trim_matches('\'').trim();
                if !name.is_empty() {
                    return Some(name.to_string());
                }
            }
        }
    }
    None
}

/// Metadata scan of one discovered id (git / HANDOFF / Cargo name). No `cargo test`.
pub fn scan(kit_root: &Path, id: &str) -> Result<ProductScan, String> {
    let rows = discover(kit_root);
    let row = lookup(&rows, id).ok_or_else(|| "unknown product".to_string())?;
    let path = PathBuf::from(&row.path);
    let handoff_exists = path.join("docs/HANDOFF_NEW_SESSION.md").is_file()
        || path
            .join("docs/development/HANDOFF_NEW_SESSION.md")
            .is_file()
        || path.join("AGENTS.md").is_file();
    let next_exists = path.join("docs/NEXT_SESSION_PROMPT.md").is_file()
        || path
            .join("docs/development/NEXT_SESSION_PROMPT.md")
            .is_file()
        || path.join("docs/ROADMAP.md").is_file();
    let cargo_name = if row.cargo {
        parse_cargo_name(&path.join("Cargo.toml"))
    } else {
        None
    };
    let (heartbeat_path, heartbeat_alive) = heartbeat_of(&row.id, &path);
    Ok(ProductScan {
        ok: true,
        id: row.id.clone(),
        git_head: git_capture(&path, &["rev-parse", "--short", "HEAD"]),
        git_status_short: git_capture(&path, &["status", "-sb"]),
        kind: row.kind.clone(),
        registered: row.registered,
        handoff_exists,
        next_exists,
        cargo_name,
        heartbeat_path,
        heartbeat_alive,
        role: row.role.clone(),
        nested: row.nested,
        target_dir: row.target_dir.clone(),
        live_dir: row.live_dir.clone(),
    })
}

/// Heartbeat enrichment for keep-live products (llama-rs today). Resolves the
/// `LLAMA_HEARTBEAT_PATH` override else `<root>/target/live/llama_heartbeat.json`
/// — the file `keep_live` reads — and mirrors its freshness (age ≤ 60s) using the
/// same [`keep_live::heartbeat_fresh`] helper so the scan and the box agree.
fn heartbeat_of(id: &str, root: &Path) -> (Option<String>, Option<bool>) {
    if id != "llama-rs" {
        return (None, None);
    }
    let path = std::env::var_os("LLAMA_HEARTBEAT_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target/live/llama_heartbeat.json"));
    let alive = crate::boxes::keep_live::heartbeat_fresh(&path, now_unix());
    (Some(display_path(&path)), Some(alive))
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn cmd_on_path(name: &str) -> bool {
    let Ok(path) = std::env::var("PATH") else {
        return false;
    };
    for dir in std::env::split_paths(&path) {
        for cand in [
            dir.join(name),
            dir.join(format!("{name}.exe")),
            dir.join(format!("{name}.cmd")),
        ] {
            if cand.is_file() {
                return true;
            }
        }
    }
    false
}

/// Open a discovered product folder (`cursor` if on PATH, else `explorer`).
///
/// Lookup is by id in [`discover`] — traversal is impossible. Cargo-test
/// harnesses skip the spawn (same `/deps/` gate as update apply).
pub fn open_folder(kit_root: &Path, id: &str) -> Result<String, String> {
    let rows = discover(kit_root);
    let row = lookup(&rows, id).ok_or_else(|| "unknown product".to_string())?;
    let how = if cmd_on_path("cursor") {
        "cursor"
    } else {
        "explorer"
    };
    if crate::boxes::update::is_cargo_test_harness() {
        return Ok(how.to_string());
    }
    let mut cmd = if how == "cursor" {
        crate::vision::command("cursor")
    } else {
        crate::vision::command("explorer.exe")
    };
    cmd.arg(&row.path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.spawn().map_err(|e| e.to_string())?;
    Ok(how.to_string())
}

/// `GET /api/products` wire.
pub fn wire(kit_root: &Path, selected: Option<&str>) -> Value {
    json!({
        "ok": true,
        "products": discover(kit_root),
        "selected": selected,
    })
}

/// Card wire: list + optional scan of the current selection.
pub fn card_wire(kit_root: &Path, selected: Option<&str>) -> Value {
    let mut w = wire(kit_root, selected);
    if let Some(id) = selected {
        if let Ok(scan) = scan(kit_root, id) {
            w["scan"] = json!(scan);
        }
    }
    w
}

/// One inventory row per discovered product — best-effort, never fails hard.
/// Renders HEAD / branch line, dirty count, ahead/behind and last-commit age
/// per repo so the owner can scan ecosystem states in one command.
pub fn state(kit_root: &Path) -> Value {
    let rows = discover(kit_root);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let path = PathBuf::from(&row.path);
        let head = git_capture(&path, &["rev-parse", "--short", "HEAD"]);
        let dirty = if row.git {
            git_capture(&path, &["status", "--porcelain"])
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count()
        } else {
            0
        };
        let sb = git_capture(&path, &["status", "-sb"]);
        let branch_line = sb.lines().next().unwrap_or("").trim().to_string();
        let (ahead, behind) = parse_ahead_behind(&branch_line);
        let last_commit_ts = git_capture(&path, &["log", "-1", "--format=%ct"])
            .parse::<u64>()
            .ok();
        let crate_version = if row.cargo {
            cargo_version(&path.join("Cargo.toml"))
        } else {
            None
        };
        out.push(json!({
            "id": row.id,
            "path": display_path(&path),
            "kind": row.kind,
            "registered": row.registered,
            "role": row.role,
            "head": if head.is_empty() { Value::Null } else { json!(head) },
            "branch_line": branch_line,
            "dirty": dirty,
            "ahead": ahead,
            "behind": behind,
            "last_commit_age_secs": last_commit_ts.map(|t| now.saturating_sub(t)),
            "crate_version": crate_version,
        }));
    }
    json!({ "ok": true, "generated_ts": now, "products": out })
}

fn parse_ahead_behind(sb: &str) -> (Option<u64>, Option<u64>) {
    let mut ahead = None;
    let mut behind = None;
    let inside = match sb.split_once('[') {
        Some((_, rest)) => rest.split(']').next().unwrap_or(""),
        None => return (None, None),
    };
    for part in inside.split(',') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("ahead ") {
            ahead = v.parse().ok();
        } else if let Some(v) = part.strip_prefix("behind ") {
            behind = v.parse().ok();
        }
    }
    (ahead, behind)
}

fn cargo_version(toml: &Path) -> Option<String> {
    let text = fs::read_to_string(toml).ok()?;
    let mut in_package = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_package = t == "[package]";
            continue;
        }
        if !in_package {
            continue;
        }
        if let Some(rest) = t.strip_prefix("version") {
            if !rest.starts_with([' ', '\t', '=']) {
                continue;
            }
            let v = rest
                .split_once('=')
                .map(|(_, v)| v.trim().trim_matches('"').to_string())?;
            return Some(v);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_path_strips_verbatim_and_backslashes() {
        let p = PathBuf::from("\\\\?\\S:\\rust\\GSV");
        assert_eq!(display_path(&p), "S:/rust/GSV");
    }

    #[test]
    fn parse_cargo_name_ignores_prefixed_and_workspace_keys() {
        let dir = std::env::temp_dir().join(format!("gsv-products-name-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let toml = dir.join("Cargo.toml");
        fs::write(
            &toml,
            "[package]\nname.workspace = true\nnamespace = \"x\"\n",
        )
        .expect("write toml");
        assert_eq!(
            parse_cargo_name(&toml),
            None,
            "prefixed keys must not parse"
        );
        fs::write(&toml, "[package]\nname = \"gsv\"\n").expect("write toml");
        assert_eq!(parse_cargo_name(&toml).as_deref(), Some("gsv"));
        fs::write(&toml, "[package]\nname=\"quoted\"\n").expect("write toml");
        assert_eq!(parse_cargo_name(&toml).as_deref(), Some("quoted"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn heartbeat_of_only_enriches_llama_rs() {
        let _guard = crate::boxes::ENV_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        let root = Path::new("S:/rust/llama-rs");
        assert_eq!(heartbeat_of("gsv", root), (None, None));
        // Override to a never-written path: a live `llama_serve` heartbeat on
        // this box must not flip the no-file freshness expectation.
        let missing = std::env::temp_dir().join(format!(
            "gsv-products-hb-missing-{}.json",
            std::process::id()
        ));
        std::env::set_var("LLAMA_HEARTBEAT_PATH", &missing);
        let (path, alive) = heartbeat_of("llama-rs", root);
        std::env::remove_var("LLAMA_HEARTBEAT_PATH");
        let (_path, alive) = (path.expect("path"), alive.expect("alive"));
        // With no file the freshness mirrors keep_live (false), not a panic.
        assert!(!alive);
        // Default shape still points at the llama-rs live heartbeat.
        let (default_path, _) = heartbeat_of("llama-rs", root);
        assert!(default_path
            .expect("default path")
            .ends_with("target/live/llama_heartbeat.json"));
    }

    #[test]
    fn heartbeat_of_respects_env_override_and_freshness() {
        let _guard = crate::boxes::ENV_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        let dir = std::env::temp_dir().join(format!("gsv-products-hb-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let file = dir.join("heartbeat.json");
        std::env::set_var("LLAMA_HEARTBEAT_PATH", &file);
        fs::write(
            &file,
            format!(
                r#"{{"pid":1,"model":"m","epoch_secs":{},"bin_version":"0.0.0"}}"#,
                now_unix() - 10
            ),
        )
        .expect("write hb");
        let root = Path::new("S:/rust/llama-rs");
        let (path, alive) = heartbeat_of("llama-rs", root);
        let expected = file.to_string_lossy().replace('\\', "/");
        assert_eq!(path.as_deref(), Some(expected.as_str()));
        assert_eq!(alive, Some(true));
        std::env::remove_var("LLAMA_HEARTBEAT_PATH");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn gsv_is_host_with_live_dir() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let rows = discover(&root);
        let gsv = rows.iter().find(|r| r.id == "gsv").expect("gsv");
        assert_eq!(gsv.role, "host");
        assert!(!gsv.nested);
        assert!(gsv.target_dir.replace('\\', "/").ends_with("/GSV/target"));
        assert!(gsv
            .live_dir
            .as_deref()
            .unwrap_or("")
            .replace('\\', "/")
            .ends_with("/GSV/target/live"));
    }

    #[test]
    fn non_gsv_rows_are_plugins_with_own_target() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let rows = discover(&root);
        for row in rows.iter().filter(|r| r.id != "gsv") {
            assert_eq!(row.role, "plugin", "{}", row.id);
            assert!(row.live_dir.is_none(), "{}", row.id);
            assert!(
                row.target_dir.ends_with("/target") || row.target_dir.ends_with("\\target"),
                "{} target={}",
                row.id,
                row.target_dir
            );
            assert!(
                !row.target_dir.contains(".."),
                "target_dir must be canonical: {} {}",
                row.id,
                row.target_dir
            );
            assert_ne!(
                row.target_dir.replace('\\', "/").to_ascii_lowercase(),
                format!("{}/target", gsv_target_prefix(&root)),
                "plugin {} must not share GSV target/",
                row.id
            );
        }
    }

    fn gsv_target_prefix(root: &Path) -> String {
        display_path(&root.join("target"))
            .replace('\\', "/")
            .trim_end_matches("/target")
            .to_string()
    }

    #[test]
    fn telenetis_is_a_sibling_plugin() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let rows = discover(&root);
        if let Some(t) = rows.iter().find(|r| r.id == "telenetis") {
            assert_eq!(t.role, "plugin");
            assert!(
                !t.nested,
                "telenetis was extracted to S:/rust/telenetis — no longer nested under GSV"
            );
        }
    }

    #[test]
    fn kit_agi_skill_stays_out_of_plugins() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let leaked = kit_skill_leaked_into_plugins(&root);
        assert!(
            leaked.is_empty(),
            "agi skill copied into plugins: {leaked:?}"
        );
    }
}
