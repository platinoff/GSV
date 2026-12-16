//! Topcoat UI for the GSV hub (feature `topcoat-ui`, default off).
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

use std::future::Future;

use topcoat::{
    context::Cx,
    router::{page, Router},
    view::{component, view, NodeViewParts, PartsWriter, View},
};

const HUB_METRICS: &str = "http://127.0.0.1:9999/api/sys/metrics";
/// The real Galaxy UI, served verbatim for the parity pages.
const INDEX_HTML: &str = include_str!("../ui/index.html");

/// Shared Topcoat router: the hub fallback and the pilot bin both use it.
///
/// `/` is registered for the pilot; in the hub the axum `/` route wins and
/// the fallback never sees it (the precedence is covered by a contract test).
pub fn router() -> Router {
    Router::builder()
        .page(home)
        .page(galaxy)
        .page(galaxy2)
        .build()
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

#[page("/")]
async fn home(cx: &Cx) -> topcoat::Result<impl View + '_> {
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
                    <dt>"Vision revision"</dt><dd>(rev)</dd>
                </dl>
                <p class="muted">"Rendered on the server; no client JavaScript."</p>
            </body>
        </html>
    })
}
