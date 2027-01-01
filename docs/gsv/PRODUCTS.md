# Product registry (GSV VDT kit)

Registered **plugins** the host skill [`abracadabra`](../../.agents/skills/abracadabra/SKILL.md) can **drain** (HANDOFF, tests, ratio). Node rows are enrichment only — no PH-S* invent, no GSV loc-audit.

> **Екосистема як пара «тато і мама» (flip 2026-11-17):** [`GSV_ECOSYSTEM_SYMBIOSIS.md`](./GSV_ECOSYSTEM_SYMBIOSIS.md) — poolAI (FM/management план, **тато** — генетичний фонт коду) / GSV (операційний план, **мама** — хаб, народжує плагіни); живий стан 2026-11-17, дублі, протокол пошуку зламаних функцій, адаптований план розвантаження poolAI. **Функційний реєстр усіх проєктів:** [`GSV_FUNCTION_MANAGEMENT.md`](./GSV_FUNCTION_MANAGEMENT.md) — звірка функцій по репо, дублі (D1–D15), шар симбіозу, скелет per-project FM і owner-рішення.

**Host vs plugin:** the rust folder that contains GSV is the host (`S:/rust/GSV`). Every other row is a **portable plugin** (own git tree, own `target/`). Canon: [`GSV_AGI_PATH.md`](./GSV_AGI_PATH.md).

**Discovery is not this table.** When the owner writes `абракадабра` or `abrakadabra`, the agent runs
[`cargo xtask products`](../../src/boxes/xtask.rs) and asks about
**projects visible in the environment** (workspace folders + sibling git repos under the rust folder).
This file only **enriches** a pick that is already registered.

**Open Cursor on `S:\rust\GSV`** (or `gsv.code-workspace`). The window being GSV does **not** pick the product — the environment list + AskQuestion does.

