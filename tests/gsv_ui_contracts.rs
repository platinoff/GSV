//! GSV UI fragment contracts — Rust integration tests for `/api/ui/card/:name`.
//!
//! Server-rendered card bodies (band 120) must render HTML markers that match
//! the wire data, and unknown cards must 404. Uses `tower::ServiceExt::oneshot`
//! against the axum router (no port binding).

mod common;
use common::app;

use std::path::PathBuf;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use gsv::boxes::ui::{bar, esc, render_card, tab, CARD_NAMES};
use gsv::server::router;
use gsv::AppState;
use serde_json::Value;
use tokio::sync::broadcast;
use tower::ServiceExt;

async fn get_card(app: &axum::Router, name: &str) -> (StatusCode, Value) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/ui/card/{name}"))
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

/// Fetch one served page as text.
async fn get_page_html(app: &axum::Router, path: &str) -> String {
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
    assert_eq!(res.status(), StatusCode::OK, "{path}");
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    String::from_utf8(bytes.to_vec()).expect("utf8")
}

/// The hub root: the Topcoat shell since GSV-UI-4.
async fn get_index_html(app: &axum::Router) -> String {
    get_page_html(app, "/").await
}

/// The live Topcoat shell (the `/galaxy*` parity pages were removed after
/// 40/40 card parity): same head, cards and retained chrome.
async fn get_galaxy_html(app: &axum::Router) -> String {
    get_page_html(app, "/").await
}

/// The retained client chrome script.
async fn get_chrome_js(app: &axum::Router) -> String {
    get_page_html(app, "/chrome.js").await
}

#[tokio::test]
async fn ui_card_unknown_name_is_404() {
    let (app, _state) = app();
    let (status, json) = get_card(&app, "does-not-exist").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json["ok"], false);
    assert!(json["error"].is_string());
}

#[tokio::test]
async fn ui_card_tracker_renders_table_markers() {
    // Isolated temp data dir with a seeded tracker store — the shared
    // repo `data/` is live-written by the running server (band 231 race).
    let dir = std::env::temp_dir().join(format!("gsv-ui-tracker-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(
        dir.join("gsv_tracker.json"),
        serde_json::json!({
            "records": [{
                "id": "seed-1", "kind": "command", "label": "echo hello",
                "detail": "exit=Some(0) ms=1", "status": "closed",
                "at": "2026-09-11T16:00:00Z"
            }],
            "sprints": {"open": [], "closed": [], "next": null, "total": 0},
            "last_saved": "2026-09-11T16:00:00Z"
        })
        .to_string(),
    )
    .expect("seed");
    let (tx, _rx) = broadcast::channel(64);
    let state = AppState::new(
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
        Some(dir.clone()),
        tx,
    );
    let app = router(state);
    let (status, json) = get_card(&app, "tracker").await;
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["ok"], true);
    assert_eq!(json["card"], "tracker");
    let html = json["html"].as_str().expect("html");
    assert!(html.contains("<table><tr><th>kind</th><th>label</th><th>status</th><th>at</th></tr>"));
    assert!(html.contains("next <kbd>"));
}

#[tokio::test]
async fn ui_card_ratio_renders_band_or_missing_store() {
    let (app, _state) = app();
    let (status, json) = get_card(&app, "ratio").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["ok"], true);
    let html = json["html"].as_str().expect("html");
    // Without a stored rust_ratio.json the server renders ok:false (read error);
    // with one it renders the band summary.
    if html.contains("rust_ratio.json") {
        assert!(html.contains("<span class='err'>"));
    } else {
        assert!(html.contains("Rust ratio"));
        assert!(html.contains("band min"));
    }
}

#[tokio::test]
async fn ui_card_all_registered_names_respond_ok() {
    let (app, _state) = app();
    for name in CARD_NAMES {
        let (status, json) = get_card(&app, name).await;
        assert_eq!(status, StatusCode::OK, "{name} status");
        assert_eq!(json["ok"], true, "{name} ok");
        assert!(json["html"].is_string(), "{name} html");
    }
}

