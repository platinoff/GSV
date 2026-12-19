//! Kit-wiring band contracts (Kit-Eco 3, owner 2026-10-15).
//!
//! Every registered, non-nested plugin tree discovered on THIS machine must
//! load the GSV kit from its root `opencode.json` (global-first instructions,
//! kit skills path, hub MCP stdio). On CI the sibling trees simply do not
//! exist, so the loop is honestly empty — same keep-what-is-on-disk pattern
//! as the grid ring.

mod common;
use common::kit_root;

use gsv::boxes::products;
use std::path::Path;

#[test]
fn every_registered_plugin_window_is_wired() {
    let rows = products::discover(&kit_root());
    let mut checked = 0usize;
    for row in rows {
        if row.role != "plugin" || !row.registered || row.nested {
            continue;
        }
        let path = Path::new(&row.path);
        if !path.exists() {
            continue;
        }
        let status = products::wiring_status(path);
        assert_eq!(
            status, "ok",
            "plugin {} ({}) must carry the kit wiring, got {status}",
            row.id, row.path
        );
        checked += 1;
    }
    if checked == 0 {
        eprintln!("kit wiring: no sibling plugin trees on this host (CI) — nothing to audit");
    } else {
        println!("kit wiring: {checked} plugin windows ok");
    }
}

#[test]
fn wiring_status_reports_missing_and_drift() {
    let dir = kit_root().join("target/wiring_audit");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");

    assert_eq!(products::wiring_status(&dir), "missing");

    std::fs::write(dir.join("opencode.json"), "{ not json").unwrap();
    let drift = products::wiring_status(&dir);
    assert!(drift.starts_with("drift:"), "{drift}");
    assert!(drift.contains("unparseable"), "{drift}");

    std::fs::write(dir.join("opencode.json"), "{}").unwrap();
    let drift = products::wiring_status(&dir);
    assert!(drift.contains("instructions"), "{drift}");
    assert!(drift.contains("skills"), "{drift}");
    assert!(drift.contains("mcp.gsv_mcp_openbot"), "{drift}");
    assert!(drift.contains(".cursor/mcp.json"), "{drift}");
    assert!(drift.contains(".grok/config.toml"), "{drift}");

    std::fs::write(
        dir.join("opencode.json"),
        r#"{"instructions":["S:/rust/GSV/AGENTS.md","AGENTS.md"],"skills":{"paths":["S:/rust/GSV/.agents/skills"]},"mcp":{"gsv_mcp_openbot":{"type":"local","command":["S:/rust/GSV/target/live/gsv-mcp.exe","--repo-root","S:/rust/GSV"],"cwd":"S:/rust/GSV"}}}"#,
    )
    .unwrap();
    // Kit-Eco 2 clients: Cursor folder MCP (hub HTTP) + Grok overlay (stdio + kit skills).
    std::fs::create_dir_all(dir.join(".cursor")).unwrap();
    std::fs::write(
        dir.join(".cursor/mcp.json"),
        r#"{"mcpServers":{"gsv_mcp_openbot":{"type":"http","url":"http://127.0.0.1:9999/mcp"}}}"#,
    )
    .unwrap();
    std::fs::create_dir_all(dir.join(".grok")).unwrap();
    std::fs::write(
        dir.join(".grok/config.toml"),
        "[mcp_servers.gsv_mcp_openbot]\ncommand = \"S:/rust/GSV/target/live/gsv-mcp.exe\"\nargs = [\"--repo-root\", \"S:/rust/GSV\"]\n\n[skills]\npaths = [\"S:/rust/GSV/.agents/skills\"]\n",
    )
    .unwrap();
    assert_eq!(products::wiring_status(&dir), "ok");

    // Native OpenCode 2.x shape: skills array + mcp.servers.
    std::fs::write(
        dir.join("opencode.json"),
        r#"{"instructions":["S:/rust/GSV/AGENTS.md","AGENTS.md"],"skills":["S:/rust/GSV/.agents/skills"],"mcp":{"servers":{"gsv_mcp_openbot":{"type":"local","command":["S:/rust/GSV/target/live/gsv-mcp.exe","--repo-root","S:/rust/GSV"],"cwd":"S:/rust/GSV"}}}}"#,
    )
    .unwrap();
    assert_eq!(products::wiring_status(&dir), "ok");

    let _ = std::fs::remove_dir_all(&dir);
}

