# Ecosystem steady-state ideal improvement — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. **This is a docs/ops/Rust-hygiene plan; no product behavior is changed.** (GSV repo; one commit per sub-project; no mid-drain push; owner-gated items are gated.)

**Goal:** Bring the GSV ecosystem (tools · harness · skills · rules · documentation · steady-state) to a **reproducible, verifiable, non-contradictory, minimal, honest steady state** — keeping what already works, closing the gaps found in `docs/gsv/reports/STEADY_STATE_HANDOFF_2026-11-30.md`, `docs/gsv/GSV_AGI_PATH.md`, `docs/gsv/GSV_VDT_KIT.md`, `docs/gsv/GSV_RULES_CHECK.md`, `docs/gsv/research/RUST_1_100_WASM_STANDARDS_AUDIT_2026-11-28.md`, `docs/gsv/reports/ECOSYSTEM_PROBLEM_AUDIT_2026-11-29.md`, and our analysis (`docs/superpowers/plans/2026-12-02-ecosystem-steady-state-ideal-improvement.md` + the chat analysis).

**Architecture:** Single-source canon (`S:/rust/GSV`) + global-first + no kit copying; **AGENTS.md = table of contents**; permanent policy vs temporary handoff vs ticket vs evidence separated; **hard vs advisory** rules each paired with **enforcement**; `cargo xtask rules-check` + `mirrors` + `sync` + `fingerprint` + `gsv-loc-audit` + `clippy -D warnings` + `cargo test` as the measuring layer; steady-state reconciliation (`STEADY_STATE_HANDOFF`, `gsv_tickets_next`, `sync rev`, `PH-S3139`, `gsv_update`, `gsv_health/disk/keep_live`); **scripts measure, agent judges**; owner-gated for hard-to-undo; honest boundary.

**Tech Stack:** Rust **1.100.1** `stable-x86_64-pc-windows-gnu`, `cargo`, `cargo xtask`, `cargo fmt`, `clippy`, `cargo test`, `cargo xtask sync/mirrors/rules-check/fingerprint/record-speed/record-rust/disk/products/live/watchdog`, `cargo run --bin gsv-loc-audit [-- --stretch-96]`, **MSYS2 bash** (`C:\msys64\usr\bin\bash.exe -lc`), `gsv-server :9999`, `gsv_mcp_openbot` (62 tools, sandbox=GSV, read-only `gsv_xtask`, no `git push`, no `:8091`), **OpenCode/Cursor/Grok** clients, `.agents/skills` + `.cursor/skills` + `.opencode/skills`, `.cursor/rules`, `.opencode`, `.grok`, **no Python/Java/Node-as-hub**, Wasm SIMD128 + `wasm-opt`, strict no-secrets.

**Spec:** the chat analysis "Аналіз екосистеми… тези + рекомендації" + repo canon listed in Goal. (No separate spec file was created; this plan argues from that analysis.)

## Global Constraints

- `S:/rust/GSV` **only global rules**; `S:/rust` host; everything else portable plugin; **no kit copying**; `GSV globals first`, then plugin local. 
- `MSYS2 bash`, **not PowerShell**; `C:\msys64\usr\bin\bash.exe -lc '…'`. 
- `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"`; **`unset RUSTUP_TOOLCHAIN`**; `unset CARGO_TARGET_DIR`; `cd /s/rust/GSV || cd "S:/rust/GSV"`. 
- `rust-toolchain.toml` `channel = "stable-x86_64-pc-windows-gnu"`, `targets=["x86_64-pc-windows-gnu"]`, `rustfmt`, `clippy`; **1.100.1**; `rust-version` unchanged for Pi/Android plugins (1.85 where set). 
- **Rust-first 95–100%** (`cargo xtask …`); `gsv-loc-audit`/`gsv-loc-audit --stretch-96`; allowed `.rs/.md/.mdc/.json/.js/.wasm`; `.wasm` ≤5%; **no Python/Java/Node-as-hub**; `.opencode/package.json` plugin-host only. 
- **No `git add -A`.** No `git push` mid-drain. **One commit per sub-project; push owner-gated.** `Gsv-Actor/Gsv-Ide/Gsv-Model/Gsv-Product`. 
- **No secrets:** no `.env*`, `*.pem`, `*.key`, `data/*` (except `.gitkeep`), `target/live`, `data` excluded; no token echo; `Gsv-Model: unknown`; no `GSV_EDGE_TOKEN`/`bot_token`; `rebook/**` not staged. 
- **No `git push` via MCP**; `gsv_terminal` SLI allowlist; `terminal_blocks_git_push`; `gsv_xtask` read-only; **no `gsv_products_open`**; **no `:8091`**; **no OmniRoute `:20128` start**; **no token rotate**. 
- **Do not kill `target/live` / `cargo xtask live` before GSV tests/builds.** `cargo xtask disk --clean` keeps `target/live`. 
- **Hard-to-undo = owner-gated.** `blocked` honest; **no silent owner-only**; no auto-`done`. 
- **G13 blocked; numerics-only; no image→answer; no quality claim;** `PH-406/1206` etc. owner-gated. **No product-quality claims.** 

