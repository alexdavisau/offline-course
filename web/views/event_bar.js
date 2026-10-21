// The event bar (Plan 2d Task 9): a strip under the header for a member of
// a live event, on every screen: the event's title, their table, its state,
// the clock, and their table's score and rank once the leaderboard is
// visible (never in a test event, which shows a TEST badge instead). While the event is paused a full-screen overlay covers the page
// (the page stays underneath, so nothing typed is lost). app.js polls the
// member status and feeds both; they patch their text in place, so a poll
// that changes nothing changes nothing on screen. Every name is text.

import { h } from "../ui.js";
import { clockText, backoffMs } from "./facilitator_console.js";
import { STATE_LABELS, TEST_LABEL, TEST_TITLE } from "./facilitator_events.js";

/** A member's status poll: often enough for the pause overlay to show
 * within 5 s of the pause. */
export const MEMBER_POLL_MS = 3000;
/** Someone in no live event: a slow poll, so an event that adds them shows. */
export const IDLE_POLL_MS = 30000;

const LIVE = ["lobby", "running", "paused", "revealed"];
export const isLive = (state) => LIVE.includes(state);

/** The member's live event in a status reply, or null. */
export function liveEvent(status) {
  const ev = status && status.event;
  return ev && isLive(ev.state) ? ev : null;
}

/** 1st, 2nd, 3rd, 4th … 11th, 12th, 13th … 21st. */
export function rankText(n) {
  const tens = n % 100;
  const suffix = tens >= 11 && tens <= 13 ? "th" : { 1: "st", 2: "nd", 3: "rd" }[n % 10] || "th";
  return `${n}${suffix}`;
}

const enc = encodeURIComponent;
export const landingHref = (id) => `#/event/${enc(id)}`;
export const memberLeaderboardHref = (id) => `#/event/leaderboard/${enc(id)}`;

/** Where a member of a live event starts: the landing until they are
 * seated and the case has started, then the event's module. */
export function eventHome(status) {
  const ev = liveEvent(status);
  if (!ev) return "#/";
  if (!status.team || ev.state === "lobby" || !ev.module_id) return landingHref(ev.id);
  return `#/m/${enc(ev.module_id)}`;
}

/** Whether the member's event bar, pause overlay and redirects apply on
 * this page: everywhere but the facilitator's own pages, so a facilitator
 * seated at a table can always run the event. */
