//! UI fragments — server-rendered card body HTML (Rust, ratio-safe).
//!
//! The dashboard cards are rendered here instead of in `ui/index.html` so the
//! JS glue stays thin and the Rust ratio holds. Each renderer takes the card's
//! wire `Value` and returns the card-body HTML exactly as the former JS
//! `render*` functions produced it.

use serde_json::Value;

/// HTML-escape a string (`&`, `<`, `>`, quotes), matching the JS `esc` helper
/// for text plus quote entities so escaped values are safe inside the
/// single-quoted attributes every renderer emits.
pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\'', "&#39;")
        .replace('"', "&quot;")
}

/// Table markup, matching the JS `tab` helper (headers raw, cells pre-built).
pub fn tab(headers: &[&str], rows: Vec<Vec<String>>) -> String {
    let rows = if rows.is_empty() {
        vec![headers
            .iter()
            .map(|_| "<span class='dim'>—</span>".to_string())
            .collect()]
    } else {
        rows
    };
    let mut out = String::from("<table><tr>");
    for h in headers {
        out.push_str(&format!("<th>{h}</th>"));
    }
    out.push_str("</tr>");
    for row in rows {
        out.push_str("<tr>");
        for cell in row {
            out.push_str(&format!("<td>{cell}</td>"));
        }
        out.push_str("</tr>");
    }
    out.push_str("</table>");
    out
}

/// Progress bar markup, matching the JS `bar` helper.
pub fn bar(pct: f64) -> String {
    let w = pct.clamp(0.0, 100.0);
    format!(
        "<div style='background:var(--line);border-radius:6px;height:10px;margin:6px 0;overflow:hidden'><div style='width:{w}%;height:100%;background:var(--accent)'></div></div><div class='dim'>{w}% closed</div>"
    )
}

/// Consistent error-state marker (HTML fragment).
pub(crate) fn err_html(msg: &str) -> String {
    format!("<span class='err'>{}</span>", esc(msg))
}

/// Consistent empty-state marker (HTML fragment).
pub(crate) fn empty_html(label: &str) -> String {
    format!("<div class='dim'>{label} — no data</div>")
}

/// Status chip for settings / telegram / MCP heads.
fn pill(kind: &str, text: &str) -> String {
    let class = if kind.is_empty() {
        "pill".to_string()
    } else {
        format!("pill {kind}")
    };
    format!("<span class='{class}'>{}</span>", esc(text))
}

/// Labeled control (settings form).
fn set_field(label: &str, control: &str) -> String {
    format!(
        "<label class='set-field'><span>{}</span>{}</label>",
        esc(label),
        control
    )
}

fn set_input(id: &str, typ: &str, value: &str, placeholder: &str, aria: &str) -> String {
    let extra = if typ == "password" {
        " autocomplete='new-password'"
    } else {
        " autocomplete='off'"
    };
    format!(
        "<input id='{id}' type='{typ}' value='{}' placeholder='{}' aria-label='{}'{extra}>",
        esc(value),
        esc(placeholder),
        esc(aria)
    )
}

fn set_select(id: &str, aria: &str, current: &str, options: &[(&str, &str)]) -> String {
    let mut out = format!("<select id='{id}' aria-label='{}'>", esc(aria));
    for (val, label) in options {
        let sel = if *val == current { " selected" } else { "" };
        out.push_str(&format!(
            "<option value='{}'{sel}>{}</option>",
            esc(val),
            esc(label)
        ));
    }
    out.push_str("</select>");
    out
}

/// Galaxy chrome for forms + scrollbars (`GET /api/ui/load-palette` append).
pub fn chrome_controls_stylesheet() -> String {
    r#"
html{color-scheme:dark}
.shell-nav,.card .body,pre.out{scrollbar-width:thin;scrollbar-color:rgba(126,184,255,0.5) rgba(12,18,30,0.45)}
.shell-nav::-webkit-scrollbar,.card .body::-webkit-scrollbar,pre.out::-webkit-scrollbar{width:8px;height:8px}
.shell-nav::-webkit-scrollbar-track,.card .body::-webkit-scrollbar-track,pre.out::-webkit-scrollbar-track{background:rgba(12,18,30,0.55);border-radius:8px}
.shell-nav::-webkit-scrollbar-thumb,.card .body::-webkit-scrollbar-thumb,pre.out::-webkit-scrollbar-thumb{background:linear-gradient(180deg,rgba(126,184,255,0.55),rgba(196,165,255,0.4));border-radius:8px;border:2px solid rgba(12,18,30,0.45)}
.shell-nav::-webkit-scrollbar-thumb:hover,.card .body::-webkit-scrollbar-thumb:hover,pre.out::-webkit-scrollbar-thumb:hover{background:rgba(126,184,255,0.85)}
.set-head,.tg-head{display:flex;flex-wrap:wrap;gap:6px;align-items:center;margin:0 0 10px}
.pill{display:inline-flex;align-items:center;padding:2px 8px;border-radius:999px;font-size:10px;letter-spacing:0.04em;text-transform:uppercase;border:1px solid var(--line);background:rgba(126,184,255,0.08);color:var(--dim)}
.pill.ok{color:var(--ok);border-color:rgba(63,185,110,0.4);background:rgba(63,185,110,0.1)}
.pill.warn{color:var(--warn);border-color:rgba(224,168,60,0.45);background:rgba(224,168,60,0.1)}
.set-banner{padding:8px 10px;border-radius:8px;border:1px solid rgba(224,168,60,0.45);background:rgba(224,168,60,0.12);color:var(--warn);margin:0 0 10px}
.set-form{display:grid;gap:8px;margin-top:4px}
.set-field{display:grid;gap:3px;min-width:0}
.set-field>span{font-size:10px;letter-spacing:0.05em;text-transform:uppercase;color:var(--dim)}
.set-row{display:grid;grid-template-columns:repeat(auto-fit,minmax(132px,1fr));gap:8px}
.set-wf{display:flex;flex-wrap:wrap;gap:6px;align-items:center}
.chip{display:inline-flex;gap:6px;align-items:center;padding:3px 8px;border:1px solid var(--line);border-radius:999px;background:var(--panel2);color:var(--fg);font-size:11px;cursor:pointer}
.set-wf .chip:has(input:checked),.chip:has(input:checked){border-color:var(--accent);color:var(--accent);background:rgba(126,184,255,0.1)}
.set-wf input,.chip input{accent-color:var(--accent);margin:0}
.set-actions{display:flex;justify-content:flex-end;gap:8px;margin-top:2px}
input[type=password],input[type=number],input[type=checkbox],select{background:var(--panel2);color:var(--fg);border:1px solid var(--line);border-radius:6px;font:inherit}
input[type=password],input[type=number],select{width:100%;padding:6px 8px}
input[type=number]{min-width:0}
.kv{margin:0 0 8px}
.kv td:first-child{color:var(--dim);width:36%}
.ico{display:inline-block;vertical-align:-3px;margin-right:6px;flex:0 0 16px;color:var(--accent)}
h2 .ico{color:var(--rust);margin-right:8px}
.nav-tab{display:flex;align-items:center}
.nav-chips a{display:inline-flex;align-items:center;gap:4px}
.about-hero{display:flex;gap:10px;align-items:flex-start;margin:0 0 10px}
.about-mark{padding:8px;border:1px solid var(--line);border-radius:10px;background:var(--panel2)}
.about-mark .ico{width:28px;height:28px;margin:0}
.about-h{margin:14px 0 6px;font-size:12px;color:var(--accent)}
.about-ol{margin:0;padding-left:18px}
.about-ol li{margin:0 0 4px}
.about-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(220px,1fr));gap:6px}
.about-item{display:flex;gap:8px;align-items:flex-start;padding:6px 8px;border:1px solid var(--line);border-radius:8px;text-decoration:none;color:inherit;background:var(--panel2)}
.about-item:hover{border-color:var(--accent)}
.about-item strong{display:block}
.about-sheet{width:100%;max-width:540px;border:1px solid var(--line);border-radius:8px;background:#0a0e18;margin:0 0 8px}
.ratio-ring{float:right;margin:0 0 8px 8px}
#gsvTip{position:fixed;z-index:2000;max-width:280px;padding:6px 8px;border-radius:6px;border:1px solid var(--line);background:#1a2233;color:var(--fg);font-size:var(--fs-meta,11px);line-height:1.35;display:none;pointer-events:none;box-shadow:0 8px 24px rgba(0,0,0,0.45)}
body .card[data-card=about]{display:flex;flex-direction:column}
"#
    .to_string()
}

/// `Some(msg)` when the wire explicitly reports `ok:false` (missing `ok` = ok).
pub(crate) fn not_ok(d: &Value) -> Option<String> {
    if d.get("ok").and_then(Value::as_bool) == Some(false) {
        Some(
            d.get("error")
                .and_then(Value::as_str)
                .unwrap_or("unavailable")
                .to_string(),
        )
    } else {
        None
    }
}

pub(crate) fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn u(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

pub(crate) fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

/// One dashboard group (sidebar nav).
#[derive(Debug, Clone, Copy)]
pub struct UiGroup {
    pub id: &'static str,
    pub label: &'static str,
    pub cards: &'static [&'static str],
}

/// Default hash/localStorage group.
pub const DEFAULT_GROUP: &str = "sprint";

/// Grouped information architecture (ops / vision / sprint / studio).
pub const UI_GROUPS: [UiGroup; 4] = [
    UiGroup {
        id: "ops",
        label: "Ops",
        cards: &[
            "about",
            "health",
            "sysmon",
            "products",
            "fingerprints",
            "ranks",
            "sw",
            "watchdog",
            "mcp",
            "settings",
            "telegram",
            "tickets",
            "update",
            "tracker",
            "sli",
            "toolchain",
            "hooks-tests",
            "hooks-bench",
            "preview",
            "terminal",
        ],
    },
    UiGroup {
        id: "vision",
        label: "Vision",
        cards: &["vision", "vision-map", "vision-sync", "doc-preview"],
    },
    UiGroup {
        id: "sprint",
        label: "Sprint",
        cards: &[
            "sprint-queue",
            "sprint-board",
            "sprint-progress",
            "sprint-map",
            "sprint-focus",
        ],
    },
    UiGroup {
        id: "studio",
        label: "Studio",
        cards: &[
            "ide",
            "omni",
            "usage",
            "ratio",
            "speed-index",
            "rust-diagnostics",
            "rust-intel",
            "keep-live",
            "vdc",
            "wgpu-cluster",
            "mds",
        ],
    },
];

/// Chrome-only CARD_NAMES (header/backdrop — not dashboard groups).
pub const CHROME_CARDS: [&str; 8] = [
    "galaxy-backdrop",
    "starfield",
    "rss-ticker",
    "gpu-mode",
    "power-menu",
    "panel-dock",
    "fullscreen",
    "node-search",
];

/// `GET /api/ui/layout` — groups + default group + chrome card ids + nav HTML + header.
pub fn layout_wire() -> Value {
    serde_json::json!({
        "ok": true,
        "default_group": DEFAULT_GROUP,
        "groups": UI_GROUPS.iter().map(|g| {
            let blurb = crate::boxes::guide::GROUP_GUIDE
                .iter()
                .find(|(id, _, _)| *id == g.id)
                .map(|row| row.2)
                .unwrap_or("");
            serde_json::json!({
                "id": g.id,
                "label": g.label,
                "blurb": blurb,
                "cards": g.cards,
            })
        }).collect::<Vec<_>>(),
        "cards": crate::boxes::guide::layout_cards_json(),
        "chrome": CHROME_CARDS,
        "html": render_nav(DEFAULT_GROUP),
        "header": render_header(),
    })
}

/// Default GPU-mode chrome wire (FX matches StarfieldMode fallback).
pub fn chrome_gpu_wire() -> Value {
    serde_json::json!({
        "ok": true,
        "mode": "fx",
        "active": true,
        "modes": ["eco", "fx", "ms"],
    })
}

/// Power-menu chrome wire — actions the header already exposes.
pub fn chrome_power_wire() -> Value {
    serde_json::json!({
        "ok": true,
        "level": "eco",
        "actions": [
            {"id": "soft", "label": "Soft sync Vision"},
            {"id": "reload", "label": "Reload UI"},
            {"id": "offline", "label": "Force offline"},
        ],
    })
}

/// Panel-dock chrome wire — collapsed set is client-owned, so default empty.
pub fn chrome_dock_wire() -> Value {
    serde_json::json!({ "ok": true, "panels": [] })
}

/// Fullscreen chrome wire — off until a card is expanded.
pub fn chrome_fullscreen_wire() -> Value {
    serde_json::json!({
        "ok": true,
        "active": false,
        "label": "fullscreen",
    })
}

/// Inner sidebar HTML (tabs + chips) for `#shellNav` — no wrapping `<nav>`.
pub fn render_nav(active: &str) -> String {
    let mut out = String::new();
    for g in &UI_GROUPS {
        let cls = if g.id == active {
            "nav-tab active"
        } else {
            "nav-tab"
        };
        let gblurb = crate::boxes::guide::GROUP_GUIDE
            .iter()
            .find(|(id, _, _)| *id == g.id)
            .map(|row| row.2)
            .unwrap_or(g.label);
        let gicon = match g.id {
            "ops" => "health",
            "vision" => "vision",
            "sprint" => "sprint-focus",
            "studio" => "omni",
            _ => "about",
        };
        out.push_str(&format!(
            "<button type='button' class='{cls}' data-group='{id}' aria-current='{cur}'{tip}>{icon}{label}</button><div class='nav-chips' data-for='{id}'>",
            id = g.id,
            cur = if g.id == active { "page" } else { "false" },
            tip = crate::boxes::guide::tip_attrs(gblurb),
            icon = crate::boxes::guide::icon_markup(gicon),
            label = esc(g.label),
        ));
        for c in g.cards {
            let (title, blurb) = crate::boxes::guide::entry(c)
                .map(|e| (e.title, e.blurb))
                .unwrap_or((*c, *c));
            out.push_str(&format!(
                "<a href='#b-{c}' data-group='{id}' data-card-jump='{c}'{tip}>{icon}{title}</a>",
                id = g.id,
                tip = crate::boxes::guide::tip_attrs(blurb),
                icon = crate::boxes::guide::icon_markup(c),
                title = esc(title),
            ));
        }
        out.push_str("</div>");
    }
    out
}

/// Inner header-actions HTML for `#headerActions` — About / GPU / Auto / Resync / Power.
pub fn render_header() -> String {
    let tip = crate::boxes::guide::tip_attrs;
    let mut out = String::new();
    out.push_str(&format!(
        "<span class='type-scale' role='group' aria-label='Text size, default 14'><button type='button' data-action='type-down' aria-label='Smaller text'{}>A−</button><span id='typeSize'>14</span><button type='button' data-action='type-up' aria-label='Larger text'{}>A+</button></span>",
        tip("Smaller text. Default 14. Range 12–18."),
        tip("Larger text. Default 14. Range 12–18."),
    ));
    out.push_str(&format!(
        "<button type='button' data-action='about-jump' data-group='ops' data-card-jump='about' aria-label='Open About guide'{}>About</button>",
        tip("English guide: groups, cards, hover tips, and header controls.")
    ));
    out.push_str(&format!(
        "<button id='btnGpu' class='badge gpu' aria-label='GPU mode — cycle Eco, FX, Ms' type='button' data-action='gpu-cycle'{}>FX</button>",
        tip("GPU mode — Eco few stars, FX full glow, Ms medium. Click to cycle.")
    ));
    out.push_str(&format!(
        "<button id='btnAuto' class='badge' aria-label='Toggle auto-refresh cards' type='button' data-action='auto-toggle'{}>Auto</button>",
        tip("Auto-refresh visible Galaxy cards every 60s. Telegram poll is its own loop.")
    ));
    out.push_str(&format!(
        "<button type='button' data-action='resync'{}>Resync</button>",
        tip("Refresh Galaxy cards now.")
    ));
    out.push_str(&format!(
        "<button type='button' data-action='notify-update'{}>notify update</button>",
        tip("Tell the server a new binary exists. Does not swap yet — use the Update badge for that.")
    ));
    out.push_str(&format!(
        "<button id='btnPower' class='badge' aria-haspopup='true' aria-expanded='false' aria-label='Vision power menu' type='button' data-action='power-toggle'{}>Power</button>",
        tip("Vision power — soft sync, reload cards, or force offline.")
    ));
    out.push_str("<div id='powerMenu' class='power-menu' role='menu' aria-label='Vision power'>");
    out.push_str(&format!(
        "<button type='button' role='menuitem' data-action='power-soft'{}>Soft sync Vision</button>",
        tip("Remirror docs/vision snapshots, then refresh cards.")
    ));
    out.push_str(&format!(
        "<button type='button' role='menuitem' data-action='power-reload'{}>Reload UI</button>",
        tip("Refresh all Galaxy cards without remirroring Vision.")
    ));
    out.push_str(&format!(
        "<button type='button' role='menuitem' class='err' data-action='power-offline'{}>Force offline</button></div>",
        tip("Mark the page offline without stopping the server. For testing the badge.")
    ));
    out
}

/// Every dashboard card id appears in exactly one [`UI_GROUPS`] entry.
pub fn layout_card_ids() -> Vec<&'static str> {
    UI_GROUPS
        .iter()
        .flat_map(|g| g.cards.iter().copied())
        .collect()
}

/// Tracker card (`/api/tracker`).
pub fn render_tracker(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let sp = &d["sprints"];
    let open = arr(&sp["open"]).len();
    let closed = arr(&sp["closed"]).len();
    let total = u(&sp["total"]);
    let next_raw = s(&sp["next"]);
    let next = if next_raw.is_empty() {
        "—".to_string()
    } else {
        esc(&next_raw)
    };
    let mut out = format!(
        "<div class='dim'>open {open} · closed {closed} · total {total} · next <kbd>{next}</kbd></div>"
    );
    let rows: Vec<Vec<String>> = arr(&d["records"])
        .iter()
        .map(|r| {
            vec![
                esc(&s(&r["kind"])),
                esc(&s(&r["label"])),
                esc(&s(&r["status"])),
                format!("<span class='dim'>{}</span>", esc(&s(&r["at"]))),
            ]
        })
        .collect();
    if rows.is_empty() {
        out.push_str(&empty_html("tracker records"));
        return out;
    }
    out.push_str(&tab(&["kind", "label", "status", "at"], rows));
    out
}

/// SLI console card (`/api/sli`).
pub fn render_sli(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let c = &d["catalog"];
    let used = u(&c["used_count"]);
    let unused = u(&c["unused_count"]);
    let mut out =
        format!("<div class='dim'>used {used} · unused (new SLI candidates) {unused}</div>");
    let rows: Vec<Vec<String>> = arr(&c["entries"])
        .iter()
        .map(|e| {
            let mark = if b(&e["used"]) {
                "<span class='ok'>●</span>".to_string()
            } else {
                "<span class='dim'>○</span>".to_string()
            };
            vec![
                mark,
                format!("<kbd>{}</kbd>", esc(&s(&e["name"]))),
                esc(&s(&e["kind"])),
                format!("<span class='dim'>{}</span>", esc(&s(&e["description"]))),
            ]
        })
        .collect();
    if rows.is_empty() {
        out.push_str(&empty_html("sli entries"));
        return out;
    }
    out.push_str(&tab(&["", "cmd", "kind", "desc"], rows));
    out
}

/// Toolchain card (`/api/toolchain`).
pub fn render_toolchain(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let rows: Vec<Vec<String>> = arr(&d["entries"])
        .iter()
        .map(|e| {
            vec![
                format!("<kbd>{}</kbd>", esc(&s(&e["tool"]))),
                esc(&s(&e["version"])),
                format!("<span class='dim'>{}</span>", esc(&s(&e["source"]))),
            ]
        })
        .collect();
    if rows.is_empty() {
        return empty_html("toolchain entries");
    }
    tab(&["tool", "version", "source"], rows)
}

/// Ratio card (`/api/ratio`).
pub fn render_ratio(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let cls = if b(&d["meets_min_ratio"]) {
        "ok"
    } else {
        "err"
    };
    let pct = f(&d["rust_ratio_pct"]);
    let band = f(&d["formal_band_min"]) * 100.0;
    let mut out = format!(
        "{}<div>Rust ratio <span class='{cls}'>{pct:.2}%</span> · band min {band:.0}%</div>",
        crate::boxes::guide::ratio_ring_svg(pct, band)
    );
    out.push_str(&format!(
        "<div class='dim'>rust {} / non-rust {} · product {}</div>",
        u(&d["rust_loc"]),
        u(&d["non_rust_product_loc"]),
        u(&d["product_loc_total"]),
    ));
    let mut rows: Vec<Vec<String>> = Vec::new();
    if let Some(obj) = d["by_category"].as_object() {
        rows = obj
            .iter()
            .map(|(k, v)| {
                vec![
                    k.clone(),
                    u(&v["files"]).to_string(),
                    u(&v["loc"]).to_string(),
                ]
            })
            .collect();
    }
    if rows.is_empty() {
        out.push_str(&empty_html("ratio by-category"));
        return out;
    }
    out.push_str(&tab(&["category", "files", "loc"], rows));
    out
}