---

## Scope check (sub-projects; one commit each; this file is the umbrella)

This is **not** a single code change; it decomposes into independent sub-projects. Run each as its own band/commit. Cross-cutting "global constraints" above apply to all.

1. **SP-A Canon slimming & no-contradiction** 
2. **SP-B Steady-state engine** 
3. **SP-C Skills** 
4. **SP-D Rules & enforcement** 
5. **SP-E MCP** 
6. **SP-F Tickets** 
7. **SP-G CI & hygiene** 
8. **SP-H Rust 1.100 & WASM** 
9. **SP-I Harness & squad** 
10. **SP-J Docs & FM** 
11. **SP-K Security** 
12. **SP-L Steady-state rollout & quarterly review** 

---

## SP-A — Canon slimming & no-contradiction

**Files:** `AGENTS.md`; `CLAUDE.md`(if added); `.cursor/rules/*.mdc`; `.cursorrules`; `docs/gsv/GSV_AGI_PATH.md`; `docs/gsv/GSV_VDT_KIT.md`; `docs/gsv/GSV_OPENCODE_FREE_AGENTS.md`; `docs/gsv/GSV_RUST_DEV.md`; `docs/gsv/PLUGIN_AGENTS.md`; `docs/gsv/INDEX.md`; `opencode.json`; `.opencode/package.json`; `.mcp.json`; `.cursor/mcp.json`; `.grok/config.toml`; `docs/gsv/PRODUCTS.md`. **Test:** `cargo xtask rules-check`, `cargo xtask mirrors`, `cargo xtask sync`, `cargo test`, `clippy`.

- [ ] **A1:** Convert root `AGENTS.md` to **table of contents**; keep always-on globals short; link `GSV_AGI_PATH`, `GSV_VDT_KIT`, `GSV_RUST_DEV`, `GSV_RULES_CHECK`, `GSV_OPENCODE_FREE_AGENTS`, `docs/gsv/...`, `.cursor/rules`, `.agents/skills`. 
- [ ] **A2:** Target **< ~200 lines** for `AGENTS.md`; move **no kitchen-sink**, **no meta-section**, **no historical archive**, **no duplicated rules**, **no stale version prose** out to `docs/gsv/reports`, `docs/archive`, `STEADY_STATE_HANDOFF`, `GSV_TECH_ROADMAP`, `GSV_AGI_PATH`, `GSV_RUST_DEV`, skills. 
- [ ] **A3:** Remove **contradictions** (e.g. `RUSTUP_TOOLCHAIN`, toolchain version prose, `mesh-wasm` size, `wasm` size/md5, `:8091`, `git add -A`, `no-verify`, `Node/npm`, `CLAUDE.md`, `target/live`, `push`, `PH-S*`, `sync rev`, `1.100.0` vs `1.100.1`, `GSV vs plugin`, `poolAI CARGO_TARGET_DIR`, `npm-not-hub`). `grep`. 
- [ ] **A4:** Keep **single source of truth**: `AGENTS.md` canonical; `CLAUDE.md` **imports `AGENTS.md`** if added; `.cursor/rules` `.cursor/skills` `.opencode/skills` `.agents/skills` mirrors; no separate kingdoms. 
- [ ] **A5:** `cargo xtask mirrors` no drift; `cargo xtask rules-check` green. 
- [ ] **A6:** `GSV_AGI_PATH` + `GSV_VDT_KIT` + `GSV_OPENCODE_FREE_AGENTS` remain canonical links; no restate S0/MSYS2/`agi`/MCP sandbox in plugins. 