export function memberChromeOn(hash) {
  const first = String(hash || "").replace(/^#\/?/, "").split(/[/?]/)[0];
  return first !== "facilitator";
}

/** The clock in the bar: none before the start, and none once play is
 * over (the state then says "Revealed", or "Ended" after the close, in
 * place of a frozen time left); else the time left when the event has a
 * duration, or the time played. */
function clockOf(ev, elapsed) {
  if (ev.state === "lobby" || ev.state === "revealed" || ev.state === "closed") return null;
  const remaining = ev.duration_min ? ev.duration_min * 60 - elapsed : null;
  return clockText(elapsed, remaining);
}

/** What the bar shows for a status reply; null when there is no live event.
 * `elapsed` overrides the reply's (the bar ticks between polls). */
export function barModel(status, elapsed) {
  const ev = liveEvent(status);
  if (!ev) return null;
  const shown = !!status.leaderboard_visible;
  return {
    title: ev.title,
    home: eventHome(status),
    table: status.team ? status.team.name : "No table yet",
    state: STATE_LABELS[ev.state] || ev.state,
    stateKey: ev.state,
    test: !!ev.test,
    clock: clockOf(ev, elapsed ?? ev.elapsed ?? 0),
    score: shown && typeof status.score === "number" && typeof status.rank === "number" ? `${status.score} points · ${rankText(status.rank)}` : null,
    leaderboard: shown ? memberLeaderboardHref(ev.id) : null,
  };
}

export const PAUSED_TEXT = "Paused by the facilitator";

/** The overlay's heading while the event is paused, else null. */
export function overlayText(status) {
  const ev = liveEvent(status);
  return ev && ev.state === "paused" ? PAUSED_TEXT : null;
}

/** The wait before the next status poll. */
export function pollMs(status, onEventPage, failures) {
  if (failures > 0) return backoffMs(failures);
  return liveEvent(status) || onEventPage ? MEMBER_POLL_MS : IDLE_POLL_MS;
}

/** A status reply as one string, without the clock: screens re-render only
 * when this changes. */
export function statusKey(status) {
  if (!status) return "none";
  const ev = status.event ? { ...status.event, elapsed: undefined } : null;
  return JSON.stringify({ ...status, event: ev });
}

/**
 * The bar itself: `update(status, problem)` patches it (hidden without a
 * live event; `problem` is a message such as an unreadable event's).
 */
export function eventBar() {
  const title = h("a", { class: "eb-title" });
  const test = h("span", { class: "tag test-badge eb-test", title: TEST_TITLE, hidden: true }, TEST_LABEL);
  const table = h("span", { class: "eb-table" });
  const state = h("span", { class: "tag state-pill eb-state" });
  const clock = h("span", { class: "eb-clock", role: "timer", "aria-live": "off" });
  const score = h("span", { class: "eb-score" });
  const board = h("a", { class: "eb-board" }, "Leaderboard");
  const problem = h("span", { class: "eb-problem", role: "alert" });
  const el = h("div", { class: "event-bar", role: "region", "aria-label": "Your event", hidden: true }, title, test, table, state, clock, score, board, problem);
  let last = null; // the last status shown
  let base = { elapsed: 0, at: 0 }; // the clock as of the last poll
  let ticker = null;

  const set = (node, text) => {
    if (node.textContent !== (text || "")) node.textContent = text || "";
    node.hidden = !text;
  };
  const tick = () => {
    const ev = liveEvent(last);
    if (!ev) return;
    if (ev.state !== "running") return; // only a running clock moves
    const elapsed = base.elapsed + Math.floor((Date.now() - base.at) / 1000);
    set(clock, barModel(last, elapsed).clock);
  };

  return {
    el,
    update(status, problemText) {
      last = status;
      const m = barModel(status);
      if (!m && !problemText) {
        el.hidden = true;
        clearInterval(ticker);
        ticker = null;
        return;
      }
      el.hidden = false;
      set(problem, problemText);
      if (!m) {
        for (const n of [title, test, table, state, clock, score, board]) n.hidden = true;
        return;
      }
      set(title, m.title);
      if (title.getAttribute("href") !== m.home) title.setAttribute("href", m.home);
      test.hidden = !m.test;
      set(table, m.table);
      set(state, m.state);
      state.className = `tag state-pill eb-state state-${m.stateKey}`;
      set(score, m.score);
      board.hidden = !m.leaderboard;
      if (m.leaderboard && board.getAttribute("href") !== m.leaderboard) board.setAttribute("href", m.leaderboard);
      base = { elapsed: status.event.elapsed || 0, at: Date.now() };
      set(clock, m.clock);
      if (!ticker) ticker = setInterval(tick, 1000);
    },
  };
}

/**
 * The pause overlay: `update(status)` shows it while paused, makes
 * everything behind it inert (no typing, taps or tabbing), announces it,
 * and on resume hides it and puts focus back where it was.
 */
export function pauseOverlay(behind) {
  const heading = h("h2", { id: "pause-title" });
  const el = h(
    "div",
    { class: "pause-overlay", role: "alertdialog", "aria-modal": "true", "aria-labelledby": "pause-title", "aria-describedby": "pause-body", hidden: true, tabindex: "-1" },
    heading,
    h("p", { id: "pause-body" }, "Your work is kept. Play carries on when the facilitator resumes."),
  );
  // A facilitator seated at a table gets a way to their console.
  const toConsole = h("a", { class: "button primary", hidden: true }, "Go to the console");
  el.append(toConsole);
  // Read out as it appears, even where a dialog taking focus isn't.
  const said = h("p", { class: "visually-hidden", role: "status", "aria-live": "assertive" });
  let before = null; // what had focus when the pause began
  return {
    el: h("div", {}, el, said),
    /** `consoleHref`: the event's console, for a facilitator; else null. */
    update(status, consoleHref = null) {
      const text = overlayText(status);
      const on = !!text;
      if (on) heading.textContent = text;
      toConsole.hidden = !consoleHref;
      if (consoleHref) toConsole.setAttribute("href", consoleHref);
      if (el.hidden === !on) return;
      if (on) before = document.activeElement;
      el.hidden = !on;
      for (const node of behind) if (node) node.inert = on;
      said.textContent = on ? text : "Play resumed";
      if (on) el.focus();
      else {
        if (before && before.isConnected && before !== document.body) before.focus({ preventScroll: true });
        before = null;
      }
    },
  };
}
