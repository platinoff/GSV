# DeepSeek-V4.1-Flash-1214 → що взяти в наш стек (2026-12-15)

**Owner ask:** «новий діпсік вийшов — подивись, що можна зскретчити до нашої
екосистеми та імплементувати на швидкому Rust 1.100 і WebAssembly».
**Sources (read 2026-12-15):**
[HF model card](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214) ·
[`config.json`](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1214/raw/main/config.json) ·
[API changelog 2026-12-14](https://api-docs.deepseek.com/updates/) ·
[arXiv:2609.19969](https://arxiv.org/abs/2609.19969) (paper, 2026-09-17).

## Що насправді вийшло

- **DeepSeek-V4.1-Flash-1214**, оновлення V4.1-Flash (не V5 — офіційного V5 немає).
  HF: 763B параметрів, Image-Text-to-Text, BF16/F32/FP8-E4M3/I8 safetensors, MIT.
  Changelog: спільне тренування на NVIDIA + Ascend 950DT, покращені агентні
  навички, parallel tool calls, computer use. Це API/post-training оновлення.
- **Стаття** описує родину V4.1-Flash: Causal Encoder-Decoder (CED), 552B
  backbone, 16B активних на decode і 8B на prefill, 1M контекст.
- Ми не запускаємо цю модель локально (763B, RAM боксу ~7.5 GB) — беремо лише
  ідеї/кернели, не ваги. Numerics-only, жодного quality-claim.

## Архітектурні факти з `config.json` (text_config)

| Поле | Значення | Що це |
|---|---|---|
| layers / hidden | 40 / 5120 | глибина (плюс 3 MTP-шари) |
| heads / kv heads / head_dim | 64 / 1 / 512 | MLA-подібна увага, один KV-head |
| q_lora_rank / o_lora_rank / qk_rope | 1280 / 1024 / 64 | латентні Q/O проєкції |
| rope | θ=10 000, yarn ×16, база 65 536 | довгий контекст |
| routed / shared experts | 384 / 1, top-6 | MoE |
| scoring / topk | `sqrtsoftplus` / `noaux_tc` | роутер |
| routed_scaling / swiglu_limit | 1.5 / 10.0 | MoE масштаб |
| `compress_ratios` | 0,0, 2×18, 1×20, 0×3 | стиснення по шарах (MTP = 0) |
| `kv_source_layer_ids` | [2, 8, 14, 20] | **cross-layer KV reuse** |
| `index_source_layer_ids` | [2, 8, 14, 20, 24, 28, 32, 36] | спільний indexer |
| `index_topk` / `candidate_topk_blocks` | 512 / 2048 (block 8) | sparse attention |
| `sliding_window` | 128 | локальне вікно |
| `hc_mult` / sinkhorn | 4 / 20 ітерацій | hyper-connections |
| `engram_*` | шари [1, 14], n-gram ≤4, vocab 16M | n-gram память |
| `num_nextn_predict_layers` | 3 | MTP |
| `dspark_*` | block 5, markov rank 256, шари 37–39 | speculative draft |
| quantization | FP8 block 32×32, **scale `ue8m0`**, experts **fp4** | формати ваг |

## Ключові ідеї для KV-стиснення (abstract статті)

- **CSA2** (Compressed Sparse Attention 2) з **cross-layer KV reuse** + **FP4 KV
  caching** → глобальний KV **890 байт/токен**, ≈¼ від V4-Flash.
- **SWA Bounded Replay** для персистентного KV (SSD/host) → ≈⅛ footprint.
- Prefill дорожчий за compute, ніж здавалось: модель активує менше параметрів на
  prefill (8B), ніж на decode (16B) — саме наш біль (ES-3-d: I/O-bound prefill).

## Мапа на нашу екосистему

| Ідея DeepSeek | У нас уже є | Що можна зробити |
|---|---|---|
| Sparse attention indexer + top-k | **QSA** (бюджет 2048 cells, row-list патч) | порівняти бюджет/семантику; наш 8.7k A/B — саме цей вимір |
| Cross-layer KV reuse | немає; KV тримаємо по шарах | **кандидат**: спільний KV-source для кількох шарів у Qwen4-шляху rusty-engine |
| FP4 KV cache | `KV_COMPRESSION_NOTE_2026-12-13`: KV = FP8-style дефолт | **кандидат**: FP4 (E2M1) + block-scale KV — але спершу bitwise-тест і KLD-оцінка |
| `ue8m0` block scales (32×32) | наші Q4_K/Q6_K/Q8_0/f16 кернели | **реалізувати зараз**: decode/dequant `ue8m0` + FP4 у wasm SIMD128 |
| MoE top-6/384, `sqrtsoftplus` | роутер top-k MoE у Versus/rusty | маленька Rust-функція скорингу + тест |
| Engram n-gram embeddings | PLE n-gram у Qwen4 | порівняти хеш/довжину n-gram; чи варто |
| MTP + dspark draft | MTP owner-gated | лише нотатка, не починати |
| Hyper-connections (hc_mult 4) | вже є в Qwen4-шляху | нічого нового |

## Перший слайс для імплементації (Rust 1.100 + wasm)

**Стан 2026-12-15:** реалізовано в GSV `crates/mesh-wasm` —
`mesh_dequant_fp4` і `mesh_dot_fp4_f32` (E2M1 + ue8m0, 32 значення на блок,
16 packed bytes + 1 scale byte), з незалежним оракулом у тестах:
`fp4_nibble_table_is_the_e2m1_sequence`, `ue8m0_scales_are_powers_of_two`,
`fp4_dequant_matches_the_oracle`, `fp4_dot_matches_the_oracle_bitwise`,
`fp4_kernels_handle_zero_blocks`; `cargo test -p mesh-wasm` 14/14 green,
fmt + clippy `-D warnings` чисті. Артефакт перебудовано: `ui/assets/mesh-wasm.wasm`
**21 716 B**, sha256 `65732b3247419f35db1f1fda4fd7c5b700be9aefd23cf7710ad762827c0a5188`
(steady-state контракт оновлено, обидва FP4-експорти перевіряються в артефакті).

Пропозиція була така: **FP4 (E2M1) + `ue8m0` block-scale decode та dot** як окремий
чистий модуль (rusty-engine `src/quant` поруч з існуючими деquant-кернелами):

```rust
/// E2M1: sign | 2-bit exp | 1-bit mantissa; value = exp2(scale_exp) * table[nibble]
pub fn decode_e2m1(nibble: u8) -> f32;
/// 32x32 block: one ue8m0 exponent per block.
pub fn dequant_fp4_block(packed: &[u8], scale_exp: u8, out: &mut [f32]);
pub fn dot_fp4_f32(packed: &[u8], scale_exp: u8, x: &[f32]) -> f32;
```

- Плюси: чиста функція без моделі, bitwise-тест проти скалярного оракула,
  ідеальна для wasm SIMD128 (як `mesh_dequant_q4_k`/`mesh_lora_delta`).
- Другий крок: FP4 KV pack/unpack поверх `KV_COMPRESSION_NOTE` (per-block scale
  + KLD-вимір на малій моделі, не на 35B).
- Cross-layer KV reuse в rusty-engine — окремий бенд після Qwen4, не зараз.

## Межі

- Не тягнемо 763B ваги, не робимо quality-claim, не міняємо KV-дефолт без
  виміру (KLD + long-context retrieval).
- MTP/dspark, cross-layer reuse і FP4 KV = окремі owner-піки.

## Що вже зроблено в цьому сенсі

- QSA prefill аудит + row-list патч + 2.5k A/B (див.
  [`QSA_PREFILL_AUDIT_2026-12-14.md`](QSA_PREFILL_AUDIT_2026-12-14.md)).
- KV-нотатка [`KV_COMPRESSION_NOTE_2026-12-13.md`](KV_COMPRESSION_NOTE_2026-12-13.md)
  (FP8-style KV лишається дефолтом до виміру).
