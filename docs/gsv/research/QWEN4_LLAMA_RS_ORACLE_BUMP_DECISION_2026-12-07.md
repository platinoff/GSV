# QWEN4 llama-rs oracle bump decision package (2026-12-07)

**Scope:** GSV-orchestrated decision prep for using `llama.cpp` via `S:/rust/llama-rs` as a Qwen4 numeric oracle. **No code bump performed. No G13.**

## Why this exists

R3 FFN parity anchors and R4/R5 prep are proven (GSV/rusty-engine), but R4/R5 numeric oracle parity (HC/SSM/GDN/full block) needs a runnable reference. The ecosystem-correct path is `llama-rs` (plugin) orchestrated by GSV, not an external temp binary.

## Current llama-rs state (evidence)

- Repo: `S:/rust/llama-rs` (`git 0807942 ECO-11.16-llama-lints-cargo`).
- Pin: `llama-cpp-2 = "=0.1.154"`, `llama-cpp-sys-2 = "=0.1.154"` (`Cargo.toml`); lock also 0.1.154.
- Local patches that must survive sys re-extraction: `patches/llama-cpp-sys-2-0.1.154/build.rs.patch` (MinGW/common-base/cpp-httplib/link fixes), plus `ggml-rpc` files and `log.cpp.patch` / `speculative.cpp.patch` for llama-cpp-2 as documented by llama-rs handoff.
- Existing blocker note (Cargo.toml): 0.1.156 trial was green for build/tests/MTP draft but MTP draft E2E aborts on upstream `src/models/qwen35.cpp` `GGML_ASSERT(layer.nextn.eh_proj)` (draft GGUF missing `eh_proj`) => pinned back to 0.1.154. 0.1.161 drift also broke 0.1.154 wrapper (penalties gained `n_vocab`; `fit_extra_null` etc.).
- Runtime binary exists: `target/release/llama_serve.exe`; no `llama-cli`/`qwen4exp.cpp` evidence in target.

## Qwen4 upstream requirement (web evidence, verified 2026-12-07)

- `qwen4exp` architecture support merged in llama.cpp **2026-08-27** (PR 27742, ~b10660). Needed for Qwen4-35B-A3B graph (`qwen4_moe` maps to qwen4exp graph path per PR 33626).
- `qwen4` pre-tokenizer + model mapping merged in llama.cpp **2026-12-03** (PR 33626, commit `74e7f44`, release `b12969`). Needed for full Qwen4 GGUF compatibility (`tokenizer.ggml.pre=qwen4` / `qwen4_moe` handling). Sources: llama.cpp PR #33626, CyberNative/AtomicChat/FreakyJolly notes confirming b12969+.
- Practical consequence: builds before b12969 can fail with `unknown pre-tokenizer type 'qwen4'` or architecture mismatch depending on file/build.

## llama-cpp-rs/sys version evidence (crates.io/GitHub)

| sys/crate | date | evidence | Qwen4 relevance |
|---|---:|---|---|
| 0.1.154 (current) | 2026-08-05 | release exists; predates qwen4exp merge | **Too old** for qwen4exp/qwen4 |
| 0.1.155 | 2026-08-31 | release notes: bumped submodule to b10405 | likely still before qwen4exp (Aug 27 merge, build ~b10660) |
| 0.1.156 | 2026-09-02 | tried locally; MTP eh_proj blocker noted | uncertain for qwen4; known MTP regression in our setup |
| 0.1.157 | 2026-09-22 | release notes: "Update `llama.cpp` 2026-09-21" | likely includes qwen4exp; likely **before** qwen4 tokenizer fix (Dec 3) |
| 0.1.161 (latest crates) | 2026-11-03 | latest on crates.io; repo sha e7af607 | likely includes qwen4exp; **predates b12969 qwen4 tokenizer fix (Dec 3) => not sufficient for full Qwen4 GGUF** |

Conclusion (verified): **0.1.154 cannot be Qwen4 oracle.** **0.1.161 also cannot be trusted as full Qwen4 oracle** for our Qwen4 GGUF because it predates b12969/PR33626 (qwen4 pre-tokenizer/model mapping). 0.1.161 remains useful only as build/API migration smoke.

## Recommended GSV-orchestrated path

