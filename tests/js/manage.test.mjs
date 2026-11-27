// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// The course management and learner screens' pure rules (Plan 2e Task 10).
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { parseDiagnostic, groupDiagnostics, authoringSection, authoringHref, outcomeText, packageLine, backoffMs, transient, sourceText, EMPTY_LIBRARY } from "../../web/views/manage_courses.js";
import { courseHref, visibilityEditor, visState, visMode, visAdd, visRemove, visRule, visQuery, visSummary, visChanged, activateLabel, liveLine, draftLines, compareVersions, vettingText, coursePageParts, bundledText } from "../../web/views/manage_course.js";
import { dueLabel, daysUntil, localToday, reminderItems, isFinished, DUE_SOON_DAYS, missingText, STATUS_LABELS, reminders, DISMISSED_KEY } from "../../web/views/reminders.js";
import { updateAllPlan, applyBody, waitForCheck, STANDING_LINE } from "../../web/views/manage_updates.js";
import { flightLock } from "../../web/ui.js";
import { tokenText, lastResultText } from "../../web/views/manage_sources.js";
import { findSection, referenceLink } from "../../web/views/authoring.js";
import { splitOffers } from "../../web/views/library.js";

// ---------- diagnostics ----------

test("a diagnostic splits into file, line and message", () => {
  assert.deepEqual(parseDiagnostic("greet@0.1.0/01-a/01-b/lesson.md:6: expected value is empty"), { file: "greet@0.1.0/01-a/01-b/lesson.md", line: 6, message: "expected value is empty" });
  assert.deepEqual(parseDiagnostic("greet@0.1.0/module.toml: unknown key `colour`"), { file: "greet@0.1.0/module.toml", line: null, message: "unknown key `colour`" });
  // A message may hold colons of its own.
  assert.deepEqual(parseDiagnostic("a/lesson.md:3: key: value is wrong"), { file: "a/lesson.md", line: 3, message: "key: value is wrong" });
  assert.equal(parseDiagnostic("the package has no module.toml"), null);
  // A sentence with a colon names no file.
  assert.equal(parseDiagnostic("night-quiz@0.2.0 waits in Updates available: In use by the live event X"), null);
});

test("diagnostics are grouped by file, in the order files first appear", () => {
  const list = [
    "c/01/01/lesson.md:4: unknown check type",
    "c/module.toml: version must be MAJOR.MINOR.PATCH",
    "c/01/01/lesson.md:9: expected value is empty",
    "the package holds no course",
  ];
  const g = groupDiagnostics(list);
  assert.deepEqual(
    g.map((x) => x.file),
    ["", "c/01/01/lesson.md", "c/module.toml"],
    "lines naming no file come first, then files as they first appear",
  );
  assert.deepEqual(
    g[1].items.map((i) => [i.line, i.message]),
    [
      [4, "unknown check type"],
      [9, "expected value is empty"],
    ],
  );
  // Every diagnostic is kept, as written.
  assert.equal(g.flatMap((x) => x.items).length, list.length);
  assert.deepEqual(g[0].items[0].text, "the package holds no course");
  assert.deepEqual(groupDiagnostics([]), []);
  assert.deepEqual(groupDiagnostics(undefined), []);
});

test("each diagnostic links to the AUTHORING section that explains it, where one does", () => {
  assert.equal(authoringSection("c@1.0.0/module.toml: unknown key"), "2");
  assert.equal(authoringSection("c@1.0.0/01/_chapter.md: no title"), "3");
  assert.equal(authoringSection("c@1.0.0/01/01/lesson.md:2: unknown front matter key `chek`"), "4");
  assert.equal(authoringSection("c@1.0.0/01/01/lesson.md:5: check type `regex` is unknown"), "5");
  assert.equal(authoringSection("c@1.0.0/01/01/lesson.md:7: [run] needs a cmd"), "6");
  assert.equal(authoringSection("c@1.0.0/01/01/lesson.md:12: link scheme javascript: is refused"), "7");
  assert.equal(authoringSection("c@1.0.0/01/01/lesson.md: solution fails: total is 7"), "9");
  assert.equal(authoringSection("c@1.0.0/01/01/solutions/main.py: not valid UTF-8"), "9");
  assert.equal(authoringSection("c@1.0.0/01/01/lesson.md:5: missing `## Check` heading"), "7");
  assert.equal(authoringSection("c@1.0.0/_lib/checkkit.py: missing"), "10");
  assert.equal(authoringSection("bad.zip: a symbolic link is refused"), "14.2");
  assert.equal(authoringSection('c@1.0: version "1.0" must be MAJOR.MINOR.PATCH (no leading zeros, no pre-release)'), "2");
  assert.equal(authoringSection("the package holds no course"), "14.2");
  assert.equal(authoringSection("c@1.0.0/notes.txt: unexpected file"), null);
});