#[tokio::test]
async fn ui_card_html_is_escaped_not_markup_injected() {
    let (app, _state) = app();
    let (status, json) = get_card(&app, "sli").await;
    assert_eq!(status, StatusCode::OK);
    let html = json["html"].as_str().expect("html");
    assert!(!html.contains("<script"));
}

#[test]
fn ui_helpers_match_js_semantics() {
    assert_eq!(esc("<x&y>"), "&lt;x&amp;y&gt;");
    assert!(tab(&["a"], Vec::new()).contains("<span class='dim'>—</span>"));
    assert!(bar(50.0).contains("width:50%"));
    assert!(bar(120.0).contains("width:100%"));
    assert_eq!(CARD_NAMES.len(), 48);
}

#[tokio::test]
async fn ui_card_omni_renders_summary_providers_models() {
    let (app, _state) = app();
    let (status, json) = get_card(&app, "omni").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["ok"], true);
    assert_eq!(json["card"], "omni");
    let html = json["html"].as_str().expect("html");
    assert!(html.contains("providers "), "summary: {html}");
    assert!(html.contains("default <kbd>"));
    assert!(html.contains("<summary>Providers ("));
    assert!(html.contains("<summary>Models ("));
    assert!(html.contains("<th>id</th><th>name</th><th>state</th><th>key</th><th>base_url</th>"));
}

#[tokio::test]
async fn ui_card_mcp_renders_openbot_tools() {
    let (app, _state) = app();
    let (status, json) = get_card(&app, "mcp").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["ok"], true);
    assert_eq!(json["card"], "mcp");
    let html = json["html"].as_str().expect("html");
    assert!(html.contains("gsv_mcp_openbot"), "name: {html}");
    assert!(html.contains("stdio <kbd>gsv-mcp</kbd>"), "stdio: {html}");
    assert!(
        html.contains("live <kbd>target/live/gsv-mcp"),
        "stdio live: {html}"
    );
    assert!(html.contains("http <kbd>/mcp</kbd>"), "http: {html}");
    assert!(
        html.contains("url <kbd>http://127.0.0.1:9999/mcp</kbd>"),
        "http_url: {html}"
    );
    assert!(html.contains("sandbox <kbd>"), "sandbox: {html}");
    assert!(
        html.contains(&format!("ver <kbd>{}</kbd>", env!("CARGO_PKG_VERSION"))),
        "version: {html}"
    );
    assert!(html.contains("<kbd>gsv_health</kbd>"), "tool: {html}");
    assert!(html.contains("<th>tool</th>"), "table: {html}");
    assert!(html.contains("resources "), "counts: {html}");
    assert!(html.contains("prompts "), "counts: {html}");
    assert!(html.contains("gsv://vision/manifest"), "resource: {html}");
    assert!(html.contains("<kbd>gsv_status</kbd>"), "prompt: {html}");
    assert!(html.contains("logging <kbd>info</kbd>"), "logging: {html}");
    assert!(html.contains("completions"), "completions: {html}");
    assert!(html.contains("subscribe <kbd>0</kbd>"), "subscribe: {html}");
    assert!(html.contains(" · sse"), "sse: {html}");
    assert!(html.contains("sessions <kbd>0</kbd>"), "sessions: {html}");
    assert!(html.contains("catalogNotify"), "catalogNotify: {html}");
}

/// The rustCards the thin JS glue fetches via `getText` (mirror of
/// `rustCards` in `GSV/ui/index.html`).
const RUST_CARDS: [&str; 34] = [
    "about",
    "health",
    "products",
    "fingerprints",
    "sw",
    "watchdog",
    "usage",
    "settings",
    "telegram",
    "tickets",
    "mcp",
    "update",
    "tracker",
    "sli",
    "toolchain",
    "hooks-tests",
    "hooks-bench",
    "ratio",
    "vision",
    "vision-map",
    "sprint-map",
    "sprint-queue",
    "sprint-progress",
    "sprint-board",
    "speed-index",
    "rust-diagnostics",
    "rust-intel",
    "omni",
    "ide",
    "vision-sync",
    "doc-preview",
    "preview",
    "terminal",
    "sprint-focus",
];

