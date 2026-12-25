//! gsv-agentportal CLI.
//!
//! Commands: help, status, init-config, bind, unbind, git-mask, serve,
//! tray. Binding records live in the per-user data dir (outside the
//! repo); every pairing action is audit-logged. Nothing here connects
//! to Muse/xbot or any identity provider yet — that is the honest
//! scaffold state, printed as such.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gsv_agentportal::config::{audit_path, config_path, data_dir, Agent, Config};
use gsv_agentportal::{audit, gitmask, http, tray};

const HELP: &str = "\
gsv-agentportal — pair Muse / xbot with a local GSV ecosystem workspace
(state: built, not connected; sign-in is design-only, never faked)

USAGE:
  gsv-agentportal <command> [args]

COMMANDS:
  help                         this text
  status                       bindings, data dir, tray state
  init-config                  create data dir + empty config if missing
  bind <muse|xbot> --workspace <path> [--repo <path>]...
                               explicitly bind an agent mask to a workspace scope
  unbind <muse|xbot>           revoke a binding (disconnect)
  git-mask [--workspace <path>]
                               read-only git identity check (never writes git config)
  serve [--port <n>]           loopback status page on 127.0.0.1 (default 9797)
  tray                         run tray icon (Windows; right-click Disconnect/Quit)
  tray --status                tray status only, do not run

Config + audit log live outside the repo in the per-user data dir
(GSV_AGENTPORTAL_DATA_DIR overrides). No tokens are stored anywhere yet;
future OAuth tokens belong in the OS keychain, never in the repo.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn flag_values(args: &[String], flag: &str) -> Vec<String> {
    args.windows(2)
        .filter(|w| w[0] == flag)
        .map(|w| w[1].clone())
        .collect()
}

fn parse_agent(args: &[String], command: &str) -> Result<Agent, String> {
    let raw = args
        .get(1)
        .ok_or_else(|| format!("{command} needs an agent: muse or xbot"))?;
    Agent::parse(raw).ok_or_else(|| format!("unknown agent '{raw}': expected muse or xbot"))
}

fn run(args: &[String]) -> Result<(), String> {
    let command = args.first().map(|s| s.as_str()).unwrap_or("help");
    match command {
        "help" | "--help" | "-h" => {
            print!("{HELP}");
            Ok(())
        }
        "status" => status(),
        "init-config" => init_config(),
        "bind" => bind(args),
        "unbind" => unbind(args),
        "git-mask" => git_mask(args),
        "serve" => serve(args),
        "tray" if args.iter().any(|a| a == "--status") => {
            let config = Config::load(&config_path())?;
            println!("{}", tray::tray_status(config.bindings.len()));
            Ok(())
        }
        "tray" => tray::run(),
        other => Err(format!("unknown command '{other}'\n\n{HELP}")),
    }
}

fn status() -> Result<(), String> {
    let config = Config::load(&config_path())?;
    println!(
        "gsv-agentportal {} — built, not connected",
        env!("CARGO_PKG_VERSION")
    );
    println!("data dir: {}", data_dir().display());
    println!("config:   {}", config_path().display());
    println!("audit:    {}", audit_path().display());
    if config.bindings.is_empty() {
        println!("bindings: none (bind muse|xbot --workspace <path>)");
    }
    for b in &config.bindings {
        println!(
            "binding: {} mask={} workspace={} repos={} state={}",
            b.agent,
            b.identity_mask,
            b.workspace,
            if b.repos.is_empty() {
                "-".to_string()
            } else {
                b.repos.join(",")
            },
            b.state
        );
    }
    println!("{}", tray::tray_status(config.bindings.len()));
    println!("sign-in: design-only (Google/social buttons disabled, no fake auth)");
    Ok(())
}

fn init_config() -> Result<(), String> {
    let path = config_path();
    if path.exists() {
        println!("config already exists: {}", path.display());
        return Ok(());
    }
    Config::default().save(&path)?;
    audit::log(
        &audit_path(),
        "init-config",
        &format!("path={}", path.display()),
    )?;
    println!("created {}", path.display());
    Ok(())
}

fn bind(args: &[String]) -> Result<(), String> {
    let agent = parse_agent(args, "bind")?;
    let workspace =
        flag_value(args, "--workspace").ok_or("bind needs --workspace <path> (the named scope)")?;
    if !Path::new(&workspace).is_dir() {
        return Err(format!(
            "workspace does not exist or is not a directory: {workspace}"
        ));
    }
    let repos = flag_values(args, "--repo");
    for repo in &repos {
        if !Path::new(repo).is_dir() {
            return Err(format!("repo does not exist or is not a directory: {repo}"));
        }
    }
    let path = config_path();
    let mut config = Config::load(&path)?;
    let binding = config.bind(agent, &workspace, repos);
    config.save(&path)?;
    audit::log(
        &audit_path(),
        "bind",
        &format!(
            "agent={} mask={} workspace={} repos={}",
            binding.agent,
            binding.identity_mask,
            binding.workspace,
            binding.repos.join(",")
        ),
    )?;
    println!(
        "bound {} as {} to {} (state: {}; not connected to any agent service yet)",
        binding.agent, binding.identity_mask, binding.workspace, binding.state
    );
    println!("revoke any time: gsv-agentportal unbind {}", binding.agent);
    Ok(())
}

fn unbind(args: &[String]) -> Result<(), String> {
    let agent = parse_agent(args, "unbind")?;
    let path = config_path();
    let mut config = Config::load(&path)?;
    if config.unbind(agent) {
        config.save(&path)?;
        audit::log(&audit_path(), "unbind", &format!("agent={agent}"))?;
        println!("unbound {agent}: pairing revoked");
    } else {
        println!("{agent} was not bound; nothing to revoke");
    }
    Ok(())
}

fn git_mask(args: &[String]) -> Result<(), String> {
    let workspace: Option<PathBuf> = match flag_value(args, "--workspace") {
        Some(w) => Some(PathBuf::from(w)),
        None => {
            let config = Config::load(&config_path())?;
            config.bindings.first().map(|b| PathBuf::from(&b.workspace))
        }
    };
    let mask = gitmask::inspect(workspace.as_deref());
    println!(
        "git version: {}",
        mask.git_version.as_deref().unwrap_or("(git not found)")
    );
    println!(
        "workspace: {} exists={} git_repo={}",
        workspace
            .as_ref()
            .map(|w| w.display().to_string())
            .unwrap_or_else(|| "(none given, no binding)".to_string()),
        mask.workspace_exists,
        mask.workspace_is_git_repo
    );
    println!(
        "git user.name:  {}",
        mask.user_name.as_deref().unwrap_or("(unset)")
    );
    println!(
        "git user.email: {}",
        mask.user_email.as_deref().unwrap_or("(unset)")
    );
    if mask.remotes.is_empty() {
        println!("remotes: none");
    }
    for (name, url) in &mask.remotes {
        println!("remote {name}: {url}");
    }
    println!("read-only check: global/local git config was not modified");
    Ok(())
}

fn serve(args: &[String]) -> Result<(), String> {
    let port = match flag_value(args, "--port") {
        Some(raw) => raw
            .parse::<u16>()
            .map_err(|_| format!("bad --port value: {raw}"))?,
        None => http::DEFAULT_PORT,
    };
    audit::log(
        &audit_path(),
        "serve",
        &format!("port={port} loopback-only"),
    )?;
    http::serve(port, || Config::load(&config_path()).unwrap_or_default())
}
