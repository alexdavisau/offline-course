// The facilitator console (#/facilitator/e/<id>, server role, facilitator):
// the live board of every table, and the controls (Start, Pause, Resume,
// Reveal, Close, prizes, renaming and moving people). Phone first: one
// column with a bottom sheet; on a tablet two columns and a side panel.
// It polls the board every 3 s with the change token, stops while the tab
// is hidden, and backs off when the server can't be reached, never
// blanking the board. Rows show counts and dots only: never an attempt's
// per-goal failures. There is no messaging or hint control. Every name and
// label is set as text.

import * as api from "../api.js";
import { h, icon, formatDate } from "../ui.js";
import { STATE_LABELS, bonusModeText, eventHref, isTest, statePill, testBadge } from "./facilitator_events.js";
import { tableSelect, unseatedText } from "./facilitator_roster.js";

export const POLL_MS = 3000;
/** The waits after the first, second and third (and later) failed polls. */
export const BACKOFF_MS = [3000, 6000, 15000];

/** The wait before the next poll, after `failures` failed polls in a row. */
export function backoffMs(failures) {
  if (failures <= 0) return POLL_MS;
  return BACKOFF_MS[Math.min(failures, BACKOFF_MS.length) - 1];
}

/** The one Start / Pause / Resume button: its label and the state it moves
 * to (`to` null: nothing to do from here, shown disabled). */
export function primaryAction(state) {
  switch (state) {
    case "draft":
      return { label: "Open the lobby", to: "lobby" };
    case "lobby":
      return { label: "Start", to: "running" };
    case "running":
      return { label: "Pause", to: "paused" };
    case "paused":
      return { label: "Resume", to: "running" };
    default:
      return { label: STATE_LABELS[state] || "Start", to: null };
  }
}

export const revealAllowed = (state) => state === "running" || state === "paused";
export const closeAllowed = (state) => !!state && state !== "closed";

/** Whether a test event can be deleted now: in draft, or once closed
 * (Plan 2d.1). A real event never can. */
export const deleteAllowed = (test, state) => !!test && (state === "draft" || state === "closed");

/** The delete confirm's words: what goes, and what stays. `tables` is the
 * event's number of tables; `state` its state. */
export function deleteCopy({ tables = 0, state } = {}) {
  const t = `${tables} table${tables === 1 ? "" : "s"}`;
  const what =
    state === "closed"
      ? `the event, its ${t}, its list of people, everything the tables did (their answers, files and points) and the final leaderboard`
      : `the event, its ${t} and its list of people`;
  return {
    title: "Delete this test event?",
    body: `Deletes ${what}. People's own practice is kept. This can't be undone.`,
    button: "Delete test event",
  };
}

/** Moves that can't be undone ask first. */
export const needsConfirm = (to) => to === "revealed" || to === "closed";

/** A chapter's title up to its first colon: "Case closed: open this after
 * you accuse" is "Case closed" in a sentence. */
export function shortTitle(title) {
  return String(title).split(":")[0].trim() || String(title);
}

/** "A", "A and B", "A, B and C". */
function listText(items) {
  if (items.length <= 1) return items[0] || "";
  return `${items.slice(0, -1).join(", ")} and ${items[items.length - 1]}`;
}

/** What the confirm sheet says for `to`: its title, the consequence and the
 * confirm button. `gated` is the gated chapters' titles; `state` the event's. */
export function confirmCopy(to, { gated = [], state } = {}) {
  if (to === "revealed") {
    return {
      title: "Reveal now?",
      body: `Opens ${listText(gated) || "the final chapter"} for every table and locks the accusation. This can't be undone.`,
      button: "Reveal",
    };
  }
  if (to === "closed") {
    return {
      title: "Close the event?",
      body:
        state === "revealed"
          ? "Ends the event for every table and keeps the final leaderboard. This can't be undone."
          : "Ends the event before the reveal: every table goes back to their own work and nobody sees a leaderboard. This can't be undone.",
      button: "Close the event",
    };
  }
  return null;
}

function mmss(seconds) {
  const s = Math.max(0, Math.floor(seconds));
  const hh = Math.floor(s / 3600);
  const mm = Math.floor((s % 3600) / 60);
  const ss = String(s % 60).padStart(2, "0");
  return hh ? `${hh}:${String(mm).padStart(2, "0")}:${ss}` : `${mm}:${ss}`;
}

/** The header clock: the time left when a duration is set, else the time run. */
export function clockText(elapsed, remaining) {
  if (remaining !== null && remaining !== undefined) return remaining > 0 ? `${mmss(remaining)} left` : "Time's up";
  return `${mmss(elapsed || 0)} elapsed`;
}

/** The console's clock: as the member bar, once play is over the state
 * says so ("Revealed", then "Ended") in place of a frozen time left. */
