// Admin → Insights (#/admin/insights…, Plan 2g, Analytics_Design sections 3.1–3.2):
// Courses, a course's funnel, one lesson's detail, and People. Each screen
// carries the freshness line with Refresh, the Include disabled and
// Include staff toggles, and Download CSV with the screen's filters. Every
// course title, lesson title, failure label and person's name is set as
// text. Times are formatted in the viewer's own locale and time zone by
// insights_format.js. Phone first: tables scroll inside their own box and
// long names wrap, so the page never scrolls sideways.

import * as api from "../api.js";
import { h, errorBox, adminNav, subNav, enc } from "../ui.js";
import {
  DASH,
  EMPTY_TEXT,
  NO_ATTEMPTS_TEXT,
  NO_PEOPLE_TEXT,
  NO_STARTERS_TEXT,
  abandonedText,
  attemptsText,
  assignmentText,
  countText,
  emptyNote,
  endingKindText,
  eventPlayText,
  fatalBeforeRows,
  formatDuration,
  formatWhen,
  freshnessLine,
  plural,
  ratioText,
  refreshText,
  removedText,
  revisionNote,
  sortRows,
  timedFromText,
  versionNote,
} from "./insights_format.js";

// Who is counted, shared by the four screens for the rest of the page's
// life, so a toggle set on Courses still holds on a funnel.
const filters = { includeDisabled: false, includeStaff: false };

/** Puts both toggles back to their defaults (tests). */
export function resetInsightsFilters() {
  filters.includeDisabled = false;
  filters.includeStaff = false;
}

/** Whether a toggle is on: an empty table may then be the filters' doing. */
const toggled = () => filters.includeDisabled || filters.includeStaff;

const HOME = "#/admin/insights";
const PEOPLE = "#/admin/insights/people";
export const funnelHref = (course) => `${HOME}/c/${enc(course)}`;
export const lessonHref = (course, key) => `${funnelHref(course)}/l/${enc(key)}`;
export const peopleHref = (course) => (course ? `${PEOPLE}?course=${enc(course)}` : PEOPLE);

function csvLink(table, params, label = "Download CSV") {
  return h("a", { class: "button csv-link", download: true, href: api.insightsCsvHref(table, { ...filters, ...params }) }, label);
}

/** A bar for a ratio: decoration only, the number is printed beside it. */
function bar(r) {
  const fill = h("span");
  fill.style.width = `${r && r.d ? Math.min(100, Math.max(0, Math.round((r.n / r.d) * 100))) : 0}%`;
  return h("span", { class: "bar", "aria-hidden": "true" }, fill);
}

const note = (text) => (text ? h("p", { class: "meta insights-empty" }, text) : null);

/**
 * A table whose every header is a sort button. `columns` are
 * `{key, label, value(row), cell(row), num, text}`: `value` is what sorts,
 * `cell` what shows (text or nodes), `text` columns start ascending and
 * the rest descending. `state` is `{key, dir}` and is kept across redraws.
 */
function sortableTable(columns, rows, state, caption) {
  const wrap = h("div", { class: "table-scroll" });
  const draw = () => {
    const col = columns.find((c) => c.key === state.key) || columns[0];
    const sorted = sortRows(rows, col.value, state.dir);
    const head = columns.map((c) =>
      h(
        "th",
        { scope: "col", class: c.num ? "num" : null, "aria-sort": c.key === state.key ? (state.dir === "asc" ? "ascending" : "descending") : null },
        h(
          "button",
          {
            type: "button",
            class: "sort-button",
            onclick: () => {
              if (state.key === c.key) state.dir = state.dir === "asc" ? "desc" : "asc";
              else Object.assign(state, { key: c.key, dir: c.text ? "asc" : "desc" });
              draw();
            },
          },
          c.label,
        ),
      ),
    );
    const body = sorted.map((r) => h("tr", {}, ...columns.map((c) => h("td", { class: c.num ? "num" : c.text || c.wide ? "name-cell" : null }, c.cell(r)))));
    wrap.replaceChildren(h("table", {}, caption ? h("caption", { class: "visually-hidden" }, caption) : null, h("thead", {}, h("tr", {}, ...head)), h("tbody", {}, ...body)));
  };
  draw();
  return wrap;
}

