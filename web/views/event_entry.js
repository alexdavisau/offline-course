// The event landing (#/event/<id>, and #/event/<id>/t/<team> from a table
// card's QR code), after sign-in: where the person stands in the event.
// Not on its list; at their table (the card's table never overrides the
// seating); waiting to be seated; or, in a self-select event, the table
// list with the card's table preselected, and "Change table" until play
// starts. It follows the member status app.js polls and redraws only when
// what it shows changes, so a choice being made is never lost to a poll.
// Every name is set as text.

import * as api from "../api.js";
import { h, errorBox } from "../ui.js";
import { liveEvent, memberLeaderboardHref } from "./event_bar.js";
import { testBadge } from "./facilitator_events.js";

export const NOT_ON_LIST = "You're not on this event's list. Ask the facilitator to add you.";
export const WAIT_TO_BE_SEATED = "The facilitator will seat you shortly.";
export const LOBBY_LINE = "The facilitator will start the case shortly.";
export const EVENT_ENDED = "This event ended.";
/** A closed test event (Plan 2d.1): it has no results to show. */
export const TEST_ENDED = "This test event has finished. Results stay hidden for a test event.";

export const seatedText = (team) => `You're at ${team.name}.`;

/** The Join button's label for the chosen table. */
export function joinLabel(tables, selected) {
  const t = tables.find((x) => x.id === selected);
  return t ? `Join ${t.name}` : "Join a table";
}

/**
 * What the landing shows for `status` on event `eventId`, opened from the
 * card of table `cardTeam` (or null). `changing`: the member asked to
 * change table.
 */
export function landingState(status, eventId, cardTeam, changing = false) {
  const ev = status && status.event;
  if (!ev || ev.id !== eventId) return { kind: "not-member", text: NOT_ON_LIST };
  if (ev.state === "closed") {
    if (ev.test) return { kind: "ended", title: ev.title, leaderboard: false, text: TEST_ENDED };
    return { kind: "ended", title: ev.title, leaderboard: !!status.leaderboard_visible, text: status.notice || `${ev.title} has finished.` };
  }
  const tables = status.tables || [];
  const canChoose = !!status.can_choose_team;
  const team = status.team;
  if (canChoose && (!team || changing)) {
    const has = (id) => !!id && tables.some((t) => t.id === id);
    const selected = team && changing ? team.id : has(cardTeam) ? cardTeam : null;
    return { kind: "pick", tables, selected, current: team ? team.id : null };
  }
  if (!team) return { kind: "waiting", text: WAIT_TO_BE_SEATED };
  return {
    kind: "seated",
    text: seatedText(team),
    lobby: ev.state === "lobby",
    members: team.members || [],
    canChange: canChoose,
    module: ev.state !== "lobby" && ev.module_id ? `#/m/${encodeURIComponent(ev.module_id)}` : null,
    leaderboard: status.leaderboard_visible ? memberLeaderboardHref(ev.id) : null,
  };
}

// ---------- the event link, kept through an invite (P31) ----------

const LINK_KEY = "offline-course.event-link";
const LINK_TTL_MS = 24 * 3600 * 1000;

