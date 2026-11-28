// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Plan 2g Task 8: the Insights screens. The pure helpers in
// insights_format.js, the API's Insights URLs, source scans (no fixed
// zone or locale, Insights last in the Manage tabs), and the four views
// built against a small stand-in DOM and a stubbed fetch (ruling B7).
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import {
  EMPTY_TEXT,
  FILTERED_TEXT,
  formatWhen,
  formatClock,
  formatDateOnly,
  formatDuration,
  ratioText,
  sortRows,
  freshnessLine,
  assignmentText,
  emptyNote,
  refreshText,
  eventPlayText,
  removedText,
  timedFromText,
  NO_STARTERS_TEXT,
  NO_ATTEMPTS_TEXT,
  NO_PEOPLE_TEXT,
} from "../../web/views/insights_format.js";
import "./fake_dom.mjs";
import { adminNav } from "../../web/ui.js";
import { splitHash } from "../../web/links.js";
import * as api from "../../web/api.js";
import { insightsCoursesView, insightsFunnelView, insightsLessonView, insightsPeopleView, resetInsightsFilters, insightsRoute, lessonHref, funnelHref, peopleHref } from "../../web/views/manage_insights.js";

const FORMAT_SRC = fs.readFileSync(new URL("../../web/views/insights_format.js", import.meta.url), "utf8");
const VIEWS_SRC = fs.readFileSync(new URL("../../web/views/manage_insights.js", import.meta.url), "utf8");
const APP_SRC = fs.readFileSync(new URL("../../web/app.js", import.meta.url), "utf8");

const AT = 1_800_000_000;

// ---------- times and dates ----------

