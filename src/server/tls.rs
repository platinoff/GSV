//! Hub HTTPS listener (2026-12-18 hub-protection band).
//!
//! Phone WebGPU peers need a secure context: `navigator.gpu` is absent on
//! `http://192.168.x.x:9999`, so the cluster lane only works over HTTPS
//! (or loopback). This module adds a second listener serving the same
//! router over TLS; plain HTTP on `:9999` stays for the owner's loopback
//! tools (MCP canon) and the watchdog.
//!
//! Stack follows the existing per-target TLS split: rustls off Windows,
//! native-tls (schannel) on Windows — no hand-rolled cryptography, no
//! generated secrets in the repo. The owner supplies the certificate:
//! PEM cert+key off Windows (`--tls-cert`/`--tls-key`, env
//! `GSV_TLS_CERT`/`GSV_TLS_KEY`), a PKCS#12 bundle on Windows
//! (`--tls-pkcs12`, env `GSV_TLS_PKCS12` + `GSV_TLS_PKCS12_PASSWORD`).
//! How to mint one the phones trust (local CA + SAN for the LAN address)
//! is documented in `SECURITY.md`. A configured-but-broken certificate is
//! a loud startup error, never a silent HTTP-only fallback.

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;

/// Default HTTPS port when TLS is configured (`--tls-port` overrides).
pub const DEFAULT_TLS_PORT: u16 = 9443;

/// Owner-supplied TLS material locations (paths only; the PKCS#12
/// password arrives via env and is never logged or persisted).
#[derive(Debug, Clone, Default)]
pub struct TlsConfig {
    pub cert: Option<PathBuf>,
    pub key: Option<PathBuf>,
    pub pkcs12: Option<PathBuf>,
    pub pkcs12_password: Option<String>,
    pub port: u16,
}

impl TlsConfig {
    /// `Ok(true)` = TLS configured for this platform, `Ok(false)` = not
    /// configured at all, `Err` = half-configured / wrong form for the
    /// platform stack (fail loud at startup).
    pub fn validate(&self) -> Result<bool, String> {
        #[cfg(windows)]
        {
            if self.pkcs12.is_some() {
                return Ok(true);
            }
            if self.cert.is_some() || self.key.is_some() {
                return Err(
                    "hub TLS on Windows uses schannel PKCS#12: pass --tls-pkcs12 <file.p12> \
                     (convert PEM with: openssl pkcs12 -export -inkey key.pem -in cert.pem \
                     -out hub.p12)"
                        .to_string(),
                );
            }
            Ok(false)
        }
        #[cfg(not(windows))]
        {
            match (&self.cert, &self.key) {
                (Some(_), Some(_)) => Ok(true),
                (Some(_), None) => Err("hub TLS: --tls-cert without --tls-key".to_string()),
                (None, Some(_)) => Err("hub TLS: --tls-key without --tls-cert".to_string()),
                (None, None) if self.pkcs12.is_some() => Err(
                    "hub TLS off Windows uses rustls PEM: pass --tls-cert <cert.pem> \
                     --tls-key <key.pem> (PKCS#12 is the Windows/schannel form)"
                        .to_string(),
                ),
                (None, None) => Ok(false),
            }
        }
    }
}

/// Platform TLS acceptor wrapping the existing stack.
pub struct HubTlsAcceptor {
    #[cfg(not(windows))]
    inner: tokio_rustls::TlsAcceptor,
    #[cfg(windows)]
    inner: tokio_native_tls::TlsAcceptor,
}

