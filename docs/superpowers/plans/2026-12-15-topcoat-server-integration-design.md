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

## CORRECTION 2026-12-15 (web research): `TowerService` exists in 0.12.1

Fact 3 above is superseded. `topcoat_router::tower::TowerService` is public in 0.12.1:
"A tower service dispatching every request to a topcoat Router. Serves a Topcoat router inside an
application that owns the HTTP server. ... Mount the service where the surrounding application
forwards full request paths, like a root-level fallback" (`topcoat-router/src/tower.rs:493-526`).
It implements `Service<Request<B>>` for any compatible body, so Topcoat can be mounted **inside**
axum/hyper/hand-rolled loops as a fallback service. The docs also note that `RemoteAddr` can be
inserted into the request extensions for `remote_addr`/`client_ip`.

Implications:
- The GSV hub no longer needs its serve loop replaced: mount `TowerService::new(router)` as the
  axum fallback behind `topcoat-ui`, keeping the hand-rolled WS push path intact.
- telenetis can stay axum-outer with Topcoat inner (the ConnectInfo bridge becomes unnecessary,
  though it stays harmless).
- rusty-engine needs its accept loop to dispatch through a tower service (check first).
- The upstream issue draft below is **obsolete** - do not file it.

## Cases that are NOT a plain wrap

| Product | Why | Options | Recommendation |
|---|---|---|---|
| **GSV hub** | `gsv::server::serve` is a hand-rolled accept loop; the `/api/wgpu/ws` push channel is hand-rolled on the raw stream (hyper bypass is deliberate) | A) second loopback listener - rejected (one-hub rule); B) replace the loop with `topcoat::serve` and re-implement WS push as a Topcoat route; C) keep the hub as-is, Topcoat only in the loopback pilot bin | **C now**: the custom WS loop is load-bearing; file an upstream feature request for "Topcoat as a tower service / embeddable router" and revisit |
| **rusty-engine** | hand-rolled `accept_loop` in `src/serve.rs` with model completions, keep-live and metrics; `ui/index.html` is not even served by it | same A/B/C as the hub | **C now**: design band, same upstream dependency |
| **telenetis** | axum app served with `into_make_service_with_connect_info`; the proxy POST gate reads `ConnectInfo` | adapt `RemoteAddr` -> `ConnectInfo` in an axum layer if `topcoat::router::RemoteAddr` is public; otherwise refactor the gate | design first; also never start a second `:9800` poller against the live bot |
| **rebook** | owner WIP in the working tree (Cargo.toml among modified files) | wait for a clean tree | wrap next after the owner commit |
| **LinFS** | `ui/` static page; only server = axum `/api/fs/*` fallback in `linfs-mount` (`:9998`) | wrap done 2026-12-16 (`346cc78`); runtime parity needs a mounted image | done |

## Upstream ask (for GSV hub + rusty-engine)

**Issue draft (cannot be filed from this box: `gh` is not authenticated):**

> **Title:** Expose an embeddable router / tower service from `topcoat-router`
>
> **Context:** Topcoat 0.12.1's `RouterService` implements `Service<Request<Incoming>>` only, and
> `Router::handle` is not public, so Topcoat can only own the listener. `TowerRoute` supports the
> opposite direction (tower service inside Topcoat).
>
> **Ask:** a supported way to call a Topcoat `Router` with an arbitrary `http::Request<B>` (or a
> `tower::Service` impl over `Request<B>`), so Topcoat can be mounted inside an existing server
> (axum, hyper, hand-rolled accept loops) instead of replacing it.
>
> **Why:** products with custom serve loops (WebSocket upgrade handling on the raw stream,
> per-connection metrics) cannot hand the listener to Topcoat but still want Topcoat pages.

Deliver it through <https://github.com/tokio-rs/topcoat/issues> when a GitHub-authenticated session
exists.