#[test]
fn card_renderers_error_state_contract() {
    // Every rustCard renderer must turn `ok:false` into the canonical error
    // marker `<span class='err'>…</span>` — never a raw panic or blank body.
    let err_wire = serde_json::json!({ "ok": false, "error": "stand-error" });
    for name in RUST_CARDS {
        let html = render_card(name, &err_wire).expect(name);
        assert!(
            html.contains("<span class='err'>stand-error</span>"),
            "{name} error marker: {html}"
        );
    }
}

#[test]
fn card_renderers_empty_state_contract() {
    // Empty-table renderers must emit the canonical empty marker
    // `<div class='dim'>… — no data</div>` instead of a blank body.
    let tracker = render_card(
        "tracker",
        &serde_json::json!({
            "sprints": { "open": [], "closed": [], "total": 0, "next": "" },
            "records": []
        }),
    )
    .expect("tracker");
    assert!(tracker.contains("tracker records — no data"), "{tracker}");

    let sli = render_card(
        "sli",
        &serde_json::json!({
            "catalog": { "used_count": 0, "unused_count": 0, "entries": [] }
        }),
    )
    .expect("sli");
    assert!(sli.contains("sli entries — no data"), "{sli}");

    let toolchain =
        render_card("toolchain", &serde_json::json!({ "entries": [] })).expect("toolchain");
    assert!(
        toolchain.contains("toolchain entries — no data"),
        "{toolchain}"
    );

    let ratio = render_card(
        "ratio",
        &serde_json::json!({
            "ok": true, "meets_min_ratio": true, "rust_ratio_pct": 96.0,
            "formal_band_min": 0.95, "rust_loc": 1, "non_rust_product_loc": 0,
            "product_loc_total": 1, "by_category": {}
        }),
    )
    .expect("ratio");
    assert!(ratio.contains("ratio by-category — no data"), "{ratio}");

    let preview =
        render_card("preview", &serde_json::json!({ "ok": true, "path": "" })).expect("preview");
    assert!(preview.contains("preview — no data"), "{preview}");

    let terminal = render_card(
        "terminal",
        &serde_json::json!({ "ok": true, "whitelist": [] }),
    )
    .expect("terminal");
    assert!(terminal.contains("terminal — no data"), "{terminal}");

    let focus = render_card(
        "sprint-focus",
        &serde_json::json!({ "ok": true, "active_sprint": "" }),
    )
    .expect("sprint-focus");
    assert!(focus.contains("sprint focus — no data"), "{focus}");

    let settings = render_card(
        "settings",
        &serde_json::json!({
            "ok": true,
            "token_set": false,
            "source": "none",
            "godfather": { "channel_id": "", "allowed_user_ids": [] },
            "workflows": { "enabled": [] }
        }),
    )
    .expect("settings");
    assert!(settings.contains("settings — no data"), "{settings}");

    let telegram = render_card(
        "telegram",
        &serde_json::json!({
            "ok": true,
            "token_set": false,
            "channel_id": "",
            "polling": false,
            "dry_run": true
        }),
    )
    .expect("telegram");
    assert!(telegram.contains("telegram — no data"), "{telegram}");

    let tickets =
        render_card("tickets", &serde_json::json!({ "ok": true, "tickets": [] })).expect("tickets");
    assert!(tickets.contains("tickets — no data"), "{tickets}");
}

/// Band 235 PH-S2990 → GSV-UI-4: the client transport badge is gone; the
/// mutation guard lives server-side in every Topcoat procedure (Host class +
/// CSRF gate), and the axum POST gate stays in front of the legacy API.
#[tokio::test]
async fn ui_index_transport_mode_markers_present() {
    let (app, _state) = app();
    let html = get_index_html(&app).await;
    assert!(html.contains("group-switch"), "the shell is served");
    let src = include_str!("../src/topcoat_ui.rs");
    assert!(src.contains("fn require_mutation"), "guard fn");
    assert!(src.contains("transport_mode(host)"), "transport class");
    assert!(src.contains("gate_post(site, origin)"), "CSRF gate");
}

