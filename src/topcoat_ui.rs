//! Topcoat UI for the GSV hub (feature `topcoat-ui`, default on since
//! GSV-UI-4, 2026-12-17; `--no-default-features` keeps the legacy monolith).
//!
//! The hub keeps its hand-rolled accept loop and the `/api/wgpu/ws` push
//! channel on the raw stream; Topcoat is mounted *inside* the axum router as
//! the root fallback via [`TowerService`] (see `server::router`), so it only
//! answers paths axum does not own. No second listener, no replaced serve
//! loop.
//!
//! Pages mirror the Galaxy UI: `/galaxy` serves the shell verbatim and
//! `/galaxy2` renders the 35 cards from a parsed table. The same router is
//! used by the loopback-only `gsv-topcoat-pilot` bin.

use std::collections::HashMap;
use std::future::Future;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use topcoat::{
    asset::{
        AssetBundle, Manifest, ManifestEntry, RawAsset, RouterBuilderAssetExt, MANIFEST_NAME,
        MANIFEST_VERSION,
    },
    context::{try_context, Cx},
    router::{page, Router},
    runtime::{expr, procedure, shard, signal, Event, RuntimeLayer, SCRIPT},
    view::{component, view, BoxView, NodeViewParts, PartsWriter, View},
};

const HUB_METRICS: &str = "http://127.0.0.1:9999/api/sys/metrics";
/// Generated runtime bundle (gitignored `data/`), next to the durable boxes.
const ASSET_DIR: &str = "data/topcoat_assets";
/// The real Galaxy UI, served verbatim for the parity pages.
const INDEX_HTML: &str = include_str!("../ui/index.html");

/// Shared Topcoat router: the hub fallback and the pilot bin both use it.
///
/// `state` registers [`AppState`](crate::AppState) in the request context for
/// the shard pages; the pilot passes `None`. `/` is registered for the pilot;
/// in the hub the axum `/` route wins and the fallback never sees it (covered
/// by a contract test).
pub fn router(state: Option<crate::AppState>) -> Router {
    let mut builder = Router::builder()
        .page(home)
        .page(pilot)
        .page(galaxy)
        .page(galaxy2);
    if let Some(assets) = runtime_assets() {
        builder = builder.assets(assets);
        if let Some(state) = state {
            builder = builder
                .page(galaxy_live)
                .page(galaxy_grid)
                .page(galaxy_tickets)
                .page(galaxy_products)
                .page(galaxy_ops)
                .page(galaxy_create)
                .page(galaxy_dashboard)
                .page(galaxy_preview)
                .page(galaxy_doc_preview)
                .page(galaxy_vision_map)
                .page(galaxy_sprint_focus)
                .page(galaxy_omni)
                .page(galaxy_update)
                .page(galaxy_chrome)
                .page(galaxy_header)
                .page(galaxy_shell)
                .route(card_live)
                .route(grid_live)
                .route(tickets_live)
                .route(products_live)
                .route(ops_live)
                .route(create_live)
                .route(preview_live)
                .route(doc_preview_live)
                .route(node_search_live)
                .route(sprint_focus_live)
                .route(rss_ticker_live)
                .route(omni_live)
                .route(update_live)
                .route(chrome_live)
                .route(header_live)
                .route(ticket_claim)
                .route(ticket_done)
                .route(ticket_error)
                .route(ticket_reclaim)
                .route(ticket_reopen)
                .route(ticket_presence)
                .route(ticket_next)
                .route(ranks_review)
                .route(update_notify)
                .route(telegram_poll)
                .route(vision_sync)
                .route(ticket_walk)
                .route(ticket_walk_scenario)
                .route(ticket_bench)
                .route(ticket_create)
                .route(ticket_from_scenario)
                .route(ticket_hook)
                .route(terminal_run)
                .route(settings_save)
                .route(product_select)
                .route(product_open)
                .route(ide_select)
                .route(omni_test)
                .route(update_apply)
                .with(state);
        }
        builder = builder.layer(RuntimeLayer::new());
    }
    builder.build()
}

/// The runtime assets, materialized once per process.
fn runtime_assets() -> Option<AssetBundle> {
    static CACHE: OnceLock<Option<AssetBundle>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let dir = Path::new(ASSET_DIR);
            if let Ok(bundle) = AssetBundle::load_dir(dir) {
                // Reuse a manifest that already carries the runtime script.
                if bundle.get(SCRIPT.id()).is_some() {
                    return Some(bundle);
                }
            }
            let exe = std::env::current_exe().ok()?;
            let binary = std::fs::read(exe).ok()?;
            match materialize_runtime_assets(&binary, dir) {
                Ok(bundle) => Some(bundle),
                Err(e) => {
                    eprintln!(
                        "topcoat: runtime assets unavailable ({e}); serving static pages only"
                    );
                    None
                }
            }
        })
        .clone()
}

/// Materializes the `asset!` declarations embedded in `binary` into `dir` and
/// loads them as a bundle.
///
/// This is the bundler step reduced to what the hub needs, on public Topcoat
/// APIs only: [`RawAsset::find_in_binary`] recovers each declaration (id,
/// source path, options), the source files are copied next to a
/// [`Manifest`]. An existing manifest is reused as-is.
pub fn materialize_runtime_assets(binary: &[u8], dir: &Path) -> std::io::Result<AssetBundle> {
    if dir.join(MANIFEST_NAME).is_file() {
        return AssetBundle::load_dir(dir);
    }
    let declarations = RawAsset::find_in_binary(binary);
    if declarations.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no embedded topcoat assets in this binary",
        ));
    }
    std::fs::create_dir_all(dir)?;
    let mut entries: Vec<ManifestEntry> = Vec::new();
    for raw in declarations {
        if entries.iter().any(|e| e.id == raw.id()) {
            continue;
        }
        let Ok(contents) = std::fs::read(raw.path()) else {
            continue;
        };
        let hash = sha256_hex(&contents);
        let source = Path::new(raw.path());
        let stem = source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("asset");
        let ext = source.extension().and_then(|s| s.to_str()).unwrap_or("bin");
        let file = format!("{stem}-{}.{ext}", &hash[..16]);
        std::fs::write(dir.join(&file), &contents)?;
        entries.push(ManifestEntry {
            id: raw.id(),
            file,
            hash,
            content_type: content_type(ext).to_string(),
        });
    }
    if !entries.iter().any(|e| e.id == SCRIPT.id()) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "runtime script not among the embedded assets",
        ));
    }
    Manifest {
        version: MANIFEST_VERSION,
        assets: entries,
    }
    .save(dir.join(MANIFEST_NAME))?;
    AssetBundle::load_dir(dir)
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn content_type(ext: &str) -> &'static str {
    match ext {
        "js" | "mjs" => "text/javascript",
        "css" => "text/css",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "woff2" => "font/woff2",
        "json" => "application/json",
        _ => "application/octet-stream",
    }
}

/// Trusted raw HTML node: renders repo-owned markup verbatim.
/// Never pass user input through this (XSS).
struct RawHtml(String);

impl NodeViewParts for RawHtml {
    fn into_view_parts(self, _cx: &Cx, parts: &mut PartsWriter<'_>) {
        parts.push_str_unescaped(&self.0);
    }
}

/// Splits the Galaxy UI into `<head>` inner and `<body>` inner content.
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

/// `?group=` on the grid/shell pages.
#[derive(serde::Deserialize)]
struct GroupQuery {
    group: Option<String>,
}

/// The group from `?group=` when it is one of the shell groups, else
/// `default`. Server-side group persistence without client storage.
fn group_from_query(cx: &Cx, default: &str) -> String {
    let wanted = topcoat::router::parse_query_params::<GroupQuery>(cx)
        .ok()
        .and_then(|q| q.group)
        .unwrap_or_default();
    if matches!(
        wanted.as_str(),
        "ops" | "vision" | "sprint" | "studio" | "all"
    ) {
        wanted
    } else {
        default.to_string()
    }
}

async fn hub_metrics() -> serde_json::Value {
    match reqwest::get(HUB_METRICS).await {
        Ok(resp) => resp.json().await.unwrap_or(serde_json::Value::Null),
        Err(_) => serde_json::Value::Null,
    }
}

/// One Galaxy card parsed from the original `main#grid` markup.
struct Card<'a> {
    class: &'a str,
    card: &'a str,
    group: &'a str,
    title: &'a str,
    hint: &'a str,
    body: &'a str,
}

fn attr<'a>(line: &'a str, name: &str) -> &'a str {
    let pat = format!("{name}=\"");
    match line.find(&pat) {
        Some(i) => {
            let rest = &line[i + pat.len()..];
            rest.split('"').next().unwrap_or("")
        }
        None => "",
    }
}

/// Parses every `<section class="card ...">` line of the original main.
fn parse_cards(main_inner: &str) -> Vec<Card<'_>> {
    let mut out = Vec::new();
    for line in main_inner.lines() {
        let t = line.trim();
        if !t.starts_with("<section class=\"card") {
            continue;
        }
        let class = attr(t, "class");
        let card = attr(t, "data-card");
        let group = attr(t, "data-group");
        let h2 = t.find("<h2>").map(|i| i + 4).unwrap_or(0);
        let h2_end = t.find("</h2>").unwrap_or(0);
        let heading = &t[h2..h2_end];
        let (title, hint) = match heading.find("<span class=\"hint\">") {
            Some(i) => {
                let rest = &heading[i + "<span class=\"hint\">".len()..];
                let hint = rest.split("</span>").next().unwrap_or("");
                (&heading[..i], hint)
            }
            None => (heading, ""),
        };
        let body_start = h2_end + "</h2>".len();
        let body = t[body_start..]
            .strip_suffix("</section>")
            .unwrap_or(&t[body_start..]);
        out.push(Card {
            class,
            card,
            group,
            title,
            hint,
            body,
        });
    }
    out
}

#[component]
async fn card(
    cx: &Cx,
    class: &str,
    card: &str,
    group: &str,
    title: &str,
    hint: &str,
    body: &str,
) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <section class=(class) data-card=(card) data-group=(group)>
            <h2>(title) if !hint.is_empty() { <span class="hint">(hint)</span> }</h2>
            (RawHtml(body.to_string()))
        </section>
    })
}

#[page("/galaxy2")]
async fn galaxy2(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, body) = split_doc(INDEX_HTML);
    let main_open = body
        .find("<main id=\"grid\">")
        .map(|i| i + "<main id=\"grid\">".len());
    let main_close = body.find("</main>");
    let (pre, main_inner, post) = match (main_open, main_close) {
        (Some(a), Some(b)) if a <= b => (
            &body[..a - "<main id=\"grid\">".len()],
            &body[a..b],
            &body[b + "</main>".len()..],
        ),
        _ => (body, "", ""),
    };
    let cards = parse_cards(main_inner);
    // Chrome (skip link, backdrop, nebula, starfield, RSS ticker) is a typed
    // component; the rest of the pre-main body stays raw until its own band.
    let header_on = match pre.find("<header>") {
        Some(i) => &pre[i..],
        None => pre,
    };
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="sprint">
                chrome()
                (RawHtml(header_on.to_string()))
                <main id="grid">
                    for c in cards {
                        card(class: c.class, card: c.card, group: c.group, title: c.title, hint: c.hint, body: c.body)
                    }
                </main>
                (RawHtml(post.to_string()))
            </body>
        </html>
    })
}

/// Page chrome above the header: skip link, backdrops, starfield, RSS ticker.
#[component]
async fn chrome(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <a class="skip" href="#grid">"Skip to cards"</a>
        <div class="galaxy-backdrop" aria-hidden="true"><img id="galaxyBackdrop" src="/api/vision/galaxy.svg" alt=""></div>
        <div class="nebula" aria-hidden="true"></div>
        <img id="starfield" src="/api/vision/starfield.svg?mode=fx" alt="" aria-hidden="true">
        <div id="rssTicker" class="rss-ticker" aria-label="Sprint feed ticker"><span class="rss-ticker-label" title="FM §5.12 feed from feed.json">"Feed"</span><div class="rss-ticker-viewport" aria-live="polite"><ul class="rss-ticker-track" id="rssTickerTrack"></ul></div></div>
    })
}

#[page("/galaxy")]
async fn galaxy(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, body) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="sprint">(RawHtml(body.to_string()))</body>
        </html>
    })
}

#[page("/pilot")]
async fn pilot(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let hub = hub_metrics().await;
    let vision: serde_json::Value = std::fs::read_to_string("docs/vision/manifest.json")
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(serde_json::Value::Null);

    let reachable = !hub.is_null();
    let version = hub["hub"]["version"].as_str().unwrap_or("-").to_string();
    let ram = hub["hub"]["ram_load_pct"]
        .as_f64()
        .map(|v| format!("{v:.1} %"))
        .unwrap_or_else(|| "-".to_string());
    let alive = hub["mesh"]["alive"]
        .as_u64()
        .map(|v| v.to_string())
        .unwrap_or_else(|| "-".to_string());
    // Cluster degradation at a glance: done vs failed mesh tasks (a rising
    // failed count is dead-lettered / holder-dead work, not silent loss).
    let mesh_tasks = match (
        hub["mesh"]["tasks_done"].as_u64(),
        hub["mesh"]["tasks_failed"].as_u64(),
    ) {
        (Some(done), Some(failed)) => format!("{done} done / {failed} failed"),
        _ => "-".to_string(),
    };
    let rev = vision["revision"]
        .as_u64()
        .map(|v| v.to_string())
        .unwrap_or_else(|| "-".to_string());

    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>"GSV Galaxy - Topcoat pilot"</title></head>
            <body>
                <h1>"GSV Galaxy (Topcoat pilot)"</h1>
                <dl>
                    <dt>"Hub reachable"</dt><dd>(reachable)</dd>
                    <dt>"Hub version"</dt><dd>(version)</dd>
                    <dt>"RAM load"</dt><dd>(ram)</dd>
                    <dt>"Mesh peers alive"</dt><dd>(alive)</dd>
                    <dt>"Mesh tasks"</dt><dd>(mesh_tasks)</dd>
                    <dt>"Vision revision"</dt><dd>(rev)</dd>
                </dl>
                <p class="muted">"Rendered on the server; no client JavaScript."</p>
            </body>
        </html>
    })
}

/// First migrated page: a live Galaxy card behind the Topcoat runtime.
///
/// The inline JS used to fetch `/api/ui/card/{name}` and inject it; here the
/// card is rendered by a shard on the server and the refresh button bumps a
/// signal, which re-runs the shard through its own endpoint.
#[page("/galaxy-live")]
async fn galaxy_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <title>"GSV Galaxy live"</title>
            </head>
            <body data-group="sprint">
                topcoat::runtime::script()
                card_live(name: String::from("health"))
            </body>
        </html>
    })
}

/// One live Galaxy card. The body comes from the same `card_wire` +
/// `render_card` path as the axum `/api/ui/card/{name}` route.
///
/// Read-only: no auth guard is needed here. Write shards/procedures take the
/// header-JWT guard design before the first mutating batch.
#[shard("/galaxy/card")]
async fn card_live(cx: &Cx, name: String) -> topcoat::Result<impl View + '_> {
    let tick = signal(cx, || 0u64);
    let state = try_context::<crate::AppState>(cx).cloned();
    let wire = match &state {
        Some(state) => crate::server::ui_card_wire(state, &name).await,
        None => None,
    };
    let html = match &wire {
        Some(wire) => crate::boxes::ui::render_card(&name, wire).unwrap_or_default(),
        None => format!("<span class='err'>unknown card: {name}</span>"),
    };
    Ok(view! {
        <section class="card" data-card=(name.clone()) data-group="topcoat">
            <h2>(name) " " <button type="button" @click=$(|_e: Event| tick.increment())>"refresh"</button></h2>
            <div class="body">(RawHtml(html))</div>
            <span class="dim">"renders " $(tick.get())</span>
        </section>
    })
}

/// Batch 39: the RSS ticker (`loadRssTicker` inline JS) renders on the
/// server from the same card wire, with a refresh tick.
#[shard("/galaxy/rss-ticker")]
async fn rss_ticker_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let tick = signal(cx, || 0u64);
    let state = try_context::<crate::AppState>(cx).cloned();
    let wire = match &state {
        Some(state) => crate::server::ui_card_wire(state, "rss-ticker").await,
        None => None,
    };
    let html = match &wire {
        Some(wire) => crate::boxes::ui::render_card("rss-ticker", wire).unwrap_or_default(),
        None => String::new(),
    };
    // Legacy shell hid the ticker until feed items exist (CSS display:none,
    // JS showed it); the server knows the items, so it shows the strip
    // itself when the feed is non-empty. Empty feed stays honestly hidden.
    let ticker_style = if html.contains("rss-ticker-item") {
        "display:flex"
    } else {
        "display:none"
    };
    Ok(view! {
        <div class="rss-ticker" style=(ticker_style) aria-label="Sprint feed ticker">
            <span class="rss-ticker-label" title="FM §5.12 feed from feed.json">"Feed"</span>
            <div class="rss-ticker-viewport" aria-live="polite">
                <ul class="rss-ticker-track">(RawHtml(html))</ul>
            </div>
            <button type="button" @click=$(|_e: Event| tick.increment())>"refresh"</button>
        </div>
    })
}

/// Batch 2: the group switch and the per-group card refresh (the inline
/// `setGroup` + `visibleRustCards` + `getText` loop) run on the server.
#[page("/galaxy-grid")]
async fn galaxy_grid(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let group = group_from_query(cx, "sprint");
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group=(group.clone())>
                topcoat::runtime::script()
                grid_live(group: group)
            </body>
        </html>
    })
}

/// One card of a live group render.
struct LiveCard {
    anchor: String,
    body_id: String,
    class: String,
    card: String,
    group: String,
    title: String,
    icon: String,
    hint: String,
    html: String,
    events: String,
    wire: Option<serde_json::Value>,
}

/// Every Galaxy card parsed once from the original shell. The shell is a
/// compile-time constant, so re-parsing it on every group switch (twice:
/// the group plus the nav) was pure repeated work.
fn all_cards() -> &'static [Card<'static>] {
    static CACHE: OnceLock<Vec<Card<'static>>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let (_, body) = split_doc(INDEX_HTML);
        let main_open = body
            .find("<main id=\"grid\">")
            .map(|i| i + "<main id=\"grid\">".len());
        let main_close = body.find("</main>");
        let main_inner = match (main_open, main_close) {
            (Some(a), Some(b)) if a <= b => &body[a..b],
            _ => body,
        };
        parse_cards(main_inner)
    })
}

/// The Galaxy cards of one group, in page order, from the original shell.
fn cards_in_group(group: &str) -> Vec<&'static Card<'static>> {
    let all = all_cards();
    if group == "all" {
        return all.iter().collect();
    }
    all.iter().filter(|c| c.group == group).collect()
}

/// Short-lived card-wire cache for group switching.
///
/// A group switch used to re-run every box wire of the target group
/// sequentially; on the owner's Windows box several wires spawn processes
/// or walk the filesystem, so the shard took tens of seconds and the click
/// looked dead (SubQ Windows check, 2026-12-19). Wires now run in parallel
/// and a switch back within the TTL reuses the last wire. The resync tick
/// is part of the key, so Resync always refetches; the repo/data roots are
/// part of the key so tests and other trees never share entries.
const WIRE_CACHE_TTL: Duration = Duration::from_secs(5);

type WireCacheKey = (String, String, &'static str, u64);
type WireCacheMap = HashMap<WireCacheKey, (Instant, Option<serde_json::Value>)>;

fn wire_cache() -> &'static Mutex<WireCacheMap> {
    static CACHE: OnceLock<Mutex<WireCacheMap>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn wire_cache_get(key: &WireCacheKey) -> Option<Option<serde_json::Value>> {
    let mut guard = wire_cache().lock().ok()?;
    guard.retain(|_, (at, _)| at.elapsed() < WIRE_CACHE_TTL);
    guard.get(key).map(|(_, wire)| wire.clone())
}

fn wire_cache_put(key: WireCacheKey, wire: Option<serde_json::Value>) {
    if let Ok(mut guard) = wire_cache().lock() {
        guard.retain(|_, (at, _)| at.elapsed() < WIRE_CACHE_TTL);
        guard.insert(key, (Instant::now(), wire));
    }
}

/// Events that already happened in a box, from its own wire only.
///
/// Legacy boxes showed their history inside the expanded box. The wire
/// carries it under a few known keys (`events`, `history`, `feed_items`,
/// `recent`, nested at most a couple of levels); anything else is not an
/// event and is not invented here. No source rows = an honest empty line.
fn box_events_html(wire: Option<&serde_json::Value>) -> String {
    fn collect(v: &serde_json::Value, depth: usize, out: &mut Vec<String>) {
        if depth > 3 || out.len() >= 24 {
            return;
        }
        match v {
            serde_json::Value::Object(map) => {
                for (k, val) in map {
                    if matches!(k.as_str(), "events" | "history" | "feed_items" | "recent") {
                        if let Some(rows) = val.as_array() {
                            for row in rows.iter().take(12) {
                                out.push(event_line(row));
                            }
                            continue;
                        }
                    }
                    collect(val, depth + 1, out);
                }
            }
            serde_json::Value::Array(rows) => {
                for row in rows.iter().take(12) {
                    collect(row, depth + 1, out);
                }
            }
            _ => {}
        }
    }
    fn field(row: &serde_json::Value, keys: &[&str]) -> Option<String> {
        keys.iter().find_map(|k| match row.get(k) {
            Some(serde_json::Value::String(s)) if !s.is_empty() => Some(s.clone()),
            Some(serde_json::Value::Number(n)) => Some(n.to_string()),
            Some(serde_json::Value::Bool(b)) => Some(b.to_string()),
            _ => None,
        })
    }
    fn event_line(row: &serde_json::Value) -> String {
        if let Some(s) = row.as_str() {
            return s.to_string();
        }
        let when = field(
            row,
            &["ts", "time", "at", "date", "recorded_at", "created_at"],
        );
        let kind = field(row, &["kind", "type", "event", "status", "action"]);
        let what = field(
            row,
            &["title", "name", "message", "text", "summary", "label", "id"],
        );
        let parts: Vec<String> = [when, kind, what].into_iter().flatten().collect();
        if parts.is_empty() {
            // A row with no readable fields is still a recorded event; show
            // its keys rather than dropping or inventing a description.
            match row.as_object() {
                Some(map) => map.keys().cloned().collect::<Vec<_>>().join(" · "),
                None => row.to_string(),
            }
        } else {
            parts.join(" · ")
        }
    }
    let mut rows = Vec::new();
    if let Some(wire) = wire {
        collect(wire, 0, &mut rows);
    }
    rows.retain(|r| !r.trim().is_empty());
    rows.dedup();
    rows.truncate(8);
    if rows.is_empty() {
        return "<div class='box-events'><h3>Events</h3><p class='dim'>no events recorded</p></div>"
            .to_string();
    }
    let items: String = rows
        .iter()
        .map(|r| format!("<li>{}</li>", esc_html(r)))
        .collect();
    format!("<div class='box-events'><h3>Events</h3><ul>{items}</ul></div>")
}

/// One live group of Galaxy cards.
///
/// The group signal replaces `setGroup` (the buttons set it, the shard
/// re-runs on the server) and the tick signal replaces the resync loop: every
/// card body is fetched from the same wire the axum card routes use.
/// Topcoat body for the `sw` card - the first card migrated off the legacy
/// string renderer (`boxes::ui::render_sw`). Same markup, built as a view over
/// the wire; every other card keeps the legacy renderer until its own band.
fn sw_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let urls = arr(&d["urls"]);
    if urls.is_empty() {
        return Box::pin(view! { (RawHtml(empty_html("sw precache"))) });
    }
    let cache = s(&d["cache"]);
    let script = s(&d["script"]);
    let count = urls.len();
    let rows: Vec<String> = urls.iter().map(s).collect();
    Box::pin(view! {
        <div class="dim">"cache " <kbd>(cache)</kbd>" · script " <kbd>(script)</kbd>" · "(count)" urls"</div>
        <table>
            <tr><th>"url"</th></tr>
            for row in rows {
                <tr><td>(row)</td></tr>
            }
        </table>
    })
}

/// Topcoat body for the `update` card (`boxes::ui::render_update`): field/value
/// table straight from the wire.
fn update_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let version = s(&d["version"]);
    let crate_version = {
        let v = s(&d["crate_version"]);
        if v.is_empty() {
            "—".to_string()
        } else {
            v
        }
    };
    let lag = d["version_lag"].as_bool().unwrap_or(false);
    let lag_class = if lag { "warn" } else { "ok" };
    let head = {
        let h = s(&d["git_head"]);
        if h.is_empty() {
            "—".to_string()
        } else {
            h
        }
    };
    let repo = s(&d["github_repo"]);
    let latest = s(&d["github_latest"]);
    let ahead = d["github_ahead"].as_bool().unwrap_or(false);
    let ahead_class = if ahead { "warn" } else { "ok" };
    let hint = {
        let h = s(&d["update_hint"]);
        if h.is_empty() {
            "—".to_string()
        } else {
            h
        }
    };
    let can_apply = d["can_apply"].as_bool().unwrap_or(false);
    let can_apply_class = if can_apply { "ok" } else { "dim" };
    let avail = d["update_available"].as_bool().unwrap_or(false);
    let avail_class = if avail { "warn" } else { "ok" };
    let binary_mtime = d["binary_mtime"].as_u64().unwrap_or(0);
    let newest_src_mtime = d["newest_src_mtime"].as_u64().unwrap_or(0);
    let live_copy = d["live_copy"].as_bool().unwrap_or(false);
    let live_class = if live_copy { "ok" } else { "dim" };
    Box::pin(view! {
        <table>
            <tr><th>"field"</th><th>"value"</th></tr>
            <tr><td>"version"</td><td>(version)</td></tr>
            <tr><td>"crate_version"</td><td>(crate_version)</td></tr>
            <tr><td>"version_lag"</td><td><span class=(lag_class)>(lag)</span></td></tr>
            <tr><td>"git_head"</td><td>(head)</td></tr>
            <tr><td>"github"</td><td>
                if repo.is_empty() { "—" } else {
                    <kbd>(repo)</kbd>
                    if !latest.is_empty() { " v" (latest) }
                }
            </td></tr>
            <tr><td>"github_ahead"</td><td><span class=(ahead_class)>(ahead)</span></td></tr>
            <tr><td>"hint"</td><td>(hint)</td></tr>
            <tr><td>"can_apply"</td><td><span class=(can_apply_class)>(can_apply)</span></td></tr>
            <tr><td>"update_available"</td><td><span class=(avail_class)>(avail)</span></td></tr>
            <tr><td>"binary_mtime"</td><td>(binary_mtime)</td></tr>
            <tr><td>"newest_src_mtime"</td><td>(newest_src_mtime)</td></tr>
            <tr><td>"live_copy"</td><td><span class=(live_class)>(live_copy)</span></td></tr>
        </table>
    })
}