| id | Root | HANDOFF | NEXT | Test command | Ratio |
|----|------|---------|------|--------------|-------|
| **gsv** | `S:/rust/GSV` | [`docs/HANDOFF_NEW_SESSION.md`](../HANDOFF_NEW_SESSION.md) | [`docs/NEXT_SESSION_PROMPT.md`](../NEXT_SESSION_PROMPT.md) | `cargo fmt -- --check` → `cargo clippy --all-targets` → `cargo test` → `cargo run --bin gsv-loc-audit -- --stretch-96` (do **not** kill `target/live/` copy) | Rust **95–100%** (`--stretch-96` ≥96%) |
| **poolai** | `S:/rust/poolAI` | `S:/rust/poolAI/docs/development/HANDOFF_NEW_SESSION.md` | `S:/rust/poolAI/docs/development/NEXT_SESSION_PROMPT.md` | `K8S_OPENAPI_ENABLED_VERSION=1.28 cargo test-ci` (`CARGO_TARGET_DIR=/s/rust/poolAI/target`) | Rust **90–95%** |
| **omniroute** | `S:/rust/omniroute` | `S:/rust/omniroute/AGENTS.md` | `S:/rust/omniroute/docs/ROADMAP.md` | `npm test` (focused: `node --import tsx/esm --test tests/unit/<file>.test.ts`); **2026-11-23: гібрид — додано Cargo.toml (rust-шар), discovery класифікує `kind=rust`, contract приймає node\|rust** | n/a (node primary; GSV loc-audit does not apply) |
| **orr_desktop** | `S:/rust/ORR_DESKTOP` | `S:/rust/ORR_DESKTOP/docs/HANDOFF_NEW_SESSION.md` | `S:/rust/ORR_DESKTOP/docs/NEXT_SESSION_PROMPT.md` | `cargo fmt -- --check` → `cargo clippy --all-targets` → `cargo test` (windows-gnu; ffmpeg via `ORR_FFMPEG` or `%PATH%`) | Rust **95–100%** |
| **linfs** | `S:/rust/LinFS` | `S:/rust/LinFS/docs/HANDOFF_NEW_SESSION.md` | `S:/rust/LinFS/docs/NEXT_SESSION_PROMPT.md` | `cargo fmt -- --check` → `cargo clippy --all-targets` → `cargo test` → `cargo run --bin linfs-loc-audit -- --stretch-96` (windows-gnu) | Rust **95–100%** (`--stretch-96` ≥96%) |
| **telenetis** | `S:/rust/telenetis` | `S:/rust/telenetis/docs/HANDOFF_NEW_SESSION.md` | `S:/rust/telenetis/docs/NEXT_SESSION_PROMPT.md` | `cargo fmt -- --check` → `cargo clippy --all-targets` → `cargo test` | Rust **95–100%** |
| **llama-rs** | `S:/rust/llama-rs` | `S:/rust/llama-rs/docs/HANDOFF_NEW_SESSION.md` (journal: `docs/HANDOFF.md`) | `S:/rust/llama-rs/docs/ROADMAP.md` | `cargo fmt -- --check` → `cargo clippy --all-targets` → `cargo test` | Rust **95–100%** |
| **rebook** | `S:/rust/rebook` | `S:/rust/rebook/docs/HANDOFF_NEW_SESSION.md` | `S:/rust/rebook/docs/NEXT_SESSION_PROMPT.md` | `cargo fmt -- --check` → `cargo clippy --all-targets` → `cargo test` (EPUB path: `cargo run -- build-epub`) | Rust **95–100%** |
| **coreboard_labs_shop** | `S:/rust/CoreBoard_Labs_shop` | `S:/rust/CoreBoard_Labs_shop/docs/HANDOFF_NEW_SESSION.md` | `S:/rust/CoreBoard_Labs_shop/docs/NEXT_SESSION_PROMPT.md` | `cargo fmt --all` → `cargo clippy --all-targets` → `cargo test` (proprietary software, **private repo**) | Rust **95–100%** |
| **rusty-engine** | `S:/rust/rusty-engine` | `S:/rust/rusty-engine/docs/HANDOFF_NEW_SESSION.md` | `S:/rust/rusty-engine/docs/NEXT_SESSION_PROMPT.md` | `cargo fmt --all` → `cargo clippy --all-targets -- -D warnings` → `cargo test` (MIT, portable plugin; Rust-MoE core; **MiniCPM-V-4.7-1B `qwen35` remains; 35B target replaced by Qwen4-35B-A3B `qwen4_moe`/`qwen4exp`, official GGUF preferred, no local Qwen4 proof, numerics-only no G13; no Python** (B12 + QWEN4 band); Docker only Win/Linux, Android via cargo-ndk) | Rust **95–100%** |
| **sport-forcast** | `S:/rust/sport-forcast` | `S:/rust/sport-forcast/docs/HANDOFF_NEW_SESSION.md` | `S:/rust/sport-forcast/docs/NEXT_SESSION_PROMPT.md` | `cargo fmt --all` → `cargo clippy --all-targets -- -D warnings` → `cargo test` (proprietary, **private repo**, binary releases only; Poland football first; `:9741`) | Rust **95–100%** |
| **gsv-wgpu** | `S:/rust/GSV-WGPU` | `S:/rust/GSV-WGPU/docs/HANDOFF_NEW_SESSION.md` | `S:/rust/GSV-WGPU/docs/NEXT_SESSION_PROMPT.md` | `cargo fmt --all` → `cargo clippy --all-targets -- -D warnings` → `cargo test` (MIT, WebGPU plugin core; band G0 scaffold: `GpuBroker`/scopes/tasks/grants) | Rust **95–100%** |
| **mesh-node** | `S:/rust/mesh-node` | `S:/rust/mesh-node/AGENTS.md` (немає HANDOFF/NEXT; Pi-only агент) | — (немає drain; зареєстровано 2026-11-17 як Pi mesh-agent) | `cargo fmt -- --check` → `cargo clippy --all-targets` → `cargo test` (на ПК; на Pi 4 — лише `mesh-node selftest`) | n/a (agent) |
| **adoreble_wifi** | `S:/rust/adoreble_wifi` | [`docs/HANDOFF_NEW_SESSION.md`](../../adoreble_wifi/docs/HANDOFF_NEW_SESSION.md) | [`docs/NEXT_SESSION_PROMPT.md`](../../adoreble_wifi/docs/NEXT_SESSION_PROMPT.md) | `cargo fmt -- --check` → `cargo clippy --all-targets` → `cargo test` (MIT, loopback Wi-Fi control plane, `:9770`, 2026-11-18 ADO-0 scaffold) | Rust **90–100%** |
| **gsv-fruttyfly** | `S:/rust/gsv-fruttyfly` | [`docs/HANDOFF_NEW_SESSION.md`](../../gsv-fruttyfly/docs/HANDOFF_NEW_SESSION.md) | [`docs/NEXT_SESSION_PROMPT.md`](../../gsv-fruttyfly/docs/NEXT_SESSION_PROMPT.md) | `cargo fmt --all -- --check` → `cargo clippy --all-targets -- -D warnings` → `cargo test` (`cargo xtask verify`; wasm: `cargo xtask wasm`; MIT, digital fly organism + GSV mesh wires + web lab `:9781`, FF-0 scaffold 2026-12-09) | Rust **95–100%** |
| **gsv-agentportal** | `S:/rust/gsv-agentportal` (repo ще нема — owner-gated, див. нижче) | `S:/rust/gsv-agentportal/docs/HANDOFF_NEW_SESSION.md` (після scaffold-банди) | `S:/rust/gsv-agentportal/docs/NEXT_SESSION_PROMPT.md` (після scaffold-банди) | `cargo fmt --all -- --check` → `cargo clippy --all-targets -- -D warnings` → `cargo test` (MIT, канон 2027, Windows/Linux bin/exe; зареєстровано 2026-12-25, scaffold окремою бандою в його репо) | Rust **95–100%** |
| **proxifyre** | `S:/rust/proxifyre` | [`docs/HANDOFF_NEW_SESSION.md`](../../proxifyre/docs/HANDOFF_NEW_SESSION.md) | [`docs/NEXT_SESSION_PROMPT.md`](../../proxifyre/docs/NEXT_SESSION_PROMPT.md) | `cargo fmt --all --check` → `cargo clippy --all-targets -- -D warnings` → `cargo test` → `cargo run --bin proxifyre-loc-audit` (userspace control plane `:9788`, canon-align bands PROX-CANON-1..35; web brand `proxifyre-rust` with GSV-style dashboard (top KPI/controls/monitor, signal pills + latency/pool bars, ranked proxy table below, sticky row actions), measured online/quality/geo flags + region/continent codes (ipwho.is), bounded latency history + best-proxy pick from measured latency, 11-source public SOCKS5 registry/fetch (proxy-monster + FusionProxies added; rate-limited proxy-free removed), measured-signal ranking + bounded refresh/prune (unprobed-first, bounded Check-all), online-aware Switch with auto-verify, background auto-refresh scheduler (first run 5 s after start) with status line/endpoint, active-proxy select/remove + per-index verify, persisted proxy list (`data/proxies.json`), UI/API disconnect (`/api/interception/stop`) and productized Apply&Connect (`/api/interception/apply` → self-elevated `--service-ctl`, UAC) of OS interception, sanitized ProxiFyre config/log/process monitor, real timed download speed via active proxy, rendered monitor UI; ProxiFyreService live interception ON for the 5 owner apps on owner-selected NY endpoint (curl proof 142.167.3.25→145.220.227.18; stop via UI button or target/service-verify helper), kit wiring `opencode.json`/`.cursor/mcp.json`/`.grok/config.toml`, T3 `.config/nextest.toml` 0.9.150 floor, README; T8 `deny.toml`, cargo-deny 0.22.3 per graph; Topcoat `=0.12.1` default `topcoat-ui` parity shell; real SOCKS5 verify + ProxiFyre interception verified live (official 2.13.1 MSI, `ProxiFyreService` LocalSystem DEMAND_START); license undeclared — upstream AGPL-3.0, owner decision PROX-CANON-13, `publish = false`) | Rust **95–100%** |

