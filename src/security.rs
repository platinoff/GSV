//! Local-bind, mutate, and HTTP response guards for `gsv-server`.
//!
//! Default listen is loopback (`127.0.0.1`). Mutating POSTs from a non-local
//! `Origin` or `Sec-Fetch-Site: cross-site` are rejected. With LAN mode on
//! (server bound beyond loopback, band 233) the machine's own local address
//! and private-LAN origins are accepted too. Data files are an allowlist of
//! basenames under `data_dir`. Responses carry CSP / nosniff / frame-deny
//! headers; POST bodies are capped at [`MAX_BODY_BYTES`].
//!
//! Identity guard (2026-12-18 hub-protection band): origin headers are
//! spoofable by any non-browser LAN client, so powerful/mutating routes
//! additionally check the TCP peer. A peer on this machine (loopback or the
//! machine's own local address — the watchdog probes via the LAN address)
//! keeps the owner's loopback scenario unchanged. Any other peer must
//! present the hub token (`GSV_HUB_TOKEN` env, header `x-gsv-hub-token` or
//! `Authorization: Bearer`); with no token configured such routes fail
//! closed from the LAN unless the owner explicitly opted into
//! `--allow-lan-unauthenticated`. Read routes and the phone cluster lane
//! (peer join/poll/result, telemetry) stay LAN-open by design — cluster
//! results are golden-x verified on the hub, reads are redacted wires.

use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// JSON snapshots served from `GET /data/{file}` (aliases map onto these).
/// Secrets (`omni.toml`, `gsv_settings.json`) are not on this list.
pub const DATA_FILES: &[&str] = &[
    "gsv_tracker.json",
    "gsv_sli.json",
    "gsv_toolchain.json",
    "gsv_manifest.json",
    "gsv_feed.json",
    "gsv_extensions.json",
    "gsv_speed_index.json",
    "gsv_rust_diagnostics.json",
    "gsv_usage.json",
    "rust_ratio.json",
];

/// Loopback hosts the server binds to by default.
pub fn is_loopback_host(host: &str) -> bool {
    let h = host
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim();
    h.eq_ignore_ascii_case("localhost") || h == "127.0.0.1" || h == "::1" || h == "localhost."
}

/// LAN origin mode (band 233): set once by the server when it binds beyond
/// loopback so phone / VM / edge-host UIs can mutate over the local network.
static LAN_MODE: AtomicBool = AtomicBool::new(false);

/// Open (or close) LAN origin acceptance for the POST gate.
pub fn set_lan_mode(on: bool) {
    LAN_MODE.store(on, Ordering::Relaxed);
}

/// Whether the POST gate currently accepts private-LAN origins.
pub fn lan_mode() -> bool {
    LAN_MODE.load(Ordering::Relaxed)
}

/// RFC1919-style private ranges: 10/8, 172.16/12, 192.168/16, link-local
/// 169.254/16, IPv6 ULA fc00::/7 and link-local fe80::/10.
pub fn is_private_lan_host(host: &str) -> bool {
    let h = host
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim();
    match h.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => {
            let o = v4.octets();
            o[0] == 10
                || (o[0] == 172 && (16..=31).contains(&o[1]))
                || (o[0] == 192 && o[1] == 168)
                || (o[0] == 169 && o[1] == 254)
        }
        Ok(IpAddr::V6(v6)) => {
            let s = v6.segments()[0];
            s & 0xfe00 == 0xfc00 || s & 0xffc0 == 0xfe80
        }
        Err(_) => false,
    }
}

/// Host is this machine over LAN mode: its resolved local address or a
/// private-LAN range (band 233 — local address, not `127.0.0.1`, for all
/// services so VM / phone / edge peers can reach it).
pub fn is_local_origin_host(host: &str) -> bool {
    if is_loopback_host(host) {
        return true;
    }
    if !lan_mode() {
        return false;
    }
    let h = host
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim();
    h == crate::net::local_addr() || is_private_lan_host(h)
}

/// Refuse non-loopback `--host` unless `--allow-lan` was passed.
pub fn ensure_bind_host(host: &str, allow_lan: bool) -> Result<(), String> {
    if allow_lan || is_loopback_host(host) {
        Ok(())
    } else {
        Err(format!(
            "refusing to bind {host}: pass --allow-lan to listen beyond loopback"
        ))
    }
}

