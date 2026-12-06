# QWEN4-RUSTY-WEIGHTS-05 — tensor/router/PLE/MTP/vision matrix evidence (2026-12-06)

**Status:** read-only evidence (no model code change) · **Ticket:** `t-1796553878079784500` (rusty-engine, open->done)  
**Source:** existing local split GGUF in `S:/rust/rusty-engine/data/models/` (no redownload).

## Files / sha256

| File | Size | SHA256 |
|---|---:|---|
| `Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf` | 11M | `3541f3a49fa532033534566924d059f408365636fb0bb7e43743e3a1868e972c` |
| `Qwen4-35B-A3B-Q4_K_M-00002-of-00003.gguf` | 27G | `5adee87dac6970b651dae0221d822f8ffbe99f3dbd49b9f654c750ae091a0634` |
| `Qwen4-35B-A3B-Q4_K_M-00003-of-00003.gguf` | 4.6G | `70d8ede707bb6c36bdd91c3d728b76378e61a991177cdcc7b65bee70dde5f5e7` |

## `rusty inspect` metadata (manifest/shard 00001)

- arch `qwen4exp` / `Qwen4MoeForConditionalGeneration` line; name `Qwen4-35B-A3B`, size `256x23B`, Apache-2.0.
- 40 layers, `embedding_length=2048`, heads `16/2`, `key_length=value_length=256`, rope `10_000_000`.
- MoE: `expert_count=256`, `expert_used_count=8`, `expert_feed_forward_length=512`, `expert_shared_feed_forward_length=512`.
- GDN/SSM: `conv_kernel=4`, `state_size=128`, `group_count=16`, `time_step_rank=32`, `inner_size=4096`, `full_attention_interval=4`.
- Hyperconn/indexer/PLE: `hc_count=4 hc_low_rank=256`; `indexer.head_count=4 key_length=128 top_k=2048`; `ple.layers=[1] ngram=3 heads_per_ngram=8 conv_kernel=4 embedding_length_per_layer_input=128`.
- Tokenizer: `gpt2`, `qwen4` pre-tokenizer, 248320 tokens.

## Tensor matrix (confirmed by manifest/inspect)

| Class | Name pattern | Count (split total) | Shape / dtype (observed) | Notes |
|---|---|---:|---|---|
| Router | `blk.L.ffn_gate_inp.weight` | 40 | router/logits tensor (expected `[2048,256]` by code/model dims) | Found 1 in shard 00002 + 39 in shard 00003. Compatible with `moe_forward` router name. |
| Expert gate | `blk.L.ffn_gate_exps.weight` | 40 | `[2048, 512, 256]` Q4_K (`ggml=12`) | Packed/validated by Versus Qwen4 smoke. |
| Expert up | `blk.L.ffn_up_exps.weight` | 40 | `[2048, 512, 256]` Q4_K (`ggml=12`) | Packed/validated. |
| Expert down | `blk.L.ffn_down_exps.weight` | 40 | `[512, 2048, 256]` Q4_K (`ggml=12`) | Q4_K in this Q4_K_M build (not Q6_K); fix in `f8ccc65/1ecf21a`. |
| PLE | `per_layer_token_embd.weight` | 1 | `[128, 160003584]` (`ggml=20` observed by inspect) | Large; **not** in moe-pack. Needs separate lazy/offload decision. |
| Shared expert | no `*_shexp*` names observed in split manifests | 0 | n/a | Qwen4 config has `shared_expert_intermediate_size=512`; naming/representation needs follow-up parity check (may differ from qwen35moe shexp naming). |
| MTP | no `mtp` tensor names in these 3 GGUF shards | 0 in main shards | n/a | MTP is separate sidecar in ggml-org packaging (per web research); not in this main split. |
| Vision/mmproj | no `vision/mmproj/visual` names in these 3 GGUF shards | 0 | n/a | mmproj is separate artifact in ggml-org packaging. |

## Versus implication

- **Compatible now:** expert-pack path for `ffn_{gate,up,down}_exps` + router `ffn_gate_inp` naming/dims (numerics-only smoke PASS L0–L39).
- **Not covered by moe-pack:** PLE table, hyper-connections, GDN/QSA full graph, MTP sidecar, vision/mmproj, shared-expert naming/weights (needs parity confirmation).
- **No quality claim / no G13.** 

## Commands (read-only)

```bash
/s/rust/rusty-engine/target/debug/rusty.exe inspect /s/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf
/s/rust/rusty-engine/target/debug/rusty.exe inspect /s/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00002-of-00003.gguf
/s/rust/rusty-engine/target/debug/rusty.exe manifest /s/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00002-of-00003.gguf
/s/rust/rusty-engine/target/debug/rusty.exe manifest /s/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00003-of-00003.gguf
sha256sum Qwen4-35B-A3B-Q4_K_M-0000{1,2,3}-of-00003.gguf
```