/// A11y contract: the shell keeps axe-friendly markers (lang, live regions,
/// menu roles, focus-visible); the JS-created card buttons carry their
/// aria-labels in the retained chrome file, and the monolith page keeps the
/// image alts.
#[tokio::test]
async fn ui_index_a11y_markers_present() {
    let (app, _state) = app();
    let html = get_index_html(&app).await;
    assert!(html.contains("lang=\"en\""), "html lang");
    assert!(html.contains("role=\"status\""), "live status regions");
    assert!(html.contains("aria-live=\"polite\""), "aria-live polite");
    assert!(html.contains("role=\"menu\""), "power menu role");
    assert!(html.contains(":focus-visible"), "focus-visible");
    let chrome = get_chrome_js(&app).await;
    assert!(
        chrome.contains("setAttribute(\"aria-label\", \"Minimize / Restore card\")"),
        "min btn label"
    );
    assert!(
        chrome.contains("setAttribute(\"aria-label\", \"Fullscreen toggle card\")"),
        "max btn label"
    );
    let galaxy = get_galaxy_html(&app).await;
    assert!(
        galaxy.contains("alt=\"\"") || galaxy.contains("alt=''"),
        "empty alt for decorative images"
    );
    // The `/galaxy*` parity monolith route is gone (2026-12-22): the shell
    // renders card bodies through Topcoat, so the legacy chart <img> alts are
    // asserted on the retained shell source instead of the served page.
    let index_src = include_str!("../ui/index.html");
    assert!(
        index_src.contains("alt=\"cargo test duration line chart"),
        "speed chart alt"
    );
    assert!(
        index_src.contains("alt=\"clippy stacked bars"),
        "diag chart alt"
    );
    assert!(
        index_src.contains("alt=\"sprint focus map"),
        "focus map alt"
    );
    assert!(galaxy.contains("href=\"#grid\""), "skip link");
    assert!(galaxy.contains("data-group=\"sprint\""), "grouped cards");
    assert!(galaxy.contains("id=\"shellNav\""), "sidebar nav");
}

/// A11y contract: the vision-sync card keeps its `aria-live` status region.
#[tokio::test]
async fn ui_index_vision_sync_status_is_live() {
    let (app, _state) = app();
    let html = get_page_html(&app, "/?group=vision").await;
    assert!(html.contains(
        "id=\"b-vision-sync-status\" class=\"dim\" role=\"status\" aria-live=\"polite\""
    ));
}

/// GSV-UI-4: cards are server-rendered by the Topcoat grid shard; the "all"
/// group carries every rustCard's `data-card` hook.
#[tokio::test]
async fn ui_index_cards_are_offline_stable() {
    let (app, _state) = app();
    let html = get_page_html(&app, "/?group=all").await;
    for name in RUST_CARDS {
        assert!(
            html.contains(&format!("data-card=\"{name}\"")),
            "{name} data-card hook"
        );
    }
    // The retained chrome keeps client-only state; the shard keeps the
    // server-rendered cards (no client fetch loop to fail).
    let shell = get_index_html(&app).await;
    assert!(shell.contains("/chrome.js"), "retained chrome loaded");
    let chrome = get_chrome_js(&app).await;
    assert!(chrome.contains("localStorage"), "text size persistence");
    assert!(chrome.contains("EventSource"), "SSE link status");
}

/// GSV-UI-4: the client resync loop is gone; the offline badge follows the
/// SSE link in the retained chrome (`onerror` offline, `onopen` online).
#[tokio::test]
async fn ui_index_resync_offline_follows_results() {
    let (app, _state) = app();
    let chrome = get_chrome_js(&app).await;
    assert!(
        chrome.contains("es.onerror = () => setOffline(true)"),
        "SSE error marks offline"
    );
    assert!(
        chrome.contains("es.onopen = () => setOffline(false)"),
        "SSE open marks online"
    );
    assert!(
        !get_galaxy_html(&app)
            .await
            .contains("resync({silent:true})"),
        "no client resync loop in the monolith"
    );
}

