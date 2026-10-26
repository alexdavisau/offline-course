// Manage → Insights (Plan 2g): the pure helpers the four screens use.
// Times from the server are Unix seconds and are formatted here, in the
// viewer's own locale and time zone (Analytics_Design §3.10): nothing
// passes a locale or zone except a test, through `opts`. The one
// exception is `formatDateOnly`, whose input is a calendar date with no
// time zone at all, read and shown as that same date. No DOM here.

import { STATUS_LABELS, dueLabel, localToday } from "./reminders.js";
import { formatNumber } from "../ui.js";

/** Said to a learner when they set up an account from an invite. */
export const PROGRESS_NOTICE = "Admins and facilitators can see your course progress: which lessons you've started and finished, and when.";
/** The short reminder on the account page. */
export const PROGRESS_REMINDER = "Admins and facilitators can see your course progress.";

/** A successful view with no progress at all (`meta.rows_read == 0`). */
export const EMPTY_TEXT = "No progress recorded yet";
/** A view with progress whose filters leave nothing to show. */
export const FILTERED_TEXT = "No one matches these filters";
/** A figure there is nothing to compute from. */
export const DASH = "—";

/** `n` and the noun for it: "1 person", "3 people". */
export function plural(n, one, many) {
  return `${n} ${n === 1 ? one : many}`;
}

/** A Unix time as the viewer's date and time; "—" for none. */
export function formatWhen(unix, opts = {}) {
  if (unix == null) return DASH;
  return new Intl.DateTimeFormat(opts.locale, { dateStyle: "medium", timeStyle: "short", timeZone: opts.timeZone }).format(unix * 1000);
}

/** A Unix time as the viewer's time of day, for the freshness line. */
export function formatClock(unix, opts = {}) {
  if (unix == null) return DASH;
  return new Intl.DateTimeFormat(opts.locale, { timeStyle: "short", timeZone: opts.timeZone }).format(unix * 1000);
}

/** A Unix time as the viewer's date ("revision 2 since …"). */
export function formatDay(unix, opts = {}) {
  if (unix == null) return DASH;
  return new Intl.DateTimeFormat(opts.locale, { dateStyle: "medium", timeZone: opts.timeZone }).format(unix * 1000);
}

/**
 * A calendar date (`YYYY-MM-DD`, an assignment's due date) as that same
 * date in the viewer's locale. It names a day, not an instant, so it is
 * read and shown in UTC: no zone can move it to the day before. Anything
 * else is returned as it came.
 */
export function formatDateOnly(ymd, opts = {}) {
  if (!ymd) return "";
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(ymd);
  if (!m) return String(ymd);
  const at = Date.UTC(Number(m[1]), Number(m[2]) - 1, Number(m[3]));
  return new Intl.DateTimeFormat(opts.locale, { dateStyle: "medium", timeZone: "UTC" }).format(at);
}

const WORDS = { day: ["day", "days"], hour: ["hour", "hours"], minute: ["minute", "minutes"] };

/** `n` of `unit` in words: Intl's units where it has them, else English. */
function unitText(n, unit, opts) {
  if (opts.units !== false) {
    try {
      return new Intl.NumberFormat(opts.locale, { style: "unit", unit, unitDisplay: "long" }).format(n);
    } catch {
      // No unit support: plain words below.
    }
  }
  return plural(n, ...WORDS[unit]);
}

/**
 * A wall-clock duration in seconds as "N days N hours", "N hours N
 * minutes" or "N minutes" (a zero second part is left out); "—" for
 * none. Below zero (clock skew) reads as zero.
 */
export function formatDuration(secs, opts = {}) {
  if (secs == null || !Number.isFinite(secs)) return DASH;
  const s = Math.max(0, Math.floor(secs));
  const days = Math.floor(s / 86_400);
  const hours = Math.floor((s % 86_400) / 3_600);
  const minutes = Math.floor((s % 3_600) / 60);
  const parts = days > 0 ? [[days, "day"], [hours, "hour"]] : hours > 0 ? [[hours, "hour"], [minutes, "minute"]] : [[minutes, "minute"]];
  return parts
    .filter(([n], i) => i === 0 || n > 0)
    .map(([n, unit]) => unitText(n, unit, opts))
    .join(" ");
}

/** A `{n, d, pct}` ratio: "67% (4 of 6)", or "2 of 3" for small numbers; "—" over nobody. */
export function ratioText(r) {
  if (!r || !r.d) return DASH;
  if (r.pct == null) return `${r.n} of ${r.d}`;
  return `${r.pct}% (${r.n} of ${r.d})`;
}

const blank = (v) => v == null || (typeof v === "number" && Number.isNaN(v));

function compare(a, b) {
  if (typeof a === "number" && typeof b === "number") return a - b;
  if (typeof a === "boolean" || typeof b === "boolean") return Number(a) - Number(b);
  return String(a).localeCompare(String(b), undefined, { numeric: true, sensitivity: "base" });
}

/**
 * `rows` sorted by `key` (a field name or a function of the row), "asc"
 * or "desc". Stable: rows that tie keep their order either way. Rows with
 * no value (null, undefined, NaN) go last either way. A new array.
 */
export function sortRows(rows, key, dir = "asc") {
  const pick = typeof key === "function" ? key : (r) => r[key];
  const sign = dir === "desc" ? -1 : 1;
  return rows
    .map((row, i) => ({ row, i, v: pick(row) }))
    .sort((x, y) => {
      const bx = blank(x.v);
      const by = blank(y.v);
      if (bx || by) return bx === by ? x.i - y.i : bx ? 1 : -1;
      return sign * compare(x.v, y.v) || x.i - y.i;
    })
    .map((x) => x.row);
}

