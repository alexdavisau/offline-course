// Course management (#/admin/courses, Plan 2e Task 10): the courses with their
// version, source, ready update and live events, and the import form (a
// .zip, Validate only, who sees it). An import is vetted in a job; its
// report says per course Installed, Update ready, Already installed or
// Refused, with every diagnostic as `path:line: message`, grouped by file
// and linked to the AUTHORING section where one fits. Each course of a
// library package stands or falls on its own. All text from a course or a
// server is set as text.

import * as api from "../api.js";
import { h, errorBox, adminNav, enc } from "../ui.js";
import { visibilityEditor, visQuery, knownPeople, courseHref, liveLine } from "./manage_course.js";

// ---------- diagnostics (pure) ----------

/** Splits `path:line: message` (or `path: message`); null when it isn't one. */
export function parseDiagnostic(text) {
  const m = /^([^\s:]+?)(?::(\d+))?: ([\s\S]+)$/.exec(String(text));
  if (!m) return null;
  return { file: m[1], line: m[2] ? Number(m[2]) : null, message: m[3] };
}

/**
 * Diagnostics grouped by file, in the order files first appear; each
 * group's items keep their order. Lines that don't name a file go in a
 * group with `file: ""`, first (a file path has no spaces).
 */
export function groupDiagnostics(list) {
  const groups = new Map();
  for (const text of list || []) {
    const d = parseDiagnostic(text);
    const file = d ? d.file : "";
    if (!groups.has(file)) groups.set(file, []);
    groups.get(file).push({ text: String(text), line: d ? d.line : null, message: d ? d.message : String(text) });
  }
  const out = [...groups.entries()].map(([file, items]) => ({ file, items }));
  out.sort((a, b) => (a.file === "" ? -1 : b.file === "" ? 1 : 0));
  return out;
}

/**
 * The AUTHORING section (its number, "2" or "14.2") that explains a
 * diagnostic, or null when none fits.
 */
