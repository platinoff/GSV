//! Topcoat-in-hub contracts (feature `topcoat-ui`).
//!
//! The Topcoat router is mounted as the axum root fallback via
//! `TowerService`: axum keeps every existing path (including `/`), Topcoat
//! only answers what axum does not own. These tests drive the real
//! `server::router` with `tower::ServiceExt::oneshot` (no port binding).

#![cfg(feature = "topcoat-ui")]

mod common;

use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use common::app;
use gsv::boxes::{settings, tickets};
use gsv::server::router;
use gsv::AppState;
use tokio::sync::broadcast;
use tower::ServiceExt;

const INDEX_HTML: &str = include_str!("../ui/index.html");

async fn get_full(app: &axum::Router, path: &str) -> (StatusCode, HeaderMap, String) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(path)
                .method(Method::GET)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    (
        status,
        headers,
        String::from_utf8(bytes.to_vec()).expect("utf8"),
    )
}

async fn get_text(app: &axum::Router, path: &str) -> (StatusCode, String) {
    let (status, _, body) = get_full(app, path).await;
    (status, body)
}

/// Same split as the `topcoat_ui` module: `<head>` inner and `<body>` inner.
fn split_doc(html: &str) -> (&str, &str) {
    let head_open = html.find("<head>").map(|i| i + "<head>".len()).unwrap_or(0);
    let head_close = html.find("</head>").unwrap_or(html.len());
    let body_open = html
        .find("<body")
        .and_then(|i| html[i..].find('>').map(|j| i + j + 1))
        .unwrap_or(html.len());
    let body_close = html.find("</body>").unwrap_or(html.len());
    (&html[head_open..head_close], &html[body_open..body_close])
}

/// Drops whitespace that sits between `>` and `<` so a multi-line view!
/// can be compared with the original single-line markup.
fn strip_tag_gaps(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(c) = rest.chars().next() {
        out.push(c);
        rest = &rest[c.len_utf8()..];
        if c == '>' {
            let trimmed = rest.trim_start();
            if trimmed.starts_with('<') {
                rest = trimmed;
            }
        }
    }
    out
}

fn data_cards(html: &str) -> Vec<&str> {
    html.split("data-card=\"")
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .collect()
}

/// Compact first-mismatch context for the normalized parity assertion.
fn first_diff(got: &str, want: &str) -> String {
    let n = got.len().min(want.len());
    let i = got
        .bytes()
        .zip(want.bytes())
        .position(|(a, b)| a != b)
        .unwrap_or(n);
    let lo = i.saturating_sub(120);
    let hi_got = (i + 240).min(got.len());
    let hi_want = (i + 240).min(want.len());
    format!(
        "first diff at byte {i} (len got {} want {})\n  got:  {:?}\n  want: {:?}",
        got.len(),
        want.len(),
        String::from_utf8_lossy(&got.as_bytes()[lo..hi_got]),
        String::from_utf8_lossy(&want.as_bytes()[lo..hi_want]),
    )
}

/// GSV-UI-4: the hub root is the assembled Topcoat shell.
#[tokio::test]
async fn hub_root_serves_the_topcoat_shell() {
    let (app, _state) = app();
    let (status, body) = get_text(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("group-switch"),
        "Topcoat grid shard at the root"
    );
    assert!(
        body.contains("src=\"/chrome.js\""),
        "retained chrome loaded"
    );
    assert!(
        body.contains("<main id=\"grid\">"),
        "legacy main grid migrated into the Topcoat shell (e201c66)"
    );
}

/// `/galaxy` comes from the Topcoat fallback and its head/body are the
/// original shell, byte for byte (the GSV-UI-1 parity claim in the hub).
#[tokio::test]
async fn topcoat_fallback_serves_shell_byte_identical() {
    let (app, _state) = app();
    let (status, body) = get_text(&app, "/galaxy").await;
    assert_eq!(status, StatusCode::OK);
    let (want_head, want_body) = split_doc(INDEX_HTML);
    let (got_head, got_body) = split_doc(&body);
    assert_eq!(got_head, want_head, "head inner parity");
    assert_eq!(got_body, want_body, "body inner parity");
}

/// `/galaxy2` renders every shell card from the parsed table: same data-card
/// sequence and the same markup once line breaks between tags are dropped.
#[tokio::test]
async fn topcoat_fallback_serves_cards_in_order() {
    let (app, _state) = app();
    let (status, body) = get_text(&app, "/galaxy2").await;
    assert_eq!(status, StatusCode::OK);
    let (_, want_body) = split_doc(INDEX_HTML);
    let (_, got_body) = split_doc(&body);
    assert_eq!(
        data_cards(&body),
        data_cards(INDEX_HTML),
        "data-card sequence"
    );
    let got = strip_tag_gaps(got_body).trim().to_string();
    let want = strip_tag_gaps(want_body).trim().to_string();
    assert_eq!(
        got,
        want,
        "galaxy2 normalized body parity: {}",
        first_diff(&got, &want)
    );
}