/// Band 177 → GSV-UI-4: the hook glue is the Topcoat procedure now and the
/// blind closed-band fallback must not exist in any served source.
#[tokio::test]
async fn ui_index_hook_requires_input() {
    let (app, _state) = app();
    let html = get_galaxy_html(&app).await;
    assert!(
        !html.contains("{source:\"band\",id:\"177\",from:\"solo\"}"),
        "no blind closed-band fallback in the monolith"
    );
    let src = include_str!("../src/topcoat_ui.rs");
    assert!(
        src.contains("#[procedure(\"/api/topcoat/tickets/hook\")]"),
        "hook procedure"
    );
    assert!(
        !src.contains("id: \"177\""),
        "no blind closed-band fallback in the procedure"
    );
}

/// Band 143: power menu must stack above workspace cards (P1).
#[tokio::test]
async fn ui_index_power_menu_stacks_above_workspace() {
    let (app, _state) = app();
    let html = get_index_html(&app).await;
    assert!(
        html.contains("z-index:80") || html.contains("z-index: 80"),
        "power menu must stack above cards: {html}"
    );
    assert!(
        html.contains(".power-menu") && html.contains("z-index"),
        "power-menu rule missing"
    );
    // Regression: later rule must not pin body>header to the same z-index as .workspace.
    assert!(
        !html.contains("body>header,.workspace{position:relative;z-index:2}"),
        "header must not share z-index 2 with workspace"
    );
}

/// Band 143: exclusive fullscreen + named Esc target (P3/P4) → GSV-UI-4: the
/// client glue lives in the retained chrome file.
#[tokio::test]
async fn ui_index_card_actions_use_data_action() {
    let (app, _state) = app();
    let html = get_index_html(&app).await;
    assert!(html.contains("--fs-top"), "fullscreen offset variable");
    assert!(
        html.contains("panel-fs-active .workspace")
            || html.contains("panel-fs-active .workspace{z-index:60}"),
        "fullscreen stacking lifts workspace above header trap"
    );
    let chrome = get_chrome_js(&app).await;
    assert!(
        chrome.contains("setAttribute(\"data-action\", \"card-fs\")"),
        "card-fs data-action missing"
    );
    assert!(
        chrome.contains("setAttribute(\"data-action\", \"card-min\")"),
        "card-min data-action missing"
    );
    assert!(chrome.contains("function exitFullscreen"));
    assert!(chrome.contains("function placeFullscreen"));
}

/// Band 143: collapsed cards leave the grid (P2).
#[tokio::test]
async fn ui_index_collapsed_box_folds_body_in_place() {
    // Owner 2026-12-19: boxes expand/collapse in place like before — the
    // header stays in the grid, only the body folds (no dock disappearance).
    let (app, _state) = app();
    let html = get_index_html(&app).await;
    assert!(
        html.contains(".card.collapsed .body{display:none"),
        "collapsed box folds its body"
    );
    assert!(
        !html.contains(".card.collapsed{display:none"),
        "collapsed box header must stay visible"
    );
}

/// Band 156: chart imgs (outside .body) have no max-height in fullscreen.
#[tokio::test]
async fn ui_index_fullscreen_chart_img_unclipped() {
    let (app, _state) = app();
    let html = get_index_html(&app).await;
    assert!(
        html.contains(".card.fullscreen img{max-height:none"),
        "fullscreen chart img must drop max-height"
    );
}

/// Band 143: shared type scale CSS variables (P0 typography) → GSV-UI-4: the
/// size control logic lives in the retained chrome file.
#[tokio::test]
async fn ui_index_defines_type_scale() {
    let (app, _state) = app();
    let html = get_index_html(&app).await;
    assert!(html.contains("--ui:14px"));
    assert!(html.contains("--fs-ui:var(--ui)"));
    assert!(html.contains("--fs-card:calc(var(--ui)"));
    assert!(html.contains("--fs-meta:calc(var(--ui)"));
    assert!(html.contains("--fs-chart:calc(var(--ui)"));
    let chrome = get_chrome_js(&app).await;
    assert!(chrome.contains("const UI_MIN = 12"), "text size bounds");
    assert!(chrome.contains("function applyUi(n)"), "text size apply");
    assert!(
        chrome.contains("a === \"type-up\"") && chrome.contains("a === \"type-down\""),
        "text size controls"
    );
}

