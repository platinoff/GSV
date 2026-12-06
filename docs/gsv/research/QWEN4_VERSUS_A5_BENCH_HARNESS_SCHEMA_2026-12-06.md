# QWEN4-VERSUS-A5 — Benchmark harness/report schema (2026-12-06)

**Status:** docs-only schema · **Ticket:** `t-1796561418989947000`  
**Scope:** numerics-only Versus runs (no G13/quality claim).

## 1. Canonical commands

All from `S:/rust/GSV` (MSYS2 bash, pinned toolchain).

```bash
# Single-layer numerics smoke (pack path)
cargo run --quiet --bin gsv-xtask -- moe-forward \
  --artifact S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf \
  --rusty S:/rust/rusty-engine/target/debug/rusty.exe \
  --pack L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack \
  --layer 0 --shards 1 --wait-secs 180 --seed 1.0

# Multi-layer numerics chain
cargo run --quiet --bin gsv-xtask -- moe-forward-all \
  --artifact S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf \
  --rusty S:/rust/rusty-engine/target/debug/rusty.exe \
  --pack L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack \
  --start-layer 0 --layers 3 --shards 1 --wait-secs 180 --seed 7.0

# Pack build (when needed)
cargo run --quiet --bin gsv-xtask -- moe-pack --artifact ... --rusty ... --out ... --layer N
```

## 2. Required report fields (per run)

```json
{
  "kind": "moe-forward|moe-forward-all|moe-bench|moe-canary",
  "model": "Qwen4-35B-A3B-Q4_K_M",
  "artifact_sha256": "<manifest sha256>",
  "pack": "L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack",
  "layer": 0,
  "start_layer": 0,
  "layers": 1,
  "seed": 1.0,
  "shards": 1,
  "ok": true,
  "all_finite": true,
  "max_err_model": 0.0,
  "wall_secs": 0.0,
  "chosen_experts": [],
  "out_len": 512,
  "peers": [39],
  "hub": "http://127.0.0.1:9999",
  "numerics_only": true,
  "no_quality_claim": true
}
```

Notes:
- `moe-forward-all` returns per-layer entries; record both aggregate and per-layer `max_err_model`.
- `max_err_model` is mandatory; runs without it are incomplete.
- `all_finite` must be true for PASS.
- include retries/failures in notes (`transient shape mismatch`, stuck queue cleared, etc.).

## 3. PASS rule

- `ok=true`
- `all_finite=true`
- `max_err_model` present and within accepted tolerance (target <=1e-4, observed ~1e-10)
- no G13/quality claim

## 4. Evidence storage

- Commit docs/research summary.
- Raw JSON outputs may be stored under `docs/gsv/research/` or `target/` (do not commit large raw dumps unless small).
- Ticket note must include command, layer/range, seed, peer, max_err_model, all_finite.