export function consoleClockText(state, elapsed, remaining) {
  if (state === "revealed") return "Revealed";
  if (state === "closed") return "Ended";
  return clockText(elapsed, remaining);
}

/** Whether a prize can still be cancelled: not once the event is closed
 * (its final board is kept). */
export const prizeCancelAllowed = (state) => state !== "closed";

/** Whether prizes can be given: from the start until the close. */
export const awardsOpen = (state) => ["running", "paused", "revealed"].includes(state);

/** Whether a table can be renamed: until the reveal. */
export const renameOpen = (state) => state !== "revealed" && state !== "closed";

/** What a failed cancel says: the server's 409 after the close reads as
 * "This event has closed". */
export const isClosedConflict = (e) => !!e && e.status === 409 && /closed/i.test(String(e.message || ""));

export function voidErrorText(e) {
  if (isClosedConflict(e)) return "This event has closed";
  return (e && e.message) || "Something went wrong";
}

/** The prize whose cancel confirm is open, while it still stands; null
 * once it has gone (cancelled, or no longer listed). A redraw of the list
 * reopens it. */
export function openConfirm(confirming, awards) {
  return confirming !== null && confirming !== undefined && awards.some((a) => a.award === confirming) ? confirming : null;
}

/** Whether the sheet's people are rebuilt now: when who sits where
 * changed, unless a control in the list has focus. Right after one of the
 * sheet's own moves or removals settles they are rebuilt anyway, so the
 * person moves at once (focus then goes to the list). */
export function rebuildPeopleNow({ shapeChanged, focusInside, justActed }) {
  return !!shapeChanged && (!focusInside || !!justActed);
}

/** "just now", "4 min ago", "2 h ago". */
export function agoText(seconds) {
  if (seconds < 60) return "just now";
  if (seconds < 3600) return `${Math.floor(seconds / 60)} min ago`;
  return `${Math.floor(seconds / 3600)} h ago`;
}

const signed = (n) => (n > 0 ? `+${n}` : String(n));

/** One ticker row as text, or null for a kind this version doesn't know. */
export function tickText(t) {
  const d = t.detail || {};
  const table = t.table || "A table";
  const person = t.person || "Someone";
  switch (t.kind) {
    case "transition":
      if (d.to === "lobby") return "Lobby opened";
      if (d.to === "running") return d.from === "paused" ? "Resumed" : "Started";
      if (d.to === "paused") return "Paused";
      if (d.to === "revealed") return "Revealed";
      if (d.to === "closed") return d.auto ? "Closed by itself: a day without a start or resume" : "Closed";
      return null;
    case "award":
      return `${table}: ${signed(d.points)}, ${d.label}`;
    case "void":
      return `${table}: an award was cancelled`;
    case "team_added":
      return `${table} added`;
    case "team_renamed":
      return d.from && d.to ? `${d.from} is now ${d.to}` : `${table} renamed`;
    case "member_added":
      return `${person} joined`;
    case "member_removed":
      return `${person} was removed`;
    case "member_seated":
      return t.table ? `${person} sat at ${t.table}` : `${person} was unseated`;
    case "event_created":
      return "Event created";
    case "title_changed":
      return "Title changed";
    case "settings_changed":
      return "Settings changed";
    default:
      return null;
  }
}

/** A full board with an unchanged poll's live part laid over it: the clock
 * and who is active. */
export function mergeLive(board, live) {
  if (!board || !live) return board;
  const active = new Map();
  for (const t of live.tables || []) for (const m of t.members || []) active.set(m.user_id, m.active);
  return {
    ...board,
    header: { ...board.header, elapsed: live.elapsed, remaining: live.remaining },
    tables: board.tables.map((t) => ({ ...t, members: t.members.map((m) => (active.has(m.user_id) ? { ...m, active: active.get(m.user_id) } : m)) })),
  };
}

/** Tables by rank; unranked ones last, in their order. */
export function byRank(tables) {
  return [...tables].sort((a, b) => (a.rank ?? Infinity) - (b.rank ?? Infinity));
}

/** A lesson's title from `titles` (key → title), or its key made readable. */
export function lessonTitle(key, titles) {
  return (titles && titles[key]) || String(key || "").replace(/[-_]+/g, " ");
}

/**
 * Guards one-shot actions: `run(key, fn)` starts `fn` unless the same key
 * is still in flight (a double tap), in which case it returns null and
 * does nothing. `onChange(key, busy)` runs as a key starts and settles, so
 * the controls can disable themselves.
 */
export function inFlight() {
  const keys = new Set();
  const g = {
    onChange: null,
    busy: (key) => keys.has(key),
    any: () => keys.size > 0,
    run(key, fn) {
      if (keys.has(key)) return null;
      keys.add(key);
      if (g.onChange) g.onChange(key, true);
      let p;
      try {
        p = Promise.resolve(fn());
      } catch (e) {
        p = Promise.reject(e);
      }
      return p.finally(() => {
        keys.delete(key);
        if (g.onChange) g.onChange(key, false);
      });
    },
  };
  return g;
}