/// The fallback sits inside the security layers: headers still land on
/// Topcoat replies and existing axum API routes are untouched.
#[tokio::test]
async fn topcoat_fallback_is_wrapped_by_security() {
    let (app, _state) = app();
    let (status, headers, _body) = get_full(&app, "/galaxy").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get("x-content-type-options").map(|v| v.as_bytes()),
        Some(b"nosniff".as_slice()),
        "security headers wrap the fallback"
    );

    let (status, body) = get_text(&app, "/api/health").await;
    assert_eq!(status, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_str(&body).expect("json");
    assert_eq!(json["ok"], true, "axum API route untouched");
}

/// Unknown paths still fail closed with a 404 through the fallback.
#[tokio::test]
async fn unknown_path_is_404() {
    let (app, _state) = app();
    let (status, _body) = get_text(&app, "/definitely-not-a-route").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// The runtime script tag resolves and the asset route serves the JS that
/// `materialize_runtime_assets` wrote from the binary's own declarations.
#[tokio::test]
async fn topcoat_runtime_script_is_served() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-live").await;
    assert_eq!(status, StatusCode::OK);
    let src = {
        let start = page
            .find("src=\"/_topcoat/assets/")
            .expect("runtime script tag");
        let rest = &page[start + "src=\"".len()..];
        rest[..rest.find('"').expect("src end")].to_string()
    };
    let (status, headers, js) = get_full(&app, &src).await;
    assert_eq!(status, StatusCode::OK, "asset {src}");
    let content_type = headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        content_type.starts_with("text/javascript"),
        "{content_type}"
    );
    assert!(!js.is_empty(), "runtime JS body");
}

/// The first migrated shard re-renders the health card through the hub
/// fallback, reusing the axum card wire.
#[tokio::test]
async fn topcoat_shard_rerenders_a_galaxy_card() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-live").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("data-card=\"health\""), "inline shard");
    let (path, identity) = {
        let start = page.find("::topcoat::shard::start(").expect("shard marker");
        let mut args = page[start..].split('"');
        args.next();
        let path = args.next().expect("shard path").to_string();
        args.next();
        let identity = args.next().expect("identity").to_string();
        (path, identity)
    };
    assert_eq!(path, "/galaxy/card");

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(&path)
                .header("content-type", "application/json")
                .header("accept", "text/html")
                .header(topcoat::router::request::IDENTITY_HEADER, &identity)
                .body(Body::from(r#"{"args":["health"],"signals":{}}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    let html = String::from_utf8(bytes.to_vec()).expect("utf8");

    let (status, json) = common::get(&app, "/api/ui/card/health").await;
    assert_eq!(status, StatusCode::OK);
    let want = json["html"].as_str().expect("card html");
    assert!(
        html.contains(want),
        "shard body must match the axum card wire"
    );
    assert!(html.contains("data-card=\"health\""), "{html}");
}

/// Batch 2: the group shard renders one group on the server; setting the
/// group signal re-renders another group through the same endpoint.
#[tokio::test]
async fn topcoat_grid_shard_serves_one_group() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-grid").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        page.contains("data-card=\"sprint-board\""),
        "sprint group inline"
    );
    assert!(
        !page.contains("data-card=\"health\""),
        "ops cards stay out of the sprint grid"
    );

    let start = page.find("::topcoat::shard::start(").expect("shard marker");
    let mut args = page[start..].split('"');
    args.next();
    let path = args.next().expect("shard path").to_string();
    args.next();
    let identity = args.next().expect("identity").to_string();
    assert_eq!(path, "/galaxy/grid");

    // The first declared signal is the group signal.
    let declaration = page.find("::topcoat::signal(").expect("signal declaration");
    let key = "&quot;id&quot;:&quot;";
    let id_start = page[declaration..].find(key).expect("signal id") + declaration + key.len();
    let id_end = page[id_start..].find("&quot;").expect("signal id end") + id_start;
    let group_id = &page[id_start..id_end];

    let body = format!(r#"{{"args":["sprint"],"signals":{{"{group_id}":"vision"}}}}"#);
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(&path)
                .header("content-type", "application/json")
                .header("accept", "text/html")
                .header(topcoat::router::request::IDENTITY_HEADER, &identity)
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    let html = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(
        html.contains("data-card=\"vision-map\""),
        "vision group after the signal set"
    );
    assert!(
        !html.contains("data-card=\"sprint-board\""),
        "sprint group is replaced"
    );
}

