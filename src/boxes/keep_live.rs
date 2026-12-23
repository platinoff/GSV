//! Keep-live health aggregation — GSV + Telenetis + llama-rs + OmniRoute.
//!
//! Band 223 is **aggregation only** (no respawn). Probes each peer with 1s
//! timeout and exposes the result on Galaxy + `/api/health` + MCP.
//! `ok` stays true when a sub-service is down (like `disk_ok` band 181).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// One peer entry in the keep-live report.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KeepLiveEntry {
    pub alive: bool,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lag: Option<bool>,
    /// Probe latency in ms (HTTP peers only; llama_rs file probe has none).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u64>,
    /// Peer uptime in seconds when the probe body reports it (gsv self-probe
    /// is TCP-only, so the server injects its own `started_at` uptime).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uptime_secs: Option<u64>,
    /// Kit-Eco 8: required peers (gsv, telenetis by default) missing should
    /// pause a drain; optional peers (llama_rs, rusty, omniroute — and any
    /// peer listed in `GSV_KEEP_LIVE_OPTIONAL`) never alarm. Serialized only
    /// when true, so optional rows keep the historic wire shape.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
}

/// Full keep-live report (5 peers; `rusty` is the PH-507 engine host,
/// optional, heartbeat-mtime fail-open).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KeepLiveReport {
    pub gsv: KeepLiveEntry,
    pub telenetis: KeepLiveEntry,
    pub llama_rs: KeepLiveEntry,
    pub rusty: KeepLiveEntry,
    pub omniroute: KeepLiveEntry,
}

/// Default URLs (overridable via env for tests). Band 233: the advertised
/// hosts use the machine's local (LAN) address, not `127.0.0.1`, so phone /
/// VM / edge peers (llama-rs sessions) can reach and echo the same URLs the
/// dashboard shows. Under the cargo-test harness `local_addr()` stays
/// loopback, so every existing contract keeps its deterministic URL.
pub fn gsv_url() -> String {
    std::env::var("GSV_KEEP_LIVE_GSV_URL")
        .unwrap_or_else(|_| format!("http://{}:9999/api/health", crate::net::local_addr()))
}
pub fn telenetis_url() -> String {
    std::env::var("GSV_KEEP_LIVE_TELENETIS_URL")
        .unwrap_or_else(|_| format!("http://{}:9800/health", crate::net::local_addr()))
}
pub fn omniroute_url() -> String {
    std::env::var("OMNIROUTE_URL")
        .or_else(|_| std::env::var("GSV_KEEP_LIVE_OMNIROUTE_URL"))
        .or_else(|_| std::env::var("GSV_OMNIROUTE_URL"))
        .unwrap_or_else(|_| format!("http://{}:20128", crate::net::local_addr()))
}

/// `(host, port)` when `url` points at this server's own default listener
/// (loopback or LAN bind on the default port) — band 233 replaces the
/// `"http://127.0.0.1:9999/api/health"` string match so a LAN-advertised
/// self-URL still takes the TCP self-probe path.
fn self_gsv_authority(url: &str) -> Option<(String, u16)> {
    let rest = url.strip_prefix("http://")?;
    let auth = rest.split('/').next().unwrap_or("");
    let (host, port) = match auth.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().ok()?),
        None => (auth.to_string(), 80),
    };
    if port != crate::DEFAULT_PORT {
        return None;
    }
    if crate::security::is_loopback_host(&host) || host == crate::net::local_addr() {
        Some((host, port))
    } else {
        None
    }
}
pub fn llama_heartbeat_path() -> PathBuf {
    std::env::var("LLAMA_HEARTBEAT_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("S:/rust/llama-rs/target/live/llama_heartbeat.json"))
}

/// Llama heartbeat file shape (written by llama-rs when GSV_LIVE=1).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct LlamaHeartbeat {
    pid: u32,
    #[serde(default)]
    model: String,
    epoch_secs: u64,
    #[serde(default)]
    bin_version: String,
}

/// Check if a heartbeat file is fresh (age <= 60s).
pub fn heartbeat_fresh(path: &Path, now: u64) -> bool {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return false,
    };
    let hb: LlamaHeartbeat = match serde_json::from_str(&text) {
        Ok(h) => h,
        Err(_) => return false,
    };
    now.saturating_sub(hb.epoch_secs) <= 60
}

