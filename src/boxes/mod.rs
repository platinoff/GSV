//! GSV boxes — panels/capabilities of the Galaxy StarWalker Vision server.
//!
//! | Box | Rust module | Endpoint | Data source |
//! |-----|-------------|----------|-------------|
//! | Tracker | `tracker` | `/api/tracker` | FM §5.12, history, loc-audit |
//! | SLI console | `sli` | `/api/sli` | `src/bin/` + `cargo xtask` |
//! | Toolchain | `toolchain` | `/api/toolchain` | toolchain, env |
//! | IDE | `ide` | `/api/ide/…` | opencode/cursor sessions |
//! | Update | `update` | `/api/update` · `/api/update/apply` · `/events` | live copy + version + GitHub origin |
//! | Box preview | `preview` | `/api/preview` | files |
//! | SLI terminal | `terminal` | `/api/terminal` | SLI catalog |
//! | Tests/bench hooks | `hooks` | `/api/hooks/…` | `target/` artifacts |
//! | OmniRouter | `omni` | `/api/omni/…` | provider/model catalog + config + proxy |
//! | Ratio | `ratio` | `/api/ratio` | `GSV/data/rust_ratio.json` (Rust 95–100%) |
//! | Vision | `vision` | `/api/vision*` | `docs/vision/` manifest + feed mirror |
//! | UI fragments | `ui` | `/api/ui/card/:name` | server-rendered card HTML |
//! | About | `guide` | `/api/ui/card/about` · `/api/ui/icon/:name` · `/api/ui/icons.svg` | English how-to + hover blurbs + distinct card glyphs |
//! | Products | `products` | `/api/products` | workspace ∪ sibling git ∪ kit |
//! | Adopt | `adopt` | `cargo xtask adopt <path> [--yes]` | sibling git tree digest + registration artifacts (dry-first) |
//! | Fingerprints | `fingerprint` | `/api/fingerprints` | `docs/gsv/fingerprints.jsonl` |
//! | Ranks | `ranks` | `GET`/`POST /api/ranks` | IT+army merit ladder; host displays marshal-orchestrator; `data/gsv_ranks.json` |
//! | Service Worker | `sw` | `/sw.js` · `/api/sw` | Rust-rendered shell cache |
//! | Watchdog | `watchdog` | `/api/watchdog` | `target/live/watchdog.json` heartbeat + respawn live copy |
//! | Usage | `usage` | `/api/usage` | per-session token counts (OmniRouter + MCP + OmniRoute) |
//! | Settings | `settings` | `/api/settings` | Godfather channel + redacted token + co-workflows |
//! | Telegram | `telegram` | `/api/telegram` · `/api/telegram/bus` · `/api/telegram/ticket` · `/api/telegram/poll` · `/api/telegram/decode` | Godfather bind + MCP bus + ticket ingest + inbound poll + MCP-readable envelope decode (dry-run queue in tests) |
//! | Tickets | `tickets` | `/api/tickets` · `/api/tickets/claim` · `/api/tickets/done` · `/api/tickets/error` · `/api/tickets/presence` · `/api/tickets/walk` · `/api/tickets/hook` · `/api/tickets/bench` · `/api/tickets/next` | git JSONL board + MCP claim/solo-squad + scenario band walk + roadmap/plan hook + scenario bench + next-action inbox |
//! | MDS | `mds` | `/api/mds` | light memory/disk/speed probe (`gsv-mds`) |
//! | Monitor | `sysmon` | `/sys` · `/api/sys/metrics` | live ecosystem panel (btop/Conky-like): hub RAM/CPU/disk, mesh peers |
//! | Rules drift | `rules` | MCP `rules` (read) · `cargo xtask rules-check` | gates: git HEAD, fingerprint, vision drift, product registry, Rust ratio, SLI pool, bench freshness, live version lockstep |
//! | RustSec/OSV radar | `rust_intel` | `cargo xtask intel` · `data/gsv_rustsec.json` | OSV `querybatch` over `Cargo.lock` deps → severity-bucketed advisories (cached; soft `rules-check` gate) |
//! | cargo-deny radar | `deny` | `cargo xtask intel` · `data/gsv_deny.json` | `cargo deny check licenses/bans/advisories` over `deny.toml` → license/ban/advisory counts (cached; HARD `rules-check` gate, escape `GSV_DENY_HARD=off`) |
//! | Gate | `gate` | `cargo xtask gate [--quick]` | one-command drain gate: fmt → ratio → deny (both graphs) → clippy → test, timed, fail-fast |
//! | Xtask | `xtask` | `/api/xtask` · `/api/disk` | `cargo xtask` product automation (no `.sh`) |
//! | Grid (ALLBGP) | `grid` | `/api/grid` | durable mirror of poolAI `:8091` topology/workers/virtual-nodes/seats + history ring (`data/gsv_grid.json`, canon `GSV_VDC.md`) |
//! | Edge proxy | `edge` | `/api/edge` · `/api/edge/{*path}` | hub single-entry to the poolAI edge plane: token + rate limit + allowlist (canon `GSV_VDC.md` §6) |
//! | APK client | `apk` | `/api/apk` · bin `gsv-apk` | Rust-ratio phone peer: disk/settings JSON + WiFi-debug ADB plan (no screenshots); join via `/api/edge`; never `:8091` |

pub mod adopt;
pub mod apk;
pub mod deny;
pub mod eco_check;
pub mod edge;
pub mod fingerprint;
pub mod fm_xlink;
pub mod gate;
pub mod github;
pub mod gitkit;
pub mod grid;
pub mod guide;
pub mod hooks;
pub mod hygiene;
pub mod ide;
pub mod image_input;
pub mod inventory;
pub mod keep_live;
pub mod mds;
pub mod moe_bench;
pub mod moe_forward;
pub mod moe_pack;
pub mod omni;
pub mod preview;
pub mod products;
pub mod ranks;
pub mod ratio;
pub mod rules;
pub mod rust_intel;
pub mod settings;
pub mod sli;
pub mod sw;
pub mod sysmon;
pub mod telegram;
pub mod terminal;
pub mod tickets;
pub mod toolchain;
pub mod ui;
pub mod ui_errors;
pub mod update;
pub mod usage;
pub mod vision;
pub mod vision_canary;
pub mod vision_forward;
pub mod watchdog;
pub mod weight_store;
pub mod wgpu;
pub mod wgpu_dequant;
pub mod workflow;
pub mod wspush;
pub mod xtask;

/// Serialise env-var-mutating lib tests (probe/override vars are
/// process-global and the lib test binary runs those tests in parallel).
#[cfg(test)]
pub(crate) static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub use fingerprint::Fingerprint;
pub use ide::{IdeSelection, IdeSession, IdeWire};
pub use omni::{OmniConfig, OmniRouter, OmniWire, ProviderConfig, ProviderWire, RoutingConfig};
pub use preview::PreviewWire;
pub use products::{ProductRow, ProductScan};
pub use ratio::{AuditConfig, CategoryLoc, ProductCategory, RustRatioReport};
pub use sli::{SliCatalog, SliEntry, SliWire};
pub use terminal::{TerminalRequest, TerminalResponse};
pub use toolchain::{ToolchainEntry, ToolchainWire};
pub use update::{UpdateCheckParams, UpdateWire};