## SP-B — Steady-state engine

**Files:** `docs/gsv/GSV_RULES_CHECK.md`; `src/boxes/rules.rs`; `src/boxes/xtask.rs`; `tests/gsv_*contracts*.rs`; `docs/gsv/reports/STEADY_STATE_HANDOFF_*.md`; `docs/gsv/STEADY_STATE*`; `docs/gsv/INDEX.md`. **Test:** `cargo test`, `cargo xtask rules-check`, `cargo xtask sync`, `cargo test`, `mcp` tools.

- [ ] **B1:** Add a **steady-state** `cargo xtask rules-check` group: git clean 0/0 no-stash; `version_lag=false`; `catalog_stale=false`; `62==62`; watchdog `probe-ok`; disk ok; `sync` no drift; mirrors no drift; fingerprints; `gsv-loc-audit`; `clippy -D`; `test`; no `RUSTUP_TOOLCHAIN`; `target/live` intact; no secrets; no `:8091`/`:20128`; `gitignore`; `no git add -A`. 
- [ ] **B2:** Add **`STEADY_STATE_HANDOFF` template** + `sync rev` + `fingerprints` + `PH-S3139` + `gsv_tickets_next` + `gsv_update`; live `gsv_*` reads > snapshot. 
- [ ] **B3:** Reconciliation command `cargo xtask eco-check`-style `steady-state` (read-only). 
- [ ] **B4:** `cargo test` add `steady_state_contracts`. 

## SP-C — Skills

**Files:** `.agents/skills/*`, `.agents/skills/README.md`, `.cursor/skills`, `.opencode/skills`, `.agents/skills/agi`, `.agents/skills/abracadabra`, `.agents/skills/verification-before-completion`, `.agents/skills/rust-skill-creator`, `cargo xtask mirrors`. **Test:** `cargo xtask mirrors`, `cargo test`, `cargo xtask rules-check`, `gsv_kit_wiring_contracts`.

- [ ] **C1:** Keep **strict minimum**; prune redundant skills; no kitchen-sink. 
- [ ] **C2:** Every `SKILL.md`: clear **trigger description** + **what + when + done**; `references/` `scripts/` `assets/`; **let agent flag missing info; not permission**. 
- [ ] **C3:** `.agents/skills` canon; `.cursor/skills` + `.opencode/skills` **copy-not-symlink**; `cargo xtask mirrors`. 
- [ ] **C4:** `agi` session law retained; `abracadabra`; `executing-plans`/`writing-plans`/`verification-before-completion`; `rust-skill-creator`. 
- [ ] **C5:** `cargo test` `gsv_kit_wiring_contracts`. 

## SP-D — Rules & enforcement

**Files:** `AGENTS.md`, `.cursor/rules`, `.cursorrules`, `GSV_RULES_CHECK`, `cargo xtask rules-check`, hooks, CI. **Test:** `cargo xtask rules-check`, `clippy -D`, `cargo test`, CI.

- [ ] **D1:** **falsifiable** hard rules; **advisory tag**; **pair every rule with enforcement** (hook/CI/linter/`rules-check`/`-D`/`terminal_blocks_git_push`/`gitignore`). 
- [ ] **D2:** **path-scoped rules** + plugin-local; no global restate. 
- [ ] **D3:** **hard vs soft** `rules-check` output; `--no-live`. 
- [ ] **D4:** no contradictions; no stale; quarterly review. 
- [ ] **D5:** hooks for no-exception rules (`git push`, secrets, `git add -A`, `no-verify`, `data/*`, `target/live`, `:8091`, `RUSTUP_TOOLCHAIN`, `products/open`, `OmniRoute`, `rebook`, `CRLF`, ...). 