/// Sprint Queue card (`/api/vision/sprint-queue`).
pub fn render_sprint_queue(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let active = esc(&s(&d["active_sprint"]));
    let mut out = format!(
        "<div class='dim'>rev <kbd>{}</kbd> · next <span class='sprint-pill'>{}</span> · last closed <kbd>{}</kbd></div>",
        esc(&s(&d["revision"])),
        esc(&s(&d["next_sprint"])),
        esc(&s(&d["last_sprint_closed"])),
    );
    out.push_str(&format!(
        "<div>active <span class='sprint-pill'>{active}</span> · open <span class='ok'>{}</span></div>",
        u(&d["open_count"]),
    ));
    let planned = arr(&d["planned"]);
    out.push_str(&format!(
        "<details style='margin-top:6px'><summary>planned ({})</summary>",
        planned.len()
    ));
    let rows = planned
        .iter()
        .map(|p| {
            let pclass = if s(&p["id"]) == s(&d["active_sprint"]) {
                "open"
            } else if s(&p["id"]) == s(&d["next_sprint"]) {
                "next"
            } else {
                "closed"
            };
            vec![
                format!("<span class='squeue {pclass}'>{}</span>", esc(&s(&p["id"]))),
                format!("<span class='squeue-st'>{}</span>", esc(&s(&p["status"]))),
                esc(&s(&p["category"])),
                esc(&s(&p["title"])),
            ]
        })
        .collect();
    out.push_str(&tab(&["id", "status", "category", "title"], rows));
    out.push_str("</details>");
    out
}

/// Sprint Progress card (`/api/vision/sprint-progress`).
pub fn render_sprint_progress(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let mut out = format!(
        "<div class='dim'>rev <kbd>{}</kbd></div>",
        esc(&s(&d["revision"]))
    );
    out.push_str(&format!(
        "<div>open <span class='warn'>{}</span> · closed <span class='ok'>{}</span> · planned <span class='dim'>{}</span> · total <span class='dim'>{}</span></div>",
        u(&d["open_count"]),
        u(&d["closed_count"]),
        u(&d["planned_count"]),
        u(&d["total"]),
    ));
    out.push_str(&bar(f(&d["progress_pct"])));
    let rows = arr(&d["layers"])
        .iter()
        .map(|l| {
            vec![
                format!("<kbd>{}</kbd>", esc(&s(&l["id"]))),
                s(&l["z"]),
                format!("<span class='dim'>{}</span>", u(&l["node_count"])),
                format!("<span class='ok'>{}</span>", u(&l["linked_count"])),
            ]
        })
        .collect();
    out.push_str(&tab(&["layer", "z", "nodes", "linked"], rows));
    out
}

/// Speed Index card (`/api/vision/speeds`).
pub fn render_speed_index(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    if !b(&d["present"]) {
        return "<div class='dim'>no speed_index.json — run cargo xtask record-speed</div>"
            .to_string();
    }
    let si = &d["speed_index"];
    let l = &si["latest"];
    let wall = f(&l["test_ci_wall_secs"]);
    let bench_ns = l["last_bench_median_ns"].as_f64();
    let bench = match bench_ns {
        Some(ns) => format!("{:.2} ms", ns / 1e6),
        None => "—".to_string(),
    };
    let okmark = if b(&l["test_ci_ok"]) {
        " <span class='ok'>ok</span>".to_string()
    } else {
        " <span class='err'>fail</span>".to_string()
    };
    let mut out = format!(
        "<div class='dim'>{} · {} · git {}</div>",
        esc(&s(&si["host_label"])),
        esc(&s(&si["generated_at"])),
        esc(&s(&si["git_head"])),
    );
    out.push_str(&format!(
        "<div>test-ci <kbd>{wall:.1}s</kbd>{okmark} · bench <kbd>{bench}</kbd></div>"
    ));
    out.push_str(&format!(
        "<div class='dim'>{} test-ci rows · {} bench rows</div>",
        u(&si["test_ci_count"]),
        u(&si["bench_count"]),
    ));
    out
}

/// Rust Diagnostics card (`/api/vision/rust-diagnostics`).
pub fn render_rust_diagnostics(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    if !b(&d["present"]) {
        return "<div class='dim'>no rust_diagnostics.json — run cargo xtask record-rust</div>"
            .to_string();
    }
    let rd = &d["rust_diagnostics"];
    let l = &rd["latest"];
    let warnings = u(&l["warnings"]);
    let errors = u(&l["errors"]);
    let wcls = if warnings > 0 { "warn" } else { "ok" };
    let ecls = if errors > 0 { "err" } else { "ok" };
    let okmark = if b(&l["ok"]) {
        " <span class='ok'>clean</span>".to_string()
    } else {
        " <span class='err'>fail</span>".to_string()
    };
    let mut out = format!(
        "<div class='dim'>{} · {} · git {}</div>",
        esc(&s(&rd["host_label"])),
        esc(&s(&rd["generated_at"])),
        esc(&s(&rd["git_head"])),
    );
    out.push_str(&format!(
        "<div>warnings <span class='{wcls}'>{warnings}</span> · errors <span class='{ecls}'>{errors}</span>{okmark} · <span class='dim'>{} history rows</span></div>",
        u(&rd["history_count"]),
    ));
    let codes = arr(&l["top_codes"]);
    if !codes.is_empty() {
        let top: Vec<String> = codes
            .iter()
            .take(5)
            .map(|c| format!("<kbd>{}</kbd>", esc(&s(c))))
            .collect();
        out.push_str(&format!("<div class='dim'>top: {}</div>", top.join(" ")));
    }
    out
}

/// RustSec/OSV radar card (`/api/ui/card/rust-intel`, GET /api/rust-intel).
pub fn render_rust_intel(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let c = &d["counts"];
    let fresh = b(&d["fresh"]);
    let fcls = if fresh { "ok" } else { "dim" };
    let mut out = format!(
        "<div class='dim'>source <kbd>{}</kbd> · deps {} · fresh <span class='{fcls}'>{}</span></div>",
        esc(&s(&d["source"])),
        u(&d["deps_total"]),
        if fresh { "yes" } else { "no" },
    );
    out.push_str(&format!(
        "<div>critical <span class='err'>{}</span> · high <span class='err'>{}</span> · moderate {} · low {} · unknown {}</div>",
        u(&c["critical"]),
        u(&c["high"]),
        u(&c["moderate"]),
        u(&c["low"]),
        u(&c["unknown"]),
    ));
    let rows = arr(&d["advisories"]);
    if rows.is_empty() {
        let hint = s(&d["hint"]);
        if !hint.is_empty() {
            out.push_str(&format!("<div class='dim'>{}</div>", esc(&hint)));
        } else {
            out.push_str("<div class='ok'>No advisories — Cargo.lock deps clean</div>");
        }
    } else {
        out.push_str(
            "<table class='intel-tbl'><thead><tr><th>sev</th><th>package</th><th>ver</th><th>id</th><th>summary</th></tr></thead><tbody>",
        );
        for a in rows.iter().take(40) {
            let sev = s(&a["severity"]);
            let sevcls = match sev.as_str() {
                "critical" | "high" => "err",
                "moderate" => "warn",
                _ => "dim",
            };
            out.push_str(&format!(
                "<tr><td><span class='{sevcls}'>{}</span></td><td>{}</td><td>{}</td><td><kbd>{}</kbd></td><td>{}</td></tr>",
                esc(&sev),
                esc(&s(&a["package"])),
                esc(&s(&a["version"])),
                esc(&s(&a["id"])),
                esc(&s(&a["summary"])),
            ));
        }
        out.push_str("</tbody></table>");
    }
    // #B framework freshness over direct Cargo.toml deps (crates.io latest).
    let uc = &d["update_counts"];
    let behind = u(uc.get("patch").unwrap_or(&Value::Null))
        + u(uc.get("minor").unwrap_or(&Value::Null))
        + u(uc.get("major").unwrap_or(&Value::Null));
    out.push_str(&format!(
        "<div style='margin-top:8px'>framework: direct {} · current {} · <span class='warn'>behind {}</span> (major <span class='err'>{}</span> minor {} patch {}) unknown {}</div>",
        u(&d["deps_direct"]),
        u(uc.get("current").unwrap_or(&Value::Null)),
        behind,
        u(uc.get("major").unwrap_or(&Value::Null)),
        u(uc.get("minor").unwrap_or(&Value::Null)),
        u(uc.get("patch").unwrap_or(&Value::Null)),
        u(uc.get("unknown").unwrap_or(&Value::Null)),
    ));
    let urows: Vec<Value> = arr(&d["updates"])
        .into_iter()
        .filter(|x| {
            let k = s(&x["kind"]);
            k == "minor" || k == "major" || k == "patch"
        })
        .collect();
    if !urows.is_empty() {
        out.push_str(
            "<table class='fresh-tbl'><thead><tr><th>crate</th><th>installed</th><th>latest</th><th>gap</th></tr></thead><tbody>",
        );
        for x in urows.iter().take(30) {
            let k = s(&x["kind"]);
            let kcls = if k == "major" { "err" } else { "warn" };
            out.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td><span class='{kcls}'>{}</span></td></tr>",
                esc(&s(&x["name"])),
                esc(&s(&x["installed"])),
                esc(&s(&x["latest"])),
                esc(&k),
            ));
        }
        out.push_str("</tbody></table>");
    }
    let props = arr(&d["proposals"]);
    if !props.is_empty() {
        out.push_str(&format!(
            "<div style='margin-top:8px'>updates to run ({})</div><table class='patch-tbl'><thead><tr><th>why</th><th>crate</th><th>cmd</th></tr></thead><tbody>",
            props.len()
        ));
        for p in props.iter().take(20) {
            let why = s(&p["reason"]);
            let wcls = if why == "security" { "err" } else { "warn" };
            out.push_str(&format!(
                "<tr><td><span class='{wcls}'>{}</span></td><td>{}</td><td><kbd>{}</kbd></td></tr>",
                esc(&why),
                esc(&s(&p["crate_name"])),
                esc(&s(&p["command"])),
            ));
        }
        out.push_str("</tbody></table><div class='dim'>proposals only — apply via the command, nothing runs silently.</div>");
    }
    // #C.3 cargo-deny stream (deny.toml; HARD rules-check gate on license/ban).
    if let Some(deny) = d.get("deny") {
        let dsrc = s(&deny["source"]);
        let dcls = |n: &Value| if u(n) > 0 { "err" } else { "ok" };
        let dfcls = if b(&deny["fresh"]) { "ok" } else { "dim" };
        out.push_str(&format!(
            "<div style='margin-top:8px'>deny{}: license <span class='{}'>{}</span>/<span class='{}'>{} warn</span> · ban <span class='{}'>{}</span> · advisory err {} · advisory warn {} · <span class='{dfcls}'>fresh {}</span></div>",
            if dsrc.as_str() == "deny" {
                String::new()
            } else {
                format!(" ({dsrc})")
            },
            dcls(&deny["license_errors"]),
            u(&deny["license_errors"]),
            dcls(&deny["license_warnings"]),
            u(&deny["license_warnings"]),
            dcls(&deny["ban_errors"]),
            u(&deny["ban_errors"]),
            u(&deny["advisory_errors"]),
            u(&deny["advisory_warnings"]),
            b(&deny["fresh"]),
        ));
        let ddiags = arr(&deny["diagnostics"]);
        if !ddiags.is_empty() {
            out.push_str(
                "<table class='fresh-tbl'><thead><tr><th>sev</th><th>crate</th><th>finding</th></tr></thead><tbody>",
            );
            for x in ddiags.iter().take(10) {
                let sev = s(&x["severity"]);
                let cls = if sev == "error" { "err" } else { "warn" };
                out.push_str(&format!(
                    "<tr><td><span class='{cls}'>{sev}</span></td><td>{}</td><td>{}</td></tr>",
                    esc(&s(&x["krate"])),
                    esc(&s(&x["message"])),
                ));
            }
            out.push_str("</tbody></table>");
        }
        for h in arr(&deny["hints"]).iter().take(2) {
            out.push_str(&format!("<div class='dim'>{}</div>", esc(&s(h))));
        }
    }
    // #C.4 dead-code hygiene stream (cargo-machete). Soft / advisory.
    if let Some(hyg) = d.get("hygiene") {
        let hsrc = s(&hyg["source"]);
        let hfind = arr(&hyg["findings"]);
        let hcls = if hfind.is_empty() { "ok" } else { "warn" };
        out.push_str(&format!(
            "<div style='margin-top:8px'>hygiene{}: dead-deps <span class='{hcls}'>{}</span> · <span class='dim'>fresh {}</span></div>",
            if hsrc.as_str() == "machete" { String::new() } else { format!(" ({hsrc})") },
            hfind.len(),
            b(&hyg["fresh"]),
        ));
        if !hfind.is_empty() {
            let names: Vec<String> = hfind
                .iter()
                .take(10)
                .map(|x| esc(&s(&x["crate_name"])))
                .collect();
            out.push_str(&format!(" <span class='dim'>{}</span>", names.join(", ")));
        }
        for h in arr(&hyg["hints"]).iter().take(2) {
            out.push_str(&format!("<div class='dim'>{}</div>", esc(&s(h))));
        }
    }
    // #C.5 workflow feed (GitHub open issues -> skills proposals). Soft / advisory.
    if let Some(wf) = d.get("workflow") {
        let wsrc = s(&wf["source"]);
        let wfind = arr(&wf["findings"]);
        let wcls = if wfind.is_empty() { "ok" } else { "warn" };
        out.push_str(&format!(
            "<div style='margin-top:8px'>workflow{}: open-issues <span class='{wcls}'>{}</span> · <span class='dim'>fresh {}</span></div>",
            if wsrc.as_str() == "github-api" { String::new() } else { format!(" ({wsrc})") },
            wfind.len(),
            b(&wf["fresh"]),
        ));
        if !wfind.is_empty() {
            let names: Vec<String> = wfind
                .iter()
                .take(10)
                .map(|x| esc(&s(&x["source_repo"])))
                .collect();
            out.push_str(&format!(" <span class='dim'>{}</span>", names.join(", ")));
        }
        for h in arr(&wf["hints"]).iter().take(2) {
            out.push_str(&format!("<div class='dim'>{}</div>", esc(&s(h))));
        }
    }
    out
}

/// Tests hooks card (`/api/hooks/tests`).
pub fn render_hooks_tests(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let diag = &d["diagnostics"];
    let bins = arr(&d["test_bins"]);
    let mut out = format!(
        "<div class='dim'>status: <kbd>{}</kbd> · test bins: {}</div>",
        esc(&s(&d["status"])),
        bins.len(),
    );
    if !diag.is_null() {
        let errors = u(&diag["errors"]);
        let cls = if errors > 0 { "err" } else { "ok" };
        out.push_str(&format!(
            "<div>diagnostics: <span class='{cls}'>warnings {} · errors {errors}</span></div>",
            u(&diag["warnings"]),
        ));
    }
    let joined: Vec<String> = bins.iter().take(30).map(|b| esc(&s(b))).collect();
    out.push_str(&format!(
        "<div style='margin-top:6px' class='dim'>{}</div>",
        joined.join(" · ")
    ));
    out
}

/// Bench hooks card (`/api/hooks/bench`).
pub fn render_hooks_bench(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let sp = &d["speed_index"];
    let dirs = arr(&d["criterion_dirs"]);
    let mut out = format!(
        "<div class='dim'>status: <kbd>{}</kbd> · criterion dirs: {}</div>",
        esc(&s(&d["status"])),
        dirs.len(),
    );
    if !sp.is_null() {
        let cls = if b(&sp["test_ci_ok"]) { "ok" } else { "err" };
        out.push_str(&format!(
            "<div>test-ci wall: <span class='{cls}'>{}s</span></div>",
            f(&sp["test_ci_wall_secs"]),
        ));
    }
    let joined: Vec<String> = dirs.iter().map(|dir| esc(&s(dir))).collect();
    out.push_str(&format!(
        "<div style='margin-top:6px' class='dim'>{}</div>",
        joined.join(" · ")
    ));
    out
}

/// Sprint Map card (`/api/vision/sprint-map`).
pub fn render_sprint_map(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let mut out = format!(
        "<div class='dim'>rev <kbd>{}</kbd> · nodes {} · next <kbd>{}</kbd> · last closed <kbd>{}</kbd></div>",
        esc(&s(&d["revision"])),
        u(&d["nodes_count"]),
        esc(&s(&d["next_sprint"])),
        esc(&s(&d["last_sprint_closed"])),
    );
    let rows: Vec<Vec<String>> = arr(&d["modules"])
        .iter()
        .map(|m| {
            vec![
                format!("<kbd>{}</kbd>", esc(&s(&m["id"]))),
                esc(&s(&m["layer"])),
                format!("<span class='ok'>{}</span>", u(&m["targets"])),
            ]
        })
        .collect();
    out.push_str(&tab(&["module", "layer", "targets"], rows));
    let kinds: Vec<String> = arr(&d["kinds"])
        .iter()
        .map(|k| format!("<kbd>{}</kbd>×{}", esc(&s(&k["kind"])), u(&k["count"])))
        .collect();
    out.push_str(&format!(
        "<div class='dim' style='margin-top:6px'>kinds: {}</div>",
        kinds.join(" ")
    ));
    let links = arr(&d["links"]);
    out.push_str(&format!(
        "<details style='margin-top:6px'><summary>links ({})</summary>",
        links.len()
    ));
    let rows: Vec<Vec<String>> = links
        .iter()
        .map(|l| {
            vec![
                format!("<kbd>{}</kbd>", esc(&s(&l["kind"]))),
                esc(&s(&l["from"]["id"])),
                "→".to_string(),
                esc(&s(&l["to"]["id"])),
            ]
        })
        .collect();
    out.push_str(&tab(&["kind", "from", "→", "to"], rows));
    out.push_str("</details>");
    out
}

/// Sprint Board card (`/api/vision/sprint-board`).
pub fn render_sprint_board(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let mut out = format!(
        "<div class='dim'>rev <kbd>{}</kbd> · next <span class='sprint-pill'>{}</span> · active <span class='sprint-pill'>{}</span></div>",
        esc(&s(&d["revision"])),
        esc(&s(&d["next_sprint"])),
        esc(&s(&d["active_sprint"])),
    );
    out.push_str(&format!(
        "<div>open <span class='warn'>{}</span> · closed <span class='ok'>{}</span> · total <span class='dim'>{}</span></div>",
        u(&d["open_count"]),
        u(&d["closed_count"]),
        u(&d["total"]),
    ));
    out.push_str(&bar(f(&d["progress_pct"])));
    for c in arr(&d["columns"]) {
        let entries = arr(&c["entries"]);
        out.push_str(&format!(
            "<details style='margin-top:6px'><summary>{} ({})</summary>",
            esc(&s(&c["name"])),
            u(&c["count"]),
        ));
        let rows: Vec<Vec<String>> = entries
            .iter()
            .map(|e| {
                let pclass = if s(&e["id"]) == s(&d["active_sprint"]) {
                    "open"
                } else if s(&e["status"]) == "closed" {
                    "closed"
                } else {
                    ""
                };
                vec![
                    format!("<span class='squeue {pclass}'>{}</span>", esc(&s(&e["id"]))),
                    format!("<span class='squeue-st'>{}</span>", esc(&s(&e["status"]))),
                    esc(&s(&e["title"])),
                ]
            })
            .collect();
        out.push_str(&tab(&["id", "status", "title"], rows));
        out.push_str("</details>");
    }
    out
}