/** A table that keeps its rows' order (the funnel, the lesson's lists). */
function plainTable(headers, rows, caption) {
  return h(
    "div",
    { class: "table-scroll" },
    h(
      "table",
      {},
      caption ? h("caption", { class: "visually-hidden" }, caption) : null,
      h("thead", {}, h("tr", {}, ...headers.map(([label, num]) => h("th", { scope: "col", class: num ? "num" : null }, label)))),
      h("tbody", {}, ...rows),
    ),
  );
}

/**
 * A screen's frame: the Admin tabs, `top` (crumbs or Insights tabs), the
 * heading, the toolbar and the body. `load()` fetches the view; `draw(view)`
 * gives `{title, nodes}`. Toggles and Refresh fetch again; an answer that
 * arrives after a newer one was asked for, or after leaving, is dropped.
 * A failure shows its errorBox in the body, never the empty text.
 */
async function screen(ctx, { top, title, extra = [], load, draw }) {
  const heading = h("h1", {}, title);
  const fresh = h("div", { class: "insights-fresh", "aria-live": "polite" });
  const said = h("div", { class: "insights-said", "aria-live": "polite" });
  const body = h("div", { class: "insights-body" });
  const live = () => !ctx || !ctx.live || ctx.live();
  let seq = 0;
  async function reload() {
    const mine = ++seq;
    let view;
    try {
      view = await load();
    } catch (e) {
      if (mine !== seq || !live()) return;
      fresh.replaceChildren();
      body.replaceChildren(errorBox(e));
      return;
    }
    if (mine !== seq || !live()) return;
    fresh.replaceChildren(...freshnessLine(view).map((line, i) => h("p", { class: i ? "insights-warn" : "meta" }, line)));
    const out = draw(view);
    if (out.title) heading.textContent = out.title;
    body.replaceChildren(...out.nodes.filter(Boolean));
  }
  const refresh = h(
    "button",
    {
      type: "button",
      onclick: async () => {
        said.replaceChildren();
        refresh.disabled = true;
        try {
          await api.insightsRefresh();
          await reload();
        } catch (e) {
          said.replaceChildren(e && e.status === 429 ? h("p", { class: "meta" }, refreshText(e)) : errorBox(e));
        } finally {
          refresh.disabled = false;
        }
      },
    },
    "Refresh",
  );
  const toggle = (key, label) => {
    const b = h(
      "button",
      {
        type: "button",
        class: "toggle",
        "aria-pressed": String(filters[key]),
        onclick: () => {
          filters[key] = !filters[key];
          b.setAttribute("aria-pressed", String(filters[key]));
          reload();
        },
      },
      label,
    );
    return b;
  };
  const toolbar = h("div", { class: "insights-toolbar" }, fresh, h("div", { class: "insights-controls" }, refresh, toggle("includeDisabled", "Include disabled"), toggle("includeStaff", "Include staff"), ...extra));
  await reload();
  return { node: h("section", { class: "page manage-page insights" }, adminNav("insights", ctx && ctx.me), top, h("div", { class: "page-head" }, heading), toolbar, said, body), reload };
}

const tabs = (current) =>
  subNav(
    "Insights",
    [
      ["courses", "Courses", HOME],
      ["people", "People", PEOPLE],
    ],
    current,
  );

// ---------- Courses ----------

const COURSE_COLUMNS = [
  {
    key: "title",
    label: "Course",
    text: true,
    value: (c) => c.title,
    cell: (c) => [h("a", { href: funnelHref(c.id) }, c.title), c.visibility ? h("span", { class: "tag tag-visibility" }, c.visibility) : null],
  },
  { key: "started", label: "Started", num: true, value: (c) => c.started, cell: (c) => String(c.started) },
  { key: "finished", label: "Finished", num: true, value: (c) => c.finished, cell: (c) => String(c.finished) },
  { key: "completion", label: "Completion", num: true, value: (c) => (c.completion.d ? c.completion.n / c.completion.d : null), cell: (c) => ratioText(c.completion) },
  { key: "median", label: "Median time to finish", num: true, value: (c) => c.median_finish_secs, cell: (c) => formatDuration(c.median_finish_secs) },
  { key: "active_7d", label: "Active 7 d", num: true, value: (c) => c.active_7d, cell: (c) => String(c.active_7d) },
  { key: "active_30d", label: "Active 30 d", num: true, value: (c) => c.active_30d, cell: (c) => String(c.active_30d) },
  { key: "stopped", label: "Stopped", num: true, value: (c) => c.stopped, cell: (c) => String(c.stopped) },
];

