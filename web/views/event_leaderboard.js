// The projector leaderboard (#/event/leaderboard/<id>): ranks and totals in
// large type, refreshed every 5 s while the tab is shown. A facilitator
// sees any event's board, in any state; a member sees their own event's
// from the reveal on (the server says when), never a test event's (Plan
// 2d.1: "Test event — results hidden"). Every name is set as text.

import * as api from "../api.js";
import { h } from "../ui.js";
import { bonusModeText, eventHref, statePill, testBadge } from "./facilitator_events.js";

export const REFRESH_MS = 5000;

/** Rows by rank (tied tables share one), then by name. */
export function rankedRows(rows) {
  return [...rows].sort((a, b) => a.rank - b.rank || a.name.localeCompare(b.name));
}

/** What a non-facilitator sees for a test event's board. */
export const TEST_HIDDEN = "Test event — results hidden";

/** Whether a member's `status` says event `id` is a test event. */
export function hiddenForTest(status, id) {
  return !!(status && status.event && status.event.id === id && status.event.test);
}

export async function eventLeaderboardView({ id }, ctx) {
  const facilitator = Array.isArray(ctx.me && ctx.me.roles) && ctx.me.roles.includes("facilitator");
  if (!facilitator) {
    let status = null;
    try {
      status = await api.eventStatus();
    } catch (e) {
      if (e.status === 401) throw e;
    }
    if (hiddenForTest(status, id)) {
      return h(
        "section",
        { class: "page leaderboard-page" },
        h("div", { class: "lb-head" }, h("h1", {}, status.event.title), testBadge(), statePill(status.event.state)),
        h("p", { class: "lb-msg lb-hidden", role: "status" }, TEST_HIDDEN),
      );
    }
  }
  const fetchBoard = async () => {
    if (facilitator) return api.facilitatorLeaderboard(id);
    const b = await api.memberLeaderboard();
    if (b.event.id !== id) throw new Error("This isn't your event's leaderboard.");
    return b;
  };

  const title = h("h1", {}, "Leaderboard");
  const pill = h("span", {});
  const badge = h("span", { hidden: true }, testBadge());
  const bonus = h("p", { class: "meta lb-bonus" });
  const list = h("ol", { class: "lb-list", "aria-label": "Tables by rank" });
  const msg = h("p", { class: "lb-msg", role: "status" });
  let alive = true;
  let timer = null;

  function draw(b) {
    title.textContent = b.event.title;
    pill.replaceChildren(statePill(b.event.state));
    // A test event's board, on the facilitator's projector, says so.
    badge.hidden = !b.event.test;
    bonus.textContent = bonusModeText(b.bonus_mode) || "";
    msg.textContent = "";
    list.replaceChildren(
      ...rankedRows(b.rows).map((r) =>
        h("li", { class: `lb-row${r.rank <= 3 ? ` lb-top lb-${r.rank}` : ""}` }, h("span", { class: "lb-rank" }, String(r.rank)), h("span", { class: "lb-name" }, r.name), h("span", { class: "lb-total" }, String(r.total))),
      ),
    );
  }

  // One refresh loop: a reply from an older refresh (the tab hidden and
  // shown while it was out) neither draws nor schedules another.
  let seq = 0;
  async function refresh() {
    clearTimeout(timer);
    timer = null;
    if (!alive || document.hidden) return;
    const mine = ++seq;
    try {
      const b = await fetchBoard();
      if (!alive || mine !== seq) return;
      draw(b);
    } catch (e) {
      if (!alive || mine !== seq || e.status === 401) return;
      // Keep the last board; say why it isn't moving.
      msg.textContent = e.status === 0 ? "Reconnecting…" : e.message;
    }
    if (alive && !document.hidden && mine === seq) timer = setTimeout(refresh, REFRESH_MS);
  }
  const onVisibility = () => (document.hidden ? clearTimeout(timer) : refresh());
  document.addEventListener("visibilitychange", onVisibility);
  ctx.onLeave(() => {
    alive = false;
    clearTimeout(timer);
    document.removeEventListener("visibilitychange", onVisibility);
  });
  await refresh();

  return h(
    "section",
    { class: "page leaderboard-page" },
    facilitator ? h("p", { class: "crumbs" }, h("a", { href: eventHref(id) }, "Back to the board")) : null,
    h("div", { class: "lb-head" }, title, badge, pill),
    bonus,
    msg,
    list,
  );
}