/** What a table card shows, as one string: the card is rebuilt only when it changes. */
export function cardSignature(row, now) {
  const last = row.last_activity_at ? agoText(now - row.last_activity_at) : "";
  return JSON.stringify([
    row.rank,
    row.name,
    row.total,
    row.lessons,
    row.current,
    row.wrong_on_current,
    last,
    row.members.map((m) => [m.user_id, m.display_name, !!m.active]),
  ]);
}

/** Who sits at a table and where they could move, without who is active:
 * the sheet's people are rebuilt only when this changes; activity is patched. */
export function membersShape(row, teams, state = "") {
  return JSON.stringify([state, row.team_id, row.members.map((m) => [m.user_id, m.display_name]), teams.map((t) => [t.id, t.name])]);
}

/** A table's prizes still standing, from the leaderboard's breakdown
 * (a cancelled one is no longer there). */
export function awardsOf(board, teamId) {
  const row = board && Array.isArray(board.rows) ? board.rows.find((r) => r.team_id === teamId) : null;
  if (!row || !Array.isArray(row.breakdown)) return [];
  return row.breakdown.filter((i) => i.item === "award").map(({ award, label, points }) => ({ award, label, points }));
}

const DOT_LABELS = { untouched: "not started", attempted: "tried", hint_unlocked: "hint open", passed: "solved" };
const PLACE_LABELS = { 1: "first", 2: "second", 3: "third" };
const TICK_FIELDS = { hour: "numeric", minute: "2-digit" };
/** A ticker time in the viewer's own locale. */
export function tickTime(secs, opts = {}) {
  return formatDate(secs * 1000, TICK_FIELDS, opts);
}
const BEFORE_REVEAL = ["draft", "lobby", "running", "paused"];