/** `#/admin/insights`: one row per loaded course, busiest first. */
export async function insightsCoursesView(_params, ctx) {
  const sort = { key: "active_30d", dir: "desc" };
  const s = await screen(ctx, {
    top: tabs("courses"),
    title: "Insights",
    load: () => api.insightsCourses(filters),
    draw: (v) => {
      const plays = v.courses.map((c) => [c, eventPlayText(c.event_play)]).filter(([, t]) => t);
      return {
        nodes: [
          note(v.meta.rows_read === 0 ? EMPTY_TEXT : null),
          v.courses.length ? sortableTable(COURSE_COLUMNS, v.courses, sort, "Courses") : note("No courses are loaded."),
          plays.length ? h("ul", { class: "insights-notes" }, ...plays.map(([c, t]) => h("li", { class: "meta" }, `${c.title}: ${t}`))) : null,
          note(removedText(v.removed_courses)),
          h("div", { class: "insights-actions" }, csvLink("courses", {})),
        ],
      };
    },
  });
  return s.node;
}

// ---------- a course's funnel ----------

/** `#/admin/insights/c/<course>`: the lessons in course order, stall points first. */
export async function insightsFunnelView({ course }, ctx) {
  const s = await screen(ctx, {
    top: h("p", { class: "crumbs" }, h("a", { href: HOME }, "Insights")),
    title: "Course funnel",
    load: () => api.insightsFunnel(course, filters),
    draw: (v) => {
      const byKey = new Map(v.rows.map((r) => [r.key, r]));
      const stalls = v.stall_points.map((k) => byKey.get(k)).filter(Boolean);
      // Abandoned is a story lesson's figure: the column shows only when one is here.
      const story = v.rows.some((r) => r.abandoned != null);
      const rows = v.rows.map((r) =>
        h(
          "tr",
          { class: r.stall ? "is-stall" : null },
          h("td", { class: "name-cell" }, h("span", { class: "meta" }, `${r.chapter_title} / `), h("a", { href: lessonHref(v.course.id, r.key) }, r.title)),
          h("td", {}, h("span", { class: "bar-cell" }, bar(r.passed), h("span", { class: "num" }, ratioText(r.passed)))),
          h("td", { class: "num" }, String(r.stuck)),
          story ? h("td", { class: "num" }, r.abandoned == null ? DASH : countText(r.abandoned)) : null,
          h("td", {}, r.stall ? h("span", { class: "tag tag-stall" }, "Possible stall") : ""),
        ),
      );
      return {
        title: v.course.title,
        nodes: [
          h("p", { class: "meta" }, `Version ${v.course.version} · ${plural(v.starters, "person", "people")} started`),
          note(versionNote(v.course, v.older_version_people)),
          note(emptyNote(v.meta, v.starters, { filtered: toggled(), none: NO_STARTERS_TEXT })),
          stalls.length
            ? h(
                "div",
                { class: "stall-points" },
                h("h2", {}, "Possible stall points"),
                h("ul", {}, ...stalls.map((r) => h("li", {}, h("a", { href: lessonHref(v.course.id, r.key) }, r.title), h("span", { class: "meta" }, ` ${ratioText(r.passed)} · ${plural(r.stuck, "person", "people")} stuck`)))),
              )
            : null,
          plainTable(
            [
              ["Lesson"],
              ["Passed"],
              ["Stuck", true],
              ...(story ? [["Abandoned", true]] : []),
              ["Stall"],
            ],
            rows,
            "Lessons in course order",
          ),
          h("div", { class: "insights-actions" }, csvLink("funnel", { course })),
        ],
      };
    },
  });
  return s.node;
}

// ---------- one lesson ----------