/// Host of an `Origin` header (`http://127.0.0.1:9999` → `127.0.0.1`).
pub fn host_from_origin(origin: &str) -> Option<&str> {
    let rest = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))?;
    if let Some(rest) = rest.strip_prefix('[') {
        return rest.split(']').next();
    }
    rest.split([':', '/']).next()
}

/// True when `Origin` points at loopback (same-machine UI).
pub fn origin_is_loopback(origin: &str) -> bool {
    host_from_origin(origin)
        .map(is_loopback_host)
        .unwrap_or(false)
}

/// True when `Origin` points at this machine: loopback always, plus (LAN
/// mode) the resolved local address or any private-LAN host (band 233).
pub fn origin_is_local(origin: &str) -> bool {
    host_from_origin(origin)
        .map(is_local_origin_host)
        .unwrap_or(false)
}

/// Access transport class of a request `Host` value (band 235 PH-S2990):
/// `"loopback"` (on-box), `"lan"` (own address / private range), or
/// `"tunnel"` (everything else — ngrok domains, unknown hosts; fail-closed
/// to view-only semantics). Server mutations are still gated by
/// [`gate_post`]; this classification only informs the UI and poll economy.
pub fn transport_mode(host: Option<&str>) -> &'static str {
    let Some(h) = host.map(|h| h.trim()).filter(|h| !h.is_empty()) else {
        return "tunnel";
    };
    let without_port = match h.strip_prefix('[') {
        // "[::1]:9999" — bracketed IPv6 authority.
        Some(rest) => rest.split(']').next().unwrap_or(rest),
        // "host:8091" has exactly one colon; "::1" (bare IPv6) has more.
        None if h.matches(':').count() == 1 => h.split(':').next().unwrap_or(h),
        None => h,
    };
    let bare = without_port.trim_end_matches('.');
    if is_loopback_host(bare) {
        "loopback"
    } else if bare == crate::net::local_addr() || is_private_lan_host(bare) {
        "lan"
    } else {
        "tunnel"
    }
}

/// Gate for POST handlers: missing site/origin (curl, tests) is allowed;
/// browser cross-site or a foreign Origin is not. In LAN mode the machine's
/// own local address and private-LAN origins pass the gate.
pub fn gate_post(sec_fetch_site: Option<&str>, origin: Option<&str>) -> Result<(), String> {
    if let Some(site) = sec_fetch_site {
        if site.eq_ignore_ascii_case("cross-site") {
            return Err("cross-site POST rejected".to_string());
        }
    }
    if let Some(origin) = origin {
        if !origin_is_local(origin) {
            return Err("non-local origin rejected".to_string());
        }
    }
    Ok(())
}

/// Env carrying the hub identity token (never persisted, never echoed).
pub const HUB_TOKEN_ENV: &str = "GSV_HUB_TOKEN";
/// Header alias for the hub token (also `Authorization: Bearer`).
pub const HUB_TOKEN_HEADER: &str = "x-gsv-hub-token";

/// Phone cluster lane + browser error beacon: LAN-open mutating routes.
/// Everything else that mutates is powerful (terminal, toolchain, settings,
/// omni, update, vision control, tickets, MCP, Topcoat procedures, …).
/// `/api/edge/*` carries its own per-call edge token, so it is exempt here.
const LAN_OPEN_MUTATIONS: &[&str] = &[
    "/api/wgpu/peer/join",
    "/api/wgpu/task/poll",
    "/api/wgpu/task/result",
    "/api/wgpu/report",
    "/api/wgpu/telemetry",
    "/api/wgpu/console",
    "/api/ui/error",
];

/// True when `method` + `path` mutates hub state outside the LAN-open
/// cluster lane, i.e. a non-self peer must prove identity for it.
pub fn requires_hub_token(method: &str, path: &str) -> bool {
    let m = method.trim().to_ascii_uppercase();
    if m == "GET" || m == "HEAD" || m == "OPTIONS" {
        return false;
    }
    if LAN_OPEN_MUTATIONS.contains(&path) {
        return false;
    }
    if path == "/api/edge" || path.starts_with("/api/edge/") {
        return false;
    }
    true
}