/** `hash` when it is an event landing link, else null. */
export function eventLinkOf(hash) {
  const parts = String(hash || "").replace(/^#/, "").split("/").filter(Boolean);
  if (parts[0] !== "event" || parts[1] === "leaderboard") return null;
  if (parts.length === 2 || (parts.length === 4 && parts[2] === "t")) return hash;
  return null;
}

/** Keeps the event link opened while signed out: an invite redeemed next
 * lands on `#/`, and comes here instead. */
export function rememberEventLink(storage, hash, now = Date.now()) {
  try {
    storage.setItem(LINK_KEY, JSON.stringify({ hash, at: now }));
  } catch {
    // No storage (private mode): the invite lands on the library.
  }
}

/** The remembered event link, once, if it is under a day old. */
export function takeEventLink(storage, now = Date.now()) {
  try {
    const raw = storage.getItem(LINK_KEY);
    storage.removeItem(LINK_KEY);
    const v = raw && JSON.parse(raw);
    return v && eventLinkOf(v.hash) && now - v.at < LINK_TTL_MS ? v.hash : null;
  } catch {
    return null;
  }
}

/** Drops a remembered link (the landing opened signed in). */
export function forgetEventLink(storage) {
  try {
    storage.removeItem(LINK_KEY);
  } catch {
    // Nothing kept.
  }
}

// ---------- the screen ----------

export async function eventEntryView({ id, team: cardTeam }, ctx) {
  let status = null;
  let problem = null;
  try {
    status = await api.eventStatus();
  } catch (e) {
    if (e.status === 401) throw e;
    problem = e;
  }
  if (!ctx.live()) return null;

  const title = h("h1", {}, "Your event");
  // A test event says so (Plan 2d.1).
  const badge = h("p", { class: "entry-test", hidden: true }, testBadge(), " Test event: results stay hidden.");
  const body = h("div", { class: "entry-body" });
  const msg = h("p", { class: "entry-msg", role: "status" });
  let changing = false;
  let shownKey = null;
  let picked = null; // the table chosen in the picker, kept across polls
  let joining = false; // a Join is in flight
  let lastState = status && status.event ? status.event.state : null;

  // Swaps in the screen's parts, skipping the ones not shown.
  const show = (...parts) => body.replaceChildren(...parts.filter(Boolean));
  const keepTable = () => {
    changing = false;
    picked = null;
    draw();
  };

  function draw(force = false) {
    if (problem) {
      const key = `problem:${problem.message}`;
      if (key === shownKey && !force) return;
      shownKey = key;
      body.replaceChildren(errorBox(problem));
      return;
    }
    const s = landingState(status, id, cardTeam, changing);
    const key = JSON.stringify(s);
    if (key === shownKey && !force) return;
    shownKey = key;
    if (status && status.event && status.event.id === id) title.textContent = status.event.title;
    badge.hidden = !(status && status.event && status.event.id === id && status.event.test);
    if (s.kind === "not-member" || s.kind === "waiting") {
      body.replaceChildren(h("p", { class: "entry-lead" }, s.text));
      return;
    }
    if (s.kind === "ended") {
      show(
        h("p", { class: "entry-lead" }, s.text),
        s.leaderboard ? h("p", {}, h("a", { class: "button primary", href: memberLeaderboardHref(id) }, "See the final leaderboard")) : null,
        h("p", {}, h("a", { href: "#/" }, "Back to your library")),
      );
      return;
    }
    if (s.kind === "seated") {
      const others = s.members.length ? h("p", { class: "meta entry-members" }, `At this table: ${s.members.join(", ")}`) : null;
      show(
        h("p", { class: "entry-lead" }, s.text, s.lobby ? ` ${LOBBY_LINE}` : ""),
        others,
        s.module ? h("p", {}, h("a", { class: "button primary", href: s.module }, "Open the case")) : null,
        s.leaderboard ? h("p", {}, h("a", { href: s.leaderboard }, "Leaderboard")) : null,
        s.canChange
          ? h(
              "p",
              {},
              h(
                "button",
                {
                  type: "button",
                  class: "text-button",
                  onclick: () => {
                    changing = true;
                    picked = null;
                    draw();
                  },
                },
                "Change table",
              ),
            )
          : null,
      );
      return;
    }
    // The picker: one radio per table; the choice survives a redraw.
    if (picked === null || !s.tables.some((t) => t.id === picked)) picked = s.selected;
    const join = h("button", { type: "submit", class: "primary" });
    const label = () => {
      join.textContent = joining ? "Joining…" : joinLabel(s.tables, picked);
      join.disabled = joining || !picked || picked === s.current;
    };
    const list = h(
      "div",
      { class: "table-picker", role: "radiogroup", "aria-label": "Tables" },
      s.tables.map((t) =>
        h(
          "label",
          { class: "table-choice" },
          h("input", {
            type: "radio",
            name: "table",
            value: t.id,
            checked: t.id === picked,
            onchange: () => {
              picked = t.id;
              label();
            },
          }),
          h("span", {}, t.name),
        ),
      ),
    );
    label();
    const form = h(
      "form",
      {
        class: "entry-pick",
        onsubmit: async (ev) => {
          ev.preventDefault();
          if (joining || !picked) return; // a double tap joins once
          joining = true;
          label();
          msg.textContent = "";
          try {
            status = await api.chooseTeam(picked);
            if (!ctx.live()) return;
            changing = false;
            picked = null;
          } catch (e) {
            if (ctx.live()) msg.textContent = e.message;
          } finally {
            joining = false;
            if (ctx.live()) draw(true);
          }
        },
      },
      h("p", { class: "entry-lead" }, "Pick your table."),
      list,
      h("div", { class: "entry-actions" }, join, s.current ? h("button", { type: "button", class: "text-button", onclick: keepTable }, "Keep my table") : null),
    );
    body.replaceChildren(form);
  }

  // Follows the status app.js polls; only a change redraws.
  ctx.onEventStatus((fresh, err) => {
    if (err) {
      if (err.status === 409) problem = err;
      draw();
      return;
    }
    problem = null;
    status = fresh;
    const ev = liveEvent(fresh);
    const now = fresh && fresh.event ? fresh.event.state : null;
    // The case starts: a seated member goes straight to it.
    if (ev && ev.id === id && lastState === "lobby" && now === "running" && fresh.team && ev.module_id) {
      location.hash = `#/m/${encodeURIComponent(ev.module_id)}`;
      return;
    }
    lastState = now;
    if (!joining) draw();
  });

  draw();
  return h("section", { class: "page narrow event-entry" }, h("p", { class: "eyebrow" }, "Event"), title, badge, body, msg);
}