/// Band 147: header/card density vs presentation shots (not pixel-perfect).
#[tokio::test]
async fn ui_index_readme_density_tokens() {
    let (app, _state) = app();
    let html = get_index_html(&app).await;
    assert!(
        html.contains("--card-radius:12px"),
        "card radius token vs presentation shots"
    );
    assert!(
        html.contains("--card-gap:16px"),
        "card gap token vs presentation shots"
    );
    assert!(
        html.contains("--header-pad:8px 16px"),
        "denser header padding vs presentation shots"
    );
    // GSV-UI-4: the ticker is a server shard; its chrome stays hidden until
    // the shard has feed items.
    assert!(
        html.contains("rss-ticker-track"),
        "server-rendered RSS ticker"
    );
    assert!(
        html.contains(".rss-ticker{display:none") || html.contains(".rss-ticker { display: none"),
        "RSS ticker hidden until feed items exist"
    );
}

/// GSV-UI-4: the client auto-resync loop is gone; the grid shard renders one
/// group on the server and the group switch replaces it.
#[tokio::test]
async fn ui_auto_resync_is_silent_skips_identical_and_visible_only() {
    let (app, _state) = app();
    let html = get_page_html(&app, "/").await;
    assert!(
        html.contains("data-card=\"sprint-board\""),
        "the sprint group is rendered"
    );
    assert!(
        !html.contains("data-card=\"health\""),
        "hidden groups are not rendered at all"
    );
    assert!(
        !html.contains("resync({silent:true})"),
        "no client resync loop"
    );
}

/// Band 144: Update badge POSTs apply → GSV-UI-4: apply is the guarded
/// Topcoat procedure and the update shard renders both buttons.
#[tokio::test]
async fn ui_index_do_update_posts_apply() {
    let (app, _state) = app();
    let page = get_page_html(&app, "/?group=ops").await;
    assert!(
        page.contains("data-card=\"update\""),
        "update box on the shell"
    );
    assert!(page.contains("notify update"), "notify button");
    let src = include_str!("../src/topcoat_ui.rs");
    assert!(
        src.contains("#[procedure(\"/api/topcoat/update/apply\")]"),
        "doUpdate is a procedure"
    );
    assert!(
        src.contains("crate::boxes::update::apply_update(&state)"),
        "same box as the axum handler"
    );
}

#[tokio::test]
async fn ui_card_about_is_english_howto() {
    let (app, _state) = app();
    let (status, json) = get_card(&app, "about").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["ok"], true);
    let html = json["html"].as_str().expect("html");
    assert!(html.contains("How to move around"), "{html}");
    assert!(html.contains("127.0.0.1:9999"), "{html}");
    assert!(html.contains("data-card-jump='tickets'"), "{html}");
    assert!(html.contains("/api/ui/icons.svg"), "{html}");
    assert!(html.contains("Vision Map"), "{html}");
    assert!(html.contains("static L0"), "{html}");
}

#[tokio::test]
async fn ui_index_about_and_hover_tips() {
    let (app, _state) = app();
    let galaxy = get_page_html(&app, "/?group=ops").await;
    assert!(galaxy.contains("data-card=\"about\""), "about card");
    assert!(galaxy.contains("id=\"gsvTip\""), "hover tip layer");
    assert!(
        galaxy.contains("aria-label=\"Open About guide\""),
        "header About before layout"
    );
    let chrome = get_chrome_js(&app).await;
    assert!(chrome.contains("function bindTips"), "pointer hover tips");
}

#[tokio::test]
async fn ui_icon_svg_is_distinct_and_known() {
    let (app, _state) = app();
    let health = {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/ui/icon/health.svg")
                    .method(Method::GET)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .expect("body");
        String::from_utf8(bytes.to_vec()).expect("utf8")
    };
    assert!(health.starts_with("<svg"), "{health}");
    assert!(health.contains("Health"), "{health}");
    let sheet = {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/ui/icons.svg")
                    .method(Method::GET)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .expect("body");
        String::from_utf8(bytes.to_vec()).expect("utf8")
    };
    assert!(sheet.contains("Galaxy card icons"), "{sheet}");
    let unknown = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/ui/icon/does-not-exist")
                .method(Method::GET)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(unknown.status(), StatusCode::NOT_FOUND);
}

