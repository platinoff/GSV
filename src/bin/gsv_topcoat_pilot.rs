//! E0 Topcoat pilot for the GSV host (feature `topcoat-ui`).
//!
//! Serves the shared Topcoat router ([`gsv::topcoat_ui`]) on a loopback-only
//! listener: hub metrics are read from the running hub (`127.0.0.1:9999`) and
//! the vision revision from `docs/vision/manifest.json`. The hub listener is
//! never touched and no second public listener is opened.
//!
//! Run: `cargo run -j1 --features topcoat-ui --bin gsv-topcoat-pilot`

const PILOT_ADDR: &str = "127.0.0.1:38182";

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    std::env::set_var("HOST", "127.0.0.1");
    std::env::set_var("PORT", "38182");
    println!("gsv topcoat pilot: http://{PILOT_ADDR}/");
    topcoat::start(gsv::topcoat_ui::router(None)).await?;
    Ok(())
}