### gsv-agentportal (muse, xbot) — registered 2026-12-25, owner-gated repo pending

Власник запропонував 2026-12-21, ця банда реєструє. **Стани окремо, не змішувати:**
proposed (2026-12-21) → **registered** (цей рядок, 2026-12-25) → built scaffold
(окрема банда в його власному репо, паралельно іншим виконавцем локально) →
connected (**НІ**, ще не підключено).

- **Що це:** портал Windows/Linux (bin/exe), вхід через Google-пошту або соцмережу
  (identity provider, без передачі паролів), маска git, прив'язка Muse або xbot;
  після прив'язки вікно згортається в трей, і Muse/xbot має доступ до середовища
  екосистеми. Прив'язка явна й відклична: кожен агент — власна маска/ідентичність,
  доступ лише до названого workspace/репозиторіїв, видимий стан у треї з disconnect,
  audit log дій спареного агента. Токени/секрети в репо, реєстр чи handoff не класти.
- **Канон:** MIT open source, Rust-first 95–100%, стандарти 2027
  ([`GSV_RUST_STANDARDS_2027.md`](./GSV_RUST_STANDARDS_2027.md): Serde/Hyper adopt,
  Topcoat/Moka partial, Rig/Blaze defer; RS27-5 не перевідкривати).
- **Порядок:** Muse будує/тестує на Linux-стороні першим (включно з формою
  cross-platform bin), потім самодостатній промт Windows-моделі (зараз DeepSeek,
  не SubQ) локально зібрати й запустити підключення; connected — лише коли локальний
  запуск це доведе, не за фактом scaffold.