/**
 * The freshness line's parts: when the figures were computed, then a
 * warning for rows that couldn't be read and one for identity anomalies.
 */
export function freshnessLine(view, opts = {}) {
  const m = (view && view.meta) || {};
  const lines = [`Computed ${formatClock(m.computed_at, opts)}`];
  const skipped = m.skipped_rows || 0;
  if (skipped > 0) lines.push(skipped === 1 ? "1 event couldn't be read and is left out" : `${skipped} events couldn't be read and are left out`);
  const a = m.anomalies || {};
  const odd = (a.shared_sets || 0) + (a.unlinked_ids || 0);
  if (odd > 0) lines.push(`Some progress links need a look (${odd})`);
  return lines;
}

/**
 * One live assignment as People shows it: its status label, its due date
 * and whether it is overdue. Overdue is the reminder banner's rule
 * (`dueLabel`), judged against the viewer's own date, and only for work
 * the server says is still due (dated and unfinished).
 */
export function assignmentText(a, today = localToday()) {
  const status = STATUS_LABELS[a.status] || "Unknown";
  const due = a.due_on ? `due ${formatDateOnly(a.due_on)}` : "";
  const overdue = a.due === true && !!a.due_on && dueLabel(a.due_on, today).kind === "overdue";
  const text = [status, due, overdue ? "overdue" : ""].filter(Boolean).join(" · ");
  return { status, due, overdue, text };
}

/**
 * What a successful view says when it has no rows to show: `null` when
 * there are rows; nothing yet recorded (no rows read at all); nothing the
 * filters let through, only when `filtered` (a toggle or the course filter
 * is on); otherwise the screen's own `none` ("No one has started this
 * course"). An error is never passed here: it shows its errorBox instead.
 */
export function emptyNote(meta, shown, { filtered = false, none = FILTERED_TEXT } = {}) {
  if (!meta || meta.rows_read === 0) return EMPTY_TEXT;
  if (shown > 0) return null;
  return filtered ? FILTERED_TEXT : none;
}

/** The funnel's note when nobody has started the course. */
export const NO_STARTERS_TEXT = "No one has started this course";
/** A lesson's note when nobody has tried it. */
export const NO_ATTEMPTS_TEXT = "No one has tried this lesson";
/** People's note when nobody is counted, with no filter on. */
export const NO_PEOPLE_TEXT = "No one to show yet";

/** A failed Refresh: within 30 s of the last one it says when to try. */
export function refreshText(err) {
  if (err && err.status === 429) return `Refreshed recently — try again in ${err.retryAfter || 30} s`;
  return (err && err.message) || String(err);
}

/** A course's event play, which Courses' figures leave out; null for none. */
export function eventPlayText(ep) {
  if (!ep || !ep.tables) return null;
  return `Also played by ${plural(ep.tables, "table", "tables")} in ${plural(ep.events, "event", "events")} (not counted above)`;
}

/** Removed courses that still have events; null for none. */
export function removedText(n) {
  return n > 0 ? `${plural(n, "removed course", "removed courses")} (not shown)` : null;
}

/** How a lesson's median time was measured; null when nobody was timed. */
export function timedFromText(open, first) {
  if (!open && !first) return null;
  return `Measured from opening the lesson for ${plural(open, "person", "people")}, from their first try for ${first}`;
}

/** The funnel's note when starters have events at an older version. */
export function versionNote(course, olderPeople, opts = {}) {
  if (!olderPeople) return null;
  const on = course.active_since == null ? "" : ` on ${formatDay(course.active_since, opts)}`;
  return `Updated to ${course.version}${on}; finishes before then may have dropped`;
}

/** "revision N since <date>" for a revised lesson; null at revision 1. */
export function revisionNote(revision, since, opts = {}) {
  if (!(revision > 1)) return null;
  return since == null ? `revision ${revision}` : `revision ${revision} since ${formatDay(since, opts)}`;
}

/** A median count of attempts: whole or one decimal, in the viewer's digits. */
export function attemptsText(median) {
  if (median == null) return DASH;
  return new Intl.NumberFormat(undefined, { maximumFractionDigits: 1 }).format(median);
}

// ---------- adventures (Adventure_Design §3.5) ----------

/** A count in the viewer's digits; none reads as 0. */
export function countText(n, opts = {}) {
  return formatNumber(n ?? 0, opts);
}

/** A story ending's kind as a word: "Fatal" or "Good"; "—" for anything else. */
export function endingKindText(kind) {
  return kind === "fatal" ? "Fatal" : kind === "good" ? "Good" : DASH;
}

/**
 * The fatal-endings-before-giving-up distribution (`{"0": n, "2": n}`,
 * JSON's string keys) as `{fatal, people}` rows in number order, so 10
 * comes after 2.
 */
export function fatalBeforeRows(dist) {
  return Object.entries(dist || {})
    .map(([k, people]) => ({ fatal: Number(k), people }))
    .sort((a, b) => a.fatal - b.fatal);
}

/** The Abandoned line: how many people gave up, after a median of how many fatal endings. */
export function abandonedText(a, opts = {}) {
  if (!a || !a.people) return "No one has abandoned this lesson";
  const who = `${countText(a.people, opts)} ${a.people === 1 ? "person" : "people"}`;
  const m = a.median_fatal_before ?? 0;
  return `${who} abandoned it, after a median of ${countText(m, opts)} ${m === 1 ? "fatal ending" : "fatal endings"}`;
}