/// True when the TCP peer is this machine: loopback, or the machine's own
/// local (LAN) address — a connection sourced from our own address cannot
/// be a LAN neighbour, and the watchdog/update flow probes that way.
pub fn peer_is_self(peer: IpAddr) -> bool {
    if peer.is_loopback() {
        return true;
    }
    crate::net::local_addr()
        .parse::<IpAddr>()
        .map(|own| own == peer)
        .unwrap_or(false)
}

/// Constant-time equality for equal-length secrets. Length mismatch is false.
fn token_eq(a: &str, b: &str) -> bool {
    let aa = a.as_bytes();
    let bb = b.as_bytes();
    if aa.len() != bb.len() || aa.is_empty() {
        return false;
    }
    aa.iter().zip(bb).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// `x-gsv-hub-token` or `Authorization: Bearer` presentation.
pub fn presented_hub_token(authorization: Option<&str>, header: Option<&str>) -> String {
    if let Some(h) = header.map(str::trim).filter(|s| !s.is_empty()) {
        return h.to_string();
    }
    let Some(auth) = authorization.map(str::trim).filter(|s| !s.is_empty()) else {
        return String::new();
    };
    auth.strip_prefix("Bearer ")
        .or_else(|| auth.strip_prefix("bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("")
        .to_string()
}

/// Identity gate for one request. `peer: None` means in-process only
/// (contract tests calling the router directly); the network serve loop
/// always stamps the real peer. Errors carry `(status, message)` and never
/// a secret.
pub fn gate_identity(
    peer: Option<IpAddr>,
    method: &str,
    path: &str,
    presented: &str,
    expected: Option<&str>,
    allow_unauthenticated_lan: bool,
) -> Result<(), (u16, String)> {
    if !requires_hub_token(method, path) {
        return Ok(());
    }
    match peer {
        None => return Ok(()),
        Some(ip) if peer_is_self(ip) => return Ok(()),
        Some(_) => {}
    }
    if let Some(expected) = expected.map(str::trim).filter(|s| !s.is_empty()) {
        if token_eq(presented, expected) {
            return Ok(());
        }
        return Err((401, "hub token required for LAN mutation".to_string()));
    }
    if allow_unauthenticated_lan {
        return Ok(());
    }
    Err((
        403,
        "LAN mutation denied: set GSV_HUB_TOKEN or pass --allow-lan-unauthenticated".to_string(),
    ))
}

fn hub_token_cell() -> &'static Mutex<Option<String>> {
    static CELL: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(None))
}

/// Install (or clear) the hub token for this process. Set once at startup
/// from [`HUB_TOKEN_ENV`]; tests may set/clear around a scenario.
pub fn set_hub_token(token: Option<String>) {
    let clean = token
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());
    *hub_token_cell().lock().unwrap_or_else(|e| e.into_inner()) = clean;
}

/// Whether a hub token is configured (never the value).
pub fn hub_token_set() -> bool {
    hub_token_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_some()
}

static ALLOW_UNAUTHENTICATED_LAN: AtomicBool = AtomicBool::new(false);

/// Explicit owner opt-in restoring pre-guard LAN behaviour (loud at start).
pub fn set_allow_unauthenticated_lan(on: bool) {
    ALLOW_UNAUTHENTICATED_LAN.store(on, Ordering::Relaxed);
}

/// Whether the unauthenticated-LAN opt-in is active.
pub fn allow_unauthenticated_lan() -> bool {
    ALLOW_UNAUTHENTICATED_LAN.load(Ordering::Relaxed)
}

/// [`gate_identity`] against the process-wide guard configuration.
pub fn gate_identity_live(
    peer: Option<IpAddr>,
    method: &str,
    path: &str,
    presented: &str,
) -> Result<(), (u16, String)> {
    let expected = hub_token_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    gate_identity(
        peer,
        method,
        path,
        presented,
        expected.as_deref(),
        allow_unauthenticated_lan(),
    )
}

/// Redacted guard status for the health wire (`token_set`, never the value).
pub fn hub_guard_wire() -> serde_json::Value {
    serde_json::json!({
        "lan_mode": lan_mode(),
        "token_set": hub_token_set(),
        "unauthenticated_lan": allow_unauthenticated_lan(),
        "header": HUB_TOKEN_HEADER,
    })
}