/// Topcoat body for the `health` card (`boxes::ui::render_health`): field/value
/// table from the wire; keep_live rows are one loop over the service list.
fn health_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let name = s(&d["name"]);
    let product = s(&d["product"]);
    let version = s(&d["version"]);
    let crate_version = {
        let v = s(&d["crate_version"]);
        if v.is_empty() {
            "—".to_string()
        } else {
            v
        }
    };
    let lag = d["version_lag"].as_bool().unwrap_or(false);
    let lag_class = if lag { "warn" } else { "ok" };
    let ahead = d["github_ahead"].as_bool().unwrap_or(false);
    let ahead_class = if ahead { "warn" } else { "ok" };
    let selected = s(&d["selected_product"]);
    let sel_version = s(&d["selected_version"]);
    let uptime = d["uptime_secs"].as_u64().unwrap_or(0);
    let ok = d["ok"].as_bool().unwrap_or(false);
    let avail = d["update_available"].as_bool().unwrap_or(false);
    let avail_class = if avail { "warn" } else { "ok" };
    let watchdog = d["watchdog_alive"].as_bool().unwrap_or(false);
    let watchdog_class = if watchdog { "ok" } else { "dim" };
    let client_errors = d["client_errors"].as_u64().unwrap_or(0);
    let errors_class = if client_errors > 0 { "warn" } else { "ok" };
    let keep: Vec<(String, bool)> = ["gsv", "telenetis", "llama_rs", "rusty", "omniroute"]
        .iter()
        .map(|k| {
            (
                format!("keep_live.{k}"),
                d["keep_live"][*k]["alive"].as_bool().unwrap_or(false),
            )
        })
        .collect();
    let disk_ok = d["disk_ok"].as_bool().unwrap_or(false);
    let disk_ok_class = if disk_ok { "ok" } else { "warn" };
    let disk_free = if d["disk_free_gb"].is_null() {
        "—".to_string()
    } else {
        d["disk_free_gb"].as_u64().unwrap_or(0).to_string()
    };
    let disk_target = d["disk_target_gb"].as_u64().unwrap_or(0);
    Box::pin(view! {
        <table>
            <tr><th>"field"</th><th>"value"</th></tr>
            <tr><td>"name"</td><td>(name)</td></tr>
            <tr><td>"product"</td><td>(product)</td></tr>
            <tr><td>"version"</td><td>(version)</td></tr>
            <tr><td>"crate_version"</td><td>(crate_version)</td></tr>
            <tr><td>"version_lag"</td><td><span class=(lag_class)>(lag)</span></td></tr>
            <tr><td>"github_ahead"</td><td><span class=(ahead_class)>(ahead)</span></td></tr>
            <tr><td>"selected"</td><td>
                if selected.is_empty() { "—" } else {
                    <kbd>(selected)</kbd> " v" (sel_version)
                }
            </td></tr>
            <tr><td>"uptime_secs"</td><td>(uptime)</td></tr>
            <tr><td>"ok"</td><td><span class="ok">(ok)</span></td></tr>
            <tr><td>"update_available"</td><td><span class=(avail_class)>(avail)</span></td></tr>
            <tr><td>"watchdog"</td><td><span class=(watchdog_class)>(watchdog)</span></td></tr>
            <tr><td>"client_errors"</td><td><span class=(errors_class)>(client_errors)</span></td></tr>
            for (label, alive) in keep {
                <tr><td>(label)</td><td><span class=(if alive { "ok" } else { "dim" })>(alive)</span></td></tr>
            }
            <tr><td>"disk_ok"</td><td><span class=(disk_ok_class)>(disk_ok)</span></td></tr>
            <tr><td>"disk_free_gb"</td><td>(disk_free)</td></tr>
            <tr><td>"disk_target_gb"</td><td>(disk_target)</td></tr>
        </table>
    })
}

/// One table-card cell: plain (escaped) text or a classed `<span>`.
enum Cell {
    Text(String),
    Span(&'static str, String),
}

fn cell_text(t: impl Into<String>) -> Cell {
    Cell::Text(t.into())
}

/// Bool flag as a classed span: `on` class when true, `off` when false.
fn cell_flag(v: bool, on: &'static str, off: &'static str) -> Cell {
    Cell::Span(if v { on } else { off }, v.to_string())
}

/// Topcoat body for the `watchdog` card (`boxes::ui::render_watchdog`):
/// heartbeat line + field/value table; every row goes through one [`Cell`].
fn watchdog_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let path = s(&d["path"]);
    if path.is_empty() && d.get("pid").is_none() && d.get("last_action").is_none() {
        return Box::pin(view! { (RawHtml(crate::boxes::ui::empty_html("watchdog"))) });
    }
    let heartbeat = if path.is_empty() {
        "—".to_string()
    } else {
        path
    };
    let alive = d["alive"].as_bool().unwrap_or(false);
    let pid = match d.get("pid").and_then(serde_json::Value::as_u64) {
        Some(v) => v.to_string(),
        None => "—".to_string(),
    };
    let bin_version = {
        let v = s(&d["bin_version"]);
        if v.is_empty() {
            "—".to_string()
        } else {
            v
        }
    };
    let crate_version = {
        let v = s(&d["crate_version"]);
        if v.is_empty() {
            "—".to_string()
        } else {
            v
        }
    };
    let lag = d["version_lag"].as_bool().unwrap_or(false);
    let age = if d["age_secs"].is_null() {
        "—".to_string()
    } else {
        d["age_secs"].as_u64().unwrap_or(0).to_string()
    };
    let action = s(&d["last_action"]);
    let action_cls =
        if action == "lockstep-fail" || action == "lockstep-err" || action == "lockstep-wait" {
            "warn"
        } else if action == "lockstep-apply" {
            "ok"
        } else {
            ""
        };
    let action_cell = if action.is_empty() {
        cell_text("—")
    } else if action_cls.is_empty() {
        cell_text(action)
    } else {
        Cell::Span(action_cls, action)
    };
    let consecutive = d["consecutive_failures"].as_u64().unwrap_or(0);
    let debug_newer = d["debug_newer"].as_bool().unwrap_or(false);
    let server_debug_newer = d["server_debug_newer"].as_bool().unwrap_or(false);
    let watchdog_debug_newer = d["watchdog_debug_newer"].as_bool().unwrap_or(false);
    let telenetis_alive = d["telenetis_alive"].as_bool().unwrap_or(false);
    let telenetis_debug_newer = d["telenetis_debug_newer"].as_bool().unwrap_or(false);
    let last_apply = d["last_apply_status"].as_u64().unwrap_or(0);
    let lockstep_note = {
        let n = s(&d["lockstep_note"]);
        if n.is_empty() {
            "—".to_string()
        } else {
            n
        }
    };
    let rows: Vec<(&str, Cell)> = vec![
        ("alive", cell_flag(alive, "ok", "dim")),
        ("pid", cell_text(pid)),
        ("bin_version", cell_text(bin_version)),
        ("crate_version", cell_text(crate_version)),
        ("version_lag", cell_flag(lag, "warn", "ok")),
        ("age_secs", cell_text(age)),
        ("last_action", action_cell),
        ("consecutive_failures", cell_text(consecutive.to_string())),
        ("debug_newer", cell_flag(debug_newer, "warn", "ok")),
        (
            "server_debug_newer",
            cell_flag(server_debug_newer, "warn", "ok"),
        ),
        (
            "watchdog_debug_newer",
            cell_flag(watchdog_debug_newer, "warn", "ok"),
        ),
        ("telenetis_alive", cell_flag(telenetis_alive, "ok", "dim")),
        (
            "telenetis_debug_newer",
            cell_flag(telenetis_debug_newer, "warn", "ok"),
        ),
        (
            "last_apply_status",
            cell_text(if last_apply == 0 {
                "—".to_string()
            } else {
                last_apply.to_string()
            }),
        ),
        ("lockstep_note", cell_text(lockstep_note)),
    ];
    Box::pin(view! {
        <div class="dim">"heartbeat " <kbd>(heartbeat)</kbd></div>
        <table>
            <tr><th>"field"</th><th>"value"</th></tr>
            for (label, cell) in rows {
                <tr><td>(label)</td><td>
                    match cell {
                        Cell::Text(t) => (t),
                        Cell::Span(class, t) => <span class=(class)>(t)</span>,
                    }
                </td></tr>
            }
        </table>
    })
}

/// Topcoat body for the `fingerprints` card (`boxes::ui::render_fingerprints`):
/// dim summary lines (conditional) plus the 7-column table.
fn fingerprints_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let fps = arr(&d["fingerprints"]);
    if fps.is_empty() {
        return Box::pin(view! { (RawHtml(empty_html("fingerprints"))) });
    }
    let count = fps.len();
    let server = s(&d["server_product"]);
    let server_ver = s(&d["server_version"]);
    let selected = s(&d["selected"]);
    let sel_ver = {
        let v = s(&d["selected_version"]);
        if v.is_empty() {
            "—".to_string()
        } else {
            v
        }
    };
    let cross = d["cross_product"].as_bool().unwrap_or(false);
    let selected_class = if cross { "err" } else { "dim" };
    let rows: Vec<Vec<String>> = fps
        .iter()
        .map(|f| {
            let product = s(&f["product"]);
            vec![
                if product.is_empty() {
                    "gsv".to_string()
                } else {
                    product
                },
                s(&f["ts"]),
                s(&f["ide"]),
                s(&f["model"]),
                s(&f["agent"]),
                s(&f["version"]),
                s(&f["summary"]),
            ]
        })
        .collect();
    Box::pin(view! {
        <div class="dim">(count)" fingerprints · " <kbd>"docs/gsv/fingerprints.jsonl"</kbd></div>
        if !server.is_empty() {
            <div class="dim">"server " <kbd>(server)</kbd>" v" (server_ver)</div>
        }
        if !selected.is_empty() {
            <div class=(selected_class)>"selected " <kbd>(selected)</kbd>" v" (sel_ver) if cross { " · not GSV crate version" }</div>
        }
        <table>
            <tr><th>"product"</th><th>"ts"</th><th>"ide"</th><th>"model"</th><th>"agent"</th><th>"ver"</th><th>"summary"</th></tr>
            for row in rows {
                <tr>
                    for cell in row {
                        <td>(cell)</td>
                    }
                </tr>
            }
        </table>
    })
}

/// Topcoat body for the `ranks` card (`boxes::ui::render_ranks`): static
/// legend, conditional host/role line, the review button, roster and ladder
/// tables (roster has an honest empty state).
fn ranks_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let role = s(&d["chat_role"]);
    let host_title = s(&d["host_title"]);
    let roster = arr(&d["roster"]);
    let roster_rows: Vec<Vec<String>> = roster
        .iter()
        .map(|r| {
            vec![
                s(&r["display_title"]),
                format!("L{}", r["level"].as_u64().unwrap_or(0)),
                s(&r["actor"]),
                s(&r["ide"]),
                if r["telegram_set"].as_bool().unwrap_or(false) {
                    format!("…{}", s(&r["telegram_tail"]))
                } else {
                    "—".to_string()
                },
                format!(
                    "{}/{}",
                    r["done_ok"].as_u64().unwrap_or(0),
                    r["done_bad"].as_u64().unwrap_or(0)
                ),
            ]
        })
        .collect();
    let ladder = arr(&d["ladder"]);
    let ladder_rows: Vec<Vec<String>> = ladder
        .iter()
        .map(|r| {
            vec![
                r["level"].as_u64().unwrap_or(0).to_string(),
                s(&r["title"]),
                s(&r["it"]),
                s(&r["army"]),
            ]
        })
        .collect();
    Box::pin(view! {
        <div class="dim">"Jun-nub is L0. Channel bot admin displays marshal-orchestrator."</div>
        if !host_title.is_empty() {
            <div>"channel host " <kbd>(host_title)</kbd>" · role " <kbd>(role)</kbd></div>
        } else if !role.is_empty() {
            <div class="dim">"role " <kbd>(role)</kbd></div>
        }
        <div class="set-actions"><button type="button" data-action="ranks-review">"review failed tests"</button></div>
        if roster_rows.is_empty() {
            (RawHtml(empty_html("roster")))
        } else {
            <table>
                <tr><th>"title"</th><th>"lv"</th><th>"actor"</th><th>"ide"</th><th>"tg"</th><th>"ok/bad"</th></tr>
                for row in roster_rows {
                    <tr>
                        for cell in row {
                            <td>(cell)</td>
                        }
                    </tr>
                }
            </table>
        }
        if !ladder_rows.is_empty() {
            <table>
                <tr><th>"L"</th><th>"mix"</th><th>"IT"</th><th>"army"</th></tr>
                for row in ladder_rows {
                    <tr>
                        for cell in row {
                            <td>(cell)</td>
                        }
                    </tr>
                }
            </table>
        }
    })
}

/// Topcoat body for the `sli` card (`boxes::ui::render_sli`): used/unused
/// counters plus the catalog table (mark, command, kind, description).
fn sli_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let c = &d["catalog"];
    let used = c["used_count"].as_u64().unwrap_or(0);
    let unused = c["unused_count"].as_u64().unwrap_or(0);
    let entries: Vec<(bool, String, String, String)> = arr(&c["entries"])
        .iter()
        .map(|e| {
            (
                e["used"].as_bool().unwrap_or(false),
                s(&e["name"]),
                s(&e["kind"]),
                s(&e["description"]),
            )
        })
        .collect();
    if entries.is_empty() {
        return Box::pin(view! {
            <div class="dim">"used " (used)" · unused (new SLI candidates) " (unused)</div>
            (RawHtml(empty_html("sli entries")))
        });
    }
    Box::pin(view! {
        <div class="dim">"used " (used)" · unused (new SLI candidates) " (unused)</div>
        <table>
            <tr><th>""</th><th>"cmd"</th><th>"kind"</th><th>"desc"</th></tr>
            for (is_used, name, kind, desc) in entries {
                <tr>
                    <td><span class=(if is_used { "ok" } else { "dim" })>(if is_used { "●" } else { "○" })</span></td>
                    <td><kbd>(name)</kbd></td>
                    <td>(kind)</td>
                    <td><span class="dim">(desc)</span></td>
                </tr>
            }
        </table>
    })
}

/// Topcoat body for the `toolchain` card (`boxes::ui::render_toolchain`).
fn toolchain_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let rows: Vec<(String, String, String)> = arr(&d["entries"])
        .iter()
        .map(|e| (s(&e["tool"]), s(&e["version"]), s(&e["source"])))
        .collect();
    if rows.is_empty() {
        return Box::pin(view! { (RawHtml(empty_html("toolchain entries"))) });
    }
    Box::pin(view! {
        <table>
            <tr><th>"tool"</th><th>"version"</th><th>"source"</th></tr>
            for (tool, version, source) in rows {
                <tr>
                    <td><kbd>(tool)</kbd></td>
                    <td>(version)</td>
                    <td><span class="dim">(source)</span></td>
                </tr>
            }
        </table>
    })
}

/// Topcoat body for the `hooks-tests` card (`boxes::ui::render_hooks_tests`):
/// status line, optional diagnostics span and the test-bin list.
fn hooks_tests_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let status = s(&d["status"]);
    let bins = arr(&d["test_bins"]);
    let bin_count = bins.len();
    let joined = bins.iter().take(30).map(s).collect::<Vec<_>>().join(" · ");
    let diag = &d["diagnostics"];
    let has_diag = !diag.is_null();
    let warnings = diag["warnings"].as_u64().unwrap_or(0);
    let errors = diag["errors"].as_u64().unwrap_or(0);
    let diag_class = if errors > 0 { "err" } else { "ok" };
    Box::pin(view! {
        <div class="dim">"status: " <kbd>(status)</kbd>" · test bins: " (bin_count)</div>
        if has_diag {
            <div>"diagnostics: " <span class=(diag_class)>"warnings " (warnings)" · errors " (errors)</span></div>
        }
        <div style="margin-top:6px" class="dim">(joined)</div>
    })
}

/// Topcoat body for the `hooks-bench` card (`boxes::ui::render_hooks_bench`).
fn hooks_bench_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let status = s(&d["status"]);
    let dirs = arr(&d["criterion_dirs"]);
    let dir_count = dirs.len();
    let joined = dirs.iter().map(s).collect::<Vec<_>>().join(" · ");
    let sp = &d["speed_index"];
    let has_sp = !sp.is_null();
    let test_ci_ok = sp["test_ci_ok"].as_bool().unwrap_or(false);
    let wall_class = if test_ci_ok { "ok" } else { "err" };
    let wall = sp["test_ci_wall_secs"].as_f64().unwrap_or(0.0);
    Box::pin(view! {
        <div class="dim">"status: " <kbd>(status)</kbd>" · criterion dirs: " (dir_count)</div>
        if has_sp {
            <div>"test-ci wall: " <span class=(wall_class)>(wall)"s"</span></div>
        }
        <div style="margin-top:6px" class="dim">(joined)</div>
    })
}

/// Topcoat body for the `preview` card (`boxes::ui::render_preview`).
fn preview_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let path = s(&d["path"]);
    if path.is_empty() {
        return Box::pin(view! { (RawHtml(empty_html("preview"))) });
    }
    let ext = s(&d["extension"]);
    Box::pin(view! {
        <div class="dim">"preview " <kbd>(path)</kbd> if !ext.is_empty() { " · " (ext) }</div>
    })
}

/// Topcoat body for the `terminal` card (`boxes::ui::render_terminal`).
fn terminal_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let n = arr(&d["whitelist"]).len();
    if n == 0 {
        return Box::pin(view! { (RawHtml(empty_html("terminal"))) });
    }
    Box::pin(view! {
        <div class="dim">"whitelist " (n)" commands · POST /api/terminal"</div>
    })
}

/// Topcoat body for the `sprint-focus` card (`boxes::ui::render_sprint_focus`).
fn sprint_focus_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let active = s(&d["active_sprint"]);
    if active.is_empty() {
        return Box::pin(view! { (RawHtml(empty_html("sprint focus"))) });
    }
    Box::pin(view! {
        <div>"focus " <kbd>(active)</kbd>" · " <span class="dim">"GET /api/vision/sprint-focus.svg"</span></div>
    })
}

/// Topcoat body for the `vision` card (`boxes::ui::render_vision`): revision
/// header lines plus the feed table (id, status, title).
fn vision_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let degraded = d["degraded"].as_bool().unwrap_or(false);
    let revision = d["revision"].as_u64().unwrap_or(0).to_string();
    let nodes = d["nodes_count"].as_u64().unwrap_or(0).to_string();
    let edges = d["edges_count"].as_u64().unwrap_or(0).to_string();
    let feed: Vec<(String, String, String)> = arr(&d["feed_items"])
        .iter()
        .map(|i| (s(&i["id"]), s(&i["status"]), s(&i["title"])))
        .collect();
    Box::pin(view! {
        if degraded {
            <span class="err">"degraded — snapshot fallback"</span>" "
        }
        <div>"Vision rev " <kbd>(revision)</kbd>" · git " <span class="dim">(s(&d["git_head"]))</span>" · updated " <span class="dim">(s(&d["updated_at"]))</span></div>
        <div class="dim">"nodes " (nodes)" · edges " (edges)" · next " <kbd>(s(&d["next_sprint"]))</kbd>" · last closed " <kbd>(s(&d["last_sprint_closed"]))</kbd></div>
        if feed.is_empty() {
            (RawHtml(empty_html("vision feed")))
        } else {
            <table>
                <tr><th>"id"</th><th>"status"</th><th>"title"</th></tr>
                for (id, st, title) in feed {
                    <tr>
                        <td><kbd>(id)</kbd></td>
                        <td><span class=(if st == "closed" { "ok" } else { "warn" })>(st)</span></td>
                        <td>(title)</td>
                    </tr>
                }
            </table>
        }
    })
}

/// Topcoat body for the `vision-map` card (`boxes::ui::render_vision_map`):
/// revision line + legend link, static poster, layer filter chips, edge-kind
/// counts and the node search form. The chips keep the `data-map-layer` /
/// `data-action="node-search"` hooks the retained chrome JS owns.
fn vision_map_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let revision = d["revision"].as_u64().unwrap_or(0).to_string();
    let nodes = d["nodes_count"].as_u64().unwrap_or(0).to_string();
    let edges = d["edges_count"].as_u64().unwrap_or(0).to_string();
    let layers: Vec<(String, String, String, String)> = arr(&d["layers"])
        .iter()
        .map(|l| {
            let id = s(&l["id"]);
            let name = s(&l["name"]);
            let tip =
                format!("Show only layer {id} ({name}) on the galaxy map. Click again to clear.");
            let label = format!("{id} · {name}");
            let counts = format!(
                "nodes {} · edges {}",
                l["node_count"].as_u64().unwrap_or(0),
                l["edges_from"].as_u64().unwrap_or(0)
            );
            (id, tip, label, counts)
        })
        .collect();
    let kinds: Vec<(String, String)> = arr(&d["edge_kinds"])
        .iter()
        .map(|e| (s(&e["kind"]), e["count"].as_u64().unwrap_or(0).to_string()))
        .collect();
    let legend_tip = "Open the static L0–L5 legend SVG in a new tab.".to_string();
    let poster_tip =
        "Static legend of layers. Live nodes are the chips under this picture.".to_string();
    let search_tip =
        "Type a node id, label, or path. Layer filter from the chips still applies.".to_string();
    let button_tip = "Search vision nodes. Click a result to open Doc Preview.".to_string();
    Box::pin(view! {
        <div class="dim">
            "rev " <kbd>(revision)</kbd>" · nodes " (nodes)" · edges " (edges)" · "
            <a href="assets/vision.svg" target="_blank" style="font-size:12px" title=(legend_tip.clone()) data-tip=(legend_tip)>"open legend ↗"</a>
        </div>
        <p class="dim" style="margin:6px 0 0">"Static layer poster (legend). Live graph = colored chips below — click a layer to filter, then search."</p>
        <img src="assets/vision.svg" alt="static galaxy poster — six layers from concept (L0) to workspace (L5); not the live node graph" style="width:100%;margin:8px 0;border:1px solid var(--line);border-radius:8px;background:var(--panel2)" title=(poster_tip.clone()) data-tip=(poster_tip)>
        <div class="vmap">
            for (id, tip, label, counts) in layers {
                <div class="vmap-col" data-map-layer=(id) style="cursor:pointer" title=(tip.clone()) data-tip=(tip)>
                    <div class="vmap-l">(label)</div>
                    <div class="dim" style="font-size:11px">(counts)</div>
                </div>
            }
        </div>
        <div class="dim" style="margin-top:6px">
            "edge kinds: "
            if kinds.is_empty() {
                <span class="dim">"—"</span>
            } else {
                for (kind, count) in kinds {
                    <kbd>(kind)</kbd>"×"(count)" "
                }
            }
        </div>
        <div style="margin-top:8px">
            <input id="nodeSearchQ" type="text" placeholder="search nodes (id / label / path)" title=(search_tip.clone()) data-tip=(search_tip)>
            <button type="button" data-action="node-search" style="margin-top:6px" title=(button_tip.clone()) data-tip=(button_tip)>"Search"</button>
        </div>
        <div id="b-node-search" style="margin-top:8px"></div>
    })
}

/// Topcoat body for the `vision-sync` card (`boxes::ui::render_vision_sync`):
/// revision line with the drift pill plus node/edge/feed counters.
fn vision_sync_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let drift_n = arr(&d["drift"]).len();
    let revision = d["revision"].as_u64().unwrap_or(0).to_string();
    let nodes = d["nodes_count"].as_u64().unwrap_or(0).to_string();
    let edges = d["edges_count"].as_u64().unwrap_or(0).to_string();
    let feed = d["feed_items"].as_u64().unwrap_or(0);
    Box::pin(view! {
        <div>
            "rev " <kbd>(revision)</kbd>" · git " <span class="dim">(s(&d["git_head"]))</span>" · "
            if drift_n == 0 {
                <span class="ok">"drift ok"</span>
            } else {
                <span class="err">"drift " (drift_n)</span>
            }
        </div>
        <div class="dim">"nodes " (nodes)" · edges " (edges)" · feed " (feed)</div>
        <div class="dim" style="font-size:11px">(s(&d["synced_at"]))</div>
    })
}

/// Topcoat body for the `doc-preview` card (`boxes::ui::render_doc_preview`):
/// selected node header, sections, and the out/in link tables.
fn doc_preview_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let n = &d["node"];
    let node_id = s(&n["id"]);
    if node_id.is_empty() {
        return Box::pin(view! { (RawHtml(empty_html("doc preview"))) });
    }
    let layer = s(&n["layer"]);
    let label = s(&n["label"]);
    let path = s(&n["path"]);
    let sections: Vec<String> = arr(&n["sections"]).iter().map(s).collect();
    let link_rows = |key: &str| -> Vec<(String, String, String)> {
        arr(&d[key])
            .iter()
            .map(|l| (s(&l["kind"]), s(&l["node"]["id"]), s(&l["node"]["label"])))
            .collect()
    };
    let out_rows = link_rows("links_out");
    let in_rows = link_rows("links_in");
    let out_n = out_rows.len();
    let in_n = in_rows.len();
    Box::pin(view! {
        <div><kbd>(node_id)</kbd>" · " <span class="dim">(layer)</span></div>
        <div class="dim">(label)</div>
        <div class="dim">(path)</div>
        if !sections.is_empty() {
            <div style="margin-top:4px">
                "sections: "
                for sec in sections {
                    <kbd>(sec)</kbd>" "
                }
            </div>
        }
        <div style="margin-top:6px" class="dim">"links out " (out_n)" · links in " (in_n)</div>
        <details style="margin-top:6px">
            <summary>"out"</summary>
            <table>
                <tr><th>"kind"</th><th>"target"</th></tr>
                if out_rows.is_empty() {
                    <tr><td><span class="dim">"—"</span></td><td><span class="dim">"—"</span></td></tr>
                } else {
                    for (kind, id, label) in out_rows {
                        <tr><td><kbd>(kind)</kbd></td><td><kbd>(id)</kbd>" " <span class="dim">(label)</span></td></tr>
                    }
                }
            </table>
        </details>
        <details style="margin-top:6px">
            <summary>"in"</summary>
            <table>
                <tr><th>"kind"</th><th>"target"</th></tr>
                if in_rows.is_empty() {
                    <tr><td><span class="dim">"—"</span></td><td><span class="dim">"—"</span></td></tr>
                } else {
                    for (kind, id, label) in in_rows {
                        <tr><td><kbd>(kind)</kbd></td><td><kbd>(id)</kbd>" " <span class="dim">(label)</span></td></tr>
                    }
                }
            </table>
        </details>
    })
}

