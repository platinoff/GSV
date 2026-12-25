//! gsv-agentportal — explicit, revocable pairing of an agent (Muse /
//! xbot) with a local GSV ecosystem workspace.
//!
//! Scaffold band state: **built, not connected**. Sign-in (Google/social)
//! is design + integration points only; no Muse/xbot API is invented and
//! no authorization is faked. See README.md for architecture and the
//! proposed/registered/built/connected state ladder.

pub mod audit;
pub mod config;
pub mod gitmask;
pub mod http;
pub mod tray;