test("outcomes read as the brief names them, and a dry run as what would happen", () => {
  assert.equal(outcomeText("installed", false), "Installed");
  assert.equal(outcomeText("ready", false), "Update ready");
  assert.equal(outcomeText("waiting_for_event", false), "Update ready");
  assert.equal(outcomeText("noop", false), "Already installed");
  assert.equal(outcomeText("refused", false), "Refused");
  assert.equal(outcomeText("installed", true), "Would be: Installed");
  assert.equal(packageLine([{ outcome: "installed" }]), null);
  assert.equal(packageLine([{ outcome: "installed" }, { outcome: "refused" }, { outcome: "noop" }]), "This package holds 3 courses. Each stands or falls on its own: 2 went through, 1 refused.");
});

// ---------- the due-date label ----------

test("due dates are counted in whole days against the viewer's own date", () => {
  assert.equal(daysUntil("2026-10-22", "2026-10-21"), 1);
  assert.equal(daysUntil("2026-10-21", "2026-10-21"), 0);
  assert.equal(daysUntil("2026-10-18", "2026-10-21"), -3);
  // Across the end of daylight saving and a month.
  assert.equal(daysUntil("2026-04-06", "2026-04-04"), 2);
  assert.equal(daysUntil("2026-11-01", "2026-10-31"), 1);
  assert.equal(daysUntil("not a date", "2026-10-21"), null);
  // The local date, not UTC's: 9 a.m. in Sydney on the 21st is still the
  // 20th in UTC, and the label must follow the viewer.
  const local = new Date(2026, 9, 21, 0, 30);
  assert.equal(localToday(local), "2026-10-21");
});

test("the due label says overdue, due soon (up to three days) or just the date", () => {
  const today = "2026-10-21";
  assert.equal(DUE_SOON_DAYS, 3);
  assert.deepEqual(dueLabel(null, today), { kind: null, text: "" });
  assert.equal(dueLabel("2026-10-20", today).kind, "overdue");
  assert.match(dueLabel("2026-10-20", today).text, /^Overdue: was due yesterday/);
  assert.match(dueLabel("2026-10-14", today).text, /^Overdue: was due .*, 7 days ago$/);
  assert.deepEqual(dueLabel("2026-10-21", today), { kind: "soon", text: "Due today" });
  assert.equal(dueLabel("2026-10-22", today).kind, "soon");
  assert.match(dueLabel("2026-10-22", today).text, /^Due tomorrow/);
  assert.equal(dueLabel("2026-10-24", today).kind, "soon");
  assert.match(dueLabel("2026-10-24", today).text, /^Due in 3 days/);
  assert.equal(dueLabel("2026-10-25", today).kind, "later");
  // Finished work is never overdue.
  assert.equal(dueLabel("2026-10-01", today, true).kind, "later");
});

// ---------- the reminder banner's selection ----------

const entry = (id, due_on, more = {}) => ({ id, course: `c-${id}`, title: `Course ${id}`, due_on, done: 0, total: 4, status: "not_started", missing_chapters: [], ...more });

test("the banner holds overdue and due-soon work only, overdue first", () => {
  const today = "2026-10-21";
  const due = [
    entry("later", "2026-10-30"),
    entry("soon", "2026-10-23"),
    entry("today", "2026-10-21"),
    entry("late", "2026-10-19"),
    entry("finished", "2026-10-20", { done: 4, status: "done" }),
    entry("undated", null),
    entry("edge", "2026-10-24"),
    entry("past-edge", "2026-10-25"),
  ];
  const items = reminderItems(due, today);
  assert.deepEqual(
    items.map((i) => i.id),
    ["late", "today", "soon", "edge"],
  );
  assert.deepEqual(
    items.map((i) => i.kind),
    ["overdue", "soon", "soon", "soon"],
  );
  // Each links to its course.
  assert.equal(items[0].course, "c-late");
  assert.deepEqual(reminderItems([], today), []);
  assert.deepEqual(reminderItems(undefined, today), []);
});