/// Batch 37: the node-search shard filters by the layer signal on the
/// server, reusing the same vision wire as `/api/vision/node-search`.
#[tokio::test]
async fn topcoat_node_search_shard_filters_by_layer() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-vision-map").await;
    assert_eq!(status, StatusCode::OK);
    let (path, identity) = {
        let start = page.find("::topcoat::shard::start(").expect("shard marker");
        let mut args = page[start..].split('"');
        args.next();
        let path = args.next().expect("shard path").to_string();
        args.next();
        let identity = args.next().expect("identity").to_string();
        (path, identity)
    };
    assert_eq!(path, "/galaxy/node-search");

    // Signal declaration order in the shard: query first, layer second.
    let signal_id = |from: usize| -> (String, usize) {
        let key = "&quot;id&quot;:&quot;";
        let decl = from + page[from..].find("::topcoat::signal(").expect("signal");
        let start = decl + page[decl..].find(key).expect("signal id") + key.len();
        let end = start + page[start..].find("&quot;").expect("signal id end");
        (page[start..end].to_string(), end)
    };
    let (query_id, after_query) = signal_id(0);
    let (layer_id, _) = signal_id(after_query);

    let body = format!(r#"{{"args":[],"signals":{{"{query_id}":"","{layer_id}":"L3"}}}}"#);
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(&path)
                .header("content-type", "application/json")
                .header("accept", "text/html")
                .header(topcoat::router::request::IDENTITY_HEADER, &identity)
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    let html = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(html.contains("layer: <code>L3</code>"), "{html}");
    assert!(
        html.contains("/galaxy-doc-preview?node="),
        "L3 rows link to the preview: {html}"
    );
}

/// Batch 43: the doc-preview page seeds its node signal from `?node=`.
#[tokio::test]
async fn topcoat_doc_preview_reads_query_param() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-doc-preview?node=handoff").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("value=\"handoff\""), "{page}");
}

/// Batches 33-36 defined pages that used to be missing from the shared
/// router; every one must answer through the hub fallback.
#[tokio::test]
async fn topcoat_batch_pages_are_registered() {
    let (app, _state) = app();
    for (path, card) in [
        ("/galaxy-dashboard", "create"),
        ("/galaxy-preview", "preview"),
        ("/galaxy-doc-preview", "doc-preview"),
    ] {
        let (status, page) = get_text(&app, path).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert!(
            page.contains(&format!("data-card=\"{card}\"")),
            "{path} carries {card}"
        );
    }
}

/// Batch 38: the sprint-focus shard regenerates the focus SVG from the
/// sprint signal on the server.
#[tokio::test]
async fn topcoat_sprint_focus_shard_renders_svg() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-sprint-focus").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("data-card=\"sprint-focus\""), "{page}");
    let (path, identity) = {
        let start = page.find("::topcoat::shard::start(").expect("shard marker");
        let mut args = page[start..].split('"');
        args.next();
        let path = args.next().expect("shard path").to_string();
        args.next();
        let identity = args.next().expect("identity").to_string();
        (path, identity)
    };
    assert_eq!(path, "/galaxy/sprint-focus");
    let key = "&quot;id&quot;:&quot;";
    let decl = page.find("::topcoat::signal(").expect("signal");
    let start = decl + page[decl..].find(key).expect("signal id") + key.len();
    let end = start + page[start..].find("&quot;").expect("signal id end");
    let sprint_id = &page[start..end];

    let body = format!(r#"{{"args":[],"signals":{{"{sprint_id}":"PH-S0000"}}}}"#);
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(&path)
                .header("content-type", "application/json")
                .header("accept", "text/html")
                .header(topcoat::router::request::IDENTITY_HEADER, &identity)
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    let html = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(html.contains("<svg"), "focus svg: {html}");
    assert!(
        html.contains("<code>PH-S0000</code>"),
        "the sprint signal is applied on the server: {html}"
    );
}

/// Batch 39: the RSS ticker shard renders the same items the axum card wire
/// returns, inside the real ticker chrome.
#[tokio::test]
async fn topcoat_rss_ticker_shard_matches_card_wire() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-dashboard").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("rss-ticker-track"), "ticker chrome: {page}");
    let (status, json) = common::get(&app, "/api/ui/card/rss-ticker").await;
    assert_eq!(status, StatusCode::OK);
    let want = json["html"].as_str().expect("card html");
    if !want.is_empty() {
        assert!(page.contains(want), "ticker items must match the card wire");
    }
}

/// Batch 47: `?group=` seeds the grid page group (server-side persistence),
/// and unknown values fall back to the default group.
#[tokio::test]
async fn topcoat_grid_reads_group_query_param() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-grid?group=vision").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("data-card=\"vision-map\""), "{page}");
    assert!(!page.contains("data-card=\"sprint-board\""), "{page}");
    let (status, page) = get_text(&app, "/galaxy-grid?group=bogus").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        page.contains("data-card=\"sprint-board\""),
        "unknown group falls back to sprint: {page}"
    );
}

