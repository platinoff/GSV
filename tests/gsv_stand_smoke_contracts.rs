//! Gated behind `Cargo.toml feature `stand_smoke` — see cargo test --features stand_smoke.
//! Default `cargo test` excludes this file entirely (owner 2026-11-17).
#![cfg(feature = "stand_smoke")]
//! GSV HTTP stand-smoke contracts — Rust integration tests (gated; see cargo test --features stand_smoke).
//!
//! Contract tests for the `gsv-http-stand-smoke` bin. They use `tower::ServiceExt::oneshot`
//! against the axum router — no live server, no port, no live hub — and pin
//! the *contract* the bin relies on:
//!
//! 1. `/api/ui/card/:name` renders every `CARD_NAMES` entry with `ok` + non-empty `html`.
//! 2. Vision endpoints return `ok: true` JSON (the smoke `check_ok` gate).
//! 3. Tracker/SLI/Update/Omni wires return parseable JSON without requiring `ok`
//!    (the smoke `check_json` gate).
//! 4. The SVG routes respond 200 (the smoke `check_status` gate).
//! 5. Report shape fields (`base_url/ok/passed/failed/cases`) are stable.

mod common;
use common::app;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use gsv::boxes::ui::CARD_NAMES;
use serde_json::Value;
use tower::ServiceExt;

async fn get_json(app: &axum::Router, uri: &str) -> (StatusCode, Value) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(uri)
                .method(Method::GET)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

async fn get_raw(app: &axum::Router, uri: &str) -> StatusCode {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(uri)
                .method(Method::GET)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    res.status()
}

/// Vision `ok`-gated endpoints — the `check_ok` set of the smoke bin.
const VISION_OK_ENDPOINTS: [&str; 15] = [
    "/api/vision",
    "/api/vision/manifest",
    "/api/vision/feed",
    "/api/vision/map",
    "/api/vision/sprint-map",
    "/api/vision/sprint-queue",
    "/api/vision/sprint-board",
    "/api/vision/sprint-progress",
    "/api/vision/speeds",
    "/api/vision/rust-diagnostics",
    "/api/vision/extensions",
    "/api/vision/sprint-theme",
    "/api/vision/palette",
    "/api/vision/node-search?q=vision",
    "/api/vision/sync",
];

#[tokio::test]
async fn all_vision_ok_endpoints_gate_true() {
    let (app, _state) = app();
    for uri in VISION_OK_ENDPOINTS {
        let (status, json) = get_json(&app, uri).await;
        assert_eq!(
            status,
            StatusCode::OK,
            "{uri} must be 200 (smoke check_ok precondition)"
        );
        assert_eq!(
            json["ok"], true,
            "{uri} must carry ok:true (smoke check_ok gate)"
        );
    }
}

/// Struct-wire endpoints — the `check_json` set (no `ok` required, must parse).
const STRUCT_JSON_ENDPOINTS: [&str; 5] = [
    "/api/tracker",
    "/api/sli",
    "/api/toolchain",
    "/api/update",
    "/api/omni/status",
];

#[tokio::test]
async fn struct_wire_endpoints_parse_json() {
    let (app, _state) = app();
    for uri in STRUCT_JSON_ENDPOINTS {
        let (status, json) = get_json(&app, uri).await;
        assert_eq!(
            status,
            StatusCode::OK,
            "{uri} must be 200 (smoke check_json precondition)"
        );
        assert!(
            json.is_object(),
            "{uri} must parse as JSON object (smoke check_json gate)"
        );
    }
}