/// OmniRouter card (`/api/omni`).
pub fn render_omni(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let providers = arr(&d["providers"]);
    let models = arr(&d["models"]);
    let rec = arr(&d["recommended"]);
    let routing = &d["routing"];
    let default_provider = s(&routing["default_provider"]);
    let mut out = format!(
        "<div class='dim'>providers {} · models {} · default <kbd>{}</kbd> · research {}</div>",
        providers.len(),
        models.len(),
        esc(&default_provider),
        esc(&s(&d["researched_at"])),
    );
    let selected = s(&d["selected_product"]);
    let account = s(&d["account_product"]);
    if !selected.is_empty() && selected != account && selected != "gsv" {
        let acc = if account.is_empty() { "gsv" } else { &account };
        out.push_str(&err_html(&format!(
            "OmniRouter keys are {acc} data/omni.toml — not {selected} account"
        )));
    }
    if default_provider.is_empty() {
        out.push_str(&err_html("omni unavailable"));
        return out;
    }
    let rec_ids: Vec<String> = rec
        .iter()
        .map(|m| format!("<kbd>{}</kbd>", esc(&s(&m["id"]))))
        .collect();
    out.push_str(&format!(
        "<div style='margin-top:6px'>recommended: {}</div>",
        if rec_ids.is_empty() {
            "—".to_string()
        } else {
            rec_ids.join(" ")
        }
    ));
    out.push_str(&format!(
        "<details style='margin-top:6px'><summary>Providers ({})</summary>",
        providers.len()
    ));
    let rows: Vec<Vec<String>> = providers
        .iter()
        .map(|p| {
            vec![
                format!("<kbd>{}</kbd>", esc(&s(&p["id"]))),
                esc(&s(&p["name"])),
                if b(&p["enabled"]) {
                    "<span class='ok'>on</span>".to_string()
                } else {
                    "<span class='err'>off</span>".to_string()
                },
                if b(&p["key_set"]) {
                    "<span class='ok'>key</span>".to_string()
                } else {
                    "<span class='dim'>no key</span>".to_string()
                },
                format!("<span class='dim'>{}</span>", esc(&s(&p["base_url"]))),
                {
                    let q = &p["quota"];
                    let rpm = q["rpm"]
                        .as_u64()
                        .map(|n| format!("{n}rpm"))
                        .unwrap_or_default();
                    let cool = q["cooldown_secs"].as_u64().unwrap_or(0);
                    if cool > 0 {
                        format!("<span class='err'>wait {cool}s</span>")
                    } else if b(&p["free"]) {
                        format!("<span class='ok'>free {rpm}</span>")
                    } else {
                        rpm
                    }
                },
            ]
        })
        .collect();
    out.push_str(&tab(
        &["id", "name", "state", "key", "base_url", "quota"],
        rows,
    ));
    out.push_str("</details>");
    out.push_str(&format!(
        "<details style='margin-top:6px'><summary>Models ({})</summary>",
        models.len()
    ));
    let rows: Vec<Vec<String>> = models
        .iter()
        .map(|m| {
            let ctx = m["context_window"]
                .as_u64()
                .map(format_number)
                .unwrap_or_else(|| "varies".to_string());
            let out_max = m["max_output"]
                .as_u64()
                .map(format_number)
                .unwrap_or_else(|| "varies".to_string());
            vec![
                format!("<kbd>{}</kbd>", esc(&s(&m["id"]))),
                esc(&s(&m["provider"])),
                ctx,
                out_max,
                if b(&m["free"]) {
                    "free".to_string()
                } else {
                    String::new()
                },
                if b(&m["recommended"]) {
                    "<span class='ok'>★</span>".to_string()
                } else {
                    String::new()
                },
                {
                    let mut tags = Vec::new();
                    if b(&m["rust"]) {
                        tags.push("rs");
                    }
                    if b(&m["web"]) {
                        tags.push("web");
                    }
                    tags.join(" ")
                },
            ]
        })
        .collect();
    out.push_str(&tab(&["id", "provider", "ctx", "out", "", "", "fit"], rows));
    out.push_str("</details>");
    out
}

fn format_number(n: u64) -> String {
    let mut s = n.to_string();
    let mut i = s.len();
    while i > 3 {
        i -= 3;
        s.insert(i, ',');
    }
    s
}

/// MCP `gsv_mcp_openbot` card (`GET /mcp`).
pub fn render_mcp(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let tools = arr(&d["tools"]);
    if tools.is_empty() && s(&d["name"]).is_empty() {
        return empty_html("mcp");
    }
    let count = u(&d["tool_count"]).max(tools.len() as u64);
    let resources = arr(&d["resources"]);
    let prompts = arr(&d["prompts"]);
    let resource_count = u(&d["resource_count"]).max(resources.len() as u64);
    let prompt_count = u(&d["prompt_count"]).max(prompts.len() as u64);
    let mut out = String::new();
    if d["catalog_stale"].as_bool().unwrap_or(false) {
        let hint = s(&d["catalog_hint"]);
        out.push_str(&format!(
            "<div class='set-banner' role='status'>{}</div>",
            esc(if hint.is_empty() {
                "restart Cursor — agent refresh does not re-list tools"
            } else {
                &hint
            })
        ));
    }
    out.push_str(&format!(
        "<div class='dim'>{} · {} · tools {} · resources {} · prompts {}",
        esc(&s(&d["name"])),
        esc(&s(&d["protocol"])),
        count,
        resource_count,
        prompt_count
    ));
    let log_level = s(&d["log_level"]);
    if d["logging"].as_bool().unwrap_or(false) || !log_level.is_empty() {
        out.push_str(&format!(
            " · logging <kbd>{}</kbd>",
            esc(if log_level.is_empty() {
                "on"
            } else {
                &log_level
            })
        ));
    }
    if d["completions"].as_bool().unwrap_or(false) {
        out.push_str(" · completions");
    }
    if d["subscribe"].as_bool().unwrap_or(false) {
        out.push_str(&format!(
            " · subscribe <kbd>{}</kbd>",
            u(&d["subscription_count"])
        ));
    }
    if d["sse"].as_bool().unwrap_or(false) || d["streamable"].as_bool().unwrap_or(false) {
        out.push_str(" · sse");
    }
    if d["tools_list_changed"].as_bool().unwrap_or(false) {
        out.push_str(" · listChanged");
    }
    if d["catalog_notify"].as_bool().unwrap_or(false) {
        out.push_str(&format!(
            " · catalogNotify · listed <kbd>{}</kbd>/<kbd>{}</kbd>",
            u(&d["listed_tool_count"]),
            count
        ));
    }
    if d["catalog_stale"].as_bool().unwrap_or(false) {
        out.push_str(" · <span class='warn'>restart Cursor</span>");
    }
    if d["sessions"].as_bool().unwrap_or(false) {
        out.push_str(&format!(
            " · sessions <kbd>{}</kbd>",
            u(&d["session_count"])
        ));
    }
    let keep = &d["keep_live_summary"];
    let keep_hint = s(&keep["hint"]);
    if !keep_hint.is_empty() {
        out.push_str(&format!(" · keep-live <kbd>{}</kbd>", esc(&keep_hint)));
    }
    out.push_str("</div>");
    let stdio = s(&d["stdio"]);
    let stdio_live = s(&d["stdio_live"]);
    let http = s(&d["http"]);
    let http_url = s(&d["http_url"]);
    let version = s(&d["version"]);
    if !stdio.is_empty() || !http.is_empty() || !stdio_live.is_empty() {
        out.push_str(&format!(
            "<div>stdio <kbd>{}</kbd> · live <kbd>{}</kbd> · http <kbd>{}</kbd></div>",
            esc(if stdio.is_empty() { "—" } else { &stdio }),
            esc(if stdio_live.is_empty() {
                "—"
            } else {
                &stdio_live
            }),
            esc(if http.is_empty() { "—" } else { &http })
        ));
    }
    if !version.is_empty() || !http_url.is_empty() {
        let crate_ver = s(&d["crate_version"]);
        let lag = b(&d["version_lag"]);
        let crate_bit = if crate_ver.is_empty() {
            String::new()
        } else if lag {
            format!(
                " · crate <kbd>{}</kbd> <span class='warn'>lag</span>",
                esc(&crate_ver)
            )
        } else {
            format!(" · crate <kbd>{}</kbd>", esc(&crate_ver))
        };
        out.push_str(&format!(
            "<div>ver <kbd>{}</kbd>{} · url <kbd>{}</kbd></div>",
            esc(if version.is_empty() { "—" } else { &version }),
            crate_bit,
            esc(if http_url.is_empty() {
                "—"
            } else {
                &http_url
            })
        ));
    }
    let sandbox = s(&d["sandbox"]);
    if !sandbox.is_empty() {
        out.push_str(&format!("<div>sandbox <kbd>{}</kbd></div>", esc(&sandbox)));
    }
    if tools.is_empty() {
        out.push_str(&empty_html("mcp tools"));
        return out;
    }
    let rows: Vec<Vec<String>> = tools
        .iter()
        .map(|t| {
            let name = t.as_str().map(str::to_string).unwrap_or_else(|| s(t));
            vec![format!("<kbd>{}</kbd>", esc(&name))]
        })
        .collect();
    out.push_str(&tab(&["tool"], rows));
    if !resources.is_empty() {
        let rrows: Vec<Vec<String>> = resources
            .iter()
            .map(|t| {
                let name = t.as_str().map(str::to_string).unwrap_or_else(|| s(t));
                vec![format!("<kbd>{}</kbd>", esc(&name))]
            })
            .collect();
        out.push_str(&tab(&["resource"], rrows));
    }
    if !prompts.is_empty() {
        let prows: Vec<Vec<String>> = prompts
            .iter()
            .map(|t| {
                let name = t.as_str().map(str::to_string).unwrap_or_else(|| s(t));
                vec![format!("<kbd>{}</kbd>", esc(&name))]
            })
            .collect();
        out.push_str(&tab(&["prompt"], prows));
    }
    out
}

/// Settings / Godfather card (`/api/settings`) — never echoes the bot token.
pub fn render_settings(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let token_set = b(&d["token_set"]);
    let source = s(&d["source"]);
    let channel = s(&d["godfather"]["channel_id"]);
    let poll = b(&d["godfather"]["poll"]);
    let users = arr(&d["godfather"]["allowed_user_ids"]);
    let enabled = arr(&d["workflows"]["enabled"]);
    let jail = s(&d["jail"]["id"]);
    let squad_cap = u(&d["tickets"]["squad_cap"]);
    let squad_override = u(&d["tickets"]["squad_cap_override"]);
    let member_count = u(&d["tickets"]["member_count"]);
    let chat_kind = s(&d["tickets"]["chat_kind"]);
    let bot_slot = u(&d["tickets"]["bot_slot_cap"]);
    let mode = s(&d["tickets"]["mode"]);
    let lease = u(&d["tickets"]["lease_secs"]);
    let empty = !token_set && channel.is_empty();
    let mut out = String::new();
    if empty {
        out.push_str(&empty_html("settings"));
    }
    let token_bit = if token_set {
        "token set"
    } else {
        "token unset"
    };
    let src_bit = if source.is_empty() { "none" } else { &source };
    let jail_bit = if jail.is_empty() {
        "local"
    } else {
        jail.as_str()
    };
    let kind_bit = if chat_kind.is_empty() {
        "channel"
    } else {
        chat_kind.as_str()
    };
    let mode_bit = if mode.is_empty() {
        "solo"
    } else {
        mode.as_str()
    };
    let role_pill = {
        let r = s(&d["tickets"]["chat_role"]);
        if r.is_empty() {
            "local".to_string()
        } else {
            r
        }
    };
    out.push_str("<div class='set-head'>");
    out.push_str(&pill(if token_set { "ok" } else { "warn" }, token_bit));
    out.push_str(&pill("", &format!("source {src_bit}")));
    out.push_str(&pill("", &format!("jail {jail_bit}")));
    out.push_str(&pill("", &format!("mode {mode_bit}")));
    out.push_str(&pill("", &format!("role {role_pill}")));
    out.push_str(&pill(
        "",
        &format!("cap {squad_cap} · n={member_count} · {kind_bit} · bots {bot_slot}"),
    ));
    out.push_str("</div>");
    let user_join = users
        .iter()
        .filter_map(|v| v.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let enabled_ids: Vec<String> = enabled
        .iter()
        .filter_map(|v| v.as_str())
        .map(str::to_string)
        .collect();
    let extra_wf: Vec<&str> = enabled_ids
        .iter()
        .map(String::as_str)
        .filter(|id| !crate::boxes::settings::WORKFLOW_IDS.contains(id))
        .collect();
    let tok_ph = if token_set {
        "token set — paste to replace"
    } else {
        "bot token"
    };
    out.push_str("<div class='set-form'>");
    out.push_str(&set_field(
        "Channel",
        &set_input(
            "setChannel",
            "text",
            &channel,
            "@channel or -100… chat id",
            "Godfather channel id",
        ),
    ));
    out.push_str(&set_field(
        "Allowed user ids",
        &set_input(
            "setUsers",
            "text",
            &user_join,
            "comma-separated Telegram user ids",
            "allowed Telegram user ids",
        ),
    ));
    out.push_str(&set_field(
        "Bot token",
        &set_input("setToken", "password", "", tok_ph, "Godfather bot token"),
    ));
    out.push_str("<div class='set-field'><span>Workflows</span><div class='set-wf'>");
    for id in crate::boxes::settings::WORKFLOW_IDS {
        let checked = if enabled_ids.iter().any(|e| e == id) {
            " checked"
        } else {
            ""
        };
        out.push_str(&format!(
            "<label class='chip'><input type='checkbox' name='setWf' value='{}'{checked}> {}</label>",
            esc(id),
            esc(id)
        ));
    }
    out.push_str("</div></div>");
    out.push_str(&set_field(
        "Extra workflow ids",
        &set_input(
            "setWorkflows",
            "text",
            &extra_wf.join(", "),
            "optional extra ids",
            "co-workflow ids",
        ),
    ));
    out.push_str("<div class='set-row'>");
    out.push_str(&set_field(
        "Jail",
        &set_input("setJail", "text", jail_bit, "jail id", "jail id"),
    ));
    out.push_str(&set_field(
        "Mode",
        &set_select(
            "setMode",
            "ticket mode",
            mode_bit,
            &[("solo", "solo"), ("squad", "squad")],
        ),
    ));
    let role_stored = s(&d["godfather"]["role"]);
    let role_bit = if role_stored.is_empty() {
        "auto"
    } else {
        role_stored.as_str()
    };
    out.push_str(&set_field(
        "Channel role",
        &set_select(
            "setRole",
            "Godfather channel role",
            role_bit,
            &[
                ("auto", "auto"),
                ("host", "host (admin)"),
                ("mate", "mate (member)"),
                ("guest", "guest"),
                ("local", "local (no channel)"),
            ],
        ),
    ));
    out.push_str(&set_field(
        "Chat kind",
        &set_select(
            "setChatKind",
            "Godfather chat kind",
            kind_bit,
            &[
                ("channel", "channel"),
                ("group", "group"),
                ("supergroup", "supergroup"),
            ],
        ),
    ));
    out.push_str("</div>");
    out.push_str("<div class='set-row'>");
    out.push_str(&set_field(
        "Members (0 = live)",
        &format!(
            "<input id='setMemberCount' type='number' min='0' value='{member_count}' placeholder='channel members' aria-label='Godfather member count' autocomplete='off'>"
        ),
    ));
    out.push_str(&set_field(
        "Squad override (0 = members)",
        &format!(
            "<input id='setSquadCap' type='number' min='0' value='{squad_override}' placeholder='0 = members' aria-label='squad cap override' autocomplete='off'>"
        ),
    ));
    out.push_str(&set_field(
        "Lease seconds",
        &format!(
            "<input id='setLease' type='number' min='0' value='{}' placeholder='300' aria-label='ticket lease seconds' autocomplete='off'>",
            if lease == 0 { 300 } else { lease }
        ),
    ));
    out.push_str("</div>");
    let poll_checked = if poll { " checked" } else { "" };
    out.push_str(&format!(
        "<label class='chip'><input id='setPoll' type='checkbox'{poll_checked}> poll Godfather</label>"
    ));
    out.push_str(&format!(
        "<div class='set-actions'><button type='button' data-action='settings-save'{}>Save</button></div>",
        crate::boxes::guide::tip_attrs("Write Godfather channel, workflows, jail, and squad cap. Token is never echoed back.")
    ));
    out.push_str("</div>");
    out.push_str("<div class='dim'>owner POST · token never shown again · file <kbd>data/gsv_settings.json</kbd></div>");
    out
}

/// Telegram Godfather bind card (`/api/telegram`) — never echoes the bot token.
pub fn render_telegram(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let channel = s(&d["channel_id"]);
    let token_set = b(&d["token_set"]);
    let empty = !token_set && channel.is_empty();
    let mut out = String::new();
    if empty {
        out.push_str(&empty_html("telegram"));
    }
    let dry = b(&d["dry_run"]);
    let polling = b(&d["polling"]);
    let bot = s(&d["bot_username"]);
    let title = s(&d["chat_title"]);
    let probe = s(&d["last_probe"]);
    let bus_ts = s(&d["last_bus_ts"]);
    let bus_err = s(&d["last_bus_error"]);
    out.push_str("<div class='tg-head'>");
    out.push_str(&pill(
        if token_set { "ok" } else { "warn" },
        if token_set {
            "token set"
        } else {
            "token unset"
        },
    ));
    out.push_str(&pill(
        if dry { "warn" } else { "ok" },
        if dry { "dry-run" } else { "live" },
    ));
    out.push_str(&pill(
        if polling {
            if s(&d["last_poll_ts"]).is_empty() {
                "warn"
            } else {
                "ok"
            }
        } else {
            ""
        },
        if polling { "polling on" } else { "polling off" },
    ));
    out.push_str(&pill(
        if b(&d["poll_alive"]) { "ok" } else { "" },
        if b(&d["poll_alive"]) {
            "poll loop alive"
        } else {
            "poll loop off"
        },
    ));
    out.push_str("</div>");
    out.push_str("<div class='kv'>");
    out.push_str(&tab(
        &["field", "value"],
        vec![
            vec![
                "channel".into(),
                if channel.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else {
                    format!("<kbd>{}</kbd>", esc(&channel))
                },
            ],
            vec![
                "bot".into(),
                if bot.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else {
                    format!("<kbd>{}</kbd>", esc(&bot))
                },
            ],
            vec![
                "chat".into(),
                if title.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else {
                    esc(&title)
                },
            ],
            vec!["members".into(), {
                let n = u(&d["member_count"]);
                if n == 0 {
                    "<span class='dim'>—</span>".into()
                } else {
                    format!("<kbd>{}</kbd>", n)
                }
            }],
            vec!["role".into(), {
                let r = s(&d["chat_role"]);
                if r.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else {
                    format!("<kbd>{}</kbd>", esc(&r))
                }
            }],
            vec![
                "last probe".into(),
                if probe.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else {
                    esc(&probe)
                },
            ],
            vec![
                "polling".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if polling { "ok" } else { "dim" },
                    if polling { "on" } else { "off" }
                ),
            ],
            vec![
                "last bus".into(),
                if bus_ts.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else {
                    esc(&bus_ts)
                },
            ],
            vec![
                "bus error".into(),
                if bus_err.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else {
                    format!("<span class='err'>{}</span>", esc(&bus_err))
                },
            ],
            vec!["last ticket".into(), {
                let id = s(&d["last_ticket_id"]);
                if id.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else {
                    format!("<kbd>{}</kbd>", esc(&id))
                }
            }],
            vec![
                "poll loop".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["poll_alive"]) { "ok" } else { "dim" },
                    if b(&d["poll_alive"]) { "alive" } else { "off" }
                ),
            ],
            vec!["last poll".into(), {
                let ts = s(&d["last_poll_ts"]);
                if ts.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else {
                    esc(&ts)
                }
            }],
            vec!["last ingest".into(), {
                let kind = s(&d["last_ingest_kind"]);
                let id = s(&d["last_ingest_id"]);
                if kind.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else if id.is_empty() {
                    format!("<kbd>{}</kbd>", esc(&kind))
                } else {
                    format!("<kbd>{}</kbd> {}", esc(&kind), esc(&id))
                }
            }],
            vec!["MCP signal".into(), {
                let hint = s(&d["last_hint"]);
                let next = s(&d["last_next"]);
                let body = s(&d["last_body"]);
                if hint.is_empty() && next.is_empty() && body.is_empty() {
                    "<span class='dim'>—</span>".into()
                } else {
                    let mut bits = Vec::new();
                    if !hint.is_empty() {
                        bits.push(format!("<kbd>{}</kbd>", esc(&hint)));
                    }
                    if !next.is_empty() {
                        bits.push(format!("<kbd>{}</kbd>", esc(&next)));
                    }
                    if !body.is_empty() {
                        bits.push(esc(&body));
                    }
                    bits.join(" · ")
                }
            }],
        ],
    ));
    out.push_str("</div>");
    out.push_str("<div class='dim'>inbound poll loop is the automation · MCP <kbd>gsv_telegram_decode</kbd></div>");
    out.push_str(&format!(
        "<div class='set-actions'><button type='button' data-action='telegram-poll'{}>poll now</button></div>",
        crate::boxes::guide::tip_attrs("Fetch new Godfather messages now (tickets, hook, bus).")
    ));
    out
}

