# GSV Rust standards 2027

**Owner directive 2026-12-16:** the six tools from the Byte Without Bite video
«6 Rust Libraries & Tools Worth Using in 2027»
(<https://youtu.be/J9UGBvELkwk>) become the ecosystem's 2027 standard set:
**Rig, Blaze, Topcoat, Serde, Moka, Hyper**. Plans are researched first and
executed as board tickets (handoff), never as an untracked dependency sweep.

Plan with sources and phases:
[`../superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`](../superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md).

## The six and their role

| Tool | What it is (verified 2026-12-16) | Role in the ecosystem | Status | Rule |
|---|---|---|---|---|
| **Serde** | Serialization framework (serde-rs, <https://serde.rs/>) | Data interchange baseline: every JSON/TOML wire in every product | In use everywhere | Keep. New types derive `Serialize`/`Deserialize`; no custom wire format without a ticket |
| **Hyper** | HTTP/1+2 library (hyperium, <https://hyper.rs/>) | HTTP substrate under axum/tower | In use via axum | Keep. The GSV hub's hand-rolled HTTP/1 loop is a deliberate, documented exception (WebSocket push on the raw stream). Never a second server stack in one product |
| **Topcoat** | Server-rendered full-stack framework with a JS signals runtime, no wasm for UI (tokio-rs, <https://github.com/tokio-rs/topcoat>) | Standard UI framework for every product web UI | Adopted 2026-12-15/16; GSV hub bands GSV-UI-3/4 in progress | Pin exactly `=0.12.x` per repo, `topcoat-ui` feature default off, parity before deleting the old UI, wasm stays for compute only |
| **Moka** | Concurrent in-memory cache, W-TinyLFU (moka-rs, <https://github.com/moka-rs/moka>) | Candidate standard for generic in-process caches | Candidate - no product uses it yet | Adopt only after a measured comparison in the target product (hit ratio + wall). Domain caches with specialized semantics (ExpertCache hot set, KV state) stay custom |
| **Rig** | LLM agent framework: 20+ providers, tools, RAG, vector stores; 0.x API churn (0xPlaygrounds, <https://rig.rs/>) | Candidate for AI-agent surfaces and provider-abstraction research | Candidate - OmniRouter owns that role today | Sandbox bin first, exact pin, no replacement of OmniRouter without an owner gate |
| **Blaze** | Drop-in cargo/rustc replacement for fast incremental builds, self-claimed up to 92x (indexable-inc, <https://github.com/indexable-inc/blaze>) | Experimental build accelerator | Experimental - not installed | Measure in one repo with the full test suite; never the CI default; rollback = restore the toolchain pin |

## Adoption ladder

0. **Baseline** (already standard): Serde, Hyper, Topcoat for UI.
1. **Measured candidate**: Moka, Rig, Blaze - each one band, one product, one
   benchmark, one rollback story.
2. **Owner gate**: after the numbers exist, the owner decides per tool whether
   it becomes a 2027 standard. No tool becomes a default without that gate.

## Rules

- Every band is a board ticket with evidence (commands + numbers), one commit
  in the product repo.
- Candidate versions are pinned exactly (`=x.y.z`), especially 0.x crates.
- No CI or toolchain flip inside a measurement band; the default changes only
  in the owner-gate band.
- All six are Rust: the ratio canon stays Rust 95-100 %. The Topcoat browser
  runtime is UI chrome served by the framework, not product logic.
