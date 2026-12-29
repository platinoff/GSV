//! T9 Hyper 1.13.1 + ambiguous-framing guard contracts.
//!
//! The hub serve loop is the documented hand-rolled HTTP/1 exception to
//! the hyper substrate (axum/reqwest carry hyper 1.13.1 in Cargo.lock),
//! so the framing guard lives in `src/server/serve.rs::parse_head`:
//! any `Transfer-Encoding`, conflicting duplicate `Content-Length`, or
//! an unparseable `Content-Length` is rejected (connection closed, no
//! response) instead of being ignored/reparsed as the next request.

mod common;
use common::router_app as app;

use std::io::{Read, Write};
use std::net::SocketAddr;
use std::time::Duration;

async fn spawn_server() -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    let data_dir = std::sync::Arc::new(
        std::env::temp_dir().join(format!("gsv-t9-framing-contract-{}", std::process::id())),
    );
    let _ = std::fs::create_dir_all(&*data_dir);
    tokio::spawn(async move {
        gsv::server::serve(listener, app(), data_dir)
            .await
            .expect("serve");
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    addr
}

/// Send raw bytes, read until EOF/timeout; returns lowercased response.
fn raw(addr: SocketAddr, req: &[u8]) -> String {
    let mut stream = std::net::TcpStream::connect(addr).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(req).expect("write");
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let mut all = Vec::new();
    let mut buf = [0u8; 2048];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => all.extend_from_slice(&buf[..n]),
            Err(_) => break,
        }
        if all.len() >= 64 * 1024 {
            break;
        }
    }
    String::from_utf8_lossy(&all).to_ascii_lowercase()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ambiguous_framing_rejected_t9() {
    let addr = spawn_server().await;

    // Control: a plain request is served.
    let ok = raw(
        addr,
        b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    );
    assert!(ok.starts_with("http/1.1 "), "control failed:\n{ok}");

    // Content-Length + Transfer-Encoding (classic smuggling shape).
    let both = raw(
        addr,
        b"POST /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: 2\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n0\r\n\r\n",
    );
    assert!(
        !both.starts_with("http/1.1 "),
        "CL+TE must be rejected, got:\n{both}"
    );

    // Transfer-Encoding alone: chunked request bodies are not framed here.
    let te_only = raw(
        addr,
        b"POST /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n0\r\n\r\n",
    );
    assert!(
        !te_only.starts_with("http/1.1 "),
        "TE-only must be rejected, got:\n{te_only}"
    );

    // Conflicting duplicate Content-Length.
    let dup = raw(
        addr,
        b"POST /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 2\r\nContent-Length: 5\r\nConnection: close\r\n\r\n{}",
    );
    assert!(
        !dup.starts_with("http/1.1 "),
        "conflicting CL must be rejected, got:\n{dup}"
    );

    // Unparseable Content-Length is an error, never silently 0.
    let bad = raw(
        addr,
        b"POST /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: nope\r\nConnection: close\r\n\r\n{}",
    );
    assert!(
        !bad.starts_with("http/1.1 "),
        "invalid CL must be rejected, got:\n{bad}"
    );
}

#[test]
fn hyper_lock_pinned_1_13_1_t9() {
    let lock = std::fs::read_to_string(common::kit_root().join("Cargo.lock")).expect("lock");
    let hyper = lock
        .split("[[package]]")
        .find(|p| p.contains("name = \"hyper\""))
        .expect("hyper package in lock");
    assert!(
        hyper.contains("version = \"1.13.1\""),
        "hyper must be 1.13.1 (T9), lock entry:\n{hyper}"
    );
}