test("work whose chapters went missing stays in the banner", () => {
  const a = entry("m", "2026-10-20", { done: 2, total: 2, status: "chapters_missing", missing_chapters: ["02-loops"] });
  assert.equal(isFinished(a), false);
  assert.deepEqual(reminderItems([a], "2026-10-21").map((i) => i.id), ["m"]);
  assert.equal(STATUS_LABELS.chapters_missing, "Chapters missing");
  assert.match(missingText(["02-loops"]), /no longer in the course \(02-loops\)/);
});

// ---------- the visibility editor's state ----------

test("the visibility editor starts from a stored rule, everyone by default", () => {
  assert.deepEqual(visState(null), { mode: "all", targets: [] });
  assert.deepEqual(visState({ mode: "all" }), { mode: "all", targets: [] });
  assert.deepEqual(visState({ mode: "only", targets: [{ user: "u1" }, { group: "g1" }] }), { mode: "only", targets: [{ user: "u1" }, { group: "g1" }] });
  // An unknown mode or junk targets read as everyone / nothing.
  assert.deepEqual(visState({ mode: "maybe", targets: [{}] }), { mode: "all", targets: [] });
});

test("targets are added once, removed, and kept across a mode switch", () => {
  let s = visState(null);
  s = visMode(s, "only");
  s = visAdd(s, { user: "u1" });
  s = visAdd(s, { user: "u1" });
  s = visAdd(s, { group: "g1" });
  assert.deepEqual(s.targets, [{ user: "u1" }, { group: "g1" }]);
  s = visMode(s, "except");
  assert.deepEqual(visRule(s), { mode: "except", targets: [{ user: "u1" }, { group: "g1" }] });
  s = visRemove(s, { user: "u1" });
  assert.deepEqual(s.targets, [{ group: "g1" }]);
  // A user id and a group id never match each other.
  assert.deepEqual(visRemove(s, { user: "g1" }).targets, [{ group: "g1" }]);
  assert.equal(visMode(s, "bogus").mode, "except");
});

test("everyone drops the targets; the upload sends a rule only when it isn't everyone", () => {
  const s = visAdd(visMode(visState(null), "only"), { user: "u1" });
  assert.equal(visQuery(s), JSON.stringify({ mode: "only", targets: [{ user: "u1" }] }));
  const all = visMode(s, "all");
  assert.deepEqual(visRule(all), { mode: "all" });
  assert.equal(visQuery(all), null);
  assert.equal(visChanged(all, null), false);
  assert.equal(visChanged(s, null), true);
  assert.equal(visChanged(s, { mode: "only", targets: [{ user: "u1" }] }), false);
});

test("the editor says what the rule means", () => {
  const name = (t) => (t.user ? "Ann" : "the group Night shift");
  assert.equal(visSummary(visState(null), name), "Everyone can see this course.");
  assert.equal(visSummary(visState({ mode: "only", targets: [] }), name), "Nobody but admins and facilitators can see this course.");
  assert.equal(visSummary(visState({ mode: "only", targets: [{ user: "u" }, { group: "g" }] }), name), "Only Ann, the group Night shift can see this course (and admins and facilitators).");
  assert.equal(visSummary(visState({ mode: "except", targets: [{ user: "u" }] }), name), "Everyone except Ann can see this course.");
});

// ---------- versions, live events and updates ----------