/** `#/admin/insights/c/<course>/l/<key>`: a lesson's figures, failure reasons and who is stuck. */
export async function insightsLessonView({ course, key }, ctx) {
  const s = await screen(ctx, {
    top: h("p", { class: "crumbs" }, h("a", { href: HOME }, "Insights"), " / ", h("a", { href: funnelHref(course) }, "Course funnel")),
    title: "Lesson",
    load: () => api.insightsLesson(course, key, filters),
    draw: (v) => {
      const figure = (label, ...value) => h("tr", {}, h("th", { scope: "row" }, label), h("td", {}, ...value));
      const timed = timedFromText(v.timed_from_open, v.timed_from_first_event);
      const figures = [
        figure("Pass rate", ratioText(v.pass_rate)),
        figure("Attempts before pass (median)", attemptsText(v.attempts_median), v.abp_approximate ? h("span", { class: "tag tag-approx" }, "approximate") : null),
        figure("Passed first time", ratioText(v.first_time)),
        figure("Hint rate", ratioText(v.hint_rate)),
        figure("Show answer rate", ratioText(v.reveal_rate)),
        figure("Needed the answer", ratioText(v.needed_answer)),
        figure("Median time", formatDuration(v.median_time_secs), timed ? h("span", { class: "meta timed-from" }, timed) : null),
      ];
      const reasons = v.reasons.map((r) => h("tr", {}, h("td", { class: "name-cell" }, r.label), h("td", { class: "num" }, String(r.attempts)), h("td", { class: "num" }, String(r.people))));
      const stuck = v.stuck.map((p) => h("tr", {}, h("td", { class: "name-cell" }, p.display_name), h("td", { class: "name-cell" }, p.username), h("td", {}, formatWhen(p.since))));
      const params = { course, key };
      return {
        title: v.title,
        nodes: [
          note(revisionNote(v.revision, v.revision_since)),
          note(emptyNote(v.meta, v.pass_rate.d, { filtered: toggled(), none: NO_ATTEMPTS_TEXT })),
          h("div", { class: "table-scroll" }, h("table", { class: "figures" }, h("caption", { class: "visually-hidden" }, "Figures"), h("tbody", {}, ...figures))),
          h("div", { class: "insights-actions" }, csvLink("lesson", { ...params, part: "figures" }, "Download CSV (figures)")),
          h("h2", {}, "Most common failure reasons"),
          reasons.length
            ? plainTable(
                [
                  ["Reason"],
                  ["Failed attempts", true],
                  ["People", true],
                ],
                reasons,
                "Failure reasons",
              )
            : note("No failed attempts"),
          h("div", { class: "insights-actions" }, csvLink("lesson", { ...params, part: "reasons" }, "Download CSV (reasons)")),
          h("h2", {}, "Stuck here"),
          stuck.length
            ? plainTable(
                [
                  ["Name"],
                  ["Username"],
                  ["Since"],
                ],
                stuck,
                "People stuck here",
              )
            : note("No one is stuck here"),
          h("div", { class: "insights-actions" }, csvLink("lesson", { ...params, part: "stuck" }, "Download CSV (stuck)")),
          ...(v.story ? storySections(v.story) : []),
        ],
      };
    },
  });
  return s.node;
}

/**
 * A story lesson's Endings, Common wrong turns and Abandoned
 * (Adventure_Design §3.5). Scene ids are set as text and wrap in their
 * cells; every count is in the viewer's digits.
 */
function storySections(st) {
  const name = (text) => h("td", { class: "name-cell" }, text);
  const num = (n) => h("td", { class: "num" }, countText(n));
  const endings = st.endings.map((e) => h("tr", {}, name(e.id), h("td", {}, endingKindText(e.kind)), num(e.people), num(e.times)));
  const turns = st.wrong_turns.map((w) => h("tr", {}, name(w.decisive), name(w.ending), num(w.times)));
  const a = st.abandoned;
  const before = fatalBeforeRows(a.fatal_before).map((r) => h("tr", {}, num(r.fatal), num(r.people)));
  const last = a.last_ending.map((r) => h("tr", {}, name(r.id), num(r.people)));
  return [
    h("h2", {}, "Endings"),
    plainTable(
      [
        ["Ending"],
        ["Kind"],
        ["People", true],
        ["Times", true],
      ],
      endings,
      "Endings",
    ),
    h("h2", {}, "Common wrong turns"),
    turns.length
      ? plainTable(
          [
            ["Decisive scene"],
            ["Ending"],
            ["Times", true],
          ],
          turns,
          "Common wrong turns",
        )
      : note("No fatal endings yet"),
    h("h2", {}, "Abandoned"),
    h("p", { class: "meta" }, abandonedText(a)),
    before.length
      ? plainTable(
          [
            ["Fatal endings before giving up", true],
            ["People", true],
          ],
          before,
          "Fatal endings before giving up",
        )
      : null,
    last.length
      ? plainTable(
          [
            ["Where they gave up"],
            ["People", true],
          ],
          last,
          "Where they gave up",
        )
      : null,
  ];
}

// ---------- People ----------

