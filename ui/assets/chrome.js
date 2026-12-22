// Client-only Galaxy chrome (GSV-UI-4 option A).
//
// Everything data-driven moved to Topcoat shards; this file keeps the parts
// that are inherently browser state: text size, tooltips, card
// collapse/dock/fullscreen, the toast/offline badge and the SSE link status.
// Every hook is guarded, so the file is inert on pages that do not render the
// matching ids yet. Group switching, GPU mode, power actions, ticket actions
// and card refresh are server shards and are intentionally not duplicated
// here; group persistence and the SSE "ready" resync return with the flip
// wiring.
"use strict";
(() => {
  const $ = (id) => document.getElementById(id);
  const toast = (msg) => {
    const t = $("toast");
    if (!t) return;
    t.textContent = msg;
    t.style.display = "block";
    setTimeout(() => {
      t.style.display = "none";
    }, 4000);
  };
  let offline = false;
  const setOffline = (v) => {
    offline = v;
    const el = $("status");
    if (!el) return;
    el.textContent = v ? "offline" : "online";
    el.className = "badge " + (v ? "offline" : "online");
  };

  // --- UI error box -------------------------------------------------------
  function reportUiError(p) {
    try {
      const b = new Blob([JSON.stringify(p)], { type: "application/json" });
      if (navigator.sendBeacon) {
        navigator.sendBeacon("api/ui/error", b);
      } else {
        fetch("api/ui/error", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(p),
        }).catch(() => {});
      }
    } catch (e) {}
  }
  window.addEventListener("error", (e) => {
    if (String(e.message || "").indexOf("ResizeObserver loop") >= 0) return;
    reportUiError({
      message: String(e.message || e).slice(0, 400),
      source: String(e.filename || "").slice(0, 300),
      line: e.lineno || 0,
    });
  });
  window.addEventListener("unhandledrejection", (e) => {
    const m = e.reason && e.reason.message ? String(e.reason.message) : String(e.reason);
    if (m.indexOf("NetworkError") >= 0 || m.indexOf("network-error") >= 0) return;
    reportUiError({ message: ("promise:" + m).slice(0, 400), source: location.pathname, line: 0 });
  });

  // --- text size -----------------------------------------------------------
  const UI_MIN = 12;
  const UI_MAX = 18;
  const UI_DEF = 14;
  const uiSize = () => {
    try {
      const n = parseInt(localStorage.getItem("gsv.ui"), 10);
      if (n >= UI_MIN && n <= UI_MAX) return n;
    } catch (e) {}
    return UI_DEF;
  };
  function chromeBottom() {
    let b = 0;
    document.querySelectorAll("header,#rssTicker,#panelDock").forEach((el) => {
      const r = el.getBoundingClientRect();
      if (r.height > 1) b = Math.max(b, r.bottom);
    });
    return b;
  }
  function placeFullscreen() {
    document.documentElement.style.setProperty("--fs-top", Math.round(chromeBottom()) + 8 + "px");
  }
  function applyUi(n) {
    n = Math.max(UI_MIN, Math.min(UI_MAX, n | 0));
    document.documentElement.style.setProperty("--ui", n + "px");
    document.documentElement.style.fontSize = n + "px";
    const el = $("typeSize");
    if (el) el.textContent = String(n);
    try {
      localStorage.setItem("gsv.ui", String(n));
    } catch (e) {}
    placeFullscreen();
  }
  const bumpUi = (d) => applyUi(uiSize() + d);

  // --- cards: collapse / dock / fullscreen ----------------------------------
  function exitFullscreen() {
    document.querySelectorAll(".card.fullscreen").forEach((c) => {
      c.classList.remove("fullscreen");
      const b = c.querySelector("[data-action='card-fs']");
      if (b) b.textContent = "□";
    });
    document.body.classList.remove("panel-fs-active");
  }
  function syncDock() {
    const dock = $("panelDock");
    if (!dock) return;
    dock.innerHTML = "<span class='dock-title'>docked</span>";
    let n = 0;
    document.querySelectorAll(".card.collapsed").forEach((card) => {
      const id = card.getAttribute("data-card") || card.getAttribute("data-id") || "";
      const label = card.getAttribute("data-title") || id || "card";
      const chip = document.createElement("span");
      chip.className = "dock-chip";
      chip.textContent = label;
      chip.title = "Restore " + label;
      chip.setAttribute("data-tip", "Restore " + label);
      chip.onclick = () => restoreCard(card);
      dock.appendChild(chip);
      n++;
    });
    dock.classList.toggle("visible", n > 0);
    placeFullscreen();
  }
  // Boxes expand/collapse in place (legacy behaviour the owner asked to
  // restore): the header stays, the body folds, state survives reloads.
  const COLLAPSED_KEY = "gsv.boxes.collapsed";
  function collapsedSet() {
    try {
      const v = JSON.parse(localStorage.getItem(COLLAPSED_KEY) || "[]");
      return new Set(Array.isArray(v) ? v : []);
    } catch (e) {
      return new Set();
    }
  }
  function saveCollapsed(set) {
    try {
      localStorage.setItem(COLLAPSED_KEY, JSON.stringify([...set]));
    } catch (e) {}
  }
  function syncToggle(card) {
    const open = !card.classList.contains("collapsed");
    const t = card.querySelector("[data-action='box-toggle']");
    if (t) {
      t.textContent = open ? "\u25be" : "\u25b8";
      t.setAttribute("aria-expanded", String(open));
    }
    const b = card.querySelector("[data-action='card-min']");
    if (b) b.textContent = open ? "_" : "+";
  }
  function collapseCard(card) {
    exitFullscreen();
    card.classList.add("collapsed");
    const set = collapsedSet();
    set.add(card.getAttribute("data-card") || "");
    saveCollapsed(set);
    syncToggle(card);
  }
  function restoreCard(card) {
    card.classList.remove("collapsed");
    const set = collapsedSet();
    set.delete(card.getAttribute("data-card") || "");
    saveCollapsed(set);
    syncToggle(card);
  }
  function applyCollapsed() {
    const set = collapsedSet();
    document.querySelectorAll(".card[data-card]").forEach((card) => {
      card.classList.toggle("collapsed", set.has(card.getAttribute("data-card")));
      syncToggle(card);
    });
  }
  // Left-nav click anchors the site to the box: expand it, scroll to it,
  // highlight box + nav button. Cross-group jumps keep their href (the
  // shell reloads seeded with that group) and land via the hash on load.
  function jumpToBox(id, pushHash) {
    const box = document.getElementById("b-" + id);
    if (!box) return false;
    restoreCard(box);
    document.querySelectorAll(".box-active").forEach((el) => el.classList.remove("box-active"));
    document.querySelectorAll("[data-card-jump].active").forEach((el) => el.classList.remove("active"));
    box.classList.add("box-active");
    document.querySelectorAll("[data-card-jump='" + id + "']").forEach((el) => el.classList.add("active"));
    box.scrollIntoView({ behavior: "smooth", block: "start" });
    if (pushHash) history.replaceState(null, "", "#b-" + id);
    return true;
  }
  function wireCards() {
    document.querySelectorAll(".card").forEach((card) => {
      const h2 = card.querySelector("h2");
      if (!h2 || h2.querySelector(".actions")) return;
      const actions = document.createElement("span");
      actions.className = "actions";
      const minBtn = document.createElement("button");
      minBtn.textContent = "_";
      minBtn.title = "Minimize / Restore";
      minBtn.setAttribute("aria-label", "Minimize / Restore card");
      minBtn.setAttribute("data-action", "card-min");
      minBtn.onclick = (e) => {
        e.stopPropagation();
        if (card.classList.contains("collapsed")) restoreCard(card);
        else collapseCard(card);
      };
      const maxBtn = document.createElement("button");
      maxBtn.textContent = "□";
      maxBtn.title = "Fullscreen Toggle (Esc)";
      maxBtn.setAttribute("aria-label", "Fullscreen toggle card");
      maxBtn.setAttribute("data-action", "card-fs");
      maxBtn.onclick = (e) => {
        e.stopPropagation();
        const turningOn = !card.classList.contains("fullscreen");
        exitFullscreen();
        if (turningOn) {
          card.classList.remove("collapsed");
          syncDock();
          card.classList.add("fullscreen");
          maxBtn.textContent = "×";
          document.body.classList.add("panel-fs-active");
          placeFullscreen();
        }
      };
      actions.appendChild(minBtn);
      actions.appendChild(maxBtn);
      h2.appendChild(actions);
    });
  }

  // --- tooltips ------------------------------------------------------------
  function bindTips() {
    const tip = $("gsvTip");
    if (!tip) return;
    const place = (e) => {
      tip.style.left = Math.min(e.clientX + 12, innerWidth - 292) + "px";
      tip.style.top = Math.min(e.clientY + 16, innerHeight - 72) + "px";
    };
    document.addEventListener("pointerover", (e) => {
      const el = e.target.closest && e.target.closest("[data-tip],[title]");
      if (!el) {
        tip.style.display = "none";
        return;
      }
      let t = el.getAttribute("data-tip");
      if (!t && el.hasAttribute("title")) {
        t = el.getAttribute("title");
        el.setAttribute("data-tip", t);
        el.removeAttribute("title");
      }
      if (!t) {
        tip.style.display = "none";
        return;
      }
      tip.textContent = t;
      tip.style.display = "block";
      place(e);
    });
    document.addEventListener("pointermove", (e) => {
      if (tip.style.display === "block") place(e);
    });
    document.addEventListener("pointerout", (e) => {
      if (!e.relatedTarget || !e.relatedTarget.closest("[data-tip]")) tip.style.display = "none";
    });
  }

  // --- SSE link status -----------------------------------------------------
  // The old page called resync() on "ready"; the Topcoat shell re-renders per
  // action, so a hub restart only needs the badge flip (reload for a resync).
  function connectSse() {
    const es = new EventSource("events");
    es.onopen = () => setOffline(false);
    es.onerror = () => setOffline(true);
    es.addEventListener("update_available", () => {
      const b = $("updateBadge");
      if (b) b.style.display = "inline-block";
    });
  }

  function init() {
    applyUi(uiSize());
    bindTips();
    wireCards();
    connectSse();
    if (navigator.serviceWorker) {
      navigator.serviceWorker.register("/sw.js").catch(() => {});
    }
    window.addEventListener("resize", placeFullscreen);
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape") exitFullscreen();
    });
    // Text-size controls are pure client state; everything else in the
    // header is a Topcoat shard handler.
    document.addEventListener("click", (e) => {
      // Instant group-switch feedback: the Topcoat shard re-render can
      // take a while on a weak box, so the clicked tab lights up with a
      // spinner and the grid dims immediately — the owner must see the
      // click landed instead of "nothing happened" (2026-12-19).
      const tab = e.target.closest("[data-group-tab]");
      if (tab && !tab.classList.contains("active")) {
        const wanted = tab.getAttribute("data-group-tab");
        document.querySelectorAll("[data-group-tab]").forEach((t) => {
          t.classList.toggle("active", t === tab);
          t.removeAttribute("aria-busy");
        });
        tab.setAttribute("aria-busy", "true");
        document.body.classList.add("group-switching");
        const status = $("groupStatus");
        if (status) status.textContent = "loading " + wanted + "…";
        const done = () => {
          document.body.classList.remove("group-switching");
          document.querySelectorAll("[data-group-tab][aria-busy]").forEach((t) =>
            t.removeAttribute("aria-busy")
          );
        };
        if (window.MutationObserver) {
          // The Topcoat runtime morphs the shard content in place: the grid
          // element normally survives a re-render (verified 2026-12-22), so an
          // identity check ("grid !== oldGrid") never fired and the dim lasted
          // the full 30 s fallback. A mutation inside the grid (or its own
          // replacement) is the render-complete signal.
          const observer = new MutationObserver((records) => {
            const grid = $("grid");
            const activeTab = document.querySelector("[data-group-tab].active");
            if (
              !grid ||
              !activeTab ||
              activeTab.getAttribute("data-group-tab") !== wanted
            ) {
              return;
            }
            const landed = records.some((rec) => {
              if (rec.target === grid || grid.contains(rec.target)) return true;
              return Array.from(rec.addedNodes || []).some(
                (n) => n.contains && n.contains(grid)
              );
            });
            if (landed) {
              observer.disconnect();
              done();
            }
          });
          observer.observe(document.body, {
            childList: true,
            subtree: true,
            attributes: true,
            characterData: true,
          });
          setTimeout(() => {
            observer.disconnect();
            done();
          }, 30000);
        } else {
          setTimeout(done, 30000);
        }
      }
      const jump = e.target.closest("[data-card-jump]");
      if (jump && jumpToBox(jump.getAttribute("data-card-jump"), true)) {
        e.preventDefault();
        return;
      }
      const act = e.target.closest("[data-action]");
      if (!act) return;
      const a = act.getAttribute("data-action");
      if (a === "type-down") bumpUi(-1);
      else if (a === "type-up") bumpUi(1);
      else if (a === "box-toggle") {
        const card = act.closest(".card");
        if (!card) return;
        if (card.classList.contains("collapsed")) restoreCard(card);
        else collapseCard(card);
      }
    });
    applyCollapsed();
    if (location.hash.indexOf("#b-") === 0) {
      jumpToBox(location.hash.slice(3), false);
    }
    // Topcoat shard re-renders replace the grid: re-wire legacy actions and
    // re-apply the persisted collapsed set on the fresh boxes.
    const grid = $("grid");
    if (grid && window.MutationObserver) {
      new MutationObserver(() => {
        wireCards();
        applyCollapsed();
      }).observe(grid, { childList: true });
    }
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init);
  else init();

  // Marker for the contract test and for ops greps.
  document.documentElement.setAttribute("data-gsv-chrome", "on");
})();