/// Heartbeat of the PH-507 engine host (`rusty serve` stamps it at startup +
/// every conn). `RUSTY_HEARTBEAT_PATH` override else the plugin's live dir.
pub fn rusty_heartbeat_path() -> PathBuf {
    std::env::var("RUSTY_HEARTBEAT_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("S:/rust/rusty-engine/target/live/rusty_heartbeat.json"))
}

/// Freshness by file mtime (the rusty `Heartbeat` payload carries uptime/tick,
/// no epoch — the filesystem stamp is the clock). Missing/stale → false.
fn mtime_fresh(path: &Path, now: u64) -> bool {
    let Ok(meta) = path.metadata() else {
        return false;
    };
    let Ok(modified) = meta.modified() else {
        return false;
    };
    match modified.duration_since(UNIX_EPOCH) {
        Ok(d) => now.saturating_sub(d.as_secs()) <= 60,
        Err(_) => false,
    }
}

/// Kit-Eco 8: which peers must be up for the drain to proceed. Defaults:
/// `gsv` + `telenetis` required; `llama_rs`/`rusty`/`omniroute` optional.
/// `GSV_KEEP_LIVE_OPTIONAL="gsv,telenetis"` demotes any of them (squad box
/// without telenetis must not false-alarm); the names are the wire keys.
pub fn peer_required(name: &str) -> bool {
    let optional = std::env::var("GSV_KEEP_LIVE_OPTIONAL")
        .unwrap_or_else(|_| "llama_rs,rusty,omniroute".into());
    !optional
        .split(',')
        .map(str::trim)
        .any(|s| s.eq_ignore_ascii_case(name))
}

/// Omniroute probe chain (band 233): the LAN base first, then the loopback
/// twin — external proxies on this box often bind `127.0.0.1` only, and a
/// LAN-addressed probe would wrongly call them dead.
pub fn omniroute_probe_urls() -> Vec<String> {
    let base = omniroute_url();
    let mut urls = vec![base.clone()];
    let local = crate::net::local_addr();
    if let Some(rest) = base.strip_prefix(&format!("http://{local}:")) {
        let twin = format!("http://127.0.0.1:{rest}");
        if twin != base {
            urls.push(twin);
        }
    }
    urls
}

/// Result of the omniroute candidate chain: `(url, alive, latency_ms,
/// version, uptime_secs)`.
type OmniProbe = (String, bool, u64, Option<String>, Option<u64>);

/// LAN base used for display when no candidate answers.
fn pick_omniroute<F: Fn(&str) -> (bool, u64, Option<String>, Option<u64>)>(
    urls: &[String],
    probe: F,
) -> OmniProbe {
    for u in urls {
        let (alive, latency_ms, version, uptime_secs) = probe(u);
        if alive {
            return (u.clone(), true, latency_ms, version, uptime_secs);
        }
    }
    (
        urls.first().cloned().unwrap_or_default(),
        false,
        0,
        None,
        None,
    )
}

/// Async twin of [`pick_omniroute`]: probes every candidate concurrently and
/// keeps the chain's preference order for the pick. With omniroute down each
/// dead candidate used to pay its full connect timeout before the next one
/// started (2 x 250 ms), which dominated the keep-live card.
async fn probe_omniroute_async() -> OmniProbe {
    let urls = omniroute_probe_urls();
    let mut set = tokio::task::JoinSet::new();
    for (i, u) in urls.iter().cloned().enumerate() {
        set.spawn(async move { (i, probe_http(&u).await) });
    }
    let mut got: Vec<Option<Probe>> = vec![None; urls.len()];
    while let Some(res) = set.join_next().await {
        if let Ok((i, p)) = res {
            got[i] = Some(p);
        }
    }
    for (i, u) in urls.iter().enumerate() {
        if let Some(p) = got[i].take() {
            if p.alive {
                return (u.clone(), true, p.latency_ms, p.version, p.uptime_secs);
            }
        }
    }
    (
        urls.first().cloned().unwrap_or_default(),
        false,
        0,
        None,
        None,
    )
}

/// Probe result: alive + version + latency + optional uptime parsed from body.
#[derive(Debug, Clone, Default)]
pub struct Probe {
    pub alive: bool,
    pub version: Option<String>,
    pub latency_ms: u64,
    pub uptime_secs: Option<u64>,
}

/// Raw blocking GET returning `(status, de-chunked body, latency_ms)`.
/// Best-effort with ~1.2 s timeout; 0/empty on failure. Used by
/// [`probe_http_blocking`] (alive check). For body-carrying probes that wait
/// on peer fan-out (`/api/wgpu/mesh` merges live probes and can take seconds),
/// use [`http_get_blocking_timeout`].
pub fn http_get_blocking(url: &str) -> (u16, String, u64) {
    http_get_blocking_timeout(url, std::time::Duration::from_millis(1200))
}

/// Cap on the TCP connect inside [`http_get_blocking_timeout`]: a dead LAN
/// host must not burn the whole read budget on SYN retries (the read/write
/// timeouts stay at the caller's value for a live peer).
const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(250);

/// [`http_get_blocking`] with an explicit timeout.
pub fn http_get_blocking_timeout(url: &str, timeout: std::time::Duration) -> (u16, String, u64) {
    let t0 = std::time::Instant::now();
    let parsed = match url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
    {
        Some(rest) => rest,
        None => return (0, String::new(), 0),
    };
    let host_port = parsed.split('/').next().unwrap_or(parsed);
    let path = format!("/{}", parsed.split_once('/').map(|x| x.1).unwrap_or(""));
    let addr = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{host_port}:80")
    };
    let mut stream = match std::net::TcpStream::connect_timeout(
        &addr
            .parse()
            .unwrap_or_else(|_| "127.0.0.1:80".parse().unwrap()),
        timeout.min(CONNECT_TIMEOUT),
    ) {
        Ok(s) => s,
        Err(_) => return (0, String::new(), t0.elapsed().as_millis() as u64),
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let req = format!("GET {path} HTTP/1.0\r\nHost: {host_port}\r\nConnection: close\r\n\r\n");
    use std::io::{Read, Write};
    if stream.write_all(req.as_bytes()).is_err() {
        return (0, String::new(), t0.elapsed().as_millis() as u64);
    }
    // The GSV server always answers HTTP/1.1 with `transfer-encoding: chunked`
    // (`x-gsv-framing: chunked-v1`) and flushes the header block before the
    // body. A single fixed-buffer read therefore often sees only the headers
    // (`alive=false`) or a chunk-framed body (`198\r\n{json}\r\n0\r\n`) that
    // fails `from_str` (`version=n/a`). Read block-by-block until the
    // de-chunked body parses as a JSON object, the peer closes (EOF), or a few
    // reads time out (a slow `/api/health` keeps the connection open ~1s while
    // it merges peer probes).
    let mut buf: Vec<u8> = Vec::with_capacity(8192);
    let mut slice = [0u8; 2048];
    let mut empty_reads = 0u32;
    let (status, body) = loop {
        match stream.read(&mut slice) {
            Ok(0) => break extract_response(&buf),
            Ok(n) => {
                buf.extend_from_slice(&slice[..n]);
                let resp = extract_response(&buf);
                // 4 MiB ceiling: `/api/wgpu/mesh` carries every peer row +
                // capability table (~140 KB live) — 64 KiB truncated it.
                if body_is_json_object(&resp.1) || buf.len() > (1 << 22) {
                    break resp;
                }
            }
            Err(_) => {
                empty_reads += 1;
                if empty_reads >= 3 {
                    break extract_response(&buf);
                }
            }
        }
    };
    (status, body, t0.elapsed().as_millis() as u64)
}

/// Probe an HTTP URL with 1s timeout.
/// Version is extracted from JSON `version` or `crate_version` if present;
/// uptime from `uptime_secs` when the peer body carries it.
pub fn probe_http_blocking(url: &str) -> Probe {
    let (status, body, latency_ms) = http_get_blocking(url);
    let alive = status == 200
        && (body.contains("\"ok\":true")
            || body.contains("\"ok\": true")
            || body.contains("\"status\":\"ok\"")
            || body.contains("\"status\": \"ok\"")
            || body.contains("\"alive\":true")
            || body.contains("\"alive\": true"));
    let (version, uptime_secs) = parse_body(&body);
    Probe {
        alive,
        version,
        latency_ms,
        uptime_secs,
    }
}

/// Split a raw HTTP/1.x response into `(status, decoded-body-string)`. De-chunks
/// the payload when the header block advertises `transfer-encoding: chunked`
/// (the GSV framing); otherwise the body is returned verbatim.
fn extract_response(raw: &[u8]) -> (u16, String) {
    let text = String::from_utf8_lossy(raw);
    let (head, rest) = match text.split_once("\r\n\r\n") {
        Some(x) => x,
        None => return (0, String::new()),
    };
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let chunked = head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked");
    let body = if chunked {
        String::from_utf8_lossy(&dechunk(rest.as_bytes())).into_owned()
    } else {
        rest.to_string()
    };
    (status, body)
}

/// True when `body` is a complete, non-trivial JSON object — the cheap stop
/// condition for the read loop (starts `{`, ends `}`).
fn body_is_json_object(body: &str) -> bool {
    let t = body.trim_start();
    t.starts_with('{') && t.ends_with('}') && t.len() > 2
}

/// Decode `Transfer-Encoding: chunked` bytes, stopping at the zero-size
/// terminator or the first incomplete/malformed chunk (the caller keeps reading
/// until more bytes arrive). Ignores chunk extensions (`;name=value`).
fn dechunk(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < body.len() {
        let mut j = i;
        while j + 1 < body.len() && !(body[j] == b'\r' && body[j + 1] == b'\n') {
            j += 1;
        }
        if j + 1 >= body.len() {
            break; // size line not complete yet — wait for more bytes
        }
        let size = std::str::from_utf8(&body[i..j])
            .ok()
            .map(|s| s.split(';').next().unwrap_or("").trim())
            .and_then(|s| usize::from_str_radix(s, 16).ok());
        let size = match size {
            Some(0) => break, // terminal chunk
            Some(s) => s,
            None => break, // malformed — stop with what we have
        };
        let start = j + 2;
        let end = start + size;
        if end + 2 > body.len() {
            break; // partial chunk data — wait for more bytes
        }
        out.extend_from_slice(&body[start..end]);
        i = end + 2; // skip the trailing CRLF after the chunk data
    }
    out
}

/// Async probe for the axum wire (1s timeout via reqwest).
pub async fn probe_http(url: &str) -> Probe {
    let t0 = std::time::Instant::now();
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(1))
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
    {
        Ok(c) => c,
        Err(_) => return Probe::default(),
    };
    let resp = match client.get(url).send().await {
        Ok(r) => r,
        Err(_) => return Probe::default(),
    };
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    let alive = status == 200
        && (text.contains("\"ok\":true")
            || text.contains("\"ok\": true")
            || text.contains("\"status\":\"ok\"")
            || text.contains("\"status\": \"ok\""));
    let (version, uptime_secs) = parse_body(&text);
    Probe {
        alive,
        version,
        latency_ms: t0.elapsed().as_millis() as u64,
        uptime_secs,
    }
}

