// The offline fallback screen (local app, design §3.4): while a paired
// profile's server can't be reached, the library says so above the
// modules on this computer, with how many changes are waiting to go up.
// It polls the sync status while the library is shown, so the banner
// appears, counts and clears without a reload. A pairing sync no longer
// uses (plain http://, state "repair") shows "Pair again" instead, with a
// link to the Sync page. Unpaired, or in the server role, it shows nothing
// and asks nothing.

import * as api from "../api.js";
import { h } from "../ui.js";

/** How often the library re-reads the sync status. */
const POLL_MS = 4000;
/** While offline, how often a poll tries the server itself ("Sync now"),
 *  so the banner clears soon after the server is back, not at the sync
 *  loop's next backoff. */
export const RETRY_MS = 30000;

/**
 * What the next poll asks: "now" (try the server, answering the status)
 * when offline and the last try was at least RETRY_MS ago, else "status".
 * `lastTry` and `now` are milliseconds.
 */
export function pollRequest(offline, lastTry, now) {
  return offline && now - lastTry >= RETRY_MS ? "now" : "status";
}

/** Which banner a sync status shows: "offline", "repair" or null. */
export function bannerKind(state) {
  return state === "offline" || state === "repair" ? state : null;
}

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
  // Inside the banner's own live region: not a second one.
  const msg = h("span", { class: "offline-msg" });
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
  const offlineBody = h("span", { class: "offline-body" }, h("strong", {}, "Offline: "), text, msg);
  const repairText = h("span", { class: "offline-text" });
  const repairBody = h("span", { class: "offline-body" }, h("strong", {}, "Pair again: "), repairText, " ", h("a", { href: "#/sync" }, "Open Sync"));
  const banner = h("div", { class: "banner offline", role: "status" }, offlineBody, repairBody, retry);

  let offline = null;
  function show(next) {
    const kind = bannerKind(next.state);
    const now = kind === "offline";
    text.textContent = `showing the modules on this computer. ${changes(next.queued)}`;
    repairText.textContent = next.error || "this pairing can't sync. Unpair, then pair again with the server's https:// address.";
    offlineBody.hidden = kind !== "offline";
    retry.hidden = kind !== "offline";
    repairBody.hidden = kind !== "repair";
    banner.hidden = kind === null;
    if (offline !== null && now !== offline) onState(now);
    offline = now;
  }
  show(s);

  let timer = null;
  let lastTry = Date.now();
  const tick = async () => {
    timer = null;
    try {
      const ask = pollRequest(offline, lastTry, Date.now());
      if (ask === "now") lastTry = Date.now();
      const next = ask === "now" ? await api.syncNow() : await api.syncStatus();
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