/// Isolated board + data dir so a mutation never touches the real board.
///
/// The directory name carries a process-wide sequence number: pid + clock
/// alone can collide between parallel tests, and one test's cleanup then
/// removes another test's board mid-run.
fn isolated_app() -> (axum::Router, PathBuf) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let base = std::env::temp_dir().join(format!(
        "gsv-topcoat-tickets-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
        seq
    ));
    let repo = base.join("repo");
    let data = base.join("data");
    std::fs::create_dir_all(repo.join("docs/gsv")).expect("mkdir");
    std::fs::create_dir_all(&data).expect("mkdir data");
    settings::save(
        &data,
        &settings::SettingsFile {
            workflows: settings::Workflows {
                enabled: vec!["ticket-claim".into()],
            },
            ..Default::default()
        },
    )
    .expect("save workflows");
    let (tx, _rx) = broadcast::channel(64);
    let state = AppState::new(Some(repo.clone()), Some(data), tx);
    (router(state), repo)
}

fn board_status(repo: &Path, id: &str) -> String {
    let board = std::fs::read_to_string(tickets::tickets_path(repo)).expect("board");
    board
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|row| row["id"] == id)
        .map(|row| row["status"].as_str().unwrap_or("").to_string())
        .unwrap_or_default()
}

/// POSTs a procedure call with the same headers a same-origin browser sends.
async fn post_procedure(app: &axum::Router, path: &str, args: &str) -> StatusCode {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(path)
                .header("content-type", "application/json")
                .header("host", "127.0.0.1:9999")
                .header("sec-fetch-site", "same-origin")
                .body(Body::from(args.to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    res.status()
}

/// Batch 4: the rest of the ticket actions reuse the same guard.
#[tokio::test]
async fn guarded_ticket_lifecycle_procedures() {
    let (app, repo) = isolated_app();
    let t = tickets::create(&repo, "Lifecycle", "body", "gsv").expect("create");
    let args = format!("[\"{}\"]", t.id);
    assert_eq!(
        post_procedure(&app, "/api/topcoat/tickets/claim", &args).await,
        StatusCode::OK
    );
    assert_eq!(board_status(&repo, &t.id), "in_progress");
    let with_note = format!("[\"{}\",\"note\"]", t.id);
    assert_eq!(
        post_procedure(&app, "/api/topcoat/tickets/done", &with_note).await,
        StatusCode::OK
    );
    assert_eq!(board_status(&repo, &t.id), "done");

    let t2 = tickets::create(&repo, "Blocked", "body", "gsv").expect("create");
    let args2 = format!("[\"{}\"]", t2.id);
    assert_eq!(
        post_procedure(&app, "/api/topcoat/tickets/claim", &args2).await,
        StatusCode::OK
    );
    let with_note2 = format!("[\"{}\",\"blocked\"]", t2.id);
    assert_eq!(
        post_procedure(&app, "/api/topcoat/tickets/error", &with_note2).await,
        StatusCode::OK
    );
    assert_eq!(board_status(&repo, &t2.id), "blocked");

    let t3 = tickets::create(&repo, "Released", "body", "gsv").expect("create");
    let args3 = format!("[\"{}\"]", t3.id);
    assert_eq!(
        post_procedure(&app, "/api/topcoat/tickets/claim", &args3).await,
        StatusCode::OK
    );
    assert_eq!(
        post_procedure(&app, "/api/topcoat/tickets/reclaim", &args3).await,
        StatusCode::OK
    );
    assert_eq!(board_status(&repo, &t3.id), "open");

    let _ = std::fs::remove_dir_all(repo.parent().expect("base"));
}

/// Batch 3: the first write procedure is guarded inside itself - no Host
/// header fails closed, a same-origin loopback call claims the ticket.
#[tokio::test]
async fn guarded_claim_procedure_mutates_only_when_allowed() {
    let (app, repo) = isolated_app();
    let t = tickets::create(&repo, "Seed ticket", "body", "gsv").expect("create");
    let body = format!("[\"{}\"]", t.id);

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/topcoat/tickets/claim")
                .header("content-type", "application/json")
                .header("sec-fetch-site", "same-origin")
                .body(Body::from(body.clone()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert!(
        !res.status().is_success(),
        "missing Host must fail closed, got {}",
        res.status()
    );
    assert_eq!(board_status(&repo, &t.id), "open", "no mutation denied");

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/topcoat/tickets/claim")
                .header("content-type", "application/json")
                .header("host", "127.0.0.1:9999")
                .header("sec-fetch-site", "same-origin")
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(board_status(&repo, &t.id), "in_progress", "claimed");
    let _ = std::fs::remove_dir_all(repo.parent().expect("base"));
}

/// The write page lists open tickets with a claim button wired to the
/// procedure (inline shard render, no browser needed).
#[tokio::test]
async fn topcoat_tickets_page_lists_open_tickets() {
    let (app, repo) = isolated_app();
    let t = tickets::create(&repo, "Visible ticket", "body", "gsv").expect("create");
    let (status, page) = get_text(&app, "/galaxy-tickets").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("Visible ticket"), "{page}");
    assert!(page.contains("data-topcoat-on:click="), "claim handler");
    let _ = t;
    let _ = std::fs::remove_dir_all(repo.parent().expect("base"));
}

/// Batch 40: the omni provider test is a guarded procedure and the page
/// renders the OmniRouter card; an unknown provider errors without network.
#[tokio::test]
async fn topcoat_omni_page_and_guarded_test_procedure() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-omni").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("data-card=\"omni\""), "{page}");

    // Missing Host classifies as tunnel: refuse before any provider work.
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/topcoat/omni/test")
                .header("content-type", "application/json")
                .header("sec-fetch-site", "same-origin")
                .body(Body::from("[\"nope\"]"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert!(!res.status().is_success(), "guard must fail closed");

    // Same-origin loopback passes the guard; an unknown provider errors in
    // the catalog lookup, so no network is touched.
    let guarded = post_procedure(&app, "/api/topcoat/omni/test", "[\"nope\"]").await;
    assert_eq!(
        guarded,
        StatusCode::INTERNAL_SERVER_ERROR,
        "unknown provider surfaces as a procedure error"
    );
}

/// Batch 41: the update page renders the update card and the apply procedure
/// is guarded; under a cargo test harness apply never exits the process.
#[tokio::test]
async fn topcoat_update_page_and_guarded_apply() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-update").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("data-card=\"update\""), "{page}");
    assert!(
        !gsv::boxes::update::apply_should_exit(),
        "the test harness must never exit after apply"
    );
    assert_eq!(
        post_procedure(&app, "/api/topcoat/update/apply", "[]").await,
        StatusCode::OK
    );
}