/// Topcoat body for the `tracker` card (`boxes::ui::render_tracker`): sprint
/// counters line plus the records table (kind, label, status, at).
fn tracker_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let sp = &d["sprints"];
    let open = arr(&sp["open"]).len();
    let closed = arr(&sp["closed"]).len();
    let total = sp["total"].as_u64().unwrap_or(0);
    let next_raw = s(&sp["next"]);
    let next = if next_raw.is_empty() {
        "—".to_string()
    } else {
        next_raw
    };
    let rows: Vec<(String, String, String, String)> = arr(&d["records"])
        .iter()
        .map(|r| (s(&r["kind"]), s(&r["label"]), s(&r["status"]), s(&r["at"])))
        .collect();
    Box::pin(view! {
        <div class="dim">"open " (open)" · closed " (closed)" · total " (total)" · next " <kbd>(next)</kbd></div>
        if rows.is_empty() {
            (RawHtml(empty_html("tracker records")))
        } else {
            <table>
                <tr><th>"kind"</th><th>"label"</th><th>"status"</th><th>"at"</th></tr>
                for (kind, label, status, at) in rows {
                    <tr>
                        <td>(kind)</td>
                        <td>(label)</td>
                        <td>(status)</td>
                        <td><span class="dim">(at)</span></td>
                    </tr>
                }
            </table>
        }
    })
}

/// Topcoat body for the `products` card (`boxes::ui::render_products`):
/// selected product line, the product table with select/open actions, and the
/// scan summary line.
fn products_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let products = arr(&d["products"]);
    if products.is_empty() {
        return Box::pin(view! { (RawHtml(empty_html("products"))) });
    }
    let count = products.len();
    let selected = s(&d["selected"]);
    let selected_bit = if selected.is_empty() {
        "—".to_string()
    } else {
        selected
    };
    let rows: Vec<(String, String, String, String, bool)> = products
        .iter()
        .map(|p| {
            let id = s(&p["id"]);
            let role = s(&p["role"]);
            let kind = s(&p["kind"]);
            let role_bit = if role.is_empty() {
                kind
            } else {
                format!("{role} · {kind}")
            };
            (
                id,
                s(&p["name"]),
                role_bit,
                s(&p["target_dir"]),
                p["registered"].as_bool().unwrap_or(false),
            )
        })
        .collect();
    let select_tip = "Make this the active VDT product for this server.".to_string();
    let open_tip = "Open this product folder in Explorer or Cursor.".to_string();
    let scan_exists = d["scan"].is_object();
    let scan_role = s(&d["scan"]["role"]);
    let scan_git = s(&d["scan"]["git_head"]);
    let scan_cargo = s(&d["scan"]["cargo_name"]);
    let scan_target = s(&d["scan"]["target_dir"]);
    let scan_live = s(&d["scan"]["live_dir"]);
    let scan_handoff = d["scan"]["handoff_exists"].as_bool().unwrap_or(false);
    Box::pin(view! {
        <div class="dim">"selected " <kbd>(selected_bit)</kbd>" · " (count)" products"</div>
        <table>
            <tr><th>"id"</th><th>"name"</th><th>"role"</th><th>"target"</th><th>"reg"</th><th>""</th><th>""</th></tr>
            for (id, name, role_bit, target, registered) in rows {
                <tr>
                    <td><kbd>(id.clone())</kbd></td>
                    <td>(name)</td>
                    <td>(role_bit)</td>
                    <td>(target)</td>
                    <td>
                        if registered {
                            <span class="ok">"yes"</span>
                        } else {
                            <span class="dim">"no"</span>
                        }
                    </td>
                    <td><button type="button" data-action="product-select" data-product-id=(id.clone()) title=(select_tip.clone()) data-tip=(select_tip.clone())>"select"</button></td>
                    <td><button type="button" data-action="product-open" data-product-id=(id) title=(open_tip.clone()) data-tip=(open_tip.clone())>"open"</button></td>
                </tr>
            }
        </table>
        if scan_exists {
            <div class="dim">"scan " <kbd>(scan_role)</kbd>" · git " <kbd>(scan_git)</kbd>" · cargo " <kbd>(scan_cargo)</kbd>" · target " <kbd>(scan_target)</kbd>
                if !scan_live.is_empty() {
                    " · live " <kbd>(scan_live)</kbd>
                }
                " · handoff " (if scan_handoff { "yes" } else { "no" })
            </div>
        }
    })
}

/// Topcoat body for the `sysmon` card (`boxes::ui::render_sysmon`): hub CPU/RAM
/// line, disk and mesh lines when present, and the top-RSS table.
fn sysmon_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let hub = &d["hub"];
    if hub.is_null() {
        return Box::pin(view! { (RawHtml(empty_html("sysmon"))) });
    }
    let version = {
        let v = s(&hub["version"]);
        if v.is_empty() {
            "unknown".to_string()
        } else {
            v
        }
    };
    let cpu = format!("{:.1}", hub["cpu_pct"].as_f64().unwrap_or(0.0));
    let ncpus = hub["ncpus"].as_u64().unwrap_or(0);
    let physical = hub["physical_cores"].as_u64().unwrap_or(0);
    let ram_used = hub["ram_used_mb"].as_u64().unwrap_or(0);
    let ram_total = hub["ram_total_mb"].as_u64().unwrap_or(0);
    let ram_load = hub["ram_load_pct"].as_u64().unwrap_or(0);
    let uptime = hub["uptime_secs"].as_u64().unwrap_or(0);
    let disk = match (hub["disk_free_gb"].as_f64(), hub["disk_total_gb"].as_f64()) {
        (Some(free), Some(total)) => Some((
            format!("{free:.1}"),
            format!("{total:.1}"),
            hub["disk_used_pct"]
                .as_f64()
                .map(|v| format!("{v:.1}% used"))
                .unwrap_or_else(|| "used —".into()),
            hub["disk_read_mbps"]
                .as_f64()
                .map(|v| format!("read {v:.1} MB/s"))
                .unwrap_or_else(|| "read —".into()),
        )),
        _ => None,
    };
    let has_disk = disk.is_some();
    let (disk_free, disk_total, disk_used, disk_read) = disk.unwrap_or_default();
    let mesh = if d["mesh"].is_null() {
        None
    } else {
        Some((
            d["mesh"]["alive"].as_u64().unwrap_or(0),
            d["mesh"]["total"].as_u64().unwrap_or(0),
            d["mesh"]["ready_alive"].as_u64().unwrap_or(0),
            d["mesh"]["tasks_done"].as_u64().unwrap_or(0),
            d["mesh"]["tasks_failed"].as_u64().unwrap_or(0),
        ))
    };
    let has_mesh = mesh.is_some();
    let (mesh_alive, mesh_total, mesh_ready, mesh_done, mesh_failed) = mesh.unwrap_or_default();
    let top: Vec<(String, String, String)> = arr(&hub["top_rss"])
        .iter()
        .map(|p| {
            (
                p["pid"].as_u64().unwrap_or(0).to_string(),
                s(&p["name"]),
                format!("{} MB", p["rss_mb"].as_u64().unwrap_or(0)),
            )
        })
        .collect();
    Box::pin(view! {
        <div class="dim">"sysmon · cpu " (cpu)"% (" (ncpus)" cpus · " (physical)" physical) · ram " (ram_used)"/"(ram_total)" MB (load " (ram_load)"%) · uptime " (uptime)" s · version " (version)</div>
        if has_disk {
            <div class="dim">"disk " (disk_free)"/"(disk_total)" GB free · " (disk_used)" · " (disk_read)" · full panel " <a href="/sys">"/sys"</a></div>
        }
        if has_mesh {
            <div class="dim">"mesh peers alive " (mesh_alive)"/"(mesh_total)" · ready " (mesh_ready)" · tasks done " (mesh_done)" · failed " (mesh_failed)</div>
        }
        if top.is_empty() {
            <div class="dim">"top processes — none reported"</div>
        } else {
            <div class="dim">"top processes by RSS"</div>
            <table>
                <tr><th>"pid"</th><th>"name"</th><th>"rss"</th></tr>
                for (pid, name, rss) in top {
                    <tr><td>(pid)</td><td>(name)</td><td>(rss)</td></tr>
                }
            </table>
        }
    })
}

/// Topcoat body for the `mcp` card (`boxes::ui::render_mcp`): catalog banner,
/// protocol feature line, stdio/version/sandbox lines, and the tool/resource/
/// prompt tables.
fn mcp_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let tools_raw = arr(&d["tools"]);
    if tools_raw.is_empty() && s(&d["name"]).is_empty() {
        return Box::pin(view! { (RawHtml(empty_html("mcp"))) });
    }
    let count = d["tool_count"]
        .as_u64()
        .unwrap_or(0)
        .max(tools_raw.len() as u64);
    let resources_raw = arr(&d["resources"]);
    let prompts_raw = arr(&d["prompts"]);
    let resource_count = d["resource_count"]
        .as_u64()
        .unwrap_or(0)
        .max(resources_raw.len() as u64);
    let prompt_count = d["prompt_count"]
        .as_u64()
        .unwrap_or(0)
        .max(prompts_raw.len() as u64);
    let names = |items: &[serde_json::Value]| -> Vec<String> {
        items
            .iter()
            .map(|t| t.as_str().map(str::to_string).unwrap_or_else(|| s(t)))
            .collect()
    };
    let tools = names(&tools_raw);
    let resources = names(&resources_raw);
    let prompts = names(&prompts_raw);
    let catalog_stale = d["catalog_stale"].as_bool().unwrap_or(false);
    let catalog_hint = {
        let hint = s(&d["catalog_hint"]);
        if hint.is_empty() {
            "restart Cursor — agent refresh does not re-list tools".to_string()
        } else {
            hint
        }
    };
    let name = s(&d["name"]);
    let protocol = s(&d["protocol"]);
    let logging = d["logging"].as_bool().unwrap_or(false);
    let log_level_raw = s(&d["log_level"]);
    let logging_shown = logging || !log_level_raw.is_empty();
    let log_level = if log_level_raw.is_empty() {
        "on".to_string()
    } else {
        log_level_raw
    };
    let completions = d["completions"].as_bool().unwrap_or(false);
    let subscribe = d["subscribe"].as_bool().unwrap_or(false);
    let subscription_count = d["subscription_count"].as_u64().unwrap_or(0);
    let sse = d["sse"].as_bool().unwrap_or(false) || d["streamable"].as_bool().unwrap_or(false);
    let list_changed = d["tools_list_changed"].as_bool().unwrap_or(false);
    let catalog_notify = d["catalog_notify"].as_bool().unwrap_or(false);
    let listed = d["listed_tool_count"].as_u64().unwrap_or(0);
    let sessions = d["sessions"].as_bool().unwrap_or(false);
    let session_count = d["session_count"].as_u64().unwrap_or(0);
    let keep_hint = s(&d["keep_live_summary"]["hint"]);
    let stdio = s(&d["stdio"]);
    let stdio_live = s(&d["stdio_live"]);
    let http = s(&d["http"]);
    let http_url = s(&d["http_url"]);
    let version = s(&d["version"]);
    let crate_version = s(&d["crate_version"]);
    let version_lag = d["version_lag"].as_bool().unwrap_or(false);
    let sandbox = s(&d["sandbox"]);
    let stdio_bit = if stdio.is_empty() {
        "—".to_string()
    } else {
        stdio
    };
    let live_bit = if stdio_live.is_empty() {
        "—".to_string()
    } else {
        stdio_live
    };
    let http_bit = if http.is_empty() {
        "—".to_string()
    } else {
        http
    };
    let version_bit = if version.is_empty() {
        "—".to_string()
    } else {
        version
    };
    let url_bit = if http_url.is_empty() {
        "—".to_string()
    } else {
        http_url
    };
    let stdio_line = stdio_bit != "—" || live_bit != "—" || http_bit != "—";
    let version_line = version_bit != "—" || url_bit != "—";
    Box::pin(view! {
        if catalog_stale {
            <div class="set-banner" role="status">(catalog_hint)</div>
        }
        <div class="dim">
            (name)" · "(protocol)" · tools " (count)" · resources " (resource_count)" · prompts " (prompt_count)
            if logging_shown {
                " · logging " <kbd>(log_level)</kbd>
            }
            if completions {
                " · completions"
            }
            if subscribe {
                " · subscribe " <kbd>(subscription_count)</kbd>
            }
            if sse {
                " · sse"
            }
            if list_changed {
                " · listChanged"
            }
            if catalog_notify {
                " · catalogNotify · listed " <kbd>(listed)</kbd>"/"<kbd>(count)</kbd>
            }
            if catalog_stale {
                " · " <span class="warn">"restart Cursor"</span>
            }
            if sessions {
                " · sessions " <kbd>(session_count)</kbd>
            }
            if !keep_hint.is_empty() {
                " · keep-live " <kbd>(keep_hint)</kbd>
            }
        </div>
        if stdio_line {
            <div>"stdio " <kbd>(stdio_bit)</kbd>" · live " <kbd>(live_bit)</kbd>" · http " <kbd>(http_bit)</kbd></div>
        }
        if version_line {
            <div>
                "ver " <kbd>(version_bit)</kbd>
                if !crate_version.is_empty() {
                    " · crate " <kbd>(crate_version)</kbd>
                    if version_lag {
                        " " <span class="warn">"lag"</span>
                    }
                }
                " · url " <kbd>(url_bit)</kbd>
            </div>
        }
        if !sandbox.is_empty() {
            <div>"sandbox " <kbd>(sandbox)</kbd></div>
        }
        if tools.is_empty() {
            (RawHtml(empty_html("mcp tools")))
        } else {
            <table>
                <tr><th>"tool"</th></tr>
                for name in tools {
                    <tr><td><kbd>(name)</kbd></td></tr>
                }
            </table>
        }
        if !resources.is_empty() {
            <table>
                <tr><th>"resource"</th></tr>
                for name in resources {
                    <tr><td><kbd>(name)</kbd></td></tr>
                }
            </table>
        }
        if !prompts.is_empty() {
            <table>
                <tr><th>"prompt"</th></tr>
                for name in prompts {
                    <tr><td><kbd>(name)</kbd></td></tr>
                }
            </table>
        }
    })
}

/// Topcoat body for the `sprint-queue` card (`boxes::ui::render_sprint_queue`):
/// revision/next/closed line, active line, and the planned table in a details.
fn sprint_queue_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let rev = s(&d["revision"]);
    let next = s(&d["next_sprint"]);
    let last = s(&d["last_sprint_closed"]);
    let active = s(&d["active_sprint"]);
    let open_count = d["open_count"].as_u64().unwrap_or(0);
    let planned: Vec<(String, String, String, String, String)> = arr(&d["planned"])
        .iter()
        .map(|p| {
            let id = s(&p["id"]);
            let pclass = if id == active {
                "open"
            } else if id == next {
                "next"
            } else {
                "closed"
            };
            (
                pclass.to_string(),
                id,
                s(&p["status"]),
                s(&p["category"]),
                s(&p["title"]),
            )
        })
        .collect();
    let planned_n = planned.len();
    Box::pin(view! {
        <div class="dim">"rev " <kbd>(rev)</kbd>" · next " <span class="sprint-pill">(next)</span>" · last closed " <kbd>(last)</kbd></div>
        <div>"active " <span class="sprint-pill">(active)</span>" · open " <span class="ok">(open_count)</span></div>
        <details style="margin-top:6px">
            <summary>"planned (" (planned_n)")"</summary>
            <table>
                <tr><th>"id"</th><th>"status"</th><th>"category"</th><th>"title"</th></tr>
                for (pclass, id, status, category, title) in planned {
                    <tr>
                        <td><span class=(format!("squeue {pclass}"))>(id)</span></td>
                        <td><span class="squeue-st">(status)</span></td>
                        <td>(category)</td>
                        <td>(title)</td>
                    </tr>
                }
            </table>
        </details>
    })
}