test("activate reads as a roll back or forward, and a live event names itself", () => {
  assert.ok(compareVersions("0.10.0", "0.9.1") > 0);
  assert.equal(activateLabel("0.1.0", "0.2.0"), "Roll back");
  assert.equal(activateLabel("0.3.0", "0.2.0"), "Roll forward");
  assert.equal(activateLabel("0.3.0", null), "Activate");
  assert.equal(liveLine([]), null);
  assert.equal(liveLine([{ id: "e", title: "Case night", state: "running" }]), "In use by the live event Case night");
  assert.deepEqual(draftLines([{ id: "d", title: "Friday" }]), ["These draft events will follow it: Friday."]);
  assert.deepEqual(draftLines([]), []);
  assert.equal(vettingText({ skipped_files: [], vetting: { sandbox: true, lessons_run: 2, statically_only: ["tidy"] } }), "Checks ran in the sandbox for 2 lessons; 1 checked statically only.");
  assert.equal(vettingText({ vetting: { sandbox: false, lessons_run: 0, statically_only: ["a", "b"] } }), "Checked statically only (no sandbox): 2 lessons.");
  assert.equal(vettingText(null), null);
});

test("Update all skips a course a live event uses, naming the event, and lists the drafts that follow", () => {
  const plan = updateAllPlan([
    { id: "a", title: "A", active_version: "1.0.0", ready_version: "1.1.0", live_events: [], drafts_following: [{ id: "d1", title: "Draft one" }], can_manage: true },
    { id: "b", title: "B", live_events: [{ id: "e", title: "Case night" }], drafts_following: [], can_manage: true },
    { id: "c", title: "C", live_events: [], drafts_following: [], can_manage: false },
  ]);
  assert.deepEqual(plan.apply, [{ id: "a", version: "1.1.0", text: "A: 1.0.0 → 1.1.0" }], "each course it updates, from → to");
  // Update all sends exactly the versions its sheet showed (M5).
  assert.deepEqual(applyBody(plan.apply), { courses: [{ course: "a", version: "1.1.0" }] });
  assert.deepEqual(
    plan.skipped.map((s) => s.text),
    ["B: In use by the live event Case night", "C: another facilitator manages it"],
  );
  assert.deepEqual(plan.drafts, ["Draft one (A)"]);
  assert.equal(STANDING_LINE, "Updates never apply to a course a live event is using. They wait until the event closes.");
});

// ---------- sources ----------

test("a token shows only whether it is set, when and by whom", () => {
  assert.equal(tokenText({ set: false, set_at: null, set_by: null }), "No token: fine for a public repository.");
  const t = tokenText({ set: true, set_at: 1792540800, set_by: "ada" });
  assert.match(t, /^Token set on .* by ada$/);
  const r = lastResultText({ last_checked_at: 1792540800, last_result: { ok: false, error: "This repository has moved on GitHub; remove this source and add it again under its new name" } });
  assert.match(r, /remove this source and add it again/);
  assert.equal(lastResultText({ last_checked_at: null, last_result: null }), "Not checked yet.");
  assert.match(lastResultText({ last_checked_at: 1, last_result: { ok: true, commit: "a".repeat(40) } }), /^Last check .*: fetched at commit aaaaaaa$/);
  assert.match(lastResultText({ last_checked_at: 1, last_result: { ok: true, commit: "c".repeat(40), courses: [{ id: "greet", version: "1.3.0", outcome: "refused", diagnostics: [] }] } }), /refused greet 1\.3\.0 \(see Updates\)$/);
});

// ---------- the schema reference ----------

test("the reference finds a section by id or number, and keeps # links in the page", () => {
  const toc = [
    { id: "authoring-modules", title: "Authoring modules", level: 1 },
    { id: "2-moduletoml", title: "2. module.toml", level: 2 },
    { id: "14-starter-module", title: "14. Starter module", level: 2 },
    { id: "142-importing-a-course", title: "14.2 Importing a course", level: 3 },
  ];
  assert.equal(findSection(toc, "2").id, "2-moduletoml");
  assert.equal(findSection(toc, "14.2").id, "142-importing-a-course");
  assert.equal(findSection(toc, "14").id, "14-starter-module");
  assert.equal(findSection(toc, "2-moduletoml").id, "2-moduletoml");
  assert.equal(findSection(toc, "99"), null);
  assert.equal(findSection(toc, null), null);
  assert.equal(referenceLink("#2-moduletoml"), "scroll");
  assert.equal(referenceLink("#"), "drop");
  assert.equal(referenceLink("https://docs.python.org/3/"), "open");
  assert.equal(referenceLink("javascript:alert(1)"), "drop");
  assert.equal(referenceLink("/api/modules"), "drop");
});