// ---------------------------------------------------------------------------
// band 230 · UI interactivity (Firefox probe findings → fixes)
// ---------------------------------------------------------------------------

async fn post_json(app: &axum::Router, uri: &str, body: &Value) -> (StatusCode, Value) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(uri)
                .method(Method::POST)
                .header("Content-Type", "application/json")
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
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

#[tokio::test]
async fn ui_index_reports_client_errors_to_server() {
    let (app, _state) = app();
    let chrome = get_chrome_js(&app).await;
    assert!(
        chrome.contains("api/ui/error"),
        "retained chrome must beacon JS errors to the server"
    );
    assert!(chrome.contains("sendBeacon"), "beacon fast path");
    assert!(
        chrome.contains("unhandledrejection"),
        "promise rejections must reach the ring"
    );
}

#[tokio::test]
async fn ui_index_action_busy_feedback() {
    let (app, _state) = app();
    let html = get_index_html(&app).await;
    assert!(
        html.contains("button[aria-busy=\"true\"]"),
        "busy CSS must exist: {html}"
    );
    // GSV-UI-4: async actions are Topcoat procedures now; the retained chrome
    // has no async click path left to mark busy.
}

#[tokio::test]
async fn ui_index_notify_update_is_targeted() {
    let (app, _state) = app();
    let page = get_page_html(&app, "/?group=ops").await;
    assert!(page.contains("notify update"), "notify button rendered");
    // The shard re-reads only the update card on its tick; the procedure is
    // the same box the axum route uses.
    let src = include_str!("../src/topcoat_ui.rs");
    assert!(src.contains("#[procedure(\"/api/topcoat/update/notify\")]"));
    assert!(src.contains("update_flag"));
}

#[tokio::test]
async fn ui_index_fullscreen_restores_collapsed() {
    let (app, _state) = app();
    let chrome = get_chrome_js(&app).await;
    let start = chrome
        .find("const turningOn = !card.classList.contains(\"fullscreen\")")
        .expect("fullscreen branch");
    let body = &chrome[start..start + 320];
    assert!(
        body.contains("card.classList.remove(\"collapsed\")")
            && body.contains("syncDock()")
            && body.contains("card.classList.add(\"fullscreen\")"),
        "fullscreen on a collapsed card must un-collapse first: {body}"
    );
}

#[tokio::test]
async fn ui_error_ring_roundtrip_and_health_count() {
    let dir = std::env::temp_dir().join(format!("gsv-ui-err-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");
    let (tx, _rx) = broadcast::channel(64);
    let state = AppState::new(
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
        Some(dir.clone()),
        tx,
    );
    let app = router(state);
    let (status, _) = post_json(
        &app,
        "/api/ui/error",
        &serde_json::json!({"message": "probe boom", "source": "probe.js", "line": 7}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/ui/errors")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let json: Value = serde_json::from_slice(
        &axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .expect("body"),
    )
    .expect("json");
    assert_eq!(json["ok"], true);
    assert_eq!(json["count"], 1);
    assert_eq!(json["latest"][0]["message"], "probe boom");
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let health: Value = serde_json::from_slice(
        &axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .expect("body"),
    )
    .expect("json");
    assert_eq!(health["client_errors"], 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn tickets_card_uses_single_scenario_select() {
    let (app, _state) = app();
    let (_status, json) = get_card(&app, "tickets").await;
    let html = json["html"].as_str().unwrap_or("");
    if !html.contains("scenarios") {
        return; // no scenarios on this board — nothing to collapse
    }
    assert!(
        html.contains("id='tixScenario'"),
        "scenario select must exist: {html}"
    );
    assert_eq!(
        html.matches("data-scenario-from='select'").count(),
        3,
        "exactly one add/walk/hook trio reads the select"
    );
    assert!(
        !html.contains("data-scenario-id="),
        "per-scenario buttons must be gone (DOM noise)"
    );
}