/// Extract `version`/`crate_version` and optional `uptime_secs` from a JSON body.
fn parse_body(body: &str) -> (Option<String>, Option<u64>) {
    let v: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return (None, None),
    };
    let version = v
        .get("version")
        .or_else(|| v.get("crate_version"))
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    let uptime_secs = v
        .get("uptime_secs")
        .or_else(|| v.get("uptime"))
        .and_then(|x| x.as_u64());
    (version, uptime_secs)
}

/// Build a report by probing all 5 peers.
/// `ok` is always true (like disk_ok) — sub-service down does not make GSV `ok:false`.
pub fn report() -> KeepLiveReport {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // gsv probe is TCP to avoid recursion (health includes keep_live).
    // Respect GSV_KEEP_LIVE_GSV_URL override for tests (fail-open).
    let gsv_url_str = gsv_url();
    let (gsv_alive, gsv_ver, gsv_lat) = if let Some((h, p)) = self_gsv_authority(&gsv_url_str) {
        let t0 = std::time::Instant::now();
        let addr = format!("{h}:{p}")
            .parse()
            .unwrap_or_else(|_| "127.0.0.1:9999".parse().unwrap());
        let alive =
            std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(500))
                .is_ok();
        let ver = crate::boxes::update::crate_version(&PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        (alive, ver, t0.elapsed().as_millis() as u64)
    } else {
        let p = probe_http_blocking(&gsv_url_str);
        (p.alive, p.version, p.latency_ms)
    };
    let tel = probe_http_blocking(&telenetis_url());
    let (omni_url, omni_alive, omni_lat, omni_ver, omni_up) =
        pick_omniroute(&omniroute_probe_urls(), |u| {
            let p = probe_http_blocking(u);
            (p.alive, p.latency_ms, p.version, p.uptime_secs)
        });
    let llama_alive = heartbeat_fresh(&llama_heartbeat_path(), now);
    KeepLiveReport {
        gsv: KeepLiveEntry {
            alive: gsv_alive,
            url: gsv_url_str.clone(),
            version: gsv_ver,
            lag: None,
            latency_ms: Some(gsv_lat),
            uptime_secs: None,
            required: peer_required("gsv"),
        },
        telenetis: KeepLiveEntry {
            alive: tel.alive,
            url: telenetis_url(),
            version: tel.version,
            lag: None,
            latency_ms: Some(tel.latency_ms),
            uptime_secs: tel.uptime_secs,
            required: peer_required("telenetis"),
        },
        llama_rs: KeepLiveEntry {
            alive: llama_alive,
            url: llama_heartbeat_path().to_string_lossy().to_string(),
            version: None,
            lag: None,
            latency_ms: None,
            uptime_secs: None,
            required: peer_required("llama_rs"),
        },
        rusty: KeepLiveEntry {
            alive: mtime_fresh(&rusty_heartbeat_path(), now),
            url: rusty_heartbeat_path().to_string_lossy().to_string(),
            version: None,
            lag: None,
            latency_ms: None,
            uptime_secs: None,
            required: peer_required("rusty"),
        },
        omniroute: KeepLiveEntry {
            alive: omni_alive,
            url: omni_url,
            version: omni_ver,
            lag: None,
            latency_ms: Some(omni_lat),
            uptime_secs: omni_up,
            required: peer_required("omniroute"),
        },
    }
}