/// Topcoat body for the `sprint-progress` card
/// (`boxes::ui::render_sprint_progress`): revision line, status counters, the
/// progress bar, and the per-layer table.
fn sprint_progress_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let rev = s(&d["revision"]);
    let open = d["open_count"].as_u64().unwrap_or(0);
    let closed = d["closed_count"].as_u64().unwrap_or(0);
    let planned = d["planned_count"].as_u64().unwrap_or(0);
    let total = d["total"].as_u64().unwrap_or(0);
    let w = d["progress_pct"].as_f64().unwrap_or(0.0).clamp(0.0, 100.0);
    let bar_width = format!("width:{w}%;height:100%;background:var(--accent)");
    let bar_pct = format!("{w}% closed");
    let layers: Vec<(String, String, u64, u64)> = arr(&d["layers"])
        .iter()
        .map(|l| {
            (
                s(&l["id"]),
                s(&l["z"]),
                l["node_count"].as_u64().unwrap_or(0),
                l["linked_count"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    Box::pin(view! {
        <div class="dim">"rev " <kbd>(rev)</kbd></div>
        <div>"open " <span class="warn">(open)</span>" · closed " <span class="ok">(closed)</span>" · planned " <span class="dim">(planned)</span>" · total " <span class="dim">(total)</span></div>
        <div style="background:var(--line);border-radius:6px;height:10px;margin:6px 0;overflow:hidden"><div style=(bar_width)></div></div>
        <div class="dim">(bar_pct)</div>
        <table>
            <tr><th>"layer"</th><th>"z"</th><th>"nodes"</th><th>"linked"</th></tr>
            for (id, z, nodes, linked) in layers {
                <tr>
                    <td><kbd>(id)</kbd></td>
                    <td>(z)</td>
                    <td><span class="dim">(nodes)</span></td>
                    <td><span class="ok">(linked)</span></td>
                </tr>
            }
        </table>
    })
}

/// Topcoat body for the `sprint-map` card (`boxes::ui::render_sprint_map`):
/// revision line, module table, edge-kind chips, and the links table.
fn sprint_map_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let rev = s(&d["revision"]);
    let nodes = d["nodes_count"].as_u64().unwrap_or(0);
    let next = s(&d["next_sprint"]);
    let last = s(&d["last_sprint_closed"]);
    let modules: Vec<(String, String, u64)> = arr(&d["modules"])
        .iter()
        .map(|m| {
            (
                s(&m["id"]),
                s(&m["layer"]),
                m["targets"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    let kinds: Vec<(String, u64)> = arr(&d["kinds"])
        .iter()
        .map(|k| (s(&k["kind"]), k["count"].as_u64().unwrap_or(0)))
        .collect();
    let links: Vec<(String, String, String)> = arr(&d["links"])
        .iter()
        .map(|l| (s(&l["kind"]), s(&l["from"]["id"]), s(&l["to"]["id"])))
        .collect();
    let links_n = links.len();
    Box::pin(view! {
        <div class="dim">"rev " <kbd>(rev)</kbd>" · nodes " (nodes)" · next " <kbd>(next)</kbd>" · last closed " <kbd>(last)</kbd></div>
        <table>
            <tr><th>"module"</th><th>"layer"</th><th>"targets"</th></tr>
            for (id, layer, targets) in modules {
                <tr>
                    <td><kbd>(id)</kbd></td>
                    <td>(layer)</td>
                    <td><span class="ok">(targets)</span></td>
                </tr>
            }
        </table>
        <div class="dim" style="margin-top:6px">"kinds: "
            for (kind, count) in kinds {
                <kbd>(kind)</kbd>"×"(count)" "
            }
        </div>
        <details style="margin-top:6px">
            <summary>"links (" (links_n)")"</summary>
            <table>
                <tr><th>"kind"</th><th>"from"</th><th>"→"</th><th>"to"</th></tr>
                for (kind, from, to) in links {
                    <tr>
                        <td><kbd>(kind)</kbd></td>
                        <td>(from)</td>
                        <td>"→"</td>
                        <td>(to)</td>
                    </tr>
                }
            </table>
        </details>
    })
}

/// Topcoat body for the `sprint-board` card (`boxes::ui::render_sprint_board`):
/// revision/next/active line, counters, progress bar, and one details table per
/// board column.
fn sprint_board_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let rev = s(&d["revision"]);
    let next = s(&d["next_sprint"]);
    let active = s(&d["active_sprint"]);
    let open = d["open_count"].as_u64().unwrap_or(0);
    let closed = d["closed_count"].as_u64().unwrap_or(0);
    let total = d["total"].as_u64().unwrap_or(0);
    let w = d["progress_pct"].as_f64().unwrap_or(0.0).clamp(0.0, 100.0);
    let bar_width = format!("width:{w}%;height:100%;background:var(--accent)");
    let bar_pct = format!("{w}% closed");
    type BoardEntry = (String, String, String, String);
    type BoardColumn = (String, u64, Vec<BoardEntry>);
    let columns: Vec<BoardColumn> = arr(&d["columns"])
        .iter()
        .map(|c| {
            let entries: Vec<BoardEntry> = arr(&c["entries"])
                .iter()
                .map(|e| {
                    let id = s(&e["id"]);
                    let status = s(&e["status"]);
                    let pclass = if id == active {
                        "open"
                    } else if status == "closed" {
                        "closed"
                    } else {
                        ""
                    };
                    (pclass.to_string(), id, status, s(&e["title"]))
                })
                .collect();
            (s(&c["name"]), c["count"].as_u64().unwrap_or(0), entries)
        })
        .collect();
    Box::pin(view! {
        <div class="dim">"rev " <kbd>(rev)</kbd>" · next " <span class="sprint-pill">(next)</span>" · active " <span class="sprint-pill">(active)</span></div>
        <div>"open " <span class="warn">(open)</span>" · closed " <span class="ok">(closed)</span>" · total " <span class="dim">(total)</span></div>
        <div style="background:var(--line);border-radius:6px;height:10px;margin:6px 0;overflow:hidden"><div style=(bar_width)></div></div>
        <div class="dim">(bar_pct)</div>
        for (name, count, entries) in columns {
            <details style="margin-top:6px">
                <summary>(name)" ("(count)")"</summary>
                <table>
                    <tr><th>"id"</th><th>"status"</th><th>"title"</th></tr>
                    for (pclass, id, status, title) in entries {
                        <tr>
                            <td><span class=(format!("squeue {pclass}"))>(id)</span></td>
                            <td><span class="squeue-st">(status)</span></td>
                            <td>(title)</td>
                        </tr>
                    }
                </table>
            </details>
        }
    })
}

/// Topcoat body for the `ratio` card (`boxes::ui::render_ratio`): the ring SVG
/// (shared helper), the ratio line, and the by-category table.
fn ratio_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{empty_html, err_html, not_ok};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let meets = d["meets_min_ratio"].as_bool().unwrap_or(false);
    let pct = d["rust_ratio_pct"].as_f64().unwrap_or(0.0);
    let band = d["formal_band_min"].as_f64().unwrap_or(0.0) * 100.0;
    let ring = crate::boxes::guide::ratio_ring_svg(pct, band);
    let pct_bit = format!("{pct:.2}%");
    let band_bit = format!("{band:.0}%");
    let rust_loc = d["rust_loc"].as_u64().unwrap_or(0);
    let non_rust = d["non_rust_product_loc"].as_u64().unwrap_or(0);
    let product = d["product_loc_total"].as_u64().unwrap_or(0);
    let rows: Vec<(String, u64, u64)> = d["by_category"]
        .as_object()
        .map(|obj| {
            obj.iter()
                .map(|(k, v)| {
                    (
                        k.clone(),
                        v["files"].as_u64().unwrap_or(0),
                        v["loc"].as_u64().unwrap_or(0),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    Box::pin(view! {
        (RawHtml(ring))
        <div>"Rust ratio " <span class=(if meets { "ok" } else { "err" })>(pct_bit)</span>" · band min " (band_bit)</div>
        <div class="dim">"rust " (rust_loc)" / non-rust " (non_rust)" · product " (product)</div>
        if rows.is_empty() {
            (RawHtml(empty_html("ratio by-category")))
        } else {
            <table>
                <tr><th>"category"</th><th>"files"</th><th>"loc"</th></tr>
                for (category, files, loc) in rows {
                    <tr><td>(category)</td><td>(files)</td><td>(loc)</td></tr>
                }
            </table>
        }
    })
}

/// Topcoat body for the `speed-index` card (`boxes::ui::render_speed_index`):
/// host line, test-ci/bench line with the pass mark, and row counters.
fn speed_index_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    if !d["present"].as_bool().unwrap_or(false) {
        return Box::pin(view! {
            <div class="dim">"no speed_index.json — run cargo xtask record-speed"</div>
        });
    }
    let si = &d["speed_index"];
    let host = s(&si["host_label"]);
    let generated = s(&si["generated_at"]);
    let git = s(&si["git_head"]);
    let l = &si["latest"];
    let wall = format!("{:.1}", l["test_ci_wall_secs"].as_f64().unwrap_or(0.0));
    let bench = match l["last_bench_median_ns"].as_f64() {
        Some(ns) => format!("{:.2} ms", ns / 1e6),
        None => "—".to_string(),
    };
    let ci_ok = l["test_ci_ok"].as_bool().unwrap_or(false);
    let test_ci_count = si["test_ci_count"].as_u64().unwrap_or(0);
    let bench_count = si["bench_count"].as_u64().unwrap_or(0);
    Box::pin(view! {
        <div class="dim">(host)" · "(generated)" · git "(git)</div>
        <div>"test-ci " <kbd>(wall)"s"</kbd>
            if ci_ok {
                " " <span class="ok">"ok"</span>
            } else {
                " " <span class="err">"fail"</span>
            }
            " · bench " <kbd>(bench)</kbd>
        </div>
        <div class="dim">(test_ci_count)" test-ci rows · "(bench_count)" bench rows"</div>
    })
}

/// Topcoat body for the `rust-diagnostics` card
/// (`boxes::ui::render_rust_diagnostics`): host line, warning/error counters
/// with the clean mark, history rows, and the top-code chips.
fn rust_diagnostics_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    if !d["present"].as_bool().unwrap_or(false) {
        return Box::pin(view! {
            <div class="dim">"no rust_diagnostics.json — run cargo xtask record-rust"</div>
        });
    }
    let rd = &d["rust_diagnostics"];
    let l = &rd["latest"];
    let warnings = l["warnings"].as_u64().unwrap_or(0);
    let errors = l["errors"].as_u64().unwrap_or(0);
    let ok = l["ok"].as_bool().unwrap_or(false);
    let history_count = rd["history_count"].as_u64().unwrap_or(0);
    let host = s(&rd["host_label"]);
    let generated = s(&rd["generated_at"]);
    let git = s(&rd["git_head"]);
    let top: Vec<String> = arr(&l["top_codes"]).iter().take(5).map(s).collect();
    Box::pin(view! {
        <div class="dim">(host)" · "(generated)" · git "(git)</div>
        <div>"warnings " <span class=(if warnings > 0 { "warn" } else { "ok" })>(warnings)</span>" · errors " <span class=(if errors > 0 { "err" } else { "ok" })>(errors)</span>
            if ok {
                " " <span class="ok">"clean"</span>
            } else {
                " " <span class="err">"fail"</span>
            }
            " · " <span class="dim">(history_count)" history rows"</span>
        </div>
        if !top.is_empty() {
            <div class="dim">"top: "
                for code in top {
                    <kbd>(code)</kbd>" "
                }
            </div>
        }
    })
}

/// Topcoat body for the `rust-intel` card (`boxes::ui::render_rust_intel`):
/// source line, severity counters, and the advisory table (or the clean hint).
fn rust_intel_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let c = &d["counts"];
    let fresh = d["fresh"].as_bool().unwrap_or(false);
    let source = s(&d["source"]);
    let deps_total = d["deps_total"].as_u64().unwrap_or(0);
    let critical = c["critical"].as_u64().unwrap_or(0);
    let high = c["high"].as_u64().unwrap_or(0);
    let moderate = c["moderate"].as_u64().unwrap_or(0);
    let low = c["low"].as_u64().unwrap_or(0);
    let unknown = c["unknown"].as_u64().unwrap_or(0);
    let hint = s(&d["hint"]);
    let rows: Vec<(String, String, String, String, String)> = arr(&d["advisories"])
        .iter()
        .take(40)
        .map(|a| {
            (
                s(&a["severity"]),
                s(&a["package"]),
                s(&a["version"]),
                s(&a["id"]),
                s(&a["summary"]),
            )
        })
        .collect();
    let uc = &d["update_counts"];
    let deps_direct = d["deps_direct"].as_u64().unwrap_or(0);
    let uc_current = uc.get("current").and_then(|v| v.as_u64()).unwrap_or(0);
    let uc_major = uc.get("major").and_then(|v| v.as_u64()).unwrap_or(0);
    let uc_minor = uc.get("minor").and_then(|v| v.as_u64()).unwrap_or(0);
    let uc_patch = uc.get("patch").and_then(|v| v.as_u64()).unwrap_or(0);
    let uc_unknown = uc.get("unknown").and_then(|v| v.as_u64()).unwrap_or(0);
    let behind = uc_patch + uc_minor + uc_major;
    let updates: Vec<(String, String, String, String, bool)> = arr(&d["updates"])
        .into_iter()
        .filter(|x| {
            let k = s(&x["kind"]);
            k == "minor" || k == "major" || k == "patch"
        })
        .take(30)
        .map(|x| {
            let kind = s(&x["kind"]);
            let is_major = kind == "major";
            (
                s(&x["name"]),
                s(&x["installed"]),
                s(&x["latest"]),
                kind,
                is_major,
            )
        })
        .collect();
    let proposals_raw = arr(&d["proposals"]);
    let props_n = proposals_raw.len();
    let proposals: Vec<(String, String, String)> = proposals_raw
        .iter()
        .take(20)
        .map(|p| (s(&p["reason"]), s(&p["crate_name"]), s(&p["command"])))
        .collect();
    let deny = d.get("deny").map(|deny| {
        let src = s(&deny["source"]);
        let src_bit = if src == "deny" {
            String::new()
        } else {
            format!(" ({src})")
        };
        let diags: Vec<(String, String, String)> = arr(&deny["diagnostics"])
            .iter()
            .take(10)
            .map(|x| (s(&x["severity"]), s(&x["krate"]), s(&x["message"])))
            .collect();
        let hints: Vec<String> = arr(&deny["hints"]).iter().take(2).map(s).collect();
        (
            src_bit,
            deny["license_errors"].as_u64().unwrap_or(0),
            deny["license_warnings"].as_u64().unwrap_or(0),
            deny["ban_errors"].as_u64().unwrap_or(0),
            deny["advisory_errors"].as_u64().unwrap_or(0),
            deny["advisory_warnings"].as_u64().unwrap_or(0),
            deny["fresh"].as_bool().unwrap_or(false),
            diags,
            hints,
        )
    });
    let has_deny = deny.is_some();
    let (
        deny_src,
        deny_lic_err,
        deny_lic_warn,
        deny_ban_err,
        deny_adv_err,
        deny_adv_warn,
        deny_fresh,
        deny_diags,
        deny_hints,
    ) = deny.unwrap_or_default();
    let hygiene = d.get("hygiene").map(|hyg| {
        let src = s(&hyg["source"]);
        let src_bit = if src == "machete" {
            String::new()
        } else {
            format!(" ({src})")
        };
        let findings = arr(&hyg["findings"]);
        let names: Vec<String> = findings
            .iter()
            .take(10)
            .map(|x| s(&x["crate_name"]))
            .collect();
        let hints: Vec<String> = arr(&hyg["hints"]).iter().take(2).map(s).collect();
        (
            src_bit,
            findings.len(),
            hyg["fresh"].as_bool().unwrap_or(false),
            names,
            hints,
        )
    });
    let has_hygiene = hygiene.is_some();
    let (hyg_src, hyg_n, hyg_fresh, hyg_names, hyg_hints) = hygiene.unwrap_or_default();
    let workflow = d.get("workflow").map(|wf| {
        let src = s(&wf["source"]);
        let src_bit = if src == "github-api" {
            String::new()
        } else {
            format!(" ({src})")
        };
        let findings = arr(&wf["findings"]);
        let names: Vec<String> = findings
            .iter()
            .take(10)
            .map(|x| s(&x["source_repo"]))
            .collect();
        let hints: Vec<String> = arr(&wf["hints"]).iter().take(2).map(s).collect();
        (
            src_bit,
            findings.len(),
            wf["fresh"].as_bool().unwrap_or(false),
            names,
            hints,
        )
    });
    let has_workflow = workflow.is_some();
    let (wf_src, wf_n, wf_fresh, wf_names, wf_hints) = workflow.unwrap_or_default();
    Box::pin(view! {
        <div class="dim">"source " <kbd>(source)</kbd>" · deps " (deps_total)" · fresh " <span class=(if fresh { "ok" } else { "dim" })>(if fresh { "yes" } else { "no" })</span></div>
        <div>"critical " <span class="err">(critical)</span>" · high " <span class="err">(high)</span>" · moderate " (moderate)" · low " (low)" · unknown " (unknown)</div>
        if rows.is_empty() {
            if hint.is_empty() {
                <div class="ok">"No advisories — Cargo.lock deps clean"</div>
            } else {
                <div class="dim">(hint)</div>
            }
        } else {
            <table class="intel-tbl">
                <thead><tr><th>"sev"</th><th>"package"</th><th>"ver"</th><th>"id"</th><th>"summary"</th></tr></thead>
                <tbody>
                    for (sev, package, version, id, summary) in rows {
                        <tr>
                            <td><span class=(match sev.as_str() { "critical" | "high" => "err", "moderate" => "warn", _ => "dim" })>(sev)</span></td>
                            <td>(package)</td>
                            <td>(version)</td>
                            <td><kbd>(id)</kbd></td>
                            <td>(summary)</td>
                        </tr>
                    }
                </tbody>
            </table>
        }
        <div style="margin-top:8px">"framework: direct " (deps_direct)" · current " (uc_current)" · " <span class="warn">"behind " (behind)</span>" (major " <span class="err">(uc_major)</span>" minor " (uc_minor)" patch " (uc_patch)") unknown " (uc_unknown)</div>
        if !updates.is_empty() {
            <table class="fresh-tbl">
                <thead><tr><th>"crate"</th><th>"installed"</th><th>"latest"</th><th>"gap"</th></tr></thead>
                <tbody>
                    for (name, installed, latest, kind, is_major) in updates {
                        <tr><td>(name)</td><td>(installed)</td><td>(latest)</td><td><span class=(if is_major { "err" } else { "warn" })>(kind)</span></td></tr>
                    }
                </tbody>
            </table>
        }
        if props_n > 0 {
            <div style="margin-top:8px">"updates to run (" (props_n)")"</div>
            <table class="patch-tbl">
                <thead><tr><th>"why"</th><th>"crate"</th><th>"cmd"</th></tr></thead>
                <tbody>
                    for (why, krate, command) in proposals {
                        <tr><td><span class=(if why == "security" { "err" } else { "warn" })>(why)</span></td><td>(krate)</td><td><kbd>(command)</kbd></td></tr>
                    }
                </tbody>
            </table>
            <div class="dim">"proposals only — apply via the command, nothing runs silently."</div>
        }
        if has_deny {
            <div style="margin-top:8px">"deny" (deny_src)": license " <span class=(if deny_lic_err > 0 { "err" } else { "ok" })>(deny_lic_err)</span>"/" <span class=(if deny_lic_warn > 0 { "err" } else { "ok" })>(deny_lic_warn)" warn"</span>" · ban " <span class=(if deny_ban_err > 0 { "err" } else { "ok" })>(deny_ban_err)</span>" · advisory err " (deny_adv_err)" · advisory warn " (deny_adv_warn)" · " <span class=(if deny_fresh { "ok" } else { "dim" })>"fresh "(deny_fresh)</span></div>
            if !deny_diags.is_empty() {
                <table class="fresh-tbl">
                    <thead><tr><th>"sev"</th><th>"crate"</th><th>"finding"</th></tr></thead>
                    <tbody>
                        for (sev, krate, message) in deny_diags {
                            <tr><td><span class=(if sev == "error" { "err" } else { "warn" })>(sev)</span></td><td>(krate)</td><td>(message)</td></tr>
                        }
                    </tbody>
                </table>
            }
            for hint in deny_hints {
                <div class="dim">(hint)</div>
            }
        }
        if has_hygiene {
            <div style="margin-top:8px">"hygiene" (hyg_src)": dead-deps " <span class=(if hyg_n > 0 { "warn" } else { "ok" })>(hyg_n)</span>" · " <span class="dim">"fresh "(hyg_fresh)</span></div>
            if !hyg_names.is_empty() {
                <span class="dim">(hyg_names.join(", "))</span>
            }
            for hint in hyg_hints {
                <div class="dim">(hint)</div>
            }
        }
        if has_workflow {
            <div style="margin-top:8px">"workflow" (wf_src)": open-issues " <span class=(if wf_n > 0 { "warn" } else { "ok" })>(wf_n)</span>" · " <span class="dim">"fresh "(wf_fresh)</span></div>
            if !wf_names.is_empty() {
                <span class="dim">(wf_names.join(", "))</span>
            }
            for hint in wf_hints {
                <div class="dim">(hint)</div>
            }
        }
    })
}

/// Topcoat body for the `mds` card (`boxes::ui::render_mds`): memory/speed
/// probe line, the field table (OS RAM, repo, disk), and the notes line.
fn mds_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    if d.get("memory").is_none() && d.get("disk").is_none() && d.get("speed").is_none() {
        return Box::pin(view! { (RawHtml(empty_html("mds"))) });
    }
    let mem = &d["memory"];
    let disk = &d["disk"];
    let speed = &d["speed"];
    let name = {
        let n = s(&d["name"]);
        if n.is_empty() {
            "gsv-mds".to_string()
        } else {
            n
        }
    };
    let sample_bytes = mem["sample_bytes"].as_u64().unwrap_or(0);
    let alloc_ns = mem["alloc_ns"].as_u64().unwrap_or(0);
    let speed_label = s(&speed["label"]);
    let speed_iters = speed["iters"].as_u64().unwrap_or(0);
    let ns_per_iter = speed["ns_per_iter"].as_u64().unwrap_or(0);
    let os_ram = match (
        mem["total_bytes"].as_u64(),
        mem["avail_bytes"].as_u64(),
        mem["load_pct"].as_u64(),
    ) {
        (Some(total), Some(avail), Some(load)) => format!(
            "{} MB avail / {} MB total · load {load}%",
            avail / (1024 * 1024),
            total / (1024 * 1024)
        ),
        _ => "—".into(),
    };
    let free = disk["free_gb"]
        .as_u64()
        .map(|v| format!("{v} GB"))
        .unwrap_or_else(|| "—".into());
    let repo = {
        let r = s(&disk["repo"]);
        if r.is_empty() {
            "—".to_string()
        } else {
            r
        }
    };
    let target = format!(
        "{} MB (max {} GB)",
        disk["target_mb"].as_u64().unwrap_or(0),
        disk["max_target_gb"].as_u64().unwrap_or(0)
    );
    let disk_ok =
        disk["ok"].as_bool().unwrap_or(false) && !disk["violation"].as_bool().unwrap_or(false);
    let notes: Vec<String> = arr(&disk["notes"]).iter().map(s).collect();
    Box::pin(view! {
        <div class="dim">(name)" · memory sample " (sample_bytes)" B in " (alloc_ns)" ns · speed " (speed_label)" " (speed_iters)" iters · " (ns_per_iter)" ns/iter"</div>
        <table>
            <tr><th>"field"</th><th>"value"</th></tr>
            <tr><td>"os ram"</td><td>(os_ram)</td></tr>
            <tr><td>"repo"</td><td>(repo)</td></tr>
            <tr><td>"disk free"</td><td>(free)</td></tr>
            <tr><td>"target"</td><td>(target)</td></tr>
            <tr><td>"disk ok"</td><td><span class=(if disk_ok { "ok" } else { "warn" })>(disk_ok)</span></td></tr>
        </table>
        if !notes.is_empty() {
            <div class="dim">"notes: " (notes.join("; "))</div>
        }
    })
}

fn format_number(n: u64) -> String {
    let mut s = n.to_string();
    let mut i = s.len();
    while i > 3 {
        i -= 3;
        s.insert(i, ',');
    }
    s
}

/// Topcoat body for the `omni` card (`boxes::ui::render_omni`): routing line,
/// account mismatch guard, recommended chips, and the provider/model tables.
fn omni_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let providers = arr(&d["providers"]);
    let models = arr(&d["models"]);
    let rec = arr(&d["recommended"]);
    let default_provider = s(&d["routing"]["default_provider"]);
    let has_default = !default_provider.is_empty();
    let researched_at = s(&d["researched_at"]);
    let selected = s(&d["selected_product"]);
    let account = s(&d["account_product"]);
    let mismatch_html = if !selected.is_empty() && selected != account && selected != "gsv" {
        let acc = if account.is_empty() { "gsv" } else { &account };
        err_html(&format!(
            "OmniRouter keys are {acc} data/omni.toml — not {selected} account"
        ))
    } else {
        String::new()
    };
    let has_mismatch = !mismatch_html.is_empty();
    let unavailable_html = err_html("omni unavailable");
    let rec_bit = {
        let ids: Vec<String> = rec.iter().map(|m| s(&m["id"])).collect();
        if ids.is_empty() {
            "—".to_string()
        } else {
            ids.join(" ")
        }
    };
    let provider_rows: Vec<(String, String, bool, bool, String, String)> = providers
        .iter()
        .map(|p| {
            let q = &p["quota"];
            let rpm = q["rpm"]
                .as_u64()
                .map(|n| format!("{n}rpm"))
                .unwrap_or_default();
            let cool = q["cooldown_secs"].as_u64().unwrap_or(0);
            let free = p["free"].as_bool().unwrap_or(false);
            let quota = if cool > 0 {
                format!("wait {cool}s")
            } else if free {
                format!("free {rpm}")
            } else {
                rpm
            };
            (
                s(&p["id"]),
                s(&p["name"]),
                p["enabled"].as_bool().unwrap_or(false),
                p["key_set"].as_bool().unwrap_or(false),
                s(&p["base_url"]),
                quota,
            )
        })
        .collect();
    let providers_n = providers.len();
    let model_rows: Vec<(String, String, String, String, String, String, String)> = models
        .iter()
        .map(|m| {
            let ctx = m["context_window"]
                .as_u64()
                .map(format_number)
                .unwrap_or_else(|| "varies".to_string());
            let out_max = m["max_output"]
                .as_u64()
                .map(format_number)
                .unwrap_or_else(|| "varies".to_string());
            let mut tags = Vec::new();
            if m["rust"].as_bool().unwrap_or(false) {
                tags.push("rs");
            }
            if m["web"].as_bool().unwrap_or(false) {
                tags.push("web");
            }
            (
                s(&m["id"]),
                s(&m["provider"]),
                ctx,
                out_max,
                if m["free"].as_bool().unwrap_or(false) {
                    "free".to_string()
                } else {
                    String::new()
                },
                if m["recommended"].as_bool().unwrap_or(false) {
                    "★".to_string()
                } else {
                    String::new()
                },
                tags.join(" "),
            )
        })
        .collect();
    let models_n = models.len();
    Box::pin(view! {
        <div class="dim">"providers " (providers_n)" · models " (models_n)" · default " <kbd>(default_provider)</kbd>" · research " (researched_at)</div>
        if has_mismatch {
            (RawHtml(mismatch_html))
        }
        if !has_default {
            (RawHtml(unavailable_html))
        }
        if has_default {
            <div style="margin-top:6px">"recommended: " (rec_bit)</div>
            <details style="margin-top:6px">
                <summary>"Providers (" (providers_n)")"</summary>
                <table>
                    <tr><th>"id"</th><th>"name"</th><th>"state"</th><th>"key"</th><th>"base_url"</th><th>"quota"</th></tr>
                    for (id, name, enabled, key_set, base_url, quota) in provider_rows {
                        <tr>
                            <td><kbd>(id)</kbd></td>
                            <td>(name)</td>
                            <td>
                                if enabled {
                                    <span class="ok">"on"</span>
                                } else {
                                    <span class="err">"off"</span>
                                }
                            </td>
                            <td>
                                if key_set {
                                    <span class="ok">"key"</span>
                                } else {
                                    <span class="dim">"no key"</span>
                                }
                            </td>
                            <td><span class="dim">(base_url)</span></td>
                            <td>(quota)</td>
                        </tr>
                    }
                </table>
            </details>
            <details style="margin-top:6px">
                <summary>"Models (" (models_n)")"</summary>
                <table>
                    <tr><th>"id"</th><th>"provider"</th><th>"ctx"</th><th>"out"</th><th>""</th><th>""</th><th>"fit"</th></tr>
                    for (id, provider, ctx, out_max, free, recommended, tags) in model_rows {
                        <tr>
                            <td><kbd>(id)</kbd></td>
                            <td>(provider)</td>
                            <td>(ctx)</td>
                            <td>(out_max)</td>
                            <td>(free)</td>
                            <td><span class="ok">(recommended)</span></td>
                            <td>(tags)</td>
                        </tr>
                    }
                </table>
            </details>
        }
    })
}

/// Topcoat body for the `usage` card (`boxes::ui::render_usage`): the token
/// counter line, the per-session table, and the OmniRoute rollup.
fn usage_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let sessions = arr(&d["sessions"]);
    let prompt = d["process"]["prompt_tokens"].as_u64().unwrap_or(0);
    let completion = d["process"]["completion_tokens"].as_u64().unwrap_or(0);
    let total = d["process"]["total_tokens"].as_u64().unwrap_or(0);
    let requests = d["process"]["requests"].as_u64().unwrap_or(0);
    let or_ok = d["omniroute"]["ok"].as_bool().unwrap_or(false);
    if sessions.is_empty() && total == 0 && !or_ok {
        return Box::pin(view! { (RawHtml(empty_html("usage"))) });
    }
    let rows: Vec<(String, String, String, String, String, String)> = sessions
        .iter()
        .map(|row| {
            (
                s(&row["session"]),
                s(&row["source"]),
                format_number(row["requests"].as_u64().unwrap_or(0)),
                format_number(row["prompt_tokens"].as_u64().unwrap_or(0)),
                format_number(row["completion_tokens"].as_u64().unwrap_or(0)),
                format_number(row["total_tokens"].as_u64().unwrap_or(0)),
            )
        })
        .collect();
    let or = &d["omniroute"];
    let or_err = s(&or["error"]);
    let or_total = or["total_tokens"].as_u64().unwrap_or(0);
    let or_shown = or_ok || !or_err.is_empty() || or_total > 0;
    let or_base = s(&or["base_url"]);
    let or_req = format_number(or["requests"].as_u64().unwrap_or(0));
    let or_tokens = format_number(or_total);
    Box::pin(view! {
        <div class="dim">"session tokens · requests " <kbd>(format_number(requests))</kbd>" · prompt " <kbd>(format_number(prompt))</kbd>" · completion " <kbd>(format_number(completion))</kbd>" · total " <kbd>(format_number(total))</kbd></div>
        if !rows.is_empty() {
            <table>
                <tr><th>"session"</th><th>"source"</th><th>"req"</th><th>"prompt"</th><th>"completion"</th><th>"total"</th></tr>
                for (session, source, req, prompt, completion, total) in rows {
                    <tr><td>(session)</td><td>(source)</td><td>(req)</td><td>(prompt)</td><td>(completion)</td><td>(total)</td></tr>
                }
            </table>
        }
        if or_shown {
            <div class="dim">"omniroute " <kbd>(or_base)</kbd>" · req " <kbd>(or_req)</kbd>" · tokens " <kbd>(or_tokens)</kbd></div>
        }
    })
}

/// Topcoat body for the `keep-live` card (`boxes::ui::render_keep_live`): the
/// fail-open line, the OmniRoute policy line, the hint, and the peer table.
fn keep_live_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{empty_html, err_html, not_ok};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    if d.get("gsv").is_none() && d.get("telenetis").is_none() {
        return Box::pin(view! { (RawHtml(empty_html("keep-live"))) });
    }
    let mut rows: Vec<(String, bool, String, String, String, String)> = Vec::new();
    for key in ["gsv", "telenetis", "llama_rs", "rusty", "omniroute"] {
        let e = &d[key];
        if e.is_null() {
            continue;
        }
        let latency = e["latency_ms"].as_u64().map(|ms| format!("{ms} ms"));
        let uptime = e["uptime_secs"].as_u64().map(|s| format!("{s} s"));
        rows.push((
            key.to_string(),
            e["alive"].as_bool().unwrap_or(false),
            e["url"].as_str().unwrap_or("").to_string(),
            e["version"].as_str().unwrap_or("").to_string(),
            latency.unwrap_or_else(|| "—".into()),
            uptime.unwrap_or_else(|| "—".into()),
        ));
    }
    if rows.is_empty() {
        return Box::pin(view! { (RawHtml(empty_html("keep-live"))) });
    }
    let hint = d["hint"].as_str().unwrap_or("").to_string();
    let policy_down = d["omniroute_policy"].as_str() == Some("down");
    Box::pin(view! {
        <div class="dim">"keep-live 5 peers · fail-open (ok stays true)"</div>
        if policy_down {
            <div class="dim">"OmniRoute " <kbd>"policy-down"</kbd>" · do not start"</div>
        }
        if !hint.is_empty() {
            <div class="dim">"hint: " (hint)</div>
        }
        <table>
            <tr><th>"peer"</th><th>"alive"</th><th>"url"</th><th>"version"</th><th>"latency"</th><th>"uptime"</th></tr>
            for (peer, alive, url, version, latency, uptime) in rows {
                <tr>
                    <td>(peer)</td>
                    <td>
                        if alive {
                            <span class="ok">"true"</span>
                        } else {
                            <span class="dim">"false"</span>
                        }
                    </td>
                    <td>(if url.is_empty() { "—".to_string() } else { url })</td>
                    <td>(if version.is_empty() { "—".to_string() } else { version })</td>
                    <td>(latency)</td>
                    <td>(uptime)</td>
                </tr>
            }
        </table>
    })
}

/// Topcoat body for the `vdc` card (`boxes::ui::render_vdc`): the Virtual-DC
/// header lines (poolAI pill, edge proxy, apk, stale), topology / tier / seat
/// tables, and the health-history dots.
fn vdc_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let counts = &d["counts"];
    let cap_rows_raw = arr(&d["capacity"]["rows"]);
    let plan = &d["plan"];
    let plan_rows_raw = arr(&plan["rows"]);
    let browser_raw = arr(&plan["browser_peers"]);
    let history_raw = arr(&d["history"]);
    let edge_ok = d["edge_proxy"]["ok"].as_bool() == Some(true);
    let apk_wifi = d["apk"]["wifi_debug"].as_bool() == Some(true);
    if cap_rows_raw.is_empty()
        && plan_rows_raw.is_empty()
        && browser_raw.is_empty()
        && history_raw.is_empty()
        && !edge_ok
        && !apk_wifi
    {
        return Box::pin(view! { (RawHtml(empty_html("vdc"))) });
    }
    let poolai_alive = d["poolai_alive"].as_bool().unwrap_or(false);
    let nodes = counts["nodes"].as_u64().unwrap_or(0);
    let workers = counts["workers"].as_u64().unwrap_or(0);
    let virtual_nodes = counts["virtual_nodes"].as_u64().unwrap_or(0);
    let seats_used = counts["seats_used"].as_u64().unwrap_or(0);
    let seat_limit = counts["seat_limit"].as_u64().unwrap_or(0);
    let edge_set = d["edge_proxy"]["token_set"].as_bool().unwrap_or(false);
    let edge_allow = arr(&d["edge_proxy"]["allowlist"]).len();
    let edge_base = s(&d["edge_proxy"]["poolai_base"]);
    let apk_disk_ok = d["apk"]["disk_ok"].as_bool().unwrap_or(false);
    let stale = d["stale"].as_bool().unwrap_or(false);
    let last_error = s(&d["last_error"]);
    let cap_rows: Vec<(String, String, String, String, String, String)> = cap_rows_raw
        .iter()
        .map(|r| {
            let eff = &r["effective"];
            (
                s(&r["id"]),
                s(&eff["class"]),
                format!("{} MB", eff["ram_mb"].as_u64().unwrap_or(0)),
                format!("{} MB", eff["gpu_mb"].as_u64().unwrap_or(0)),
                s(&r["hub"]["rpc_endpoint"]),
                s(&r["source"]),
            )
        })
        .collect();
    let tiers_shown = !plan_rows_raw.is_empty() || !browser_raw.is_empty();
    let model_layers = plan["model_layers"].as_u64().unwrap_or(0);
    let uncovered = plan["uncovered_layers"].as_u64().unwrap_or(0);
    let feasible = plan["feasible"].as_bool().unwrap_or(false);
    let plan_rows: Vec<(String, String, u64, u64)> = plan_rows_raw
        .iter()
        .map(|r| {
            (
                s(&r["id"]),
                s(&r["layers"]),
                r["take"].as_u64().unwrap_or(0),
                r["share_mb"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    let browser: Vec<(String, String, String, String)> = browser_raw
        .iter()
        .map(|r| {
            (
                s(&r["id"]),
                s(&r["layers"]),
                s(&r["note"]),
                s(&r["endpoint"]),
            )
        })
        .collect();
    let advice = s(&plan["advice"]);
    let waitlist = arr(&d["waitlist"]);
    let waitlist_n = waitlist.len();
    let wait_ids: Vec<String> = waitlist
        .iter()
        .map(|w| s(&w["peer_id"]))
        .filter(|id| !id.is_empty())
        .collect();
    let dots: Vec<(String, String)> = history_raw
        .iter()
        .rev()
        .take(12)
        .rev()
        .map(|h| {
            let up = h["alive"].as_bool().unwrap_or(false);
            ((if up { "ok" } else { "dim" }).to_string(), s(&h["ts"]))
        })
        .collect();
    Box::pin(view! {
        <div class="dim">"VDC " (nodes)" nodes · " (workers)" workers · " (virtual_nodes)" virtual · seats " (seats_used)"/"(seat_limit)" "
            <span class=(if poolai_alive { "pill ok" } else { "pill warn" })>(if poolai_alive { "poolai up" } else { "poolai down" })</span>
        </div>
        if edge_ok {
            <div class="dim">"edge proxy " <span class=(if edge_set { "pill ok" } else { "pill warn" })>(if edge_set { "token set" } else { "token unset" })</span>" · " (edge_allow)" paths · " (edge_base)</div>
        }
        if apk_wifi {
            <div class="dim">"apk wifi-debug " <span class="pill ok">"wifi-debug"</span>" · no screenshot · disk " <span class=(if apk_disk_ok { "pill ok" } else { "pill warn" })>(if apk_disk_ok { "disk ok" } else { "disk" })</span></div>
        }
        if stale {
            <div class="dim">"stale mirror — " (last_error)</div>
        }
        if !cap_rows.is_empty() {
            <div class="dim">"topology"</div>
            <table>
                <tr><th>"node"</th><th>"class"</th><th>"ram"</th><th>"vram"</th><th>"rpc"</th><th>"via"</th></tr>
                for (id, class, ram, vram, rpc, source) in cap_rows {
                    <tr><td>(id)</td><td>(class)</td><td>(ram)</td><td>(vram)</td><td>(rpc)</td><td>(source)</td></tr>
                }
            </table>
        }
        if tiers_shown {
            <div class="dim">"tiers " (model_layers)" layers · uncovered " (uncovered)" "
                <span class=(if feasible { "pill ok" } else { "pill warn" })>(if feasible { "fits" } else { "short" })</span>
            </div>
        }
        if !plan_rows.is_empty() {
            <table>
                <tr><th>"device"</th><th>"layers"</th><th>"take"</th><th>"share"</th></tr>
                for (id, layers, take, share_mb) in plan_rows {
                    <tr><td>(id)</td><td>(layers)</td><td>(take)</td><td>(share_mb)" MB"</td></tr>
                }
            </table>
        }
        if !browser.is_empty() {
            <div class="dim">"browser peers (path b)"</div>
            <table>
                <tr><th>"peer"</th><th>"layers"</th><th>"adapter"</th><th>"task"</th></tr>
                for (peer, layers, adapter, endpoint) in browser {
                    <tr><td>(peer)</td><td>(layers)</td><td>(adapter)</td><td>(endpoint)</td></tr>
                }
            </table>
        }
        if !advice.is_empty() {
            <div class="dim">"advice: " (advice)</div>
        }
        if waitlist_n > 0 {
            <div class="dim">"seat waitlist " (waitlist_n)": " (wait_ids.join(", "))</div>
        }
        if !dots.is_empty() {
            <div class="dim">"health history (last 12): "
                for (cls, ts) in dots {
                    <span class=(cls) title=(ts)>"●"</span>
                }
            </div>
        }
    })
}

/// Topcoat body for the `wgpu-cluster` card (`boxes::ui::render_wgpu_cluster`):
/// cluster/queue header lines, the best-peer line, and the peer table.
fn wgpu_cluster_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    if d.get("peers").is_none() {
        return Box::pin(view! { (RawHtml(empty_html("wgpu cluster"))) });
    }
    let peers = arr(&d["peers"]);
    let alive = peers
        .iter()
        .filter(|p| p["alive"].as_bool().unwrap_or(false))
        .count();
    let ready = peers
        .iter()
        .filter(|p| p["ready"].as_bool().unwrap_or(false))
        .count();
    let failed = d["failed"].as_u64().unwrap_or(0);
    let queued = d["queued"].as_u64().unwrap_or(0);
    let claimed = d["claimed"].as_u64().unwrap_or(0);
    let done = d["done"].as_u64().unwrap_or(0);
    let lease_secs = d["lease_secs"].as_u64().unwrap_or(0);
    let poll_secs = d["poll_secs"].as_u64().unwrap_or(0);
    let queue_live = d["queue"]["live"].as_u64().unwrap_or(0);
    let queue_cap = d["queue"]["cap"].as_u64().unwrap_or(0);
    let queue_headroom = d["queue"]["headroom"].as_u64().unwrap_or(0);
    let queue_requeue = d["queue"]["max_requeue_attempts"].as_u64().unwrap_or(0);
    let best_id = d["best_peer"]["peer_id"]
        .as_u64()
        .map(|id| id.to_string())
        .unwrap_or_else(|| "—".into());
    let best_adapter = {
        let a = s(&d["best_peer"]["adapter"]);
        if a.is_empty() {
            "—".to_string()
        } else {
            a
        }
    };
    let best_mflops = format!(
        "{:.1}",
        d["best_peer"]["mflops_max"].as_f64().unwrap_or(0.0)
    );
    let best_present = !d["best_peer"].is_null();
    type PeerRow = (String, String, String, bool, bool, String, String, String);
    let rows: Vec<PeerRow> = peers
        .iter()
        .take(12)
        .map(|p| {
            let adapter = {
                let a = s(&p["adapter"]);
                if a.is_empty() {
                    "—".to_string()
                } else {
                    a
                }
            };
            let class = {
                let c = s(&p["device_class"]);
                if c.is_empty() {
                    "unknown".to_string()
                } else {
                    c
                }
            };
            let latency = p["latency_ms"]
                .as_f64()
                .map(|ms| format!("{ms:.1} ms"))
                .unwrap_or_else(|| "—".into());
            (
                p["peer_id"]
                    .as_u64()
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "—".into()),
                adapter,
                class,
                p["alive"].as_bool().unwrap_or(false),
                p["ready"].as_bool().unwrap_or(false),
                format!(
                    "{}/{}",
                    p["proofs_fresh"].as_u64().unwrap_or(0),
                    p["proofs_total"].as_u64().unwrap_or(0)
                ),
                latency,
                format!("{} s", p["age_secs"].as_u64().unwrap_or(0)),
            )
        })
        .collect();
    let peers_n = peers.len();
    let more = peers_n.saturating_sub(12);
    Box::pin(view! {
        <div class="dim">"wgpu cluster · peers " (peers_n)" (alive " (alive)" · ready " (ready)") · tasks queued " (queued)" · claimed " (claimed)" · done " (done)" · dead-letter "
            <span class=(if failed > 0 { "pill warn" } else { "pill ok" })>"failed " (failed)</span>
        </div>
        <div class="dim">"queue " (queue_live)"/"(queue_cap)" live · headroom " (queue_headroom)" · max requeue " (queue_requeue)" · lease " (lease_secs)"s · poll " (poll_secs)"s · " <a href="/wgpu">"open worker page /wgpu"</a></div>
        if best_present {
            <div class="dim">"best peer " (best_id)" · " (best_adapter)" · " (best_mflops)" MFLOPS"</div>
        }
        if peers_n == 0 {
            <div class="dim">"no peers yet — open " <a href="/wgpu">"/wgpu"</a>" on a phone or PC browser to join the mesh"</div>
        } else {
            <table>
                <tr><th>"peer"</th><th>"adapter"</th><th>"class"</th><th>"alive"</th><th>"ready"</th><th>"proofs fresh/total"</th><th>"latency"</th><th>"age"</th></tr>
                for (peer, adapter, class, alive, ready, proofs, latency, age) in rows {
                    <tr>
                        <td>(peer)</td>
                        <td>(adapter)</td>
                        <td>(class)</td>
                        <td>
                            if alive {
                                <span class="ok">"true"</span>
                            } else {
                                <span class="dim">"false"</span>
                            }
                        </td>
                        <td>
                            if ready {
                                <span class="ok">"true"</span>
                            } else {
                                <span class="dim">"false"</span>
                            }
                        </td>
                        <td>(proofs)</td>
                        <td>(latency)</td>
                        <td>(age)</td>
                    </tr>
                }
            </table>
            if more > 0 {
                <div class="dim">"+" (more)" more peers on /wgpu"</div>
            }
        }
    })
}

/// Topcoat body for the `ide` card (`boxes::ui::render_ide`): the selection
/// line, the last-messages table, and the session table with select buttons.
fn ide_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let sel = &d["selection"];
    let sel_object = sel.is_object();
    let sel_tool = s(&sel["tool"]);
    let sel_session = s(&sel["session"]);
    let preview: Vec<(String, String)> = arr(&d["preview"])
        .iter()
        .map(|m| (s(&m["role"]), s(&m["text"])))
        .collect();
    let sessions: Vec<(String, String, String, String)> = arr(&d["sessions"])
        .iter()
        .take(40)
        .map(|srow| {
            (
                s(&srow["tool"]),
                s(&srow["id"]),
                s(&srow["label"]),
                s(&srow["modified"]),
            )
        })
        .collect();
    let select_tip = "Preview the last messages from this Cursor or OpenCode session.".to_string();
    Box::pin(view! {
        if sel_object {
            <div class="dim">"selected: " <kbd>(sel_tool)</kbd>" / " <kbd>(sel_session)</kbd></div>
        }
        if preview.is_empty() {
            (RawHtml(empty_html("ide preview")))
        } else {
            <div class="dim" style="margin-top:6px">"last messages"</div>
            <table>
                <tr><th>"role"</th><th>"text"</th></tr>
                for (role, text) in preview {
                    <tr><td><kbd>(role)</kbd></td><td>(text)</td></tr>
                }
            </table>
        }
        if sessions.is_empty() {
            (RawHtml(empty_html("ide sessions")))
        } else {
            <table>
                <tr><th>"tool"</th><th>"session"</th><th>"modified"</th><th>""</th></tr>
                for (tool, id, label, modified) in sessions {
                    <tr>
                        <td>(tool.clone())</td>
                        <td>(label)</td>
                        <td><span class="dim">(modified)</span></td>
                        <td><button type="button" data-ide-tool=(tool.clone()) data-ide-session=(id) title=(select_tip.clone()) data-tip=(select_tip.clone())>"select"</button></td>
                    </tr>
                }
            </table>
        }
    })
}

/// Topcoat body for the `about` card (`guide::render_about`): the hero, the
/// how-to and legend prose, and one icon grid per group from `GROUP_GUIDE` /
/// `CARD_GUIDE`.
fn about_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::guide::{icon_markup, CARD_GUIDE, GROUP_GUIDE};
    use crate::boxes::ui::{err_html, not_ok};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    type AboutItem = (String, String, String, String);
    type AboutGroup = (String, String, String, Vec<AboutItem>);
    let groups: Vec<AboutGroup> = GROUP_GUIDE
        .iter()
        .map(|(gid, glabel, gblurb)| {
            let items: Vec<AboutItem> = CARD_GUIDE
                .iter()
                .filter(|e| e.group == *gid)
                .map(|e| {
                    (
                        e.id.to_string(),
                        e.title.to_string(),
                        e.blurb.to_string(),
                        icon_markup(e.id),
                    )
                })
                .collect();
            (
                gid.to_string(),
                glabel.to_string(),
                gblurb.to_string(),
                items,
            )
        })
        .collect();
    let about_icon = icon_markup("about");
    Box::pin(view! {
        <div class="about-hero">
            <div class="about-mark">(RawHtml(about_icon))</div>
            <div>
                <strong>"Galaxy StarWalker Vision"</strong>
                <div class="dim">"Live dashboard for the GSV vision server at " <kbd>"127.0.0.1:9999"</kbd>". Hover any control, chip, or card title for a one-line tip."</div>
            </div>
        </div>
        <h3 class="about-h">"How to move around"</h3>
        <ol class="about-ol">
            <li>"Left tabs switch " <strong>"Ops"</strong>", " <strong>"Vision"</strong>", " <strong>"Sprint"</strong>" and " <strong>"Studio"</strong>"."</li>
            <li>"This About card stays on screen in every tab until you minimize it (then restore from the dock)."</li>
            <li><kbd>"_"</kbd>" minimizes a card. " <kbd>"□"</kbd>" opens it below the header so the buttons stay clickable. " <kbd>"Esc"</kbd>" exits."</li>
            <li>"Header: " <strong>"A− / A+"</strong>" changes text size (default 14), " <strong>"GPU"</strong>" changes star density, " <strong>"Auto"</strong>" refreshes cards every 60s, " <strong>"Resync"</strong>" refreshes now, " <strong>"Power"</strong>" remirrors Vision."</li>
            <li>"Yellow " <strong>"Update"</strong>" badge = a newer binary is ready. Click it to swap the live copy."</li>
        </ol>
        <h3 class="about-h">"What the pictures mean"</h3>
        <ul class="about-ol">
            <li><strong>"Speed Index"</strong>" is a line: height = cargo test seconds, green dot = pass, red = fail."</li>
            <li><strong>"Rust Diagnostics"</strong>" is stacked bars: orange = clippy warnings, red = errors."</li>
            <li><strong>"Sprint Focus"</strong>" is a map: bright nodes are in the sprint, dim nodes are not."</li>
            <li><strong>"Ratio"</strong>" is a ring: how much of the product is Rust (gate 95%+)."</li>
            <li><strong>"Vision Map"</strong>" poster is a static L0–L5 legend. The live graph is the colored chips under it."</li>
            <li>"Each card has its own glyph in the sidebar — they are not decorative clones."</li>
        </ul>
        <div class="dim" style="margin:8px 0 6px">"Icon legend (same glyphs as the sidebar)"</div>
        <img class="about-sheet" src="/api/ui/icons.svg" alt="Galaxy card icons — hover a tile for the tip" width="528" height="auto">
        for (gid, glabel, gblurb, items) in groups {
            <h3 class="about-h">(glabel)" " <span class="dim">(gblurb)</span></h3>
            <div class="about-grid">
                for (id, title, blurb, icon) in items {
                    <a class="about-item" href=(format!("#b-{id}")) data-group=(gid.clone()) data-card-jump=(id) title=(blurb.clone()) data-tip=(blurb.clone())>
                        (RawHtml(icon))
                        <span><strong>(title)</strong><span class="dim">(blurb)</span></span>
                    </a>
                }
            </div>
        }
    })
}

/// Topcoat body for the `telegram` card (`boxes::ui::render_telegram`): the
/// pill head, the field/value table, and the poll-now action.
fn telegram_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let channel = s(&d["channel_id"]);
    let token_set = d["token_set"].as_bool().unwrap_or(false);
    let is_empty = !token_set && channel.is_empty();
    let dry = d["dry_run"].as_bool().unwrap_or(false);
    let polling = d["polling"].as_bool().unwrap_or(false);
    let poll_alive = d["poll_alive"].as_bool().unwrap_or(false);
    let last_poll = s(&d["last_poll_ts"]);
    let bot = s(&d["bot_username"]);
    let title = s(&d["chat_title"]);
    let probe = s(&d["last_probe"]);
    let bus_ts = s(&d["last_bus_ts"]);
    let bus_err = s(&d["last_bus_error"]);
    let member_count = d["member_count"].as_u64().unwrap_or(0);
    let chat_role = s(&d["chat_role"]);
    let last_ticket = s(&d["last_ticket_id"]);
    let kind = s(&d["last_ingest_kind"]);
    let ingest_id = s(&d["last_ingest_id"]);
    let hint = s(&d["last_hint"]);
    let next = s(&d["last_next"]);
    let body = s(&d["last_body"]);
    let hint_p = !hint.is_empty();
    let next_p = !next.is_empty();
    let body_p = !body.is_empty();
    let sep_next = if hint_p { " · " } else { "" };
    let sep_body = if hint_p || next_p { " · " } else { "" };
    let signal_shown = hint_p || next_p || body_p;
    Box::pin(view! {
        if is_empty {
            (RawHtml(empty_html("telegram")))
        }
        <div class="tg-head">
            <span class=(if token_set { "pill ok" } else { "pill warn" })>(if token_set { "token set" } else { "token unset" })</span>
            <span class=(if dry { "pill warn" } else { "pill ok" })>(if dry { "dry-run" } else { "live" })</span>
            <span class=(if polling { if last_poll.is_empty() { "pill warn" } else { "pill ok" } } else { "pill" })>(if polling { "polling on" } else { "polling off" })</span>
            <span class=(if poll_alive { "pill ok" } else { "pill" })>(if poll_alive { "poll loop alive" } else { "poll loop off" })</span>
        </div>
        <div class="kv">
            <table>
                <tr><th>"field"</th><th>"value"</th></tr>
                <tr>
                    <td>"channel"</td>
                    <td>
                        if channel.is_empty() {
                            <span class="dim">"—"</span>
                        } else {
                            <kbd>(channel)</kbd>
                        }
                    </td>
                </tr>
                <tr>
                    <td>"bot"</td>
                    <td>
                        if bot.is_empty() {
                            <span class="dim">"—"</span>
                        } else {
                            <kbd>(bot)</kbd>
                        }
                    </td>
                </tr>
                <tr>
                    <td>"chat"</td>
                    <td>
                        if title.is_empty() {
                            <span class="dim">"—"</span>
                        } else {
                            (title)
                        }
                    </td>
                </tr>
                <tr>
                    <td>"members"</td>
                    <td>
                        if member_count == 0 {
                            <span class="dim">"—"</span>
                        } else {
                            <kbd>(member_count)</kbd>
                        }
                    </td>
                </tr>
                <tr>
                    <td>"role"</td>
                    <td>
                        if chat_role.is_empty() {
                            <span class="dim">"—"</span>
                        } else {
                            <kbd>(chat_role)</kbd>
                        }
                    </td>
                </tr>
                <tr>
                    <td>"last probe"</td>
                    <td>
                        if probe.is_empty() {
                            <span class="dim">"—"</span>
                        } else {
                            (probe)
                        }
                    </td>
                </tr>
                <tr>
                    <td>"polling"</td>
                    <td>
                        if polling {
                            <span class="ok">"on"</span>
                        } else {
                            <span class="dim">"off"</span>
                        }
                    </td>
                </tr>
                <tr>
                    <td>"last bus"</td>
                    <td>
                        if bus_ts.is_empty() {
                            <span class="dim">"—"</span>
                        } else {
                            (bus_ts)
                        }
                    </td>
                </tr>
                <tr>
                    <td>"bus error"</td>
                    <td>
                        if bus_err.is_empty() {
                            <span class="dim">"—"</span>
                        } else {
                            <span class="err">(bus_err)</span>
                        }
                    </td>
                </tr>
                <tr>
                    <td>"last ticket"</td>
                    <td>
                        if last_ticket.is_empty() {
                            <span class="dim">"—"</span>
                        } else {
                            <kbd>(last_ticket)</kbd>
                        }
                    </td>
                </tr>
                <tr>
                    <td>"poll loop"</td>
                    <td>
                        if poll_alive {
                            <span class="ok">"alive"</span>
                        } else {
                            <span class="dim">"off"</span>
                        }
                    </td>
                </tr>
                <tr>
                    <td>"last poll"</td>
                    <td>
                        if last_poll.is_empty() {
                            <span class="dim">"—"</span>
                        } else {
                            (last_poll)
                        }
                    </td>
                </tr>
                <tr>
                    <td>"last ingest"</td>
                    <td>
                        if kind.is_empty() {
                            <span class="dim">"—"</span>
                        } else if ingest_id.is_empty() {
                            <kbd>(kind)</kbd>
                        } else {
                            <kbd>(kind)</kbd>" " (ingest_id)
                        }
                    </td>
                </tr>
                <tr>
                    <td>"MCP signal"</td>
                    <td>
                        if !signal_shown {
                            <span class="dim">"—"</span>
                        } else {
                            if hint_p {
                                <kbd>(hint)</kbd>
                            }
                            if next_p {
                                (sep_next) <kbd>(next)</kbd>
                            }
                            if body_p {
                                (sep_body) (body)
                            }
                        }
                    </td>
                </tr>
            </table>
        </div>
        <div class="dim">"inbound poll loop is the automation · MCP " <kbd>"gsv_telegram_decode"</kbd></div>
        <div class="set-actions"><button type="button" data-action="telegram-poll" title="Fetch new Godfather messages now (tickets, hook, bus)." data-tip="Fetch new Godfather messages now (tickets, hook, bus).">"poll now"</button></div>
    })
}