// ---------- the local library (Task 11 carry) ----------

test("a newer server version of a module here is an update to its card, not a second card", () => {
  const list = [
    { id: "greet", title: "Greetings", version: "0.1.0" },
    { id: "sql", title: "SQL", version: "1.0.0" },
    { id: "greet", title: "Greetings", version: "0.2.0", remote: true, size: 2048 },
    { id: "sql", title: "SQL", version: "1.0.0", remote: true, size: 2048 },
    { id: "new", title: "New one", version: "0.1.0", remote: true, size: 2048 },
  ];
  const { local, remote, updates } = splitOffers(list);
  assert.deepEqual(local.map((m) => m.id), ["greet", "sql"]);
  assert.deepEqual(remote.map((m) => m.id), ["new"], "only modules not here get their own card");
  assert.equal(updates.get("greet").version, "0.2.0");
  assert.equal(updates.has("sql"), false, "the same version is no update");
});

// ---------- fix round 1 ----------

test("a bundled course's page shows its assignments and the assign form, and nothing the server refuses", () => {
  const bundled = coursePageParts({ kind: "bundled", can_manage: false, can_assign: true });
  assert.deepEqual(bundled, { versions: false, visibility: false, remove: false, assignments: true, assign: true, canManage: false });
  // Under `own`, a facilitator can't assign a bundled course: no form (M10).
  assert.equal(coursePageParts({ kind: "bundled", can_manage: false, can_assign: false }).assign, false);
  const mine = coursePageParts({ kind: "imported", can_manage: true, state: "active" });
  assert.deepEqual(mine, { versions: true, visibility: true, remove: true, assignments: true, assign: true, canManage: true });
  // Another facilitator's course (scope `own`): seen, never changed or assigned.
  const theirs = coursePageParts({ kind: "imported", can_manage: false, state: "active" });
  assert.equal(theirs.assign, false);
  assert.equal(theirs.canManage, false);
  // A removed course can't be assigned (the server 404s an unloaded course).
  const removed = coursePageParts({ kind: "imported", can_manage: true, state: "removed" });
  assert.equal(removed.assign, false);
  assert.equal(removed.remove, false);
});

function fakeSlot() {
  const calls = [];
  return { calls, replaceChildren: (...nodes) => calls.push(nodes) };
}
function fakeStore() {
  const m = new Map();
  return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k), m };
}
const dueSoon = { due: [{ id: "a1", course: "greet", title: "Greetings", due_on: "2026-10-22", done: 0, total: 3, status: "not_started", missing_chapters: [] }] };

test("a reminder fetch that outlives a sign-out paints nothing", async () => {
  const slot = fakeSlot();
  let release;
  const r = reminders(slot, { load: () => new Promise((res) => (release = res)), store: fakeStore(), today: () => "2026-10-21", banner: (items) => ({ items }) });
  const shown = r.show();
  r.reset(); // signed out while /api/assigned was on its way
  release(dueSoon);
  await shown;
  assert.ok(slot.calls.every((nodes) => nodes.length === 0), "only clears, never Leo's banner");
});

test("the banner fills once, stays away when dismissed, and comes back for the next sign-in", async () => {
  const slot = fakeSlot();
  const store = fakeStore();
  let dismiss;
  let loads = 0;
  const r = reminders(slot, { load: async () => (loads++, dueSoon), store, today: () => "2026-10-21", banner: (items, onDismiss) => ((dismiss = onDismiss), { items }) });
  await r.show();
  assert.deepEqual(slot.calls.at(-1)[0].items.map((i) => i.id), ["a1"]);
  await r.show();
  assert.equal(loads, 1, "once per sign-in");
  dismiss();
  assert.equal(store.getItem(DISMISSED_KEY), "1");
  assert.equal(slot.calls.at(-1).length, 0);
  r.reset();
  assert.equal(store.getItem(DISMISSED_KEY), null, "a new sign-in sees its own");
  await r.show();
  assert.equal(slot.calls.at(-1)[0].items.length, 1);
});

