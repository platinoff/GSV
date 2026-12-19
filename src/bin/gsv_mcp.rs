//! `gsv-mcp` — stdio MCP server (`gsv_mcp_openbot`).
//!
//! JSON-RPC 2.0, one UTF-8 object per line. Tracing goes to stderr so stdout
//! stays a clean MCP stream.
//!
//! ```text
//! target/live/gsv-mcp.exe --repo-root S:/rust/GSV
//! cargo build --bin gsv-mcp && cargo xtask live   # copies debug → live
//! ```

use std::path::PathBuf;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::broadcast;

use gsv::{mcp, AppState};

/// Band 231: mimalloc global allocator for the long-lived stdio MCP server.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn usage() -> String {
    format!(
        "Usage: gsv-mcp [--repo-root P] [--data-dir P] [--help]\nMCP server id: {}",
        mcp::SERVER_ID
    )
}

/// Parsed CLI: run the server, or print usage and exit 0.
#[derive(Debug, PartialEq, Eq)]
enum Cli {
    Run {
        repo_root: Option<PathBuf>,
        data_dir: Option<PathBuf>,
    },
    Help,
}

/// `--repo-root P`, `--data-dir P`, `--help`. An unknown argument or a
/// missing value is an error carrying the usage text — never a silent
/// fall-back to the default repo root (a typo'd flag used to start the
/// server against the wrong tree without a word).
fn parse_args_from<I: Iterator<Item = String>>(args: I) -> Result<Cli, String> {
    let mut repo_root = None;
    let mut data_dir = None;
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--repo-root" | "--data-dir" => {
                let value = args
                    .next()
                    .filter(|v| !v.is_empty())
                    .ok_or_else(|| format!("{arg} requires a path value\n{}", usage()))?;
                if arg == "--repo-root" {
                    repo_root = Some(PathBuf::from(value));
                } else {
                    data_dir = Some(PathBuf::from(value));
                }
            }
            "--help" | "-h" => return Ok(Cli::Help),
            _ => return Err(format!("unknown argument: {arg}\n{}", usage())),
        }
    }
    Ok(Cli::Run {
        repo_root,
        data_dir,
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (repo_root, data_dir) = match parse_args_from(std::env::args().skip(1)) {
        Ok(Cli::Help) => {
            println!("{}", usage());
            return Ok(());
        }
        Ok(Cli::Run {
            repo_root,
            data_dir,
        }) => (repo_root, data_dir),
        Err(message) => {
            eprintln!("gsv-mcp: {message}");
            std::process::exit(2);
        }
    };

    let _log_guard = gsv::log::init_logging_mcp();

    let (tx, _rx) = broadcast::channel(32);
    let state = AppState::new(repo_root, data_dir, tx);

    gsv::boxes::telegram::enable_live_api();
    gsv::boxes::github::enable_live_api();

    tracing::info!(
        server = mcp::SERVER_ID,
        protocol = mcp::PROTOCOL_VERSION,
        repo_root = %state.repo_root.display(),
        "gsv-mcp stdio ready"
    );

    let stdin = BufReader::new(tokio::io::stdin());
    let mut lines = stdin.lines();
    let mut stdout = tokio::io::stdout();
    while let Some(line) = lines.next_line().await? {
        if let Some(out) = mcp::handle_line(&state, &line).await {
            stdout.write_all(out.as_bytes()).await?;
            stdout.write_all(b"\n").await?;
            stdout.flush().await?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Cli, String> {
        parse_args_from(args.iter().map(|a| a.to_string()))
    }

    #[test]
    fn unknown_argument_is_an_error_with_usage() {
        let err = parse(&["--repo-rot", "S:/rust/GSV"]).expect_err("typo must fail");
        assert!(err.contains("unknown argument: --repo-rot"), "{err}");
        assert!(err.contains("Usage: gsv-mcp"), "{err}");
        assert!(parse(&["positional"]).is_err());
    }

    #[test]
    fn missing_value_is_an_error_with_usage() {
        let err = parse(&["--repo-root"]).expect_err("missing value must fail");
        assert!(err.contains("--repo-root requires a path value"), "{err}");
        assert!(err.contains("Usage: gsv-mcp"), "{err}");
    }

    #[test]
    fn known_arguments_and_help_parse() {
        assert_eq!(
            parse(&[]).expect("empty"),
            Cli::Run {
                repo_root: None,
                data_dir: None
            }
        );
        assert_eq!(
            parse(&[
                "--repo-root",
                "S:/rust/GSV",
                "--data-dir",
                "S:/rust/GSV/data"
            ])
            .expect("both"),
            Cli::Run {
                repo_root: Some(PathBuf::from("S:/rust/GSV")),
                data_dir: Some(PathBuf::from("S:/rust/GSV/data"))
            }
        );
        assert_eq!(parse(&["--help"]).expect("help"), Cli::Help);
        assert_eq!(parse(&["-h"]).expect("-h"), Cli::Help);
    }
}