/// Batch 42: the chrome shard follows the gpu mode signal in the starfield
/// source and opens the power menu from a bool signal.
#[tokio::test]
async fn topcoat_chrome_shard_follows_signals() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-chrome").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("mode=fx"), "default gpu mode: {page}");
    let (path, identity) = {
        let start = page.find("::topcoat::shard::start(").expect("shard marker");
        let mut args = page[start..].split('"');
        args.next();
        let path = args.next().expect("shard path").to_string();
        args.next();
        let identity = args.next().expect("identity").to_string();
        (path, identity)
    };
    assert_eq!(path, "/galaxy/chrome");

    // Signal declaration order in the shard: gpu, power_open, tick.
    let signal_id = |from: usize| -> (String, usize) {
        let key = "&quot;id&quot;:&quot;";
        let decl = from + page[from..].find("::topcoat::signal(").expect("signal");
        let start = decl + page[decl..].find(key).expect("signal id") + key.len();
        let end = start + page[start..].find("&quot;").expect("signal id end");
        (page[start..end].to_string(), end)
    };
    let (gpu_id, after_gpu) = signal_id(0);
    let (power_id, _) = signal_id(after_gpu);

    let body = format!(r#"{{"args":[],"signals":{{"{gpu_id}":"eco","{power_id}":true}}}}"#);
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(&path)
                .header("content-type", "application/json")
                .header("accept", "text/html")
                .header(topcoat::router::request::IDENTITY_HEADER, &identity)
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    let html = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(html.contains("mode=eco"), "gpu signal applied: {html}");
    assert!(html.contains("power-menu open"), "power signal applied");
    assert!(html.contains("aria-expanded=\"true\""), "{html}");
}

/// Batch 44 + chrome merge (2026-12-21): the header shard renders the
/// health meta and the vision trail from the same wires as /api/health and
/// /api/vision, and owns the merged chrome controls (GPU cycle, Power menu,
/// mode-following starfield).
#[tokio::test]
async fn topcoat_header_shard_renders_meta_and_trail() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-header").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("Galaxy StarWalker Vision"), "{page}");
    let (status, health) = common::get(&app, "/api/health").await;
    assert_eq!(status, StatusCode::OK);
    let version = health["version"].as_str().expect("version");
    assert!(
        page.contains(&format!("gsv v{version}")),
        "version from the health wire: {page}"
    );
    let (status, vision) = common::get(&app, "/api/vision").await;
    assert_eq!(status, StatusCode::OK);
    let next = vision["next_sprint"].as_str().expect("next sprint");
    assert!(
        page.contains(next),
        "vision trail carries the next sprint: {page}"
    );
    for marker in [
        "id=\"gpuModes\"",
        "data-gpu-mode=\"fx\"",
        "id=\"btnPower\"",
        "id=\"powerMenu\"",
        "aria-expanded=\"false\"",
        "mode=fx",
    ] {
        assert!(page.contains(marker), "header carries {marker}: {page}");
    }
}