test("following a job or a check backs off on a lost connection and gives up on an answer", () => {
  assert.deepEqual([1, 2, 3, 4, 5, 6, 9].map(backoffMs), [1000, 2000, 4000, 8000, 15000, 15000, 15000]);
  assert.equal(transient({ status: 0 }), true);
  assert.equal(transient({ status: 503 }), true);
  assert.equal(transient({ status: 404 }), false, "the job is gone: say so, don't spin");
  assert.equal(transient({ status: 401 }), false);
});

// ---------- in-flight and polling (final review M10, M5) ----------

test("Update applies the version the card showed", () => {
  assert.deepEqual(applyBody([{ id: "greet", version: "1.2.0" }]), { courses: [{ course: "greet", version: "1.2.0" }] });
});

test("a double tap sends once, with the buttons disabled meanwhile", async () => {
  const lock = flightLock();
  const a = { disabled: false };
  const b = { disabled: true };
  let sent = 0;
  let release;
  const first = lock.run([a, b], () => new Promise((r) => ((release = r), (sent += 1))));
  assert.equal(lock.busy, true);
  assert.equal(a.disabled, true);
  assert.equal(await lock.run([a, b], async () => (sent += 1)), null, "the second tap does nothing");
  release("done");
  assert.equal(await first, "done");
  assert.equal(sent, 1);
  assert.deepEqual([a.disabled, b.disabled], [false, true], "each button back as it was");
  // A failure also lets go.
  await assert.rejects(lock.run([a], async () => { throw new Error("x"); }));
  assert.equal(lock.busy, false);
  assert.equal(a.disabled, false);
});

const live = { live: () => true };
const fail = (status) => Object.assign(new Error(`status ${status}`), { status });

test("Check now polling stops on an answer that isn't transient", async () => {
  for (const status of [403, 404, 500]) {
    let asks = 0;
    const ask = async () => {
      asks += 1;
      throw fail(status);
    };
    await assert.rejects(waitForCheck(live, () => {}, ask, async () => {}), (e) => e.status === status);
    assert.equal(asks, 1, `${status} is asked once`);
  }
});

test("Check now polling retries a lost connection with back-off", async () => {
  const answers = [fail(0), fail(503), fail(502), { running: true }, { running: false }];
  const waits = [];
  const said = [];
  const ask = async () => {
    const a = answers.shift();
    if (a instanceof Error) throw a;
    return a;
  };
  await waitForCheck(live, (kind) => said.push(kind), ask, async (ms) => waits.push(ms));
  assert.deepEqual(waits, [1000, 1000, 2000, 4000, 1000], "backs off, then the normal pace");
  assert.equal(answers.length, 0);
  assert.deepEqual(said, ["error", "error", "error", "meta"]);
});

// ---------- Plan 2e.1: the server ships with no courses ----------

test("an empty Courses screen says so and offers both ways in", () => {
  assert.equal(EMPTY_LIBRARY.title, "No courses yet");
  assert.equal(EMPTY_LIBRARY.importLabel, "Import course");
  assert.equal(EMPTY_LIBRARY.sourceLabel, "Add a source");
  assert.equal(EMPTY_LIBRARY.sourceHref, "#/admin/sources");
  assert.equal(courseHref("a b"), "#/admin/courses/c/a%20b");
});

test("a --modules course is labelled neutrally, never as shipping with the server", () => {
  assert.equal(sourceText({ kind: "bundled" }, []), "Loaded from --modules");
  assert.equal(sourceText({ kind: "imported", source: { kind: "source", id: "s1" } }, [{ id: "s1", repo: "o/r" }]), "From GitHub o/r");
  assert.equal(sourceText({ kind: "imported", source: { kind: "upload" }, imported_by: "ada" }, []), "Uploaded by ada");
  for (const assign of [true, false]) {
    const text = bundledText({ assign });
    assert.match(text, /--modules folder/);
    assert.doesNotMatch(text, /ships with the server/i);
  }
});

// ---------- saved answers for deleted courses (Phase 17) ----------