/// Async version for the axum wire.
pub async fn report_async() -> KeepLiveReport {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let gsv_url_str = gsv_url();
    let gsv_fut = async {
        if let Some((h, p)) = self_gsv_authority(&gsv_url_str) {
            let t0 = std::time::Instant::now();
            let alive = tokio::time::timeout(
                std::time::Duration::from_millis(500),
                tokio::net::TcpStream::connect(format!("{h}:{p}")),
            )
            .await
            .is_ok_and(|r| r.is_ok());
            let ver =
                crate::boxes::update::crate_version(&PathBuf::from(env!("CARGO_MANIFEST_DIR")));
            (alive, ver, t0.elapsed().as_millis() as u64)
        } else {
            let p = probe_http(&gsv_url_str).await;
            (p.alive, p.version, p.latency_ms)
        }
    };
    // The telenetis and omniroute probes are independent of the self probe and
    // of each other: run them concurrently so the card pays the slowest one,
    // not the sum.
    let tel_url = telenetis_url();
    let (tel, (omni_url, omni_alive, omni_lat, omni_ver, omni_up)) =
        tokio::join!(probe_http(&tel_url), probe_omniroute_async());
    let (gsv_alive, gsv_ver, gsv_lat) = gsv_fut.await;
    let llama_alive = heartbeat_fresh(&llama_heartbeat_path(), now);
    KeepLiveReport {
        gsv: KeepLiveEntry {
            alive: gsv_alive,
            url: gsv_url_str.clone(),
            version: gsv_ver,
            lag: None,
            latency_ms: Some(gsv_lat),
            uptime_secs: None,
            required: peer_required("gsv"),
        },
        telenetis: KeepLiveEntry {
            alive: tel.alive,
            url: telenetis_url(),
            version: tel.version,
            lag: None,
            latency_ms: Some(tel.latency_ms),
            uptime_secs: tel.uptime_secs,
            required: peer_required("telenetis"),
        },
        llama_rs: KeepLiveEntry {
            alive: llama_alive,
            url: llama_heartbeat_path().to_string_lossy().to_string(),
            version: None,
            lag: None,
            latency_ms: None,
            uptime_secs: None,
            required: peer_required("llama_rs"),
        },
        rusty: KeepLiveEntry {
            alive: mtime_fresh(&rusty_heartbeat_path(), now),
            url: rusty_heartbeat_path().to_string_lossy().to_string(),
            version: None,
            lag: None,
            latency_ms: None,
            uptime_secs: None,
            required: peer_required("rusty"),
        },
        omniroute: KeepLiveEntry {
            alive: omni_alive,
            url: omni_url,
            version: omni_ver,
            lag: None,
            latency_ms: Some(omni_lat),
            uptime_secs: omni_up,
            required: peer_required("omniroute"),
        },
    }
}