/// Ticket board card (`/api/tickets`) — open tickets are the board.
pub fn render_tickets(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let tickets = arr(&d["tickets"]);
    let mode = s(&d["mode"]);
    let mode_bit = if mode.is_empty() { "solo" } else { &mode };
    let online = arr(&d["online"]);
    let scenarios = arr(&d["scenarios"]);
    let mut out = String::from("<div class='dim'>open tickets are the board</div>");
    out.push_str(
        "<div class='dim'>hook · <kbd>run mcp bot hook up scenario</kbd> · band / plan / github</div>",
    );
    let bench_line = s(&d["bench"]["line"]);
    if bench_line.is_empty() {
        out.push_str("<div class='dim'>scenario bench · <kbd>gsv_tickets_bench</kbd></div>");
    } else {
        out.push_str(&format!(
            "<div class='dim'>last bench <kbd>{}</kbd></div>",
            esc(&bench_line)
        ));
    }
    let next_hint = s(&d["next"]["hint"]);
    let next_tool = s(&d["next"]["tool"]);
    let next_title = s(&d["next"]["title"]);
    let next_id = s(&d["next"]["ticket_id"]);
    if next_hint.is_empty() && next_tool.is_empty() {
        out.push_str("<div class='dim'>next · <kbd>gsv_tickets_next</kbd></div>");
    } else {
        let title_bit = if next_title.is_empty() {
            String::new()
        } else {
            format!(" · {}", esc(&next_title))
        };
        out.push_str(&format!(
            "<div class='dim'>next <kbd>{}</kbd> · <kbd>{}</kbd>{}</div>",
            esc(&next_hint),
            esc(&next_tool),
            title_bit
        ));
    }
    out.push_str(&format!(
        "<button type='button' data-action='tickets-next'{}{}>next action</button>",
        if next_id.is_empty() {
            String::new()
        } else {
            format!(" data-ticket-id='{}'", esc(&next_id))
        },
        crate::boxes::guide::tip_attrs("Ask the board for the next MCP tool to run.")
    ));
    let jail_id = s(&d["jail_id"]);
    let jail_bit = if jail_id.is_empty() {
        "local"
    } else {
        jail_id.as_str()
    };
    let role_bit = {
        let r = s(&d["chat_role"]);
        if r.is_empty() {
            "local".to_string()
        } else {
            r
        }
    };
    out.push_str(&format!(
        "<div class='dim'>mode <kbd>{}</kbd> · role <kbd>{}</kbd> · online <kbd>{}</kbd>/<kbd>{}</kbd> · jail <kbd>{}</kbd> · bots <kbd>{}</kbd></div>",
        esc(mode_bit),
        esc(&role_bit),
        online.len(),
        u(&d["squad_cap"]),
        esc(jail_bit),
        u(&d["bot_slot_cap"])
    ));
    let federation = arr(&d["federation"]);
    if federation.is_empty() {
        out.push_str("<div class='dim'>federation · heartbeats <kbd>kind:presence</kbd> · claims <kbd>kind:claim</kbd> · closes <kbd>kind:done</kbd> · releases <kbd>kind:reclaim</kbd></div>");
    } else {
        let rows: Vec<Vec<String>> = federation
            .iter()
            .map(|p| {
                vec![
                    esc(&s(&p["jail_id"])),
                    esc(&s(&p["actor"])),
                    esc(&s(&p["ide"])),
                    esc(&s(&p["rank_title"])),
                ]
            })
            .collect();
        out.push_str("<div class='dim'>federation</div>");
        out.push_str(&tab(&["jail", "actor", "ide", "rank"], rows));
    }
    let env_hint = s(&d["env"]["hint"]);
    if !env_hint.is_empty() {
        out.push_str(&format!(
            "<div class='dim'>join <kbd>{}</kbd></div>",
            esc(&env_hint)
        ));
    }
    if tickets.is_empty() {
        out.push_str(&empty_html("tickets"));
    }
    for col in ["open", "in_progress", "done", "blocked"] {
        let rows: Vec<Vec<String>> = tickets
            .iter()
            .filter(|t| s(&t["status"]) == col)
            .map(|t| {
                let id = s(&t["id"]);
                let title = s(&t["title"]);
                let owner_gated = t["owner_gated"].as_bool() == Some(true);
                let title_bit = if owner_gated {
                    format!(
                        "<span class='badge off' title='Owner decision required; free-lane workers cannot claim this row.'>owner-gated</span> {} ",
                        esc(&title)
                    )
                } else {
                    esc(&title)
                };
                let action = if owner_gated && col == "open" {
                    "<kbd>owner-gated</kbd>".to_string()
                } else if col == "open" && !id.is_empty() {
                    format!(
                        "<button type='button' data-action='tickets-claim' data-ticket-id='{}'{}>claim</button>",
                        esc(&id),
                        crate::boxes::guide::tip_attrs("Take this open ticket. Solo auto-claims when one worker is online.")
                    )
                } else if col == "in_progress" && !id.is_empty() {
                    let until = u(&t["lease_until"]);
                    let lease_bit = if until == 0 {
                        "lease —".to_string()
                    } else {
                        format!("lease <kbd>{until}</kbd>")
                    };
                    let jail_bit = {
                        let j = s(&t["claimed_jail"]);
                        if j.is_empty() {
                            String::new()
                        } else {
                            format!(" · jail <kbd>{}</kbd>", esc(&j))
                        }
                    };
                    format!(
                        "<button type='button' data-action='tickets-done' data-ticket-id='{}'{}>done</button> \
<button type='button' data-action='tickets-error' data-ticket-id='{}'{}>error</button> \
<button type='button' data-action='tickets-reclaim' data-ticket-id='{}'{}>reclaim</button> \
<span class='dim'>{}{}</span>",
                        esc(&id),
                        crate::boxes::guide::tip_attrs("Mark this ticket done."),
                        esc(&id),
                        crate::boxes::guide::tip_attrs("Block this ticket with an error."),
                        esc(&id),
                        crate::boxes::guide::tip_attrs("Release a stale lease back to open."),
                        lease_bit,
                        jail_bit
                    )
                } else {
                    format!("<kbd>{}</kbd>", esc(&id))
                };
                vec![title_bit, action]
            })
            .collect();
        out.push_str(&format!("<div class='dim'>{col}</div>"));
        out.push_str(&tab(&["title", "id"], rows));
    }
    if !scenarios.is_empty() {
        out.push_str("<div class='dim'>scenarios</div>");
        let options: String = scenarios
            .iter()
            .map(|sc| {
                let sid = s(&sc["id"]);
                let title = s(&sc["title"]);
                format!(
                    "<option value='{}'>{}</option>",
                    esc(&sid),
                    esc(&if title.is_empty() { sid.clone() } else { title })
                )
            })
            .collect();
        out.push_str(&format!(
            "<select id='tixScenario' aria-label='scenario id'{}>{options}</select> \
             <button type='button' data-action='tickets-from-scenario' data-scenario-from='select'{}>add</button> \
             <button type='button' data-action='tickets-walk' data-scenario-from='select'{}>walk</button> \
             <button type='button' data-action='tickets-hook' data-scenario-from='select'{}>hook</button>",
            crate::boxes::guide::tip_attrs("Scenario from ticket_scenarios.json."),
            crate::boxes::guide::tip_attrs("Create the selected scenario's tickets on the board."),
            crate::boxes::guide::tip_attrs("Create missing rows, then claim and close them in order."),
            crate::boxes::guide::tip_attrs("Parse the selected scenario into tickets from the catalog."),
        ));
        let rows: Vec<Vec<String>> = scenarios
            .iter()
            .map(|sc| {
                vec![
                    esc(&s(&sc["id"])),
                    esc(&s(&sc["title"])),
                    esc(&s(&sc["workflow"])),
                ]
            })
            .collect();
        out.push_str(&tab(&["id", "title", "workflow"], rows));
    }
    out.push_str(&format!(
        "<div class='dim'>create</div>\
<input id='tixTitle' type='text' value='' placeholder='ticket title' aria-label='ticket title'{}>\
<input id='tixBody' type='text' value='' placeholder='body' aria-label='ticket body'{}>\
<input id='tixProduct' type='text' value='gsv' placeholder='product' aria-label='product'{}>\
<button type='button' data-action='tickets-create'{}>Create</button>\
<button type='button' data-action='tickets-presence'{}>I'm online</button>\
<button type='button' data-action='tickets-walk'{}>solo walk</button>\
<button type='button' data-action='tickets-bench'{}>record scenario bench</button>\
<input id='tixHook' type='text' value='run mcp bot hook up scenario band 177' placeholder='hook phrase' aria-label='hook phrase'{}>\
<button type='button' data-action='tickets-hook'{}>hook phrase</button>\
<button type='button' data-action='tickets-hook' data-hook-source='github'{}>hook GitHub</button>",
        crate::boxes::guide::tip_attrs("Short title for a new board ticket."),
        crate::boxes::guide::tip_attrs("Optional body / acceptance notes."),
        crate::boxes::guide::tip_attrs("Registered product id (gsv, poolai, …)."),
        crate::boxes::guide::tip_attrs("Add a ticket to the git JSONL board."),
        crate::boxes::guide::tip_attrs("Tell the board this MCP worker is online."),
        crate::boxes::guide::tip_attrs("Create missing scenario tickets and walk them in order."),
        crate::boxes::guide::tip_attrs("Time a create+walk of abrakadabra-session."),
        crate::boxes::guide::tip_attrs("Phrase like: run mcp bot hook up scenario band 177."),
        crate::boxes::guide::tip_attrs("Parse a roadmap or plan into tickets."),
        crate::boxes::guide::tip_attrs("Import open GitHub issues onto the board."),
    ));
    out
}

/// Health card (`/api/health`).
pub fn render_health(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let avail = b(&d["update_available"]);
    tab(
        &["field", "value"],
        vec![
            vec!["name".into(), esc(&s(&d["name"]))],
            vec!["product".into(), esc(&s(&d["product"]))],
            vec!["version".into(), esc(&s(&d["version"]))],
            vec!["crate_version".into(), {
                let v = s(&d["crate_version"]);
                if v.is_empty() {
                    "—".into()
                } else {
                    esc(&v)
                }
            }],
            vec![
                "version_lag".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["version_lag"]) { "warn" } else { "ok" },
                    b(&d["version_lag"])
                ),
            ],
            vec![
                "github_ahead".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["github_ahead"]) { "warn" } else { "ok" },
                    b(&d["github_ahead"])
                ),
            ],
            vec!["selected".into(), {
                let sel = s(&d["selected_product"]);
                if sel.is_empty() {
                    "—".into()
                } else {
                    format!(
                        "<kbd>{}</kbd> v{}",
                        esc(&sel),
                        esc(&s(&d["selected_version"]))
                    )
                }
            }],
            vec!["uptime_secs".into(), u(&d["uptime_secs"]).to_string()],
            vec![
                "ok".into(),
                format!("<span class='ok'>{}</span>", b(&d["ok"])),
            ],
            vec![
                "update_available".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if avail { "warn" } else { "ok" },
                    avail
                ),
            ],
            vec![
                "watchdog".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["watchdog_alive"]) { "ok" } else { "dim" },
                    b(&d["watchdog_alive"])
                ),
            ],
            vec!["client_errors".into(), {
                let n = d["client_errors"].as_u64().unwrap_or(0);
                format!(
                    "<span class='{}'>{}</span>",
                    if n > 0 { "warn" } else { "ok" },
                    n
                )
            }],
            vec![
                "keep_live.gsv".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["keep_live"]["gsv"]["alive"]) {
                        "ok"
                    } else {
                        "dim"
                    },
                    b(&d["keep_live"]["gsv"]["alive"])
                ),
            ],
            vec![
                "keep_live.telenetis".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["keep_live"]["telenetis"]["alive"]) {
                        "ok"
                    } else {
                        "dim"
                    },
                    b(&d["keep_live"]["telenetis"]["alive"])
                ),
            ],
            vec![
                "keep_live.llama_rs".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["keep_live"]["llama_rs"]["alive"]) {
                        "ok"
                    } else {
                        "dim"
                    },
                    b(&d["keep_live"]["llama_rs"]["alive"])
                ),
            ],
            vec![
                "keep_live.rusty".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["keep_live"]["rusty"]["alive"]) {
                        "ok"
                    } else {
                        "dim"
                    },
                    b(&d["keep_live"]["rusty"]["alive"])
                ),
            ],
            vec![
                "keep_live.omniroute".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["keep_live"]["omniroute"]["alive"]) {
                        "ok"
                    } else {
                        "dim"
                    },
                    b(&d["keep_live"]["omniroute"]["alive"])
                ),
            ],
            vec![
                "disk_ok".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["disk_ok"]) { "ok" } else { "warn" },
                    b(&d["disk_ok"])
                ),
            ],
            vec!["disk_free_gb".into(), {
                if d["disk_free_gb"].is_null() {
                    "—".into()
                } else {
                    u(&d["disk_free_gb"]).to_string()
                }
            }],
            vec!["disk_target_gb".into(), u(&d["disk_target_gb"]).to_string()],
        ],
    )
}

/// VDT products card (`/api/products`) — list / select / open.
pub fn render_products(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let products = arr(&d["products"]);
    if products.is_empty() {
        return empty_html("products");
    }
    let selected = s(&d["selected"]);
    let mut out = format!(
        "<div class='dim'>selected <kbd>{}</kbd> · {} products</div>",
        esc(if selected.is_empty() {
            "—"
        } else {
            &selected
        }),
        products.len()
    );
    let rows: Vec<Vec<String>> = products
        .iter()
        .map(|p| {
            let id = s(&p["id"]);
            let role = s(&p["role"]);
            let role_bit = if role.is_empty() {
                esc(&s(&p["kind"]))
            } else {
                format!("{} · {}", esc(&role), esc(&s(&p["kind"])))
            };
            vec![
                format!("<kbd>{}</kbd>", esc(&id)),
                esc(&s(&p["name"])),
                role_bit,
                esc(&s(&p["target_dir"])),
                if b(&p["registered"]) {
                    "<span class='ok'>yes</span>".into()
                } else {
                    "<span class='dim'>no</span>".into()
                },
                format!(
                    "<button type='button' data-action='product-select' data-product-id='{}'{}>select</button>",
                    esc(&id),
                    crate::boxes::guide::tip_attrs("Make this the active VDT product for this server.")
                ),
                format!(
                    "<button type='button' data-action='product-open' data-product-id='{}'{}>open</button>",
                    esc(&id),
                    crate::boxes::guide::tip_attrs("Open this product folder in Explorer or Cursor.")
                ),
            ]
        })
        .collect();
    out.push_str(&tab(&["id", "name", "role", "target", "reg", "", ""], rows));
    let scan = &d["scan"];
    if scan.is_object() {
        let live = s(&scan["live_dir"]);
        let live_bit = if live.is_empty() {
            String::new()
        } else {
            format!(" · live <kbd>{}</kbd>", esc(&live))
        };
        out.push_str(&format!(
            "<div class='dim'>scan <kbd>{}</kbd> · git <kbd>{}</kbd> · cargo <kbd>{}</kbd> · target <kbd>{}</kbd>{} · handoff {}</div>",
            esc(&s(&scan["role"])),
            esc(&s(&scan["git_head"])),
            esc(&s(&scan["cargo_name"])),
            esc(&s(&scan["target_dir"])),
            live_bit,
            if b(&scan["handoff_exists"]) {
                "yes"
            } else {
                "no"
            }
        ));
    }
    out
}

/// Drain fingerprints card (`/api/fingerprints`).
pub fn render_fingerprints(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let fps = arr(&d["fingerprints"]);
    if fps.is_empty() {
        return empty_html("fingerprints");
    }
    let mut out = format!(
        "<div class='dim'>{} fingerprints · <kbd>docs/gsv/fingerprints.jsonl</kbd></div>",
        fps.len()
    );
    let server = s(&d["server_product"]);
    let server_ver = s(&d["server_version"]);
    if !server.is_empty() {
        out.push_str(&format!(
            "<div class='dim'>server <kbd>{}</kbd> v{}</div>",
            esc(&server),
            esc(&server_ver)
        ));
    }
    let selected = s(&d["selected"]);
    if !selected.is_empty() {
        let sel_ver = s(&d["selected_version"]);
        let warn = b(&d["cross_product"]);
        out.push_str(&format!(
            "<div class='{}'>selected <kbd>{}</kbd> v{}{}</div>",
            if warn { "err" } else { "dim" },
            esc(&selected),
            esc(if sel_ver.is_empty() { "—" } else { &sel_ver }),
            if warn {
                " · not GSV crate version"
            } else {
                ""
            }
        ));
    }
    let rows: Vec<Vec<String>> = fps
        .iter()
        .map(|f| {
            let product = s(&f["product"]);
            vec![
                esc(if product.is_empty() { "gsv" } else { &product }),
                esc(&s(&f["ts"])),
                esc(&s(&f["ide"])),
                esc(&s(&f["model"])),
                esc(&s(&f["agent"])),
                esc(&s(&f["version"])),
                esc(&s(&f["summary"])),
            ]
        })
        .collect();
    out.push_str(&tab(
        &["product", "ts", "ide", "model", "agent", "ver", "summary"],
        rows,
    ));
    out
}

/// Merit ranks card (`/api/ranks`) — IT + army ladder, floor 0.
pub fn render_ranks(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let role = s(&d["chat_role"]);
    let host_title = s(&d["host_title"]);
    let mut out = String::from(
        "<div class='dim'>Jun-nub is L0. Channel bot admin displays marshal-orchestrator.</div>",
    );
    if !host_title.is_empty() {
        out.push_str(&format!(
            "<div>channel host <kbd>{}</kbd> · role <kbd>{}</kbd></div>",
            esc(&host_title),
            esc(&role)
        ));
    } else if !role.is_empty() {
        out.push_str(&format!(
            "<div class='dim'>role <kbd>{}</kbd></div>",
            esc(&role)
        ));
    }
    out.push_str(
        "<div class='set-actions'><button type='button' data-action='ranks-review'>review failed tests</button></div>",
    );
    let roster = arr(&d["roster"]);
    if roster.is_empty() {
        out.push_str(&empty_html("roster"));
    } else {
        let rows: Vec<Vec<String>> = roster
            .iter()
            .map(|r| {
                vec![
                    esc(&s(&r["display_title"])),
                    format!("L{}", u(&r["level"])),
                    esc(&s(&r["actor"])),
                    esc(&s(&r["ide"])),
                    if b(&r["telegram_set"]) {
                        format!("…{}", esc(&s(&r["telegram_tail"])))
                    } else {
                        "—".into()
                    },
                    format!("{}/{}", u(&r["done_ok"]), u(&r["done_bad"])),
                ]
            })
            .collect();
        out.push_str(&tab(&["title", "lv", "actor", "ide", "tg", "ok/bad"], rows));
    }
    let ladder = arr(&d["ladder"]);
    if !ladder.is_empty() {
        let rows: Vec<Vec<String>> = ladder
            .iter()
            .map(|r| {
                vec![
                    format!("{}", u(&r["level"])),
                    esc(&s(&r["title"])),
                    esc(&s(&r["it"])),
                    esc(&s(&r["army"])),
                ]
            })
            .collect();
        out.push_str(&tab(&["L", "mix", "IT", "army"], rows));
    }
    out
}

/// Session token usage (`/api/usage`) — OmniRouter + MCP + OmniRoute.
pub fn render_usage(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let sessions = arr(&d["sessions"]);
    let prompt = u(&d["process"]["prompt_tokens"]);
    let completion = u(&d["process"]["completion_tokens"]);
    let total = u(&d["process"]["total_tokens"]);
    let requests = u(&d["process"]["requests"]);
    let or_ok = b(&d["omniroute"]["ok"]);
    if sessions.is_empty() && total == 0 && !or_ok {
        return empty_html("usage");
    }
    let mut out = format!(
        "<div class='dim'>session tokens · requests <kbd>{}</kbd> · prompt <kbd>{}</kbd> · completion <kbd>{}</kbd> · total <kbd>{}</kbd></div>",
        format_number(requests),
        format_number(prompt),
        format_number(completion),
        format_number(total)
    );
    if !sessions.is_empty() {
        let rows: Vec<Vec<String>> = sessions
            .iter()
            .map(|row| {
                vec![
                    esc(&s(&row["session"])),
                    esc(&s(&row["source"])),
                    format_number(u(&row["requests"])),
                    format_number(u(&row["prompt_tokens"])),
                    format_number(u(&row["completion_tokens"])),
                    format_number(u(&row["total_tokens"])),
                ]
            })
            .collect();
        out.push_str(&tab(
            &["session", "source", "req", "prompt", "completion", "total"],
            rows,
        ));
    }
    let or = &d["omniroute"];
    if or_ok || !s(&or["error"]).is_empty() || u(&or["total_tokens"]) > 0 {
        out.push_str(&format!(
            "<div class='dim'>omniroute <kbd>{}</kbd> · req <kbd>{}</kbd> · tokens <kbd>{}</kbd></div>",
            esc(&s(&or["base_url"])),
            format_number(u(&or["requests"])),
            format_number(u(&or["total_tokens"]))
        ));
    }
    out
}