fn read_kit(rel: &str) -> String {
    std::fs::read_to_string(kit_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// Audit band 2026-12-19: user-scope templates live in git, cursor rules
/// agree with AGENTS.md, and the 2027/Moka canon text is not stale.
#[test]
fn user_scope_templates_and_rule_canon_are_in_git() {
    // OpenCode global template: native V2 shape, stdio live copy, no secrets.
    let template = read_kit("docs/gsv/templates/opencode.global.jsonc");
    assert!(template.contains("\"S:/rust/GSV/AGENTS.md\""), "{template}");
    assert!(template.contains("\"skills\""), "{template}");
    assert!(template.contains("\"servers\""), "{template}");
    assert!(template.contains("gsv_mcp_openbot"), "{template}");
    assert!(
        template.contains("S:/rust/GSV/target/live/gsv-mcp.exe"),
        "{template}"
    );
    let lower = template.to_ascii_lowercase();
    for secret_shape in ["api_key", "apikey", "bot_token", "password", "sk-"] {
        assert!(
            !lower.contains(secret_shape),
            "template must carry no secrets ({secret_shape}): {template}"
        );
    }

    // Cursor hooks template: sessionStart -> gsv-cursor-rules, valid JSON.
    let hooks: serde_json::Value =
        serde_json::from_str(&read_kit("docs/gsv/templates/cursor-hooks.json"))
            .expect("cursor-hooks.json parses");
    let command = hooks["hooks"]["sessionStart"][0]["command"]
        .as_str()
        .unwrap_or_default();
    assert!(command.contains("gsv-cursor-rules"), "{hooks}");

    // Install instructions live in the VDT kit user-scope section.
    let kit = read_kit("docs/gsv/GSV_VDT_KIT.md");
    assert!(kit.contains("templates/opencode.global.jsonc"), "{kit}");
    assert!(kit.contains("templates/cursor-hooks.json"), "{kit}");
    assert!(kit.contains("mcp.servers.gsv_mcp_openbot"), "{kit}");

    // Cursor rules agree with AGENTS.md: literal rustup shim path (never a
    // user-name variable, empty in MSYS bash), npm/Node not used, floating
    // toolchain (no fixed rustc version to expect).
    for rel in [
        ".cursor/rules/msys2-windows.mdc",
        ".cursor/rules/vdt-session.mdc",
    ] {
        let rule = read_kit(rel);
        assert!(
            !rule.contains("${USER:-${USERNAME}}"),
            "{rel} must not build PATH from a user-name variable: {rule}"
        );
        assert!(
            rule.contains("/c/Users/plati/.cargo/bin"),
            "{rel} must use the AGENTS.md PATH: {rule}"
        );
        assert!(
            !rule.contains("1.100.0") && !rule.contains("1.98.1"),
            "{rel} must not pin a fixed rustc version: {rule}"
        );
    }
    let msys = read_kit(".cursor/rules/msys2-windows.mdc");
    assert!(
        msys.contains("not installed and not used"),
        "npm/node canon: {msys}"
    );

    // AGENTS.md carries the short 2027 stack + format exceptions.
    let agents = read_kit("AGENTS.md");
    for marker in [
        "Rust 2027 stack",
        "Topcoat",
        "Serde",
        "Hyper",
        "chunk-cache-moka",
        "Rig / Blaze",
        "GSV_RUST_STANDARDS_2027.md",
        "`.toml`",
        "`.html`",
        "`.svg`",
    ] {
        assert!(agents.contains(marker), "AGENTS.md missing {marker}");
    }

    // Moka status is the declared-optional RS27-2 lane, not "no product".
    let standards = read_kit("docs/gsv/GSV_RUST_STANDARDS_2027.md");
    assert!(standards.contains("declared-optional"), "{standards}");
    assert!(standards.contains("0.12.16"), "{standards}");
    assert!(standards.contains("chunk-cache-moka"), "{standards}");
    assert!(
        !standards.contains("no product uses it yet"),
        "stale Moka status: {standards}"
    );
    assert!(
        !standards.contains("**Moka:** 0/15 -"),
        "stale Moka matrix line: {standards}"
    );

    // MCP doc speaks the native V2 mcp.servers shape.
    let mcp_doc = read_kit("docs/gsv/GSV_MCP_OPENBOT.md");
    assert!(mcp_doc.contains("mcp.servers.gsv_mcp_openbot"), "{mcp_doc}");
    assert!(
        !mcp_doc.contains("`mcp.gsv_mcp_openbot`"),
        "stale V1 mcp shape: {mcp_doc}"
    );
}
