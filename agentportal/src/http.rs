//! Loopback-only status page (std `TcpListener` in the scaffold band).
//!
//! Binds `127.0.0.1` only — never LAN, never a tunnel. Canon 2027: when
//! this grows a real API, Hyper/axum replace this loop (RS27-5: Hyper
//! adopt); there is never a second server stack in the product.
//!
//! The sign-in buttons on `/` are disabled on purpose: Google/social
//! sign-in is design + integration points only until the owner registers
//! a real OAuth client (OIDC Authorization Code + PKCE, loopback
//! redirect, tokens in the OS keychain, never in the repo). This page
//! must never fake an authorization.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::config::{json_string, Config};

pub const DEFAULT_PORT: u16 = 9797;

pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub body: String,
}

fn health_json(config: &Config) -> String {
    format!(
        "{{\"service\":\"gsv-agentportal\",\"version\":\"{}\",\"state\":\"built-not-connected\",\
         \"bound_agents\":{},\"sign_in\":\"design-only\"}}",
        env!("CARGO_PKG_VERSION"),
        config.bindings.len()
    )
}

fn status_json(config: &Config) -> String {
    let bindings: Vec<String> = config
        .bindings
        .iter()
        .map(|b| {
            format!(
                "{{\"agent\":{},\"identity_mask\":{},\"workspace\":{},\"state\":{}}}",
                json_string(b.agent.as_str()),
                json_string(&b.identity_mask),
                json_string(&b.workspace),
                json_string(&b.state)
            )
        })
        .collect();
    format!("{{\"bindings\":[{}]}}", bindings.join(","))
}

fn index_html(config: &Config) -> String {
    let bound = if config.bindings.is_empty() {
        "No agent bound yet. Bind from the CLI: \
         <code>gsv-agentportal bind muse --workspace &lt;path&gt;</code>"
            .to_string()
    } else {
        config
            .bindings
            .iter()
            .map(|b| {
                format!(
                    "<li>{} ({}) → {} [{}]</li>",
                    b.agent, b.identity_mask, b.workspace, b.state
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
         <title>gsv-agentportal</title></head><body>\
         <h1>gsv-agentportal</h1>\
         <p>Pair Muse or xbot with this machine's GSV ecosystem workspace. \
         Pairing is explicit and revocable; scope is the named workspace only.</p>\
         <h2>Sign in</h2>\
         <p><button disabled>Sign in with Google (coming — design only)</button> \
         <button disabled>Sign in with a social account (coming — design only)</button></p>\
         <p>Sign-in is not wired yet: no OAuth client is registered, and this \
         portal never fakes authorization. Planned flow: OIDC Authorization \
         Code + PKCE, loopback redirect, tokens in the OS keychain.</p>\
         <h2>Bindings</h2><ul>{bound}</ul>\
         <p>Disconnect any time: <code>gsv-agentportal unbind muse</code> / \
         <code>unbind xbot</code>. State: built, not connected.</p>\
         </body></html>\n"
    )
}

/// Pure request handler: raw HTTP request text in, response out.
/// Only `GET` exists in the scaffold; everything else is a 405.
pub fn handle_request(request: &str, config: &Config) -> Response {
    let mut parts = request.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    let path = path.split('?').next().unwrap_or("/");
    if method != "GET" {
        return Response {
            status: 405,
            content_type: "application/json",
            body: "{\"error\":\"method not allowed\"}".to_string(),
        };
    }
    match path {
        "/health" => Response {
            status: 200,
            content_type: "application/json",
            body: health_json(config),
        },
        "/status" => Response {
            status: 200,
            content_type: "application/json",
            body: status_json(config),
        },
        "/" => Response {
            status: 200,
            content_type: "text/html; charset=utf-8",
            body: index_html(config),
        },
        _ => Response {
            status: 404,
            content_type: "application/json",
            body: "{\"error\":\"not found\"}".to_string(),
        },
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Status",
    }
}

/// Serve on loopback until killed. Config is re-read per request by the
/// caller-supplied loader so bind/unbind show up without a restart.
pub fn serve(port: u16, load_config: impl Fn() -> Config) -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("bind 127.0.0.1:{port}: {e}"))?;
    println!("gsv-agentportal listening on http://127.0.0.1:{port}/ (loopback only)");
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut buf = [0u8; 4096];
        let Ok(n) = stream.read(&mut buf) else {
            continue;
        };
        let request = String::from_utf8_lossy(&buf[..n]);
        let response = handle_request(&request, &load_config());
        let wire = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response.status,
            reason(response.status),
            response.content_type,
            response.body.len(),
            response.body
        );
        let _ = stream.write_all(wire.as_bytes());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Agent;

    fn bound_config() -> Config {
        let mut config = Config::default();
        config.bind(Agent::Muse, "/srv/ecosystem", vec![]);
        config
    }

    #[test]
    fn health_is_honest() {
        let r = handle_request("GET /health HTTP/1.1\r\n\r\n", &bound_config());
        assert_eq!(r.status, 200);
        assert!(r.body.contains("\"state\":\"built-not-connected\""));
        assert!(r.body.contains("\"bound_agents\":1"));
        assert!(r.body.contains("\"sign_in\":\"design-only\""));
    }

    #[test]
    fn index_buttons_disabled_no_fake_auth() {
        let r = handle_request("GET / HTTP/1.1\r\n\r\n", &Config::default());
        assert_eq!(r.status, 200);
        assert!(r.body.contains("<button disabled>Sign in with Google"));
        assert!(r.body.contains("never fakes authorization"));
        assert!(r.body.contains("No agent bound yet"));
    }

    #[test]
    fn status_404_and_405() {
        let config = bound_config();
        let r = handle_request("GET /status HTTP/1.1\r\n\r\n", &config);
        assert!(r.body.contains("muse@gsv-agentportal"));
        assert_eq!(handle_request("GET /nope HTTP/1.1", &config).status, 404);
        assert_eq!(handle_request("POST / HTTP/1.1", &config).status, 405);
        assert_eq!(
            handle_request("GET /health?x=1 HTTP/1.1", &config).status,
            200
        );
    }
}
