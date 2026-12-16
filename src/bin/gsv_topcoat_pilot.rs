//! E0 Topcoat pilot for the GSV host (feature `topcoat-ui`).
//!
//! Renders one read-only Galaxy page **server-side** on a loopback-only
//! listener: hub metrics are read from the running hub (`127.0.0.1:9999`) and
//! the vision revision from `docs/vision/manifest.json`. The hub listener is
//! never touched and no second public listener is opened.
//!
//! Run: `cargo run -j1 --features topcoat-ui --bin gsv-topcoat-pilot`

use std::future::Future;

use topcoat::{
    context::Cx,
    router::{page, Router},
    view::{view, View},
};

const PILOT_ADDR: &str = "127.0.0.1:38182";
const HUB_METRICS: &str = "http://127.0.0.1:9999/api/sys/metrics";

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    std::env::set_var("HOST", "127.0.0.1");
    std::env::set_var("PORT", "38182");
    println!("gsv topcoat pilot: http://{PILOT_ADDR}/");
    topcoat::start(Router::builder().page(home).build()).await?;
    Ok(())
}

async fn hub_metrics() -> serde_json::Value {
    match reqwest::get(HUB_METRICS).await {
        Ok(resp) => resp.json().await.unwrap_or(serde_json::Value::Null),
        Err(_) => serde_json::Value::Null,
    }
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
