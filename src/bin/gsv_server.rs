//! `gsv-server` — Galaxy StarWalker Vision binary server.
//!
//! Self-contained Rust bin serving the GSV UI (`/`), REST box API (`/api/*`) and
//! SSE events (`/events`).
//!
//! ```text
//! cargo run --bin gsv-server
//! cargo run --bin gsv-server -- --port 9999
//! cargo run --bin gsv-server -- --repo-root S:/rust/poolAI
//! ```

use std::net::SocketAddr;
use std::path::PathBuf;

use tokio::sync::broadcast;

use gsv::{AppState, DEFAULT_HOST, DEFAULT_PORT, GSV_SERVER_NAME};

/// Band 231: mimalloc global allocator (JSON-heavy box wiring; see
/// `docs/gsv/GSV_FRAMEWORK_REFRESH_PLAN.md` perf shortlist).
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

struct Args {
    host: String,
    port: u16,
    repo_root: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    allow_unauthenticated_lan: bool,
    tls: gsv::server::TlsConfig,
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// Simple CLI parser (no external deps): `--port N`, `--host H`, `--repo-root P`,
/// `--data-dir P`, `--allow-lan`, `--help`.
/// Band 233: `GSV_HOST` env seeds the default host and `GSV_ALLOW_LAN=1` is
/// the env form of `--allow-lan`, so the live supervisor and shell flows can
/// bind the local (LAN) address without editing the launch command.
/// Hub protection (2026-12-18): `--allow-lan-unauthenticated` /
/// `GSV_ALLOW_LAN_UNAUTHENTICATED=1` is the explicit opt-out of the LAN
/// identity guard (default: powerful LAN mutations need `GSV_HUB_TOKEN`).
/// HTTPS: `--tls-cert/--tls-key` PEM off Windows, `--tls-pkcs12` on
/// Windows, `--tls-port` (default 9443); env forms `GSV_TLS_*`.
fn parse_args() -> Args {
    let mut host = std::env::var("GSV_HOST").unwrap_or_else(|_| DEFAULT_HOST.to_string());
    let mut port = DEFAULT_PORT;
    let mut repo_root = None;
    let mut data_dir = None;
    let mut allow_lan = std::env::var("GSV_ALLOW_LAN").is_ok_and(|v| v == "1");
    let mut allow_unauthenticated_lan =
        std::env::var("GSV_ALLOW_LAN_UNAUTHENTICATED").is_ok_and(|v| v == "1");
    let mut tls = gsv::server::TlsConfig {
        cert: env_path("GSV_TLS_CERT"),
        key: env_path("GSV_TLS_KEY"),
        pkcs12: env_path("GSV_TLS_PKCS12"),
        pkcs12_password: std::env::var("GSV_TLS_PKCS12_PASSWORD").ok(),
        port: std::env::var("GSV_TLS_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(gsv::server::tls::DEFAULT_TLS_PORT),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => {
                port = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(DEFAULT_PORT)
            }
            "--host" => host = args.next().unwrap_or_else(|| DEFAULT_HOST.to_string()),
            "--repo-root" => repo_root = args.next().map(PathBuf::from),
            "--data-dir" => data_dir = args.next().map(PathBuf::from),
            "--allow-lan" => allow_lan = true,
            "--allow-lan-unauthenticated" => allow_unauthenticated_lan = true,
            "--tls-cert" => tls.cert = args.next().map(PathBuf::from),
            "--tls-key" => tls.key = args.next().map(PathBuf::from),
            "--tls-pkcs12" => tls.pkcs12 = args.next().map(PathBuf::from),
            "--tls-port" => {
                tls.port = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(gsv::server::tls::DEFAULT_TLS_PORT)
            }
            "--help" | "-h" => {
                println!(
                    "Usage: gsv-server [--host H] [--port N] [--repo-root P] [--data-dir P] [--allow-lan] [--allow-lan-unauthenticated] [--tls-cert P --tls-key P | --tls-pkcs12 P] [--tls-port N]"
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }
    if let Err(e) = gsv::security::ensure_bind_host(&host, allow_lan) {
        eprintln!("{e}");
        std::process::exit(1);
    }
    Args {
        host,
        port,
        repo_root,
        data_dir,
        allow_unauthenticated_lan,
        tls,
    }
}

/// Prepend cargo + MSYS2 bins so a Hidden/watchdog start still finds git/bash.
fn prepend_tool_path() {
    let mut prefix = Vec::new();
    if let Some(home) = std::env::var_os("USERPROFILE") {
        prefix.push(std::path::PathBuf::from(home).join(".cargo").join("bin"));
    }
    prefix.push(std::path::PathBuf::from(r"C:\msys64\ucrt64\bin"));
    prefix.push(std::path::PathBuf::from(r"C:\msys64\usr\bin"));
    let old = std::env::var_os("PATH").unwrap_or_default();
    let rest = std::env::split_paths(&old);
    if let Ok(joined) = std::env::join_paths(prefix.into_iter().chain(rest)) {
        std::env::set_var("PATH", joined);
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    prepend_tool_path();
    let _log_guard = gsv::log::init_logging();

    let Args {
        host,
        port,
        repo_root,
        data_dir,
        allow_unauthenticated_lan,
        tls,
    } = parse_args();
    // Band 233: a wildcard or LAN bind opens the POST origin gate to private
    // LAN origins so phone / VM / edge UIs can mutate (loopback stays strict).
    let lan_bind = !gsv::security::is_loopback_host(&host);
    gsv::security::set_lan_mode(lan_bind);
    // Identity guard: hub token from env only (never persisted/echoed).
    gsv::security::set_hub_token(std::env::var(gsv::security::HUB_TOKEN_ENV).ok());
    gsv::security::set_allow_unauthenticated_lan(allow_unauthenticated_lan);
    if lan_bind && allow_unauthenticated_lan {
        tracing::warn!(
            "LAN bind WITHOUT identity guard (--allow-lan-unauthenticated):              every LAN client can call powerful routes (terminal, settings,              toolchain, update). Trusted LAN only; never port-forward :{port}."
        );
    } else if lan_bind && !gsv::security::hub_token_set() {
        tracing::warn!(
            "LAN bind with identity guard and no GSV_HUB_TOKEN: powerful/mutating              routes are loopback-only (LAN gets 403), reads + phone cluster lane              stay open. Set GSV_HUB_TOKEN to authorize LAN API clients."
        );
    }
    // HTTPS listener config is validated before anything spawns: a
    // configured-but-broken certificate fails the start loudly.
    let tls_acceptor = match tls.validate() {
        Ok(true) => match gsv::server::HubTlsAcceptor::load(&tls) {
            Ok(a) => Some(a),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        Ok(false) => None,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let (tx, _rx) = broadcast::channel(256);
    let state = AppState::new(repo_root.clone(), data_dir.clone(), tx);

    gsv::boxes::telegram::enable_live_api();
    gsv::boxes::github::enable_live_api();
    gsv::boxes::github::spawn_refresh_loop((*state.repo_root).clone(), state.version.to_string());
    gsv::boxes::telegram::spawn_poll_loop(
        (*state.repo_root).clone(),
        (*state.data_dir).clone(),
        state.ticket_presence.clone(),
    );
    gsv::boxes::grid::spawn_grid_loop(std::sync::Arc::clone(&state.grid), state.events.clone());
    // #C.1 gated intel cadence tick — no-op unless GSV_RUSTSEC_TICK=1 (offline-first).
    gsv::boxes::rust_intel::spawn_tick((*state.repo_root).clone(), (*state.data_dir).clone());

    let addr: SocketAddr = format!("{host}:{port}").parse()?;
    let app = gsv::server::router(state.clone());
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(
        name = GSV_SERVER_NAME,
        version = %*state.version,
        %addr,
        repo_root = %state.repo_root.display(),
        data_dir = %state.data_dir.display(),
        "gsv-server listening"
    );

    // Emit an initial SSE event on startup.
    let _ = state.events.send(format!(
        "event: ready\ndata: {{\"version\":\"{}\",\"addr\":\"{addr}\"}}",
        state.version.as_ref()
    ));

    if let Some(acceptor) = tls_acceptor {
        let tls_addr: SocketAddr = format!("{host}:{}", tls.port).parse()?;
        let tls_listener = tokio::net::TcpListener::bind(tls_addr).await?;
        tracing::info!(
            %tls_addr,
            "gsv-server HTTPS listening (phone WebGPU secure context: https://<lan-addr>:{}/wgpu)",
            tls.port
        );
        let tls_app = app.clone();
        let tls_data_dir = state.data_dir.clone();
        tokio::spawn(async move {
            if let Err(e) =
                gsv::server::serve_tls(tls_listener, tls_app, tls_data_dir, acceptor).await
            {
                tracing::error!(error = %e, "hub HTTPS listener stopped");
            }
        });
    }

    gsv::server::serve(listener, app, state.data_dir.clone()).await?;
    Ok(())
}