/// Live watchdog ops card (`/api/watchdog`).
pub fn render_watchdog(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let path = s(&d["path"]);
    if path.is_empty() && d.get("pid").is_none() && d.get("last_action").is_none() {
        return empty_html("watchdog");
    }
    let alive = b(&d["alive"]);
    let mut out = format!(
        "<div class='dim'>heartbeat <kbd>{}</kbd></div>",
        esc(if path.is_empty() { "—" } else { &path })
    );
    let age = if d["age_secs"].is_null() {
        "—".into()
    } else {
        u(&d["age_secs"]).to_string()
    };
    let pid = if d.get("pid").and_then(Value::as_u64).is_some() {
        u(&d["pid"]).to_string()
    } else {
        "—".into()
    };
    let action = s(&d["last_action"]);
    let action_cls =
        if action == "lockstep-fail" || action == "lockstep-err" || action == "lockstep-wait" {
            "warn"
        } else if action == "lockstep-apply" {
            "ok"
        } else {
            ""
        };
    let action_html = if action.is_empty() {
        "—".into()
    } else if action_cls.is_empty() {
        esc(&action)
    } else {
        format!("<span class='{action_cls}'>{}</span>", esc(&action))
    };
    out.push_str(&tab(
        &["field", "value"],
        vec![
            vec![
                "alive".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if alive { "ok" } else { "dim" },
                    alive
                ),
            ],
            vec!["pid".into(), pid],
            vec!["bin_version".into(), {
                let v = s(&d["bin_version"]);
                if v.is_empty() {
                    "—".into()
                } else {
                    esc(&v)
                }
            }],
            vec!["crate_version".into(), {
                let v = s(&d["crate_version"]);
                if v.is_empty() {
                    "—".into()
                } else {
                    esc(&v)
                }
            }],
            vec![
                "version_lag".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["version_lag"]) { "warn" } else { "ok" },
                    b(&d["version_lag"])
                ),
            ],
            vec!["age_secs".into(), age],
            vec!["last_action".into(), action_html],
            vec![
                "consecutive_failures".into(),
                u(&d["consecutive_failures"]).to_string(),
            ],
            vec![
                "debug_newer".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["debug_newer"]) { "warn" } else { "ok" },
                    b(&d["debug_newer"])
                ),
            ],
            vec![
                "server_debug_newer".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["server_debug_newer"]) {
                        "warn"
                    } else {
                        "ok"
                    },
                    b(&d["server_debug_newer"])
                ),
            ],
            vec![
                "watchdog_debug_newer".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["watchdog_debug_newer"]) {
                        "warn"
                    } else {
                        "ok"
                    },
                    b(&d["watchdog_debug_newer"])
                ),
            ],
            vec![
                "telenetis_alive".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["telenetis_alive"]) {
                        "ok"
                    } else {
                        "dim"
                    },
                    b(&d["telenetis_alive"])
                ),
            ],
            vec![
                "telenetis_debug_newer".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["telenetis_debug_newer"]) {
                        "warn"
                    } else {
                        "ok"
                    },
                    b(&d["telenetis_debug_newer"])
                ),
            ],
            vec!["last_apply_status".into(), {
                let st = u(&d["last_apply_status"]);
                if st == 0 {
                    "—".into()
                } else {
                    st.to_string()
                }
            }],
            vec!["lockstep_note".into(), {
                let note = s(&d["lockstep_note"]);
                esc(if note.is_empty() { "—" } else { &note })
            }],
        ],
    ));
    out
}

pub fn render_keep_live(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    if d.get("gsv").is_none() && d.get("telenetis").is_none() {
        return empty_html("keep-live");
    }
    let mut rows = Vec::new();
    for key in ["gsv", "telenetis", "llama_rs", "rusty", "omniroute"] {
        let e = &d[key];
        if e.is_null() {
            continue;
        }
        let alive = b(&e["alive"]);
        let url = s(&e["url"]);
        let ver = s(&e["version"]);
        let latency = e["latency_ms"].as_u64().map(|ms| format!("{ms} ms"));
        let uptime = e["uptime_secs"].as_u64().map(|s| format!("{s} s"));
        rows.push(vec![
            key.to_string(),
            format!(
                "<span class='{}'>{}</span>",
                if alive { "ok" } else { "dim" },
                alive
            ),
            esc(if url.is_empty() { "—" } else { &url }),
            esc(if ver.is_empty() { "—" } else { &ver }),
            esc(latency.as_deref().unwrap_or("—")),
            esc(uptime.as_deref().unwrap_or("—")),
        ]);
    }
    if rows.is_empty() {
        return empty_html("keep-live");
    }
    let hint = s(&d["hint"]);
    let mut out =
        String::from("<div class='dim'>keep-live 5 peers · fail-open (ok stays true)</div>");
    if s(&d["omniroute_policy"]) == "down" {
        out.push_str("<div class='dim'>OmniRoute <kbd>policy-down</kbd> · do not start</div>");
    }
    if !hint.is_empty() {
        out.push_str(&format!("<div class='dim'>hint: {}</div>", esc(&hint)));
    }
    out.push_str(&tab(
        &["peer", "alive", "url", "version", "latency", "uptime"],
        rows,
    ));
    out
}

/// Virtual-DC card: poolAI fleet topology + layer tiers + seats + health
/// history from the grid mirror wire (`GET /api/grid` shape). Text tables,
/// no SVG graph — the Galaxy canvas stays light; placement truth lives
/// in the plan rows.
pub fn render_vdc(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let counts = &d["counts"];
    let cap_rows = arr(&d["capacity"]["rows"]);
    let plan = &d["plan"];
    let plan_rows = arr(&plan["rows"]);
    let browser = arr(&plan["browser_peers"]);
    let history = arr(&d["history"]);
    if cap_rows.is_empty()
        && plan_rows.is_empty()
        && browser.is_empty()
        && history.is_empty()
        && d.get("edge_proxy")
            .and_then(|e| e.get("ok"))
            .and_then(Value::as_bool)
            != Some(true)
        && d.get("apk")
            .and_then(|e| e.get("wifi_debug"))
            .and_then(Value::as_bool)
            != Some(true)
    {
        return empty_html("vdc");
    }
    let mut out = String::new();
    let alive = b(&d["poolai_alive"]);
    out.push_str(&format!(
        "<div class='dim'>VDC {} nodes · {} workers · {} virtual · seats {}/{} {}</div>",
        u(&counts["nodes"]),
        u(&counts["workers"]),
        u(&counts["virtual_nodes"]),
        u(&counts["seats_used"]),
        u(&counts["seat_limit"]),
        pill(
            if alive { "ok" } else { "warn" },
            if alive { "poolai up" } else { "poolai down" }
        ),
    ));
    let edge = &d["edge_proxy"];
    if edge.get("ok").and_then(Value::as_bool) == Some(true) {
        let set = b(&edge["token_set"]);
        let n = arr(&edge["allowlist"]).len();
        out.push_str(&format!(
            "<div class='dim'>edge proxy {} · {} paths · {}</div>",
            pill(
                if set { "ok" } else { "warn" },
                if set { "token set" } else { "token unset" }
            ),
            n,
            esc(s(&edge["poolai_base"]).as_str()),
        ));
    }
    let apk = &d["apk"];
    if apk.get("wifi_debug").and_then(Value::as_bool) == Some(true) {
        let disk_ok = b(&apk["disk_ok"]);
        out.push_str(&format!(
            "<div class='dim'>apk wifi-debug {} · no screenshot · disk {}</div>",
            pill("ok", "wifi-debug"),
            pill(
                if disk_ok { "ok" } else { "warn" },
                if disk_ok { "disk ok" } else { "disk" }
            ),
        ));
    }
    if b(&d["stale"]) {
        out.push_str(&format!(
            "<div class='dim'>stale mirror — {}</div>",
            esc(s(&d["last_error"]).as_str())
        ));
    }
    if !cap_rows.is_empty() {
        let rows: Vec<Vec<String>> = cap_rows
            .iter()
            .map(|r| {
                let eff = &r["effective"];
                let hub = &r["hub"];
                vec![
                    s(&r["id"]),
                    s(&eff["class"]),
                    format!("{} MB", u(&eff["ram_mb"])),
                    format!("{} MB", u(&eff["gpu_mb"])),
                    esc(s(&hub["rpc_endpoint"]).as_str()),
                    s(&r["source"]),
                ]
            })
            .collect();
        out.push_str("<div class='dim'>topology</div>");
        out.push_str(&tab(&["node", "class", "ram", "vram", "rpc", "via"], rows));
    }
    if !plan_rows.is_empty() || !browser.is_empty() {
        out.push_str(&format!(
            "<div class='dim'>tiers {} layers · uncovered {} {}</div>",
            u(&plan["model_layers"]),
            u(&plan["uncovered_layers"]),
            pill(
                if b(&plan["feasible"]) { "ok" } else { "warn" },
                if b(&plan["feasible"]) {
                    "fits"
                } else {
                    "short"
                }
            ),
        ));
    }
    if !plan_rows.is_empty() {
        let rows: Vec<Vec<String>> = plan_rows
            .iter()
            .map(|r| {
                vec![
                    s(&r["id"]),
                    s(&r["layers"]),
                    format!("{}", u(&r["take"])),
                    format!("{} MB", u(&r["share_mb"])),
                ]
            })
            .collect();
        out.push_str(&tab(&["device", "layers", "take", "share"], rows));
    }
    if !browser.is_empty() {
        let rows: Vec<Vec<String>> = browser
            .iter()
            .map(|r| {
                vec![
                    s(&r["id"]),
                    s(&r["layers"]),
                    esc(s(&r["note"]).as_str()),
                    esc(s(&r["endpoint"]).as_str()),
                ]
            })
            .collect();
        out.push_str("<div class='dim'>browser peers (path b)</div>");
        out.push_str(&tab(&["peer", "layers", "adapter", "task"], rows));
    }
    let advice = s(&plan["advice"]);
    if !advice.is_empty() {
        out.push_str(&format!("<div class='dim'>advice: {}</div>", esc(&advice)));
    }
    let waitlist = arr(&d["waitlist"]);
    if !waitlist.is_empty() {
        let ids: Vec<String> = waitlist
            .iter()
            .map(|w| s(&w["peer_id"]))
            .filter(|id| !id.is_empty())
            .collect();
        out.push_str(&format!(
            "<div class='dim'>seat waitlist {}: {}</div>",
            waitlist.len(),
            esc(&ids.join(", "))
        ));
    }
    if !history.is_empty() {
        let dots: String = history
            .iter()
            .rev()
            .take(12)
            .rev()
            .map(|h| {
                let up = b(&h["alive"]);
                format!(
                    "<span class='{}' title='{}'>●</span>",
                    if up { "ok" } else { "dim" },
                    esc(s(&h["ts"]).as_str()),
                )
            })
            .collect::<Vec<_>>()
            .join("");
        out.push_str(&format!(
            "<div class='dim'>health history (last 12): {dots}</div>"
        ));
    }
    out
}

/// WebGPU mesh cluster card (`wgpu::mesh_wire`): peers alive/ready, task
/// queue with backpressure headroom, and the dead-letter (`failed`) count.
/// The worker page itself stays at `/wgpu`; this is the dashboard summary.
pub fn render_wgpu_cluster(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    if d.get("peers").is_none() {
        return empty_html("wgpu cluster");
    }
    let peers = arr(&d["peers"]);
    let alive = peers.iter().filter(|p| b(&p["alive"])).count();
    let ready = peers.iter().filter(|p| b(&p["ready"])).count();
    let failed = u(&d["failed"]);
    let queue = &d["queue"];
    let mut out = format!(
        "<div class='dim'>wgpu cluster · peers {} (alive {alive} · ready {ready}) · tasks queued {} · claimed {} · done {} · dead-letter {}</div>",
        peers.len(),
        u(&d["queued"]),
        u(&d["claimed"]),
        u(&d["done"]),
        pill(
            if failed > 0 { "warn" } else { "ok" },
            &format!("failed {failed}")
        ),
    );
    out.push_str(&format!(
        "<div class='dim'>queue {}/{} live · headroom {} · max requeue {} · lease {}s · poll {}s · <a href='/wgpu'>open worker page /wgpu</a></div>",
        u(&queue["live"]),
        u(&queue["cap"]),
        u(&queue["headroom"]),
        u(&queue["max_requeue_attempts"]),
        u(&d["lease_secs"]),
        u(&d["poll_secs"]),
    ));
    let best = &d["best_peer"];
    if !best.is_null() {
        let adapter = s(&best["adapter"]);
        out.push_str(&format!(
            "<div class='dim'>best peer {} · {} · {:.1} MFLOPS</div>",
            best["peer_id"]
                .as_u64()
                .map(|id| id.to_string())
                .unwrap_or_else(|| "—".into()),
            esc(if adapter.is_empty() { "—" } else { &adapter }),
            f(&best["mflops_max"]),
        ));
    }
    if peers.is_empty() {
        out.push_str(
            "<div class='dim'>no peers yet — open <a href='/wgpu'>/wgpu</a> on a phone or PC browser to join the mesh</div>",
        );
        return out;
    }
    let rows: Vec<Vec<String>> = peers
        .iter()
        .take(12)
        .map(|p| {
            let adapter = s(&p["adapter"]);
            let class = s(&p["device_class"]);
            vec![
                p["peer_id"]
                    .as_u64()
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "—".into()),
                esc(if adapter.is_empty() { "—" } else { &adapter }),
                esc(if class.is_empty() { "unknown" } else { &class }),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&p["alive"]) { "ok" } else { "dim" },
                    b(&p["alive"])
                ),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&p["ready"]) { "ok" } else { "dim" },
                    b(&p["ready"])
                ),
                format!("{}/{}", u(&p["proofs_fresh"]), u(&p["proofs_total"])),
                p["latency_ms"]
                    .as_f64()
                    .map(|ms| format!("{ms:.1} ms"))
                    .unwrap_or_else(|| "—".into()),
                format!("{} s", u(&p["age_secs"])),
            ]
        })
        .collect();
    out.push_str(&tab(
        &[
            "peer",
            "adapter",
            "class",
            "alive",
            "ready",
            "proofs fresh/total",
            "latency",
            "age",
        ],
        rows,
    ));
    if peers.len() > 12 {
        out.push_str(&format!(
            "<div class='dim'>+{} more peers on /wgpu</div>",
            peers.len() - 12
        ));
    }
    out
}

/// Host monitor card (`sysmon::wire`, same payload as `/api/sys/metrics`):
/// hub cpu/ram/disk plus the top-RSS processes the wire really reports.
pub fn render_sysmon(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let hub = &d["hub"];
    if hub.is_null() {
        return empty_html("sysmon");
    }
    let version = s(&hub["version"]);
    let mut out = format!(
        "<div class='dim'>sysmon · cpu {:.1}% ({} cpus · {} physical) · ram {}/{} MB (load {}%) · uptime {} s · version {}</div>",
        f(&hub["cpu_pct"]),
        u(&hub["ncpus"]),
        u(&hub["physical_cores"]),
        u(&hub["ram_used_mb"]),
        u(&hub["ram_total_mb"]),
        u(&hub["ram_load_pct"]),
        u(&hub["uptime_secs"]),
        esc(if version.is_empty() {
            "unknown"
        } else {
            &version
        }),
    );
    if let (Some(free), Some(total)) = (hub["disk_free_gb"].as_f64(), hub["disk_total_gb"].as_f64())
    {
        let used = hub["disk_used_pct"]
            .as_f64()
            .map(|v| format!("{v:.1}% used"))
            .unwrap_or_else(|| "used —".into());
        let read = hub["disk_read_mbps"]
            .as_f64()
            .map(|v| format!("read {v:.1} MB/s"))
            .unwrap_or_else(|| "read —".into());
        out.push_str(&format!(
            "<div class='dim'>disk {free:.1}/{total:.1} GB free · {used} · {read} · full panel <a href='/sys'>/sys</a></div>"
        ));
    }
    let mesh = &d["mesh"];
    if !mesh.is_null() {
        out.push_str(&format!(
            "<div class='dim'>mesh peers alive {}/{} · ready {} · tasks done {} · failed {}</div>",
            u(&mesh["alive"]),
            u(&mesh["total"]),
            u(&mesh["ready_alive"]),
            u(&mesh["tasks_done"]),
            u(&mesh["tasks_failed"]),
        ));
    }
    let top = arr(&hub["top_rss"]);
    if top.is_empty() {
        out.push_str("<div class='dim'>top processes — none reported</div>");
        return out;
    }
    let rows: Vec<Vec<String>> = top
        .iter()
        .map(|p| {
            vec![
                u(&p["pid"]).to_string(),
                esc(&s(&p["name"])),
                format!("{} MB", u(&p["rss_mb"])),
            ]
        })
        .collect();
    out.push_str("<div class='dim'>top processes by RSS</div>");
    out.push_str(&tab(&["pid", "name", "rss"], rows));
    out
}

/// MDS probe card (`mds::wire`, same payload as `/api/mds`): memory sample,
/// repo disk report, and the xor-fold speed probe.
pub fn render_mds(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    if d.get("memory").is_none() && d.get("disk").is_none() && d.get("speed").is_none() {
        return empty_html("mds");
    }
    let mem = &d["memory"];
    let disk = &d["disk"];
    let speed = &d["speed"];
    let name = s(&d["name"]);
    let mut out = format!(
        "<div class='dim'>{} · memory sample {} B in {} ns · speed {} {} iters · {} ns/iter</div>",
        esc(if name.is_empty() { "gsv-mds" } else { &name }),
        u(&mem["sample_bytes"]),
        u(&mem["alloc_ns"]),
        esc(&s(&speed["label"])),
        u(&speed["iters"]),
        u(&speed["ns_per_iter"]),
    );
    let os_ram = match (
        mem["total_bytes"].as_u64(),
        mem["avail_bytes"].as_u64(),
        mem["load_pct"].as_u64(),
    ) {
        (Some(total), Some(avail), Some(load)) => format!(
            "{} MB avail / {} MB total · load {load}%",
            avail / (1024 * 1024),
            total / (1024 * 1024)
        ),
        _ => "—".into(),
    };
    let free = disk["free_gb"]
        .as_u64()
        .map(|v| format!("{v} GB"))
        .unwrap_or_else(|| "—".into());
    let repo = s(&disk["repo"]);
    let notes = arr(&disk["notes"]);
    out.push_str(&tab(
        &["field", "value"],
        vec![
            vec!["os ram".into(), os_ram],
            vec![
                "repo".into(),
                esc(if repo.is_empty() { "—" } else { &repo }),
            ],
            vec!["disk free".into(), free],
            vec![
                "target".into(),
                format!(
                    "{} MB (max {} GB)",
                    u(&disk["target_mb"]),
                    u(&disk["max_target_gb"])
                ),
            ],
            vec![
                "disk ok".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&disk["ok"]) && !b(&disk["violation"]) {
                        "ok"
                    } else {
                        "warn"
                    },
                    b(&disk["ok"]) && !b(&disk["violation"])
                ),
            ],
        ],
    ));
    if !notes.is_empty() {
        let joined: Vec<String> = notes.iter().map(s).collect();
        out.push_str(&format!(
            "<div class='dim'>notes: {}</div>",
            esc(&joined.join("; "))
        ));
    }
    out
}

/// Service Worker shell-cache card (`/api/sw`).
pub fn render_sw(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let urls = arr(&d["urls"]);
    if urls.is_empty() {
        return empty_html("sw precache");
    }
    let mut out = format!(
        "<div class='dim'>cache <kbd>{}</kbd> · script <kbd>{}</kbd> · {} urls</div>",
        esc(&s(&d["cache"])),
        esc(&s(&d["script"])),
        urls.len()
    );
    let rows: Vec<Vec<String>> = urls.iter().map(|u| vec![esc(&s(u))]).collect();
    out.push_str(&tab(&["url"], rows));
    out
}

/// Update card (`/api/update`).
pub fn render_update(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let avail = b(&d["update_available"]);
    let head = s(&d["git_head"]);
    tab(
        &["field", "value"],
        vec![
            vec!["version".into(), esc(&s(&d["version"]))],
            vec!["crate_version".into(), {
                let v = s(&d["crate_version"]);
                if v.is_empty() {
                    "—".into()
                } else {
                    esc(&v)
                }
            }],
            vec![
                "version_lag".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["version_lag"]) { "warn" } else { "ok" },
                    b(&d["version_lag"])
                ),
            ],
            vec![
                "git_head".into(),
                esc(if head.is_empty() { "—" } else { &head }),
            ],
            vec!["github".into(), {
                let repo = s(&d["github_repo"]);
                let latest = s(&d["github_latest"]);
                if repo.is_empty() {
                    "—".into()
                } else {
                    format!(
                        "<kbd>{}</kbd> {}",
                        esc(&repo),
                        if latest.is_empty() {
                            String::new()
                        } else {
                            format!("v{}", esc(&latest))
                        }
                    )
                }
            }],
            vec![
                "github_ahead".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["github_ahead"]) { "warn" } else { "ok" },
                    b(&d["github_ahead"])
                ),
            ],
            vec!["hint".into(), {
                let h = s(&d["update_hint"]);
                if h.is_empty() {
                    "—".into()
                } else {
                    esc(&h)
                }
            }],
            vec![
                "can_apply".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["can_apply"]) { "ok" } else { "dim" },
                    b(&d["can_apply"])
                ),
            ],
            vec![
                "update_available".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if avail { "warn" } else { "ok" },
                    avail
                ),
            ],
            vec!["binary_mtime".into(), u(&d["binary_mtime"]).to_string()],
            vec![
                "newest_src_mtime".into(),
                u(&d["newest_src_mtime"]).to_string(),
            ],
            vec![
                "live_copy".into(),
                format!(
                    "<span class='{}'>{}</span>",
                    if b(&d["live_copy"]) { "ok" } else { "dim" },
                    b(&d["live_copy"])
                ),
            ],
        ],
    )
}

