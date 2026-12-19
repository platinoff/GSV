//! Local-bind / CSRF / data-file / HTTP header contracts (bands 133–134).
//!
//! Defensive checks only: loopback Origin is accepted, cross-site POST is
//! forbidden, `/data/{file}` stays on the allowlist, Omni GET has no `api_key`,
//! responses carry CSP / nosniff / no-store, oversized POST is 413.

mod common;
use common::{get, router_app as app};

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use serde_json::Value;
use tower::ServiceExt;

async fn post_with(
    app: &axum::Router,
    path: &str,
    body: Value,
    origin: Option<&str>,
    sec_fetch_site: Option<&str>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .uri(path)
        .method(Method::POST)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(o) = origin {
        builder = builder.header(header::ORIGIN, o);
    }
    if let Some(s) = sec_fetch_site {
        builder = builder.header("sec-fetch-site", s);
    }
    let res = app
        .clone()
        .oneshot(builder.body(Body::from(body.to_string())).expect("request"))
        .await
        .expect("response");
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

#[tokio::test]
async fn post_from_loopback_origin_is_allowed() {
    let app = app();
    let body = serde_json::json!({ "command": "echo gsv-local" });
    let (status, json) = post_with(
        &app,
        "/api/terminal",
        body,
        Some("http://127.0.0.1:9999"),
        Some("same-origin"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["allowed"], true);
}

#[tokio::test]
async fn post_from_non_local_origin_is_forbidden() {
    let app = app();
    let body = serde_json::json!({ "command": "echo gsv-remote" });
    let (status, json) = post_with(
        &app,
        "/api/terminal",
        body,
        Some("https://example.com"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(json["ok"], false);
    assert!(json["error"]
        .as_str()
        .unwrap_or_default()
        .contains("non-local origin"));
}

#[tokio::test]
async fn post_cross_site_fetch_is_forbidden() {
    let app = app();
    let body = serde_json::json!({ "command": "echo gsv-csrf" });
    let (status, json) = post_with(&app, "/api/terminal", body, None, Some("cross-site")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(json["ok"], false);
    assert!(json["error"]
        .as_str()
        .unwrap_or_default()
        .contains("cross-site"));
}

#[tokio::test]
async fn mcp_post_skips_browser_csrf() {
    let app = app();
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    let (status, json) = post_with(
        &app,
        "/mcp",
        body,
        Some("https://example.com"),
        Some("cross-site"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(json.get("error").is_none(), "{json}");
    assert!(json["result"].is_object(), "{json}");
}

#[tokio::test]
async fn data_file_unknown_and_dotdot_are_rejected() {
    let app = app();
    let (status, json) = get(&app, "/data/does-not-exist.json").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["ok"], false);
    let (status2, json2) = get(&app, "/data/..").await;
    assert_eq!(status2, StatusCode::BAD_REQUEST);
    assert_eq!(json2["ok"], false);
    let (status3, json3) = get(&app, "/data/omni.toml").await;
    assert_eq!(status3, StatusCode::BAD_REQUEST);
    assert_eq!(json3["ok"], false);
}

#[tokio::test]
async fn omni_config_get_has_no_api_key_field() {
    let app = app();
    let (status, json) = get(&app, "/api/omni/config").await;
    assert_eq!(status, StatusCode::OK);
    let providers = json["provider"].as_object().expect("provider");
    for (id, row) in providers {
        assert!(
            row.get("api_key").is_none(),
            "provider {id} leaked api_key field"
        );
        assert!(row["key_set"].is_boolean(), "provider {id} missing key_set");
    }
}

fn header_str(res: &axum::http::Response<Body>, name: &str) -> String {
    res.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string()
}

#[tokio::test]
async fn health_response_carries_security_headers() {
    let app = app();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .method(Method::GET)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(header_str(&res, "x-content-type-options"), "nosniff");
    assert_eq!(header_str(&res, "x-frame-options"), "DENY");
    assert_eq!(header_str(&res, "referrer-policy"), "no-referrer");
    assert_eq!(header_str(&res, "cache-control"), "no-store");
    let csp = header_str(&res, "content-security-policy");
    assert!(csp.contains("default-src 'self'"), "csp={csp}");
    assert!(csp.contains("frame-ancestors 'none'"), "csp={csp}");
    assert_eq!(
        header_str(&res, "cross-origin-opener-policy"),
        "same-origin"
    );
}

#[tokio::test]
async fn csp_allows_wasm_mesh_kernels() {
    let app = app();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .method(Method::GET)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let csp = header_str(&res, "content-security-policy");
    assert!(
        csp.contains("wasm-unsafe-eval"),
        "CSP must allow WASM compilation for the /wgpu mesh kernels: {csp}"
    );
}

#[tokio::test]
async fn forbidden_post_also_carries_security_headers() {
    let app = app();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/terminal")
                .method(Method::POST)
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::ORIGIN, "https://example.com")
                .body(Body::from(r#"{"command":"echo gsv-hdr"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    assert_eq!(header_str(&res, "x-content-type-options"), "nosniff");
    assert_eq!(header_str(&res, "cache-control"), "no-store");
}

#[tokio::test]
async fn oversized_post_is_payload_too_large() {
    let app = app();
    let blob = "x".repeat(gsv::security::MAX_BODY_BYTES);
    let payload = format!(r#"{{"command":"{blob}"}}"#);
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/terminal")
                .method(Method::POST)
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::ORIGIN, "http://127.0.0.1:9999")
                .body(Body::from(payload))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    let json: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    assert_eq!(json["ok"], false);
    assert!(json["error"]
        .as_str()
        .unwrap_or_default()
        .contains("too large"));
}

/// Identity guard (2026-12-18): one sequential scenario because the guard
/// config is process-wide. LAN peer = stamped `PeerAddr` extension, exactly
/// what the serve loop inserts for a real socket.
#[tokio::test]
async fn lan_identity_guard_scenario() {
    use std::net::SocketAddr;
    let app = app();
    let lan: SocketAddr = "192.168.1.50:51000".parse().unwrap();
    let own: SocketAddr = "127.0.0.1:51000".parse().unwrap();

    async fn post_peer(
        app: &axum::Router,
        peer: std::net::SocketAddr,
        path: &str,
        body: Value,
        token: Option<&str>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder()
            .uri(path)
            .method(Method::POST)
            .header(header::CONTENT_TYPE, "application/json")
            .extension(gsv::server::PeerAddr(peer));
        if let Some(t) = token {
            builder = builder.header(gsv::security::HUB_TOKEN_HEADER, t);
        }
        let res = app
            .clone()
            .oneshot(builder.body(Body::from(body.to_string())).expect("request"))
            .await
            .expect("response");
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .expect("body");
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    gsv::security::set_hub_token(None);
    gsv::security::set_allow_unauthenticated_lan(false);

    // Powerful route from LAN, no token configured: fail closed.
    let (status, json) = post_peer(
        &app,
        lan,
        "/api/terminal",
        serde_json::json!({ "command": "echo lan" }),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{json}");
    assert!(json["error"]
        .as_str()
        .unwrap_or_default()
        .contains("GSV_HUB_TOKEN"));

    // Same route from loopback: owner's scenario unchanged.
    let (status, json) = post_peer(
        &app,
        own,
        "/api/terminal",
        serde_json::json!({ "command": "echo own" }),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{json}");

    // Cluster lane from LAN stays open (identity-wise; handler may 4xx on
    // the payload, but never with the guard's 401/403).
    let (status, json) = post_peer(
        &app,
        lan,
        "/api/wgpu/task/poll",
        serde_json::json!({ "peer_id": 999999 }),
        None,
    )
    .await;
    assert!(
        status != StatusCode::FORBIDDEN && status != StatusCode::UNAUTHORIZED,
        "{status} {json}"
    );

    // Token configured: wrong/missing -> 401, exact -> passes.
    gsv::security::set_hub_token(Some("contract-secret".to_string()));
    let (status, _) = post_peer(
        &app,
        lan,
        "/api/terminal",
        serde_json::json!({ "command": "echo lan" }),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, json) = post_peer(
        &app,
        lan,
        "/api/terminal",
        serde_json::json!({ "command": "echo lan" }),
        Some("contract-secret"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{json}");

    // Health wire reports the guard redacted.
    let (status, json) = get(&app, "/api/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["hub_guard"]["token_set"], true);
    assert_eq!(json["hub_guard"]["unauthenticated_lan"], false);
    assert!(!json.to_string().contains("contract-secret"));

    gsv::security::set_hub_token(None);
}