## SP-E — MCP

**Files:** `src/mcp.rs`, `src/boxes/*`, `docs/gsv/GSV_MCP_OPENBOT.md`, `docs/gsv/MCP_SLI_COMMAND_FRAMEWORK.md`, `opencode.json`, `.mcp.json`, `.cursor/mcp.json`, `.grok/config.toml`, `.opencode`. **Test:** `cargo test`, MCP `initialize`, `tools_list`, `resources`, `prompts`, `rules-check`, `tool_count`.

- [ ] **E1:** sandbox `GSV crate`; no `products/open`; no User-scope; no remote `/mcp`; no `git push`; no extra shell; no secrets; no `:8091`. 
- [ ] **E2:** `gsv_xtask` read-only; `terminal_blocks_git_push`. 
- [ ] **E3:** **62 tool_count** + `listed_tool_count==tool_count` + `version_lag=false` + `catalog_stale=false`. 
- [ ] **E4:** **`gsv://` allowlist** + `prompts` + `completion` + `sessions` + `SSE`. 
- [ ] **E5:** Consider **fewer/larger tools + prompts/resources** to reduce context (external); not mandatory. 
- [ ] **E6:** `.opencode` `@opencode-ai/plugin`; no Node hub; `.opencode/node_modules` gitignored. 

## SP-F — Tickets

**Files:** `src/boxes/tickets.rs`, `docs/gsv/tickets.jsonl`, `docs/gsv/ticket_claims.jsonl`(gitignored), `docs/gsv/GSV_SOLO_SQUAD_JAIL.md`, `docs/gsv/GSV_RANKS.md`, `docs/gsv/ticket_scenarios.json`, MCP `gsv_tickets_*`. **Test:** `gsv_tickets_contracts`, `cargo test`.

- [ ] **F1:** Add **`gsv_tickets_reopen` / `unblock` `blocked→open`** (currently **no MCP `blocked→open`**; we hit this; `reclaimed` only `in_progress→open`; `gsv_tickets_error`→`blocked`; no silent). 
- [ ] **F2:** Keep `open→in_progress→done|blocked`, `reclaim`, `lease`, `presence`, `squad`, `jail`, `federation`, `ranks`, no auto-done. 
- [ ] **F3:** `ticket_claims.jsonl` runtime gitignored; `tickets.jsonl` tracked. 
- [ ] **F4:** honest `blocked`; owner-gated. 

## SP-G — CI & hygiene

**Files:** `.github/workflows`, `docs/gsv/ECOSYSTEM_CI_REGISTRY_2026-11-18.md`, `.gitignore`, `cargo xtask`, `GSV_HYGIENE_DECISIONS_2026-11.md`, `FORMAT_*`, `rules-check`. **Test:** CI, `rules-check`, `cargo test`, `mirrors`.

- [ ] **G1:** per-plugin own CI; `contents:read`; no secrets; `-D warnings`; `fmt`; `test`; concurrency; no `git add -A`. 
- [ ] **G2:** `RUSTUP_TOOLCHAIN` only `stable` exception documented; `rust-toolchain.toml`. 
- [ ] **G3:** `.gitignore` `target`, `data`, `.env`, keys, `.opencode/node_modules`, `ticket_claims`, `CLAUDE.local`, etc. 
- [ ] **G4:** `cargo xtask disk`, `disk --clean` keeps `target/live`; `rules-check`. 
- [ ] **G5:** `cargo xtask mirrors`. 
- [ ] **G6:** no `no-verify`. 

## SP-H — Rust 1.100 & WASM

**Files:** `rust-toolchain.toml`, `Cargo.toml`, `.cargo/config.toml`, `docs/gsv/research/RUST_1_100_WASM_STANDARDS_AUDIT_2026-11-28.md`, `src/boxes/wgpu*`, `mesh-wasm`, `cargo xtask wasm-opt`. **Test:** `cargo test`, `clippy -D`, `wasm-objdump`, golden parity, `gsv-loc-audit`, `record-*`. 