/// Window (s) in which the gsv-server Telegram poller must have written its
/// offset for the hub to claim the internet path is live (loop ticks 1s;
/// 90s tolerates a few cold getUpdates timeouts / backoff).
pub const TELEGRAM_ONLINE_WINDOW_SECS: u64 = 90;

/// Age (s) of the durable `telegram_offset.json` mtime (written by every
/// successful live `getUpdates` pass), `None` when the file is missing.
pub fn telegram_offset_age(data_dir: &Path, now: u64) -> Option<u64> {
    fs::metadata(data_dir.join("telegram_offset.json"))
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| now.saturating_sub(d.as_secs()))
}

/// Pure offline-mode gate: `online` only while the relay workflow is enabled
/// AND the inbound poller succeeded within [`TELEGRAM_ONLINE_WINDOW_SECS`];
/// otherwise the hub declares `lan-only` (phones on Wi-Fi + local models still
/// serve — a cut cable must never mean "no AI", see GSV_VDC.md §8).
pub fn offline_mode(telegram_relay_enabled: bool, offset_age_secs: Option<u64>) -> &'static str {
    let fresh = offset_age_secs
        .map(|a| a <= TELEGRAM_ONLINE_WINDOW_SECS)
        .unwrap_or(false);
    if telegram_relay_enabled && fresh {
        "online"
    } else {
        "lan-only"
    }
}

/// Compute the mode from durable state (settings + poller offset mtime).
pub fn mode_for(data_dir: &Path) -> &'static str {
    let relay = crate::boxes::settings::load_result(data_dir)
        .map(|f| crate::boxes::settings::telegram_relay_enabled(&f))
        .unwrap_or(false);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    offline_mode(relay, telegram_offset_age(data_dir, now))
}

/// One-line keep-live hint, e.g. "gsv/telenetis up · llama_rs/omniroute down".
pub fn hint(r: &KeepLiveReport) -> String {
    let mut up = Vec::new();
    let mut down = Vec::new();
    for (name, alive) in [
        ("gsv", r.gsv.alive),
        ("telenetis", r.telenetis.alive),
        ("llama_rs", r.llama_rs.alive),
        ("rusty", r.rusty.alive),
        ("omniroute", r.omniroute.alive),
    ] {
        if alive {
            up.push(name);
        } else {
            down.push(name);
        }
    }
    if down.is_empty() {
        format!("{} up", up.join("/"))
    } else if up.is_empty() {
        format!("{} down", down.join("/"))
    } else {
        format!("{} up · {} down", up.join("/"), down.join("/"))
    }
}

/// Wire for GET /api/keep-live (ok always true). `mode` carries the offline
/// signal: `online` while the Telegram relay polls, `lan-only` otherwise.
pub fn wire(data_dir: &Path) -> Value {
    let r = report();
    let mode = mode_for(data_dir);
    json!({
        "ok": true,
        "fail_open": true,
        "omniroute_policy": "down",
        "mode": mode,
        "hint": format!("{} · {mode}", hint(&r)),
        "gsv": r.gsv,
        "telenetis": r.telenetis,
        "llama_rs": r.llama_rs,
        "rusty": r.rusty,
        "omniroute": r.omniroute,
        "seat_queue": seat_queue(data_dir),
    })
}

/// Async wire for axum.
pub async fn wire_async(data_dir: &Path) -> Value {
    let r = report_async().await;
    let mode = mode_for(data_dir);
    json!({
        "ok": true,
        "fail_open": true,
        "omniroute_policy": "down",
        "mode": mode,
        "hint": format!("{} · {mode}", hint(&r)),
        "gsv": r.gsv,
        "telenetis": r.telenetis,
        "llama_rs": r.llama_rs,
        "rusty": r.rusty,
        "omniroute": r.omniroute,
        "seat_queue": seat_queue(data_dir),
    })
}

/// Burst-seat queue depth for the hub (grid waitlist length): join intents
/// that hit poolAI 409 `seat_exhausted`. Non-empty means join demand
/// exceeds seats — the grid mirror carries the rows, keep-live the depth.
pub fn seat_queue(data_dir: &Path) -> Value {
    let depth = crate::boxes::grid::load_waitlist(data_dir).len() as u64;
    json!({ "depth": depth, "pressured": depth > 0 })
}

/// Inject the server's own uptime into the GSV entry (self-probe is TCP-only).
pub fn stub_gsv_uptime(v: &mut Value, uptime_secs: u64) {
    v["gsv"]["uptime_secs"] = json!(uptime_secs);
}

