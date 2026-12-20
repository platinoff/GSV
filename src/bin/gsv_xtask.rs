//! `gsv-xtask` — product automation in Rust (`cargo xtask <task>`).
//!
//! Replaces `scripts/*.sh` and `bin/*.sh`. Tests, benches, and kit scripts
//! live in `.rs`. JSON is data (vision snapshots, MCP client configs), not
//! a harness.

use std::env;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use serde_json::json;

use gsv::boxes::fingerprint;
use gsv::boxes::inventory;
use gsv::boxes::vision;
use gsv::boxes::xtask;
use gsv::{DEFAULT_HOST, DEFAULT_PORT};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// `--url <base>` or `--url=<base>`; env `GSV_LIVE_BASE` overrides the default.
fn base_url_arg(args: &[String]) -> String {
    flag_value(args, "--url")
        .or_else(|| env::var("GSV_LIVE_BASE").ok())
        .unwrap_or_else(|| format!("http://{DEFAULT_HOST}:{DEFAULT_PORT}"))
}

/// Value for `--flag <value>` or `--flag=<value>` in the arg list.
fn flag_value(args: &[String], flag: &str) -> Option<String> {
    if let Some(v) = args
        .iter()
        .find_map(|a| a.strip_prefix(&format!("{flag}=")))
    {
        return Some(v.to_string());
    }
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

/// Record each `cargo xtask <cmd>` into the durable tracker (`data/gsv_tracker.json`,
/// `kind=="command"`) so the SLI box's `used` flag reflects real invocation.
/// opencode/Cursor runs are non-interactive `bash -lc` and never touch
/// `~/.bash_history` — the tracker is the one source that is actually written.
/// Best-effort: a failed write is ignored and never blocks the task.
fn record_xtask(root: &std::path::Path, cmd: &str) {
    use gsv::tracker::{TrackerRecord, TrackerStore};
    let data = root.join("data");
    let mut store = TrackerStore::load(root, &data).unwrap_or_default();
    let rec = TrackerRecord::new("command", format!("cargo xtask {cmd}"), "xtask", "ok");
    let _ = store.push(&data, rec);
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty()
        || args
            .iter()
            .any(|a| a == "--help" || a == "-h" || a == "help")
    {
        print!("{}", xtask::help_text());
        return ExitCode::SUCCESS;
    }
    let cmd = args.remove(0);
    let root = repo_root();
    record_xtask(&root, &cmd);
    match cmd.as_str() {
        "gate" => match gsv::boxes::gate::parse_args(&args) {
            Ok(opts) => {
                if gsv::boxes::gate::run(&root, opts) {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(2)
            }
        },
        "ci" => {
            if gsv::boxes::gate::run_ci(&root) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "catalog" => {
            println!(
                "{}",
                serde_json::to_string_pretty(&xtask::catalog_wire()).unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        "rules-check" | "rules" => {
            let no_live = args.iter().any(|a| a == "--no-live");
            let live_url = if no_live {
                None
            } else {
                Some(env::var("GSV_LIVE_URL").unwrap_or_else(|_| {
                    format!("http://{DEFAULT_HOST}:{DEFAULT_PORT}/api/watchdog")
                }))
            };
            let r = gsv::boxes::rules::collect(&root, &root.join("data"), live_url.as_deref());
            print!("{}", gsv::boxes::rules::render(&r));
            if r.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "fm-xlink" => {
            let strict = args.iter().any(|a| a == "--strict");
            let fm_override = args
                .iter()
                .position(|a| a == "--fm")
                .and_then(|i| args.get(i + 1))
                .map(PathBuf::from);
            let fm_path =
                fm_override.unwrap_or_else(|| gsv::boxes::fm_xlink::default_fm_path(&root));
            let report = gsv::boxes::fm_xlink::collect(&root, &fm_path);
            print!("{}", gsv::boxes::fm_xlink::render(&report));
            if strict && !report.orphans.is_empty() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        "products" => {
            if args.iter().any(|a| a == "--state") {
                if args.iter().any(|a| a == "--json") {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&gsv::boxes::products::state(&root))
                            .unwrap_or_default()
                    );
                } else {
                    print!("{}", xtask::products_state_tsv(&root));
                }
            } else {
                print!("{}", xtask::products_tsv(&root));
            }
            ExitCode::SUCCESS
        }
        "adopt" => {
            let yes = args.iter().any(|a| a == "--yes" || a == "-y");
            let path = args.iter().find(|a| !a.starts_with('-')).cloned();
            let Some(path) = path else {
                eprintln!("gsv-adopt: missing <path> — usage: cargo xtask adopt <path> [--yes]");
                return ExitCode::FAILURE;
            };
            match gsv::boxes::adopt::run(&root, &path, yes) {
                Ok(report) => {
                    print!("{report}");
                    if !report.ends_with('\n') {
                        println!();
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        "disk" => {
            let enforce = args.iter().any(|a| a == "--enforce")
                || env::var("GSV_ENFORCE_DISK_LIMIT").as_deref() == Ok("1");
            let do_clean = args.iter().any(|a| a == "--clean");
            let target_dir = std::env::var("CARGO_TARGET_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|_| root.join("target"));
            if do_clean {
                let c = xtask::clean_debug_cache(&target_dir);
                eprintln!(
                    "check_target_disk: clean removed [{}] kept_live={}",
                    c.removed.join(", "),
                    c.kept_live
                );
            }
            let r = xtask::disk_report(&root, enforce);
            let free = match (r.free_gb, r.free_mb) {
                (Some(0), Some(mb)) => format!("{mb} MiB"),
                (Some(gb), Some(mb)) if gb < 2 => format!("{mb} MiB"),
                (Some(gb), _) => format!("{gb} GiB"),
                _ => "?".into(),
            };
            eprintln!(
                "check_target_disk: repo={} target_dir={} (size ~{} GiB / {} MiB) free ~{} (min {} GiB)",
                r.repo,
                r.target_dir,
                r.target_gb,
                r.target_mb,
                free,
                r.min_free_gb
            );
            for n in &r.notes {
                eprintln!("check_target_disk: {n}");
            }
            if r.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "live" => {
            // Band 233: live supervisor binds all local interfaces by default
            // (loopback peers + LAN peers both reach :9999); GSV_HOST overrides.
            let host = env::var("GSV_HOST").unwrap_or_else(|_| "0.0.0.0".into());
            let port = env::var("GSV_PORT")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(DEFAULT_PORT);
            match xtask::run_live(&root, &host, port) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("gsv-live: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "watchdog" => match xtask::detach_watchdog(&root) {
            Ok(m) => {
                println!("{m}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("gsv-watchdog: {e}");
                ExitCode::FAILURE
            }
        },
        "watchdog-install" => match xtask::install_watchdog(&root) {
            Ok(m) => {
                println!("{m}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("gsv-watchdog-install: {e}");
                ExitCode::FAILURE
            }
        },
        "cycle-watch-install" => match xtask::install_cycle_watch(&root) {
            Ok(m) => {
                println!("{m}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("gsv-cycle-watch-install: {e}");
                ExitCode::FAILURE
            }
        },
        "push" => match xtask::git_push_only(&root) {
            Ok(m) => {
                print!("{m}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprint!("{e}");
                ExitCode::FAILURE
            }
        },
        "git" => match xtask::git_cli(&root, &args) {
            Ok(m) => {
                print!("{m}");
                if !m.ends_with('\n') {
                    println!();
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprint!("{e}");
                ExitCode::FAILURE
            }
        },
        "tunnel" => {
            let mut host = env::var("GSV_HOST").unwrap_or_else(|_| DEFAULT_HOST.into());
            let mut port = env::var("GSV_PORT")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(DEFAULT_PORT);
            let mut i = 0;
            while i < args.len() {
                if args[i] == "--port" {
                    i += 1;
                    if let Some(v) = args.get(i).and_then(|s| s.parse().ok()) {
                        port = v;
                    }
                } else if args[i] == "--host" {
                    i += 1;
                    if let Some(v) = args.get(i) {
                        host = v.clone();
                    }
                }
                i += 1;
            }
            match xtask::tunnel_cli(&host, port) {
                Ok(m) => {
                    println!("{m}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("gsv-tunnel: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "mirrors" => {
            if args.iter().any(|a| a == "--check") {
                match xtask::check_skill_mirrors(&root) {
                    Ok(d) if d.is_empty() => {
                        println!("mirrors ok (canon == .cursor + .opencode copies)");
                        ExitCode::SUCCESS
                    }
                    Ok(d) => {
                        for x in d {
                            eprintln!("drift: {x}");
                        }
                        ExitCode::FAILURE
                    }
                    Err(e) => {
                        eprintln!("mirrors --check: {e}");
                        ExitCode::FAILURE
                    }
                }
            } else {
                match xtask::sync_skill_mirrors(&root) {
                    Ok(names) => {
                        for n in names {
                            println!("mirrored {n}");
                        }
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("mirrors: {e}");
                        ExitCode::FAILURE
                    }
                }
            }
        }
        "bump" => {
            let mut band: Option<u32> = env::var("GSV_BAND").ok().and_then(|s| s.parse().ok());
            let mut toml = root.join("Cargo.toml");
            let mut i = 0;
            while i < args.len() {
                if args[i] == "--band" {
                    i += 1;
                    band = args.get(i).and_then(|s| s.parse().ok());
                } else if !args[i].starts_with('-') {
                    toml = PathBuf::from(&args[i]);
                }
                i += 1;
            }
            let Some(band) = band else {
                eprintln!("gsv-bump-version: missing --band (or GSV_BAND)");
                return ExitCode::FAILURE;
            };
            match fingerprint::bump_package_version(&toml, band) {
                Ok(ver) => match vision::lockstep_queue_for_band(&root, band) {
                    Ok((last, next)) => {
                        println!("gsv-bump-version: {ver}");
                        println!("gsv-bump-version: queue last {last} next {next}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("gsv-bump-version: {ver} (queue lockstep failed: {e})");
                        ExitCode::FAILURE
                    }
                },
                Err(e) => {
                    eprintln!("gsv-bump-version: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "fingerprint" => {
            let mut model: Option<String> = None;
            let mut i = 0;
            while i < args.len() {
                if args[i] == "--model" {
                    i += 1;
                    model = args.get(i).cloned();
                }
                i += 1;
            }
            match fingerprint::record_from_env(&root, None, None, model.as_deref()) {
                Ok((_, msg)) => {
                    print!("{msg}");
                    let _ = std::io::Write::flush(&mut std::io::stdout());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        "fingerprint-recheck" => {
            let issues = fingerprint::recheck(&root);
            println!("issues: {}", issues.len());
            for issue in &issues {
                println!(
                    "  {} line={} head={:?} {}",
                    issue.kind, issue.line, issue.git_head, issue.detail
                );
            }
            ExitCode::SUCCESS
        }
        "fingerprint-dedup" => match fingerprint::dedup_jsonl(&root) {
            Ok(removed) => {
                println!("dedup: removed {removed} duplicate rows");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("fingerprint-dedup: {e}");
                ExitCode::FAILURE
            }
        },
        "record-speed" => {
            let skip = args.iter().any(|a| a == "--skip-run");
            match xtask::record_speed(&root, skip) {
                Ok(0) => ExitCode::SUCCESS,
                Ok(_) => ExitCode::FAILURE,
                Err(e) => {
                    eprintln!("record-speed: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "record-rust" => {
            let skip = args.iter().any(|a| a == "--skip-run");
            let ci = args.iter().any(|a| a == "--ci");
            match xtask::record_rust(&root, skip, ci) {
                Ok(0) => ExitCode::SUCCESS,
                Ok(_) => ExitCode::FAILURE,
                Err(e) => {
                    eprintln!("record-rust: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "sys-history" => match xtask::record_sys(&root) {
            Ok(0) => ExitCode::SUCCESS,
            Ok(_) => ExitCode::FAILURE,
            Err(e) => {
                eprintln!("sys-history: {e}");
                ExitCode::FAILURE
            }
        },
        "status" => {
            let base = base_url_arg(&args);
            let json_out = args.iter().any(|a| a == "--json");
            let (text, ok) = xtask::status_render(&root, &base, json_out);
            print!("{text}");
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "alive-watch" => {
            let base = base_url_arg(&args);
            let every = flag_value(&args, "--every")
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            let count = flag_value(&args, "--count")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(1);
            let (text, rc) = xtask::alive_watch(&base, every, count);
            print!("{text}");
            if rc == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "cycle-watch" => {
            let base = base_url_arg(&args);
            let every = flag_value(&args, "--every")
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            let count = flag_value(&args, "--count")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(1);
            let alert = args.iter().any(|a| a == "--alert");
            let t = gsv::boxes::xtask::CycleWatchThresholds {
                hourly: flag_value(&args, "--hourly")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(10),
                ten_min: flag_value(&args, "--ten-min")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(3),
                blackout_secs: flag_value(&args, "--blackout-secs")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(180),
                quiet_secs: flag_value(&args, "--quiet-secs")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(900),
                alert_rate_limit_secs: flag_value(&args, "--alert-rate-limit-secs")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(1800),
            };
            // --count 0 = infinite loop (periodic use; `--every N` period).
            let cap: u64 = if count == 0 { u64::MAX } else { count as u64 };
            if count == 0 {
                // Dedup marker: an already-running infinite watcher keeps the
                // lock fresh (touched on every tick); a new instance exits early.
                let lock = root.join("data").join("cycle_watch.lock");
                if let Ok(m) = lock.metadata() {
                    let age = m
                        .modified()
                        .map(|t| t.elapsed().unwrap_or_default())
                        .unwrap_or_default();
                    if age.as_secs() < 1200 {
                        println!(
                            "cycle-watch: already running (data/cycle_watch.lock age {}s) — exiting",
                            age.as_secs()
                        );
                        return ExitCode::SUCCESS;
                    }
                }
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let _ = std::fs::write(&lock, ts.to_string());
            }
            let mut last_rc = 0;
            let verbose = count != 0;
            for i in 0..cap {
                let (text, rc) = xtask::cycle_watch(&root, &base, &t, alert, verbose);
                print!("{text}");
                last_rc = rc;
                if i + 1 < cap && every > 0 {
                    std::thread::sleep(std::time::Duration::from_secs(every));
                }
            }
            if last_rc == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "report" => {
            let days = flag_value(&args, "--days")
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(7)
                .max(1);
            match xtask::report_build(&root, days) {
                Ok(md) => {
                    if let Some(out) = flag_value(&args, "--out") {
                        match std::fs::write(&out, &md) {
                            Ok(()) => {
                                println!("report: wrote {out}");
                                ExitCode::SUCCESS
                            }
                            Err(e) => {
                                eprintln!("report: write {out}: {e}");
                                ExitCode::FAILURE
                            }
                        }
                    } else {
                        print!("{md}");
                        ExitCode::SUCCESS
                    }
                }
                Err(e) => {
                    eprintln!("report: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "inventory" => {
            // GEN-0 (format-hygiene plan): default root = parent of this repo
            // (the environment level, e.g. S:/rust); `--root` overrides.
            let scan_root = flag_value(&args, "--root")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    root.parent()
                        .map(PathBuf::from)
                        .unwrap_or_else(|| root.clone())
                });
            if args.iter().any(|a| a == "--tracked") {
                for line in inventory::tracked_listing(&scan_root) {
                    println!("{line}");
                }
                ExitCode::SUCCESS
            } else {
                let inv = inventory::scan(&scan_root);
                if args.iter().any(|a| a == "--json") {
                    println!("{}", inv.to_json());
                } else {
                    print!("{}", inv.render());
                }
                ExitCode::SUCCESS
            }
        }
        "mirror-inventory" => {
            let verify = args.iter().any(|a| a == "--verify");
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let inv = gsv::boxes::weight_store::mirror_inventory(&data_dir, verify);
            println!(
                "{}",
                serde_json::to_string_pretty(&inv).unwrap_or_else(|_| "{}".to_string())
            );
            ExitCode::SUCCESS
        }
        "vision-canary" => {
            // GASV-G32: register a Q4_K vision-projector tensor from the mirror
            // and run a weights_matvec canary on the live Min cluster.
            let artifact = match flag_value(&args, "--artifact").map(PathBuf::from) {
                Some(p) => p,
                None => {
                    eprintln!("usage: cargo xtask vision-canary --artifact <gguf> --tensor <name> [--label N] [--shards N] [--hub URL]");
                    return ExitCode::FAILURE;
                }
            };
            let tensor = flag_value(&args, "--tensor").unwrap_or_default();
            if tensor.is_empty() {
                eprintln!("vision-canary: --tensor is required");
                return ExitCode::FAILURE;
            }
            let label =
                flag_value(&args, "--label").unwrap_or_else(|| tensor.replace(['.', '/'], "_"));
            let hub =
                flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".to_string());
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(4);
            let chunk_bytes = flag_value(&args, "--chunk-bytes")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(4 * 1024 * 1024);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(180);
            let opts = gsv::boxes::vision_canary::CanaryOpts {
                artifact: &artifact,
                tensor: &tensor,
                label: &label,
                hub: &hub,
                data_dir: &data_dir,
                rusty: &rusty,
                shards,
                chunk_bytes,
                wait_secs,
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("vision-canary: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match rt.block_on(gsv::boxes::vision_canary::report(&opts)) {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v["ok"].as_bool() == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("vision-canary: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "vision-forward" => {
            // GASV-G33: run a 2-token Q4_K vision-block forward on the cluster.
            let artifact = match flag_value(&args, "--artifact").map(PathBuf::from) {
                Some(p) => p,
                None => {
                    eprintln!("usage: cargo xtask vision-forward --artifact <gguf> [--image <png>] [--image-tokens N] [--out <f32>] [--checkpoint <json>] [--resume <json>] [--blocks N] [--shards N] [--hub URL]");
                    return ExitCode::FAILURE;
                }
            };
            let hub =
                flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".to_string());
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let scratch = root.join("target").join("vision_forward");
            let blocks = flag_value(&args, "--blocks")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(8);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(180);
            let image = flag_value(&args, "--image").map(PathBuf::from);
            let image_tokens = flag_value(&args, "--image-tokens")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let out = flag_value(&args, "--out").map(PathBuf::from);
            let resume = flag_value(&args, "--resume").map(PathBuf::from);
            let checkpoint = flag_value(&args, "--checkpoint").map(PathBuf::from);
            let opts = gsv::boxes::vision_forward::ForwardOpts {
                artifact: &artifact,
                image: image.as_deref(),
                image_tokens,
                hub: &hub,
                data_dir: &data_dir,
                rusty: &rusty,
                scratch: &scratch,
                blocks,
                shards,
                wait_secs,
                out: out.as_deref(),
                resume: resume.as_deref(),
                checkpoint: checkpoint.as_deref(),
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("vision-forward: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match rt.block_on(gsv::boxes::vision_forward::report(&opts)) {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v["ok"].as_bool() == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("vision-forward: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-bench" => {
            // GASV benchmark lane: Q4_K MoE tensor throughput/routing on the
            // live three-device cluster, recorded as JSONL for tuning.
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-versus-ai/gsv-versus-ai-full-q4k.gguf")
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let hub = flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".into());
            let tensor = flag_value(&args, "--tensor")
                .unwrap_or_else(|| "blk.0.ffn_gate_exps.weight".into());
            let dims: Vec<u64> = flag_value(&args, "--dims")
                .unwrap_or_else(|| "2048,512,256".into())
                .split(',')
                .filter_map(|s| s.trim().parse::<u64>().ok())
                .collect();
            let dims = if dims.len() == 3 {
                [dims[0], dims[1], dims[2]]
            } else {
                [2048, 512, 256]
            };
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(8);
            let iters = flag_value(&args, "--iters")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(3);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(600);
            let out = flag_value(&args, "--out")
                .map(PathBuf::from)
                .unwrap_or_else(|| data_dir.join("moe_bench.jsonl"));
            let resume_group = flag_value(&args, "--group");
            let opts = gsv::boxes::moe_bench::BenchOpts {
                artifact: &artifact,
                rusty: &rusty,
                data_dir: &data_dir,
                hub: &hub,
                tensor: &tensor,
                dims,
                shards,
                iters,
                wait_secs,
                out: &out,
                resume_group,
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("moe-bench: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match rt.block_on(gsv::boxes::moe_bench::report(&opts)) {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v["ok"].as_bool() == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("moe-bench: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-expert-canary" => {
            // FWD-2: register one Q4_K expert byte range + one-shot weights_matvec
            // canary on the live cluster; verify max_err_model < 1e-4.
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-versus-ai/gsv-versus-ai-full-q4k.gguf")
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let hub = flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".into());
            let layer = flag_value(&args, "--layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let expert = flag_value(&args, "--expert")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(17);
            let role = match flag_value(&args, "--role").as_deref().unwrap_or("gate") {
                "gate" => gsv::boxes::moe_forward::ExpertRole::Gate,
                "up" => gsv::boxes::moe_forward::ExpertRole::Up,
                "down" => gsv::boxes::moe_forward::ExpertRole::Down,
                other => {
                    eprintln!("moe-expert-canary: unknown role {other}");
                    return ExitCode::FAILURE;
                }
            };
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(300);
            let addr = gsv::boxes::moe_forward::ExpertAddr {
                layer,
                expert,
                role,
            };
            let offsets = match gsv::boxes::moe_forward::manifest_offsets(&rusty, &artifact) {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("moe-expert-canary: manifest: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let (tensor_start, gt) = match offsets.get(&addr.tensor_name()) {
                Some(v) => *v,
                None => {
                    eprintln!("moe-expert-canary: no tensor {}", addr.tensor_name());
                    return ExitCode::FAILURE;
                }
            };
            let (start, end) = match addr.byte_range(tensor_start, 0) {
                Some(v) => v,
                None => {
                    eprintln!("moe-expert-canary: no byte range for {}", addr.alias());
                    return ExitCode::FAILURE;
                }
            };
            let reg = match gsv::boxes::moe_forward::register_expert_range(
                &data_dir,
                &artifact,
                &addr.alias(),
                start,
                (end - start) as usize,
                gt,
            ) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("moe-expert-canary: register: {e}");
                    return ExitCode::FAILURE;
                }
            };
            // Register with the hub under artifact alias, dims [rows, cols].
            let dims = addr.dims();
            let client = match reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("moe-expert-canary: client: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let base = hub.trim_end_matches('/');
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("moe-expert-canary: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if let Err(e) = rt.block_on(async {
                let r = client
                    .post(format!("{base}/api/wgpu/weights/register_tensor"))
                    .json(&serde_json::json!({
                        "tensor": addr.alias(), "dims": [dims[0], dims[1]],
                        "chunks": [reg["key"]], "source": "artifact",
                        "dtype": if gt == 14 { "q6_k" } else { "q4_k" }, "ggml_type": gt,
                        "bytes": end - start,
                    }))
                    .send()
                    .await
                    .map_err(|e| format!("register post: {e}"))?;
                let v: serde_json::Value =
                    r.json().await.map_err(|e| format!("register json: {e}"))?;
                if v.get("ok").and_then(serde_json::Value::as_bool) == Some(false) {
                    return Err(format!(
                        "register: {}",
                        v.get("error")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("?")
                    ));
                }
                Ok::<(), String>(())
            }) {
                eprintln!("moe-expert-canary: {e}");
                return ExitCode::FAILURE;
            }
            let cols = dims[1] as usize;
            let enq = match rt.block_on(gsv::boxes::moe_forward::enqueue_expert_canary(
                &client,
                base,
                &addr.alias(),
                cols,
                shards,
            )) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("moe-expert-canary: enqueue: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let gid = enq["group_id"].as_str().unwrap_or("?").to_string();
            println!(
                "FWD-2 canary {} e{} group={} route={}",
                addr.tensor_name(),
                expert,
                gid,
                enq["route_peers"]
            );
            match rt.block_on(gsv::boxes::moe_forward::collect_canary(
                &client, base, &gid, wait_secs,
            )) {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    let err = v["max_err_model"].as_f64().unwrap_or(f64::MAX);
                    if v["ok"].as_bool() == Some(true) && err < 1e-4 {
                        ExitCode::SUCCESS
                    } else {
                        eprintln!("moe-expert-canary: max_err {err} >= 1e-4");
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("moe-expert-canary: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-gguf-tensors" => {
            // Read-only GGUF tensor inventory (local). No python.
            let gguf = flag_value(&args, "--gguf").map(std::path::PathBuf::from);
            let filter = flag_value(&args, "--filter").unwrap_or_default();
            let limit = flag_value(&args, "--limit")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(200);
            let Some(gguf) = gguf else {
                eprintln!("moe-gguf-tensors: --gguf <file.gguf> [--filter <substr>] [--limit N]");
                return ExitCode::FAILURE;
            };
            fn ru32(f: &mut std::fs::File) -> Result<u32, String> {
                use std::io::Read;
                let mut b = [0u8; 4];
                f.read_exact(&mut b).map_err(|e| e.to_string())?;
                Ok(u32::from_le_bytes(b))
            }
            fn ru64(f: &mut std::fs::File) -> Result<u64, String> {
                use std::io::Read;
                let mut b = [0u8; 8];
                f.read_exact(&mut b).map_err(|e| e.to_string())?;
                Ok(u64::from_le_bytes(b))
            }
            fn rstr(f: &mut std::fs::File) -> Result<String, String> {
                use std::io::Read;
                let len = ru64(f)? as usize;
                let mut b = vec![0u8; len];
                f.read_exact(&mut b).map_err(|e| e.to_string())?;
                Ok(String::from_utf8_lossy(&b).to_string())
            }
            fn skip_val(f: &mut std::fs::File, vtype: u32) -> Result<(), String> {
                use std::io::{Seek, SeekFrom};
                match vtype {
                    0 | 1 | 7 => {
                        f.seek(SeekFrom::Current(1)).map_err(|e| e.to_string())?;
                    }
                    2 | 3 => {
                        f.seek(SeekFrom::Current(2)).map_err(|e| e.to_string())?;
                    }
                    4..=6 => {
                        f.seek(SeekFrom::Current(4)).map_err(|e| e.to_string())?;
                    }
                    10..=12 => {
                        f.seek(SeekFrom::Current(8)).map_err(|e| e.to_string())?;
                    }
                    8 => {
                        let _ = rstr(f)?;
                    }
                    9 => {
                        let et = ru32(f)?;
                        let n = ru64(f)?;
                        for _ in 0..n {
                            skip_val(f, et)?;
                        }
                    }
                    _ => return Err(format!("bad gguf vtype {vtype}")),
                }
                Ok(())
            }
            let mut f = match std::fs::File::open(&gguf) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("moe-gguf-tensors: open: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let mut magic = [0u8; 4];
            if let Err(e) = std::io::Read::read_exact(&mut f, &mut magic) {
                eprintln!("read: {e}");
                return ExitCode::FAILURE;
            }
            if &magic != b"GGUF" {
                eprintln!("not GGUF");
                return ExitCode::FAILURE;
            }
            let _ver = match ru32(&mut f) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let tensor_count = match ru64(&mut f) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let kv_count = match ru64(&mut f) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            for _ in 0..kv_count {
                let _k = match rstr(&mut f) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                };
                let vt = match ru32(&mut f) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                };
                if let Err(e) = skip_val(&mut f, vt) {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            }
            let mut shown = 0usize;
            for _ in 0..tensor_count {
                let name = match rstr(&mut f) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                };
                let nd = match ru32(&mut f) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                };
                let mut dims = Vec::new();
                for _ in 0..nd {
                    dims.push(match ru64(&mut f) {
                        Ok(v) => v,
                        Err(e) => {
                            eprintln!("{e}");
                            return ExitCode::FAILURE;
                        }
                    });
                }
                let dtype = match ru32(&mut f) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                };
                let _off = match ru64(&mut f) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                };
                if filter.is_empty() || name.contains(&filter) {
                    println!("{}\t{:?}\tdtype={}", name, dims, dtype);
                    shown += 1;
                    if shown >= limit {
                        break;
                    }
                }
            }
            eprintln!(
                "--- shown={} tensor_count={} kv_count={}",
                shown, tensor_count, kv_count
            );
            ExitCode::SUCCESS
        }
        "moe-pack" => {
            // LOAD-1: build one expert-major pack layer on the mirror.
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-versus-ai/gsv-versus-ai-full-q4k.gguf")
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let out = flag_value(&args, "--out")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("L:/gsv_mirror/models/gsv-versus-ai/expert-pack"));
            let layer = flag_value(&args, "--layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let offsets = match gsv::boxes::moe_forward::manifest_offsets_split(&rusty, &artifact) {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("moe-pack: manifest: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match gsv::boxes::moe_pack::pack_layer_split(
                &out,
                layer,
                &offsets,
                gsv::boxes::moe_forward::N_EXPERTS,
            ) {
                Ok(manifest) => {
                    let manifest_path = out.join(format!("manifest-L{layer:02}.json"));
                    if let Err(e) = std::fs::write(
                        &manifest_path,
                        serde_json::to_string_pretty(&manifest).unwrap_or_default(),
                    ) {
                        eprintln!("moe-pack: manifest write: {e}");
                        return ExitCode::FAILURE;
                    }
                    println!(
                        "moe-pack layer {layer}: {} experts, {} bytes -> {}",
                        manifest["experts"],
                        manifest["bytes"],
                        manifest_path.display()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("moe-pack: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-forward-all" => {
            // FWD-8: 40-layer numerics-only FFN chain with --pack.
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-versus-ai/gsv-versus-ai-full-q4k.gguf")
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let hub = flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".into());
            let start = flag_value(&args, "--start-layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let layers = flag_value(&args, "--layers")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(40);
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(300);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(1);
            let pack_dir = flag_value(&args, "--pack").map(PathBuf::from);
            let client = match reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("moe-forward-all: client: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("moe-forward-all: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match rt.block_on(gsv::boxes::moe_forward::report_all_layers(
                &client,
                &hub,
                &data_dir,
                &artifact,
                &rusty,
                start,
                layers,
                shards,
                wait_secs,
                seed,
                pack_dir.as_deref(),
            )) {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v["ok"].as_bool() == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("moe-forward-all: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-hotset" => {
            // FWD-7: profile-derived dynamic hot-expert cache plan (no cluster).
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-versus-ai/gsv-versus-ai-full-q4k.gguf")
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let layer = flag_value(&args, "--layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let tokens = flag_value(&args, "--tokens")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(64);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(1);
            let budget_mb = flag_value(&args, "--budget-mb")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(256);
            let free_mb = flag_value(&args, "--free-mb")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(1700); // hub free RAM (~1.7 GB)
            let reserve_mb = flag_value(&args, "--reserve-mb")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(512);
            let router =
                match gsv::boxes::moe_forward::load_router_f32(&data_dir, &artifact, &rusty, layer)
                {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("moe-hotset: router: {e}");
                        return ExitCode::FAILURE;
                    }
                };
            let profile = match gsv::boxes::moe_forward::routing_profile(&router, tokens, seed) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("moe-hotset: profile: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let phase = flag_value(&args, "--phase").unwrap_or_else(|| "prefill".into());
            let set = gsv::boxes::moe_forward::HotExpertSet::from_profile_phase(
                &profile,
                budget_mb * 1024 * 1024,
                free_mb * 1024 * 1024,
                reserve_mb * 1024 * 1024,
                &phase,
            );
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "layer": layer, "tokens": tokens, "seed": seed, "phase": phase,
                    "routing": profile,
                    "hotset": set.to_value(),
                    "no_quality_claim": true,
                }))
                .unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        "moe-routing-profile" => {
            // FWD-6: multi-token routing Gini/entropy profile on the hub,
            // using truly varying hidden vectors (no cluster, no quality claim).
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-versus-ai/gsv-versus-ai-full-q4k.gguf")
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let layer = flag_value(&args, "--layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let tokens = flag_value(&args, "--tokens")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(64);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(1);
            let router =
                match gsv::boxes::moe_forward::load_router_f32(&data_dir, &artifact, &rusty, layer)
                {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("moe-routing-profile: router: {e}");
                        return ExitCode::FAILURE;
                    }
                };
            match gsv::boxes::moe_forward::routing_profile(&router, tokens, seed) {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("moe-routing-profile: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-shexp-mesh-forward" => {
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(
                        "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf",
                    )
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let hub = flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".into());
            let layer = flag_value(&args, "--layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(18);
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(180);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(7.0);
            let hidden: Vec<f64> = (0..2048)
                .map(|i| ((i as f64) * 0.001 * seed).sin())
                .collect();
            let client = match reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("moe-shexp-mesh-forward: client: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("moe-shexp-mesh-forward: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let res = rt.block_on(gsv::boxes::moe_forward::shexp_mesh_gated_forward(
                &client, &hub, &data_dir, &rusty, &artifact, layer, &hidden, shards, wait_secs,
            ));
            match res {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("moe-shexp-mesh-forward: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-shexp-mesh-canary" => {
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(
                        "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf",
                    )
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let hub = flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".into());
            let layer = flag_value(&args, "--layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(18);
            let role = flag_value(&args, "--role").unwrap_or_else(|| "gate".into());
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(180);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(7.0);
            let client = match reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("moe-shexp-mesh-canary: client: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("moe-shexp-mesh-canary: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let res = rt.block_on(gsv::boxes::moe_forward::shexp_mesh_matvec_canary(
                &client, &hub, &data_dir, &rusty, &artifact, layer, &role, shards, wait_secs, seed,
            ));
            match res {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("moe-shexp-mesh-canary: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-real-forward-mesh-all" => {
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(
                        "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf",
                    )
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let pack_dir = flag_value(&args, "--pack")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack")
                });
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let hub = flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".into());
            let start_layer = flag_value(&args, "--start-layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let layers = flag_value(&args, "--layers")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(2);
            let top_n = flag_value(&args, "--top")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(2);
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(180);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(7.0);
            let out = flag_value(&args, "--out").map(PathBuf::from);
            let client = match reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("moe-real-forward-mesh-all: client: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("moe-real-forward-mesh-all: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let mesh_shexp = args.iter().any(|a| a == "--mesh-shexp");
            let res = rt.block_on(gsv::boxes::moe_forward::real_forward_mesh_all(
                &client,
                &hub,
                &data_dir,
                &rusty,
                &artifact,
                &pack_dir,
                start_layer,
                layers,
                seed,
                top_n,
                shards,
                wait_secs,
                out.as_deref(),
                mesh_shexp,
            ));
            match res {
                Ok(v) => {
                    let txt = serde_json::to_string_pretty(&v).unwrap_or_default();
                    if let Some(p) = out {
                        let _ = std::fs::write(&p, &txt);
                        eprintln!("wrote {}", p.display());
                    }
                    println!("{txt}");
                    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("moe-real-forward-mesh-all: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-real-forward-mesh" => {
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(
                        "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf",
                    )
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let pack_dir = flag_value(&args, "--pack")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack")
                });
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let hub = flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".into());
            let layer = flag_value(&args, "--layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let top_n = flag_value(&args, "--top")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(2);
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(180);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(7.0);
            let hidden: Vec<f64> = (0..2048)
                .map(|i| ((i as f64) * 0.001 * seed).sin())
                .collect();
            let client = match reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("moe-real-forward-mesh: client: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("moe-real-forward-mesh: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let mesh_shexp = args.iter().any(|a| a == "--mesh-shexp");
            let res = rt.block_on(gsv::boxes::moe_forward::real_forward_mesh_layer(
                &client, &hub, &data_dir, &rusty, &artifact, &pack_dir, layer, &hidden, top_n,
                shards, wait_secs, mesh_shexp,
            ));
            match res {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("moe-real-forward-mesh: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-real-mesh-canary" => {
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(
                        "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf",
                    )
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let pack_dir = flag_value(&args, "--pack")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack")
                });
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let hub = flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".into());
            let layer = flag_value(&args, "--layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let expert = flag_value(&args, "--expert")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(180);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(7.0);
            let hidden: Vec<f64> = (0..2048)
                .map(|i| ((i as f64) * 0.001 * seed).sin())
                .collect();
            let client = match reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("moe-real-mesh-canary: client: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("moe-real-mesh-canary: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let res = rt.block_on(async {
                let offsets = gsv::boxes::moe_forward::manifest_offsets_split(&rusty, &artifact)?;
                let registered = std::collections::HashSet::new();
                gsv::boxes::moe_forward::run_expert_real_mesh(
                    &client,
                    &hub,
                    &data_dir,
                    &artifact,
                    &offsets,
                    &registered,
                    Some(&pack_dir),
                    layer,
                    expert,
                    shards,
                    wait_secs,
                    &hidden,
                )
                .await
            });
            match res {
                Ok((out, max_err)) => {
                    let v = serde_json::json!({"ok": out.iter().all(|v| v.is_finite()), "layer":layer, "expert":expert, "max_err_model": max_err, "out_len": out.len(), "all_finite": out.iter().all(|v| v.is_finite()), "out_head": &out[..out.len().min(8)], "numerics_only": true});
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("moe-real-mesh-canary: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-real-forward-all" => {
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(
                        "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf",
                    )
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let pack_dir = flag_value(&args, "--pack")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack")
                });
            let start_layer = flag_value(&args, "--start-layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let layers = flag_value(&args, "--layers")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(3);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(7.0);
            match gsv::boxes::moe_forward::real_forward_reference_all(
                &rusty,
                &artifact,
                &pack_dir,
                start_layer,
                layers,
                seed,
            ) {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("moe-real-forward-all: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-real-forward" => {
            // B4f: hub-only real-orientation reference forward (no mesh).
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(
                        "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf",
                    )
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let pack_dir = flag_value(&args, "--pack")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack")
                });
            let layer = flag_value(&args, "--layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(7.0);
            let hidden: Vec<f64> = (0..2048)
                .map(|i| ((i as f64) * 0.001 * seed).sin())
                .collect();
            match gsv::boxes::moe_forward::real_forward_reference_layer(
                &rusty, &artifact, &pack_dir, layer, &hidden,
            ) {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("moe-real-forward: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "moe-forward" => {
            // FWD-4: one-layer coherent MoE forward (router -> top-8 ->
            // gate/up/down -> combine), numerics only. Not a model answer.
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-versus-ai/gsv-versus-ai-full-q4k.gguf")
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let hub = flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".into());
            let layer = flag_value(&args, "--layer")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(300);
            let seed = flag_value(&args, "--seed")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(1.0);
            let pack_dir = flag_value(&args, "--pack").map(PathBuf::from);
            let client = match reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("moe-forward: client: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("moe-forward: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match rt.block_on(gsv::boxes::moe_forward::report_one_layer(
                &client,
                &hub,
                &data_dir,
                &artifact,
                &rusty,
                layer,
                shards,
                wait_secs,
                seed,
                pack_dir.as_deref(),
                None,
            )) {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v["ok"].as_bool() == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("moe-forward: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "vision-chat" => {
            // GASV-G43: one command image -> Q4_K vision on the WGPU cluster ->
            // qwen35 text core via rusty-engine `--vision-prefix`.
            let image = match flag_value(&args, "--image").map(PathBuf::from) {
                Some(p) => p,
                None => {
                    eprintln!("usage: cargo xtask vision-chat --image <png> (--prompt <text> | --prompt-file <path>) [--artifact <q4k>] [--text-model <gguf>] [--image-tokens N] [--vision-at N] [--blocks N]");
                    return ExitCode::FAILURE;
                }
            };
            let mut prompt =
                flag_value(&args, "--prompt").unwrap_or_else(|| "Describe the image".into());
            if let Some(pf) = flag_value(&args, "--prompt-file").map(PathBuf::from) {
                prompt = std::fs::read_to_string(&pf)
                    .unwrap_or_else(|e| panic!("prompt file {}: {e}", pf.display()))
                    .trim()
                    .to_string();
            }
            let artifact = flag_value(&args, "--artifact")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("L:/gsv_mirror/models/gsv-versus-ai/minicpm1b-vision-q4k.gguf")
                });
            let text_model = flag_value(&args, "--text-model")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from("S:/rust/rusty-engine/data/models/MiniCPM-V-4_7-1B-Q4_K_M.gguf")
                });
            let rusty = flag_value(&args, "--rusty")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("S:/rust/rusty-engine/target/debug/rusty.exe"));
            let hub = flag_value(&args, "--hub").unwrap_or_else(|| "http://127.0.0.1:9999".into());
            let data_dir = flag_value(&args, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("data"));
            let scratch = root.join("target").join("vision_chat");
            let image_tokens = flag_value(&args, "--image-tokens")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(4);
            let vision_at = flag_value(&args, "--vision-at")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(3);
            let blocks = flag_value(&args, "--blocks")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            let shards = flag_value(&args, "--shards")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(2);
            let wait_secs = flag_value(&args, "--wait-secs")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(600);
            let max_tokens = flag_value(&args, "--max-tokens")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(16);
            let prefix = data_dir.join("vision_chat_prefix.f32");
            let fwd = gsv::boxes::vision_forward::ForwardOpts {
                artifact: &artifact,
                image: Some(image.as_path()),
                image_tokens,
                hub: &hub,
                data_dir: &data_dir,
                rusty: &rusty,
                scratch: &scratch,
                blocks,
                shards,
                wait_secs,
                out: Some(prefix.as_path()),
                resume: None,
                checkpoint: None,
            };
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("vision-chat: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let vision = match rt.block_on(gsv::boxes::vision_forward::report(&fwd)) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("vision-chat: vision forward: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let run = Command::new(&rusty)
                .args([
                    "run",
                    "-m",
                    &text_model.to_string_lossy(),
                    "--vision-prefix",
                    &prefix.to_string_lossy(),
                    "--vision-at",
                    &vision_at.to_string(),
                    "-p",
                    &prompt,
                    "--max-tokens",
                    &max_tokens.to_string(),
                ])
                .output();
            let answer = match run {
                Ok(o) => {
                    let raw = String::from_utf8_lossy(&o.stdout).trim().to_string();
                    let out = raw
                        .split_once("] ")
                        .map(|(_, s)| s.trim().to_string())
                        .unwrap_or(raw);
                    if !o.status.success() {
                        eprintln!(
                            "vision-chat: rusty run failed: {}",
                            String::from_utf8_lossy(&o.stderr).trim()
                        );
                        return ExitCode::FAILURE;
                    }
                    out
                }
                Err(e) => {
                    eprintln!("vision-chat: rusty spawn: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let result = json!({
                "ok": vision["ok"].as_bool().unwrap_or(false),
                "image": image.to_string_lossy(),
                "prompt": prompt,
                "vision": {
                    "blocks": vision["geometry"]["blocks_run"].clone(),
                    "prefix_tokens": vision["prefix_tokens"].clone(),
                    "cluster_ops": vision["cluster_ops"].clone(),
                    "max_abs": vision["max_abs"].clone(),
                    "wall_secs": vision["wall_secs"].clone(),
                },
                "vision_at": vision_at,
                "answer": answer,
                "no_quality_claim": true,
            });
            println!(
                "{}",
                serde_json::to_string_pretty(&result).unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        "vision-recheck" => {
            // GASV-G39: re-evaluate a saved forward result without re-running it.
            let file = match flag_value(&args, "--file").map(PathBuf::from) {
                Some(p) => p,
                None => {
                    eprintln!("usage: cargo xtask vision-recheck --file <saved.json>");
                    return ExitCode::FAILURE;
                }
            };
            match gsv::boxes::vision_forward::recheck_file(&file) {
                Ok(v) => {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                    if v["ok"].as_bool() == Some(true) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(e) => {
                    eprintln!("vision-recheck: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "gasv-publish-check" => {
            let artifact = flag_value(&args, "--artifact").map(PathBuf::from);
            let manifest = flag_value(&args, "--manifest").map(PathBuf::from);
            let dest = flag_value(&args, "--dest")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("L:/gsv_mirror/models/gsv-versus-ai"));
            let mut errors: Vec<String> = Vec::new();
            let mut artifact_info = serde_json::Value::Null;
            let mut manifest_info = serde_json::Value::Null;
            if let Some(p) = &artifact {
                match std::fs::metadata(p) {
                    Ok(m) => {
                        let sha = gsv::boxes::weight_store::sha256_file(p).ok();
                        artifact_info = serde_json::json!({
                            "path": p.display().to_string(),
                            "exists": true,
                            "bytes": m.len(),
                            "sha256": sha,
                        });
                    }
                    Err(e) => errors.push(format!("artifact: {}: {e}", p.display())),
                }
            } else {
                errors.push("missing --artifact <path>".to_string());
            }
            if let Some(p) = &manifest {
                match std::fs::read_to_string(p) {
                    Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
                        Ok(v) => {
                            let sha = gsv::boxes::weight_store::sha256_file(p).ok();
                            let schema =
                                v.get("schema").and_then(|x| x.as_str()).map(str::to_string);
                            manifest_info = serde_json::json!({
                                "path": p.display().to_string(),
                                "exists": true,
                                "sha256": sha,
                                "schema": schema,
                                "tensor_count": v.get("tensor_count").or_else(|| v.get("n_tensors")),
                            });
                        }
                        Err(e) => errors.push(format!("manifest json: {}: {e}", p.display())),
                    },
                    Err(e) => errors.push(format!("manifest: {}: {e}", p.display())),
                }
            } else {
                errors.push("missing --manifest <path>".to_string());
            }
            let ok = errors.is_empty();
            let out = serde_json::json!({
                "ok": ok,
                "dry_run": true,
                "owner_gated_publish": true,
                "no_git_weights": true,
                "dest": dest.display().to_string(),
                "artifact": artifact_info,
                "manifest": manifest_info,
                "errors": errors,
                "note": "D4 publish is owner-gated and allowed only after eval gate; this command never copies."
            });
            println!(
                "{}",
                serde_json::to_string_pretty(&out).unwrap_or_else(|_| "{}".to_string())
            );
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
        "record-scenario-bench" => match xtask::record_scenario_bench(&root) {
            Ok(0) => ExitCode::SUCCESS,
            Ok(_) => ExitCode::FAILURE,
            Err(e) => {
                eprintln!("record-scenario-bench: {e}");
                ExitCode::FAILURE
            }
        },
        "eco-check" => {
            let json_out = args.iter().any(|a| a == "--json");
            let r = gsv::boxes::eco_check::report(&root);
            if json_out {
                println!("{}", serde_json::to_string_pretty(&r).unwrap_or_default());
            } else {
                println!(
                    "eco-check pin={} ok1_100={} products={} registered={} fm_rows={} rev={} next={}",
                    r["toolchain"]["pin"].as_str().unwrap_or("?"),
                    r["toolchain"]["ok_1_100"],
                    r["products"]["discovered"],
                    r["products"]["registered"],
                    r["fm"]["row_count"],
                    r["vision"]["rev"],
                    r["vision"]["next"].as_str().unwrap_or("?"),
                );
            }
            if r["ok"].as_bool().unwrap_or(false) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "sync" => {
            let check = args.iter().any(|a| a == "--check");
            match xtask::vision_sync(&root, check) {
                Ok(m) => {
                    println!("{m}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprint!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        "vault-note" => {
            let mut band: Option<u32> = None;
            let mut title = String::from("Drain Note");
            let mut summary = String::new();
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "--band" => {
                        i += 1;
                        band = args.get(i).and_then(|s| s.parse().ok());
                        i += 1;
                    }
                    flag @ ("--title" | "--summary") => {
                        i += 1;
                        let mut parts: Vec<String> = Vec::new();
                        while i < args.len() && !args[i].starts_with('-') {
                            parts.push(args[i].clone());
                            i += 1;
                        }
                        let joined = parts.join(" ");
                        if !joined.is_empty() {
                            if flag == "--title" {
                                title = joined;
                            } else {
                                summary = joined;
                            }
                        }
                    }
                    _ => i += 1,
                }
            }
            match xtask::vault_note(&root, band, &title, &summary) {
                Ok(m) => {
                    println!("{m}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("vault-note: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "intel" => {
            let data = root.join("data");
            let json = args.iter().any(|a| a == "--json");
            let dry = args.iter().any(|a| a == "--dry-run")
                || env::var("GSV_RUSTSEC_DRY_RUN").as_deref() == Ok("1");
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("intel: runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let report = if dry {
                gsv::boxes::rust_intel::collect_dry()
            } else {
                rt.block_on(gsv::boxes::rust_intel::collect_live(&root))
            };
            if let Err(e) = gsv::boxes::rust_intel::save(&data, &report) {
                eprintln!("intel: cache write: {e}");
            }
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).unwrap_or_default()
                );
            } else {
                let c = &report.counts;
                println!(
                    "rust-intel: source {} deps {} queries {} advisories {} (crit {} high {} mod {} low {} unk {})",
                    report.source,
                    report.deps_total,
                    report.queries_attempted,
                    c.total,
                    c.critical,
                    c.high,
                    c.moderate,
                    c.low,
                    c.unknown
                );
                for a in report.advisories.iter().take(40) {
                    println!(
                        "  [{}] {} {} {} — {} {}",
                        a.severity, a.package, a.version, a.id, a.summary, a.url
                    );
                }
                for h in &report.hints {
                    eprintln!("  hint: {h}");
                }
                let uc = &report.update_counts;
                println!(
                    "framework: direct {} current {} behind major {} minor {} patch {} unknown {}",
                    report.deps_direct, uc.current, uc.major, uc.minor, uc.patch, uc.unknown
                );
                for u in report
                    .updates
                    .iter()
                    .filter(|u| u.kind == "major" || u.kind == "minor" || u.kind == "patch")
                {
                    println!("  [{}] {} {} -> {}", u.kind, u.name, u.installed, u.latest);
                }
                if !report.proposals.is_empty() {
                    println!("proposals ({}):", report.proposals.len());
                    for p in &report.proposals {
                        println!("  [{}] {} :: {}", p.reason, p.crate_name, p.command);
                    }
                }
                println!(
                    "rust-intel: cached {}",
                    gsv::boxes::rust_intel::path(&data).display()
                );
            }
            // #C.3 cargo-deny stream: run alongside the OSV sweep on the live
            // path only (--dry-run never shells out). Fail-open on a missing
            // cargo-deny; the HARD rules-check gate keys on the cached report.
            if !dry {
                let deny_report = gsv::boxes::deny::collect_live(&root);
                if let Err(e) = gsv::boxes::deny::save(&data, &deny_report) {
                    eprintln!("intel: deny cache write: {e}");
                }
                let c = &deny_report.counts;
                if deny_report.source == "deny" {
                    println!(
                        "deny: license err {} warn {} · ban err {} warn {} · advisory err {} warn {} ({})",
                        c.license_errors,
                        c.license_warnings,
                        c.ban_errors,
                        c.ban_warnings,
                        c.advisory_errors,
                        c.advisory_warnings,
                        gsv::boxes::deny::path(&data).display()
                    );
                    for d in deny_report.diagnostics.iter().take(10) {
                        println!("  [{}] {} {} — {}", d.severity, d.kind, d.krate, d.message);
                    }
                } else {
                    println!("deny: {} (gate advisory)", deny_report.source);
                    for h in &deny_report.hints {
                        eprintln!("  hint: {h}");
                    }
                }
            }
            // #C.4 dead-code hygiene stream: run alongside the OSV/deny sweeps
            // on the live path only (--dry-run never shells out). Fail-open on a
            // missing cargo-machete; the SOFT rules-check gate keys on the cache.
            if !dry {
                let hygiene_report = gsv::boxes::hygiene::collect_live(&root);
                if let Err(e) = gsv::boxes::hygiene::save(&data, &hygiene_report) {
                    eprintln!("intel: hygiene cache write: {e}");
                }
                let hc = hygiene_report.findings.len();
                if hygiene_report.source == "machete" {
                    println!(
                        "hygiene: dead-deps {} (source {}) -> {}",
                        hc,
                        hygiene_report.source,
                        gsv::boxes::hygiene::path(&data).display()
                    );
                } else {
                    println!("hygiene: {} (gate advisory)", hygiene_report.source);
                    for h in &hygiene_report.hints {
                        eprintln!("  hint: {h}");
                    }
                }
            }
            // #C.5 workflow feed: run alongside the OSV/deny/hygiene sweeps
            // on the live path only (--dry-run never shells out). Fail-open on a
            // missing GitHub API access; the SOFT rules-check gate keys on cache.
            if !dry {
                let workflow_report = gsv::boxes::workflow::collect_live(&root);
                if let Err(e) = gsv::boxes::workflow::save(&data, &workflow_report) {
                    eprintln!("intel: workflow cache write: {e}");
                }
                if workflow_report.source == "github-api" {
                    println!(
                        "workflow: open-issues {} -> proposals {} (source {}) -> {}",
                        workflow_report.findings.len(),
                        gsv::boxes::workflow::collect_proposals(&workflow_report.findings).len(),
                        workflow_report.source,
                        gsv::boxes::workflow::path(&data).display()
                    );
                } else {
                    println!("workflow: {} (gate advisory)", workflow_report.source);
                    for h in &workflow_report.hints {
                        eprintln!("  hint: {h}");
                    }
                }
            }
            ExitCode::SUCCESS
        }
        "wasm-opt" => match xtask::build_mesh_wasm(&root) {
            Ok(report) => {
                println!("{report}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("wasm-opt: {e}");
                ExitCode::FAILURE
            }
        },
        other => {
            eprintln!("gsv-xtask: unknown task '{other}'\n{}", xtask::help_text());
            ExitCode::FAILURE
        }
    }
}