export function authoringSection(text) {
  const d = parseDiagnostic(text);
  const file = d ? d.file : "";
  const msg = (d ? d.message : String(text)).toLowerCase();
  const base = file.split("/").pop();
  if (/(^|\/)solutions\//.test(file) || /\b(solution|starter)s?\b/.test(msg)) return "9";
  if (/(^|\/)_lib\//.test(file)) return "10";
  if (base === "module.toml") return "2";
  if (base === "_chapter.md") return "3";
  if (base === "lesson.md") {
    if (/\blink|\bheading\b/.test(msg)) return "7";
    if (/\[run\]|\brun\b/.test(msg)) return "6";
    if (/\bcheck/.test(msg)) return "5";
    return "4";
  }
  if (/\.(py|sql|sh|lua)$/.test(base) && /\bcheck/.test(msg)) return "5";
  if (/\bversion\b.*major\.minor\.patch/.test(msg)) return "2";
  if (!file || /\b(package|zip|archive|symbolic link|course id|version)\b/.test(msg)) return "14.2";
  return null;
}

export const authoringHref = (section) => `#/help/authoring?s=${enc(section)}`;

/** The diagnostics as a list per file, each linked to its section. */
export function diagnosticsList(list) {
  const groups = groupDiagnostics(list);
  if (!groups.length) return null;
  return h(
    "div",
    { class: "diagnostics" },
    ...groups.map((g) =>
      h(
        "section",
        { class: "diag-file" },
        g.file ? h("h4", {}, h("code", {}, g.file)) : null,
        h(
          "ul",
          {},
          ...g.items.map((i) => {
            const s = authoringSection(i.text);
            return h("li", {}, h("code", { class: "diag-text" }, i.text), s ? h("a", { class: "diag-help", href: authoringHref(s) }, `AUTHORING section ${s}`) : null);
          }),
        ),
      ),
    ),
  );
}

// ---------- a job's report ----------

export const OUTCOME_LABELS = {
  installed: "Installed",
  ready: "Update ready",
  waiting_for_event: "Update ready",
  noop: "Already installed",
  refused: "Refused",
};

/** What one course's outcome says, on a dry run as what would happen. */
export function outcomeText(outcome, dryRun) {
  const label = OUTCOME_LABELS[outcome] || outcome;
  return dryRun ? `Would be: ${label}` : label;
}

/** The package line: in a library each course stands or falls on its own. */
export function packageLine(courses) {
  if (!courses || courses.length < 2) return null;
  const refused = courses.filter((c) => c.outcome === "refused").length;
  const fine = courses.length - refused;
  return `This package holds ${courses.length} courses. Each stands or falls on its own: ${fine} went through, ${refused} refused.`;
}

/** A job as it stands: progress while vetting, then each course's result. */
export function jobView(job) {
  const box = h("div", { class: "job-report", "data-job-state": job.state });
  if (job.state === "waiting" || job.state === "running") {
    box.append(h("p", { class: "job-progress", role: "status" }, job.lessons_total ? `Vetting… ${job.progress}` : "Vetting…"));
    return box;
  }
  if (job.state === "interrupted") box.append(h("p", { class: "error", role: "alert" }, `The import stopped before the end: ${job.reason}`));
  const courses = (job.report && job.report.courses) || [];
  const line = packageLine(courses);
  if (job.dry_run) box.append(h("p", { class: "meta" }, "Validate only: nothing was installed."));
  if (line) box.append(h("p", { class: "meta" }, line));
  for (const c of courses) {
    box.append(
      h(
        "section",
        { class: `manage-card course-result outcome-${c.outcome}`, "data-course": c.id },
        h("div", { class: "event-card-head" }, h("h3", {}, `${c.id} ${c.version}`), h("span", { class: `tag outcome-tag outcome-${c.outcome}` }, outcomeText(c.outcome, job.dry_run))),
        diagnosticsList(c.diagnostics),
        c.skipped_lessons && c.skipped_lessons.length ? h("details", { class: "skipped" }, h("summary", {}, `${c.skipped_lessons.length} lesson${c.skipped_lessons.length === 1 ? "" : "s"} checked statically only`), h("ul", {}, ...c.skipped_lessons.map((s) => h("li", {}, h("code", {}, s.key), ` ${s.reason}`)))) : null,
        !job.dry_run && c.outcome !== "refused" ? h("a", { class: "button", href: courseHref(c.id) }, "Open the course") : null,
      ),
    );
  }
  const skipped = (job.report && job.report.skipped_files) || [];
  if (skipped.length) box.append(h("details", { class: "skipped" }, h("summary", {}, `${skipped.length} file${skipped.length === 1 ? "" : "s"} outside any course left out`), h("ul", {}, ...skipped.map((f) => h("li", {}, h("code", {}, f))))));
  return box;
}

/** How long to wait before asking again after `failures` failed asks in
 * a row: 1 s, doubling, at most 15 s. */
export function backoffMs(failures) {
  return Math.min(15000, 1000 * 2 ** Math.max(0, failures - 1));
}

/** Whether an error is a lost connection or a passing server fault (worth
 * asking again), not an answer. */
export const transient = (e) => e.status === 0 || e.status === 502 || e.status === 503 || e.status === 504;

/**
 * Follows job `id` into `area` until it ends; resolves with the last job.
 * A lost connection keeps the last view, says so and keeps asking with a
 * back-off: the job carries on in the server meanwhile.
 */
export async function followJob(id, area, ctx, every = 700) {
  let failures = 0;
  let shown = null;
  const lost = h("p", { class: "error job-lost", role: "status" });
  for (;;) {
    let job;
    try {
      job = await api.importJob(id);
    } catch (e) {
      if (!transient(e)) throw e;
      failures += 1;
      if (!ctx.live()) return null;
      lost.textContent = `Lost contact with the server (${e.message}). The import carries on there; still trying…`;
      area.replaceChildren(...[shown, lost].filter(Boolean));
      await new Promise((r) => setTimeout(r, backoffMs(failures)));
      continue;
    }
    failures = 0;
    if (!ctx.live()) return job;
    shown = jobView(job);
    area.replaceChildren(shown);
    if (job.state === "done" || job.state === "interrupted") return job;
    await new Promise((r) => setTimeout(r, every));
  }
}

/** A refusal before any job (422 with diagnostics, 409, 413…). */
export function refusalView(e) {
  return h("div", { class: "job-report" }, errorBox(e), diagnosticsList(e.diagnostics));
}

// ---------- saved answers for deleted courses (Phase 17) ----------

/** The button on a saved-answers notice (PWA design section 3.6). */
export const PURGE_LABEL = "I've permanently deleted it";

const count = (n, one, many) => `${n} ${n === 1 ? one : many}`;

/** The notice's sentence for one course version, around the course id. */
function savedParts(row) {
  const verb = row.answers === 1 ? "is" : "are";
  return [`${count(row.answers, "answer", "answers")} from ${count(row.people, "person", "people")} ${verb} saved for `, row.module_id, ` ${row.module_version}, which was deleted.`];
}

/** The notice's sentence for one course version. */
export function offlineSavedText(row) {
  return savedParts(row).join("");
}

/** What the confirmation asks before the saved answers go for good. */
export function purgeQuestion(row) {
  return `Delete the ${count(row.answers, "saved answer", "saved answers")} for ${row.module_id} ${row.module_version} for good? Answers that arrive for it later are thrown away, unless that version is imported again.`;
}

/**
 * Asks, then deletes the saved answers for `row`'s course version. `d`:
 * `confirm(question)`, `purge(id, version)` (the request), `done()` and
 * `failed(error)`. Resolves true once they are deleted.
 */
export async function purgeSaved(row, d) {
  if (!d.confirm(purgeQuestion(row))) return false;
  try {
    await d.purge(row.module_id, row.module_version);
  } catch (e) {
    d.failed(e);
    return false;
  }
  d.done();
  return true;
}

/** One notice per course version with saved answers, each with its button. */
export function offlineSavedNotices(rows, d) {
  return (rows || []).map((row) => {
    const problem = h("div", { class: "purge-problem", "aria-live": "polite" });
    const button = h("button", { type: "button", class: "outline" }, PURGE_LABEL);
    button.addEventListener("click", async () => {
      button.disabled = true;
      const gone = await purgeSaved(row, { ...d, failed: (e) => problem.replaceChildren(errorBox(e)) });
      if (!gone) button.disabled = false;
    });
    return h(
      "section",
      { class: "manage-card offline-saved-notice", role: "status", "data-course": row.module_id, "data-version": row.module_version },
      // As offlineSavedText, with the course id in bold.
      h("p", {}, ...savedParts(row).map((part, i) => (i === 1 ? h("strong", {}, part) : part))),
      h("div", { class: "card-actions" }, button),
      problem,
    );
  });
}

// ---------- the list ----------

/** Where a course came from. A deployed server ships with no courses; a
 * `kind: "bundled"` course is from a developer's `--modules` folder. */
export function sourceText(c, sources) {
  if (c.kind === "bundled") return "Loaded from --modules";
  if (c.source && c.source.kind === "source") {
    const s = sources.find((x) => x.id === c.source.id);
    return s ? `From GitHub ${s.repo}` : "From a GitHub source";
  }
  return c.imported_by ? `Uploaded by ${c.imported_by}` : "Uploaded";
}

function courseCard(c, sources) {
  const live = liveLine(c.live_events);
  return h(
    "li",
    { class: `manage-card course-card${c.state === "removed" ? " is-removed" : ""}`, "data-course": c.id },
    h(
      "div",
      { class: "event-card-head" },
      h("h2", {}, h("a", { href: courseHref(c.id) }, c.title || c.id)),
      h(
        "span",
        { class: "pill-row" },
        c.state === "removed" ? h("span", { class: "tag tag-fail" }, "Removed") : null,
        c.ready_update ? h("span", { class: "tag tag-update" }, "Update ready") : null,
      ),
    ),
    h("p", { class: "meta" }, c.active_version ? `Version ${c.active_version}` : "Not loaded"),
    h("p", { class: "meta" }, sourceText(c, sources)),
    c.ready_update ? h("p", { class: "meta" }, `Update ready: ${c.ready_update}`) : null,
    live ? h("p", { class: "live-note" }, live) : null,
  );
}

/** What the Courses screen says with no courses (a new server ships with none). */
export const EMPTY_LIBRARY = {
  title: "No courses yet",
  text: "This server has no courses. Import a course package (.zip), or add a GitHub source and import from it.",
  importLabel: "Import course",
  sourceLabel: "Add a source",
  sourceHref: "#/admin/sources",
};

export async function manageCoursesView(_params, ctx) {
  const [{ courses }, srcs, groupList, names, saved] = await Promise.all([
    api.manageCourses(),
    api.sources().then((s) => s.sources).catch(() => []),
    api.groups().then((g) => g.groups).catch(() => []),
    knownPeople(),
    api.offlineSaved().catch(() => []),
  ]);

  // Answers phones sent for deleted courses, each with its button.
  const savedArea = h("div", { class: "offline-saved" });
  const drawSaved = (rows) =>
    savedArea.replaceChildren(
      ...offlineSavedNotices(rows, {
        confirm: (q) => window.confirm(q),
        purge: api.purgeOfflineSaved,
        done: refreshSaved,
      }),
    );
  async function refreshSaved() {
    try {
      const fresh = await api.offlineSaved();
      if (ctx.live()) drawSaved(fresh);
    } catch {
      // Keep the notices shown.
    }
  }
  drawSaved(saved);

  // The import form.
  const file = h("input", { id: "course-zip", type: "file", accept: ".zip,application/zip", required: true });
  const dry = h("input", { id: "validate-only", type: "checkbox", role: "switch" });
  const editor = visibilityEditor({ rule: null, groups: groupList, names, ctx });
  const result = h("div", { class: "import-result", "aria-live": "polite" });
  const go = h("button", { type: "submit", class: "primary" }, "Import course");
  const form = h(
    "form",
    {
      class: "manage-card import-form",
      onsubmit: async (ev) => {
        ev.preventDefault();
        const f = file.files && file.files[0];
        if (!f) return result.replaceChildren(h("p", { class: "error", role: "alert" }, "Choose a course package (.zip) first."));
        const q = new URLSearchParams();
        if (dry.checked) q.set("dry_run", "true");
        const vis = visQuery(editor.value());
        if (vis) q.set("visibility", vis);
        go.disabled = true;
        result.replaceChildren(h("p", { class: "job-progress", role: "status" }, "Sending the package…"));
        try {
          const { job } = await api.uploadCourse(f, q.toString());
          const done = await followJob(job, result, ctx);
          if (!ctx.live() || !done) return;
          if (!done.dry_run) refreshList();
        } catch (e) {
          if (ctx.live()) result.replaceChildren(refusalView(e));
        } finally {
          go.disabled = false;
        }
      },
    },
    h("h2", {}, "Import course"),
    h("div", { class: "field" }, h("label", { for: "course-zip" }, "Course package (.zip)"), file),
    h("label", { class: "switch", for: "validate-only" }, dry, h("span", {}, "Validate only (install nothing)")),
    editor.el,
    h("div", { class: "card-actions" }, go, h("a", { class: "button", href: "#/help/authoring" }, "How to write a course")),
    result,
  );

  const listArea = h("ul", { class: "manage-list" });
  // A new server has no courses: say so, and offer both ways to add one.
  const empty = () =>
    h(
      "li",
      { class: "manage-card empty-library" },
      h("h3", {}, EMPTY_LIBRARY.title),
      h("p", { class: "meta" }, EMPTY_LIBRARY.text),
      h(
        "div",
        { class: "card-actions" },
        h("button", { type: "button", class: "primary", onclick: () => { form.scrollIntoView({ block: "start" }); file.focus(); } }, EMPTY_LIBRARY.importLabel),
        h("a", { class: "button", href: EMPTY_LIBRARY.sourceHref }, EMPTY_LIBRARY.sourceLabel),
      ),
    );
  const drawList = (list) => listArea.replaceChildren(...(list.length ? list.map((c) => courseCard(c, srcs)) : [empty()]));
  async function refreshList() {
    try {
      const fresh = await api.manageCourses();
      if (ctx.live()) drawList(fresh.courses);
    } catch {
      // Keep the list shown.
    }
  }
  drawList(courses);
  return h(
    "section",
    { class: "page manage-page" },
    adminNav("courses", ctx.me),
    h("div", { class: "page-head" }, h("h1", {}, "Courses")),
    savedArea,
    form,
    h("h2", {}, "In the library"),
    listArea,
  );
}