export async function facilitatorConsoleView({ id }, ctx) {
  const event = await api.eventDetail(id);
  let gated = [];
  let titles = {};
  try {
    const m = (await api.eventModules()).find((x) => x.id === event.module_id);
    if (m) {
      gated = m.chapters.filter((c) => event.settings.gated_chapters.includes(c.dir)).map((c) => shortTitle(c.title));
      titles = m.lesson_titles || {};
    }
  } catch {
    // The confirm copy names "the final chapter"; lessons show their keys.
  }

  let board = null;
  let token = null;
  let renderedToken = null;
  let state = event.state;
  let failures = 0;
  let timer = null;
  let alive = true;
  let pollSeq = 0;
  let clock = { elapsed: 0, remaining: null, at: performance.now() };
  const guard = inFlight();
  const cards = new Map(); // team id → {el, sig}
  let sheetView = null; // the open table sheet's parts

  // ---------- the header ----------
  const pillBox = h("span", {}, statePill(state));
  const clockEl = h("span", { class: "console-clock", role: "timer", "aria-live": "off" }, "");
  const unseatedEl = h("a", { class: "console-unseated", href: `${eventHref(id)}/people` });
  const bonusEl = h("span", { class: "meta console-bonus" });
  const reconnect = h("span", { class: "console-reconnect", role: "status", hidden: true }, "Reconnecting…");
  const tickerSummary = h("summary", {}, "Nothing yet");
  const tickerList = h("ol", { class: "ticker-list" });
  const ticker = h("details", { class: "ticker" }, tickerSummary, tickerList);
  const warning = h("p", { class: "console-warning", role: "alert", hidden: true });
  const actionMsg = h("p", { class: "error", role: "alert", hidden: true });
  const header = h(
    "header",
    { class: "console-head" },
    h("div", { class: "console-title" }, h("h1", {}, event.title), isTest(event) ? testBadge() : null, pillBox, reconnect),
    h("div", { class: "console-meta" }, clockEl, unseatedEl, bonusEl),
    ticker,
    warning,
    actionMsg,
  );

  const grid = h("div", { class: "board-grid", "aria-label": "Tables" }, h("p", { class: "meta" }, "Loading the board…"));

  function showError(e) {
    actionMsg.textContent = e.message;
    actionMsg.hidden = false;
  }

  const setText = (el, text) => {
    if (el.textContent !== text) el.textContent = text;
  };

  const rowOf = (teamId) => (board ? board.tables.find((t) => t.team_id === teamId) : null);
  const teamsOf = () => (board ? board.tables.map((t) => ({ id: t.team_id, name: t.name })) : event.teams);

  // ---------- the table sheet ----------
  const sheet = h("dialog", { class: "sheet table-sheet", "aria-labelledby": "sheet-title" });

  function memberRows(row, v) {
    const before = BEFORE_REVEAL.includes(state);
    v.people.clear();
    v.membersBox.replaceChildren(
      ...(row.members.length
        ? row.members.map((m) => {
            const key = `member:${m.user_id}`;
            const sid = `sheet-seat-${m.user_id}`;
            const seat = tableSelect(teamsOf(), row.team_id, { id: sid });
            const remove = h("button", { type: "button", class: "danger", "aria-label": `Remove ${m.display_name}` }, "Remove");
            const act = (fn, ok) => {
              // Disabling the control while it's busy drops its focus; it
              // comes back to the list once the move settles.
              const hadFocus = v.membersBox.contains(document.activeElement);
              const p = guard.run(key, async () => {
                try {
                  await fn();
                  v.done.textContent = ok();
                  v.justActed = true;
                  await poll();
                } finally {
                  v.justActed = false;
                  const lost = !document.activeElement || document.activeElement === document.body;
                  if (hadFocus && sheetView === v && lost) v.membersBox.focus();
                }
              });
              if (p) p.catch((e) => v.fail(e, () => (seat.value = row.team_id)));
            };
            const tableName = (team) => (teamsOf().find((t) => t.id === team) || {}).name;
            seat.addEventListener("change", () => {
              const to = seat.value || null;
              act(
                () => api.seatMember(id, m.user_id, to),
                () => (to ? `Moved ${m.display_name} to ${tableName(to) || "another table"}.` : `${m.display_name} is no longer seated.`),
              );
            });
            remove.addEventListener("click", () => act(() => api.removeMember(id, m.user_id), () => `Removed ${m.display_name}.`));
            const dot = h("span", { class: `active-dot${m.active ? " is-active" : ""}`, "aria-hidden": "true" });
            const said = h("span", { class: "visually-hidden" }, m.active ? " (active)" : " (not active)");
            v.people.set(m.user_id, { key, seat, remove, dot, said, before });
            return h(
              "li",
              { class: "member-row" },
              h("div", { class: "member-name" }, dot, h("strong", {}, m.display_name), said),
              h("div", { class: "member-actions" }, h("label", { class: "visually-hidden", for: sid }, `Move ${m.display_name}`), seat, remove),
            );
          })
        : [h("li", { class: "meta" }, "Nobody at this table yet.")]),
    );
    v.shape = membersShape(row, teamsOf(), state);
    v.dirty = false;
    syncBusy();
  }

  /** The open sheet follows the board without losing focus: activity is
   * patched in place; the people are rebuilt only when who sits where
   * changed, and never under a focused control (then once it's left). */
  function updateSheet() {
    const v = sheetView;
    if (!v) return;
    const row = rowOf(v.teamId);
    if (!row) return;
    if (v.titleEl.textContent !== row.name) {
      if (document.activeElement !== v.nameInput && v.nameInput.value === v.titleEl.textContent) v.nameInput.value = row.name;
      v.titleEl.textContent = row.name;
    }
    if (membersShape(row, teamsOf(), state) !== v.shape) {
      const focusInside = v.membersBox.contains(document.activeElement);
      if (rebuildPeopleNow({ shapeChanged: true, focusInside, justActed: v.justActed })) {
        memberRows(row, v);
        // The focused control may have gone with its person: keep focus in the list.
        if (focusInside && !v.membersBox.contains(document.activeElement)) v.membersBox.focus();
      } else v.dirty = true;
      return;
    }
    for (const m of row.members) {
      const p = v.people.get(m.user_id);
      if (!p) continue;
      p.dot.classList.toggle("is-active", !!m.active);
      setText(p.said, m.active ? " (active)" : " (not active)");
    }
  }

  async function loadAwards(v) {
    try {
      const lb = await api.facilitatorLeaderboard(id);
      if (sheetView !== v) return;
      drawAwards(v, awardsOf(lb, v.teamId));
    } catch (e) {
      if (sheetView === v) v.awardsList.replaceChildren(h("li", { class: "meta" }, e.message));
    }
  }

  function drawAwards(v, awards) {
    // An open "Cancel this prize?" survives the redraw, with its focus.
    v.confirming = openConfirm(v.confirming, awards);
    const el = document.activeElement;
    const focused = el && v.awardsList.contains(el) && el.dataset.role ? { role: el.dataset.role, award: Number(el.dataset.award) } : null;
    let refocus = null;
    v.awardButtons = [];
    v.awardsList.replaceChildren(
      ...(awards.length
        ? awards.map((a) => {
            const key = `void:${a.award}`;
            const actions = h("div", { class: "prize-actions" });
            const cancel = h("button", { type: "button", "data-role": "cancel", "data-award": a.award, "aria-label": `Cancel the prize ${a.label}` }, "Cancel");
            const showCancel = () => {
              if (v.confirming === a.award) v.confirming = null;
              actions.replaceChildren(cancel);
            };
            const showConfirm = () => {
              v.confirming = a.award;
              const yes = h("button", { type: "button", class: "danger", "data-role": "yes", "data-award": a.award }, "Yes, cancel it");
              const keep = h("button", { type: "button", "data-role": "keep", "data-award": a.award, onclick: () => (showCancel(), cancel.focus()) }, "Keep it");
              yes.addEventListener("click", () => {
                const p = guard.run(key, async () => {
                  await api.voidAward(id, a.award);
                  v.confirming = null;
                  v.done.textContent = `Cancelled ${signed(a.points)}, ${a.label}.`;
                  await loadAwards(v);
                  await poll();
                });
                if (p)
                  p.catch((e) => {
                    if (isClosedConflict(e)) {
                      state = "closed";
                      poll();
                    }
                    v.fail(new Error(voidErrorText(e)), showCancel);
                    syncBusy();
                  });
              });
              v.awardButtons.push({ key, el: yes });
              actions.replaceChildren(h("span", { class: "meta" }, "Cancel this prize?"), yes, keep);
              syncBusy();
              return { yes, keep };
            };
            cancel.addEventListener("click", () => showConfirm().keep.focus());
            v.awardButtons.push({ key, el: cancel });
            const mine = focused && focused.award === a.award;
            if (v.confirming === a.award) {
              const c = showConfirm();
              if (mine) refocus = focused.role === "yes" ? c.yes : c.keep;
            } else {
              showCancel();
              if (mine) refocus = cancel;
            }
            return h("li", { class: "prize-row" }, h("span", { class: "prize-label" }, h("strong", {}, signed(a.points)), " ", a.label), actions);
          })
        : [h("li", { class: "meta" }, "No prizes yet.")]),
    );
    if (refocus) refocus.focus();
    syncBusy();
  }

  function openSheet(teamId) {
    const row = rowOf(teamId);
    if (!row) return;
    actionMsg.hidden = true;
    const msg = h("p", { class: "error", role: "alert", hidden: true });
    const done = h("p", { class: "meta", role: "status" });
    const v = { teamId, people: new Map(), shape: null, dirty: false, done, awardButtons: [], confirming: null, justActed: false };
    v.fail = (e, undo) => {
      msg.textContent = e.message;
      msg.hidden = false;
      if (undo) undo();
    };
    const guarded = (key, fn, ok) => {
      msg.hidden = true;
      done.textContent = "";
      const p = guard.run(key, async () => {
        await fn();
        if (ok) done.textContent = ok;
        await poll();
      });
      if (p) p.catch((e) => v.fail(e));
      return p;
    };

    v.titleEl = h("h2", { id: "sheet-title" }, row.name);
    v.nameInput = h("input", { id: "sheet-name", maxlength: 40, value: row.name, autocomplete: "off", disabled: state === "revealed" || state === "closed" });
    v.renameButton = h("button", { type: "submit", disabled: v.nameInput.disabled }, "Rename");
    const rename = h(
      "form",
      {
        class: "sheet-row",
        onsubmit: (ev) => {
          ev.preventDefault();
          const name = v.nameInput.value.trim();
          const current = (rowOf(teamId) || row).name;
          if (name && name !== current) guarded("rename", () => api.renameTable(id, teamId, name), "Renamed.");
        },
      },
      h("label", { for: "sheet-name" }, "Table name"),
      h("div", { class: "inline-row" }, v.nameInput, v.renameButton),
    );
    v.membersBox = h("ul", { class: "member-list", tabindex: "-1", "aria-label": "People at this table" });
    v.membersBox.addEventListener("focusout", () =>
      setTimeout(() => {
        const r = rowOf(teamId);
        if (sheetView === v && v.dirty && r && !v.membersBox.contains(document.activeElement)) memberRows(r, v);
      }),
    );

    const awardOpen = awardsOpen(state);
    const label = h("input", { id: "award-label", maxlength: 60, autocomplete: "off", placeholder: "What for? e.g. Best teamwork" });
    const points = h("input", { id: "award-points", type: "number", inputmode: "numeric", min: -1000, max: 1000, step: 1, placeholder: "Points" });
    const give = (n) => {
      const text = label.value.trim();
      if (!text) {
        v.fail(new Error("Say what the prize is for."));
        label.focus();
        return;
      }
      const name = (rowOf(teamId) || row).name;
      const p = guarded("award", () => api.award(id, teamId, n, text), `${signed(n)} given to ${name}.`);
      if (p) p.then(() => loadAwards(v), () => {});
    };
    const custom = h("button", { type: "button" }, "Award");
    custom.addEventListener("click", () => {
      const n = Number(points.value);
      if (!Number.isInteger(n) || n === 0 || Math.abs(n) > 1000) {
        v.fail(new Error("Give a whole number from -1000 to 1000."));
        return;
      }
      give(n);
    });
    v.giveButtons = [h("button", { type: "button", onclick: () => give(50) }, "+50"), h("button", { type: "button", onclick: () => give(100) }, "+100"), custom];
    v.awardBox = h(
      "fieldset",
      { class: "award-box", disabled: !awardOpen },
      h("legend", {}, "Award points"),
      awardOpen ? null : h("p", { class: "meta" }, "Prizes open once the event starts."),
      h("label", { for: "award-label" }, "Label"),
      label,
      h("div", { class: "inline-row" }, v.giveButtons[0], v.giveButtons[1]),
      h("label", { for: "award-points" }, "Or a custom amount"),
      h("div", { class: "inline-row" }, points, custom),
    );
    const awardBox = v.awardBox;
    v.awardsList = h("ul", { class: "prize-list", "aria-label": "Prizes given" }, h("li", { class: "meta" }, "Loading prizes…"));

    sheetView = v;
    memberRows(row, v);
    sheet.replaceChildren(
      h("div", { class: "sheet-head" }, v.titleEl, h("button", { type: "button", class: "sheet-close", "aria-label": "Close", onclick: () => sheet.close() }, icon("close"))),
      rename,
      h("h3", {}, "People"),
      v.membersBox,
      awardBox,
      h("h3", {}, "Prizes"),
      v.awardsList,
      done,
      msg,
    );
    sheet.showModal();
    loadAwards(v);
  }
  sheet.addEventListener("close", () => {
    const v = sheetView;
    sheetView = null;
    // Back to the card that opened it (it may have been redrawn meanwhile).
    const card = v && cards.get(v.teamId);
    if (card && card.el.isConnected) card.el.focus();
  });

  // ---------- actions ----------
  /** Start, Pause, Resume, Reveal and Close: one at a time; the buttons
   * stay disabled until the move returns and the board has refreshed. */
  function move(to) {
    closeMenu();
    actionMsg.hidden = true;
    const p = guard.run("state", async () => {
      const ev = await api.moveEvent(id, to);
      state = ev.state;
      await poll();
    });
    if (p) p.catch(showError);
  }

  // The confirm sheet sits at the top of the screen, away from the bottom
  // bar the opening tap came from.
  const confirmSheet = h("dialog", { class: "sheet confirm-sheet", "aria-labelledby": "confirm-title" });
  function confirmMove(to) {
    closeMenu();
    if (guard.busy("state")) return;
    const copy = confirmCopy(to, { gated, state });
    const yes = h("button", { type: "button", class: "primary confirm-yes" }, copy.button);
    yes.addEventListener("click", () => {
      yes.disabled = true;
      confirmSheet.close();
      move(to);
    });
    confirmSheet.replaceChildren(
      h("h2", { id: "confirm-title" }, copy.title),
      h("p", {}, copy.body),
      h("div", { class: "confirm-actions" }, yes, h("button", { type: "button", class: "confirm-no", onclick: () => confirmSheet.close() }, "Cancel")),
    );
    confirmSheet.showModal();
    // Nothing is focused by default, so a second tap can't confirm.
    confirmSheet.querySelector(".confirm-no").focus();
  }

  /** Deletes a test event, after its confirm; then back to the list. */
  function confirmDelete() {
    closeMenu();
    if (guard.busy("state") || !deleteAllowed(test, state)) return;
    const copy = deleteCopy({ tables: board ? board.tables.length : event.teams.length, state });
    const yes = h("button", { type: "button", class: "danger confirm-yes" }, copy.button);
    yes.addEventListener("click", () => {
      yes.disabled = true;
      confirmSheet.close();
      actionMsg.hidden = true;
      const p = guard.run("state", async () => {
        await api.deleteEvent(id);
        if (ctx.live()) location.hash = "#/facilitator";
      });
      if (p) p.catch(showError);
    });
    confirmSheet.replaceChildren(
      h("h2", { id: "confirm-title" }, copy.title),
      h("p", {}, copy.body),
      h("div", { class: "confirm-actions" }, yes, h("button", { type: "button", class: "confirm-no", onclick: () => confirmSheet.close() }, "Cancel")),
    );
    confirmSheet.showModal();
    confirmSheet.querySelector(".confirm-no").focus();
  }

  // ---------- the bottom bar ----------
  const primary = h("button", { type: "button", class: "primary bar-primary" });
  primary.addEventListener("click", () => {
    const a = primaryAction(state);
    if (a.to && !guard.busy("state")) (needsConfirm(a.to) ? confirmMove : move)(a.to);
  });
  const reveal = h("button", { type: "button", class: "bar-reveal", onclick: () => confirmMove("revealed") }, "Reveal");
  const leaderboard = h("a", { class: "button bar-leaderboard", href: `#/event/leaderboard/${encodeURIComponent(id)}` }, "Leaderboard");
  const closeItem = h("button", { type: "button", class: "danger", role: "menuitem", onclick: () => confirmMove("closed") }, "Close the event");
  const test = isTest(event);
  const deleteItem = h("button", { type: "button", class: "danger", role: "menuitem", hidden: !deleteAllowed(test, state), onclick: () => confirmDelete() }, "Delete test event");
  const menu = h(
    "div",
    { class: "bar-menu", id: "console-menu", role: "menu", hidden: true },
    h("a", { class: "button", role: "menuitem", href: `${eventHref(id)}/people` }, "People"),
    h("a", { class: "button", role: "menuitem", href: `${eventHref(id)}/cards` }, "Cards"),
    h("a", { class: "button", role: "menuitem", href: `${eventHref(id)}/edit` }, "Settings"),
    closeItem,
    deleteItem,
  );
  const more = h("button", { type: "button", class: "bar-more", "aria-haspopup": "menu", "aria-expanded": "false", "aria-controls": "console-menu" }, "More");
  function closeMenu() {
    menu.hidden = true;
    more.setAttribute("aria-expanded", "false");
  }
  more.addEventListener("click", () => {
    menu.hidden = !menu.hidden;
    more.setAttribute("aria-expanded", String(!menu.hidden));
  });
  const bar = h("nav", { class: "console-bar", "aria-label": "Event controls" }, menu, h("div", { class: "bar-buttons" }, primary, reveal, leaderboard, more));

  function drawControls() {
    const a = primaryAction(state);
    const moving = guard.busy("state");
    setText(primary, a.label);
    primary.disabled = !a.to || moving;
    primary.setAttribute("aria-busy", String(moving));
    reveal.disabled = !revealAllowed(state) || moving;
    closeItem.disabled = !closeAllowed(state) || moving;
    deleteItem.hidden = !deleteAllowed(test, state);
    deleteItem.disabled = moving;
    if (pillBox.firstChild && pillBox.firstChild.textContent !== (STATE_LABELS[state] || "Unknown")) pillBox.replaceChildren(statePill(state));
  }

  /** Disables each control whose request is in flight. */
  function syncBusy() {
    drawControls();
    const v = sheetView;
    if (!v) return;
    for (const p of v.people.values()) {
      const off = !p.before || guard.busy(p.key);
      p.seat.disabled = off;
      p.remove.disabled = off;
    }
    // The state can move with the sheet open: prizes and renames follow it.
    v.awardBox.disabled = !awardsOpen(state);
    for (const b of v.giveButtons || []) b.disabled = !awardsOpen(state) || guard.busy("award");
    v.nameInput.disabled = !renameOpen(state);
    v.renameButton.disabled = v.nameInput.disabled || guard.busy("rename");
    for (const b of v.awardButtons || []) b.el.disabled = !prizeCancelAllowed(state) || guard.busy(b.key);
  }
  guard.onChange = syncBusy;

  // ---------- the board ----------
  function tableCard(row) {
    const now = Date.now() / 1000;
    const dots = row.lessons.map((l) => {
      const place = l.place && PLACE_LABELS[l.place] ? `, ${PLACE_LABELS[l.place]}` : "";
      const text = `${lessonTitle(l.key, titles)}: ${DOT_LABELS[l.state] || l.state}${place}`;
      return h("span", { class: `dot dot-${l.state}`, title: text }, h("span", { class: "visually-hidden" }, text), l.place && l.place <= 3 ? h("span", { class: "dot-place", "aria-hidden": "true" }, String(l.place)) : null);
    });
    const members = row.members.length
      ? row.members.map((m) => h("span", { class: "member-chip" }, h("span", { class: `active-dot${m.active ? " is-active" : ""}`, "aria-hidden": "true" }), m.display_name, h("span", { class: "visually-hidden" }, m.active ? " (active)" : " (not active)")))
      : [h("span", { class: "meta" }, "Nobody seated")];
    const lesson = row.current ? lessonTitle(row.current, titles) : null;
    const wrong = lesson ? (row.wrong_on_current ? `${row.wrong_on_current} wrong on ${lesson}` : `On ${lesson}`) : null;
    const last = row.last_activity_at ? `Last activity ${agoText(now - row.last_activity_at)}` : "No activity yet";
    return h(
      "button",
      { type: "button", class: "table-card", "data-team": row.team_id, onclick: () => openSheet(row.team_id) },
      h("span", { class: "table-card-head" }, h("span", { class: "table-rank" }, row.rank ? `#${row.rank}` : "–"), h("span", { class: "table-name" }, row.name), h("span", { class: "table-total" }, `${row.total} pts`)),
      h("span", { class: "dots" }, ...dots),
      h("span", { class: "members" }, ...members),
      h("span", { class: "table-foot meta" }, wrong ? h("span", {}, wrong) : null, h("span", {}, last)),
    );
  }

  /** Cards are kept and replaced one by one, only when what they show
   * changed, and reordered only when the ranks moved; focus stays put. */
  function drawCards() {
    const now = Date.now() / 1000;
    const rows = byRank(board.tables);
    const focusedTeam = document.activeElement && grid.contains(document.activeElement) ? document.activeElement.dataset.team : null;
    const wanted = rows.map((row) => {
      const sig = cardSignature(row, now);
      const had = cards.get(row.team_id);
      if (had && had.sig === sig) return had.el;
      const el = tableCard(row);
      if (had && had.el.isConnected) had.el.replaceWith(el);
      cards.set(row.team_id, { el, sig });
      return el;
    });
    const ids = new Set(rows.map((r) => r.team_id));
    for (const [team, c] of cards) {
      if (!ids.has(team)) {
        c.el.remove();
        cards.delete(team);
      }
    }
    if (!rows.length) {
      grid.replaceChildren(h("p", { class: "meta" }, "No tables yet."));
      return;
    }
    const inOrder = grid.children.length === wanted.length && wanted.every((el, i) => grid.children[i] === el);
    if (!inOrder) grid.replaceChildren(...wanted);
    if (focusedTeam && !grid.contains(document.activeElement)) {
      const again = cards.get(focusedTeam);
      if (again) again.el.focus();
    }
  }

  function render() {
    if (!board) return;
    state = board.header.state || state;
    syncBusy();
    clock = { elapsed: board.header.elapsed, remaining: board.header.remaining, at: performance.now() };
    tickClock();
    if (board.token !== renderedToken) {
      renderedToken = board.token;
      const n = board.header.unseated.count;
      setText(unseatedEl, n ? unseatedText(n) : "Everyone is seated.");
      unseatedEl.classList.toggle("has-unseated", n > 0);
      setText(bonusEl, bonusModeText(board.bonus_mode) || "");
      const ticks = board.header.ticker.map((t) => [t, tickText(t)]).filter(([, text]) => text);
      setText(tickerSummary, ticks.length ? `${tickTime(ticks[0][0].at)} ${ticks[0][1]}` : "Nothing yet");
      tickerList.replaceChildren(...ticks.map(([t, text]) => h("li", {}, h("span", { class: "meta" }, tickTime(t.at)), " ", text)));
    }
    drawCards();
    updateSheet();
  }

  function tickClock() {
    const running = state === "running";
    const delta = running ? (performance.now() - clock.at) / 1000 : 0;
    const remaining = clock.remaining === null || clock.remaining === undefined ? null : Math.max(0, clock.remaining - delta);
    setText(clockEl, consoleClockText(state, clock.elapsed + delta, remaining));
  }

  // ---------- polling ----------
  function schedule() {
    clearTimeout(timer);
    timer = null;
    if (!alive || document.hidden) return;
    timer = setTimeout(poll, backoffMs(failures));
  }

  async function poll() {
    clearTimeout(timer);
    timer = null;
    if (!alive || document.hidden) return;
    const mine = ++pollSeq;
    try {
      const r = await api.eventBoard(id, token);
      if (!alive || mine !== pollSeq) return;
      failures = 0;
      reconnect.hidden = true;
      warning.hidden = true;
      if (r.unchanged) board = mergeLive(board, r.live);
      else {
        board = r;
        token = r.token;
      }
      render();
    } catch (e) {
      if (!alive || mine !== pollSeq) return;
      if (e.status === 401) return; // the sign-in page takes over
      if (e.status === 409) {
        // The module can't draw the board (missing, or another version
        // loaded): say so, keep what was shown, and keep asking.
        failures = 0;
        reconnect.hidden = true;
        warning.textContent = e.message;
        warning.hidden = false;
      } else {
        failures += 1;
        reconnect.hidden = false;
      }
    }
    if (mine === pollSeq) schedule();
  }

  const onVisibility = () => {
    if (document.hidden) {
      clearTimeout(timer);
      timer = null;
    } else {
      poll();
    }
  };
  document.addEventListener("visibilitychange", onVisibility);
  const clockTimer = setInterval(tickClock, 1000);
  const onKey = (ev) => {
    if (ev.key === "Escape") closeMenu();
  };
  document.addEventListener("keydown", onKey);
  ctx.onLeave(() => {
    alive = false;
    clearTimeout(timer);
    clearInterval(clockTimer);
    document.removeEventListener("visibilitychange", onVisibility);
    document.removeEventListener("keydown", onKey);
    if (sheet.open) sheet.close();
    if (confirmSheet.open) confirmSheet.close();
  });

  drawControls();
  unseatedEl.textContent = unseatedText(event.roster.filter((m) => !m.team_id).length);
  tickClock();
  await poll();

  return h(
    "section",
    { class: "page facilitator-page console-page" },
    h("p", { class: "crumbs" }, h("a", { href: "#/facilitator" }, "Events"), " / ", event.title),
    header,
    grid,
    bar,
    sheet,
    confirmSheet,
  );
}
