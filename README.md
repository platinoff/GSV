<p align="center">
  <img src="docs/assets/hero.svg" alt="GSV — Galaxy StarWalker Vision. Rust-first vision server and VDT kit, ecosystem hub at 127.0.0.1:9999." width="100%">
</p>

<p align="center">
  <a href="https://github.com/platinoff/GSV/stargazers"><img src="https://img.shields.io/github/stars/platinoff/GSV?style=social" alt="Stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-yellow.svg" alt="MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-95%E2%80%93100%25-orange?logo=rust" alt="Rust 95–100%"></a>
  <a href="https://github.com/sponsors/platinoff"><img src="https://img.shields.io/badge/sponsor-GitHub-ea4aaa?logo=github-sponsors" alt="Sponsor"></a>
  <img src="https://img.shields.io/badge/live_UI-127.0.0.1%3A9999-22d3ee" alt="Live UI port 9999">
</p>

<h1 align="center">GSV — Galaxy StarWalker Vision</h1>

<p align="center">
  <b>Rust-first vision server</b> for the work you already do: sprints, SLI, toolchain, ratio, and an OmniRouter AI proxy — plus the VDT kit that asks <i>which project on this machine</i> before it drains.
</p>

<p align="center">
  <a href="#-install-the-server">Install</a> ·
  <a href="#-what-to-do">What to do</a> ·
  <a href="#-boxes">Boxes</a> ·
  <a href="#-mcp--gsv_mcp_openbot">MCP</a> ·
  <a href="#-абракадабра">абракадабра</a> ·
  <a href="#-екосистема">Екосистема</a> ·
  <a href="#-canon--status">Canon</a> ·
  <a href="#-security">Security</a> ·
  <a href="#-support--donate">Donate</a>
</p>

---

## Why GSV

GSV is a standalone crate (`S:\rust\GSV`, sibling of PoolAI — not a subfolder). Runtime, API, and boxes are **Rust**. The UI is thin HTML/CSS/JS glue. No Python product files. No Java.