/// Topcoat body for the `settings` card (`boxes::ui::render_settings`): the
/// pill head and the owner form (channel, users, token, workflows, jail, mode,
/// role, chat kind, caps, lease, poll) with the save action.
fn settings_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    let token_set = d["token_set"].as_bool().unwrap_or(false);
    let channel = s(&d["godfather"]["channel_id"]);
    let is_empty = !token_set && channel.is_empty();
    let source = {
        let v = s(&d["source"]);
        if v.is_empty() {
            "none".to_string()
        } else {
            v
        }
    };
    let jail = {
        let v = s(&d["jail"]["id"]);
        if v.is_empty() {
            "local".to_string()
        } else {
            v
        }
    };
    let mode = {
        let v = s(&d["tickets"]["mode"]);
        if v.is_empty() {
            "solo".to_string()
        } else {
            v
        }
    };
    let role = {
        let r = s(&d["tickets"]["chat_role"]);
        if r.is_empty() {
            "local".to_string()
        } else {
            r
        }
    };
    let chat_kind = {
        let v = s(&d["tickets"]["chat_kind"]);
        if v.is_empty() {
            "channel".to_string()
        } else {
            v
        }
    };
    let role_stored = {
        let v = s(&d["godfather"]["role"]);
        if v.is_empty() {
            "auto".to_string()
        } else {
            v
        }
    };
    let squad_cap = d["tickets"]["squad_cap"].as_u64().unwrap_or(0);
    let member_count = d["tickets"]["member_count"].as_u64().unwrap_or(0);
    let bot_slot = d["tickets"]["bot_slot_cap"].as_u64().unwrap_or(0);
    let squad_override = d["tickets"]["squad_cap_override"].as_u64().unwrap_or(0);
    let lease_raw = d["tickets"]["lease_secs"].as_u64().unwrap_or(0);
    let lease = if lease_raw == 0 { 300 } else { lease_raw };
    let users_join = arr(&d["godfather"]["allowed_user_ids"])
        .iter()
        .filter_map(|v| v.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let poll = d["godfather"]["poll"].as_bool().unwrap_or(false);
    let enabled_ids: Vec<String> = arr(&d["workflows"]["enabled"])
        .iter()
        .filter_map(|v| v.as_str())
        .map(str::to_string)
        .collect();
    let extra_join = enabled_ids
        .iter()
        .map(String::as_str)
        .filter(|id| !crate::boxes::settings::WORKFLOW_IDS.contains(id))
        .collect::<Vec<_>>()
        .join(", ");
    let workflow_chips: Vec<(String, bool)> = crate::boxes::settings::WORKFLOW_IDS
        .iter()
        .map(|id| (id.to_string(), enabled_ids.iter().any(|e| e == id)))
        .collect();
    let options = |pairs: &[(&str, &str)], current: &str| -> Vec<(String, bool)> {
        pairs
            .iter()
            .map(|(val, _)| (val.to_string(), *val == current))
            .collect()
    };
    let mode_opts = options(&[("solo", "solo"), ("squad", "squad")], &mode);
    let role_opts = options(
        &[
            ("auto", "auto"),
            ("host", "host (admin)"),
            ("mate", "mate (member)"),
            ("guest", "guest"),
            ("local", "local (no channel)"),
        ],
        &role_stored,
    );
    let kind_opts = options(
        &[
            ("channel", "channel"),
            ("group", "group"),
            ("supergroup", "supergroup"),
        ],
        &chat_kind,
    );
    let tok_ph = if token_set {
        "token set — paste to replace"
    } else {
        "bot token"
    };
    Box::pin(view! {
        if is_empty {
            (RawHtml(empty_html("settings")))
        }
        <div class="set-head">
            <span class=(if token_set { "pill ok" } else { "pill warn" })>(if token_set { "token set" } else { "token unset" })</span>
            <span class="pill">"source " (source)</span>
            <span class="pill">"jail " (jail.clone())</span>
            <span class="pill">"mode " (mode)</span>
            <span class="pill">"role " (role)</span>
            <span class="pill">"cap " (squad_cap)" · n=" (member_count)" · " (chat_kind)" · bots " (bot_slot)</span>
        </div>
        <div class="set-form">
            <label class="set-field"><span>"Channel"</span><input id="setChannel" type="text" value=(channel) placeholder="@channel or -100… chat id" aria-label="Godfather channel id" autocomplete="off"></label>
            <label class="set-field"><span>"Allowed user ids"</span><input id="setUsers" type="text" value=(users_join) placeholder="comma-separated Telegram user ids" aria-label="allowed Telegram user ids" autocomplete="off"></label>
            <label class="set-field"><span>"Bot token"</span><input id="setToken" type="password" value="" placeholder=(tok_ph) aria-label="Godfather bot token" autocomplete="new-password"></label>
            <div class="set-field">
                <span>"Workflows"</span>
                <div class="set-wf">
                    for (id, checked) in workflow_chips {
                        <label class="chip">
                            if checked {
                                <input type="checkbox" name="setWf" value=(id.clone()) checked="checked">" " (id)
                            } else {
                                <input type="checkbox" name="setWf" value=(id.clone())>" " (id)
                            }
                        </label>
                    }
                </div>
            </div>
            <label class="set-field"><span>"Extra workflow ids"</span><input id="setWorkflows" type="text" value=(extra_join) placeholder="optional extra ids" aria-label="co-workflow ids" autocomplete="off"></label>
            <div class="set-row">
                <label class="set-field"><span>"Jail"</span><input id="setJail" type="text" value=(jail) placeholder="jail id" aria-label="jail id" autocomplete="off"></label>
                <label class="set-field"><span>"Mode"</span>
                    <select id="setMode" aria-label="ticket mode">
                        for (val, is_sel) in mode_opts {
                            if is_sel {
                                <option value=(val.clone()) selected="selected">(val)</option>
                            } else {
                                <option value=(val.clone())>(val)</option>
                            }
                        }
                    </select>
                </label>
            </div>
            <div class="set-row">
                <label class="set-field"><span>"Channel role"</span>
                    <select id="setRole" aria-label="Godfather channel role">
                        for (val, is_sel) in role_opts {
                            if is_sel {
                                <option value=(val.clone()) selected="selected">(val)</option>
                            } else {
                                <option value=(val.clone())>(val)</option>
                            }
                        }
                    </select>
                </label>
                <label class="set-field"><span>"Chat kind"</span>
                    <select id="setChatKind" aria-label="Godfather chat kind">
                        for (val, is_sel) in kind_opts {
                            if is_sel {
                                <option value=(val.clone()) selected="selected">(val)</option>
                            } else {
                                <option value=(val.clone())>(val)</option>
                            }
                        }
                    </select>
                </label>
            </div>
            <div class="set-row">
                <label class="set-field"><span>"Members (0 = live)"</span><input id="setMemberCount" type="number" min="0" value=(member_count) placeholder="channel members" aria-label="Godfather member count" autocomplete="off"></label>
                <label class="set-field"><span>"Squad override (0 = members)"</span><input id="setSquadCap" type="number" min="0" value=(squad_override) placeholder="0 = members" aria-label="squad cap override" autocomplete="off"></label>
                <label class="set-field"><span>"Lease seconds"</span><input id="setLease" type="number" min="0" value=(lease) placeholder="300" aria-label="ticket lease seconds" autocomplete="off"></label>
            </div>
            <label class="chip">
                if poll {
                    <input id="setPoll" type="checkbox" checked="checked">" poll Godfather"
                } else {
                    <input id="setPoll" type="checkbox">" poll Godfather"
                }
            </label>
            <div class="set-actions"><button type="button" data-action="settings-save" title="Write Godfather channel, workflows, jail, and squad cap. Token is never echoed back." data-tip="Write Godfather channel, workflows, jail, and squad cap. Token is never echoed back.">"Save"</button></div>
        </div>
        <div class="dim">"owner POST · token never shown again · file " <kbd>"data/gsv_settings.json"</kbd></div>
    })
}

