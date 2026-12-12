# Qwen4 mirror source-of-truth manifest (P0-3)

**Date:** 2026-12-12 · **Ticket:** `t-1797086367651264900`
**Status:** evidence only (read-only artifact hashes; no weights in git, no re-quant, no quality claim)

## 1. Local Qwen4 GGUF (source of truth)

Split `Qwen4-35B-A3B-Q4_K_M`, `S:/rust/rusty-engine/data/models/` (immutable source; never edited):

| shard | bytes | sha256 |
|---|---:|---|
| `Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf` | 10 948 032 | `3541f3a49fa532033534566924d059f408365636fb0bb7e43743e3a1868e972c` |
| `Qwen4-35B-A3B-Q4_K_M-00002-of-00003.gguf` | 27 989 660 224 | `5adee87dac6970b651dae0221d822f8ffbe99f3dbd49b9f654c750ae091a0634` |
| `Qwen4-35B-A3B-Q4_K_M-00003-of-00003.gguf` | 4 897 230 240 | `70d8ede707bb6c36bdd91c3d728b76378e61a991177cdcc7b65bee70dde5f5e7` |

Total 32 897 838 496 B (~30.6 GiB). Command:

```bash
cd /s/rust/rusty-engine/data/models && sha256sum Qwen4-35B-A3B-Q4_K_M-0000*-of-00003.gguf
```

## 2. Versus Qwen4 expert pack

`L:/gsv_mirror/models/gsv-versus-ai/qwen4-expert-pack/` — 40 `.pack` files + 40 `manifest-LNN.json`
(17 GiB on L:, 13 GiB free at capture; immutable mirror, never mutated).

- Per-layer pack: `452 984 832 B` = 256 experts × `1 769 472 B`
  (`[gate Q4_K | up Q4_K | down Q4_K]`, `589 824 B` per role: 4096 super-blocks × 144 B).
- Per-expert geometry: `d_model=2048`, `ffn=512` (`values_per_expert = 1 048 576`).
- Manifest aggregate (sorted per-file sha256 lines, piped into sha256):
  `44cbf7f6fc8e18b0aa1963252eac2c03777947ddf32d3b9989d85741727ca556`
- Spot anchors: `manifest-L00.json` `d2069f25a3317d3c80485de3ec937fa345353b4cc8e4fa578f8e3ca1619ec35a`,
  `manifest-L39.json` `4139f4f163aa0d0004945879ed66f58438c906677d725f2aeab47b6b5561e9b2`.
  Each manifest carries the per-expert record `sha256`; they are validated by
  `rusty_engine::qwen4_pack::parse_qwen4_pack_manifest` and verified on read by
  `read_qwen4_pack_expert` (real L00: 256 experts, expert 0 record verified).

Commands:

```bash
cd /l/gsv_mirror/models/gsv-versus-ai/qwen4-expert-pack
sha256sum manifest-L*.json | sort | sha256sum
sha256sum manifest-L00.json manifest-L39.json
```

## 3. Dtype evidence (from the QWEN4 plan/tickets, not re-measured here)

| tensor | ggml type |
|---|---|
| `blk.N.ffn_{gate,up,down}_exps.weight` (routed) | Q4_K (12) |
| `blk.N.ffn_*_shexp.weight` (shared) | Q8_0 (8) |
| router `ffn_gate_inp` | F32 |
| `per_layer_token_embd` (PLE) | 20 |

The Qwen4 Versus pack holds **all three routed roles as Q4_K** (type 12), which is why
`moe_expert_loader::pack_expert_ranges` (MiniCPM `q4k_gate_up_q6k_down`) does not apply and
`qwen4_pack` exists.

## 4. Boundaries

- No weights copied into git; this document only records hashes and sizes.
- No source mutation, no re-quant, no MTP, no G13/quality claim.
- The GGUF hashes pin the exact local source; a future vendor re-download must match them.