test("formatWhen uses the viewer's zone, never a fixed one", () => {
  const ny = formatWhen(AT, { timeZone: "America/New_York" });
  const syd = formatWhen(AT, { timeZone: "Australia/Sydney" });
  assert.notEqual(ny, syd, "the same instant reads differently in two zones");
  assert.equal(formatWhen(AT), new Date(AT * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" }));
  assert.equal(formatWhen(null), "—");
  assert.equal(formatClock(AT, { timeZone: "UTC", locale: "en" }), new Intl.DateTimeFormat("en", { timeStyle: "short", timeZone: "UTC" }).format(AT * 1000));
  assert.equal(formatClock(AT), new Date(AT * 1000).toLocaleTimeString(undefined, { timeStyle: "short" }));
});

test("insights_format.js fixes no zone or locale, apart from the date-only helper", () => {
  assert.ok(!FORMAT_SRC.includes('"Australia/'), "no Australian zone");
  assert.ok(!/["']en-AU["']/.test(FORMAT_SRC), "no fixed locale");
  const a = FORMAT_SRC.indexOf("export function formatDateOnly(");
  assert.ok(a >= 0, "the date-only helper is named");
  const b = FORMAT_SRC.indexOf("\n}\n", a);
  const helper = FORMAT_SRC.slice(a, b);
  assert.ok(helper.includes('timeZone: "UTC"'), "a calendar date is read in UTC");
  const rest = FORMAT_SRC.slice(0, a) + FORMAT_SRC.slice(b);
  assert.ok(!rest.includes('"UTC"'), "UTC appears nowhere else");
  // The views format through the helpers only.
  for (const lit of ['"UTC"', '"Australia/', "en-AU", "timeZone"]) assert.ok(!VIEWS_SRC.includes(lit), `manage_insights.js holds no ${lit}`);
});

test("server and course strings are set as text, never as markup", () => {
  for (const src of [FORMAT_SRC, VIEWS_SRC]) {
    assert.ok(!/innerHTML|outerHTML|insertAdjacentHTML/.test(src));
  }
});

test("a due date is a calendar date, the same day in every zone", () => {
  const want = new Intl.DateTimeFormat("en", { dateStyle: "medium", timeZone: "UTC" }).format(Date.UTC(2026, 9, 22));
  assert.equal(formatDateOnly("2026-10-22", { locale: "en" }), want);
  assert.match(want, /22/);
  assert.equal(formatDateOnly("not a date"), "not a date");
  assert.equal(formatDateOnly(null), "");
});

// ---------- numbers ----------

test("small numbers print counts only", () => {
  assert.equal(ratioText({ n: 2, d: 3, pct: null }), "2 of 3");
  assert.equal(ratioText({ n: 4, d: 6, pct: 67 }), "67% (4 of 6)");
  assert.equal(ratioText({ n: 0, d: 0, pct: null }), "—");
  assert.equal(ratioText(null), "—");
});

test("durations read as days and hours", () => {
  const en = { locale: "en" };
  assert.equal(formatDuration(90_000, en), "1 day 1 hour");
  assert.equal(formatDuration(2 * 86_400 + 3 * 3_600, en), "2 days 3 hours");
  assert.equal(formatDuration(86_400, en), "1 day");
  assert.equal(formatDuration(5 * 3_600 + 7 * 60, en), "5 hours 7 minutes");
  assert.equal(formatDuration(3_600, en), "1 hour");
  assert.equal(formatDuration(120, en), "2 minutes");
  assert.equal(formatDuration(59, en), "0 minutes");
  assert.equal(formatDuration(-30, en), "0 minutes", "a negative duration is clamped");
  assert.equal(formatDuration(null), "—");
  assert.equal(formatDuration(undefined), "—");
  // Plain words when Intl has no units read the same in English.
  assert.equal(formatDuration(90_000, { ...en, units: false }), "1 day 1 hour");
  assert.equal(formatDuration(2 * 86_400 + 3 * 3_600, { units: false }), "2 days 3 hours");
});

test("sorting is stable and keeps nulls last", () => {
  const rows = [
    { id: "a", v: 2 },
    { id: "b", v: null },
    { id: "c", v: 1 },
    { id: "d", v: 2 },
    { id: "e", v: undefined },
    { id: "f", v: 1 },
  ];
  const ids = (rs) => rs.map((r) => r.id).join("");
  assert.equal(ids(sortRows(rows, "v", "asc")), "cfadbe");
  assert.equal(ids(sortRows(rows, "v", "desc")), "adcfbe", "ties keep their order, nulls still last");
  assert.equal(ids(rows), "abcdef", "the input is left as it was");
  const names = [{ n: "bob" }, { n: "Ann" }, { n: null }, { n: "carl" }];
  assert.deepEqual(
    sortRows(names, (r) => r.n, "asc").map((r) => r.n),
    ["Ann", "bob", "carl", null],
  );
  assert.deepEqual(
    sortRows(names, (r) => r.n, "desc").map((r) => r.n),
    ["carl", "bob", "Ann", null],
  );
});

// ---------- assignments ----------

test("overdue is judged against the viewer's own date", () => {
  const today = "2026-10-23";
  const late = assignmentText({ status: "in_progress", due_on: "2026-10-22", due: true }, today);
  assert.equal(late.overdue, true);
  assert.equal(late.status, "In progress");
  assert.match(late.text, /overdue/);
  assert.ok(late.text.includes(formatDateOnly("2026-10-22")), "the due date is shown");
  const finished = assignmentText({ status: "done", due_on: "2026-10-22", due: false }, today);
  assert.equal(finished.overdue, false);
  assert.doesNotMatch(finished.text, /overdue/);
  const ahead = assignmentText({ status: "not_started", due_on: "2026-10-24", due: true }, today);
  assert.equal(ahead.overdue, false, "tomorrow isn't overdue");
  const undated = assignmentText({ status: "chapters_missing", due_on: null, due: false }, today);
  assert.equal(undated.text, "Chapters missing");
});

// ---------- empty, filtered and failed ----------

test("an empty view says so; a filtered one says so differently; a failed one never does", async () => {
  assert.equal(emptyNote({ rows_read: 0 }, 0), EMPTY_TEXT);
  assert.equal(emptyNote({ rows_read: 0 }, 0, { filtered: true }), EMPTY_TEXT);
  assert.equal(emptyNote({ rows_read: 12 }, 0, { filtered: true, none: "x" }), FILTERED_TEXT);
  assert.equal(emptyNote({ rows_read: 12 }, 0, { filtered: false, none: "x" }), "x", "no filter on: the screen's own words");
  assert.equal(emptyNote({ rows_read: 12 }, 3, { filtered: true }), null);
  assert.equal(EMPTY_TEXT, "No progress recorded yet");
  assert.equal(FILTERED_TEXT, "No one matches these filters");

  const empty = await render(() => insightsPeopleView({}, ctx()), { people: peopleBody({ meta: meta({ rows_read: 0 }), people: [] }) });
  assert.ok(textOf(empty.node).includes(EMPTY_TEXT));
  assert.ok(!textOf(empty.node).includes(FILTERED_TEXT));

  const filtered = await render(() => insightsPeopleView({ course: "demo" }, ctx()), { people: peopleBody({ meta: meta({ rows_read: 40 }), people: [] }) });
  assert.ok(textOf(filtered.node).includes(FILTERED_TEXT), "the course filter is on");
  assert.ok(!textOf(filtered.node).includes(EMPTY_TEXT));

  const nobody = await render(() => insightsPeopleView({}, ctx()), { people: peopleBody({ meta: meta({ rows_read: 40 }), people: [] }) });
  assert.ok(textOf(nobody.node).includes(NO_PEOPLE_TEXT));
  assert.ok(!textOf(nobody.node).includes(FILTERED_TEXT), "no filter on, so the filters aren't blamed");

  const failed = await render(() => insightsPeopleView({}, ctx()), { people: { status: 500, body: { error: "Something went wrong on the server." } } });
  const t = textOf(failed.node);
  assert.ok(t.includes("Something went wrong on the server."));
  assert.ok(!t.includes(EMPTY_TEXT), "an error never reads as no progress");
  assert.ok(!t.includes(FILTERED_TEXT));
  assert.ok(find(failed.node, (n) => n.attrs && n.attrs.role === "alert"), "the error is an errorBox");
});

// ---------- freshness ----------

test("the freshness line reports unreadable rows", () => {
  const opts = { timeZone: "UTC", locale: "en" };
  const clock = formatClock(AT, opts);
  assert.deepEqual(freshnessLine({ meta: meta() }, opts), [`Computed ${clock}`]);
  assert.deepEqual(freshnessLine({ meta: meta({ skipped_rows: 3 }) }, opts), [`Computed ${clock}`, "3 events couldn't be read and are left out"]);
  assert.deepEqual(freshnessLine({ meta: meta({ skipped_rows: 1 }) }, opts), [`Computed ${clock}`, "1 event couldn't be read and is left out"]);
  assert.deepEqual(freshnessLine({ meta: meta({ anomalies: { shared_sets: 1, unlinked_ids: 2 } }) }, opts), [`Computed ${clock}`, "Some progress links need a look (3)"]);
});

test("a refresh too soon says when to try again", () => {
  assert.equal(refreshText({ status: 429, retryAfter: 12, message: "x" }), "Refreshed recently — try again in 12 s");
  assert.equal(refreshText({ status: 500, message: "Something went wrong" }), "Something went wrong");
});

test("the courses screen's notes read as the spec words them", () => {
  assert.equal(eventPlayText({ tables: 4, events: 2 }), "Also played by 4 tables in 2 events (not counted above)");
  assert.equal(eventPlayText({ tables: 1, events: 1 }), "Also played by 1 table in 1 event (not counted above)");
  assert.equal(eventPlayText({ tables: 0, events: 0 }), null);
  assert.equal(removedText(3), "3 removed courses (not shown)");
  assert.equal(removedText(1), "1 removed course (not shown)");
  assert.equal(removedText(0), null);
  assert.equal(timedFromText(4, 2), "Measured from opening the lesson for 4 people, from their first try for 2");
  assert.equal(timedFromText(1, 1), "Measured from opening the lesson for 1 person, from their first try for 1");
  assert.equal(timedFromText(0, 0), null);
});

// ---------- the API ----------

test("the CSV link carries the screen's filters", () => {
  assert.equal(api.insightsCsvHref("people", { course: "demo", includeDisabled: true }), "/api/manage/insights/people?course=demo&include_disabled=true&format=csv");
  assert.equal(api.insightsCsvHref("courses", { includeStaff: true }), "/api/manage/insights/courses?include_staff=true&format=csv");
  assert.equal(api.insightsCsvHref("funnel", { course: "a b/c" }), "/api/manage/insights/courses/a%20b%2Fc?format=csv");
  assert.equal(api.insightsCsvHref("lesson", { course: "demo", key: "L 1", part: "reasons", includeDisabled: true, includeStaff: true }), "/api/manage/insights/courses/demo/lessons/L%201?part=reasons&include_disabled=true&include_staff=true&format=csv");
  assert.equal(api.insightsCsvHref("lesson", { course: "demo", key: "L1" }), "/api/manage/insights/courses/demo/lessons/L1?format=csv");
  // A course filter belongs to People alone; a part to a lesson alone.
  assert.equal(api.insightsCsvHref("courses", { course: "demo", part: "stuck" }), "/api/manage/insights/courses?format=csv");
  assert.throws(() => api.insightsCsvHref("nope", {}));
});

test("the Insights calls ask for the routes Task 7 serves", async () => {
  const calls = [];
  const was = globalThis.fetch;
  globalThis.fetch = async (path, init) => {
    calls.push(`${init.method} ${path}`);
    return new Response("{}", { status: 200, headers: { "content-type": "application/json" } });
  };
  try {
    await api.insightsCourses({ includeStaff: true });
    await api.insightsFunnel("a b", { includeDisabled: true });
    await api.insightsLesson("demo", "L/2", {});
    await api.insightsPeople({ course: "demo", includeDisabled: true, includeStaff: true });
    await api.insightsPeople({});
    await api.insightsRefresh();
  } finally {
    globalThis.fetch = was;
  }
  assert.deepEqual(calls, [
    "GET /api/manage/insights/courses?include_staff=true",
    "GET /api/manage/insights/courses/a%20b?include_disabled=true",
    "GET /api/manage/insights/courses/demo/lessons/L%2F2",
    "GET /api/manage/insights/people?course=demo&include_disabled=true&include_staff=true",
    "GET /api/manage/insights/people",
    "POST /api/manage/insights/refresh",
  ]);
});

test("a refresh within 30 s fails with the server's Retry-After", async () => {
  const was = globalThis.fetch;
  globalThis.fetch = async () => new Response(JSON.stringify({ error: "refreshed 3 s ago" }), { status: 429, headers: { "retry-after": "27" } });
  try {
    await assert.rejects(api.insightsRefresh(), (e) => e.status === 429 && e.retryAfter === 27 && refreshText(e) === "Refreshed recently — try again in 27 s");
  } finally {
    globalThis.fetch = was;
  }
});

// ---------- navigation ----------

test("adminNav lists Insights last", () => {
  const facilitator = { role: "server", id: "u1", roles: ["facilitator"] };
  const tabs = walk(adminNav("insights", facilitator)).filter((n) => n.tag === "a");
  assert.deepEqual(
    tabs.map((a) => [a.textContent, a.getAttribute("href")]).at(-1),
    ["Insights", "#/admin/insights"],
  );
  assert.deepEqual(
    tabs.map((a) => a.textContent),
    ["Courses", "Groups", "Updates", "Sources", "Insights"],
  );
  assert.equal(tabs.at(-1).getAttribute("aria-current"), "page");
});

test("the four Insights routes match their hashes, encoded / and # included", () => {
  const route = (hash) => {
    const { parts, params } = splitHash(hash);
    const r = insightsRoute(parts, params);
    return r && { view: r.view, params: r.params };
  };
  assert.deepEqual(route("#/admin/insights"), { view: insightsCoursesView, params: {} });
  assert.deepEqual(route("#/admin/insights/people"), { view: insightsPeopleView, params: { course: "" } });
  assert.deepEqual(route("#/admin/insights/people?course=a%20b"), { view: insightsPeopleView, params: { course: "a b" } });
  assert.deepEqual(route("#/admin/insights/c/de%2Fmo"), { view: insightsFunnelView, params: { course: "de/mo" } });
  assert.deepEqual(route("#/admin/insights/c/demo/l/L%2F1%231"), { view: insightsLessonView, params: { course: "demo", key: "L/1#1" } });
  // The links the screens build come back as what they name.
  assert.deepEqual(route(lessonHref("c/1", "k#?/2")), { view: insightsLessonView, params: { course: "c/1", key: "k#?/2" } });
  assert.deepEqual(route(funnelHref("x?y")), { view: insightsFunnelView, params: { course: "x?y" } });
  assert.deepEqual(route(peopleHref("p&q")), { view: insightsPeopleView, params: { course: "p&q" } });
  for (const bad of ["#/admin/insights/c", "#/admin/insights/c/demo/l", "#/admin/insights/c/demo/x/L1", "#/admin/insights/nope", "#/admin/courses"]) {
    assert.equal(route(bad), null, bad);
  }
  assert.match(APP_SRC, /insightsRoute\(parts, params\)/, "app.js routes through the matcher");
  assert.match(APP_SRC, /return splitHash\(location\.hash\)/, "and splits the hash the same way");
});

// ---------- the views, on a stand-in DOM ----------

const settle = async () => {
  for (let i = 0; i < 8; i++) await new Promise((r) => setImmediate(r));
};

function walk(n, out = []) {
  out.push(n);
  for (const c of n.children || []) walk(c, out);
  return out;
}
const find = (n, pred) => walk(n).find(pred);
const findAll = (n, pred) => walk(n).filter(pred);
const textOf = (n) => n.textContent;
const byTag = (n, tag) => findAll(n, (x) => x.tag === tag);
const button = (n, label) => find(n, (x) => x.tag === "button" && x.textContent.includes(label));
const rowsOf = (n) => byTag(n, "tbody").flatMap((tb) => tb.children.filter((c) => c.tag === "tr"));

function meta(over = {}) {
  return { computed_at: AT, rows_read: 10, skipped_rows: 0, anomalies: { shared_sets: 0, unlinked_ids: 0 }, ...over };
}
const ctx = () => ({ live: () => true, onLeave() {} });
const ratio = (n, d) => ({ n, d, pct: d >= 5 ? Math.round((n * 100) / d) : null });

function coursesBody(over = {}) {
  const row = (id, title, a30, extra = {}) => ({
    id,
    title,
    visibility: null,
    started: 6,
    finished: 3,
    completion: ratio(3, 6),
    median_finish_secs: 90_000,
    active_7d: 1,
    active_30d: a30,
    stopped: 0,
    event_play: { tables: 0, events: 0 },
    ...extra,
  });
  return {
    meta: meta(),
    removed_courses: 2,
    courses: [row("a", "Alpha", 1), row("b", "<b>Bravo</b>", 5, { visibility: "only 1 group", event_play: { tables: 4, events: 2 } }), row("c", "Charlie", 3)],
    ...over,
  };
}

function funnelBody(over = {}) {
  return {
    meta: meta(),
    course: { id: "demo", title: "Demo Course", version: "1.2.0", active_since: AT },
    starters: 6,
    older_version_people: 2,
    rows: [
      { key: "L1", title: "Lesson L1", chapter_title: "Start", passed: ratio(6, 6), stuck: 0, stall: false },
      { key: "L2", title: "Lesson L2", chapter_title: "Start", passed: ratio(2, 6), stuck: 3, stall: true },
      { key: "L3", title: "Lesson L3", chapter_title: "Start", passed: ratio(1, 6), stuck: 0, stall: false },
    ],
    stall_points: ["L2"],
    ...over,
  };
}

function lessonBody(over = {}) {
  return {
    meta: meta(),
    course_id: "demo",
    key: "L2",
    title: "Lesson L2",
    revision: 2,
    revision_since: AT - 86_400,
    pass_rate: ratio(4, 6),
    attempts_median: 2.5,
    first_time: ratio(1, 4),
    abp_approximate: true,
    hint_rate: ratio(1, 6),
    reveal_rate: ratio(2, 6),
    needed_answer: ratio(1, 4),
    reasons: [{ label: "Wrong answer", attempts: 7, people: 3 }],
    median_time_secs: 3_600,
    timed_from_open: 3,
    timed_from_first_event: 1,
    stuck: [{ user_id: "u1", display_name: "W".repeat(200), username: "wide", since: AT - 3_600 }],
    ...over,
  };
}

function peopleBody(over = {}) {
  return {
    meta: meta(),
    people: [
      { user_id: "u2", display_name: "Bea", username: "bea", started: 1, finished: 0, stopped: ["demo"], last_active: AT, stuck_on: [{ course: "demo", key: "L2", title: "Lesson L2" }], assignments: [{ assignment_id: "x", course: "demo", status: "in_progress", due_on: "2000-01-01", due: true, done: 1, total: 3 }] },
      { user_id: "u1", display_name: "Al", username: "al", started: 2, finished: 1, stopped: [], last_active: null, stuck_on: [], assignments: [] },
    ],
    ...over,
  };
}

/**
 * Renders `make()` with fetch answering by route: `bodies.courses`,
 * `.funnel`, `.lesson`, `.people`, `.refresh`, each a body (200) or
 * `{status, body, headers}`. Returns the node and the requests made.
 */
async function render(make, bodies) {
  resetInsightsFilters();
  const calls = [];
  const answer = (b) => (b && b.status ? b : { status: 200, body: b });
  globalThis.fetch = async (path, init) => {
    calls.push(`${init.method} ${path}`);
    const p = path.split("?")[0];
    let which;
    if (p === "/api/manage/insights/refresh") which = "refresh";
    else if (p === "/api/manage/insights/courses") which = "courses";
    else if (p.includes("/lessons/")) which = "lesson";
    else if (p.startsWith("/api/manage/insights/courses/")) which = "funnel";
    else if (p === "/api/manage/insights/people") which = "people";
    const a = answer(bodies[which] ?? { status: 404, body: { error: `no stub for ${path}` } });
    return new Response(JSON.stringify(a.body), { status: a.status, headers: { "content-type": "application/json", ...(a.headers || {}) } });
  };
  const node = await make();
  await settle();
  return { node, calls };
}

test("Courses sorts by Active 30 d, descending, and every column header sorts", async () => {
  const { node } = await render(() => insightsCoursesView({}, ctx()), { courses: coursesBody() });
  const firstCells = () => rowsOf(node).map((tr) => tr.children[0].textContent);
  assert.deepEqual(
    firstCells().map((t) => t.replace("only 1 group", "")),
    ["<b>Bravo</b>", "Charlie", "Alpha"],
    "Active 30 d, highest first; a title is text, not markup",
  );
  const heads = byTag(node, "th");
  assert.equal(heads.length, 8);
  assert.ok(heads.every((th) => byTag(th, "button").length === 1), "every header is a sort button");
  assert.equal(find(node, (x) => x.tag === "th" && x.attrs["aria-sort"] === "descending").textContent, "Active 30 d");
  button(node, "Course").fire("click");
  assert.deepEqual(
    firstCells().map((t) => t.replace("only 1 group", "")),
    ["<b>Bravo</b>", "Alpha", "Charlie"],
    "by title: '<' sorts first",
  );
  // The visibility tag sits beside the hidden course's title.
  const tag = find(node, (x) => x.className && x.className.includes("tag") && x.textContent === "only 1 group");
  assert.ok(tag);
  const t = textOf(node);
  assert.ok(t.includes("<b>Bravo</b>: Also played by 4 tables in 2 events (not counted above)"));
  assert.ok(t.includes("2 removed courses (not shown)"));
  // Each row links to its funnel.
  assert.ok(find(node, (x) => x.tag === "a" && x.attrs.href === "#/admin/insights/c/b"));
  // Download CSV carries the filters.
  const csv = find(node, (x) => x.tag === "a" && "download" in x.attrs);
  assert.equal(csv.attrs.href, "/api/manage/insights/courses?format=csv");
});

test("the toggles refetch with the filters and the CSV link follows them", async () => {
  const { node, calls } = await render(() => insightsCoursesView({}, ctx()), { courses: coursesBody() });
  const disabled = button(node, "Include disabled");
  assert.equal(disabled.attrs["aria-pressed"], "false");
  disabled.fire("click");
  await settle();
  button(node, "Include staff").fire("click");
  await settle();
  assert.deepEqual(calls, [
    "GET /api/manage/insights/courses",
    "GET /api/manage/insights/courses?include_disabled=true",
    "GET /api/manage/insights/courses?include_disabled=true&include_staff=true",
  ]);
  assert.equal(button(node, "Include disabled").attrs["aria-pressed"], "true");
  const csv = find(node, (x) => x.tag === "a" && "download" in x.attrs);
  assert.equal(csv.attrs.href, "/api/manage/insights/courses?include_disabled=true&include_staff=true&format=csv");
});

test("Refresh recomputes, and a second within 30 s says when to try again", async () => {
  const bodies = { courses: coursesBody(), refresh: { computed_at: AT + 60 } };
  const { node, calls } = await render(() => insightsCoursesView({}, ctx()), bodies);
  button(node, "Refresh").fire("click");
  await settle();
  assert.deepEqual(calls.slice(1), ["POST /api/manage/insights/refresh", "GET /api/manage/insights/courses"]);
  bodies.refresh = { status: 429, body: { error: "too soon" }, headers: { "retry-after": "17" } };
  button(node, "Refresh").fire("click");
  await settle();
  assert.ok(textOf(node).includes("Refreshed recently — try again in 17 s"));
});

test("the funnel lists stall points first, prints every number beside its bar, and notes the update", async () => {
  const { node } = await render(() => insightsFunnelView({ course: "demo" }, ctx()), { funnel: funnelBody() });
  const t = textOf(node);
  const stallAt = t.indexOf("Possible stall points");
  assert.ok(stallAt >= 0 && stallAt < t.indexOf("Passed"), "stall points come before the table");
  assert.deepEqual(
    rowsOf(node).map((tr) => tr.children[0].textContent.includes("Lesson L")),
    [true, true, true],
  );
  assert.deepEqual(
    rowsOf(node).map((tr) => /Lesson (L\d)/.exec(tr.children[0].textContent)[1]),
    ["L1", "L2", "L3"],
    "course order",
  );
  const bars = findAll(node, (x) => x.className === "bar");
  assert.equal(bars.length, 3);
  assert.ok(bars.every((b) => b.attrs["aria-hidden"] === "true" && b.children[0].tag === "span"));
  assert.ok(t.includes("33% (2 of 6)"), "the number is printed, not only drawn");
  assert.ok(t.includes(`Updated to 1.2.0 on `) && t.includes("; finishes before then may have dropped"));
  assert.ok(find(node, (x) => x.tag === "a" && x.attrs.href === "#/admin/insights/c/demo/l/L2"));
  assert.equal(find(node, (x) => x.tag === "a" && "download" in x.attrs).attrs.href, "/api/manage/insights/courses/demo?format=csv");
});

test("a funnel with nobody on an older version has no update note", async () => {
  const { node } = await render(() => insightsFunnelView({ course: "demo" }, ctx()), { funnel: funnelBody({ older_version_people: 0, stall_points: [] }) });
  assert.ok(!textOf(node).includes("Updated to"));
  assert.ok(!textOf(node).includes("Possible stall points"));
});

test("an unknown course shows the server's message, not an empty funnel", async () => {
  const { node } = await render(() => insightsFunnelView({ course: "gone" }, ctx()), { funnel: { status: 404, body: { error: 'no course "gone"' } } });
  assert.ok(textOf(node).includes('no course "gone"'));
  assert.ok(!textOf(node).includes(EMPTY_TEXT));
});

test("lesson detail labels approximate figures, says how time was measured, and lists who is stuck", async () => {
  const { node } = await render(() => insightsLessonView({ course: "demo", key: "L2" }, ctx()), { lesson: lessonBody() });
  const t = textOf(node);
  assert.ok(t.includes("approximate"));
  assert.ok(t.includes("Measured from opening the lesson for 3 people, from their first try for 1"));
  assert.ok(t.includes("revision 2 since "));
  assert.ok(t.includes("Wrong answer"));
  assert.ok(t.includes("W".repeat(200)), "the stuck person is named");
  const csv = findAll(node, (x) => x.tag === "a" && "download" in x.attrs).map((a) => a.attrs.href);
  assert.deepEqual(csv, [
    "/api/manage/insights/courses/demo/lessons/L2?part=figures&format=csv",
    "/api/manage/insights/courses/demo/lessons/L2?part=reasons&format=csv",
    "/api/manage/insights/courses/demo/lessons/L2?part=stuck&format=csv",
  ]);
  // A long name wraps inside its cell.
  assert.ok(find(node, (x) => x.tag === "td" && x.className.includes("name-cell") && x.textContent.includes("WWWW")));
});

test("lesson detail at the first revision and with exact figures says neither", async () => {
  const { node } = await render(() => insightsLessonView({ course: "demo", key: "L2" }, ctx()), { lesson: lessonBody({ revision: 1, abp_approximate: false, stuck: [] }) });
  const t = textOf(node);
  assert.ok(!t.includes("approximate"));
  assert.ok(!t.includes("revision 1"));
  assert.ok(t.includes("No one is stuck here"));
});

// ---------- adventures (Phase 6 Task 7) ----------

function storyBlock(over = {}) {
  return {
    endings: [
      { id: "waited", kind: "fatal", people: 1200, times: 3400 },
      { id: "fix", kind: "good", people: 2, times: 3 },
      { id: "deleted", kind: "fatal", people: 0, times: 0 },
    ],
    wrong_turns: [{ decisive: "channel", ending: "waited", times: 3400 }],
    abandoned: { people: 3, fatal_before: { 10: 1, 2: 2 }, median_fatal_before: 2, last_ending: [{ id: "waited", people: 2 }] },
    ...over,
  };
}

test("a story lesson's detail shows Endings, Common wrong turns and Abandoned", async () => {
  const { node } = await render(() => insightsLessonView({ course: "adv", key: "01" }, ctx()), { lesson: lessonBody({ story: storyBlock() }) });
  const t = textOf(node);
  for (const heading of ["Endings", "Common wrong turns", "Abandoned"]) {
    assert.ok(byTag(node, "h2").some((x) => x.textContent === heading), heading);
  }
  const row = (first) => rowsOf(node).find((tr) => tr.children[0].textContent === first);
  const nf = new Intl.NumberFormat();
  assert.deepEqual(row("waited").children.map(textOf), ["waited", "Fatal", nf.format(1200), nf.format(3400)]);
  assert.deepEqual(row("fix").children.map(textOf), ["fix", "Good", "2", "3"]);
  assert.deepEqual(row("channel").children.map(textOf), ["channel", "waited", nf.format(3400)]);
  assert.ok(t.includes("3 people abandoned it, after a median of 2 fatal endings"));
  // The distribution in number order, 2 before 10.
  const fatalRows = rowsOf(node).filter((tr) => tr.children.length === 2 && /^\d/.test(tr.children[0].textContent));
  assert.deepEqual(fatalRows.map((tr) => tr.children.map(textOf)), [["2", "2"], ["10", "1"]]);
  // Every new table scrolls in its own box, and the scene ids wrap.
  const tables = byTag(node, "table");
  assert.ok(tables.length >= 7, `${tables.length} tables`);
  assert.ok(byTag(node, "table").every((tb) => find(node, (x) => x.className === "table-scroll" && x.children.includes(tb))));
  assert.equal(row("waited").children[0].className, "name-cell");
});

test("a story lesson nobody abandoned or failed says so", async () => {
  const story = storyBlock({ wrong_turns: [], abandoned: { people: 0, fatal_before: {}, median_fatal_before: 0, last_ending: [] } });
  const { node } = await render(() => insightsLessonView({ course: "adv", key: "01" }, ctx()), { lesson: lessonBody({ story }) });
  const t = textOf(node);
  assert.ok(t.includes("No fatal endings yet"));
  assert.ok(t.includes("No one has abandoned this lesson"));
});

test("an ordinary lesson's detail has no story sections", async () => {
  const { node } = await render(() => insightsLessonView({ course: "demo", key: "L2" }, ctx()), { lesson: lessonBody() });
  assert.ok(!byTag(node, "h2").some((x) => ["Endings", "Common wrong turns", "Abandoned"].includes(x.textContent)));
});

test("the funnel shows Abandoned only when a story lesson is in it", async () => {
  const rows = [
    { key: "01", title: "Orders", chapter_title: "Case", passed: ratio(1, 6), stuck: 0, stall: false, abandoned: 1234 },
    { key: "L2", title: "Lesson L2", chapter_title: "Start", passed: ratio(2, 6), stuck: 3, stall: false },
  ];
  let r = await render(() => insightsFunnelView({ course: "adv" }, ctx()), { funnel: funnelBody({ rows, stall_points: [] }) });
  assert.ok(byTag(r.node, "th").some((x) => x.textContent === "Abandoned"));
  const cells = rowsOf(r.node).map((tr) => tr.children.map(textOf));
  assert.equal(cells[0][3], new Intl.NumberFormat().format(1234));
  assert.equal(cells[1][3], "—", "an ordinary lesson has no abandoned figure");
  r = await render(() => insightsFunnelView({ course: "demo" }, ctx()), { funnel: funnelBody() });
  assert.ok(!byTag(r.node, "th").some((x) => x.textContent === "Abandoned"));
});

test("People sorts by name, filters by course, and shows assignments with overdue", async () => {
  const { node, calls } = await render(() => insightsPeopleView({}, ctx()), { people: peopleBody(), courses: coursesBody() });
  assert.deepEqual(
    rowsOf(node).map((tr) => tr.children[0].textContent),
    ["Al", "Bea"],
    "by name, not worst first",
  );
  const t = textOf(node);
  assert.ok(t.includes("overdue"));
  assert.ok(t.includes("In progress"));
  assert.ok(find(node, (x) => x.tag === "a" && x.attrs.href === "#/admin/insights/c/demo/l/L2"), "stuck on links to the lesson");
  const select = find(node, (x) => x.tag === "select");
  assert.ok(select, "a course filter");
  select.value = "b";
  select.fire("change");
  await settle();
  assert.equal(calls.at(-1), "GET /api/manage/insights/people?course=b");
  assert.equal(find(node, (x) => x.tag === "a" && "download" in x.attrs).attrs.href, "/api/manage/insights/people?course=b&format=csv");
  button(node, "Last active").fire("click");
  assert.deepEqual(
    rowsOf(node).map((tr) => tr.children[0].textContent),
    ["Bea", "Al"],
    "any column sorts; a missing last active goes last",
  );
});

test("an empty funnel or lesson says so in its own words, and blames filters only when one is on", async () => {
  const funnel = (over) => funnelBody({ starters: 0, older_version_people: 0, stall_points: [], rows: [], ...over });
  let r = await render(() => insightsFunnelView({ course: "demo" }, ctx()), { funnel: funnel() });
  assert.ok(textOf(r.node).includes(NO_STARTERS_TEXT));
  assert.ok(!textOf(r.node).includes(FILTERED_TEXT));
  button(r.node, "Include staff").fire("click");
  await settle();
  assert.ok(textOf(r.node).includes(FILTERED_TEXT), "with a toggle on, the filters may be why");
  assert.ok(!textOf(r.node).includes(NO_STARTERS_TEXT));

  const lesson = lessonBody({ pass_rate: { n: 0, d: 0, pct: null }, reasons: [], stuck: [] });
  r = await render(() => insightsLessonView({ course: "demo", key: "L2" }, ctx()), { lesson });
  assert.ok(textOf(r.node).includes(NO_ATTEMPTS_TEXT));
  assert.ok(!textOf(r.node).includes(FILTERED_TEXT));
  button(r.node, "Include disabled").fire("click");
  await settle();
  assert.ok(textOf(r.node).includes(FILTERED_TEXT));
  assert.ok(!textOf(r.node).includes(NO_ATTEMPTS_TEXT));
});

test("a course in the URL that the list doesn't hold is still the select's value", async () => {
  const { node, calls } = await render(() => insightsPeopleView({ course: "gone" }, ctx()), { people: peopleBody(), courses: coursesBody() });
  const select = find(node, (x) => x.tag === "select");
  const options = byTag(select, "option").map((o) => [o.attrs.value, o.textContent]);
  assert.deepEqual(options.at(-1), ["gone", "gone"], "offered by its id");
  assert.equal(options.filter(([v]) => v === "gone").length, 1);
  assert.equal(select.value, "gone");
  assert.ok(calls.includes("GET /api/manage/insights/people?course=gone"));
  // A course the list holds isn't added twice.
  const known = await render(() => insightsPeopleView({ course: "b" }, ctx()), { people: peopleBody(), courses: coursesBody() });
  assert.equal(byTag(find(known.node, (x) => x.tag === "select"), "option").filter((o) => o.attrs.value === "b").length, 1);
});

test("changing People's course keeps it in the address, so Back returns to it", async () => {
  const replaced = [];
  globalThis.history = { replaceState: (...a) => replaced.push(a[2]) };
  try {
    const { node } = await render(() => insightsPeopleView({}, ctx()), { people: peopleBody(), courses: coursesBody() });
    const select = find(node, (x) => x.tag === "select");
    select.value = "a b";
    select.fire("change");
    await settle();
    select.value = "";
    select.fire("change");
    await settle();
  } finally {
    delete globalThis.history;
  }
  assert.deepEqual(replaced, ["#/admin/insights/people?course=a%20b", "#/admin/insights/people"]);
});

test("long names, titles and People's list cells get a readable column", async () => {
  const { node } = await render(() => insightsPeopleView({}, ctx()), { people: peopleBody(), courses: coursesBody() });
  const bea = rowsOf(node).find((tr) => tr.children[0].textContent === "Bea");
  // Name, username, stopped, stuck on and assignments wrap in a name cell; counts and dates don't.
  assert.deepEqual(
    bea.children.map((td) => td.className || ""),
    ["name-cell", "name-cell", "num", "num", "name-cell", "", "name-cell", "name-cell"],
  );
  const css = fs.readFileSync(new URL("../../web/style.css", import.meta.url), "utf8");
  const rule = /\.insights \.name-cell \{ min-width: (\d+)em; \}/.exec(css);
  assert.ok(rule && Number(rule[1]) >= 10 && Number(rule[1]) <= 12, "a 10–12em column");
  assert.match(css, /\.insights \.name-cell, [^{]*\{ overflow-wrap: anywhere; \}/);
});