- **Owner gate:** GitHub repo ще нема і доступу GitHub App до нього нема. Доки власник
  не створить repo і не вибере його для App, проєкт owner-gated: drain/scaffold-пуш
  у його репо не обіцяти.
- **Рахунок реєстру 2026-12-25:** 16 зареєстрованих рядків = 10 доступних Muse
  (gsv, poolai, orr_desktop, linfs, telenetis, llama-rs, rebook, rusty-engine,
  adoreble_wifi, gsv-fruttyfly) + 6 owner-gate/read-only окремо (omniroute,
  coreboard_labs_shop, sport-forcast, gsv-wgpu, mesh-node, gsv-agentportal repo pending).

**gsv-wgpu mesh plan (2026-11-12, owner):** bands A/B/C closed — browser mesh worker loop
(join/poll/result), 2+ peers fan-out, `matvec` LLM shard as a mesh op; live mesh = 3 browser
peers (phone ×2, PC Firefox) on hub `/api/wgpu/*` (`src/boxes/wgpu.rs`). Далі — bands D…J
(sustained bench · auto-rejoin · weight sharding · transformer block · norm/softmax ·
mini-LM loop (stretch) · capacity planner): canon у продукті
[`S:/rust/GSV-WGPU/docs/GSV_WGPU_MESH_TEST_PLAN.md`](../../GSV-WGPU/docs/GSV_WGPU_MESH_TEST_PLAN.md).

**Roles (owner 2026-10-16):** `telenetis` = **commutation (switching) plugin** (no APK / tensor / KVM inside it); the worker + APK role lives in the **engines** — `llama-rs` (MTP models, local provider `bunke-rock`) + `rusty-engine` (MoE models, local provider `rusty-serve`), adapted per each engine's own HANDOFF/NEXT. Canon: [`GSV_AGI_PATH.md`](./GSV_AGI_PATH.md).

Keep-live (band 225): llama-rs writes `target/live/llama_heartbeat.json` when run with `GSV_LIVE=1` or `LLAMA_RS_HEARTBEAT=1` (PID, model, epoch, bin_version, 15s tick); GSV reads it via `keep_live.llama_rs` (fresh = age ≤ 60s). `gsv_products_scan` / `cargo xtask products` enrich this heartbeat path + freshness for llama-rs.

Discovered but **not** in this table → S0 + git in that tree; no PH-S* drain until a row is added. OmniRoute is registered (band 149, owner-opt-in).

### Plugin automation / toolchain matrix (2026-11-23, read-only facts)