1. **Owner decision (ECO-8.2 gate):** allow controlled llama-rs sys bump experiment for Qwen4 oracle (separate from MTP production path).
2. **Inventory patches:** diff/reapply `patches/llama-cpp-sys-2-0.1.154/*` against target sys source; carry forward MinGW/common-base/cpp-httplib/ws2_32/shell32/advapi32 fixes.
3. **Pick target:**
   - minimum experiment: `0.1.157`/`0.1.161` for qwen4exp smoke (architecture only, tokenizer risk).
   - preferred for Qwen4 GGUF: post-Dec-3 llama.cpp bundle (new release or git/vendor pin) once available.
4. **Bump in lockstep:** `llama-cpp-2` and `llama-cpp-sys-2` versions together; update lock deliberately; do not `cargo update` blindly.
5. **Build gate (llama-rs):** `cargo fmt -- --check && cargo clippy --all-targets && cargo test` (or project gate). Record patch reapply steps.
6. **Qwen4 oracle smoke:** load local GGUF `S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf` via llama-rs/llama.cpp path; confirm `model_type=qwen4moe` and tokenizer pre behavior; then capture targeted intermediate tensors/logits for R4/R5 parity.
7. **Keep MTP risk isolated:** re-check MTP draft `eh_proj` behavior; do not regress 27B MTP path.

## Risks

- MinGW/Windows GNU link regressions (known; patches exist for 0.1.154).
- llama-cpp API drift (0.1.154 wrapper incompatible with 0.1.161 sys seen before).
- MTP draft `eh_proj` assertion (known on 0.1.156 trial).
- Qwen4 tokenizer mismatch if sys is post-qwen4exp but pre-b12969.
- Large rebuild + RAM/disk pressure on 7.4 GiB box (use S0 disk discipline).

## Smoke result (B4bu, owner go=1, 2026-12-07)

- `S:/rust/llama-rs` bumped to `llama-cpp-2/sys-2 =0.1.161` (lockstep, precise update; no blind `cargo update`).
- `llama-cpp-sys-2 0.1.161` compiled on MinGW/GNU without reapplying 0.1.154 patches (8m34s).
- `llama-cpp-2 0.1.161` compiled.
- llama-rs required minimal API migration (`str_to_token/AddBos/token_eos/is_eog_token/token_to_piece` moved to `model.vocab()` API; `tokenize`/`token_to_piece` signatures changed). Fixed in `src/safe/context.rs`, `src/safe/embed.rs`, `src/safe/mtp.rs`.
- Gates: `cargo check --lib` PASS, `cargo check --bin llama_serve` PASS, `cargo test --lib` PASS (**43 passed, 0 failed**).
- **Qwen4 GGUF load smoke NOT executed**: local model is `Qwen4-35B-A3B-Q4_K_M` split (~20GB) on a 7.4GB RAM box; loading risks OOM/hub impact. Needs a dedicated/bigger-RAM run or a small Qwen4 artifact.
- MTP production path **not revalidated** (known 0.1.156 `eh_proj` history; 0.1.161 not tested on MTP draft).

## Interpretation (corrected)

- Build/API smoke: **positive** (0.1.161 pair is buildable in this ecosystem after small migration; lib tests 43/0).
- Qwen4 oracle readiness: **negative for full Qwen4 GGUF correctness** on 0.1.161 (predates b12969/PR33626 qwen4 pre-tokenizer). It may only be usable for limited qwen4exp experiments, not trusted oracle for this model.
- Real blocker: no crates.io llama-cpp-rs release observed newer than 0.1.161.

## Best plan (configured)

1. **Keep llama-rs 0.1.161 only as local experiment** (do not treat as oracle). Prefer revert to 0.1.154 for stable normal path unless owner wants to keep experiment.
2. **Real Qwen4 oracle path (ECO-8.2, owner-gated):** vendor/pin llama.cpp >= b12969 (post PR33626) in `llama-rs` (or wait for upstream llama-cpp-rs release that includes it), reapply MinGW patches, build on RAM-safe run, then load local Qwen4 GGUF and capture numeric anchors (logits/tensor dumps) for R4/R5.
3. **Parallel now (no oracle):** continue GSV/rusty-engine evidence prep: R4 HC real-weight canary structure using existing formula+tensor load smokes (no parity claim), R5 SSM/GDN shape/formula scaffolding from oracle notes only; mark all as non-oracle.
4. **RAM-safe rule:** do not load 20GB Qwen4 model on this 7.4GB box during normal sessions; use dedicated node/explicit owner-run window.
5. **Do not mix tracks:** keep MTP/27B stability and Qwen4 oracle bump isolated. 
