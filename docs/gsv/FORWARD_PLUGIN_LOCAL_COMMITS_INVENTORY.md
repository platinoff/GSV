# Local-only plugin commits inventory (C4b, 2026-12-01)

**Scope:** `gsv-wgpu` and `mesh-node` — read-only inventory. **No remotes created, no plugin
pushes.** Owner gate: create `github.com/platinoff/<name>` and push when the owner decides.

| Repo | HEAD | Remote | Working tree | Local-only tip |
|---|---|---|---|---|
| `S:/rust/GSV-WGPU` | `6400b01` | **none** (`git remote -v` empty) | clean | `ECO-11.20-wgpu-lints-cargo` |
| `S:/rust/mesh-node` | `d11c330` | **none** (`git remote -v` empty) | clean | `ECO-11.2-mesh-node-shard-bounds` |

Both remain registered in `cargo xtask products` with `wiring=ok`; absence of a remote is
the only gap (rules-check reports it as a soft registry note, not a hard failure).

## GSV-WGPU band history (A…J, all closed)

From local commit messages: band **F** weight sharding (`g-20`), **G** transformer
`mlpblock` (max_err 0), **H** layernorm/softmax (`mt-23`/`mt-25`), **I** mini-LM token loop
(token 7 → 1), **J** capacity planner + quotas live — `2a0f3ce` states "all bands A..J
closed". Later local commits: MC-2/MC-7 docs, `SYM-2` FM skeleton, `ECO-11.1` task-bound
grants, `ECO-11.20` warn-only `[lints.cargo]`.

## mesh-node local history

`08cf81b` host-agnostic rust-toolchain, `bafca35` SYM-2 FM skeleton, `e00537e` ecosystem
toolchain pin, `bae1008` GEN-4/CLN-4 archived shell helpers as `.md`, `e4d2793` ignore
`owner_session.key` (security fix; key must never be committed), `6d15c85` kit wiring,
`1cf0c8f` fmt-only, `d11c330` `ECO-11.2` shard bounds. Pi agent work is local-only by design.

## Owner decision required

1. Create remotes `platinoff/GSV-WGPU`, `platinoff/mesh-node` (names to confirm).
2. Push the current HEADs with `git push -u origin <branch>`.
3. Only then should the soft rules-check registry note clear.

Until then: do **not** create remotes, do **not** push from these trees, and do **not**
treat them as "unpushed bugs" — they are owner-gated local plugins.