Джерело: `cargo xtask products --state` + `--wiring` + `rust-toolchain.toml` по репо. Політика SLI — [`GSV_SLI_ADOPTION_POLICY_2026-11-23.md`](./research/GSV_SLI_ADOPTION_POLICY_2026-11-23.md).

| id | Toolchain pin class | Wiring | Git remote |
|---|---|---|---|
| gsv (host) | GNU stable `stable-x86_64-pc-windows-gnu` | na (host) | origin |
| poolai | GNU stable | ok | origin (CI-authority for tests) |
| linfs, telenetis, llama-rs, rebook, orr_desktop, omniroute, rusty-engine, gsv-wgpu, sport-forcast, coreboard_labs_shop | GNU stable | ok | origin |
| adoreble_wifi, mesh-node | host-agnostic `stable` (cross-platform CI / Pi) | ok | origin — **крім mesh-node: no remote, owner gate** |
| gsv-wgpu | GNU stable | ok | **no remote, owner gate** |
| freebeat.ai, platinoff-profile | n/a (git-only) | na | unregistered |

**Звірено 2026-12-27:** реєстр 16 у main (10 доступних Muse + 6 owner-gate/read-only окремо, див. рахунок вище); матриця вище — факти 2026-11-23, коли було 14 registered, усі `wiring=ok`, 2 unregistered `na`. Старий P6.5 «mesh-node missing» знято —_remote_ досі owner-gated, wiring справний. `omniroute` = policy-down, не піднімати без owner.

**Безпечний read-only drain-гейт:** `cargo xtask eco-check` → `rules-check` → `fm-xlink` → `mirrors --check` → `products --state/--wiring` → `gsv-loc-audit --stretch-96`. Mutating (`bump`, `fingerprint`, `push`, `live`, `tunnel`, `watchdog-install`) — окремі owner/drain кроки.

## Shared vs plugin

| Lives in GSV (host kit) | Lives in the plugin repo |
|-------------------------|---------------------------|
| `.agents/skills/` (except product-only skills) | FM / concept / DIGEST |
| Generic `.cursor/rules/` (S0, MSYS2, git, rust style) | Product test aliases (`test-ci`, Playwright admin, OpenAPI gap) |
| `абракадабра` / `abrakadabra` / `agi` router (discover → ask) | Plugin HANDOFF / NEXT / roadmap journal |
| MCP sandbox, edge proxy, tickets, keep-live | Plugin runtime (`target/`, ports, secrets) |
| Global-first / IDE-agnostic auto-wire / PoolAI genetic pointer | Thin `AGENTS.md` from [`PLUGIN_AGENTS.md`](./PLUGIN_AGENTS.md) |

**Global first.** Any IDE / model / focused folder: read GSV `AGENTS.md` +
`GSV_AGI_PATH.md` before product HANDOFF. Local rules are product specifics
only. Open `gsv.code-workspace` (GSV first) so hub MCP stays present. PoolAI
is the genetic parent for multi-agent workflow DNA when that pattern dominates
— copy the idea, not the files.

## New plugin checklist

1. Sibling git repo under the rust folder (`S:/rust/<name>` on this box). Discovery lists it. Nested under GSV is an exception (Telenetis), not the pattern.
2. Row in this table **only if** it should get a registered drain (Rust: HANDOFF + PH-S*; node: AGENTS + `npm test`, no PH-S*).
3. Optional folder in `gsv.code-workspace` so it also appears as a workspace root.
4. Do **not** copy this whole kit into the plugin. Do **not** absorb plugin rules into GSV `AGENTS.md`.
5. Do **not** add a hardcoded option in the abracadabra skill — the scan is the list.
6. Plugin talks to the hub (`/mcp`, `/api/edge`, keep-live). Unplug = fail-open. Environment security first (sandbox stays GSV; no User MCP; no `:8091` off-box).

Canon: [`GSV_VDT_KIT.md`](./GSV_VDT_KIT.md) · [`GSV_AGI_PATH.md`](./GSV_AGI_PATH.md).