/// Batch 45: the assembled Topcoat shell composes the migrated chrome,
/// header, ticker and the group-driven Galaxy grid on one page.
#[tokio::test]
async fn topcoat_shell_composes_the_migrated_pieces() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/galaxy-shell").await;
    assert_eq!(status, StatusCode::OK);
    for marker in [
        "rss-ticker-track",
        "Galaxy StarWalker Vision",
        "group-switch",
        "data-card=\"sprint-board\"",
        // Legacy-shell layout migrated to Topcoat (owner screenshot):
        // sidebar nav with group tabs + card chips, main grid, backdrop,
        // panel dock and the header actions row.
        "id=\"shellNav\"",
        "shell-nav",
        "nav-chips",
        "data-group-tab=\"ops\"",
        "data-group-tab=\"studio\"",
        "href=\"/?group=studio#b-keep-live\"",
        "href=\"/?group=studio#b-vdc\"",
        "<main id=\"grid\">",
        "galaxy-backdrop",
        "id=\"panelDock\"",
        "header-actions",
        "notify update",
        "loopback",
        // Chrome controls merged into header-actions (2026-12-21): one
        // header, GPU mode group + Power menu, mode-following starfield.
        "id=\"gpuModes\"",
        "data-gpu-mode=\"fx\"",
        "id=\"btnPower\"",
        "id=\"powerMenu\"",
        "power-menu",
        "mode=fx",
    ] {
        assert!(page.contains(marker), "shell carries {marker}: {page}");
    }
    assert!(
        !page.contains("topcoat-chrome"),
        "the separate chrome header is merged into header-actions: {page}"
    );
    assert_eq!(
        page.matches("id=\"starfield\"").count(),
        1,
        "exactly one mode-following starfield: {page}"
    );
    assert!(
        !page.contains("data-card=\"health\""),
        "the sprint group stays out of the ops cards"
    );
    assert!(
        page.contains("src=\"/chrome.js\""),
        "the shell loads the retained chrome JS: {page}"
    );
}

/// Cards migrated off the legacy string renderer (2026-12-21): each shell box
/// must carry the same data markers as the axum card route
/// (`render_card(name, wire)`), only the markup source changed.
#[tokio::test]
async fn shell_migrated_cards_match_the_legacy_card_routes() {
    fn tag_texts(html: &str, tag: &str) -> Vec<String> {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        let mut out = Vec::new();
        let mut rest = html;
        while let Some(i) = rest.find(&open) {
            let after = &rest[i + open.len()..];
            let Some(j) = after.find(&close) else { break };
            out.push(after[..j].to_string());
            rest = &after[j + close.len()..];
        }
        out
    }
    fn section_html<'a>(page: &'a str, card: &str) -> &'a str {
        let marker = format!("data-card=\"{card}\"");
        let i = page.find(&marker).expect("card section");
        let start = page[..i].rfind("<section").unwrap_or(i);
        let end = page[i..].find("</section>").expect("section end") + i;
        &page[start..end]
    }
    // The Topcoat view emits double-quoted attributes, the legacy renderer
    // single-quoted ones: compare with quotes normalized.
    fn norm(html: &str) -> String {
        html.replace('"', "'")
    }

    // Only stable markers: the first cell of every legacy table row (field
    // labels) plus kbd text. Value cells of cards like `health` carry live
    // numbers (uptime, client_errors, disk free) that drift between requests.
    fn first_cells(html: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = html;
        while let Some(i) = rest.find("<tr>") {
            let row = &rest[i + 4..];
            let end = row.find("</tr>").unwrap_or(row.len());
            let row = &row[..end];
            for tag in ["td", "th"] {
                let open = format!("<{tag}>");
                let close = format!("</{tag}>");
                if let Some(j) = row.find(&open) {
                    let after = &row[j + open.len()..];
                    if let Some(k) = after.find(&close) {
                        out.push(format!("<{tag}>{}</{tag}>", &after[..k]));
                        break;
                    }
                }
            }
            rest = &row[end..];
        }
        out
    }

    let (app, _state) = app();
    // `all` so cards from every group (ops, vision, sprint, studio) are present.
    let (status, page) = get_text(&app, "/?group=all").await;
    assert_eq!(status, StatusCode::OK);
    for card in [
        "sw",
        "update",
        "health",
        "watchdog",
        "fingerprints",
        "ranks",
        "sli",
        "toolchain",
        "hooks-tests",
        "hooks-bench",
        "preview",
        "terminal",
        "sprint-focus",
        "vision",
        "vision-map",
        "vision-sync",
        "doc-preview",
        "tracker",
        "products",
        "sysmon",
        "mcp",
        "sprint-queue",
        "sprint-progress",
        "sprint-map",
        "sprint-board",
        "ratio",
        "speed-index",
        "rust-diagnostics",
        "rust-intel",
        "mds",
        "omni",
        "usage",
        "keep-live",
        "vdc",
        "wgpu-cluster",
        "ide",
        "about",
        "telegram",
        "settings",
        "tickets",
    ] {
        let (status, legacy) = get_text(&app, &format!("/api/ui/card/{card}")).await;
        assert_eq!(status, StatusCode::OK, "legacy route {card}");
        let section = norm(section_html(&page, card));
        let rows = first_cells(&legacy);
        if legacy.contains("<table>") {
            assert!(!rows.is_empty(), "{card} legacy render has table rows");
        }
        for marker in rows {
            let wanted = norm(&marker);
            assert!(
                section.contains(&wanted),
                "{card} section carries {wanted}: {section}"
            );
        }
        for kbd in tag_texts(&legacy, "kbd") {
            let wanted = norm(&format!("<kbd>{kbd}</kbd>"));
            assert!(
                section.contains(&wanted),
                "{card} section carries {wanted}: {section}"
            );
        }
    }
}

