# QWEN4 llama-rs sys bump decision note (2026-12-06)

**Status:** decision note only — **NO BUMP APPLIED** · **Ticket:** `t-1796553878160804600`  
**Gate:** owner/ECO-8.2. No blind bump. No `:8091`. No secrets.

## Why

Qwen4-35B-A3B (`qwen4_moe`, `Qwen4MoeForConditionalGeneration`, qwen4exp) needs llama.cpp support line that includes Qwen4 (llama.cpp PR #33626 / b12969+ era, per 2026-12-04 public engine support).  
`llama-rs` is currently pinned to `llama-cpp-2/sys-2 =0.1.154` (steady-state note: ECO-8.2 risk; do not blind bump).

## Current steady state

- `S:/rust/llama-rs` owns llama.cpp wrapper; patches may exist for Windows/MSVC/MinGW/toolchain constraints (check `patches/` and Cargo pins before bump).
- Qwen4 GGUF artifacts exist and are sha256-recorded in rusty-engine data (read-only evidence). 
- GSV Versus already proved Qwen4 expert-pack numerics path independently of llama-rs runtime.

## Decision

- **Do not bump now** without owner go + isolated test lane.
- Bump target must be the minimal `llama-cpp-2/sys-2` version that includes `qwen4_moe` support and still builds on the pinned Windows GNU toolchain.
- Treat as ECO-8.2-adjacent, not a drive-by dep update.

## Checklist (when owner approves)

1. **Preflight:** record current `Cargo.lock` pins, patches, and build baseline (`cargo fmt -- --check`, `cargo clippy --all-targets`, `cargo test`).
2. **Version pick:** select minimal sys bump with qwen4_moe; document exact version + upstream commit/tag evidence.
3. **Patch audit:** reapply/review existing llama-rs patches against new sys; drop only with proof.
4. **Build:** `cargo build -p llama_serve -p llama_edge --release` (or project-standard targets) on pinned toolchain.
5. **Smoke (numerics/load only, no quality claim):** load Qwen4 Q4_K_M split manifest; verify metadata parse; run minimal generation smoke with explicit limits; capture logs/hashes.
6. **Runtime knobs to verify:** GGUF split load, mmproj path, MTP sidecar (`-md` style equivalent), PLE lazy/offload option mapping, context/KV knobs, CPU-MoE offload flag mapping.
7. **Rollback:** keep pin/patch diff isolated; revert to 0.1.154 if build/smoke regresses.

## Risks

- Sys bump can break Windows GNU build/patch-set.
- Qwen4 PLE size/mmap behavior may require runtime flag mapping.
- MTP sidecar naming differs by packaging (`mtp-...` sidecar in old ggml-org layout observed in web research) — verify actual local files before wiring.
- Do not confuse qwen4_moe with existing qwen35moe/MiniCPM-V paths.

## Out of scope

- No code bump in this ticket.
- No G13 / no quality claim.
- No model download/redownload.