/// Map a `/data/{file}` segment onto an allowlisted basename under `data_dir`.
pub fn data_file_name(file: &str) -> Result<String, String> {
    if file.is_empty()
        || file.contains("..")
        || file.contains('/')
        || file.contains('\\')
        || file.contains(':')
        || file.contains('\0')
    {
        return Err("illegal data file name".to_string());
    }
    let mapped = match file {
        "sprints.json" | "gsv_history.json" => "gsv_tracker.json",
        other => other,
    };
    if !DATA_FILES.contains(&mapped) {
        return Err(format!("unknown data file: {mapped}"));
    }
    Ok(mapped.to_string())
}

/// Hard cap for POST bodies (terminal / omni / toolchain). Missing
/// `Content-Length` is allowed; the axum `DefaultBodyLimit` layer still
/// enforces this while the body is read.
pub const MAX_BODY_BYTES: usize = 256 * 1024;

/// Content-Security-Policy for the embedded UI (inline script/style stay
/// `'unsafe-inline'` until the glue is external files). `wasm-unsafe-eval`
/// lets the /wgpu mesh page instantiate the hub-served `mesh-wasm.wasm`
/// SIMD128 kernels. `'unsafe-eval'` is required by the Topcoat runtime:
/// it compiles the server-generated `@click` handler expressions with
/// `new Function`, and without it every Topcoat handler on the shell dies
/// with "Failed to compile event @click" (SubQ Windows check, 2026-12-19).
/// Scripts still only load from `'self'`.
pub const CSP: &str = concat!(
    "default-src 'self'; ",
    "script-src 'self' 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'; ",
    "worker-src 'self'; ",
    "style-src 'self' 'unsafe-inline'; ",
    "img-src 'self' data:; ",
    "connect-src 'self'; ",
    "font-src 'self'; ",
    "object-src 'none'; ",
    "base-uri 'self'; ",
    "form-action 'self'; ",
    "frame-ancestors 'none'"
);

/// Response header pairs (lowercase names for HTTP/2 `HeaderName::from_static`).
pub const SECURITY_HEADERS: &[(&str, &str)] = &[
    ("content-security-policy", CSP),
    ("x-content-type-options", "nosniff"),
    ("x-frame-options", "DENY"),
    ("referrer-policy", "no-referrer"),
    (
        "permissions-policy",
        "camera=(), microphone=(), geolocation=()",
    ),
    ("cross-origin-opener-policy", "same-origin"),
    ("cross-origin-resource-policy", "same-origin"),
    ("cache-control", "no-store"),
];

/// Reject POST bodies that advertise a `Content-Length` over [`MAX_BODY_BYTES`].
pub fn gate_content_length(content_length: Option<u64>) -> Result<(), String> {
    gate_content_length_bytes(content_length, MAX_BODY_BYTES as u64)
}