/** `#/admin/insights/people[?course=]`: one row per person, by name. */
export async function insightsPeopleView(params, ctx) {
  let course = (params && params.course) || "";
  const titles = new Map();
  const title = (id) => titles.get(id) || id;
  const select = h("select", { id: "insights-course", "aria-label": "Course" }, h("option", { value: "" }, "All courses"));
  select.value = course;
  // The filter's choices: the loaded courses. Without them the screen
  // still works, for every course.
  try {
    const list = await api.insightsCourses(filters);
    for (const c of list.courses) {
      titles.set(c.id, c.title);
      select.append(h("option", { value: c.id }, c.title));
    }
  } catch {
    // Only "All courses".
  }
  // A course the list doesn't hold (removed since, or the list failed):
  // offered by its id, so the select says what the table is filtered by.
  if (course && !titles.has(course)) select.append(h("option", { value: course }, course));
  select.value = course;
  const sort = { key: "name", dir: "asc" };
  const columns = [
    { key: "name", label: "Name", text: true, value: (p) => `${p.display_name} ${p.username}`, cell: (p) => p.display_name },
    { key: "username", label: "Username", text: true, value: (p) => p.username, cell: (p) => p.username },
    { key: "started", label: "Courses started", num: true, value: (p) => p.started, cell: (p) => String(p.started) },
    { key: "finished", label: "Courses finished", num: true, value: (p) => p.finished, cell: (p) => String(p.finished) },
    {
      key: "stopped",
      label: "Stopped",
      wide: true,
      value: (p) => p.stopped.length,
      cell: (p) => (p.stopped.length ? [String(p.stopped.length), h("span", { class: "meta cell-list" }, p.stopped.map(title).join(", "))] : "0"),
    },
    { key: "last_active", label: "Last active", value: (p) => p.last_active, cell: (p) => formatWhen(p.last_active) },
    {
      key: "stuck_on",
      label: "Stuck on",
      wide: true,
      value: (p) => p.stuck_on.length,
      cell: (p) => (p.stuck_on.length ? h("ul", { class: "cell-links" }, ...p.stuck_on.map((s) => h("li", {}, h("a", { href: lessonHref(s.course, s.key) }, `${title(s.course)} › ${s.title}`)))) : DASH),
    },
    {
      key: "assignments",
      label: "Assignments",
      wide: true,
      value: (p) => p.assignments.length,
      cell: (p) =>
        p.assignments.length
          ? h(
              "ul",
              { class: "cell-list" },
              ...p.assignments.map((a) => {
                const t = assignmentText(a);
                return h("li", { class: t.overdue ? "due-overdue" : null }, `${title(a.course)}: ${t.text}`);
              }),
            )
          : DASH,
    },
  ];
  const s = await screen(ctx, {
    top: tabs("people"),
    title: "People",
    extra: [h("div", { class: "insights-filter" }, h("label", { for: "insights-course" }, "Course"), select)],
    load: () => api.insightsPeople({ ...filters, course }),
    draw: (v) => ({
      nodes: [
        note(emptyNote(v.meta, v.people.length, { filtered: toggled() || !!course, none: NO_PEOPLE_TEXT })),
        v.people.length ? sortableTable(columns, v.people, sort, "People") : null,
        h("div", { class: "insights-actions" }, csvLink("people", { course })),
      ],
    }),
  });
  select.addEventListener("change", () => {
    course = select.value;
    // Back from a lesson comes back to this course's People.
    if (globalThis.history && history.replaceState) history.replaceState(null, "", peopleHref(course));
    s.reload();
  });
  return s.node;
}

// ---------- routes ----------

/**
 * The Insights screen for a split hash (`splitHash` in links.js), or null:
 * `{view, params}` for `admin/insights`, `…/people[?course=]`,
 * `…/c/<course>` and `…/c/<course>/l/<key>`.
 */
export function insightsRoute(parts, params = new URLSearchParams()) {
  if (parts[0] !== "admin" || parts[1] !== "insights") return null;
  const [, , a, course, l, key] = parts;
  if (parts.length === 2) return { view: insightsCoursesView, params: {} };
  if (parts.length === 3 && a === "people") return { view: insightsPeopleView, params: { course: params.get("course") || "" } };
  if (parts.length === 4 && a === "c") return { view: insightsFunnelView, params: { course } };
  if (parts.length === 6 && a === "c" && l === "l") return { view: insightsLessonView, params: { course, key } };
  return null;
}
