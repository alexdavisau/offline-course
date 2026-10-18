// The offline fallback screen (local app, design §3.4): while a paired
// profile's server can't be reached, the library says so above the
// modules on this computer, with how many changes are waiting to go up.
// It polls the sync status while the library is shown, so the banner
// appears, counts and clears without a reload. Unpaired, or in the
// server role, it shows nothing and asks nothing.

import * as api from "../api.js";
import { h } from "../ui.js";

/** How often the library re-reads the sync status. */
const POLL_MS = 4000;

function changes(n) {
  if (!n) return "Changes you make will sync when the server is back.";
  return `${n} change${n === 1 ? "" : "s"} will sync when the server is back.`;
}

/**
 * The banner for the library, and a watcher behind it. `onState(offline)`
 * runs when the profile goes offline or comes back, so the library can
 * hide or show the server's cards. Returns the banner (hidden when online)
 * and the first status read, or null where sync doesn't apply.
 */
export async function offlineBanner(ctx, onState) {
  if (ctx.me && ctx.me.role === "server") return null;
  let s;
  try {
    s = await api.syncStatus();
  } catch {
    return null; // the library still works without the sync status
  }
  if (s.state === "unpaired") return null;

  const text = h("span", { class: "offline-text" });
  const msg = h("span", { class: "offline-msg", role: "status", "aria-live": "polite" });
  const retry = h(
    "button",
    {
      type: "button",
      class: "outline",
      onclick: async () => {
        retry.disabled = true;
        msg.textContent = "Trying…";
        try {
          show(await api.syncNow());
          msg.textContent = "";
        } catch (e) {
          msg.textContent = e.message;
        }
        retry.disabled = false;
      },
    },
    "Try now",
  );
  const banner = h(
    "div",
    { class: "banner offline", role: "status" },
    h("span", { class: "offline-body" }, h("strong", {}, "Offline: "), text, msg),
    retry,
  );

  let offline = null;
  function show(next) {
    const now = next.state === "offline";
    text.textContent = `showing the modules on this computer. ${changes(next.queued)}`;
    banner.hidden = !now;
    if (offline !== null && now !== offline) onState(now);
    offline = now;
  }
  show(s);

  let timer = null;
  const tick = async () => {
    timer = null;
    try {
      const next = await api.syncStatus();
      if (!ctx.live()) return;
      if (next.state === "unpaired") {
        banner.hidden = true;
        if (offline) onState(false);
        return; // unpaired meanwhile: Phase 1's library, no more polling
      }
      show(next);
    } catch {
      // The app itself is unreachable; try again next time.
    }
    if (ctx.live()) timer = setTimeout(tick, POLL_MS);
  };
  timer = setTimeout(tick, POLL_MS);
  ctx.onLeave(() => timer && clearTimeout(timer));
  return { banner, offline: s.state === "offline" };
}