/// Telenetis-only health for MCP `gsv_telenetis_health` (derived from the
/// keep-live report, so `ok` mirrors the aggregate's fail-open contract).
pub fn telenetis_wire() -> Value {
    let entry = report().telenetis;
    json!({
        "ok": true,
        "hint": if entry.alive { "telenetis up" } else { "telenetis down" },
        "telenetis": entry,
    })
}

/// Async twin for the axum wire.
pub async fn telenetis_wire_async() -> Value {
    let entry = report_async().await.telenetis;
    json!({
        "ok": true,
        "hint": if entry.alive { "telenetis up" } else { "telenetis down" },
        "telenetis": entry,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn pick_omniroute_prefers_first_alive_else_reports_base() {
        let urls = vec![
            "http://192.168.56.99:20128".to_string(),
            "http://127.0.0.1:20128".to_string(),
        ];
        let (u, alive, lat, ver, up) = pick_omniroute(&urls, |url| {
            if url.starts_with("http://127.0.0.1") {
                (true, 7, Some("0.0.1".to_string()), Some(42))
            } else {
                (false, 800, None, None)
            }
        });
        assert_eq!(u, "http://127.0.0.1:20128");
        assert!(alive);
        assert_eq!(lat, 7);
        assert_eq!(ver.as_deref(), Some("0.0.1"));
        assert_eq!(up, Some(42));
        let (u, alive, _, _, _) = pick_omniroute(&urls, |_| (false, 1, None, None));
        assert_eq!(u, "http://192.168.56.99:20128");
        assert!(!alive);
    }

    #[test]
    fn probe_urls_first_is_the_configured_base_and_never_duplicated() {
        let _guard = crate::boxes::ENV_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        std::env::remove_var("OMNIROUTE_URL");
        std::env::remove_var("GSV_KEEP_LIVE_OMNIROUTE_URL");
        std::env::remove_var("GSV_OMNIROUTE_URL");
        let urls = omniroute_probe_urls();
        assert_eq!(urls[0], omniroute_url());
        urls.windows(2).for_each(|w| assert_ne!(w[0], w[1]));
        std::env::set_var("GSV_OMNIROUTE_URL", "http://127.0.0.1:59996/");
        let urls = omniroute_probe_urls();
        assert_eq!(urls.len(), 1, "loopback base has no distinct twin");
        std::env::remove_var("GSV_OMNIROUTE_URL");
        std::env::set_var("GSV_LOCAL_ADDR", "192.168.56.99");
        std::env::set_var("GSV_OMNIROUTE_URL", "http://192.168.56.99:20128");
        let urls = omniroute_probe_urls();
        assert_eq!(
            urls,
            vec![
                "http://192.168.56.99:20128".to_string(),
                "http://127.0.0.1:20128".to_string()
            ]
        );
        std::env::remove_var("GSV_OMNIROUTE_URL");
        std::env::remove_var("GSV_LOCAL_ADDR");
    }

    #[test]
    fn offline_mode_gates_on_relay_and_fresh_offset() {
        assert_eq!(offline_mode(true, Some(10)), "online");
        assert_eq!(
            offline_mode(true, Some(TELEGRAM_ONLINE_WINDOW_SECS)),
            "online"
        );
        assert_eq!(
            offline_mode(true, Some(TELEGRAM_ONLINE_WINDOW_SECS + 1)),
            "lan-only"
        );
        assert_eq!(
            offline_mode(true, None),
            "lan-only",
            "never polled → LAN-only"
        );
        assert_eq!(
            offline_mode(false, Some(0)),
            "lan-only",
            "relay off → LAN-only"
        );
    }

    #[test]
    fn seat_queue_depth_mirrors_waitlist_file() {
        // Burst-seat pressure signal: depth follows the grid waitlist.
        let dir = std::env::temp_dir().join(format!("gsv-keep-live-queue-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(seat_queue(&dir)["depth"], 0);
        assert_eq!(seat_queue(&dir)["pressured"], false);
        fs::write(
            dir.join("grid_waitlist.json"),
            r#"[{"peer_id":"redmi-01","telegram_id":"","note":"mate","since_secs":1}]"#,
        )
        .unwrap();
        assert_eq!(seat_queue(&dir)["depth"], 1);
        assert_eq!(seat_queue(&dir)["pressured"], true);
        let wire = wire(&dir);
        assert_eq!(wire["seat_queue"]["depth"], 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn telegram_offset_age_reads_mtime_none_missing() {
        let dir =
            std::env::temp_dir().join(format!("gsv-keep-live-offline-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        assert_eq!(telegram_offset_age(&dir, now), None);
        fs::write(dir.join("telegram_offset.json"), r#"{"offset":1}"#).unwrap();
        let age = telegram_offset_age(&dir, now).expect("fresh file");
        assert!(age <= 5, "mtime must be ~now, got {age}s");
        assert_eq!(
            mode_for(&dir),
            "lan-only",
            "relay settings absent → lan-only"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn heartbeat_fresh_true_and_false() {
        let dir = std::env::temp_dir().join(format!("gsv-keep-live-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("hb.json");
        let now = 1_700_000_000u64;
        let fresh = LlamaHeartbeat {
            pid: 123,
            model: "test".into(),
            epoch_secs: now - 30,
            bin_version: "0.222.2".into(),
        };
        fs::write(&path, serde_json::to_string(&fresh).unwrap()).unwrap();
        assert!(heartbeat_fresh(&path, now));
        let stale = LlamaHeartbeat {
            pid: 123,
            model: "test".into(),
            epoch_secs: now - 61,
            bin_version: "0.222.2".into(),
        };
        fs::write(&path, serde_json::to_string(&stale).unwrap()).unwrap();
        assert!(!heartbeat_fresh(&path, now));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn heartbeat_missing_is_not_alive() {
        let p = Path::new("/tmp/gsv-keep-live-missing-12345.json");
        assert!(!heartbeat_fresh(p, 1_700_000_000));
    }

    #[test]
    fn probe_http_blocking_down_is_not_alive() {
        // Use a port that is not listening (fail-open).
        let p = probe_http_blocking("http://127.0.0.1:59999/health");
        assert!(!p.alive);
    }

    #[test]
    fn dechunk_round_trips_chunked_framing() {
        let json = r#"{"ok":true,"version":"0.238.0","alive":true}"#;
        // Split into two chunks to exercise multi-chunk decoding.
        let mid = json.len() / 2;
        let (a, b) = json.split_at(mid);
        let mut wire = Vec::new();
        wire.extend_from_slice(format!("{:x}\r\n", a.len()).as_bytes());
        wire.extend_from_slice(a.as_bytes());
        wire.extend_from_slice(b"\r\n");
        wire.extend_from_slice(format!("{:x}\r\n", b.len()).as_bytes());
        wire.extend_from_slice(b.as_bytes());
        wire.extend_from_slice(b"\r\n");
        wire.extend_from_slice(b"0\r\n\r\n");
        assert_eq!(String::from_utf8(dechunk(&wire)).unwrap(), json);
    }

    #[test]
    fn extract_response_dechunks_gsv_framing_and_reads_status() {
        let json = r#"{"alive":true,"ok":true,"crate_version":"0.238.0"}"#;
        let raw = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ntransfer-encoding: chunked\r\nx-gsv-framing: chunked-v1\r\n\r\n{:x}\r\n{json}\r\n0\r\n\r\n",
            json.len()
        );
        let (status, body) = extract_response(raw.as_bytes());
        assert_eq!(status, 200);
        assert_eq!(body, json);
        assert!(body_is_json_object(&body));
    }

    #[test]
    fn probe_http_blocking_reads_chunked_body() {
        // Mirrors the real GSV framing: an HTTP/1.1 `transfer-encoding: chunked`
        // 200 whose header block is flushed before the body. The old single
        // 4096-byte read false-negatived this (alive=false, version=n/a).
        let json = r#"{"alive":true,"ok":true,"version":"0.238.0","uptime_secs":123}"#;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let wire = json; // &'static str is Copy
        let handle = std::thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut sink = [0u8; 1024];
            let _ = sock.read(&mut sink); // drain the request line
            use std::io::{Read, Write};
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ntransfer-encoding: chunked\r\nx-gsv-framing: chunked-v1\r\n\r\n{:x}\r\n{wire}\r\n0\r\n\r\n",
                wire.len()
            );
            let _ = sock.write_all(resp.as_bytes());
            let _ = sock.flush();
        });
        let p = probe_http_blocking(&format!("http://127.0.0.1:{port}/api/watchdog"));
        handle.join().unwrap();
        assert!(p.alive, "chunked 200 with ok:true must read as alive");
        assert_eq!(p.version.as_deref(), Some("0.238.0"));
        assert_eq!(p.uptime_secs, Some(123));
    }

    #[test]
    fn omniroute_url_prefers_omni_then_override_then_gsv_then_20128() {
        let _guard = crate::boxes::ENV_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        std::env::remove_var("OMNIROUTE_URL");
        std::env::remove_var("GSV_OMNIROUTE_URL");
        std::env::remove_var("GSV_KEEP_LIVE_OMNIROUTE_URL");
        // Default = real omniroute port (usage-box parity).
        assert_eq!(omniroute_url(), "http://127.0.0.1:20128");
        // OMNIROUTE_URL wins.
        std::env::set_var("OMNIROUTE_URL", "http://127.0.0.1:3000");
        assert_eq!(omniroute_url(), "http://127.0.0.1:3000");
        // GSV_OMNIROUTE_URL (usage box) second.
        std::env::remove_var("OMNIROUTE_URL");
        std::env::set_var("GSV_OMNIROUTE_URL", "http://127.0.0.1:20128");
        assert_eq!(omniroute_url(), "http://127.0.0.1:20128");
        // per-probe override (tests) third/specific.
        std::env::set_var("GSV_KEEP_LIVE_OMNIROUTE_URL", "http://127.0.0.1:59996");
        assert_eq!(omniroute_url(), "http://127.0.0.1:59996");
        std::env::remove_var("OMNIROUTE_URL");
        std::env::remove_var("GSV_OMNIROUTE_URL");
        std::env::remove_var("GSV_KEEP_LIVE_OMNIROUTE_URL");
        assert_eq!(omniroute_url(), "http://127.0.0.1:20128");
    }

    #[test]
    fn report_ok_stays_true_when_peers_down() {
        let _guard = crate::boxes::ENV_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        // Point all peers to a non-listening port, report should still be ok:true via wire().
        std::env::set_var("GSV_KEEP_LIVE_GSV_URL", "http://127.0.0.1:59998/api/health");
        std::env::set_var(
            "GSV_KEEP_LIVE_TELENETIS_URL",
            "http://127.0.0.1:59997/health",
        );
        std::env::set_var("GSV_KEEP_LIVE_OMNIROUTE_URL", "http://127.0.0.1:59996");
        std::env::set_var(
            "LLAMA_HEARTBEAT_PATH",
            "/tmp/gsv-keep-live-missing-99999.json",
        );
        std::env::set_var(
            "RUSTY_HEARTBEAT_PATH",
            "/tmp/gsv-keep-live-missing-rusty-99999.json",
        );
        let tmp = std::env::temp_dir().join(format!("gsv-keep-live-wire-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let v = wire(&tmp);
        assert_eq!(v["ok"], true);
        assert_eq!(v["fail_open"], true);
        assert_eq!(v["omniroute_policy"], "down");
        assert_eq!(v["gsv"]["alive"], false);
        assert_eq!(v["telenetis"]["alive"], false);
        assert_eq!(v["llama_rs"]["alive"], false);
        assert_eq!(v["omniroute"]["alive"], false);
        assert_eq!(v["mode"], "lan-only", "no relay settings → lan-only");
        assert!(
            v["hint"].as_str().unwrap_or_default().contains("lan-only"),
            "{v}"
        );
        let _ = fs::remove_dir_all(&tmp);
        std::env::remove_var("GSV_KEEP_LIVE_GSV_URL");
        std::env::remove_var("GSV_KEEP_LIVE_TELENETIS_URL");
        std::env::remove_var("GSV_KEEP_LIVE_OMNIROUTE_URL");
        std::env::remove_var("LLAMA_HEARTBEAT_PATH");
    }

    #[test]
    fn hint_lists_up_and_down_peers() {
        let mk = |alive: bool| KeepLiveEntry {
            alive,
            url: "http://127.0.0.1:1".into(),
            version: None,
            lag: None,
            latency_ms: Some(1),
            uptime_secs: None,
            required: false,
        };
        let all_up = KeepLiveReport {
            gsv: mk(true),
            telenetis: mk(true),
            llama_rs: mk(true),
            rusty: mk(true),
            omniroute: mk(true),
        };
        assert_eq!(hint(&all_up), "gsv/telenetis/llama_rs/rusty/omniroute up");
        let mixed = KeepLiveReport {
            gsv: mk(true),
            telenetis: mk(false),
            llama_rs: mk(true),
            rusty: mk(true),
            omniroute: mk(false),
        };
        assert_eq!(
            hint(&mixed),
            "gsv/llama_rs/rusty up · telenetis/omniroute down"
        );
    }

    #[test]
    fn peer_required_defaults_gsv_telenetis_and_honors_optional_env() {
        let _guard = crate::boxes::ENV_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        std::env::remove_var("GSV_KEEP_LIVE_OPTIONAL");
        assert!(peer_required("gsv"), "hub is required by default");
        assert!(peer_required("telenetis"), "relay is required by default");
        assert!(!peer_required("llama_rs"), "llama is optional by default");
        assert!(!peer_required("rusty"), "rusty is optional by default");
        assert!(
            !peer_required("omniroute"),
            "omniroute is policy-down optional"
        );
        std::env::set_var("GSV_KEEP_LIVE_OPTIONAL", "telenetis, llama_rs");
        assert!(peer_required("gsv"), "unset name stays required");
        assert!(
            !peer_required("telenetis"),
            "env-demoted peer must not alarm on squad boxes"
        );
        std::env::remove_var("GSV_KEEP_LIVE_OPTIONAL");
    }

    #[test]
    fn rusty_heartbeat_mtime_window() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let p = std::env::temp_dir().join("gsv-rusty-hb-window.json");
        let _ = fs::remove_file(&p);
        assert!(!mtime_fresh(&p, now), "missing heartbeat is not fresh");
        fs::write(&p, b"{}").unwrap();
        assert!(mtime_fresh(&p, now + 5), "fresh stamp is alive");
        let f = fs::OpenOptions::new().write(true).open(&p).unwrap();
        f.set_modified(SystemTime::now() - std::time::Duration::from_secs(120))
            .unwrap();
        assert!(!mtime_fresh(&p, now), "stale stamp (>60s) is down");
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn stub_gsv_uptime_injects_server_uptime() {
        let mut v = serde_json::json!({ "gsv": { "alive": true } });
        stub_gsv_uptime(&mut v, 77);
        assert_eq!(v["gsv"]["uptime_secs"], 77);
    }

    #[test]
    fn telenetis_wire_stays_ok_when_down() {
        let _guard = crate::boxes::ENV_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        std::env::set_var(
            "GSV_KEEP_LIVE_TELENETIS_URL",
            "http://127.0.0.1:59995/health",
        );
        std::env::set_var(
            "LLAMA_HEARTBEAT_PATH",
            "/tmp/gsv-keep-live-missing-59995.json",
        );
        let v = telenetis_wire();
        assert_eq!(v["ok"], true);
        assert_eq!(v["hint"], "telenetis down");
        assert_eq!(v["telenetis"]["alive"], false);
        std::env::remove_var("GSV_KEEP_LIVE_TELENETIS_URL");
        std::env::remove_var("LLAMA_HEARTBEAT_PATH");
    }
}