- [ ] **H1:** Adopt `RUST_1_100_WASM_STANDARDS_AUDIT` proposed **ECO-9.3…9.10** as separate bands (not created here). 
- [ ] **H2:** `RUSTUP_TOOLCHAIN` policy; `1.100.1`; `unset`; no export. 
- [ ] **H3:** `[lints.cargo] unused_dependencies="warn"`; triage; no bulk `allow` removal. 
- [ ] **H4:** `build-dir` Cargo-JSON not grep; `cargo xtask disk`/`gsv-loc-audit`. 
- [ ] **H5:** `wasm-opt -Oz --enable-simd`; **strict SIMD128; no relaxed global**; `wasm32-wasip3` non-browser; `wasm-bindgen` alignment; `golden parity`. 
- [ ] **H6:** stale prose + `mesh-wasm` size fix. 
- [ ] **H7:** `cargo fmt`, `clippy`, `test`, `record-speed`, `record-rust`, `sync`, `gsv-loc-audit`. 

## SP-I — Harness & squad

**Files:** `AGENTS.md`, `GSV_OPENCODE_FREE_AGENTS.md`, `GSV_SOLO_SQUAD_JAIL.md`, `GSV_RANKS.md`, `.opencode`, `.grok`, `opencode.json`, `.cursor`, `hooks`. **Test:** `rules-check`, `mirrors`, `gsv_tickets_contracts`, `cargo test`.

- [ ] **I1:** clarify `.opencode` Node plugin-host vs **no Node hub**. 
- [ ] **I2:** `agi` autonomous + **owner-gated** vs external per-action approval; no silent hard-to-undo; **`git push` not via MCP**. 
- [ ] **I3:** **work in files**; `tickets`; `fingerprints`; `reports`; `plans`. 
- [ ] **I4:** `squad` + `marshal`; `lease`; `reclaim`; **avoid >4 handovers** / deep nested subagent chains. 
- [ ] **I5:** `verification-before-completion`; `cargo test` evidence. 
- [ ] **I6:** `agi`/`abrakadabra` product pick + no kit copy + `MCP sandbox`. 

## SP-J — Docs & FM

**Files:** `docs/gsv/INDEX.md`, `docs/gsv/FUNCTION_MANAGEMENT.md`, `docs/gsv/GSV_FUNCTION_MANAGEMENT.md`, `docs/gsv/GSV_TECH_ROADMAP.md`, `docs/gsv/GSV_DEBUG_CANON.md`, `docs/HANDOFF_NEW_SESSION.md`, `docs/NEXT_SESSION_PROMPT.md`, `docs/gsv/reports`, `docs/superpowers/plans`, `docs/archive`, `docs/vision`, `docs/gsv/fingerprints.jsonl`, `README`. **Test:** `rules-check`, `sync`, `cargo test`, `fm-xlink`. 

- [ ] **J1:** `INDEX`; `PRODUCTS`; `FUNCTION_MANAGEMENT`; `PH-S*`; `GSV_DEBUG_CANON`; `GSV_RUST_DEV`. 
- [ ] **J2:** **single source; no stale; no historical archive in live canon; no contradiction; no duplicated.** 
- [ ] **J3:** `HANDOFF`/`NEXT` refreshed; `STEADY_STATE`; `sync rev`; `fingerprints`. 
- [ ] **J4:** `docs/archive` for history. 
- [ ] **J5:** `GSV_DEBUG_CANON`, `GSV_RESEARCH_*`, `GSV_SPEED_RESEARCH`, etc. not permanent policy. 
- [ ] **J6:** `cargo xtask fm-xlink`. 

## SP-K — Security

**Files:** `AGENTS.md`, `GSV_AGI_PATH`, `.gitignore`, `gsv_*`, `GSV_SETTINGS_TELEGRAM`, `GSV_EDGE_PLAN`, `GSV_MCP_OPENBOT`, `GSV_SOLO_SQUAD_JAIL`. **Test:** `cargo test`, `gsv_security_contracts`, `gsv_settings_contracts`, `gsv_edge_contracts`, `rules-check`.

