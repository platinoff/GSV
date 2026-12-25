//! Contract tests for the scaffold band: pairing is explicit, revocable,
//! scoped, and honest about not being connected.

use std::path::Path;

use gsv_agentportal::config::{Agent, Config};
use gsv_agentportal::{gitmask, http};

#[test]
fn binding_scope_is_named_workspace_only() {
    let mut config = Config::default();
    let binding = config.bind(
        Agent::Muse,
        "/srv/ecosystem",
        vec!["/srv/ecosystem/GSV".to_string()],
    );
    assert_eq!(binding.workspace, "/srv/ecosystem");
    assert_eq!(binding.repos, vec!["/srv/ecosystem/GSV".to_string()]);
    assert_eq!(binding.state, "bound-local-only");
    assert_eq!(binding.identity_mask, "muse@gsv-agentportal");
}

#[test]
fn config_json_never_carries_secrets() {
    let mut config = Config::default();
    config.bind(Agent::Xbot, "/srv/ecosystem", vec![]);
    let json = config.to_json().to_ascii_lowercase();
    for forbidden in ["token", "secret", "password", "oauth"] {
        assert!(
            !json.contains(forbidden),
            "config must not carry {forbidden}"
        );
    }
}

#[test]
fn http_surface_is_loopback_design_only() {
    let config = Config::default();
    let index = http::handle_request("GET / HTTP/1.1", &config);
    assert!(index.body.contains("disabled"));
    assert!(!index.body.contains("href=\"https://accounts.google.com"));
    let health = http::handle_request("GET /health HTTP/1.1", &config);
    assert!(health.body.contains("built-not-connected"));
}

#[test]
fn git_mask_parsing_contract() {
    assert_eq!(
        gitmask::parse_git_version("git version 2.50.0").as_deref(),
        Some("2.50.0")
    );
    let mask = gitmask::inspect(Some(Path::new(".")));
    assert!(mask.workspace_exists);
}