| | |
|---|---|
| **Live dashboard** | `gsv-server` → [http://127.0.0.1:9999/](http://127.0.0.1:9999/) (SSE, offline-safe, Update instead of reload). Band 233 LAN-first: the live supervisor binds `0.0.0.0` — phone / VM / edge peers use the machine's local address `http://<lan-ip>:9999/` ([`docs/gsv/GSV_ROUTES.md`](docs/gsv/GSV_ROUTES.md)) |
| **Always-on** | `cargo xtask live` copies `target/debug` → `target/live` so `cargo test` does not kill the listener |
| **Ratio gate** | `gsv-loc-audit --stretch-96` — Rust **95–100%** (stretch ≥96%) |
| **VDT entry** | Open this folder in Cursor / OpenCode, type `абракадабра` or `abrakadabra` — the agent lists **environment projects**, then asks which one |
| **MCP** | [`gsv_mcp_openbot`](docs/gsv/GSV_MCP_OPENBOT.md) — one MCP server for OpenCode, Cursor, Grok CLI, and Grok Bot |

The hero / quickstart / ecosystem / architecture tiles are **animated SMIL SVG** in [`docs/assets/`](docs/assets/) (no JS, no external fonts or images). GitHub plays `<animate>` inside an `<img>`; that is why they move, and the static frame stays readable without animation. Older presentation tiles live in [`docs/assets/presentations/`](docs/assets/presentations/README.md).

---

## 🚀 Install the server

<p align="center">
  <img src="docs/assets/quickstart.svg" alt="GSV quickstart: clone, build, cargo xtask live on port 9999, then the fmt / clippy / test / ratio gate." width="100%">
</p>

**Canon shell is MSYS2 bash**, not PowerShell and not `cmd`. Port **9999** is canon (`8765` sits in a Hyper-V reserved range).

### 1. Prereqs (once)

- [MSYS2](https://www.msys2.org/) UCRT64
- [rustup](https://rustup.rs/) — this repo pins the **floating** `stable-x86_64-pc-windows-gnu` channel in [`rust-toolchain.toml`](rust-toolchain.toml) (currently 1.101.x; 1.101.0 verified on Linux 2026-12-28, MSYS2 re-gate pending). Keep the full `-pc-windows-gnu` triple: a channel-only version like `1.101.0` follows rustup’s **msvc** host and breaks the MSYS2 linker. Never export `RUSTUP_TOOLCHAIN` locally.

```bash
# UCRT64 terminal
pacman -S --needed git mingw-w64-ucrt-x86_64-gcc
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup component add rustfmt clippy --toolchain stable-x86_64-pc-windows-gnu
```

### 2. Clone

```bash
git clone https://github.com/platinoff/GSV.git /s/rust/GSV
cd /s/rust/GSV
```

Put the kit next to other products (`S:/rust/poolAI`, …). GSV is **not** a PoolAI subfolder.

### 3. PATH + first build

Every session, in MSYS2 bash:

```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"  # rustup shim dir; ${USER} is empty in MSYS bash, do not build the path from it
unset RUSTUP_TOOLCHAIN
cd /s/rust/GSV
unset CARGO_TARGET_DIR

cargo build --bin gsv-server --bin gsv-mcp --bin gsv-live --bin gsv-watchdog
cargo xtask live
```

`cargo xtask live` copies those bins into `target/live/` and keeps `gsv-server` bound to `:9999`. `cargo run --bin gsv-server` still works but **locks** `target/debug/` on Windows, so tests cannot rebuild.

### 4. Watchdog (second terminal)

```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"  # rustup shim dir; ${USER} is empty in MSYS bash, do not build the path from it
unset RUSTUP_TOOLCHAIN
cd /s/rust/GSV
unset CARGO_TARGET_DIR
cargo xtask watchdog
```

The watchdog probes `GET /api/health` and respawns the live copy if Cursor (or anything else) kills the supervisor. Optional persist: `cargo xtask watchdog-install`.

### 5. Open

Browser: [http://127.0.0.1:9999/](http://127.0.0.1:9999/). From a phone / VM / another host use the LAN address: [http://<lan-ip>:9999/](http://127.0.0.1:9999/) (live bind is `0.0.0.0` since band 233; `GSV_LOCAL_ADDR` pins the advertised address).

You should see Galaxy chrome (RSS ticker, cards, sprint board). If the page is empty, the live binary is not the crate you just built — recopy with `cargo xtask live` after the build finishes.

**Do not** kill `target/live/gsv-server.exe` before `cargo test` / `cargo build`. Only stop `target/debug/gsv-server.exe` if *that* file is still the listener.

### Linux (port in progress, branch `linux-port`)

The hub builds and tests on Linux too: off Windows the OmniRouter HTTP client
uses **rustls** instead of native-tls/OpenSSL (the OpenSSL stack is banned by
[`deny.toml`](deny.toml), which checks both the windows-gnu and linux-gnu
graphs). The repo pin stays `stable-x86_64-pc-windows-gnu` for the owner box,
so on Linux select the toolchain explicitly:

```bash
git clone https://github.com/platinoff/GSV.git && cd GSV
export RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu
cargo run --bin gsv-server        # http://127.0.0.1:9999/
cargo fmt -- --check && cargo clippy --all-targets && cargo test
cargo run --bin gsv-loc-audit -- --stretch-96
```

Status: Linux gate green on the `linux-port` branch; the canonical Windows
MSYS2 gate on the owner box is still the merge authority (see
[Canon & status](#-canon--status)).

---

## 🧭 What to do

<p align="center">
  <img src="docs/assets/presentations/gsv-flow.svg" alt="After install: Galaxy UI, MCP, абракадабра, pick a product, drain." width="100%">
</p>

| Step | You do | What happens |
|------|--------|----------------|
| 1 | Open [http://127.0.0.1:9999/](http://127.0.0.1:9999/) | Galaxy UI: Tracker, SLI, OmniRouter, vision maps, tickets |
| 2 | Keep this folder as the Cursor / OpenCode workspace | MCP auto-registers. Cursor talks HTTP `http://127.0.0.1:9999/mcp`. OpenCode / Grok spawn `target/live/gsv-mcp.exe` |
| 3 | Type **`абракадабра`** or **`abrakadabra`** in the agent chat | Agent runs `cargo xtask products` and **asks** which environment project to drain |
| 4 | Click a product | S0 disk → warnings-first scan → band → tests → **one** commit + push |
| 5 | Optional: Settings card | Bind Godfather Telegram (`data/gsv_settings.json` is gitignored). Never commit the bot token |

The window being GSV does **not** mean the drain target is GSV. Pick `gsv`, `poolai`, `omniroute`, or whatever the scan listed.

```mermaid
flowchart LR
  Owner[Owner] --> Ask["абракадабра / abrakadabra / agi"]
  Ask --> Scan[cargo xtask products]
  Scan --> Pick[AskQuestion: env projects]
  Pick --> Drain[S0 → scan → band]
  Drain --> GSV[gsv-server :9999]
  GSV --> UI[Galaxy UI]
  GSV --> Omni[OmniRouter]
  GSV --> MCP[gsv_mcp_openbot]
```

### Product tests (when draining **gsv**)

```bash
cargo fmt -- --check
cargo clippy --all-targets
cargo test                          # keep target/live/ running
cargo run --bin gsv-loc-audit -- --stretch-96
cargo run --bin gsv-http-stand-smoke
```

More commands: [`docs/gsv/GSV_RUST_DEV.md`](docs/gsv/GSV_RUST_DEV.md). Disk guard: `cargo xtask disk`.

---

## 📦 Boxes

<p align="center">
  <img src="docs/assets/architecture.svg" alt="GSV architecture: clients, gsv-server (axum + Topcoat, port 9999, security gate), the boxes layer in src/boxes, and state in data/." width="100%">
</p>

Live panels served by Rust (`src/boxes/`), not a port of legacy `vision.js`.
The Topcoat UI is the default hub UI since GSV-UI-4 (2026-12-17);
`--no-default-features` still builds the legacy axum monolith.

| Box | Role |
|-----|------|
| **Tracker** | Last workflow: sprints, commands, timings |
| **SLI console** | Commands actually used + catalog from `src/bin/` · `cargo xtask` |
| **Toolchain** | rustc / cargo / clippy / MSYS2 inventory |
| **IDE** | OpenCode + Cursor sessions; pick which host you are on |
| **Update** | Bin rebuild → UI shows **Update** instead of reload; page survives offline |
| **Preview** | Rust syntax colors; path confined to the repo |
| **SLI terminal** | Agent-sent commands through a cargo/git allowlist |
| **Hooks** | Tests / bench against `target/` without a rebuild |
| **Ratio** | LOC audit → `data/rust_ratio.json` · `GET /api/ratio` |
| **OmniRouter** | OpenAI-compatible proxy across the provider catalog |
| **Vision** | Manifest, feed, maps, sprint board, speed + rust-diagnostics charts (SVG from Rust) |
| **Products / Watchdog / Settings / Tickets** | VDT picker, live supervisor, Godfather, claim board |

Localhost hardening is on: loopback bind by default, CSRF/origin gate on mutating POST, CSP / nosniff / DENY / no-store, 256 KiB body cap. LAN bind needs explicit `--allow-lan`. There is no user auth by design — see [Security](#-security) and [`SECURITY.md`](SECURITY.md).

---

## 🔌 MCP — `gsv_mcp_openbot`

One MCP server GSV owns; OpenCode / Cursor / Grok CLI / Grok Bot are **clients**.

```bash
# after cargo xtask live (copies gsv-mcp next to the server):
S:/rust/GSV/target/live/gsv-mcp.exe --repo-root S:/rust/GSV
```

- **Cursor** (this repo only): `.cursor/mcp.json` → `url: http://127.0.0.1:9999/mcp`. Never User MCP (`%USERPROFILE%/.cursor/mcp.json`) — it leaks into PoolAI windows.
- **OpenCode / Grok:** `.mcp.json` / `opencode.json` spawn **`target/live/gsv-mcp.exe`**, not `cargo run`.
- **61 tools** (authoritative count from `GET /mcp`) · **13 `gsv://` resources** · **3 prompts**. If the catalog looks stale after a drain, **restart Cursor** (agent refresh only resubscribes resources).

Canon: [`docs/gsv/GSV_MCP_OPENBOT.md`](docs/gsv/GSV_MCP_OPENBOT.md).

---

## ✨ абракадабра

GSV is also the **VDT kit** (rules, skills, drain loop). Same trigger in Latin: **`abrakadabra`**. Either spelling starts the same drain (`abracadabra` is the skill folder name).

1. Owner types `абракадабра` or `abrakadabra`.
2. Agent runs `cargo xtask products` — workspace folders **and** sibling git repos under `S:/rust`.
3. AskQuestion / OpenCode `question`: **which of those do we work with?**
4. S0 disk → warnings-first scan → drain ≤10 PH-S* → one commit + push.

Canon: [`docs/gsv/GSV_VDT_KIT.md`](docs/gsv/GSV_VDT_KIT.md) · registry (enrichment only): [`docs/gsv/PRODUCTS.md`](docs/gsv/PRODUCTS.md).

---

## 🧭 OmniRouter

Rust AI proxy (`src/boxes/omni/`). Config: `data/omni.toml` (keys redacted in the UI). Env overrides: `OMNI_<PROVIDER>_API_KEY`.

```
GET  /api/omni
GET  /api/omni/route
GET  /api/omni/v1/models
POST /api/omni/v1/chat/completions
```

Catalog: [`docs/gsv/GSV_OMNI_CATALOG.md`](docs/gsv/GSV_OMNI_CATALOG.md).

---

## 🌌 Екосистема

<p align="center">
  <img src="docs/assets/ecosystem.svg" alt="Екосистема GSV: хаб GSV у центрі, навколо poolAI, LinFS, telenetis, rebook, llama-rs, rusty-engine, ORR_DESKTOP, adoreble_wifi, gsv-fruttyfly та omniroute (read-only)." width="100%">
</p>

GSV — **хаб** екосистеми: kit (правила, skills, MCP, drain-цикл) живе тут, а
кожен продукт — окреме сусіднє git-дерево (portable plugin, свій `target/`,
свої правила). Хаб не поглинає плагіни; плагін каже хабу «я живий» через
heartbeat / MCP. Реєстр і гейти кожного продукту:
[`docs/gsv/PRODUCTS.md`](docs/gsv/PRODUCTS.md); функційний реєстр:
[`docs/gsv/GSV_FUNCTION_MANAGEMENT.md`](docs/gsv/GSV_FUNCTION_MANAGEMENT.md).

| Проєкт | Роль | Статус |
|--------|------|--------|
| **GSV** (цей репо) | Galaxy StarWalker Vision: vision server + VDT kit, хаб, MCP `gsv_mcp_openbot`, порт 9999 | host |
| **poolAI** | генетичний батько workflow (FM/management план, PH-S* bands); окремий продукт, не підпапка GSV | plugin, Rust 90–95% |
| **LinFS** | ext4/xfs/btrfs/f2fs mount on Windows, chroot, Linux terminal, GUI | plugin |
| **telenetis** | commutation (switching) plugin; без APK/tensor/KVM усередині | plugin |
| **rebook** | EPUB 3.2 + KDP pipeline (markdown→EPUB), coloring raster engine | plugin |
| **llama-rs** | inference engine (MTP моделі, local provider `bunke-rock`), keep-live heartbeat у хаб | plugin (engine) |
| **rusty-engine** | Rust-MoE core engine (local provider `rusty-serve`) | plugin (engine) |
| **ORR_DESKTOP** | tray screen recorder (WGC/GDI, OpenH264, MP4) | plugin |
| **adoreble_wifi** | loopback Wi-Fi control plane, `:9770` | plugin |
| **gsv-fruttyfly** | digital fly organism + GSV mesh wires + web lab `:9781` | plugin |
| **omniroute** | Node-primary AI proxy (гібрид із rust-шаром) | **read-only / policy-down**: не піднімати без власника |
| CoreBoard · sport-forcast · gsv-wgpu · mesh-node | shop (private) · Poland football forecast `:9741` (private) · WebGPU plugin core / mesh · Pi mesh-agent | **owner-gate**: без слова власника не чіпати |

Discovery — не ця таблиця: `cargo xtask products` сканує середовище, агент
питає власника, який проєкт дрейнити. Одна банда (≤10 задач) — один коміт —
гейт fmt → clippy → test → ratio.

---

## 📐 Canon & status

- **Rust-first 95–100%** для runtime/API/tests/benches/scripts (`.rs` через
  `cargo xtask`); UI — тонкий HTML/CSS/JS glue; без Python product files і
  Java; npm/Node — не хаб. Ratio gate: `gsv-loc-audit --stretch-96`
  (99.40% at the 2026-12-18 audit; `.md`/`.svg` are not product LOC).
- **Одна банда — один коміт** у репо продукту; ніколи `git add -A`; не
  стейджити `data/*`, `.env*`, `*.pem`/`*.key`; пуш — у кінці банди.
- **Canon 2027** ([`docs/gsv/GSV_RUST_STANDARDS_2027.md`](docs/gsv/GSV_RUST_STANDARDS_2027.md)):
  Rig, Blaze, Topcoat, Serde, Moka, Hyper. Baseline: Serde / Hyper (via
  axum) / Topcoat (default UI since 2026-12-17). Moka / Rig / Blaze —
  measured candidates, жоден не дефолт до owner gate.
- **RS27-5 owner gate: decided 2026-12-20.** Serde adopt · Hyper adopt ·
  Topcoat partial · Moka partial · Rig defer · Blaze defer/blocked (деталі
  в [`docs/gsv/GSV_RUST_STANDARDS_2027.md`](docs/gsv/GSV_RUST_STANDARDS_2027.md)).
  Жодних дефолтів це рішення не перемикає; Linux CI увімкнено 2026-12-20
  окремим словом власника (`.github/workflows/linux-ci.yml` → `cargo xtask ci`).
- **Linux-порт:** гілка `linux-port`, rustls поза Windows, `cargo deny`
  перевіряє обидва графи (windows-gnu + linux-gnu), Linux-гейт зелений.
  Канонічний Windows-гейт (MSYS2, `S:/rust`) лишається merge authority.

---

## 🔐 Security

Local-first threat model: loopback bind by default, `--allow-lan` explicit,
CSRF/origin gate on mutating POST, CSP/nosniff/no-store, body caps, secrets
only in gitignored `data/` or env and redacted on every wire. **No user auth
by design** — never expose `:9999` to the internet. Full policy, reporting
route, and the 2026-12-18 audit result (cargo-deny both graphs: licenses and
bans clean, one unmaintained advisory — `chrono`, RUSTSEC-2026-0543):
[`SECURITY.md`](SECURITY.md).

---

## 🗂 Layout

```
GSV/
├── src/bin/gsv_server.rs     live Galaxy UI + API
├── src/bin/gsv_xtask.rs      cargo xtask (product scripts in Rust)
├── src/bin/gsv_live.rs       always-on live-copy supervisor
├── src/bin/gsv_mds.rs        light memory / disk / speed app
├── benches/gsv_dev.rs        std benches (no shell harness)
├── src/boxes/                Tracker, SLI, OmniRouter, Vision, …
├── ui/                       thin HTML/CSS/JS glue
├── docs/gsv/                 architecture, boxes, roadmap, VDT kit
├── docs/assets/              animated SMIL SVG (hero/ecosystem/quickstart/architecture)
├── docs/assets/presentations/  older SMIL presentation tiles
├── SECURITY.md               security policy + audit status
└── .agents/skills/           abracadabra + generic VDT skills
```

---

## 📚 Docs

| Doc | What |
|-----|------|
| [`docs/gsv/README.md`](docs/gsv/README.md) | Docs index (this crate — not a PoolAI subfolder) |
| [`docs/gsv/GSV_ARCHITECTURE.md`](docs/gsv/GSV_ARCHITECTURE.md) | Server + boxes, Rust / wasm split |
| [`docs/gsv/GSV_SERVER.md`](docs/gsv/GSV_SERVER.md) | Endpoints, update, offline |
| [`docs/gsv/GSV_BOXES.md`](docs/gsv/GSV_BOXES.md) | Box spec |
| [`docs/gsv/GSV_RUST_DEV.md`](docs/gsv/GSV_RUST_DEV.md) | `cargo xtask` catalog |
| [`docs/gsv/GSV_TECH_ROADMAP.md`](docs/gsv/GSV_TECH_ROADMAP.md) | Sprint order |
| [`docs/gsv/GSV_ALWAYS_ON_UI.md`](docs/gsv/GSV_ALWAYS_ON_UI.md) | Always-on server, chrome, fingerprints |
| [`docs/gsv/GSV_VDT_KIT.md`](docs/gsv/GSV_VDT_KIT.md) | Shared kit vs product |
| [`docs/gsv/GSV_MCP_OPENBOT.md`](docs/gsv/GSV_MCP_OPENBOT.md) | MCP plan |
| [`docs/GSV_ROLES.md`](docs/GSV_ROLES.md) | Owner / orchestrator / subagents |
| [`docs/gsv/PRODUCTS.md`](docs/gsv/PRODUCTS.md) | Ecosystem registry: plugins, gates, owner-gate rows |
| [`docs/gsv/GSV_RUST_STANDARDS_2027.md`](docs/gsv/GSV_RUST_STANDARDS_2027.md) | Canon 2027 + RS27-5 owner gate |
| [`SECURITY.md`](SECURITY.md) | Threat model, reporting, audit status |
| [`docs/assets/presentations/README.md`](docs/assets/presentations/README.md) | Why README animation is SMIL |

---

## ❤️ Support / Donate

GSV is MIT and maintained in the open. If the dashboard or the kit saves you a session, here is how to keep it independent — pick whatever fits. Sponsorship never changes routing or drain priority.

<p align="center">
  <a href="https://github.com/platinoff/GSV/stargazers"><img src="https://img.shields.io/badge/⭐_Star_the_repo-black?style=for-the-badge" alt="Star"></a>
  <a href="https://github.com/sponsors/platinoff"><img src="https://img.shields.io/badge/GitHub_Sponsors-ea4aaa?style=for-the-badge&logo=github-sponsors&logoColor=white" alt="GitHub Sponsors"></a>
</p>

| | |
|---|---|
| ⭐ **Star** | Free, and it actually helps people find the repo |
| 🐙 **[GitHub Sponsors](https://github.com/sponsors/platinoff)** | One-off or monthly · [github.com/sponsors/platinoff](https://github.com/sponsors/platinoff) |
| 🐛 **Issues** | Bugs and ideas: [github.com/platinoff/GSV/issues](https://github.com/platinoff/GSV/issues) |

---

## License

[MIT](LICENSE) · [github.com/platinoff/GSV](https://github.com/platinoff/GSV)