/// Owner correction 2026-12-19: not cards but boxes as before — every box
/// expands/collapses, shows its events inside, and the left-nav buttons
/// anchor the site to the box. Registry == shell, per box.
#[tokio::test]
async fn shell_boxes_expand_anchor_and_show_events() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/?group=all").await;
    assert_eq!(status, StatusCode::OK);
    for id in gsv::boxes::ui::layout_card_ids() {
        for marker in [
            format!("id=\"b-{id}\""),
            format!("data-box=\"{id}\""),
            format!("data-box-toggle=\"{id}\""),
            format!("aria-controls=\"box-body-{id}\""),
            format!("data-card-jump=\"{id}\""),
        ] {
            assert!(page.contains(&marker), "box {id} carries {marker}");
        }
    }
    assert_eq!(
        page.matches("class='box-events'").count(),
        gsv::boxes::ui::layout_card_ids().len(),
        "every box carries an events section (honest empty where no wire rows)"
    );
    // The retained chrome JS owns the legacy box behaviour.
    let (status, js) = get_text(&app, "/chrome.js").await;
    assert_eq!(status, StatusCode::OK);
    for marker in [
        "box-toggle",
        "jumpToBox",
        "scrollIntoView",
        "gsv.boxes.collapsed",
        "box-active",
    ] {
        assert!(js.contains(marker), "chrome.js carries {marker}");
    }
}

/// GSV-UI-4 option A: the retained chrome JS is served from the hub.
#[tokio::test]
async fn chrome_js_is_served() {
    let (app, _state) = app();
    let (status, headers, js) = get_full(&app, "/chrome.js").await;
    assert_eq!(status, StatusCode::OK);
    let content_type = headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        content_type.starts_with("text/javascript"),
        "{content_type}"
    );
    assert!(js.contains("data-gsv-chrome"), "chrome marker: {js}");
    assert!(js.contains("localStorage"), "text size persistence");
}

/// Every dashboard card in the layout registry has a shell section, so a
/// box with a render/wire path never silently drops out of the interface
/// (keep-live and vdc were missing from the shell while in UI_GROUPS).
#[test]
fn shell_sections_cover_every_layout_card() {
    let shell: std::collections::BTreeSet<&str> = data_cards(INDEX_HTML).into_iter().collect();
    for id in gsv::boxes::ui::layout_card_ids() {
        assert!(
            shell.contains(id),
            "layout card {id} missing from ui/index.html shell"
        );
    }
    assert_eq!(shell.len(), gsv::boxes::ui::layout_card_ids().len());
}