/// Topcoat body for the `tickets` card (`boxes::ui::render_tickets`): the
/// board intro, bench/next lines, federation, the four status tables with
/// their claim/done/error/reclaim actions, and the scenario/create forms.
fn tickets_body<'a>(cx: &'a Cx, wire: Option<&serde_json::Value>) -> BoxView<'a> {
    let _ = cx;
    use crate::boxes::ui::{arr, empty_html, err_html, not_ok, s};
    let d = wire.cloned().unwrap_or(serde_json::Value::Null);
    if let Some(msg) = not_ok(&d) {
        return Box::pin(view! { (RawHtml(err_html(&msg))) });
    }
    struct TicketRow {
        title: String,
        id: String,
        owner_gated: bool,
        show_owner_kbd: bool,
        show_claim: bool,
        show_prog: bool,
        show_id: bool,
        lease_until: u64,
        jail: String,
    }
    let tickets = arr(&d["tickets"]);
    let tickets_empty = tickets.is_empty();
    let mode = {
        let v = s(&d["mode"]);
        if v.is_empty() {
            "solo".to_string()
        } else {
            v
        }
    };
    let online_n = arr(&d["online"]).len();
    let squad_cap = d["squad_cap"].as_u64().unwrap_or(0);
    let bot_slot = d["bot_slot_cap"].as_u64().unwrap_or(0);
    let bench_line = s(&d["bench"]["line"]);
    let next_hint = s(&d["next"]["hint"]);
    let next_tool = s(&d["next"]["tool"]);
    let next_title = s(&d["next"]["title"]);
    let next_id = s(&d["next"]["ticket_id"]);
    let next_shown = !(next_hint.is_empty() && next_tool.is_empty());
    let jail_id = {
        let v = s(&d["jail_id"]);
        if v.is_empty() {
            "local".to_string()
        } else {
            v
        }
    };
    let role = {
        let r = s(&d["chat_role"]);
        if r.is_empty() {
            "local".to_string()
        } else {
            r
        }
    };
    let federation: Vec<(String, String, String, String)> = arr(&d["federation"])
        .iter()
        .map(|p| {
            (
                s(&p["jail_id"]),
                s(&p["actor"]),
                s(&p["ide"]),
                s(&p["rank_title"]),
            )
        })
        .collect();
    let env_hint = s(&d["env"]["hint"]);
    let columns: Vec<(String, bool, Vec<TicketRow>)> = ["open", "in_progress", "done", "blocked"]
        .iter()
        .map(|col| {
            let rows: Vec<TicketRow> = tickets
                .iter()
                .filter(|t| s(&t["status"]) == *col)
                .map(|t| {
                    let id = s(&t["id"]);
                    let owner_gated = t["owner_gated"].as_bool() == Some(true);
                    let show_owner_kbd = owner_gated && *col == "open";
                    let show_claim = !owner_gated && *col == "open" && !id.is_empty();
                    let show_prog = *col == "in_progress" && !id.is_empty();
                    let show_id = !show_owner_kbd && !show_claim && !show_prog;
                    TicketRow {
                        title: s(&t["title"]),
                        id,
                        owner_gated,
                        show_owner_kbd,
                        show_claim,
                        show_prog,
                        show_id,
                        lease_until: t["lease_until"].as_u64().unwrap_or(0),
                        jail: s(&t["claimed_jail"]),
                    }
                })
                .collect();
            let empty = rows.is_empty();
            (col.to_string(), empty, rows)
        })
        .collect();
    let scenarios = arr(&d["scenarios"]);
    let scenario_opts: Vec<(String, String)> = scenarios
        .iter()
        .map(|sc| (s(&sc["id"]), s(&sc["title"])))
        .collect();
    let scenario_rows: Vec<(String, String, String)> = scenarios
        .iter()
        .map(|sc| (s(&sc["id"]), s(&sc["title"]), s(&sc["workflow"])))
        .collect();
    let has_scenarios = !scenario_rows.is_empty();
    Box::pin(view! {
        <div class="dim">"open tickets are the board"</div>
        <div class="dim">"hook · " <kbd>"run mcp bot hook up scenario"</kbd>" · band / plan / github"</div>
        if bench_line.is_empty() {
            <div class="dim">"scenario bench · " <kbd>"gsv_tickets_bench"</kbd></div>
        } else {
            <div class="dim">"last bench " <kbd>(bench_line)</kbd></div>
        }
        if next_shown {
            <div class="dim">"next " <kbd>(next_hint)</kbd>" · " <kbd>(next_tool)</kbd>
                if !next_title.is_empty() {
                    " · " (next_title)
                }
            </div>
        } else {
            <div class="dim">"next · " <kbd>"gsv_tickets_next"</kbd></div>
        }
        if next_id.is_empty() {
            <button type="button" data-action="tickets-next" title="Ask the board for the next MCP tool to run." data-tip="Ask the board for the next MCP tool to run.">"next action"</button>
        } else {
            <button type="button" data-action="tickets-next" data-ticket-id=(next_id) title="Ask the board for the next MCP tool to run." data-tip="Ask the board for the next MCP tool to run.">"next action"</button>
        }
        <div class="dim">"mode " <kbd>(mode)</kbd>" · role " <kbd>(role)</kbd>" · online " <kbd>(online_n)</kbd>"/"<kbd>(squad_cap)</kbd>" · jail " <kbd>(jail_id)</kbd>" · bots " <kbd>(bot_slot)</kbd></div>
        if federation.is_empty() {
            <div class="dim">"federation · heartbeats " <kbd>"kind:presence"</kbd>" · claims " <kbd>"kind:claim"</kbd>" · closes " <kbd>"kind:done"</kbd>" · releases " <kbd>"kind:reclaim"</kbd></div>
        } else {
            <div class="dim">"federation"</div>
            <table>
                <tr><th>"jail"</th><th>"actor"</th><th>"ide"</th><th>"rank"</th></tr>
                for (jail, actor, ide, rank) in federation {
                    <tr><td>(jail)</td><td>(actor)</td><td>(ide)</td><td>(rank)</td></tr>
                }
            </table>
        }
        if !env_hint.is_empty() {
            <div class="dim">"join " <kbd>(env_hint)</kbd></div>
        }
        if tickets_empty {
            (RawHtml(empty_html("tickets")))
        }
        for (col, empty, rows) in columns {
            <div class="dim">(col)</div>
            <table>
                <tr><th>"title"</th><th>"id"</th></tr>
                if empty {
                    <tr><td><span class="dim">"—"</span></td><td><span class="dim">"—"</span></td></tr>
                } else {
                    for TicketRow { title, id, owner_gated, show_owner_kbd, show_claim, show_prog, show_id, lease_until, jail } in rows {
                        <tr>
                            <td>
                                if owner_gated {
                                    <span class="badge off" title="Owner decision required; free-lane workers cannot claim this row.">"owner-gated"</span>" " (title)" "
                                } else {
                                    (title)
                                }
                            </td>
                            <td>
                                if show_owner_kbd {
                                    <kbd>"owner-gated"</kbd>
                                }
                                if show_claim {
                                    <button type="button" data-action="tickets-claim" data-ticket-id=(id.clone()) title="Take this open ticket. Solo auto-claims when one worker is online." data-tip="Take this open ticket. Solo auto-claims when one worker is online.">"claim"</button>
                                }
                                if show_prog {
                                    <button type="button" data-action="tickets-done" data-ticket-id=(id.clone()) title="Mark this ticket done." data-tip="Mark this ticket done.">"done"</button>" "
                                    <button type="button" data-action="tickets-error" data-ticket-id=(id.clone()) title="Block this ticket with an error." data-tip="Block this ticket with an error.">"error"</button>" "
                                    <button type="button" data-action="tickets-reclaim" data-ticket-id=(id.clone()) title="Release a stale lease back to open." data-tip="Release a stale lease back to open.">"reclaim"</button>" "
                                    <span class="dim">
                                        if lease_until == 0 {
                                            "lease —"
                                        } else {
                                            "lease " <kbd>(lease_until)</kbd>
                                        }
                                        if !jail.is_empty() {
                                            " · jail " <kbd>(jail)</kbd>
                                        }
                                    </span>
                                }
                                if show_id {
                                    <kbd>(id)</kbd>
                                }
                            </td>
                        </tr>
                    }
                }
            </table>
        }
        if has_scenarios {
            <div class="dim">"scenarios"</div>
            <select id="tixScenario" aria-label="scenario id" title="Scenario from ticket_scenarios.json." data-tip="Scenario from ticket_scenarios.json.">
                for (sid, title) in scenario_opts {
                    <option value=(sid.clone())>(if title.is_empty() { sid } else { title })</option>
                }
            </select>
            <button type="button" data-action="tickets-from-scenario" data-scenario-from="select" title="Create the selected scenario's tickets on the board." data-tip="Create the selected scenario's tickets on the board.">"add"</button>
            <button type="button" data-action="tickets-walk" data-scenario-from="select" title="Create missing rows, then claim and close them in order." data-tip="Create missing rows, then claim and close them in order.">"walk"</button>
            <button type="button" data-action="tickets-hook" data-scenario-from="select" title="Parse the selected scenario into tickets from the catalog." data-tip="Parse the selected scenario into tickets from the catalog.">"hook"</button>
            <table>
                <tr><th>"id"</th><th>"title"</th><th>"workflow"</th></tr>
                for (sid, title, wf) in scenario_rows {
                    <tr><td>(sid)</td><td>(title)</td><td>(wf)</td></tr>
                }
            </table>
        }
        <div class="dim">"create"</div>
        <input id="tixTitle" type="text" value="" placeholder="ticket title" aria-label="ticket title" title="Short title for a new board ticket." data-tip="Short title for a new board ticket.">
        <input id="tixBody" type="text" value="" placeholder="body" aria-label="ticket body" title="Optional body / acceptance notes." data-tip="Optional body / acceptance notes.">
        <input id="tixProduct" type="text" value="gsv" placeholder="product" aria-label="product" title="Registered product id (gsv, poolai, …)." data-tip="Registered product id (gsv, poolai, …).">
        <button type="button" data-action="tickets-create" title="Add a ticket to the git JSONL board." data-tip="Add a ticket to the git JSONL board.">"Create"</button>
        <button type="button" data-action="tickets-presence" title="Tell the board this MCP worker is online." data-tip="Tell the board this MCP worker is online.">"I'm online"</button>
        <button type="button" data-action="tickets-walk" title="Create missing scenario tickets and walk them in order." data-tip="Create missing scenario tickets and walk them in order.">"solo walk"</button>
        <button type="button" data-action="tickets-bench" title="Time a create+walk of abrakadabra-session." data-tip="Time a create+walk of abrakadabra-session.">"record scenario bench"</button>
        <input id="tixHook" type="text" value="run mcp bot hook up scenario band 177" placeholder="hook phrase" aria-label="hook phrase" title="Phrase like: run mcp bot hook up scenario band 177." data-tip="Phrase like: run mcp bot hook up scenario band 177.">
        <button type="button" data-action="tickets-hook" title="Parse a roadmap or plan into tickets." data-tip="Parse a roadmap or plan into tickets.">"hook phrase"</button>
        <button type="button" data-action="tickets-hook" data-hook-source="github" title="Import open GitHub issues onto the board." data-tip="Import open GitHub issues onto the board.">"hook GitHub"</button>
    })
}

/// One card body: migrated cards render as Topcoat views, the rest keeps the
/// legacy string renderer until their own band. Every arm returns the same
/// [`BoxView`], so the grid loop stays a single expression.
fn card_body<'a>(
    cx: &'a Cx,
    card: &str,
    wire: Option<&serde_json::Value>,
    legacy: String,
) -> BoxView<'a> {
    match card {
        "sw" => sw_body(cx, wire),
        "update" => update_body(cx, wire),
        "health" => health_body(cx, wire),
        "watchdog" => watchdog_body(cx, wire),
        "fingerprints" => fingerprints_body(cx, wire),
        "ranks" => ranks_body(cx, wire),
        "sli" => sli_body(cx, wire),
        "toolchain" => toolchain_body(cx, wire),
        "hooks-tests" => hooks_tests_body(cx, wire),
        "hooks-bench" => hooks_bench_body(cx, wire),
        "preview" => preview_body(cx, wire),
        "terminal" => terminal_body(cx, wire),
        "sprint-focus" => sprint_focus_body(cx, wire),
        "vision" => vision_body(cx, wire),
        "vision-map" => vision_map_body(cx, wire),
        "vision-sync" => vision_sync_body(cx, wire),
        "doc-preview" => doc_preview_body(cx, wire),
        "tracker" => tracker_body(cx, wire),
        "products" => products_body(cx, wire),
        "sysmon" => sysmon_body(cx, wire),
        "mcp" => mcp_body(cx, wire),
        "sprint-queue" => sprint_queue_body(cx, wire),
        "sprint-progress" => sprint_progress_body(cx, wire),
        "sprint-map" => sprint_map_body(cx, wire),
        "sprint-board" => sprint_board_body(cx, wire),
        "ratio" => ratio_body(cx, wire),
        "speed-index" => speed_index_body(cx, wire),
        "rust-diagnostics" => rust_diagnostics_body(cx, wire),
        "rust-intel" => rust_intel_body(cx, wire),
        "mds" => mds_body(cx, wire),
        "omni" => omni_body(cx, wire),
        "usage" => usage_body(cx, wire),
        "keep-live" => keep_live_body(cx, wire),
        "vdc" => vdc_body(cx, wire),
        "wgpu-cluster" => wgpu_cluster_body(cx, wire),
        "ide" => ide_body(cx, wire),
        "about" => about_body(cx, wire),
        "telegram" => telegram_body(cx, wire),
        "settings" => settings_body(cx, wire),
        "tickets" => tickets_body(cx, wire),
        _ => Box::pin(view! { (RawHtml(legacy)) }),
    }
}

#[shard("/galaxy/grid")]
async fn grid_live(cx: &Cx, group: String) -> topcoat::Result<impl View + '_> {
    let active = signal(cx, move || group);
    let tick = signal(cx, || 0u64);
    let state = try_context::<crate::AppState>(cx).cloned();
    let group = active.get();
    let tick_value = tick.get();
    let group_cards = cards_in_group(&group);
    // Fetch every box wire of the group in parallel: sequentially awaiting
    // process-spawning / filesystem-walking wires summed to tens of
    // seconds on the owner's Windows box. Order is restored by index.
    let mut wires: Vec<Option<serde_json::Value>> = vec![None; group_cards.len()];
    let mut jobs = tokio::task::JoinSet::new();
    for (index, c) in group_cards.iter().enumerate() {
        let cache_key = state.as_ref().map(|state| {
            (
                state.repo_root.to_string_lossy().into_owned(),
                state.data_dir.to_string_lossy().into_owned(),
                c.card,
                tick_value,
            )
        });
        if let Some(key) = &cache_key {
            if let Some(cached) = wire_cache_get(key) {
                wires[index] = cached;
                continue;
            }
        }
        let state = state.clone();
        let card = c.card;
        jobs.spawn(async move {
            let wire = match &state {
                Some(state) => crate::server::ui_card_wire(state, card).await,
                None => None,
            };
            (index, cache_key, wire)
        });
    }
    while let Some(joined) = jobs.join_next().await {
        if let Ok((index, cache_key, wire)) = joined {
            if let Some(key) = cache_key {
                wire_cache_put(key, wire.clone());
            }
            wires[index] = wire;
        }
    }
    let mut sections = Vec::new();
    for (c, wire) in group_cards.into_iter().zip(wires) {
        let html = match &wire {
            Some(wire) => crate::boxes::ui::render_card(c.card, wire).unwrap_or_default(),
            None => format!("<span class='err'>unknown card: {}</span>", c.card),
        };
        sections.push(LiveCard {
            anchor: format!("b-{}", c.card),
            body_id: format!("box-body-{}", c.card),
            class: format!("{} box", c.class),
            card: c.card.to_string(),
            group: c.group.to_string(),
            title: c.title.to_string(),
            icon: crate::boxes::guide::icon_markup(c.card),
            hint: c.hint.to_string(),
            html,
            events: box_events_html(wire.as_ref()),
            wire,
        });
    }
    // Sidebar like the legacy shell (owner screenshot): every group with a
    // nav tab and chips for all 40 cards, in registry order. Chips reload
    // the shell seeded with their group so the anchor lands on a live card.
    let all_cards = all_cards();
    type NavChips = Vec<(String, String, String, String, String, String)>;
    let mut nav_groups: Vec<(&str, &str, NavChips)> = Vec::new();
    for g in crate::boxes::ui::UI_GROUPS {
        let chips = g
            .cards
            .iter()
            .map(|id| {
                let title = all_cards
                    .iter()
                    .find(|c| c.card == *id)
                    .map(|c| c.title.to_owned())
                    .unwrap_or_else(|| id.to_string());
                let blurb = crate::boxes::guide::entry(id)
                    .map(|e| e.blurb.to_string())
                    .unwrap_or_default();
                (
                    format!("/?group={}#b-{id}", g.id),
                    title,
                    id.to_string(),
                    g.id.to_string(),
                    crate::boxes::guide::icon_markup(id),
                    blurb,
                )
            })
            .collect();
        nav_groups.push((g.id, g.label, chips));
    }
    let tab_class = |id: &str| -> &'static str {
        if group == id {
            "nav-tab active"
        } else {
            "nav-tab"
        }
    };
    let (ops_icon, vision_icon, sprint_icon, studio_icon, all_icon) = (
        crate::boxes::guide::icon_markup("health"),
        crate::boxes::guide::icon_markup("vision"),
        crate::boxes::guide::icon_markup("sprint-focus"),
        crate::boxes::guide::icon_markup("omni"),
        crate::boxes::guide::icon_markup("starfield"),
    );
    let (ops_class, vision_class, sprint_class, studio_class, all_class) = (
        tab_class("ops"),
        tab_class("vision"),
        tab_class("sprint"),
        tab_class("studio"),
        tab_class("all"),
    );
    Ok(view! {
        <div class="workspace">
            <nav id="shellNav" class="shell-nav group-switch" aria-label="GSV groups">
                <button type="button" class=(ops_class) data-group-tab="ops" @click=$(|_e: Event| active.set("ops".to_owned()))>(RawHtml(ops_icon))"Ops"</button>
                <div class="nav-chips">
                    for (href, title, box_id, grp, icon, blurb) in nav_groups[0].2.clone() {
                        <a href=(href) data-group=(grp) data-card-jump=(box_id) title=(blurb.clone()) data-tip=(blurb)>(RawHtml(icon))(title)</a>
                    }
                </div>
                <button type="button" class=(vision_class) data-group-tab="vision" @click=$(|_e: Event| active.set("vision".to_owned()))>(RawHtml(vision_icon))"Vision"</button>
                <div class="nav-chips">
                    for (href, title, box_id, grp, icon, blurb) in nav_groups[1].2.clone() {
                        <a href=(href) data-group=(grp) data-card-jump=(box_id) title=(blurb.clone()) data-tip=(blurb)>(RawHtml(icon))(title)</a>
                    }
                </div>
                <button type="button" class=(sprint_class) data-group-tab="sprint" @click=$(|_e: Event| active.set("sprint".to_owned()))>(RawHtml(sprint_icon))"Sprint"</button>
                <div class="nav-chips">
                    for (href, title, box_id, grp, icon, blurb) in nav_groups[2].2.clone() {
                        <a href=(href) data-group=(grp) data-card-jump=(box_id) title=(blurb.clone()) data-tip=(blurb)>(RawHtml(icon))(title)</a>
                    }
                </div>
                <button type="button" class=(studio_class) data-group-tab="studio" @click=$(|_e: Event| active.set("studio".to_owned()))>(RawHtml(studio_icon))"Studio"</button>
                <div class="nav-chips">
                    for (href, title, box_id, grp, icon, blurb) in nav_groups[3].2.clone() {
                        <a href=(href) data-group=(grp) data-card-jump=(box_id) title=(blurb.clone()) data-tip=(blurb)>(RawHtml(icon))(title)</a>
                    }
                </div>
                <button type="button" class=(all_class) data-group-tab="all" @click=$(|_e: Event| active.set("all".to_owned()))>(RawHtml(all_icon))"All"</button>
                <button type="button" @click=$(|_e: Event| tick.increment())>"Resync"</button>
                <span class="dim" id="groupStatus" role="status" aria-live="polite">(group) " · " $(tick.get())</span>
            </nav>
            <main id="grid">
                for c in sections {
                    <section class=(c.class) id=(c.anchor) data-card=(c.card.clone()) data-box=(c.card.clone()) data-group=(c.group) style="display:flex;flex-direction:column">
                        <h2>
                            <button type="button" class="box-toggle" data-action="box-toggle" data-box-toggle=(c.card.clone()) aria-expanded="true" aria-controls=(c.body_id.clone()) aria-label="Expand or collapse box">"▾"</button>
                            (RawHtml(c.icon))
                            (c.title)
                            if !c.hint.is_empty() { <span class="hint">(c.hint)</span> }
                        </h2>
                        <div class="body" id=(c.body_id)>
                            (card_body(cx, &c.card, c.wire.as_ref(), c.html))
                            (RawHtml(c.events))
                        </div>
                    </section>
                }
            </main>
        </div>
    })
}

/// Batch 3: the ticket card actions move behind a guarded write procedure.
///
/// Guard first, in the procedure itself: shard/procedure endpoints are
/// reachable directly and bypass page wrappers (design:
/// `TOPCOAT_WRITE_PAGES_AUTH_DESIGN_2026-12-15` in poolAI). GSV has no user
/// identity, so the authority is the hub lane + origin policy that
/// `security_gate` enforces on axum - re-checked here, fail closed.
fn require_mutation(cx: &Cx) -> topcoat::Result<()> {
    let headers = topcoat::router::request::headers(cx);
    let host = headers
        .get(axum::http::header::HOST)
        .and_then(|v| v.to_str().ok());
    if crate::security::transport_mode(host) == "tunnel" {
        return Err(topcoat::Error::msg("view-only over tunnel"));
    }
    let site = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok());
    let origin = headers
        .get(axum::http::header::ORIGIN)
        .and_then(|v| v.to_str().ok());
    crate::security::gate_post(site, origin).map_err(topcoat::Error::msg)
}