/// IDE card (`/api/ide/sessions`) — sessions + last messages of the selection.
pub fn render_ide(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let sel = &d["selection"];
    let mut out = String::new();
    if sel.is_object() {
        out.push_str(&format!(
            "<div class='dim'>selected: <kbd>{}</kbd> / <kbd>{}</kbd></div>",
            esc(&s(&sel["tool"])),
            esc(&s(&sel["session"]))
        ));
    }
    let preview = arr(&d["preview"]);
    if preview.is_empty() {
        out.push_str(&empty_html("ide preview"));
    } else {
        out.push_str("<div class='dim' style='margin-top:6px'>last messages</div>");
        let rows: Vec<Vec<String>> = preview
            .iter()
            .map(|m| {
                vec![
                    format!("<kbd>{}</kbd>", esc(&s(&m["role"]))),
                    esc(&s(&m["text"])),
                ]
            })
            .collect();
        out.push_str(&tab(&["role", "text"], rows));
    }
    let sessions = arr(&d["sessions"]);
    if sessions.is_empty() {
        out.push_str(&empty_html("ide sessions"));
        return out;
    }
    let rows: Vec<Vec<String>> = sessions
        .iter()
        .take(40)
        .map(|srow| {
            let tool = s(&srow["tool"]);
            let id = s(&srow["id"]);
            vec![
                esc(&tool),
                esc(&s(&srow["label"])),
                format!("<span class='dim'>{}</span>", esc(&s(&srow["modified"]))),
                format!(
                    "<button type='button' data-ide-tool='{}' data-ide-session='{}'{}>select</button>",
                    esc(&tool),
                    esc(&id),
                    crate::boxes::guide::tip_attrs("Preview the last messages from this Cursor or OpenCode session.")
                ),
            ]
        })
        .collect();
    out.push_str(&tab(&["tool", "session", "modified", ""], rows));
    out
}

/// Vision summary card (`/api/vision`).
pub fn render_vision(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let degraded = if b(&d["degraded"]) {
        "<span class='err'>degraded — snapshot fallback</span> "
    } else {
        ""
    };
    let feed = arr(&d["feed_items"]);
    let mut out = format!(
        "{degraded}<div>Vision rev <kbd>{}</kbd> · git <span class='dim'>{}</span> · updated <span class='dim'>{}</span></div><div class='dim'>nodes {} · edges {} · next <kbd>{}</kbd> · last closed <kbd>{}</kbd></div>",
        u(&d["revision"]),
        esc(&s(&d["git_head"])),
        esc(&s(&d["updated_at"])),
        u(&d["nodes_count"]),
        u(&d["edges_count"]),
        esc(&s(&d["next_sprint"])),
        esc(&s(&d["last_sprint_closed"])),
    );
    if feed.is_empty() {
        out.push_str(&empty_html("vision feed"));
        return out;
    }
    let rows: Vec<Vec<String>> = feed
        .iter()
        .map(|i| {
            let st = s(&i["status"]);
            vec![
                format!("<kbd>{}</kbd>", esc(&s(&i["id"]))),
                format!(
                    "<span class='{}'>{}</span>",
                    if st == "closed" { "ok" } else { "warn" },
                    esc(&st)
                ),
                esc(&s(&i["title"])),
            ]
        })
        .collect();
    out.push_str(&tab(&["id", "status", "title"], rows));
    out
}

/// Vision map card (`/api/vision/map`).
pub fn render_vision_map(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let layers = arr(&d["layers"]);
    let kinds = arr(&d["edge_kinds"]);
    let mut cols = String::new();
    for l in &layers {
        let id = s(&l["id"]);
        cols.push_str(&format!(
            "<div class='vmap-col' data-map-layer='{id}' style='cursor:pointer'{}><div class='vmap-l'>{} · {}</div><div class='dim' style='font-size:11px'>nodes {} · edges {}</div></div>",
            crate::boxes::guide::tip_attrs(&format!(
                "Show only layer {id} ({}) on the galaxy map. Click again to clear.",
                s(&l["name"])
            )),
            esc(&id),
            esc(&s(&l["name"])),
            u(&l["node_count"]),
            u(&l["edges_from"]),
        ));
    }
    let kinds_html = if kinds.is_empty() {
        "<span class='dim'>—</span>".into()
    } else {
        kinds
            .iter()
            .map(|e| format!("<kbd>{}</kbd>×{}", esc(&s(&e["kind"])), u(&e["count"])))
            .collect::<Vec<_>>()
            .join(" ")
    };
    format!(
        "<div class='dim'>rev <kbd>{}</kbd> · nodes {} · edges {} · <a href='assets/vision.svg' target='_blank' style='font-size:12px'{}>open legend ↗</a></div><p class='dim' style='margin:6px 0 0'>Static layer poster (legend). Live graph = colored chips below — click a layer to filter, then search.</p><img src='assets/vision.svg' alt='static galaxy poster — six layers from concept (L0) to workspace (L5); not the live node graph' style='width:100%;margin:8px 0;border:1px solid var(--line);border-radius:8px;background:var(--panel2)'{}><div class='vmap'>{cols}</div><div class='dim' style='margin-top:6px'>edge kinds: {kinds_html}</div><div style='margin-top:8px'><input id='nodeSearchQ' type='text' placeholder='search nodes (id / label / path)'{}><button type='button' data-action='node-search' style='margin-top:6px'{}>Search</button></div><div id='b-node-search' style='margin-top:8px'></div>",
        u(&d["revision"]),
        u(&d["nodes_count"]),
        u(&d["edges_count"]),
        crate::boxes::guide::tip_attrs("Open the static L0–L5 legend SVG in a new tab."),
        crate::boxes::guide::tip_attrs("Static legend of layers. Live nodes are the chips under this picture."),
        crate::boxes::guide::tip_attrs("Type a node id, label, or path. Layer filter from the chips still applies."),
        crate::boxes::guide::tip_attrs("Search vision nodes. Click a result to open Doc Preview."),
    )
}

/// Doc preview card (`/api/vision/doc-preview`).
pub fn render_doc_preview(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let n = &d["node"];
    if n.get("id").and_then(Value::as_str).unwrap_or("").is_empty() {
        return empty_html("doc preview");
    }
    let sections = arr(&n["sections"]);
    let sec = if sections.is_empty() {
        String::new()
    } else {
        format!(
            "<div style='margin-top:4px'>sections: {}</div>",
            sections
                .iter()
                .map(|s| format!("<kbd>{}</kbd>", esc(s.as_str().unwrap_or(""))))
                .collect::<Vec<_>>()
                .join(" ")
        )
    };
    let links_out = arr(&d["links_out"]);
    let links_in = arr(&d["links_in"]);
    let row = |links: &[Value]| -> String {
        tab(
            &["kind", "target"],
            links
                .iter()
                .map(|l| {
                    vec![
                        format!("<kbd>{}</kbd>", esc(&s(&l["kind"]))),
                        format!(
                            "<kbd>{}</kbd> <span class='dim'>{}</span>",
                            esc(&s(&l["node"]["id"])),
                            esc(&s(&l["node"]["label"]))
                        ),
                    ]
                })
                .collect(),
        )
    };
    format!(
        "<div><kbd>{}</kbd> · <span class='dim'>{}</span></div><div class='dim'>{}</div><div class='dim'>{}</div>{sec}<div style='margin-top:6px' class='dim'>links out {} · links in {}</div><details style='margin-top:6px'><summary>out</summary>{}</details><details style='margin-top:6px'><summary>in</summary>{}</details>",
        esc(&s(&n["id"])),
        esc(&s(&n["layer"])),
        esc(&s(&n["label"])),
        esc(&s(&n["path"])),
        links_out.len(),
        links_in.len(),
        row(&links_out),
        row(&links_in),
    )
}

/// Vision sync status card (read-only; Resync button stays in the shell).
pub fn render_vision_sync(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let drift = arr(&d["drift"]);
    let drift_html = if drift.is_empty() {
        "<span class='ok'>drift ok</span>".to_string()
    } else {
        format!("<span class='err'>drift {}</span>", drift.len())
    };
    format!(
        "<div>rev <kbd>{}</kbd> · git <span class='dim'>{}</span> · {drift_html}</div><div class='dim'>nodes {} · edges {} · feed {}</div><div class='dim' style='font-size:11px'>{}</div>",
        u(&d["revision"]),
        esc(&s(&d["git_head"])),
        u(&d["nodes_count"]),
        u(&d["edges_count"]),
        u(&d["feed_items"]),
        esc(&s(&d["synced_at"])),
    )
}

/// Box preview status (file render stays on `GET /api/preview` via the shell).
pub fn render_preview(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let path = s(&d["path"]);
    if path.is_empty() {
        return empty_html("preview");
    }
    let ext = s(&d["extension"]);
    let ext_bit = if ext.is_empty() {
        String::new()
    } else {
        format!(" · {}", esc(&ext))
    };
    format!(
        "<div class='dim'>preview <kbd>{}</kbd>{ext_bit}</div>",
        esc(&path)
    )
}

/// SLI terminal status (command run stays on `POST /api/terminal` via the shell).
pub fn render_terminal(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let n = arr(&d["whitelist"]).len();
    if n == 0 {
        return empty_html("terminal");
    }
    format!("<div class='dim'>whitelist {n} commands · POST /api/terminal</div>")
}

/// Sprint focus status (SVG stays on `GET /api/vision/sprint-focus.svg`).
pub fn render_sprint_focus(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let active = s(&d["active_sprint"]);
    if active.is_empty() {
        return empty_html("sprint focus");
    }
    format!(
        "<div>focus <kbd>{}</kbd> · <span class='dim'>GET /api/vision/sprint-focus.svg</span></div>",
        esc(&active)
    )
}

/// Node-search results table (`/api/vision/node-search` → `/api/ui/card/node-search`).
pub fn render_node_search(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let results = arr(&d["results"]);
    let total = u(&d["total_matches"]);
    let layer = s(&d["layer"]);
    let layer_bit = if layer.is_empty() {
        String::new()
    } else {
        format!(" · layer <kbd>{}</kbd>", esc(&layer))
    };
    let rows: Vec<Vec<String>> = results
        .iter()
        .map(|r| {
            let id = s(&r["id"]);
            vec![
                format!("<kbd>{}</kbd>", esc(&id)),
                esc(&s(&r["layer"])),
                u(&r["links_out"]).to_string(),
                u(&r["links_in"]).to_string(),
                format!("<span class='dim'>{}</span>", esc(&s(&r["label"]))),
                format!(
                    "<button type='button' data-open-node='{}'>open</button>",
                    esc(&id)
                ),
            ]
        })
        .collect();
    format!(
        "<div class='dim'>matches <kbd>{total}</kbd> · shown {}{layer_bit}</div>{}",
        results.len(),
        tab(&["id", "layer", "out", "in", "label", ""], rows)
    )
}

/// Render a named card's body HTML, or `None` for an unknown card name.
pub fn render_card(name: &str, d: &Value) -> Option<String> {
    match name {
        "tracker" => Some(render_tracker(d)),
        "sli" => Some(render_sli(d)),
        "toolchain" => Some(render_toolchain(d)),
        "ratio" => Some(render_ratio(d)),
        "hooks-tests" => Some(render_hooks_tests(d)),
        "hooks-bench" => Some(render_hooks_bench(d)),
        "sprint-map" => Some(render_sprint_map(d)),
        "sprint-queue" => Some(render_sprint_queue(d)),
        "sprint-progress" => Some(render_sprint_progress(d)),
        "sprint-board" => Some(render_sprint_board(d)),
        "speed-index" => Some(render_speed_index(d)),
        "rust-diagnostics" => Some(render_rust_diagnostics(d)),
        "rust-intel" => Some(render_rust_intel(d)),
        "omni" => Some(render_omni(d)),
        "health" => Some(render_health(d)),
        "products" => Some(render_products(d)),
        "fingerprints" => Some(render_fingerprints(d)),
        "ranks" => Some(render_ranks(d)),
        "sw" => Some(render_sw(d)),
        "watchdog" => Some(render_watchdog(d)),
        "usage" => Some(render_usage(d)),
        "mcp" => Some(render_mcp(d)),
        "settings" => Some(render_settings(d)),
        "telegram" => Some(render_telegram(d)),
        "tickets" => Some(render_tickets(d)),
        "update" => Some(render_update(d)),
        "ide" => Some(render_ide(d)),
        "vision" => Some(render_vision(d)),
        "vision-map" => Some(render_vision_map(d)),
        "vision-sync" => Some(render_vision_sync(d)),
        "doc-preview" => Some(render_doc_preview(d)),
        "preview" => Some(render_preview(d)),
        "terminal" => Some(render_terminal(d)),
        "sprint-focus" => Some(render_sprint_focus(d)),
        "galaxy-backdrop" => Some(render_galaxy_backdrop(d)),
        "starfield" => Some(render_starfield(d)),
        "rss-ticker" => Some(render_rss_ticker(d)),
        "gpu-mode" => Some(render_gpu_mode(d)),
        "power-menu" => Some(render_power_menu(d)),
        "panel-dock" => Some(render_panel_dock(d)),
        "fullscreen" => Some(render_fullscreen(d)),
        "node-search" => Some(render_node_search(d)),
        "about" => Some(crate::boxes::guide::render_about(d)),
        "keep-live" => Some(render_keep_live(d)),
        "vdc" => Some(render_vdc(d)),
        "wgpu-cluster" => Some(render_wgpu_cluster(d)),
        "sysmon" => Some(render_sysmon(d)),
        "mds" => Some(render_mds(d)),
        _ => None,
    }
}

/// Server-rendered card names (stable contract for `/api/ui/card/:name`).
pub const CARD_NAMES: [&str; 48] = [
    "tracker",
    "sli",
    "toolchain",
    "ratio",
    "hooks-tests",
    "hooks-bench",
    "sprint-map",
    "sprint-queue",
    "sprint-progress",
    "sprint-board",
    "speed-index",
    "rust-diagnostics",
    "rust-intel",
    "omni",
    "health",
    "products",
    "fingerprints",
    "ranks",
    "sw",
    "watchdog",
    "usage",
    "mcp",
    "settings",
    "telegram",
    "tickets",
    "update",
    "ide",
    "vision",
    "vision-map",
    "vision-sync",
    "doc-preview",
    "preview",
    "terminal",
    "sprint-focus",
    "galaxy-backdrop",
    "starfield",
    "rss-ticker",
    "gpu-mode",
    "power-menu",
    "panel-dock",
    "fullscreen",
    "node-search",
    "about",
    "keep-live",
    "vdc",
    "wgpu-cluster",
    "sysmon",
    "mds",
];

/// Galaxy backdrop card body (SVG-backed visual).
fn render_galaxy_backdrop(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let src = s(&d["src"]);
    if src.is_empty() {
        return empty_html("galaxy backdrop");
    }
    let mode = s(&d["mode"]);
    let mode = if mode.is_empty() { "dark".into() } else { mode };
    let opacity = s(&d["opacity"]);
    format!(
        "<div class='dim'>galaxy backdrop · {} · opacity {}</div><div>src <kbd>{}</kbd></div>",
        esc(&mode),
        esc(&opacity),
        esc(&src)
    )
}

/// Starfield card body (eco/fx/ms star counts).
fn render_starfield(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let eco = u(&d["eco"]);
    let fx = u(&d["fx"]);
    let ms = u(&d["ms"]);
    if eco == 0 && fx == 0 && ms == 0 {
        return empty_html("starfield");
    }
    let default = s(&d["default"]);
    let default_bit = if default.is_empty() {
        String::new()
    } else {
        format!(" · default <kbd>{}</kbd>", esc(&default))
    };
    format!(
        "<div>starfield · Eco <span class='ok'>{eco}</span> · FX <span class='ok'>{fx}</span> · Ms <span class='ok'>{ms}</span> stars{default_bit}</div>"
    )
}

/// RSS ticker body — `<li class='rss-ticker-item'>` rows, duplicated for marquee scroll.
fn render_rss_ticker(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let items = arr(&d["items"]);
    if items.is_empty() {
        return empty_html("rss ticker");
    }
    let mut lis = String::new();
    for it in &items {
        let id = {
            let raw = s(&it["id"]);
            if raw.is_empty() {
                s(&it["label"])
            } else {
                raw
            }
        };
        let title = s(&it["title"]);
        let status = s(&it["status"]);
        let cls = if status == "closed" { "closed" } else { "open" };
        let summary = s(&it["summary"]);
        let action = if status.is_empty() {
            title.clone()
        } else if title.is_empty() {
            status.clone()
        } else {
            format!("{status} · {title}")
        };
        let title_attr = esc(&format!("{id}: {action} {summary}"));
        lis.push_str(&format!(
            "<li class='rss-ticker-item {cls}' title='{title_attr}'><strong>{}</strong><span>{}</span></li>",
            esc(&id),
            esc(&action)
        ));
    }
    format!("{lis}{lis}")
}

/// GPU mode card body (current accelerator mode).
fn render_gpu_mode(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let mode = s(&d["mode"]);
    if mode.is_empty() {
        return empty_html("gpu mode");
    }
    let active = b(&d["active"]);
    let modes = arr(&d["modes"]);
    let modes_s = if modes.is_empty() {
        String::new()
    } else {
        let joined = modes
            .iter()
            .filter_map(Value::as_str)
            .map(esc)
            .collect::<Vec<_>>()
            .join("/");
        format!(" · {joined}")
    };
    format!(
        "<div>gpu mode <span class='ok'>{}</span> {}{modes_s}</div>",
        esc(&mode),
        if active { "· active" } else { "· idle" },
    )
}

/// Power menu card body (header actions).
fn render_power_menu(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let actions = arr(&d["actions"]);
    if actions.is_empty() {
        return empty_html("power menu");
    }
    let chips: Vec<String> = actions
        .iter()
        .map(|a| format!("<kbd>{}</kbd>", esc(&s(&a["label"]))))
        .collect();
    let level = s(&d["level"]);
    format!(
        "<div>power <span class='ok'>{}</span> · {}</div>",
        esc(&level),
        chips.join(" ")
    )
}

/// Panel dock card body (docked panel list).
fn render_panel_dock(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let panels = arr(&d["panels"]);
    if panels.is_empty() {
        return empty_html("panel dock");
    }
    let names: Vec<String> = panels
        .iter()
        .filter_map(Value::as_str)
        .map(|p| format!("<kbd>{}</kbd>", esc(p)))
        .collect();
    format!("<div>panel dock · {}</div>", names.join(" "))
}