/// Owner correction 2026-12-19: About had icons + explanations, the left
/// nav buttons had icons too, and the top feed (RSS-like, PH number +
/// action, what was last) was missing from the Topcoat shell.
#[tokio::test]
async fn shell_icons_about_and_top_feed() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/?group=all").await;
    assert_eq!(status, StatusCode::OK);
    // Every box: icon in the left nav chip and in the box heading, with
    // the guide blurb as the nav tip.
    for id in gsv::boxes::ui::layout_card_ids() {
        let entry = gsv::boxes::guide::entry(id).expect("guide entry per box");
        assert!(
            page.contains(&format!("data-card-jump=\"{id}\"")),
            "nav button for {id}"
        );
        assert!(
            page.contains(entry.blurb),
            "nav/About explanation for {id}: {}",
            entry.blurb
        );
    }
    assert!(
        page.matches("class='ico'").count() >= gsv::boxes::ui::layout_card_ids().len() * 2,
        "icons in nav buttons and box headings (plus About): {}",
        page.matches("class='ico'").count()
    );
    // About box itself: icon legend sheet + per-box icon/explanation items.
    assert!(page.contains("about-grid"), "About explanations grid");
    assert!(page.contains("/api/ui/icons.svg"), "About icon legend");
    // The Topcoat about body emits double-quoted attributes, the legacy
    // renderer single-quoted ones: count both.
    let about_items =
        page.matches("class='about-item'").count() + page.matches("class=\"about-item\"").count();
    assert_eq!(
        about_items,
        gsv::boxes::ui::layout_card_ids().len(),
        "About explains every box with its icon"
    );
    // Top feed: visible ticker chrome with PH-number + action rows, or an
    // honest empty line when feed.json has no items.
    assert!(page.contains("rss-ticker"), "top feed chrome");
    let (status, json) = common::get(&app, "/api/ui/card/rss-ticker").await;
    assert_eq!(status, StatusCode::OK);
    let html = json["html"].as_str().expect("feed html");
    if html.contains("rss-ticker-item") {
        assert!(
            html.contains("PH-"),
            "feed rows carry the PH number: {html}"
        );
        assert!(page.contains("rss-ticker-item"), "feed rows on the shell");
    } else {
        assert!(html.contains("no data"), "honest empty feed: {html}");
    }
}

/// SubQ Windows check 2026-12-19: group tabs were dead ("Failed to
/// compile event @click" — the Topcoat runtime compiles handler
/// expressions with `new Function`, which the CSP blocked), `?group=all`
/// showed only About (no visibility rule for `all`), and a cross-group
/// chip from the all page only set the hash because its box was hidden.
#[tokio::test]
async fn shell_group_tabs_compile_and_all_shows_every_box() {
    let (app, _state) = app();
    let (status, headers, page) = get_full(&app, "/?group=all").await;
    assert_eq!(status, StatusCode::OK);
    let csp = headers
        .get("content-security-policy")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        csp.contains("'unsafe-eval'"),
        "Topcoat runtime compiles @click handlers with new Function: {csp}"
    );
    assert!(
        csp.contains("script-src 'self'"),
        "scripts still only load from self: {csp}"
    );
    // Every group tab carries a Topcoat click handler.
    for group in ["ops", "vision", "sprint", "studio", "all"] {
        assert!(
            page.contains(&format!("data-group-tab=\"{group}\"")),
            "group tab {group}"
        );
    }
    assert!(
        page.matches("data-topcoat-on:click").count() >= 14,
        "shell @click handlers render for the runtime to compile"
    );
    // group=all: visibility rule plus every box section rendered visible,
    // so cross-group chips anchor to a box that is actually shown.
    assert!(
        page.contains("body[data-group=all] .card[data-group]"),
        "all-group visibility rule"
    );
    for id in gsv::boxes::ui::layout_card_ids() {
        assert!(
            page.contains(&format!("id=\"b-{id}\"")),
            "box {id} on the all page"
        );
    }
    assert_eq!(
        page.matches("style=\"display:flex;flex-direction:column\"")
            .count(),
        gsv::boxes::ui::layout_card_ids().len(),
        "shard sections stay visible after a signal group switch"
    );
    // Cross-group chips keep their seeded href for pages where the box
    // is not rendered yet.
    assert!(page.contains("href=\"/?group=studio#b-keep-live\""));
}

/// Owner band 2026-12-19: group switching was slow enough to look dead
/// (sequential box wires summed to tens of seconds on Windows). The shard
/// now fetches wires in parallel with a short tick-keyed cache, and the
/// retained chrome JS gives instant tab feedback (active + spinner +
/// dimmed grid) while the shard re-renders.
#[tokio::test]
async fn shell_group_switch_fast_feedback() {
    let (app, _state) = app();
    let (status, page) = get_text(&app, "/?group=all").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        page.contains("id=\"groupStatus\""),
        "group switch status line for instant feedback"
    );
    assert!(
        page.contains("group-spin"),
        "spinner CSS for the busy group tab"
    );
    assert!(
        page.contains("body.group-switching #grid"),
        "grid dims while the shard re-renders"
    );
    let (status, js) = get_text(&app, "/chrome.js").await;
    assert_eq!(status, StatusCode::OK);
    for marker in ["data-group-tab", "group-switching", "aria-busy", "loading "] {
        assert!(js.contains(marker), "chrome.js carries {marker}");
    }
}