impl HubTlsAcceptor {
    /// Load the owner certificate. Errors name the file and the failure,
    /// never key material.
    pub fn load(cfg: &TlsConfig) -> Result<Self, String> {
        #[cfg(not(windows))]
        {
            use rustls_pki_types::pem::PemObject;
            let cert_path = cfg.cert.as_deref().ok_or("hub TLS: no --tls-cert")?;
            let key_path = cfg.key.as_deref().ok_or("hub TLS: no --tls-key")?;
            let cert_pem = std::fs::read(cert_path)
                .map_err(|e| format!("hub TLS: read {}: {e}", cert_path.display()))?;
            let certs: Vec<_> = rustls_pki_types::CertificateDer::pem_slice_iter(&cert_pem)
                .collect::<Result<_, _>>()
                .map_err(|e| format!("hub TLS: parse {}: {e}", cert_path.display()))?;
            if certs.is_empty() {
                return Err(format!(
                    "hub TLS: no CERTIFICATE block in {}",
                    cert_path.display()
                ));
            }
            let key_pem = std::fs::read(key_path)
                .map_err(|e| format!("hub TLS: read {}: {e}", key_path.display()))?;
            let key = rustls_pki_types::PrivateKeyDer::from_pem_slice(&key_pem)
                .map_err(|e| format!("hub TLS: parse {}: {e}", key_path.display()))?;
            let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
            let mut config = rustls::ServerConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .map_err(|e| format!("hub TLS: protocol versions: {e}"))?
                .with_no_client_auth()
                .with_single_cert(certs, key)
                .map_err(|e| format!("hub TLS: cert/key mismatch: {e}"))?;
            config.alpn_protocols = vec![b"http/1.1".to_vec()];
            Ok(Self {
                inner: tokio_rustls::TlsAcceptor::from(Arc::new(config)),
            })
        }
        #[cfg(windows)]
        {
            let path = cfg.pkcs12.as_deref().ok_or("hub TLS: no --tls-pkcs12")?;
            let der = std::fs::read(path)
                .map_err(|e| format!("hub TLS: read {}: {e}", path.display()))?;
            let password = cfg.pkcs12_password.as_deref().unwrap_or("");
            let identity = native_tls::Identity::from_pkcs12(&der, password)
                .map_err(|e| format!("hub TLS: load {}: {e}", path.display()))?;
            let acceptor = native_tls::TlsAcceptor::builder(identity)
                .build()
                .map_err(|e| format!("hub TLS: schannel acceptor: {e}"))?;
            Ok(Self {
                inner: tokio_native_tls::TlsAcceptor::from(acceptor),
            })
        }
    }
}

/// Serve `app` over HTTPS on `listener` — same framing/SSE/ws push as the
/// plain loop, peer stamped for the identity guard.
pub async fn serve_tls(
    listener: tokio::net::TcpListener,
    app: Router,
    data_dir: Arc<PathBuf>,
    acceptor: HubTlsAcceptor,
) -> std::io::Result<()> {
    let acceptor = Arc::new(acceptor);
    loop {
        let (io, peer) = listener.accept().await?;
        let app = app.clone();
        let data_dir = data_dir.clone();
        let acceptor = Arc::clone(&acceptor);
        tokio::spawn(async move {
            match acceptor.inner.accept(io).await {
                Ok(stream) => {
                    let _ = super::serve::handle_conn(stream, peer, app, data_dir).await;
                }
                Err(e) => {
                    tracing::warn!(%peer, error = %e, "hub TLS handshake failed");
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> TlsConfig {
        TlsConfig {
            port: DEFAULT_TLS_PORT,
            ..Default::default()
        }
    }

    #[test]
    fn unconfigured_tls_is_off_not_an_error() {
        assert_eq!(cfg().validate(), Ok(false));
        assert_eq!(DEFAULT_TLS_PORT, 9443);
    }

    #[test]
    fn half_configured_tls_fails_loud() {
        let mut c = cfg();
        c.cert = Some(PathBuf::from("cert.pem"));
        let err = c.validate().unwrap_err();
        assert!(err.contains("tls"), "{err}");
        let mut c = cfg();
        c.key = Some(PathBuf::from("key.pem"));
        assert!(c.validate().is_err());
    }

    #[test]
    fn platform_form_is_accepted_wrong_form_rejected() {
        let mut c = cfg();
        if cfg!(windows) {
            c.pkcs12 = Some(PathBuf::from("hub.p12"));
            assert_eq!(c.validate(), Ok(true));
        } else {
            c.cert = Some(PathBuf::from("cert.pem"));
            c.key = Some(PathBuf::from("key.pem"));
            assert_eq!(c.validate(), Ok(true));
            let mut p12 = cfg();
            p12.pkcs12 = Some(PathBuf::from("hub.p12"));
            assert!(p12.validate().unwrap_err().contains("PEM"));
        }
    }

    #[test]
    fn missing_cert_file_is_a_named_error() {
        let mut c = cfg();
        if cfg!(windows) {
            c.pkcs12 = Some(PathBuf::from("definitely-missing-hub.p12"));
        } else {
            c.cert = Some(PathBuf::from("definitely-missing-cert.pem"));
            c.key = Some(PathBuf::from("definitely-missing-key.pem"));
        }
        let err = HubTlsAcceptor::load(&c).err().expect("load must fail");
        assert!(err.contains("definitely-missing"), "{err}");
    }
}