/// Claim an open ticket - the first mutating procedure (guard above).
#[procedure("/api/topcoat/tickets/claim")]
async fn ticket_claim(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({ "id": id });
    let wire = crate::boxes::tickets::wire_claim(
        &state.repo_root,
        &state.data_dir,
        &body,
        Some(&state.ticket_presence),
    )
    .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(wire
        .get("ticket")
        .and_then(|t| t.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string())
}

/// Close an in-progress ticket (guarded like [`ticket_claim`]).
#[procedure("/api/topcoat/tickets/done")]
async fn ticket_done(cx: &Cx, id: String, note: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({ "id": id, "note": note });
    let wire = crate::boxes::tickets::wire_done(
        &state.repo_root,
        &state.data_dir,
        &body,
        Some(&state.ticket_presence),
    )
    .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(wire
        .get("ticket")
        .and_then(|t| t.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string())
}

/// Block an in-progress ticket (guarded like [`ticket_claim`]).
#[procedure("/api/topcoat/tickets/error")]
async fn ticket_error(cx: &Cx, id: String, note: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({ "id": id, "note": note });
    let wire = crate::boxes::tickets::wire_error(
        &state.repo_root,
        &state.data_dir,
        &body,
        Some(&state.ticket_presence),
    )
    .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(wire
        .get("ticket")
        .and_then(|t| t.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string())
}

/// Release an in-progress ticket (empty id: every expired lease).
#[procedure("/api/topcoat/tickets/reclaim")]
async fn ticket_reclaim(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({ "id": id });
    let wire = crate::boxes::tickets::wire_reclaim(&state.repo_root, &state.data_dir, &body)
        .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(wire
        .get("ticket")
        .and_then(|t| t.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string())
}

/// Reopen a blocked ticket (guarded like [`ticket_claim`]).
#[procedure("/api/topcoat/tickets/reopen")]
async fn ticket_reopen(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({ "id": id });
    let wire = crate::boxes::tickets::wire_reopen(&state.repo_root, &state.data_dir, &body)
        .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(wire
        .get("ticket")
        .and_then(|t| t.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string())
}

/// Heartbeat/presence (guarded; renews leases for this worker).
#[procedure("/api/topcoat/tickets/presence")]
async fn ticket_presence(cx: &Cx) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({});
    let wire = crate::boxes::tickets::wire_presence(
        &state.repo_root,
        &state.data_dir,
        &state.ticket_presence,
        &body,
    );
    let n = wire
        .get("online")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    Ok(format!("online {n}"))
}

/// Next-action hint (guarded; same signal source as HTTP /api/tickets/next).
#[procedure("/api/topcoat/tickets/next")]
async fn ticket_next(cx: &Cx) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({});
    let (hint, next) = crate::boxes::telegram::last_signal();
    let wire = crate::boxes::tickets::wire_next(
        &state.repo_root,
        &state.data_dir,
        &state.ticket_presence,
        &body,
        &hint,
        &next,
    );
    let hint = wire.get("hint").and_then(|v| v.as_str()).unwrap_or("");
    let tool = wire.get("tool").and_then(|v| v.as_str()).unwrap_or("");
    Ok(format!("{hint} {tool}").trim().to_string())
}

/// Review ranks (guarded; same as POST /api/ranks action=review).
#[procedure("/api/topcoat/ranks/review")]
async fn ranks_review(cx: &Cx) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({ "action": "review" });
    let wire = crate::boxes::ranks::wire_post(&state.repo_root, &state.data_dir, &body)
        .map_err(topcoat::Error::msg)?;
    Ok(wire
        .get("ok")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
        .to_string())
}

/// Mark update available (guarded; same as POST /api/update/notify).
#[procedure("/api/topcoat/update/notify")]
async fn update_notify(cx: &Cx) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    state
        .update_flag
        .store(true, std::sync::atomic::Ordering::SeqCst);
    state.emit("event: update_available\ndata: true".to_string());
    Ok("ok".to_string())
}

/// Poll Telegram once (guarded; honors dry-run header like HTTP handler).
#[procedure("/api/topcoat/telegram/poll")]
async fn telegram_poll(cx: &Cx) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let headers = topcoat::router::request::headers(cx);
    let dry = crate::boxes::telegram::header_dry_run(headers);
    let wire = crate::boxes::telegram::poll_once(
        &state.repo_root,
        &state.data_dir,
        dry,
        Some(&state.ticket_presence),
    )
    .await;
    let n = wire.get("n").and_then(|v| v.as_u64()).unwrap_or(0);
    Ok(format!("polled {n}"))
}

/// Sync vision snapshots (guarded; same as GET /api/vision/sync).
#[procedure("/api/topcoat/vision/sync")]
async fn vision_sync(cx: &Cx) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    crate::boxes::usage::merge_omniroute_pull(&state).await;
    let wire = crate::boxes::vision::wire_sync(&state.repo_root, &state.data_dir);
    Ok(wire
        .get("ok")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
        .to_string())
}

/// Walk tickets (guarded; no-arg walk like UI default).
#[procedure("/api/topcoat/tickets/walk")]
async fn ticket_walk(cx: &Cx) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({});
    let report = crate::boxes::tickets::wire_walk(
        &state.repo_root,
        &state.data_dir,
        &body,
        Some(&state.ticket_presence),
    )
    .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(format!("walked {}", report.walked.len()))
}

/// Walk a scenario (guarded; same as POST /api/tickets/walk with scenario_id).
#[procedure("/api/topcoat/tickets/walk-scenario")]
async fn ticket_walk_scenario(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({ "scenario_id": id, "create": true });
    let report = crate::boxes::tickets::wire_walk(
        &state.repo_root,
        &state.data_dir,
        &body,
        Some(&state.ticket_presence),
    )
    .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(format!("walked {}", report.walked.len()))
}

/// Run ticket scenario bench (guarded; run=true like UI).
#[procedure("/api/topcoat/tickets/bench")]
async fn ticket_bench(cx: &Cx) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = serde_json::json!({ "run": true });
    let wire = crate::boxes::tickets::wire_bench_post(&state.repo_root, &body)
        .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(wire
        .get("line")
        .and_then(|v| v.as_str())
        .unwrap_or("bench ok")
        .to_string())
}

/// Create a ticket (guarded; same as POST /api/tickets).
#[procedure("/api/topcoat/tickets/create")]
async fn ticket_create(
    cx: &Cx,
    title: String,
    body: String,
    product: String,
) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let req = serde_json::json!({ "title": title, "body": body, "product": product });
    let wire = crate::boxes::tickets::wire_create(
        &state.repo_root,
        &state.data_dir,
        &req,
        Some(&state.ticket_presence),
    )
    .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(wire
        .get("ticket")
        .and_then(|t| t.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string())
}

/// Create ticket(s) from scenario (guarded; same as POST /api/tickets with scenario_id).
#[procedure("/api/topcoat/tickets/from-scenario")]
async fn ticket_from_scenario(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let req = serde_json::json!({ "scenario_id": id });
    let wire = crate::boxes::tickets::wire_create(
        &state.repo_root,
        &state.data_dir,
        &req,
        Some(&state.ticket_presence),
    )
    .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(wire
        .get("ticket")
        .and_then(|t| t.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string())
}

/// Hook tickets (guarded; same as POST /api/tickets/hook).
#[procedure("/api/topcoat/tickets/hook")]
async fn ticket_hook(
    cx: &Cx,
    phrase: String,
    id: String,
    source: String,
) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let mut req = serde_json::json!({ "from": "solo" });
    if !source.trim().is_empty() {
        req["source"] = serde_json::json!(source);
    }
    if !id.trim().is_empty() {
        req["id"] = serde_json::json!(id);
    }
    if !phrase.trim().is_empty() {
        req["phrase"] = serde_json::json!(phrase);
    }
    let (report, _walked) =
        crate::boxes::tickets::wire_hook(&state.repo_root, &state.data_dir, &req)
            .map_err(|e| topcoat::Error::msg(e.to_string()))?;
    Ok(format!("hook {}", report.tickets.len()))
}

/// Run allowlisted terminal command (guarded; same as POST /api/terminal).
#[procedure("/api/topcoat/terminal/run")]
async fn terminal_run(cx: &Cx, command: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    // spawn_blocking: same rule as POST /api/terminal — a long whitelisted
    // command must not park a tokio worker (the box caps execution time).
    let repo_root = state.repo_root.clone();
    let data_dir = state.data_dir.clone();
    let resp = tokio::task::spawn_blocking(move || {
        crate::boxes::terminal::run_and_audit(&command, &repo_root, &data_dir)
    })
    .await
    .map_err(|e| topcoat::Error::msg(format!("terminal task failed: {e}")))?;
    state.emit("event: terminal\ndata: done".to_string());
    Ok(format!(
        "allowed={} exit={:?}",
        resp.allowed, resp.exit_code
    ))
}

/// Save settings patch (guarded; same as POST /api/settings).
#[procedure("/api/topcoat/settings/save")]
async fn settings_save(cx: &Cx, patch_json: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let patch: serde_json::Value =
        serde_json::from_str(&patch_json).map_err(|e| topcoat::Error::msg(e.to_string()))?;
    let wire = crate::boxes::settings::wire_post(&state.data_dir, &patch);
    Ok(wire
        .get("ok")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
        .to_string())
}

/// Select a product (guarded; same as POST /api/products/select).
#[procedure("/api/topcoat/products/select")]
async fn product_select(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let rows = crate::boxes::products::discover(&state.repo_root);
    if crate::boxes::products::lookup(&rows, &id).is_none() {
        return Err(topcoat::Error::msg("unknown product"));
    }
    if let Ok(mut g) = state.product_selected.lock() {
        *g = Some(id.clone());
    }
    Ok(id)
}

/// Open a product folder (guarded; same as POST /api/products/open).
#[procedure("/api/topcoat/products/open")]
async fn product_open(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    crate::boxes::products::open_folder(&state.repo_root, &id)
        .map_err(|_| topcoat::Error::msg("unknown product"))
}

/// Select IDE session (guarded; same as POST /api/ide/select).
#[procedure("/api/topcoat/ide/select")]
async fn ide_select(cx: &Cx, tool: String, session: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let selection = crate::boxes::ide::IdeSelection {
        tool,
        session,
        selected_at: crate::vision::rfc3339_now(),
    };
    if let Ok(mut sel) = state.ide_selection.try_write() {
        *sel = Some(selection.clone());
    }
    state.emit(format!(
        "event: ide_selected\ndata: {}",
        serde_json::to_string(&selection).unwrap_or_default()
    ));
    Ok("ok".to_string())
}

/// Ping one OmniRouter provider (guarded; same as POST /api/omni/test).
#[procedure("/api/topcoat/omni/test")]
async fn omni_test(cx: &Cx, provider: String) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    if provider.trim().is_empty() {
        return Err(topcoat::Error::msg("provider required"));
    }
    match crate::boxes::omni::proxy::test_provider(&state.omni, &provider).await {
        Ok(res) => Ok(res.to_string()),
        Err(e) => Err(topcoat::Error::msg(e.message().to_string())),
    }
}

/// Apply the pending update (guarded; same as POST /api/update/apply).
///
/// Mirrors the axum handler: emit the apply wire and, outside a cargo test
/// harness, exit after a short flush delay (the watchdog restarts the hub).
#[procedure("/api/topcoat/update/apply")]
async fn update_apply(cx: &Cx) -> topcoat::Result<String> {
    require_mutation(cx)?;
    let state = try_context::<crate::AppState>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no AppState in context"))?;
    let body = crate::boxes::update::apply_update(&state);
    if crate::boxes::update::apply_should_exit() {
        tokio::spawn(async {
            // Same 200 ms flush delay as the axum handler.
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            std::process::exit(0);
        });
    }
    Ok(body.to_string())
}

#[page("/galaxy-tickets")]
async fn galaxy_tickets(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="ops">
                topcoat::runtime::script()
                tickets_live()
            </body>
        </html>
    })
}

/// Open tickets with a claim button per row. The handler calls the guarded
/// procedure, then bumps the tick so the shard re-runs and the board is
/// re-read on the server.
#[shard("/galaxy/tickets")]
async fn tickets_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let tick = signal(cx, || 0u64);
    let state = try_context::<crate::AppState>(cx).cloned();
    let _ = tick.get();
    let wire = match &state {
        Some(state) => crate::server::ui_card_wire(state, "tickets").await,
        None => None,
    };
    let rows_raw: Vec<(String, String, String)> = wire
        .as_ref()
        .and_then(|w| w.get("tickets"))
        .and_then(|t| t.as_array())
        .map(|rows| {
            rows.iter()
                .filter(|r| {
                    r["status"] == "open"
                        || r["status"] == "in_progress"
                        || r["status"] == "blocked"
                })
                .map(|r| {
                    (
                        r["id"].as_str().unwrap_or("").to_string(),
                        r["title"].as_str().unwrap_or("").to_string(),
                        r["status"].as_str().unwrap_or("").to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let presence_click = expr!(async |_e: Event| {
        ticket_presence().await;
        tick.increment();
    });
    let next_click = expr!(async |_e: Event| {
        ticket_next().await;
        tick.increment();
    });
    let walk_click = expr!(async |_e: Event| {
        ticket_walk().await;
        tick.increment();
    });
    let bench_click = expr!(async |_e: Event| {
        ticket_bench().await;
        tick.increment();
    });
    let mut open_rows = Vec::new();
    let mut wip_rows = Vec::new();
    let mut blocked_rows = Vec::new();
    for (id, title, status) in rows_raw {
        if status == "open" {
            let claim = expr!(async |_e: Event| {
                ticket_claim(id.to_owned()).await;
                tick.increment();
            });
            open_rows.push((title, claim));
        } else if status == "in_progress" {
            let done = expr!(async |_e: Event| {
                ticket_done(id.to_owned(), "".to_owned()).await;
                tick.increment();
            });
            let error = expr!(async |_e: Event| {
                ticket_error(id.to_owned(), "".to_owned()).await;
                tick.increment();
            });
            let reclaim = expr!(async |_e: Event| {
                ticket_reclaim(id.to_owned()).await;
                tick.increment();
            });
            wip_rows.push((title, done, error, reclaim));
        } else {
            let reopen = expr!(async |_e: Event| {
                ticket_reopen(id.to_owned()).await;
                tick.increment();
            });
            blocked_rows.push((title, reopen));
        }
    }
    Ok(view! {
        <section class="card" data-card="tickets" data-group="ops">
            <h2>"Tickets " <span class="hint">"claim/reopen from a Topcoat shard"</span></h2>
            <div class="body">
                <p>
                    <button type="button" @click=(presence_click)>"presence"</button> " "
                    <button type="button" @click=(next_click)>"next"</button> " "
                    <button type="button" @click=(walk_click)>"walk"</button> " "
                    <button type="button" @click=(bench_click)>"bench"</button>
                </p>
                <ul>
                    for r in open_rows {
                        <li>(r.0) " " <button type="button" @click=(r.1)>"claim"</button></li>
                    }
                    for r in wip_rows {
                        <li>
                            (r.0) " "
                            <button type="button" @click=(r.1)>"done"</button> " "
                            <button type="button" @click=(r.2)>"error"</button> " "
                            <button type="button" @click=(r.3)>"reclaim"</button>
                        </li>
                    }
                    for r in blocked_rows {
                        <li>(r.0) " " <button type="button" @click=(r.1)>"reopen"</button></li>
                    }
                </ul>
                <span class="dim">"renders " $(tick.get())</span>
            </div>
        </section>
    })
}

#[page("/galaxy-products")]
async fn galaxy_products(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="ops">
                topcoat::runtime::script()
                products_live()
            </body>
        </html>
    })
}

#[shard("/galaxy/products")]
async fn products_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let tick = signal(cx, || 0u64);
    let product_id = signal(cx, String::new);
    let state = try_context::<crate::AppState>(cx).cloned();
    let _ = tick.get();
    let product_val = product_id.get();
    let product_bind = expr!(product_id.get());
    let on_product = {
        let product_id = product_id.clone();
        expr!(move |e: Event| {
            product_id.set(e.target.value);
        })
    };
    let selected = state
        .as_ref()
        .and_then(|s| s.product_selected.lock().ok().and_then(|g| g.clone()));
    let wire = state
        .as_ref()
        .map(|s| crate::boxes::products::wire(&s.repo_root, selected.as_deref()))
        .unwrap_or_else(|| serde_json::json!({"products":[]}));
    let mut rows = Vec::new();
    if let Some(items) = wire.get("products").and_then(|v| v.as_array()) {
        for p in items {
            let id = p["id"].as_str().unwrap_or("").to_string();
            if id.is_empty() {
                continue;
            }
            let mark = if selected.as_deref() == Some(id.as_str()) {
                "*"
            } else {
                ""
            };
            let label = format!("{mark}{id}");
            let select = {
                let id = id.clone();
                expr!(async |_e: Event| {
                    product_select(id.to_owned()).await;
                    tick.increment();
                })
            };
            let open = {
                let id = id.clone();
                expr!(async |_e: Event| {
                    product_open(id.to_owned()).await;
                })
            };
            rows.push((label, select, open));
        }
    }
    let select_manual = {
        let product_id = product_id.clone();
        expr!(async move |_e: Event| {
            product_select(product_id.get()).await;
            tick.increment();
        })
    };
    let open_manual = {
        let product_id = product_id.clone();
        expr!(async move |_e: Event| {
            product_open(product_id.get()).await;
        })
    };
    Ok(view! {
        <section class="card" data-card="products" data-group="ops">
            <h2>"Products " <span class="hint">"select/open via Topcoat procedures"</span></h2>
            <div class="body">
                <ul>
                    for r in rows {
                        <li>(r.0) " " <button type="button" @click=(r.1)>"select"</button> " " <button type="button" @click=(r.2)>"open"</button></li>
                    }
                </ul>
                <p>
                    "product id: " <input type="text" :value=(product_bind) @input=(on_product) />
                    " " <button type="button" @click=(select_manual)>"select"</button>
                    " " <button type="button" @click=(open_manual)>"open"</button>
                </p>
                <p class="dim">"product signal: " <code>(product_val.clone())</code></p>
                <span class="dim">"renders " $(tick.get())</span>
            </div>
        </section>
    })
}

#[page("/galaxy-ops")]
async fn galaxy_ops(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="ops">
                topcoat::runtime::script()
                ops_live()
            </body>
        </html>
    })
}

#[shard("/galaxy/ops")]
async fn ops_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let tick = signal(cx, || 0u64);
    let scenario_id = signal(cx, String::new);
    let term_cmd = signal(cx, || "cargo fmt --all -- --check".to_string());
    let hook_phrase = signal(cx, String::new);
    let hook_source = signal(cx, String::new);
    let hook_id = signal(cx, String::new);
    let settings_json = signal(cx, || "{}".to_string());
    let ticket_id = signal(cx, String::new);
    let ticket_note = signal(cx, String::new);
    let _ = tick.get();
    let scenario_val = scenario_id.get();
    let scenario_bind = expr!(scenario_id.get());
    let term_val = term_cmd.get();
    let term_bind = expr!(term_cmd.get());
    let hook_phrase_val = hook_phrase.get();
    let hook_phrase_bind = expr!(hook_phrase.get());
    let hook_source_val = hook_source.get();
    let hook_source_bind = expr!(hook_source.get());
    let hook_id_val = hook_id.get();
    let hook_id_bind = expr!(hook_id.get());
    let settings_val = settings_json.get();
    let settings_bind = expr!(settings_json.get());
    let ticket_id_val = ticket_id.get();
    let ticket_id_bind = expr!(ticket_id.get());
    let ticket_note_val = ticket_note.get();
    let ticket_note_bind = expr!(ticket_note.get());
    let on_scenario = {
        let scenario_id = scenario_id.clone();
        expr!(move |e: Event| {
            scenario_id.set(e.target.value);
        })
    };
    let on_term = {
        let term_cmd = term_cmd.clone();
        expr!(move |e: Event| {
            term_cmd.set(e.target.value);
        })
    };
    let on_hook_phrase = {
        let hook_phrase = hook_phrase.clone();
        expr!(move |e: Event| {
            hook_phrase.set(e.target.value);
        })
    };
    let on_hook_source = {
        let hook_source = hook_source.clone();
        expr!(move |e: Event| {
            hook_source.set(e.target.value);
        })
    };
    let on_hook_id = {
        let hook_id = hook_id.clone();
        expr!(move |e: Event| {
            hook_id.set(e.target.value);
        })
    };
    let on_settings = {
        let settings_json = settings_json.clone();
        expr!(move |e: Event| {
            settings_json.set(e.target.value);
        })
    };
    let on_ticket_id = {
        let ticket_id = ticket_id.clone();
        expr!(move |e: Event| {
            ticket_id.set(e.target.value);
        })
    };
    let on_ticket_note = {
        let ticket_note = ticket_note.clone();
        expr!(move |e: Event| {
            ticket_note.set(e.target.value);
        })
    };
    let presence_click = expr!(async |_e: Event| {
        ticket_presence().await;
        tick.increment();
    });
    let next_click = expr!(async |_e: Event| {
        ticket_next().await;
        tick.increment();
    });
    let walk_click = expr!(async |_e: Event| {
        ticket_walk().await;
        tick.increment();
    });
    let bench_click = expr!(async |_e: Event| {
        ticket_bench().await;
        tick.increment();
    });
    let ranks_click = expr!(async |_e: Event| {
        ranks_review().await;
        tick.increment();
    });
    let update_click = expr!(async |_e: Event| {
        update_notify().await;
        tick.increment();
    });
    let vision_click = expr!(async |_e: Event| {
        vision_sync().await;
        tick.increment();
    });
    let poll_click = expr!(async |_e: Event| {
        telegram_poll().await;
        tick.increment();
    });
    let walk_scenario_click = {
        let scenario_id = scenario_id.clone();
        expr!(async move |_e: Event| {
            ticket_walk_scenario(scenario_id.get()).await;
            tick.increment();
        })
    };
    let term_run_click = {
        let term_cmd = term_cmd.clone();
        expr!(async move |_e: Event| {
            terminal_run(term_cmd.get()).await;
            tick.increment();
        })
    };
    let hook_click = {
        let hook_phrase = hook_phrase.clone();
        let hook_source = hook_source.clone();
        let hook_id = hook_id.clone();
        expr!(async move |_e: Event| {
            ticket_hook(hook_phrase.get(), hook_id.get(), hook_source.get()).await;
            tick.increment();
        })
    };
    let settings_click = {
        let settings_json = settings_json.clone();
        expr!(async move |_e: Event| {
            settings_save(settings_json.get()).await;
            tick.increment();
        })
    };
    let ticket_claim_click = {
        let ticket_id = ticket_id.clone();
        expr!(async move |_e: Event| {
            ticket_claim(ticket_id.get()).await;
            tick.increment();
        })
    };
    let ticket_done_click = {
        let ticket_id = ticket_id.clone();
        let ticket_note = ticket_note.clone();
        expr!(async move |_e: Event| {
            ticket_done(ticket_id.get(), ticket_note.get()).await;
            tick.increment();
        })
    };
    let ticket_error_click = {
        let ticket_id = ticket_id.clone();
        let ticket_note = ticket_note.clone();
        expr!(async move |_e: Event| {
            ticket_error(ticket_id.get(), ticket_note.get()).await;
            tick.increment();
        })
    };
    let ticket_reclaim_click = {
        let ticket_id = ticket_id.clone();
        expr!(async move |_e: Event| {
            ticket_reclaim(ticket_id.get()).await;
            tick.increment();
        })
    };
    let ticket_reopen_click = {
        let ticket_id = ticket_id.clone();
        expr!(async move |_e: Event| {
            ticket_reopen(ticket_id.get()).await;
            tick.increment();
        })
    };
    Ok(view! {
        <section class="card" data-card="ops" data-group="ops">
            <h2>"Ops " <span class="hint">"guarded Topcoat procedures"</span></h2>
            <div class="body">
                <p>
                    <button type="button" @click=(presence_click)>"presence"</button> " "
                    <button type="button" @click=(next_click)>"next"</button> " "
                    <button type="button" @click=(walk_click)>"walk"</button> " "
                    <button type="button" @click=(bench_click)>"bench"</button>
                </p>
                <p>
                    <button type="button" @click=(ranks_click)>"ranks review"</button> " "
                    <button type="button" @click=(update_click)>"update notify"</button> " "
                    <button type="button" @click=(vision_click)>"vision sync"</button> " "
                    <button type="button" @click=(poll_click)>"telegram poll"</button>
                </p>
                <p>
                    "scenario: " <input type="text" :value=(scenario_bind) @input=(on_scenario) />
                    " " <button type="button" @click=(walk_scenario_click)>"walk scenario"</button>
                </p>
                <p class="dim">"scenario signal: " <code>(scenario_val.clone())</code></p>
                <p>
                    "terminal: " <input type="text" :value=(term_bind) @input=(on_term) />
                    " " <button type="button" @click=(term_run_click)>"run"</button>
                </p>
                <p class="dim">"cmd signal: " <code>(term_val.clone())</code></p>
                <p>
                    "hook phrase: " <input type="text" :value=(hook_phrase_bind) @input=(on_hook_phrase) />
                    " source: " <input type="text" :value=(hook_source_bind) @input=(on_hook_source) />
                    " id: " <input type="text" :value=(hook_id_bind) @input=(on_hook_id) />
                    " " <button type="button" @click=(hook_click)>"hook"</button>
                </p>
                <p class="dim">"hook: " <code>(hook_phrase_val.clone())</code> " / " <code>(hook_source_val.clone())</code> " / " <code>(hook_id_val.clone())</code></p>
                <p>
                    "settings json: " <input type="text" :value=(settings_bind) @input=(on_settings) />
                    " " <button type="button" @click=(settings_click)>"save settings"</button>
                </p>
                <p class="dim">"settings signal: " <code>(settings_val.clone())</code></p>
                <p>
                    "ticket id: " <input type="text" :value=(ticket_id_bind) @input=(on_ticket_id) />
                    " note: " <input type="text" :value=(ticket_note_bind) @input=(on_ticket_note) />
                </p>
                <p>
                    <button type="button" @click=(ticket_claim_click)>"claim"</button> " "
                    <button type="button" @click=(ticket_done_click)>"done"</button> " "
                    <button type="button" @click=(ticket_error_click)>"error"</button> " "
                    <button type="button" @click=(ticket_reclaim_click)>"reclaim"</button> " "
                    <button type="button" @click=(ticket_reopen_click)>"reopen"</button>
                </p>
                <p class="dim">"ticket: " <code>(ticket_id_val.clone())</code> " / " <code>(ticket_note_val.clone())</code></p>
                <span class="dim">"renders " $(tick.get())</span>
            </div>
        </section>
    })
}

#[page("/galaxy-create")]
async fn galaxy_create(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="ops">
                topcoat::runtime::script()
                create_live()
            </body>
        </html>
    })
}

