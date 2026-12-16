# Topcoat server integration constraints (design record, 2026-12-15)

**Question:** how do products whose HTTP server is not a plain tower/axum app get the Topcoat
UI shell? Research + measurements: [`../../gsv/research/TOPCOAT_UI_RESEARCH_2026-12-15.md`](../../gsv/research/TOPCOAT_UI_RESEARCH_2026-12-15.md).

## Verified facts (Topcoat 0.12.1 source)

1. `RouterService` implements `Service<Request<Incoming>>` only - it is a hyper **server-level**
   service (`topcoat-router/src/service.rs`). There is no public `Router::handle` to call it with
   an arbitrary request.
2. `TowerRoute` goes one way only: a tower service can be mounted **inside** Topcoat
   (`topcoat-router/src/tower.rs`). Topcoat cannot be mounted inside axum.
3. Consequence: Topcoat must own the listener. That is fine where the product already serves
   through `axum::serve` (poolAI, adoreble_wifi, CoreBoard, fruttyfly - all wrapped and
   parity-checked on 2026-12-15/16).

## Cases that are NOT a plain wrap

| Product | Why | Options | Recommendation |
|---|---|---|---|
| **GSV hub** | `gsv::server::serve` is a hand-rolled accept loop; the `/api/wgpu/ws` push channel is hand-rolled on the raw stream (hyper bypass is deliberate) | A) second loopback listener - rejected (one-hub rule); B) replace the loop with `topcoat::serve` and re-implement WS push as a Topcoat route; C) keep the hub as-is, Topcoat only in the loopback pilot bin | **C now**: the custom WS loop is load-bearing; file an upstream feature request for "Topcoat as a tower service / embeddable router" and revisit |
| **rusty-engine** | hand-rolled `accept_loop` in `src/serve.rs` with model completions, keep-live and metrics; `ui/index.html` is not even served by it | same A/B/C as the hub | **C now**: design band, same upstream dependency |
| **telenetis** | axum app served with `into_make_service_with_connect_info`; the proxy POST gate reads `ConnectInfo` | adapt `RemoteAddr` -> `ConnectInfo` in an axum layer if `topcoat::router::RemoteAddr` is public; otherwise refactor the gate | design first; also never start a second `:9800` poller against the live bot |
| **rebook** | owner WIP in the working tree (Cargo.toml among modified files) | wait for a clean tree | wrap next after the owner commit |
| **LinFS** | no Rust server at all; the page itself says `127.0.0.1:9998` | greenfield: a Topcoat outer router with an axum static service inside (`TowerRoute`) serving `index.html`/`app.js`/`style.css` on loopback | **best next executable band** - no legacy server to preserve; needs an owner go on scope/port |

## Upstream ask (for GSV hub + rusty-engine)

"Expose a tower service (or `Router::handle(Request<Body>)`) from `topcoat-router` so Topcoat can
be embedded in an existing server." Until that exists, the hub keeps its hand-rolled loop and
the Topcoat work in GSV stays in the loopback pilot bin.