test("offline_saved_notice_and_purge", async () => {
  await import("./fake_dom.mjs");
  const { walk } = await import("./fake_dom.mjs");
  const { offlineSavedText, offlineSavedNotices, purgeSaved, purgeQuestion, PURGE_LABEL } = await import("../../web/views/manage_courses.js");
  const row = { module_id: "security-practitioner-2", module_version: "0.1.0", answers: 5, people: 2, first: 1, last: 2 };
  assert.equal(offlineSavedText(row), "5 answers from 2 people are saved for security-practitioner-2 0.1.0, which was deleted.");
  assert.equal(offlineSavedText({ ...row, answers: 1, people: 1 }), "1 answer from 1 person is saved for security-practitioner-2 0.1.0, which was deleted.");
  assert.equal(PURGE_LABEL, "I've permanently deleted it");

  // The notice says it, with the id in bold, and carries the button.
  const calls = { asked: [], purged: [], done: 0, failed: [] };
  const d = {
    confirm: (q) => (calls.asked.push(q), false),
    purge: async (id, version) => calls.purged.push([id, version]),
    done: () => calls.done++,
    failed: (e) => calls.failed.push(e),
  };
  const [notice] = offlineSavedNotices([row], d);
  assert.equal(walk(notice).find((n) => n.tag === "p").textContent, offlineSavedText(row));
  assert.ok(walk(notice).some((n) => n.tag === "strong" && n.textContent === "security-practitioner-2"));
  const button = walk(notice).find((n) => n.tag === "button");
  assert.equal(button.textContent, PURGE_LABEL);

  // Cancelling the confirmation deletes nothing.
  assert.equal(await purgeSaved(row, d), false);
  assert.deepEqual(calls.asked, [purgeQuestion(row)]);
  assert.match(calls.asked[0], /for good/);
  assert.deepEqual(calls.purged, []);
  // Agreeing deletes that course version's answers, then refreshes.
  d.confirm = (q) => (calls.asked.push(q), true);
  assert.equal(await purgeSaved(row, d), true);
  assert.deepEqual(calls.purged, [["security-practitioner-2", "0.1.0"]]);
  assert.equal(calls.done, 1);
  // A refusal is shown, and nothing refreshes.
  const err = Object.assign(new Error("nope"), { status: 409 });
  d.purge = async () => {
    throw err;
  };
  assert.equal(await purgeSaved(row, d), false);
  assert.deepEqual(calls.failed, [err]);
  assert.equal(calls.done, 1);
  // The button goes through the same steps.
  d.purge = async (id, version) => calls.purged.push([id, version]);
  const [again] = offlineSavedNotices([row], d);
  walk(again).find((n) => n.tag === "button").fire("click");
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(calls.purged.length, 2);
  assert.equal(calls.done, 2);
  assert.deepEqual(offlineSavedNotices([], d), []);
});

test("diagnostics and the import card link to the help page", () => {
  assert.equal(authoringHref("14.2"), "#/help/authoring?s=14.2");
  const src = fs.readFileSync(new URL("../../web/views/manage_courses.js", import.meta.url), "utf8");
  assert.ok(!src.includes("#/manage/authoring"));
  assert.match(src, /href: "#\/help\/authoring" \}, "How to write a course"/);
});

test("course_editor_keeps_three_modes", async () => {
  const { walk } = await import("./fake_dom.mjs");
  const radios = (el) => walk(el).filter((n) => n.tag === "input" && n.attrs.type === "radio");
  // The course editor (no listOnly): All, Only and Except, as before.
  const course = visibilityEditor({ rule: { mode: "only", targets: [] } });
  assert.deepEqual(radios(course.el).map((r) => r.attrs.value), ["all", "only", "except"]);
  assert.equal(walk(course.el).find((n) => n.tag === "legend").textContent, "Who sees this course");
  // Only([]) still means nobody for a course.
  assert.deepEqual(visRule(course.value()), { mode: "only", targets: [] });
  // The theme's list editor has no radios, and an empty list is everyone.
  const list = visibilityEditor({ rule: { mode: "all" }, listOnly: true, legend: "Who can use it", what: "use this theme" });
  assert.equal(radios(list.el).length, 0);
  assert.deepEqual(list.value(), { mode: "all", targets: [] });
  assert.equal(walk(list.el).find((n) => n.className && n.className.includes("vis-summary")).textContent, "Everyone can use this theme.");
});