/// Fullscreen card body (fullscreen toggle state).
fn render_fullscreen(d: &Value) -> String {
    if let Some(msg) = not_ok(d) {
        return err_html(&msg);
    }
    let active = b(&d["active"]);
    let label = s(&d["label"]);
    let label = if label.is_empty() {
        "fullscreen".into()
    } else {
        label
    };
    format!(
        "<div>{} <span class='{}'>{}</span></div>",
        esc(&label),
        if active { "ok" } else { "dim" },
        if active { "on" } else { "off" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_tickets_marks_owner_gated_rows() {
        let html = render_tickets(&serde_json::json!({
            "ok": true,
            "tickets": [
                {"id":"t-gated","title":"sec owner-gated rotate token","status":"open","owner_gated":true},
                {"id":"t-open","title":"PH-S0001 normal","status":"open"},
                {"id":"t-legacy","title":"legacy row","status":"open"}
            ]
        }));
        assert_eq!(
            html.matches(">owner-gated</span>").count(),
            1,
            "only the owner-gated row must carry the badge: {html}"
        );
        assert!(
            !html.contains("data-ticket-id='t-gated'"),
            "owner-gated row must not offer a claim button: {html}"
        );
        assert!(
            html.contains("data-ticket-id='t-open'"),
            "normal open row must stay claimable: {html}"
        );
    }

    #[test]
    fn esc_matches_js_helper_and_escapes_quotes() {
        assert_eq!(esc("<a & b>"), "&lt;a &amp; b&gt;");
        assert_eq!(esc("plain"), "plain");
        assert_eq!(esc(""), "");
        assert_eq!(esc("\"q\""), "&quot;q&quot;");
        assert_eq!(esc("it's"), "it&#39;s");
    }

    #[test]
    fn esc_neutralizes_single_quote_attribute_breakout() {
        let hostile = "x' onmouseover='alert(1)";
        let rss = render_rss_ticker(&serde_json::json!({
            "ok": true,
            "items": [{ "id": "PH-S2659", "title": hostile, "status": "open" }]
        }));
        let title_attr_start = rss.find("title='").expect("title attr");
        let attr_end = rss[title_attr_start + 7..]
            .find('\'')
            .map(|i| title_attr_start + 7 + i);
        let end = attr_end.expect("attribute must stay closed");
        let inner = &rss[title_attr_start + 7..end];
        assert!(inner.contains("&#39;"), "{rss}");
        assert!(
            inner.contains("onmouseover=&#39;"),
            "payload quote must be entity-encoded, not raw: {rss}"
        );
    }

    #[test]
    fn render_telegram_warns_when_polling_without_last_poll_ts() {
        let html = render_telegram(&serde_json::json!({
            "ok": true,
            "token_set": true,
            "channel_id": "@GSV_OFFICIAL",
            "dry_run": false,
            "polling": true,
            "poll_alive": true,
            "last_poll_ts": ""
        }));
        assert!(
            html.contains("class='pill warn'>polling on"),
            "empty last_poll_ts must warn, not stay green: {html}"
        );
    }

    #[test]
    fn tab_renders_empty_fallback_row() {
        let html = tab(&["a", "b"], Vec::new());
        assert!(html.contains("<table><tr><th>a</th><th>b</th></tr>"));
        assert!(html.contains("<td><span class='dim'>—</span></td>"));
    }

    #[test]
    fn tab_renders_rows() {
        let html = tab(
            &["k", "v"],
            vec![vec!["<kbd>x</kbd>".to_string(), "y".to_string()]],
        );
        assert_eq!(
            html,
            "<table><tr><th>k</th><th>v</th></tr><tr><td><kbd>x</kbd></td><td>y</td></tr></table>"
        );
    }

    #[test]
    fn bar_clamps_and_formats() {
        let html = bar(120.0);
        assert!(html.contains("width:100%"));
        assert!(html.contains("100% closed"));
        let low = bar(-5.0);
        assert!(low.contains("width:0%"));
    }

    #[test]
    fn render_tracker_uses_escaping_and_counts() {
        let d = serde_json::json!({
            "sprints": { "open": ["A"], "closed": [], "total": 1, "next": "<next>" },
            "records": [{ "kind": "k", "label": "<l>", "status": "open", "at": "t" }]
        });
        let html = render_tracker(&d);
        assert!(html.contains("open 1 · closed 0 · total 1"));
        assert!(html.contains("&lt;next&gt;"));
        assert!(html.contains("&lt;l&gt;"));
    }

    #[test]
    fn render_ratio_error_when_not_ok() {
        let d = serde_json::json!({ "ok": false, "error": "missing rust_ratio.json" });
        let html = render_ratio(&d);
        assert!(html.contains("missing rust_ratio.json"));
        assert!(html.contains("err"));
    }

    #[test]
    fn render_ratio_empty_by_category_markers() {
        let d = serde_json::json!({
            "ok": true, "meets_min_ratio": true, "rust_ratio_pct": 96.7,
            "formal_band_min": 0.95, "rust_loc": 1000, "non_rust_product_loc": 40,
            "product_loc_total": 1040, "by_category": {}
        });
        let html = render_ratio(&d);
        assert!(html.contains("Rust ratio"));
        assert!(html.contains("by-category — no data"));
    }

    #[test]
    fn render_tracker_empty_records_markers() {
        let d = serde_json::json!({
            "sprints": { "open": [], "closed": [], "total": 0, "next": "" },
            "records": []
        });
        let html = render_tracker(&d);
        assert!(html.contains("open 0 · closed 0 · total 0"));
        assert!(html.contains("tracker records — no data"));
        let bad = serde_json::json!({ "ok": false, "error": "tracker broken" });
        assert!(render_tracker(&bad).contains("tracker broken"));
    }

    #[test]
    fn render_sli_empty_and_error_markers() {
        let d = serde_json::json!({
            "catalog": { "used_count": 0, "unused_count": 0, "entries": [] }
        });
        let html = render_sli(&d);
        assert!(html.contains("sli entries — no data"));
        let bad = serde_json::json!({ "ok": false, "error": "sli broken" });
        assert!(render_sli(&bad).contains("sli broken"));
    }

    #[test]
    fn render_toolchain_empty_markers() {
        let d = serde_json::json!({ "entries": [] });
        let html = render_toolchain(&d);
        assert!(html.contains("toolchain entries — no data"));
        let bad = serde_json::json!({ "ok": false, "error": "toolchain broken" });
        assert!(render_toolchain(&bad).contains("toolchain broken"));
    }

    #[test]
    fn render_hooks_error_guards() {
        let bad = serde_json::json!({ "ok": false, "error": "hooks broken" });
        assert!(render_hooks_tests(&bad).contains("hooks broken"));
        assert!(render_hooks_bench(&bad).contains("hooks broken"));
    }

    #[test]
    fn render_sprint_queue_marks_active_next_closed() {
        let d = serde_json::json!({
            "ok": true, "revision": "472", "next_sprint": "PH-S1839",
            "last_sprint_closed": "PH-S1838", "active_sprint": "PH-S1839", "open_count": 1,
            "planned": [
                { "id": "PH-S1839", "status": "open", "category": "GSV canon", "title": "a" },
                { "id": "PH-S1848", "status": "planned", "category": "GSV_ROLES", "title": "b" }
            ]
        });
        let html = render_sprint_queue(&d);
        assert!(html.contains("class='squeue open'>PH-S1839"));
        assert!(html.contains("class='squeue closed'>PH-S1848"));
        assert!(html.contains("planned (2)"));
    }

    #[test]
    fn render_hooks_tests_marks_diagnostics_and_bins() {
        let d = serde_json::json!({
            "status": "ready", "test_bins": ["poolai-abc", "test_xyz"],
            "diagnostics": { "warnings": 3, "errors": 1, "ok": false, "recorded_at": "t" }
        });
        let html = render_hooks_tests(&d);
        assert!(html.contains("test bins: 2"));
        assert!(html.contains("class='err'>warnings 3 · errors 1"));
        assert!(html.contains("poolai-abc"));
        let nodiag =
            serde_json::json!({ "status": "no-artifacts", "test_bins": [], "diagnostics": null });
        let html2 = render_hooks_tests(&nodiag);
        assert!(!html2.contains("diagnostics"));
        assert!(html2.contains("no-artifacts"));
    }

    #[test]
    fn render_hooks_bench_marks_speed_index() {
        let d = serde_json::json!({
            "status": "ready", "criterion_dirs": ["hash1", "hash2"],
            "speed_index": { "test_ci_wall_secs": 12.5, "test_ci_ok": true, "recorded_at": "t" }
        });
        let html = render_hooks_bench(&d);
        assert!(html.contains("criterion dirs: 2"));
        assert!(html.contains("class='ok'>12.5s</span>"));
        assert!(html.contains("hash1"));
    }

    #[test]
    fn render_keep_live_card_lists_rusty_peer() {
        let d = serde_json::json!({
            "ok": true,
            "hint": "gsv/telenetis/llama_rs/rusty up · omniroute down",
            "gsv": { "alive": true, "url": "http://127.0.0.1:9999/api/health" },
            "telenetis": { "alive": true, "url": "http://127.0.0.1:9800/health" },
            "llama_rs": { "alive": true, "url": "hb.json" },
            "rusty": { "alive": true, "url": "rusty_heartbeat.json", "version": "0.1.0" },
            "omniroute": { "alive": false, "url": "http://127.0.0.1:20128" }
        });
        let html = render_keep_live(&d);
        assert!(html.contains("keep-live 5 peers"), "{html}");
        assert!(html.contains("rusty"), "{html}");
        assert!(html.contains("rusty_heartbeat.json"), "{html}");
    }

    #[test]
    fn render_sprint_map_renders_modules_kinds_links() {
        let d = serde_json::json!({
            "ok": true, "revision": "472", "nodes_count": 3, "next_sprint": "PH-S1839",
            "last_sprint_closed": "PH-S1838",
            "modules": [{ "id": "GSV", "layer": "core", "targets": 12 }],
            "kinds": [{ "kind": "depends_on", "count": 2 }],
            "links": [{ "kind": "depends_on", "from": { "id": "a" }, "to": { "id": "<b>" } }]
        });
        let html = render_sprint_map(&d);
        assert!(html.contains("nodes 3"));
        assert!(html.contains("&lt;b&gt;"));
        assert!(html.contains("<span class='ok'>12</span>"));
        assert!(html.contains("links (1)"));
        let bad = serde_json::json!({ "ok": false, "error": "boom" });
        assert!(render_sprint_map(&bad).contains("boom"));
    }

    #[test]
    fn render_sprint_board_renders_columns_and_bar() {
        let d = serde_json::json!({
            "ok": true, "revision": "472", "next_sprint": "PH-S1839", "active_sprint": "PH-S1839",
            "open_count": 1, "closed_count": 2, "total": 3, "progress_pct": 66.0,
            "columns": [
                { "name": "done", "count": 2, "entries": [
                    { "id": "PH-S1838", "status": "closed", "title": "x" },
                    { "id": "PH-S1839", "status": "closed", "title": "y" }
                ] }
            ]
        });
        let html = render_sprint_board(&d);
        assert!(html.contains("class='squeue open'>PH-S1839"));
        assert!(html.contains("class='squeue closed'>PH-S1838"));
        assert!(html.contains("66% closed"));
        assert!(html.contains("done (2)"));
        let bad = serde_json::json!({ "ok": false, "error": "nope" });
        assert!(render_sprint_board(&bad).contains("nope"));
    }

    #[test]
    fn render_vdc_shows_topology_tiers_and_history() {
        let d = serde_json::json!({
            "ok": true,
            "poolai_alive": true,
            "counts": {"nodes": 2, "workers": 1, "virtual_nodes": 1, "seats_used": 1, "seat_limit": 5},
            "capacity": {"rows": [
                {"id": "edge-pc-01", "poolai": {}, "hub": {"rpc_endpoint": ""},
                 "effective": {"class": "cpu", "ram_mb": 7561, "gpu_mb": 7560}, "source": "hub"},
                {"id": "a54-01-valhall", "poolai": {}, "hub": {"rpc_endpoint": ""},
                 "effective": {"class": "webgpu", "ram_mb": 4096, "gpu_mb": 0}, "source": "hub"}
            ]},
            "plan": {
                "model_layers": 64, "feasible": false, "uncovered_layers": 23,
                "advice": "profile more",
                "rows": [{"id": "edge-pc-01", "layers": "0-40", "take": 41, "share_mb": 4510}],
                "browser_peers": [{"id": "a54-01-valhall", "layers": "41-60", "take": 20,
                    "note": "webgpu valhall", "endpoint": "mini-app task (peer a54-01-valhall)"}],
                "llama_serve_args": []
            },
            "history": [
                {"ts": "t1", "alive": true},
                {"ts": "t2", "alive": false}
            ],
            "waitlist": [
                {"peer_id": "redmi-01", "telegram_id": "", "note": "mate",
                 "since_secs": 1, "position": 1, "depth": 1}
            ]
        });
        let html = render_vdc(&d);
        assert!(html.contains("edge-pc-01"), "{html}");
        assert!(html.contains("a54-01-valhall"), "{html}");
        assert!(html.contains("0-40"), "{html}");
        assert!(html.contains("41-60"), "{html}");
        assert!(html.contains("browser peers"), "{html}");
        assert!(html.contains("profile more"), "{html}");
        assert!(html.contains("●"), "{html}");
        assert!(html.contains("seats 1/5"), "{html}");
        assert!(html.contains("seat waitlist 1"), "{html}");
        assert!(html.contains("redmi-01"), "{html}");
        assert!(!html.contains("edge proxy"), "{html}");
        let with_edge = serde_json::json!({
            "ok": true,
            "edge_proxy": {
                "ok": true,
                "token_set": true,
                "allowlist": ["grid", "health"],
                "poolai_base": "http://127.0.0.1:8091/api/v1"
            }
        });
        let edge_html = render_vdc(&with_edge);
        assert!(edge_html.contains("edge proxy"), "{edge_html}");
        assert!(edge_html.contains("token set"), "{edge_html}");
        let with_apk = serde_json::json!({
            "ok": true,
            "apk": {
                "ok": true,
                "wifi_debug": true,
                "screenshot": false,
                "disk_ok": true
            }
        });
        let apk_html = render_vdc(&with_apk);
        assert!(apk_html.contains("apk wifi-debug"), "{apk_html}");
        assert!(apk_html.contains("no screenshot"), "{apk_html}");
        assert!(
            !apk_html.to_ascii_lowercase().contains("screencap"),
            "{apk_html}"
        );
        let empty = serde_json::json!({"ok": true});
        assert!(render_vdc(&empty).contains("vdc — no data"));
        let err = serde_json::json!({"ok": false, "error": "down"});
        assert!(render_vdc(&err).contains("down"));
    }

    #[test]
    fn render_wgpu_sysmon_mds_cards_from_wire_fixtures() {
        // wgpu-cluster on a mesh_wire-shaped fixture: alive/ready peers,
        // queue headroom, dead-letter (failed) pill, link to /wgpu.
        let mesh = serde_json::json!({
            "ok": true,
            "peers": [
                {"peer_id": 7, "adapter": "valhall", "device_class": "phone",
                 "alive": true, "ready": true, "proofs_fresh": 3, "proofs_total": 9,
                 "latency_ms": 42.5, "age_secs": 4},
                {"peer_id": 8, "adapter": null, "device_class": "unknown",
                 "alive": false, "ready": false, "proofs_fresh": 0, "proofs_total": 1,
                 "latency_ms": null, "age_secs": 900}
            ],
            "queued": 2, "claimed": 1, "done": 40, "failed": 3,
            "queue": {"cap": 32, "live": 3, "headroom": 29, "max_requeue_attempts": 3},
            "lease_secs": 30, "poll_secs": 5,
            "best_peer": {"peer_id": 7, "adapter": "valhall", "mflops_max": 1234.5}
        });
        let html = render_card("wgpu-cluster", &mesh).expect("wgpu-cluster renders");
        assert!(!html.trim().is_empty(), "{html}");
        assert!(html.contains("alive 1 · ready 1"), "{html}");
        assert!(html.contains("dead-letter"), "{html}");
        assert!(html.contains("failed 3"), "{html}");
        assert!(html.contains("headroom 29"), "{html}");
        assert!(html.contains("href='/wgpu'"), "{html}");
        assert!(html.contains("valhall"), "{html}");
        assert!(html.contains("3/9"), "{html}");
        let no_peers = serde_json::json!({
            "ok": true, "peers": [], "queued": 0, "claimed": 0, "done": 0, "failed": 0,
            "queue": {"cap": 32, "live": 0, "headroom": 32, "max_requeue_attempts": 3},
            "lease_secs": 30, "poll_secs": 5, "best_peer": null
        });
        let html = render_wgpu_cluster(&no_peers);
        assert!(html.contains("no peers yet"), "{html}");
        assert!(render_wgpu_cluster(&serde_json::json!({"ok": true}))
            .contains("wgpu cluster — no data"));

        // sysmon on a sysmon::wire-shaped fixture: cpu/ram/disk + top RSS.
        let sys = serde_json::json!({
            "ok": true, "ts": 1, "sample_ms": 500,
            "hub": {
                "version": "0.181.0", "uptime_secs": 3600, "cpu_pct": 12.5,
                "ram_total_mb": 8192, "ram_used_mb": 4096, "ram_load_pct": 50,
                "disk_free_gb": 100.0, "disk_total_gb": 200.0,
                "disk_used_pct": 50.0, "disk_read_mbps": 250.0,
                "ncpus": 8, "physical_cores": 4,
                "top_rss": [
                    {"pid": 11, "name": "gsv-server", "rss_mb": 128},
                    {"pid": 12, "name": "cargo", "rss_mb": 64}
                ]
            },
            "mesh": {"alive": 1, "total": 2, "ready_alive": 1,
                     "tasks_done": 40, "tasks_failed": 3}
        });
        let html = render_card("sysmon", &sys).expect("sysmon renders");
        assert!(!html.trim().is_empty(), "{html}");
        assert!(html.contains("cpu 12.5%"), "{html}");
        assert!(html.contains("ram 4096/8192 MB"), "{html}");
        assert!(html.contains("disk 100.0/200.0 GB"), "{html}");
        assert!(html.contains("gsv-server"), "{html}");
        assert!(html.contains("128 MB"), "{html}");
        assert!(render_sysmon(&serde_json::json!({"ok": true})).contains("sysmon — no data"));

        // mds on an mds::wire-shaped fixture: memory/disk/speed probes.
        let mds = serde_json::json!({
            "ok": true, "name": "gsv-mds",
            "memory": {"sample_bytes": 1048576, "alloc_ns": 900000,
                       "total_bytes": 8589934592u64, "avail_bytes": 4294967296u64,
                       "load_pct": 50},
            "disk": {"ok": true, "repo": "S:/rust/GSV", "target_dir": "target",
                     "free_gb": 100, "free_mb": 102400, "target_gb": 40,
                     "target_mb": 40960, "min_free_gb": 10, "max_target_gb": 80,
                     "violation": false, "notes": []},
            "speed": {"label": "xor-fold", "iters": 100000, "ns_per_iter": 2}
        });
        let html = render_card("mds", &mds).expect("mds renders");
        assert!(!html.trim().is_empty(), "{html}");
        assert!(html.contains("gsv-mds"), "{html}");
        assert!(html.contains("xor-fold"), "{html}");
        assert!(html.contains("2 ns/iter"), "{html}");
        assert!(html.contains("100 GB"), "{html}");
        assert!(render_mds(&serde_json::json!({"ok": true})).contains("mds — no data"));
        let err = serde_json::json!({"ok": false, "error": "probe down"});
        assert!(render_mds(&err).contains("probe down"));
    }

    #[test]
    fn render_rust_intel_renders_deny_stream() {
        // #C.3: the deny sub-wire renders counts + samples; errors get the err
        // class; a not-installed source degrades to a dim suffix.
        let bad = serde_json::json!({
            "ok": true,
            "fresh": true,
            "source": "osv",
            "counts": {"total": 0, "critical": 0, "high": 0, "moderate": 0, "low": 0, "unknown": 0},
            "deny": {
                "ok": true,
                "fresh": true,
                "source": "deny",
                "license_errors": 2,
                "license_warnings": 0,
                "ban_errors": 1,
                "ban_warnings": 0,
                "advisory_errors": 0,
                "advisory_warnings": 1,
                "diagnostics": [
                    {"kind": "rejected", "severity": "error", "krate": "zeroize@1.9.1", "message": "failed to satisfy license requirements — rejected (Apache-2.0)"}
                ],
                "hints": []
            }
        });
        let html = render_rust_intel(&bad);
        assert!(html.contains("deny:"), "{html}");
        assert!(
            html.contains("license <span class='err'>2</span>"),
            "{html}"
        );
        assert!(html.contains("ban <span class='err'>1</span>"), "{html}");
        assert!(html.contains("zeroize@1.9.1"), "{html}");

        let missing = serde_json::json!({
            "ok": true,
            "source": "none",
            "deny": {"ok": true, "fresh": false, "source": "none", "license_errors": 0}
        });
        let html = render_rust_intel(&missing);
        assert!(html.contains("deny (none):"), "{html}");
        assert!(!html.contains("<table class='fresh-tbl'"), "{html}");
    }

    #[test]
    fn render_rust_intel_marks_unmaintained_as_warning() {
        let d = serde_json::json!({
            "ok": true,
            "fresh": true,
            "source": "osv",
            "counts": {"total": 1, "critical": 0, "high": 0, "moderate": 0, "low": 0, "unknown": 1},
            "deny": {
                "ok": true,
                "fresh": true,
                "source": "deny",
                "license_errors": 0,
                "license_warnings": 0,
                "ban_errors": 0,
                "ban_warnings": 0,
                "advisory_errors": 0,
                "advisory_warnings": 1,
                "diagnostics": [
                    {"kind": "unmaintained", "severity": "warning", "krate": "chrono@0.4.45", "message": "chrono is unmaintained — unmaintained advisory detected (RUSTSEC-2026-0543)"}
                ],
                "hints": []
            }
        });
        let html = render_rust_intel(&d);
        assert!(html.contains("advisory err 0"), "{html}");
        assert!(html.contains("advisory warn 1"), "{html}");
        assert!(html.contains("<span class='warn'>warning</span>"), "{html}");
        assert!(!html.contains("<span class='err'>error</span>"), "{html}");
        assert!(html.contains("chrono@0.4.45"), "{html}");
    }

    #[test]
    fn render_rust_intel_renders_hygiene_stream() {
        // #C.4: the hygiene sub-wire renders the dead-deps count + source; an
        // empty findings list renders the ok class; a not-run source degrades.
        let h = serde_json::json!({
            "ok": true,
            "fresh": true,
            "source": "machete",
            "generated_at": "2026-11-10T00:00:00Z",
            "findings": [
                {"crate_name": "tower-http", "reason": ""}
            ],
            "hints": []
        });
        let d = serde_json::json!({ "ok": true, "source": "osv", "counts": {"total": 0, "critical": 0, "high": 0, "moderate": 0, "low": 0, "unknown": 0}, "deny": {"ok": true, "fresh": true, "source": "deny", "license_errors": 0}, "hygiene": h });
        let html = render_rust_intel(&d);
        assert!(html.contains("hygiene:"), "{html}");
        assert!(
            html.contains("dead-deps <span class='warn'>1</span>"),
            "{html}"
        );
        assert!(html.contains("tower-http"), "{html}");

        let none = serde_json::json!({ "ok": true, "source": "none", "hygiene": {"ok": true, "fresh": false, "source": "none", "findings": []} });
        let html = render_rust_intel(&none);
        assert!(html.contains("hygiene (none):"), "{html}");
    }

    #[test]
    fn render_rust_intel_renders_workflow_stream() {
        // #C.5: the workflow sub-wire renders the open-issues count + source.
        let wf = serde_json::json!({
            "ok": true,
            "fresh": true,
            "source": "github-api",
            "generated_at": "2026-11-10T00:00:00Z",
            "findings": [
                {"source_repo": "rust-lang/ACP", "issue_number": 42, "title": "t", "html_url": "u"}
            ],
            "hints": []
        });
        let d = serde_json::json!({ "ok": true, "source": "osv", "counts": {"total": 0, "critical": 0, "high": 0, "moderate": 0, "low": 0, "unknown": 0}, "deny": {"ok": true, "fresh": true, "source": "deny", "license_errors": 0}, "hygiene": {"ok": true, "fresh": true, "source": "machete", "findings": []}, "workflow": wf });
        let html = render_rust_intel(&d);
        assert!(html.contains("workflow:"), "{html}");
        assert!(
            html.contains("open-issues <span class='warn'>1</span>"),
            "{html}"
        );
        assert!(html.contains("rust-lang/ACP"), "{html}");

        let none = serde_json::json!({ "ok": true, "source": "none", "workflow": {"ok": true, "fresh": false, "source": "none", "findings": []} });
        let html = render_rust_intel(&none);
        assert!(html.contains("workflow (none):"), "{html}");
    }

    #[test]
    fn render_card_dispatch_known_and_unknown() {
        let d = serde_json::json!({ "ok": true, "revision": "472", "open_count": 0, "closed_count": 0, "planned_count": 0, "total": 0, "progress_pct": 0.0, "layers": [] });
        assert!(render_card("sprint-progress", &d).is_some());
        assert!(render_card("hooks-tests", &d).is_some());
        assert!(render_card("omni", &d).is_some());
        assert!(render_card("galaxy-backdrop", &d).is_some());
        assert!(render_card("starfield", &d).is_some());
        assert!(render_card("rss-ticker", &d).is_some());
        assert!(render_card("gpu-mode", &d).is_some());
        assert!(render_card("power-menu", &d).is_some());
        assert!(render_card("panel-dock", &d).is_some());
        assert!(render_card("fullscreen", &d).is_some());
        assert!(render_card("node-search", &d).is_some());
        assert!(render_card("mcp", &d).is_some());
        assert!(render_card("settings", &d).is_some());
        assert!(render_card("telegram", &d).is_some());
        assert!(render_card("tickets", &d).is_some());
        assert!(render_card("products", &d).is_some());
        assert!(render_card("fingerprints", &d).is_some());
        assert!(render_card("about", &d).is_some());
        assert!(render_card("keep-live", &d).is_some());
        assert!(render_card("vdc", &d).is_some());
        assert!(render_card("wgpu-cluster", &d).is_some());
        assert!(render_card("sysmon", &d).is_some());
        assert!(render_card("mds", &d).is_some());
        assert!(render_card("rust-intel", &d).is_some());
        assert!(render_card("nope", &d).is_none());
        assert_eq!(CARD_NAMES.len(), 48);
        assert!(CARD_NAMES.contains(&"about"));
        assert!(CARD_NAMES.contains(&"ranks"));
        let chrome = chrome_controls_stylesheet();
        assert!(chrome.contains("scrollbar-width"), "{chrome}");
        assert!(chrome.contains(".set-form"), "{chrome}");
        assert!(chrome.contains(".about-hero"), "{chrome}");
        assert!(chrome.contains("#gsvTip"), "{chrome}");
        assert!(render_card("usage", &d).is_some());
        assert!(render_card("sw", &d).is_some());
        assert!(render_card("watchdog", &d).is_some());
        assert!(render_card("health", &d).is_some());
        assert!(render_card("ide", &d).is_some());
        assert!(render_card("vision", &d).is_some());
        assert!(render_card("preview", &d).is_some());
        assert!(render_card("terminal", &d).is_some());
        assert!(render_card("sprint-focus", &d).is_some());
        let mcp = render_mcp(&serde_json::json!({
            "ok": true,
            "name": "gsv_mcp_openbot",
            "protocol": "2025-03-26",
            "stdio": "gsv-mcp",
            "stdio_live": "target/live/gsv-mcp.exe",
            "http": "/mcp",
            "http_url": "http://127.0.0.1:9999/mcp",
            "version": "0.159.0",
            "crate_version": "0.161.0",
            "version_lag": true,
            "sandbox": "S:/rust/GSV",
            "tool_count": 2,
            "tools": ["gsv_health", "gsv_update"],
            "resource_count": 1,
            "resources": ["gsv://vision/manifest"],
            "prompt_count": 1,
            "prompts": ["gsv_status"],
            "logging": true,
            "completions": true,
            "subscribe": true,
            "subscription_count": 2,
            "sse": true,
            "streamable": true,
            "sessions": true,
            "session_count": 3,
            "log_level": "info",
            "tools_list_changed": true,
            "catalog_notify": true,
            "listed_tool_count": 0,
            "catalog_stale": true,
            "catalog_hint": "restart Cursor — agent refresh does not re-list tools"
        }));
        assert!(mcp.contains("gsv_mcp_openbot"), "{mcp}");
        assert!(mcp.contains("tools 2"), "{mcp}");
        assert!(mcp.contains("resources 1"), "{mcp}");
        assert!(mcp.contains("prompts 1"), "{mcp}");
        assert!(mcp.contains("logging <kbd>info</kbd>"), "{mcp}");
        assert!(mcp.contains("completions"), "{mcp}");
        assert!(mcp.contains("subscribe <kbd>2</kbd>"), "{mcp}");
        assert!(mcp.contains(" · sse"), "{mcp}");
        assert!(mcp.contains("listChanged"), "{mcp}");
        assert!(mcp.contains("catalogNotify"), "{mcp}");
        assert!(mcp.contains("listed <kbd>0</kbd>/<kbd>2</kbd>"), "{mcp}");
        assert!(mcp.contains("restart Cursor"), "{mcp}");
        assert!(mcp.contains("class='set-banner'"), "{mcp}");
        assert!(mcp.contains("sessions <kbd>3</kbd>"), "{mcp}");
        assert!(mcp.contains("<kbd>gsv_health</kbd>"), "{mcp}");
        assert!(mcp.contains("<kbd>gsv://vision/manifest</kbd>"), "{mcp}");
        assert!(mcp.contains("<kbd>gsv_status</kbd>"), "{mcp}");
        assert!(mcp.contains("stdio <kbd>gsv-mcp</kbd>"), "{mcp}");
        assert!(
            mcp.contains("live <kbd>target/live/gsv-mcp.exe</kbd>"),
            "{mcp}"
        );
        assert!(mcp.contains("ver <kbd>0.159.0</kbd>"), "{mcp}");
        assert!(mcp.contains("crate <kbd>0.161.0</kbd>"), "{mcp}");
        assert!(mcp.contains("lag"), "{mcp}");
        assert!(
            mcp.contains("url <kbd>http://127.0.0.1:9999/mcp</kbd>"),
            "{mcp}"
        );
        assert!(mcp.contains("sandbox <kbd>S:/rust/GSV</kbd>"), "{mcp}");
        let mcp_listed = render_mcp(&serde_json::json!({
            "ok": true,
            "name": "gsv_mcp_openbot",
            "tool_count": 55,
            "listed_tool_count": 55,
            "catalog_notify": true,
            "catalog_stale": false
        }));
        assert!(
            mcp_listed.contains("listed <kbd>55</kbd>/<kbd>55</kbd>"),
            "{mcp_listed}"
        );
        assert!(!mcp_listed.contains("restart Cursor"), "{mcp_listed}");
        assert!(render_mcp(&serde_json::json!({ "ok": false, "error": "down" })).contains("down"));
        assert!(render_mcp(&serde_json::json!({})).contains("mcp — no data"));
        let settings = render_settings(&serde_json::json!({
            "ok": true,
            "token_set": false,
            "source": "none",
            "godfather": { "channel_id": "", "allowed_user_ids": [] },
            "workflows": { "enabled": [] },
            "jail": { "id": "local" },
            "tickets": { "squad_cap": 50, "member_count": 0, "chat_kind": "channel", "bot_slot_cap": 50 }
        }));
        assert!(settings.contains("settings — no data"), "{settings}");
        assert!(
            settings.contains("data-action='settings-save'"),
            "{settings}"
        );
        assert!(settings.contains("class='set-form'"), "{settings}");
        assert!(settings.contains("name='setWf'"), "{settings}");
        assert!(settings.contains("id='setMode'"), "{settings}");
        assert!(settings.contains("id='setRole'"), "{settings}");
        assert!(settings.contains("id='setPoll'"), "{settings}");
        assert!(settings.contains("id='setLease'"), "{settings}");
        assert!(
            settings.contains("id='setSquadCap' type='number' min='0' value='0'"),
            "{settings}"
        );
        assert!(!settings.contains("bot_token"), "{settings}");
        assert!(render_settings(&serde_json::json!({ "ok": false, "error": "io" })).contains("io"));
        let telegram = render_telegram(&serde_json::json!({
            "ok": true,
            "token_set": false,
            "channel_id": "",
            "polling": false,
            "dry_run": true
        }));
        assert!(telegram.contains("telegram — no data"), "{telegram}");
        assert!(!telegram.contains("bot_token"), "{telegram}");
        let tg_ok = render_telegram(&serde_json::json!({
            "ok": true,
            "token_set": true,
            "channel_id": "-100",
            "polling": false,
            "dry_run": true,
            "last_ticket_id": "t-174",
            "member_count": 3
        }));
        assert!(tg_ok.contains("t-174"), "{tg_ok}");
        assert!(tg_ok.contains("<kbd>3</kbd>"), "{tg_ok}");
        assert!(tg_ok.contains("class='tg-head'"), "{tg_ok}");
        assert!(tg_ok.contains("data-action='telegram-poll'"), "{tg_ok}");
        assert!(tg_ok.contains("gsv_telegram_decode"), "{tg_ok}");
        assert!(
            tg_ok.contains("inbound poll loop is the automation"),
            "{tg_ok}"
        );
        let tg_sig = render_telegram(&serde_json::json!({
            "ok": true,
            "token_set": true,
            "channel_id": "-100",
            "last_hint": "claim-next",
            "last_next": "PH-S2459",
            "last_body": "solo done Session: close"
        }));
        assert!(tg_sig.contains("claim-next"), "{tg_sig}");
        assert!(tg_sig.contains("PH-S2459"), "{tg_sig}");
        assert!(tg_sig.contains("solo done Session: close"), "{tg_sig}");
        assert!(render_telegram(&serde_json::json!({ "ok": false, "error": "io" })).contains("io"));
        let tickets = render_tickets(&serde_json::json!({ "ok": true, "tickets": [] }));
        assert!(tickets.contains("tickets — no data"), "{tickets}");
        assert!(tickets.contains("open tickets are the board"), "{tickets}");
        assert!(!tickets.contains("session lines"), "{tickets}");
        assert!(tickets.contains("data-action='tickets-hook'"), "{tickets}");
        assert!(tickets.contains("data-hook-source='github'"), "{tickets}");
        assert!(tickets.contains("data-action='tickets-bench'"), "{tickets}");
        assert!(tickets.contains("data-action='tickets-next'"), "{tickets}");
        assert!(tickets.contains("jail"), "{tickets}");
        assert!(tickets.contains("kind:claim"), "{tickets}");
        let claimed_row = render_tickets(&serde_json::json!({
            "ok": true,
            "tickets": [{ "id": "t-1", "title": "Fed", "status": "in_progress", "claimed_jail": "alice-gsv", "lease_until": 1 }]
        }));
        assert!(claimed_row.contains("alice-gsv"), "{claimed_row}");
        let next_row = render_tickets(&serde_json::json!({
            "ok": true,
            "tickets": [],
            "next": { "hint": "claim-next", "tool": "gsv_tickets_claim", "title": "PH-S2469", "ticket_id": "t-1" }
        }));
        assert!(next_row.contains("claim-next"), "{next_row}");
        assert!(next_row.contains("gsv_tickets_claim"), "{next_row}");
        assert!(
            tickets.contains("data-action='tickets-create'"),
            "{tickets}"
        );
        assert!(render_tickets(&serde_json::json!({ "ok": false, "error": "io" })).contains("io"));
    }

    #[test]
    fn render_omni_renders_summary_recommended_providers_models() {
        let d = serde_json::json!({
            "providers": [
                { "id": "openai", "name": "OpenAI", "enabled": true, "key_set": true, "base_url": "https://api.openai.com/v1" },
                { "id": "free-h", "name": "Free Host", "enabled": false, "key_set": false, "base_url": "" }
            ],
            "models": [
                { "id": "gpt-5.2", "provider": "openai", "context_window": 400000, "max_output": 128000, "free": false, "recommended": true }
            ],
            "recommended": [
                { "id": "gpt-5.2", "provider": "openai" }
            ],
            "routing": { "default_provider": "openai", "auto": true }
        });
        let html = render_omni(&d);
        assert!(html.contains("providers 2 · models 1"));
        assert!(html.contains("default <kbd>openai</kbd>"));
        assert!(html.contains("recommended: <kbd>gpt-5.2</kbd>"));
        assert!(html.contains("Providers (2)"));
        assert!(html.contains("Models (1)"));
        assert!(html.contains("400,000"));
        assert!(html.contains("128,000"));
        assert!(html.contains("<span class='ok'>★</span>"));
        assert!(html.contains("<span class='err'>off</span>"));
        assert!(html.contains("no key"));
    }

    #[test]
    fn render_omni_warns_when_selected_is_not_gsv() {
        let d = serde_json::json!({
            "providers": [
                { "id": "openai", "name": "OpenAI", "enabled": true, "key_set": true, "base_url": "https://api.openai.com/v1" }
            ],
            "models": [],
            "recommended": [],
            "routing": { "default_provider": "openai", "auto": true },
            "account_product": "gsv",
            "selected_product": "omniroute"
        });
        let html = render_omni(&d);
        assert!(html.contains("omniroute"), "{html}");
        assert!(html.contains("gsv"), "{html}");
        assert!(
            html.contains("class='err'") || html.contains("class='warn'"),
            "{html}"
        );
    }

    #[test]
    fn render_omni_empty_state_marks_unavailable() {
        let d = serde_json::json!({
            "providers": [], "models": [], "recommended": [],
            "routing": { "default_provider": "", "auto": false }
        });
        let html = render_omni(&d);
        assert!(html.contains("providers 0 · models 0"));
        assert!(html.contains("omni unavailable"));
    }

    #[test]
    fn layout_assigns_each_dashboard_card_once() {
        let ids = layout_card_ids();
        let mut seen = std::collections::BTreeSet::new();
        for id in &ids {
            assert!(seen.insert(*id), "duplicate layout card {id}");
        }
        for chrome in CHROME_CARDS {
            assert!(
                !seen.contains(chrome),
                "chrome card {chrome} must not be in UI_GROUPS"
            );
        }
        for name in CARD_NAMES {
            if CHROME_CARDS.contains(&name) {
                continue;
            }
            assert!(
                seen.contains(name),
                "functional card {name} missing from UI_GROUPS"
            );
        }
        for id in &ids {
            assert!(
                CARD_NAMES.contains(id),
                "layout card {id} missing from CARD_NAMES"
            );
        }
        let html = render_nav(DEFAULT_GROUP);
        assert!(html.contains("data-group='sprint'"));
        assert!(html.contains("data-card-jump='sprint-queue'"));
        assert!(html.contains("class='nav-tab active'"));
        assert!(
            !html.contains("<nav"),
            "inner HTML only — #shellNav already wraps"
        );
        let wire = layout_wire();
        assert_eq!(wire["ok"], true);
        assert_eq!(wire["default_group"], DEFAULT_GROUP);
        assert_eq!(wire["groups"].as_array().map(|a| a.len()), Some(4));
        let chrome = wire["chrome"].as_array().expect("chrome");
        assert_eq!(chrome.len(), CHROME_CARDS.len());
        assert_eq!(chrome[0], "galaxy-backdrop");
        assert_eq!(chrome[chrome.len() - 1], "node-search");
        let nav_html = wire["html"].as_str().expect("html");
        assert!(nav_html.contains("data-card-jump='about'"), "{nav_html}");
        assert!(nav_html.contains("data-tip="), "{nav_html}");
        assert!(nav_html.contains("class='ico'"), "{nav_html}");
        let cards = wire["cards"].as_array().expect("cards");
        assert!(
            cards.iter().any(|c| c["id"] == "about"),
            "layout cards include about"
        );
        assert!(nav_html.contains("data-group='ops'"), "{nav_html}");
        let header = wire["header"].as_str().expect("header");
        assert!(header.contains("data-action='about-jump'"), "{header}");
        assert!(header.contains("data-action='gpu-cycle'"), "{header}");
        assert!(header.contains("data-action='power-toggle'"), "{header}");
        assert!(header.contains("id='powerMenu'"), "{header}");
        assert!(
            !header.contains("<header"),
            "inner HTML only — #headerActions already wraps"
        );
    }

    #[test]
    fn render_header_and_node_search_fragments() {
        let header = render_header();
        assert!(header.contains("data-action='type-up'"), "{header}");
        assert!(header.contains("data-action='about-jump'"), "{header}");
        assert!(header.contains("data-action='resync'"), "{header}");
        assert!(header.contains("data-action='power-soft'"), "{header}");
        assert!(header.contains("aria-haspopup='true'"), "{header}");
        let empty = render_node_search(&serde_json::json!({
            "ok": true, "total_matches": 0, "results": []
        }));
        assert!(empty.contains("matches <kbd>0</kbd>"), "{empty}");
        assert!(empty.contains("<span class='dim'>—</span>"), "{empty}");
        let map = render_vision_map(&serde_json::json!({
            "ok": true,
            "revision": 1,
            "nodes_count": 2,
            "edges_count": 1,
            "layers": [{"id":"L0","name":"Concept","node_count":1,"edges_from":0}],
            "edge_kinds": [{"kind":"implements","count":1}]
        }));
        assert!(map.contains("Static layer poster"), "{map}");
        assert!(map.contains("static galaxy poster"), "{map}");
        let html = render_node_search(&serde_json::json!({
            "ok": true,
            "total_matches": 2,
            "layer": "L0",
            "results": [{
                "id": "galaxy_grid",
                "label": "Galaxy",
                "layer": "L0",
                "links_out": 3,
                "links_in": 1
            }]
        }));
        assert!(
            html.contains("matches <kbd>2</kbd> · shown 1 · layer <kbd>L0</kbd>"),
            "{html}"
        );
        assert!(html.contains("<kbd>galaxy_grid</kbd>"), "{html}");
        assert!(html.contains("data-open-node='galaxy_grid'"), "{html}");
        assert!(html.contains("<th>id</th>"), "{html}");
    }

    #[test]
    fn chrome_renderers_error_empty_and_rss_items() {
        let err = serde_json::json!({ "ok": false, "error": "stand-error" });
        for name in CHROME_CARDS {
            let html = render_card(name, &err).expect(name);
            assert!(
                html.contains("<span class='err'>stand-error</span>"),
                "{name} error: {html}"
            );
        }
        assert!(
            render_rss_ticker(&serde_json::json!({ "ok": true, "items": [] }))
                .contains("rss ticker — no data")
        );
        let rss = render_rss_ticker(&serde_json::json!({
            "ok": true,
            "items": [{ "id": "PH-S1939", "title": "chrome", "status": "open" }]
        }));
        assert!(rss.contains("rss-ticker-item open"), "{rss}");
        assert!(rss.contains("<strong>PH-S1939</strong>"), "{rss}");
        assert_eq!(
            rss.matches("rss-ticker-item").count(),
            2,
            "marquee duplicates items: {rss}"
        );
        let stars = render_starfield(&serde_json::json!({
            "ok": true, "eco": 48, "fx": 160, "ms": 96, "default": "FX"
        }));
        assert!(stars.contains("Eco <span class='ok'>48</span>"), "{stars}");
        assert!(stars.contains("default <kbd>FX</kbd>"), "{stars}");
        assert!(
            render_starfield(&serde_json::json!({ "ok": true })).contains("starfield — no data")
        );
        let gpu = render_gpu_mode(&chrome_gpu_wire());
        assert!(gpu.contains("gpu mode <span class='ok'>fx</span>"), "{gpu}");
        assert!(gpu.contains("eco/fx/ms"), "{gpu}");
        let power = render_power_menu(&chrome_power_wire());
        assert!(power.contains("Soft sync Vision"), "{power}");
        assert!(render_panel_dock(&chrome_dock_wire()).contains("panel dock — no data"));
        assert!(render_fullscreen(&chrome_fullscreen_wire()).contains("off"));
        let galaxy = render_galaxy_backdrop(&serde_json::json!({
            "ok": true, "mode": "dark", "src": "/api/vision/galaxy.svg", "opacity": "0.15"
        }));
        assert!(galaxy.contains("galaxy.svg"), "{galaxy}");
        assert!(
            render_galaxy_backdrop(&serde_json::json!({ "ok": true, "src": "" }))
                .contains("galaxy backdrop — no data")
        );
    }

    #[test]
    fn render_health_and_ide_error_and_empty() {
        let err = serde_json::json!({ "ok": false, "error": "stand-error" });
        assert!(render_health(&err).contains("<span class='err'>stand-error</span>"));
        assert!(render_ide(&err).contains("<span class='err'>stand-error</span>"));
        assert!(render_vision(&err).contains("<span class='err'>stand-error</span>"));
        let empty_ide = render_ide(&serde_json::json!({ "sessions": [], "preview": [] }));
        assert!(empty_ide.contains("ide sessions — no data"), "{empty_ide}");
        let empty_doc = render_doc_preview(&serde_json::json!({ "ok": true, "node": {} }));
        assert!(empty_doc.contains("doc preview — no data"), "{empty_doc}");
    }
}