- [ ] **K1:** no `git add -A`; no `data/*`; no `.env*`; no keys; `target/live`; no `rebook`. 
- [ ] **K2:** no secret echo; `token_set`; `bot_token` redacted; `GSV_EDGE_TOKEN` never wire; `Godfather`. 
- [ ] **K3:** `MCP sandbox`; no `:8091`; no OmniRoute; no `products/open`; no tunnel; no User-scope; no `git push` MCP. 
- [ ] **K4:** `git push` shell owner-gated; no `no-verify`; CI no secrets. 
- [ ] **K5:** `CSP/nosniff/DENY/no-store`; `CSRF`; `POST cap 256KiB`; `bind/CSRF`. 
- [ ] **K6:** hard-to-undo owner-gated. 

## SP-L — Steady-state rollout & quarterly review

**Files:** `docs/gsv/reports/STEADY_STATE_HANDOFF_*`, `docs/gsv/GSV_RULES_CHECK.md`, `docs/gsv/reports`, this plan. **Test:** `cargo xtask rules-check`, `sync`, `cargo test`, `clippy`, `mirrors`, `fingerprint`. 

- [ ] **L1:** Run SP-A…SP-K as separate sub-projects; one commit each; no push mid-drain; push owner-gated. 
- [ ] **L2:** `cargo fmt --all`; `cargo clippy --all-targets -D warnings`; `cargo test`; `cargo xtask sync`; `cargo xtask fingerprint`; `cargo run --bin gsv-loc-audit [-- --stretch-96]`; `cargo xtask rules-check`; `cargo xtask mirrors`; `cargo xtask record-speed`; `cargo xtask record-rust`; `cargo xtask disk`. 
- [ ] **L3:** Publish new `STEADY_STATE_HANDOFF` + reconcile `sync rev` + `PH-S3139` + `tickets`. 
- [ ] **L4:** `gsv_health`; `gsv_disk`; `gsv_keep_live`; `gsv_watchdog`; `version_lag=false`; `62==62`; `fail_open`. 
- [ ] **L5:** **quarterly** review (stale/contradiction/duplicates/drift). 
- [ ] **L6:** honest boundary; **no G13**; no numerics→quality; no secrets; no owner-only silent. 

---

## Self-review (writing-plans checklist; performed)

**1. Spec coverage:** the analysis' §5 theses + §6 recommendations map to SP-A…SP-L (canon/no-contradiction→A; steady-state→B; skills→C; rules/enforcement→D; MCP→E; tickets→F; CI→G; Rust1.100/WASM→H; harness/squad→I; docs/FM→J; security→K; rollout→L). **No requirement left without a task.** 
**2. Placeholder scan:** no `TBD`/`TODO`/`fill in details`/`add appropriate error handling`/`handle edge cases`/`write tests for the above`/`similar to`. Steps name exact files + commands + checks. Docs-only tasks don't require source code blocks; commands + gate names given. **No code-placeholder.** 
**3. Type consistency:** `cargo xtask` names, `rules-check`, `mirrors`, `sync`, `fingerprint`, `gsv-loc-audit`, `record-speed`, `record-rust`, `gsv_tickets_*`, `gsv_xtask`, `gsv://`, `gsv_publish...`, `PH-S3139`, `sync rev 516`, `62`, `stable-x86_64-pc-windows-gnu`, `1.100.1`, `mesh-wasm`, `wasm-opt`, `SIMD128`, `G13`, `PH-S*`, `ECO-9.*` consistent across tasks. **No `clearLayers`/`clearFullLayers` style mismatch.** 

**No secrets. No `git add -A`. No push. No `:8091`. No product-quality claim.**

---

## Execution (no question forced; handoff autonomous)

Plan saved to `docs/superpowers/plans/2026-12-02-ecosystem-steady-state-ideal-improvement.md`. 
Two execution options (policy/owner-only remain gated): 
1. **Subagent-Driven** (recommended) — fresh `subagent` per sub-project + review. `subagent-driven-development`. 
2. **Inline** — `executing-plans`, batch with checkpoints. 
Nothing executed from this plan in this turn; **no commit/push of this file by me here** unless run separately; **owner-gated sub-projects flagged.** ECO-4 remains `in_progress`; this plan is **not** ECO-4.