/// Like [`gate_content_length`] but with an explicit bound (used for the
/// mesh-weight-chunk carve-out in [`crate::server::security_gate`]).
pub fn gate_content_length_bytes(
    content_length: Option<u64>,
    max_bytes: u64,
) -> Result<(), String> {
    match content_length {
        Some(n) if n > max_bytes => Err("request body too large".to_string()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_hosts_are_recognized() {
        assert!(is_loopback_host("127.0.0.1"));
        assert!(is_loopback_host("localhost"));
        assert!(is_loopback_host("LOCALHOST"));
        assert!(is_loopback_host("::1"));
        assert!(is_loopback_host("[::1]"));
        assert!(!is_loopback_host("0.0.0.0"));
        assert!(!is_loopback_host("192.168.1.10"));
    }

    #[test]
    fn bind_requires_allow_lan_off_loopback() {
        assert!(ensure_bind_host("127.0.0.1", false).is_ok());
        assert!(ensure_bind_host("0.0.0.0", false).is_err());
        assert!(ensure_bind_host("0.0.0.0", true).is_ok());
    }

    #[test]
    fn origin_loopback_from_live_ui() {
        assert!(origin_is_loopback("http://127.0.0.1:9999"));
        assert!(origin_is_loopback("http://localhost:9999/"));
        assert!(origin_is_loopback("http://[::1]:9999"));
        assert!(!origin_is_loopback("https://example.com"));
        assert!(!origin_is_loopback("http://192.168.0.2:9999"));
    }

    #[test]
    fn gate_post_allows_local_and_missing() {
        assert!(gate_post(None, None).is_ok());
        assert!(gate_post(Some("same-origin"), Some("http://127.0.0.1:9999")).is_ok());
        assert!(gate_post(Some("cross-site"), None).is_err());
        assert!(gate_post(None, Some("https://example.com")).is_err());
    }

    #[test]
    fn lan_mode_opens_own_private_origins_and_closes_cleanly() {
        assert!(gate_post(Some("same-origin"), Some("http://192.168.2.238:9999")).is_err());
        set_lan_mode(true);
        assert!(lan_mode());
        assert!(is_private_lan_host("10.1.2.3"));
        assert!(is_private_lan_host("172.16.0.1"));
        assert!(is_private_lan_host("172.31.255.255"));
        assert!(!is_private_lan_host("172.32.0.1"));
        assert!(is_private_lan_host("192.168.56.1"));
        assert!(is_private_lan_host("169.254.1.1"));
        assert!(is_private_lan_host("fd12:3456::78"));
        assert!(is_private_lan_host("fe80::1"));
        assert!(!is_private_lan_host("8.8.8.8"));
        assert!(!is_private_lan_host("example.com"));
        assert!(origin_is_local("http://192.168.2.238:9999"));
        assert!(gate_post(Some("same-origin"), Some("http://192.168.2.238:9999")).is_ok());
        assert!(gate_post(Some("same-origin"), Some("http://[fd12:3456::78]:9999")).is_ok());
        // Internet origins stay rejected even in LAN mode; loopback always ok.
        assert!(gate_post(Some("same-origin"), Some("https://example.com")).is_err());
        assert!(gate_post(Some("same-origin"), Some("http://127.0.0.1:9999")).is_ok());
        set_lan_mode(false);
        assert!(gate_post(Some("same-origin"), Some("http://192.168.2.238:9999")).is_err());
    }

    #[test]
    fn data_file_allowlist_and_aliases() {
        assert_eq!(
            data_file_name("gsv_tracker.json").unwrap(),
            "gsv_tracker.json"
        );
        assert_eq!(data_file_name("sprints.json").unwrap(), "gsv_tracker.json");
        assert!(data_file_name("..").is_err());
        assert!(data_file_name("foo.json").is_err());
        assert!(data_file_name("gsv_tracker.json/../x").is_err());
        assert!(data_file_name("omni.toml").is_err());
    }

    #[test]
    fn security_headers_cover_csp_nosniff_and_no_store() {
        let names: Vec<&str> = SECURITY_HEADERS.iter().map(|(n, _)| *n).collect();
        assert!(names.contains(&"content-security-policy"));
        assert!(names.contains(&"x-content-type-options"));
        assert!(names.contains(&"x-frame-options"));
        assert!(names.contains(&"cache-control"));
        assert!(CSP.contains("frame-ancestors 'none'"));
        assert!(CSP.contains("default-src 'self'"));
        let nosniff = SECURITY_HEADERS
            .iter()
            .find(|(n, _)| *n == "x-content-type-options")
            .map(|(_, v)| *v);
        assert_eq!(nosniff, Some("nosniff"));
        let cache = SECURITY_HEADERS
            .iter()
            .find(|(n, _)| *n == "cache-control")
            .map(|(_, v)| *v);
        assert_eq!(cache, Some("no-store"));
    }

    #[test]
    fn transport_mode_classes_loopback_lan_and_tunnel() {
        assert_eq!(transport_mode(Some("127.0.0.1:9999")), "loopback");
        assert_eq!(transport_mode(Some("localhost")), "loopback");
        assert_eq!(transport_mode(Some("[::1]:9999")), "loopback");
        assert_eq!(transport_mode(Some("::1")), "loopback");
        assert_eq!(transport_mode(Some("192.168.2.238:9999")), "lan");
        assert_eq!(transport_mode(Some("10.1.2.3")), "lan");
        assert_eq!(transport_mode(Some("[fd12::3456]")), "lan");
        assert_eq!(
            transport_mode(Some("atonable-alibi-unwilling.ngrok-free.app")),
            "tunnel"
        );
        assert_eq!(transport_mode(Some("example.com:443")), "tunnel");
        assert_eq!(transport_mode(None), "tunnel", "missing host fails closed");
        assert_eq!(transport_mode(Some("  ")), "tunnel");
        // The resolved local address is lan-class whenever it is not loopback
        // (loopback wins by the explicit rule above; under the test harness
        // local_addr() is 127.0.0.1, so assert the non-loopback form).
        let local = crate::net::local_addr();
        let want = if is_loopback_host(&local) {
            "loopback"
        } else {
            "lan"
        };
        assert_eq!(transport_mode(Some(&local)), want);
    }

    #[test]
    fn hub_token_route_classes_cover_powerful_and_cluster_lane() {
        for path in [
            "/api/terminal",
            "/api/settings",
            "/api/toolchain/build",
            "/api/toolchain/clean",
            "/api/update/apply",
            "/api/vision/shutdown",
            "/api/vision/restart",
            "/api/omni/config",
            "/api/omni/v1/chat/completions",
            "/api/products/open",
            "/api/tickets/claim",
            "/api/telegram/poll",
            "/api/wgpu/task/enqueue",
            "/api/wgpu/weights/chunk",
            "/api/wgpu/weights/register_tensor",
            "/mcp",
            "/api/topcoat/tickets/claim",
        ] {
            assert!(requires_hub_token("POST", path), "{path}");
        }
        assert!(requires_hub_token("DELETE", "/api/grid/waitlist/p1"));
        assert!(requires_hub_token("DELETE", "/mcp"));
        for path in [
            "/api/wgpu/peer/join",
            "/api/wgpu/task/poll",
            "/api/wgpu/task/result",
            "/api/wgpu/report",
            "/api/wgpu/telemetry",
            "/api/wgpu/console",
            "/api/ui/error",
            "/api/edge/grid/jobs",
        ] {
            assert!(!requires_hub_token("POST", path), "{path}");
        }
        assert!(!requires_hub_token("GET", "/api/settings"));
        assert!(!requires_hub_token("GET", "/api/terminal"));
    }

    #[test]
    fn identity_gate_matrix_self_lan_token_and_opt_in() {
        let lan: IpAddr = "192.168.1.50".parse().unwrap();
        let own: IpAddr = "127.0.0.1".parse().unwrap();
        // Owner loopback scenario unchanged, token or not.
        assert!(gate_identity(Some(own), "POST", "/api/terminal", "", None, false).is_ok());
        assert!(gate_identity(None, "POST", "/api/terminal", "", None, false).is_ok());
        // Cluster lane + reads stay open from the LAN.
        assert!(gate_identity(Some(lan), "POST", "/api/wgpu/task/poll", "", None, false).is_ok());
        assert!(gate_identity(Some(lan), "GET", "/api/health", "", None, false).is_ok());
        // No token configured: powerful LAN mutation fails closed.
        let (status, msg) =
            gate_identity(Some(lan), "POST", "/api/terminal", "", None, false).unwrap_err();
        assert_eq!(status, 403);
        assert!(msg.contains("GSV_HUB_TOKEN"), "{msg}");
        // Explicit opt-in restores the old behaviour.
        assert!(gate_identity(Some(lan), "POST", "/api/terminal", "", None, true).is_ok());
        // Token configured: only the exact token passes, opt-in no longer
        // bypasses it.
        assert_eq!(
            gate_identity(Some(lan), "POST", "/mcp", "", Some("s3cret"), true)
                .unwrap_err()
                .0,
            401
        );
        assert_eq!(
            gate_identity(Some(lan), "POST", "/mcp", "wrong!", Some("s3cret"), false)
                .unwrap_err()
                .0,
            401
        );
        assert!(gate_identity(Some(lan), "POST", "/mcp", "s3cret", Some("s3cret"), false).is_ok());
        // Presentation parsing: header wins, Bearer fallback.
        assert_eq!(presented_hub_token(Some("Bearer abc"), None), "abc");
        assert_eq!(
            presented_hub_token(Some("Bearer abc"), Some(" xyz ")),
            "xyz"
        );
        assert_eq!(presented_hub_token(Some("Basic abc"), None), "");
        assert_eq!(presented_hub_token(None, None), "");
    }

    #[test]
    fn content_length_gate_caps_at_max_body_bytes() {
        assert!(gate_content_length(None).is_ok());
        assert!(gate_content_length(Some(0)).is_ok());
        assert!(gate_content_length(Some(MAX_BODY_BYTES as u64)).is_ok());
        assert!(gate_content_length(Some(MAX_BODY_BYTES as u64 + 1)).is_err());
    }
}