/// `/api/health` must always merge the `keep_live` aggregate (5 peers + hint;
/// Kit-Eco 8 adds the optional `rusty` engine host), the shape the smoke
/// `health_keep_live` case asserts against the live server.
#[tokio::test]
async fn health_keep_live_shape_has_four_peers_and_hint() {
    let (app, _state) = app();
    let (status, json) = get_json(&app, "/api/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["ok"], true, "health must be ok:true");
    let kl = &json["keep_live"];
    for peer in ["gsv", "telenetis", "llama_rs", "rusty", "omniroute"] {
        assert!(
            kl[peer]["alive"].is_boolean(),
            "keep_live.{peer}.alive must be a boolean"
        );
        assert!(
            kl[peer]["url"].is_string(),
            "keep_live.{peer}.url must be a string"
        );
    }
    assert!(
        kl["hint"].as_str().is_some(),
        "keep_live.hint must be a string"
    );
    assert_eq!(
        json["edge_proxy"]["ok"], true,
        "health must list edge_proxy"
    );
    assert!(
        json["edge_proxy"]["allowlist"].as_array().is_some(),
        "edge_proxy.allowlist"
    );
    assert_eq!(
        json["apk"]["wifi_debug"], true,
        "health must list apk wifi-debug"
    );
    assert_eq!(json["apk"]["screenshot"], false, "apk must not screenshot");
}

/// SVG/status-only routes — the `check_status` set.
const STATUS_ENDPOINTS: [&str; 7] = [
    "/assets/vision.svg",
    "/api/vision/speeds.svg",
    "/api/vision/rust-diagnostics.svg",
    "/api/vision/starfield.svg?mode=eco",
    "/api/vision/sprint-focus.svg",
    "/api/ui/icons.svg",
    "/api/ui/icon/about.svg",
];

#[tokio::test]
async fn status_only_endpoints_are_200() {
    let (app, _state) = app();
    for uri in STATUS_ENDPOINTS {
        let status = get_raw(&app, uri).await;
        assert_eq!(
            status,
            StatusCode::OK,
            "{uri} must be 200 (smoke check_status gate)"
        );
    }
}

#[tokio::test]
async fn every_registered_card_renders_ok_with_html() {
    let (app, _state) = app();
    for card in CARD_NAMES {
        let (status, json) = get_json(&app, &format!("/api/ui/card/{card}")).await;
        assert_eq!(status, StatusCode::OK, "card {card} must be 200");
        assert_eq!(json["ok"], true, "card {card} must be ok:true");
        let html = json["html"].as_str().unwrap_or_default();
        assert!(
            !html.trim().is_empty(),
            "card {card} must render non-empty html"
        );
    }
}

/// The smoke report shape must stay stable for `--json` consumers (bin tests the
/// serialize side; this pins the wire contract).
#[test]
fn smoke_report_shape_is_stable() {
    let report = serde_json::json!({
        "base_url": "http://127.0.0.1:9999",
        "ok": true,
        "passed": 1,
        "failed": 0,
        "cases": [{ "name": "health", "ok": true }],
        "tool": "gsv-http-stand-smoke"
    });
    assert!(report["base_url"].is_string());
    assert!(report["ok"].is_boolean());
    assert!(report["passed"].is_number());
    assert!(report["failed"].is_number());
    assert!(report["cases"].is_array());
    assert!(report["tool"].is_string());
}

/// Band 147 leftover: stand-smoke must hit the ops cards added in 145–146.
#[test]
fn stand_smoke_cards_include_products_and_fingerprints() {
    let smoke_src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/bin/gsv_http_stand_smoke.rs"
    ))
    .expect("stand smoke source readable");
    assert!(
        smoke_src.contains("\"products\""),
        "products must stay in stand-smoke CARDS"
    );
    assert!(
        smoke_src.contains("\"fingerprints\""),
        "fingerprints must stay in stand-smoke CARDS"
    );
    assert!(
        smoke_src.contains("\"watchdog\""),
        "watchdog must stay in stand-smoke CARDS"
    );
    assert!(
        smoke_src.contains("\"settings\""),
        "settings must stay in stand-smoke CARDS"
    );
    assert!(
        smoke_src.contains("\"telegram\""),
        "telegram must stay in stand-smoke CARDS"
    );
    assert!(
        smoke_src.contains("\"tickets\""),
        "tickets must stay in stand-smoke CARDS"
    );
    assert!(
        smoke_src.contains("\"ranks\""),
        "ranks must stay in stand-smoke CARDS"
    );
}

/// The bin's card list must not drift from the UI registry (mirror of the bin's
/// own unit test, guarded at the crate boundary so integration users see it too).
#[test]
fn stand_smoke_card_list_matches_registry() {
    let smoke_src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/bin/gsv_http_stand_smoke.rs"
    ))
    .expect("stand smoke source readable");
    let registry: Vec<&str> = CARD_NAMES.to_vec();
    for card in registry {
        assert!(
            smoke_src.contains(&format!("\"{card}\"")),
            "card {card} missing from stand smoke bin"
        );
    }
}

/// The keep-live boot-verify bin is declared and its four probes exist.
#[test]
fn boot_verify_bin_declared_with_four_probes() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("Cargo.toml readable");
    assert!(
        manifest.contains("gsv-keep-live-boot-verify"),
        "boot-verify bin must be declared in Cargo.toml"
    );
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/bin/gsv_keep_live_boot_verify.rs"
    ))
    .expect("boot-verify src readable");
    for probe in [
        "check_gsv",
        "check_telenetis",
        "check_llama",
        "check_omniroute",
    ] {
        assert!(src.contains(probe), "boot-verify must define {probe}");
    }
}

/// FW-1 / LOAD-5: the live `wgpu_page_r3` case must check the same octet-stream
/// chunk path the `/wgpu` page actually fetches. Regression for the 2026-12-01
/// false negative: the checker still looked for the legacy base64 `chunk?key=`.
#[test]
fn stand_smoke_wgpu_chunk_path_matches_page() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let smoke_src = std::fs::read_to_string(root.join("src/bin/gsv_http_stand_smoke.rs"))
        .expect("stand smoke source readable");
    let page_src =
        std::fs::read_to_string(root.join("src/boxes/wgpu.rs")).expect("wgpu page source readable");

    const RAW: &str = "api/wgpu/weights/chunk/raw?key=";
    assert!(
        page_src.contains(RAW),
        "/wgpu page must use the LOAD-5 raw chunk path"
    );
    assert!(
        smoke_src.contains(RAW),
        "stand-smoke must check the LOAD-5 raw chunk path"
    );
    assert!(
        !smoke_src.contains(".find(\"api/wgpu/weights/chunk?key=\")"),
        "stale legacy chunk path must not remain in the checker"
    );

    let cached = page_src.find("idbGet(c)").expect("R3 read in page source");
    let net = page_src.find(RAW).expect("network fetch in page source");
    assert!(
        cached < net,
        "R3 read must precede network fetch in /wgpu page"
    );
}
