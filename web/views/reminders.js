// Assignment reminders (Plan 2e, Alex Q2: in-platform only): the due-date
// labels "Assigned to you" shows, and the one banner a signed-in learner
// sees after signing in for work that is overdue or due within three days.
// Dismissed, it stays away for the rest of the browser session. Nothing is
// sent by email or chat. Course titles are set as text.

import * as api from "../api.js";
import { h, icon, moduleHref, formatDate } from "../ui.js";

/** Within this many days of its date, work is "due soon". */
export const DUE_SOON_DAYS = 3;
/** The sessionStorage key a dismissed banner sets. */
export const DISMISSED_KEY = "trainer.reminders.dismissed";

/** Today's date in the viewer's local time, as `YYYY-MM-DD`. */
export function localToday(now = new Date()) {
  const p = (n) => String(n).padStart(2, "0");
  return `${now.getFullYear()}-${p(now.getMonth() + 1)}-${p(now.getDate())}`;
}

/** Whole days from `today` to `due_on` (both `YYYY-MM-DD`); null for a bad date. */
export function daysUntil(dueOn, today) {
  const day = (s) => {
    const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(s || "");
    return m ? Date.UTC(Number(m[1]), Number(m[2]) - 1, Number(m[3])) : NaN;
  };
  const d = (day(dueOn) - day(today)) / 86400000;
  return Number.isFinite(d) ? Math.round(d) : null;
}

// A date-only value is formatted in UTC so it stays the same calendar day anywhere.
const DUE_FIELDS = { weekday: "short", day: "numeric", month: "short", timeZone: "UTC" };
function dateText(dueOn, opts) {
  const [y, m, d] = dueOn.split("-").map(Number);
  return formatDate(Date.UTC(y, m - 1, d), DUE_FIELDS, opts);
}

/**
 * What a due date says against `today` (the viewer's local date): `kind`
 * is "overdue", "soon" (today to three days on), "later", or null with no
 * date. `done` work carries no urgency.
 */
export function dueLabel(dueOn, today, done = false, opts = {}) {
  if (!dueOn) return { kind: null, text: "" };
  const days = daysUntil(dueOn, today);
  if (days === null) return { kind: null, text: `Due ${dueOn}` };
  const on = dateText(dueOn, opts);
  if (done) return { kind: "later", text: `Was due ${on}` };
  if (days < 0) return { kind: "overdue", text: days === -1 ? `Overdue: was due yesterday (${on})` : `Overdue: was due ${on}, ${-days} days ago` };
  if (days === 0) return { kind: "soon", text: "Due today" };
  if (days === 1) return { kind: "soon", text: `Due tomorrow (${on})` };
  if (days <= DUE_SOON_DAYS) return { kind: "soon", text: `Due in ${days} days (${on})` };
  return { kind: "later", text: `Due ${on}` };
}

/** Whether an entry of "Assigned to you" is finished. Chapters gone from
 * the course keep it open, as the server's `is_due` does. */
export function isFinished(a) {
  return a.status !== "chapters_missing" && a.total > 0 && a.done >= a.total;
}

/** The banner's entries: the overdue and due-soon ones of `due`
 * (the server's dated, unfinished list), overdue first, then soonest. */
export function reminderItems(due, today) {
  return (due || [])
    .filter((a) => !isFinished(a))
    .map((a) => ({ a, label: dueLabel(a.due_on, today) }))
    .filter((x) => x.label.kind === "overdue" || x.label.kind === "soon")
    .sort((x, y) => (daysUntil(x.a.due_on, today) - daysUntil(y.a.due_on, today)) || x.a.title.localeCompare(y.a.title))
    .map(({ a, label }) => ({ id: a.id, course: a.course, title: a.title, kind: label.kind, text: label.text }));
}

/** How an assignment's status reads; "chapters_missing" stands apart. */
export const STATUS_LABELS = {
  not_started: "Not started",
  in_progress: "In progress",
  done: "Done",
  chapters_missing: "Chapters missing",
};

export function statusTag(status) {
  return h("span", { class: `tag tag-assign-${status || "unknown"}` }, STATUS_LABELS[status] || "Unknown");
}

/** The line under a `chapters_missing` entry, naming the chapters. */
export function missingText(missing) {
  const names = (missing || []).join(", ");
  return `Some chapters of this assignment are no longer in the course${names ? ` (${names})` : ""}; the count covers the rest.`;
}

function sessionStore() {
  try {
    return window.sessionStorage;
  } catch {
    return { getItem: () => null, setItem: () => {}, removeItem: () => {} };
  }
}

export function dismissed(store = sessionStore()) {
  try {
    return store.getItem(DISMISSED_KEY) === "1";
  } catch {
    return false;
  }
}

/** The banner for `items` (from `reminderItems`); null for none. */
export function reminderBanner(items, onDismiss) {
  if (!items.length) return null;
  const overdue = items.filter((i) => i.kind === "overdue").length;
  const heading = overdue ? (overdue === items.length ? "Overdue work" : "Overdue and due soon") : "Due soon";
  const el = h(
    "div",
    { class: `banner reminder-banner${overdue ? " has-overdue" : ""}`, role: "status" },
    h(
      "div",
      { class: "reminder-head" },
      h("strong", {}, heading),
      h(
        "button",
        {
          type: "button",
          class: "reminder-close",
          "aria-label": "Dismiss the reminder",
          title: "Dismiss",
          onclick: () => onDismiss(),
        },
        icon("close"),
      ),
    ),
    h(
      "ul",
      { class: "reminder-list" },
      ...items.map((i) => h("li", {}, h("a", { href: moduleHref(i.course) }, i.title), h("span", { class: `due-label due-${i.kind}` }, i.text))),
    ),
  );
  return el;
}

/**
 * The banner's slot above the page: fills once after sign-in (or a reload
 * while signed in) and empties when dismissed. `show()` fills it;
 * `reset()` (signing in or out) empties it and forgets the dismissal, so
 * the next person to sign in here sees theirs. A fetch still in flight
 * when `reset()` runs is dropped (its generation is stale), so it can't
 * paint the previous person's work over the sign-in page or the next
 * person's library.
 *
 * Dismissal lives in sessionStorage, which is per tab: a new tab shows
 * the banner again. Making it last across tabs would need storage that
 * outlives the browser session (localStorage), which "for the rest of
 * the browser session" rules out.
 *
 * `opts` replaces the fetch, the storage, the date and the banner (tests).
 */
export function reminders(slotEl, opts = {}) {
  const load = opts.load || api.assigned;
  const store = () => opts.store || sessionStore();
  const today = opts.today || localToday;
  const banner = opts.banner || reminderBanner;
  let loaded = false;
  let generation = 0;
  const clear = () => slotEl.replaceChildren();
  return {
    async show() {
      if (loaded || dismissed(store())) return;
      loaded = true;
      const mine = generation;
      let data;
      try {
        data = await load();
      } catch {
        if (mine === generation) loaded = false; // try again on the next page
        return;
      }
      // Signed out (or someone else signed in) while it was asked for.
      if (mine !== generation || dismissed(store())) return;
      const el = banner(reminderItems(data.due, today()), () => {
        try {
          store().setItem(DISMISSED_KEY, "1");
        } catch {
          // Kept away for this page at least.
        }
        clear();
      });
      slotEl.replaceChildren(...(el ? [el] : []));
    },
    reset() {
      generation += 1;
      loaded = false;
      clear();
      try {
        store().removeItem(DISMISSED_KEY);
      } catch {
        // Nothing kept to forget.
      }
    },
  };
}