#[shard("/galaxy/create")]
async fn create_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let tick = signal(cx, || 0u64);
    let title = signal(cx, || "RS27 spike ticket".to_string());
    let body = signal(cx, || "created from Topcoat create form".to_string());
    let product = signal(cx, || "gsv".to_string());
    let scenario_id = signal(cx, String::new);
    let _ = tick.get();
    let title_val = title.get();
    let body_val = body.get();
    let product_val = product.get();
    let scenario_val = scenario_id.get();
    let title_bind = expr!(title.get());
    let body_bind = expr!(body.get());
    let product_bind = expr!(product.get());
    let scenario_bind = expr!(scenario_id.get());
    let on_title = {
        let title = title.clone();
        expr!(move |e: Event| {
            title.set(e.target.value);
        })
    };
    let on_body = {
        let body = body.clone();
        expr!(move |e: Event| {
            body.set(e.target.value);
        })
    };
    let on_product = {
        let product = product.clone();
        expr!(move |e: Event| {
            product.set(e.target.value);
        })
    };
    let on_scenario = {
        let scenario_id = scenario_id.clone();
        expr!(move |e: Event| {
            scenario_id.set(e.target.value);
        })
    };
    let create_click = {
        let title = title.clone();
        let body = body.clone();
        let product = product.clone();
        expr!(async move |_e: Event| {
            ticket_create(title.get(), body.get(), product.get()).await;
            tick.increment();
        })
    };
    let from_scenario_click = {
        let scenario_id = scenario_id.clone();
        expr!(async move |_e: Event| {
            ticket_from_scenario(scenario_id.get()).await;
            tick.increment();
        })
    };
    Ok(view! {
        <section class="card" data-card="create" data-group="ops">
            <h2>"Create ticket " <span class="hint">"signal/procedure form (two-way)"</span></h2>
            <div class="body">
                <p>"title: " <code>(title_val.clone())</code></p>
                <p><input type="text" :value=(title_bind) @input=(on_title) /></p>
                <p>"body: " <code>(body_val.clone())</code></p>
                <p><input type="text" :value=(body_bind) @input=(on_body) /></p>
                <p>"product: " <code>(product_val.clone())</code></p>
                <p><input type="text" :value=(product_bind) @input=(on_product) /></p>
                <p><button type="button" @click=(create_click)>"create"</button></p>
                <p class="dim">"inputs update signals; create reads live signals"</p>
                <p>
                    "scenario: " <input type="text" :value=(scenario_bind) @input=(on_scenario) />
                    " " <button type="button" @click=(from_scenario_click)>"create from scenario"</button>
                </p>
                <p class="dim">"scenario signal: " <code>(scenario_val.clone())</code></p>
                <span class="dim">"renders " $(tick.get())</span>
            </div>
        </section>
    })
}

#[page("/galaxy-dashboard")]
async fn galaxy_dashboard(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="all">
                topcoat::runtime::script()
                rss_ticker_live()
                grid_live(group: String::from("all"))
                <main id="grid">
                    ops_live()
                    products_live()
                    tickets_live()
                    create_live()
                </main>
            </body>
        </html>
    })
}

#[page("/galaxy-preview")]
async fn galaxy_preview(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="ops">
                topcoat::runtime::script()
                preview_live()
            </body>
        </html>
    })
}

#[shard("/galaxy/preview")]
async fn preview_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let file = signal(cx, || "src/bin/gsv_server.rs".to_string());
    let tick = signal(cx, || 0u64);
    let _ = tick.get();
    let file_val = file.get();
    let file_bind = expr!(file.get());
    let on_file = {
        let file = file.clone();
        expr!(move |e: Event| {
            file.set(e.target.value);
        })
    };
    let render_click = expr!(|_e: Event| tick.increment());
    let state = try_context::<crate::AppState>(cx).cloned();
    let html = state
        .as_ref()
        .and_then(|s| {
            crate::boxes::preview::resolve(&s.repo_root, &file_val)
                .ok()
                .map(|p| (s.repo_root.clone(), p))
        })
        .and_then(|(_root, p)| crate::boxes::preview::render(&p, &file_val).ok())
        .map(|w| w.html)
        .unwrap_or_else(|| "<span class='dim'>no preview</span>".to_string());
    Ok(view! {
        <section class="card" data-card="preview" data-group="ops">
            <h2>"Box preview " <span class="hint">"server-rendered"</span></h2>
            <div class="body">
                <p>
                    "file: " <input type="text" :value=(file_bind) @input=(on_file) />
                    " " <button type="button" @click=(render_click)>"render"</button>
                </p>
                <p class="dim">"file signal: " <code>(file_val.clone())</code></p>
                <div>(RawHtml(html))</div>
                <span class="dim">"renders " $(tick.get())</span>
            </div>
        </section>
    })
}

fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render_doc_preview_html(wire: &serde_json::Value) -> String {
    if wire.get("ok").and_then(|v| v.as_bool()) != Some(true) {
        let err = wire
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        return format!("<span class='err'>{}</span>", esc_html(err));
    }
    let node = wire.get("node").cloned().unwrap_or_default();
    let id = node.get("id").and_then(|v| v.as_str()).unwrap_or("");
    let label = node.get("label").and_then(|v| v.as_str()).unwrap_or("");
    let layer = node.get("layer").and_then(|v| v.as_str()).unwrap_or("");
    let path = node.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let out_n = wire
        .get("links_out")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let in_n = wire
        .get("links_in")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    format!(
        "<p><b>{}</b> <span class='dim'>{}</span></p><p class='dim'>layer: {} · path: {}</p><p class='dim'>links out: {} · in: {}</p>",
        esc_html(label),
        esc_html(id),
        esc_html(layer),
        esc_html(path),
        out_n,
        in_n
    )
}

/// `?node=` seeds the doc-preview signal (the node-search rows link here).
#[derive(serde::Deserialize)]
struct DocPreviewQuery {
    node: Option<String>,
}

#[page("/galaxy-doc-preview")]
async fn galaxy_doc_preview(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let initial = topcoat::router::parse_query_params::<DocPreviewQuery>(cx)
        .ok()
        .and_then(|q| q.node)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "galaxy_grid".to_string());
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="vision">
                topcoat::runtime::script()
                doc_preview_live(node: initial)
            </body>
        </html>
    })
}

#[shard("/galaxy/doc-preview")]
async fn doc_preview_live(cx: &Cx, node: String) -> topcoat::Result<impl View + '_> {
    let node_id = signal(cx, move || node);
    let tick = signal(cx, || 0u64);
    let _ = tick.get();
    let id_val = node_id.get();
    let id_bind = expr!(node_id.get());
    let on_id = {
        let node_id = node_id.clone();
        expr!(move |e: Event| {
            node_id.set(e.target.value);
        })
    };
    let show_click = expr!(|_e: Event| tick.increment());
    let state = try_context::<crate::AppState>(cx).cloned();
    let html = state
        .as_ref()
        .map(|s| {
            let wire = crate::boxes::vision::wire_doc_preview(&s.repo_root, &s.data_dir, &id_val);
            render_doc_preview_html(&wire)
        })
        .unwrap_or_else(|| "<span class='dim'>no state</span>".to_string());
    Ok(view! {
        <section class="card" data-card="doc-preview" data-group="vision">
            <h2>"Doc Preview " <span class="hint">"server-rendered"</span></h2>
            <div class="body">
                <p>
                    "node id: " <input type="text" :value=(id_bind) @input=(on_id) />
                    " " <button type="button" @click=(show_click)>"show"</button>
                </p>
                <p class="dim">"id signal: " <code>(id_val.clone())</code></p>
                <div>(RawHtml(html))</div>
                <span class="dim">"renders " $(tick.get())</span>
            </div>
        </section>
    })
}

/// Outline style for a layer chip: the active layer is highlighted, the
/// same signal the index's `markMapFilter` sets inline.
fn chip_style(active: &str, id: &str) -> &'static str {
    if active == id {
        "cursor:pointer;outline:1px solid var(--accent)"
    } else {
        "cursor:pointer"
    }
}

#[page("/galaxy-vision-map")]
async fn galaxy_vision_map(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="vision">
                topcoat::runtime::script()
                node_search_live()
            </body>
        </html>
    })
}

/// Batch 37: the vision-map node search and layer filter (the inline
/// `searchVisionNodes` / `toggleMapLayer` pair) run on the server.
#[shard("/galaxy/node-search")]
async fn node_search_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let query = signal(cx, String::new);
    let layer = signal(cx, String::new);
    let tick = signal(cx, || 0u64);
    let _ = tick.get();
    let q_val = query.get();
    let l_val = layer.get();
    let q_bind = expr!(query.get());
    let on_q = {
        let query = query.clone();
        expr!(move |e: Event| {
            query.set(e.target.value);
        })
    };
    let search_click = expr!(|_e: Event| tick.increment());
    let to_all = {
        let layer = layer.clone();
        expr!(move |_e: Event| layer.set("".to_owned()))
    };
    let to_l0 = {
        let layer = layer.clone();
        expr!(move |_e: Event| layer.set("L0".to_owned()))
    };
    let to_l1 = {
        let layer = layer.clone();
        expr!(move |_e: Event| layer.set("L1".to_owned()))
    };
    let to_l2 = {
        let layer = layer.clone();
        expr!(move |_e: Event| layer.set("L2".to_owned()))
    };
    let to_l3 = {
        let layer = layer.clone();
        expr!(move |_e: Event| layer.set("L3".to_owned()))
    };
    let to_l4 = {
        let layer = layer.clone();
        expr!(move |_e: Event| layer.set("L4".to_owned()))
    };
    let to_l5 = {
        let layer = layer.clone();
        expr!(move |_e: Event| layer.set("L5".to_owned()))
    };
    let state = try_context::<crate::AppState>(cx).cloned();
    let layers = state
        .as_ref()
        .and_then(|s| crate::boxes::vision::read_manifest(&s.repo_root).ok())
        .map(|m| m.layers)
        .unwrap_or_default();
    let layer_name = |id: &str| {
        layers
            .iter()
            .find(|l| l.id == id)
            .map(|l| l.name.clone())
            .unwrap_or_else(|| id.to_string())
    };
    let n0 = layer_name("L0");
    let n1 = layer_name("L1");
    let n2 = layer_name("L2");
    let n3 = layer_name("L3");
    let n4 = layer_name("L4");
    let n5 = layer_name("L5");
    // Batch 43: the results table is view! rows, not raw card HTML, so each
    // row can link to the doc-preview page (the inline openSearchNode path).
    let wire = match state.as_ref() {
        Some(s) => crate::boxes::vision::wire_node_search(
            &s.repo_root,
            &s.data_dir,
            &q_val,
            (!l_val.is_empty()).then_some(l_val.as_str()),
        ),
        None => serde_json::json!({ "ok": false }),
    };
    let rows: Vec<(String, String, String, String, String)> = wire
        .get("results")
        .and_then(|r| r.as_array())
        .map(|a| {
            a.iter()
                .map(|r| {
                    (
                        r["id"].as_str().unwrap_or("").to_string(),
                        r["layer"].as_str().unwrap_or("").to_string(),
                        r["label"].as_str().unwrap_or("").to_string(),
                        r["links_out"].as_u64().unwrap_or(0).to_string(),
                        r["links_in"].as_u64().unwrap_or(0).to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let total = wire
        .get("total_matches")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        .to_string();
    let shown = rows.len().to_string();
    Ok(view! {
        <section class="card" data-card="node-search" data-group="vision">
            <h2>"Vision Map " <span class="hint">"server-rendered search"</span></h2>
            <div class="body">
                <div class="vmap">
                    <button type="button" class="vmap-col" style=(chip_style(&l_val, "")) @click=(to_all)>"all"</button>
                    <button type="button" class="vmap-col" style=(chip_style(&l_val, "L0")) @click=(to_l0)>(n0)</button>
                    <button type="button" class="vmap-col" style=(chip_style(&l_val, "L1")) @click=(to_l1)>(n1)</button>
                    <button type="button" class="vmap-col" style=(chip_style(&l_val, "L2")) @click=(to_l2)>(n2)</button>
                    <button type="button" class="vmap-col" style=(chip_style(&l_val, "L3")) @click=(to_l3)>(n3)</button>
                    <button type="button" class="vmap-col" style=(chip_style(&l_val, "L4")) @click=(to_l4)>(n4)</button>
                    <button type="button" class="vmap-col" style=(chip_style(&l_val, "L5")) @click=(to_l5)>(n5)</button>
                </div>
                <p>
                    "search: " <input type="text" placeholder="search nodes (id / label / path)" :value=(q_bind) @input=(on_q) />
                    " " <button type="button" @click=(search_click)>"search"</button>
                </p>
                <p class="dim">"query: " <code>(q_val.clone())</code> " · layer: " <code>(l_val.clone())</code></p>
                <p class="dim">"matches " <kbd>(total)</kbd> " · shown " (shown)</p>
                <table>
                    <tr><th>"id"</th><th>"layer"</th><th>"out"</th><th>"in"</th><th>"label"</th><th>""</th></tr>
                    for r in rows {
                        <tr>
                            <td><kbd>(r.0.clone())</kbd></td>
                            <td>(r.1)</td>
                            <td>(r.3)</td>
                            <td>(r.4)</td>
                            <td class="dim">(r.2)</td>
                            <td><a href=(format!("/galaxy-doc-preview?node={}", r.0))>"open"</a></td>
                        </tr>
                    }
                </table>
                <span class="dim">"renders " $(tick.get())</span>
            </div>
        </section>
    })
}

#[page("/galaxy-sprint-focus")]
async fn galaxy_sprint_focus(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="sprint">
                topcoat::runtime::script()
                sprint_focus_live()
            </body>
        </html>
    })
}

/// Batch 38: the sprint-focus form (`loadSprintFocus` inline JS) runs on the
/// server - the sprint signal regenerates the same SVG the axum route serves.
#[shard("/galaxy/sprint-focus")]
async fn sprint_focus_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let sprint = signal(cx, String::new);
    let tick = signal(cx, || 0u64);
    let _ = tick.get();
    let sprint_val = sprint.get();
    let sprint_bind = expr!(sprint.get());
    let on_sprint = {
        let sprint = sprint.clone();
        expr!(move |e: Event| {
            sprint.set(e.target.value);
        })
    };
    let show_click = expr!(|_e: Event| tick.increment());
    let state = try_context::<crate::AppState>(cx).cloned();
    let svg = state
        .as_ref()
        .map(|s| crate::boxes::vision::sprint_focus_svg(&s.repo_root, &s.data_dir, &sprint_val))
        .unwrap_or_else(|| "<span class='dim'>no state</span>".to_string());
    Ok(view! {
        <section class="card" data-card="sprint-focus" data-group="sprint">
            <h2>"Sprint Focus " <span class="hint">"server-rendered map"</span></h2>
            <div class="body">
                <p>
                    "sprint: " <input type="text" placeholder="sprint id (default: active)" :value=(sprint_bind) @input=(on_sprint) />
                    " " <button type="button" @click=(show_click)>"show focus"</button>
                </p>
                <p class="dim">"sprint signal: " <code>(sprint_val.clone())</code></p>
                <div>(RawHtml(svg))</div>
                <span class="dim">"renders " $(tick.get())</span>
            </div>
        </section>
    })
}

#[page("/galaxy-omni")]
async fn galaxy_omni(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="studio">
                topcoat::runtime::script()
                omni_live()
            </body>
        </html>
    })
}

/// Batch 40: the OmniRouter provider test (`testOmniProvider` inline JS) is a
/// guarded procedure; the card itself renders from the same omni wire.
#[shard("/galaxy/omni")]
async fn omni_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let provider = signal(cx, || "openai".to_string());
    let tick = signal(cx, || 0u64);
    let _ = tick.get();
    let provider_val = provider.get();
    let provider_bind = expr!(provider.get());
    let on_provider = {
        let provider = provider.clone();
        expr!(move |e: Event| {
            provider.set(e.target.value);
        })
    };
    let test_click = {
        let provider = provider.clone();
        expr!(async move |_e: Event| {
            omni_test(provider.get()).await;
            tick.increment();
        })
    };
    let state = try_context::<crate::AppState>(cx).cloned();
    let wire = match &state {
        Some(state) => crate::server::ui_card_wire(state, "omni").await,
        None => None,
    };
    let html = match &wire {
        Some(wire) => crate::boxes::ui::render_card("omni", wire).unwrap_or_default(),
        None => String::new(),
    };
    Ok(view! {
        <section class="card" data-card="omni" data-group="studio">
            <h2>"OmniRouter " <span class="hint">"server-rendered"</span></h2>
            <div class="body">
                <div>(RawHtml(html))</div>
                <p>
                    "provider: " <input type="text" :value=(provider_bind) @input=(on_provider) />
                    " " <button type="button" @click=(test_click)>"test"</button>
                </p>
                <p class="dim">"provider signal: " <code>(provider_val.clone())</code></p>
                <span class="dim">"renders " $(tick.get())</span>
            </div>
        </section>
    })
}

#[page("/galaxy-update")]
async fn galaxy_update(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="ops">
                topcoat::runtime::script()
                update_live()
            </body>
        </html>
    })
}

/// Batch 41: the update card's notify/apply actions (`notifyUpdate` +
/// `doUpdate` inline JS) are procedures; the card renders from its wire.
#[shard("/galaxy/update")]
async fn update_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let tick = signal(cx, || 0u64);
    let _ = tick.get();
    let notify_click = expr!(async |_e: Event| {
        update_notify().await;
        tick.increment();
    });
    let apply_click = expr!(async |_e: Event| {
        update_apply().await;
        tick.increment();
    });
    let state = try_context::<crate::AppState>(cx).cloned();
    let wire = match &state {
        Some(state) => crate::server::ui_card_wire(state, "update").await,
        None => None,
    };
    let html = match &wire {
        Some(wire) => crate::boxes::ui::render_card("update", wire).unwrap_or_default(),
        None => String::new(),
    };
    Ok(view! {
        <section class="card" data-card="update" data-group="ops">
            <h2>"Update " <span class="hint">"server-rendered"</span></h2>
            <div class="body">
                <div>(RawHtml(html))</div>
                <p>
                    <button type="button" @click=(notify_click)>"notify update"</button>
                    " " <button type="button" @click=(apply_click)>"apply update"</button>
                </p>
                <span class="dim">"renders " $(tick.get())</span>
            </div>
        </section>
    })
}

#[page("/galaxy-chrome")]
async fn galaxy_chrome(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="ops">
                topcoat::runtime::script()
                chrome_live()
            </body>
        </html>
    })
}

/// Batch 42: the header chrome controls - the GPU mode cycle and the power
/// menu actions (`cycleGpuMode` + `powerSoft`/`powerReload` inline JS) as
/// signals; the starfield image follows the selected mode on the server.
#[shard("/galaxy/chrome")]
async fn chrome_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let gpu = signal(cx, || "fx".to_string());
    let power_open = signal(cx, || false);
    let tick = signal(cx, || 0u64);
    let _ = tick.get();
    let gpu_val = gpu.get();
    let power_val = power_open.get();
    let gpu_html = crate::boxes::ui::render_card("gpu-mode", &crate::boxes::ui::chrome_gpu_wire())
        .unwrap_or_default();
    let power_html =
        crate::boxes::ui::render_card("power-menu", &crate::boxes::ui::chrome_power_wire())
            .unwrap_or_default();
    let power_class = if power_val {
        "power-menu open"
    } else {
        "power-menu"
    };
    let expanded = power_val.to_string();
    let starfield = format!("/api/vision/starfield.svg?mode={gpu_val}");
    Ok(view! {
        <header class="topcoat-chrome">
            <img id="starfield" src=(starfield) alt="" aria-hidden="true" />
            <span class="badge">"gpu " (gpu_val.clone())</span>
            <button type="button" @click=$(|_e: Event| gpu.set("eco".to_owned()))>"Eco"</button>
            <button type="button" @click=$(|_e: Event| gpu.set("fx".to_owned()))>"FX"</button>
            <button type="button" @click=$(|_e: Event| gpu.set("ms".to_owned()))>"Ms"</button>
            <button type="button" aria-expanded=(expanded) @click=$(|_e: Event| power_open.toggle())>"Power"</button>
            <div class=(power_class) role="menu">
                <button type="button" role="menuitem" @click=$(async |_e: Event| {
                    vision_sync().await;
                    tick.increment();
                })>"Soft sync Vision"</button>
                <button type="button" role="menuitem" @click=$(|_e: Event| tick.increment())>"Reload UI"</button>
            </div>
            <div class="dim">(RawHtml(gpu_html))</div>
            <div class="dim">(RawHtml(power_html))</div>
            <span class="dim">"renders " $(tick.get())</span>
        </header>
    })
}

#[page("/galaxy-header")]
async fn galaxy_header(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group="ops">
                topcoat::runtime::script()
                header_live()
            </body>
        </html>
    })
}

/// Batch 44 + chrome merge (2026-12-21): the header meta line, the vision
/// trail, the update badge and the chrome controls (GPU mode cycle, Power
/// menu, mode-following starfield) render on the server from the same
/// health and vision wires the axum routes use. One header, no separate
/// `topcoat-chrome` row in the shell (owner screenshot parity).
#[shard("/galaxy/header")]
async fn header_live(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let tick = signal(cx, || 0u64);
    let _ = tick.get();
    let auto = signal(cx, || false);
    let auto_val = auto.get();
    let gpu = signal(cx, || "fx".to_string());
    let gpu_val = gpu.get();
    let power_open = signal(cx, || false);
    let power_val = power_open.get();
    let power_class = if power_val {
        "power-menu open"
    } else {
        "power-menu"
    };
    let expanded = power_val.to_string();
    let starfield = format!("/api/vision/starfield.svg?mode={gpu_val}");
    let state = try_context::<crate::AppState>(cx).cloned();
    let (meta, trail, update_style) = match &state {
        Some(s) => {
            let h = crate::server::health(s);
            let v = crate::boxes::vision::wire_summary(&s.repo_root, &s.data_dir);
            let mut meta = format!(
                "{} · gsv v{} · uptime {}s",
                h["name"].as_str().unwrap_or("gsv"),
                h["version"].as_str().unwrap_or(""),
                h["uptime_secs"].as_u64().unwrap_or(0),
            );
            let extra: Vec<&str> = [
                "fingerprint_product",
                "fingerprint_ide",
                "fingerprint_model",
                "fingerprint_actor",
            ]
            .iter()
            .filter_map(|k| h[*k].as_str())
            .collect();
            if !extra.is_empty() {
                meta.push_str(" · ");
                meta.push_str(&extra.join(" · "));
            }
            let trail = format!(
                "rev {} · next {} · {}",
                v["revision"].as_u64().unwrap_or(0),
                v["next_sprint"].as_str().unwrap_or("—"),
                v["git_head"].as_str().unwrap_or(""),
            );
            let update_style = if h["update_available"].as_bool().unwrap_or(false) {
                ""
            } else {
                "display:none"
            };
            (meta, trail, update_style)
        }
        None => ("no state".to_string(), String::new(), "display:none"),
    };
    Ok(view! {
        <header class="topcoat-header">
            <img id="starfield" src=(starfield) alt="" aria-hidden="true" />
            <h1>"Galaxy StarWalker Vision"</h1>
            <span class="meta" role="status" aria-live="polite">(meta)</span>
            <span class="meta" role="status" aria-live="polite">(trail)</span>
            <span id="status" class="badge online" role="status">"online"</span>
            <span class="meta">"loopback"</span>
            <span id="updateBadge" class="badge update" style=(update_style)>"Update"</span>
            <div class="header-actions" id="headerActions" aria-label="Vision controls">
                <span class="type-scale" role="group" aria-label="Text size, default 14">
                    <button type="button" data-action="type-down" aria-label="Smaller text">"A−"</button>
                    <span id="typeSize">"14"</span>
                    <button type="button" data-action="type-up" aria-label="Larger text">"A+"</button>
                </span>
                <a href="/?group=ops#b-about"><button type="button" aria-label="Open About guide">"About"</button></a>
                <span id="gpuModes" class="gpu-modes" role="group" aria-label="GPU mode">
                    <button type="button" class="badge gpu" data-gpu-mode="eco" aria-pressed=((gpu_val == "eco").to_string()) @click=$(|_e: Event| gpu.set("eco".to_owned()))>"Eco"</button>
                    <button type="button" class="badge gpu" data-gpu-mode="fx" aria-pressed=((gpu_val == "fx").to_string()) @click=$(|_e: Event| gpu.set("fx".to_owned()))>"FX"</button>
                    <button type="button" class="badge gpu" data-gpu-mode="ms" aria-pressed=((gpu_val == "ms").to_string()) @click=$(|_e: Event| gpu.set("ms".to_owned()))>"Ms"</button>
                </span>
                <button type="button" class="badge" aria-pressed=(auto_val.to_string()) @click=$(|_e: Event| auto.toggle())>"Auto"</button>
                <button type="button" @click=$(|_e: Event| tick.increment())>"Resync"</button>
                <button type="button" @click=$(async |_e: Event| {
                    update_notify().await;
                    tick.increment();
                })>"notify update"</button>
                <button id="btnPower" class="badge" type="button" aria-haspopup="true" aria-expanded=(expanded) aria-label="Vision power menu" @click=$(|_e: Event| power_open.toggle())>"Power"</button>
                <div id="powerMenu" class=(power_class) role="menu" aria-label="Vision power">
                    <button type="button" role="menuitem" @click=$(async |_e: Event| {
                        vision_sync().await;
                        tick.increment();
                    })>"Soft sync Vision"</button>
                    <button type="button" role="menuitem" @click=$(|_e: Event| tick.increment())>"Reload UI"</button>
                </div>
            </div>
            <span class="dim">"renders " $(tick.get())</span>
        </header>
    })
}

/// The hub root: the assembled Topcoat shell (GSV-UI-4).
#[page("/")]
async fn home(cx: &Cx) -> topcoat::Result<impl View + '_> {
    shell_page(cx).await
}

#[page("/galaxy-shell")]
async fn galaxy_shell(cx: &Cx) -> topcoat::Result<impl View + '_> {
    shell_page(cx).await
}

/// One assembled shell shared by `/` and `/galaxy-shell`: ticker, header,
/// chrome controls and the group-driven grid; `?group=` seeds the group.
async fn shell_page(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let group = group_from_query(cx, "sprint");
    let (head, _) = split_doc(INDEX_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body data-group=(group.clone())>
                topcoat::runtime::script()
                <a class="skip" href="#grid">"Skip to cards"</a>
                <div class="galaxy-backdrop" aria-hidden="true"><img id="galaxyBackdrop" src="/api/vision/galaxy.svg" alt=""></div>
                <div class="nebula" aria-hidden="true"></div>
                rss_ticker_live()
                header_live()
                <div id="panelDock" class="panel-dock" aria-label="Collapsed panels — click to restore"></div>
                grid_live(group: group)
                <div id="toast" role="status" aria-live="polite"></div>
                <div id="gsvTip" role="tooltip"></div>
                <script src="/chrome.js"></script>
            </body>
        </html>
    })
}
