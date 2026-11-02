// The clean pass (design §4.1): library, then each course, then each lesson
// in the order the learner sees them, with the right answer, Check, pass,
// then Next to the following lesson (the course page when the one before
// didn't pass, and at the course's end); after each course, its page must
// show what was finished.
import { readSolution } from "../lib/catalogue.mjs";
import { Act, Hang } from "../lib/act.mjs";
import { playLesson, toCourse, moduleHash, lessonHash, passLinkHref } from "../lib/play.mjs";

/**
 * Every lesson's solution, keyed `course/key`. A solution that can't be read
 * (a bad answers.toml) is a `no solution` problem, recorded once, and the
 * run carries on without it.
 */
export function readSolutions(catalogue, recorder) {
  const out = {};
  for (const c of catalogue) {
    for (const l of c.lessons) {
      try {
        out[`${c.id}/${l.key}`] = readSolution(c.dir, l.chapterDir, l.lessonDir, l);
      } catch (e) {
        const detail = String(e?.message ?? e);
        recorder?.problem({ kind: "no solution", course: c.id, lesson: l.key, step: "read solution", detail });
        out[`${c.id}/${l.key}`] = { kind: "none", reason: "no solution", detail, reported: !!recorder };
      }
    }
  }
  return out;
}

/**
 * `catalogue`: `[{id, dir, lessons}]` (listLessons); `solutions` from
 * readSolutions; `bestPaths`: `{"course/key": ["start", …]}` for adventures.
 * The page starts signed in. Returns who was played, not played and failed.
 */
export function runClean(opts) {
  return runPass({ ...opts, useNext: true });
}

/**
 * The walk both passes share: each course from the library, each lesson in
 * order, then the course's progress. `lessonHooks(ctx)` (the messy pass)
 * gives playLesson's hooks for one lesson, plus `after(result)`, run once
 * it is played, whatever happened. `useNext` (the clean pass): a lesson
 * after one that passed is opened by its Next link.
 */
export async function runPass({ page, recorder, catalogue, solutions, bestPaths = {}, act, lessonHooks = null, useNext = false }) {
  act ??= new Act(page, recorder);
  const played = [], notPlayed = [], failed = [];
  for (const c of catalogue) {
    const ctx = { course: c.id };
    try {
      await recorder.begin("open course", { course: c.id });
      try {
        if (await page.evaluate(() => location.hash) !== "#/") await act.goto("#/");
        await act.click(page.locator(`#view a[href="${moduleHash(c.id)}"]`).first());
      } finally { await recorder.end(); }
    } catch (e) {
      if (!(e instanceof Hang)) recorder.problem({ kind: "tester-error", ...ctx, step: "open course", detail: String(e?.message ?? e) });
      for (const l of c.lessons) failed.push({ course: c.id, lesson: l.key, reason: "the course didn't open" });
      continue;
    }

    const passed = [];
    let prev = null; // the lesson just played and its result
    for (const l of c.lessons) {
      const lctx = { course: c.id, key: l.key, workArea: l.workArea, editable: l.editable, checkType: l.checkType, checkTimeoutSecs: l.checkTimeoutSecs, choiceCounts: l.choiceCounts, choiceOptional: l.choiceOptional, bestPath: bestPaths[`${c.id}/${l.key}`] };
      const solution = solutions[`${c.id}/${l.key}`] ?? { kind: "none", reason: "no solution" };
      const hooks = lessonHooks ? lessonHooks(lctx, solution) : {};
      const via = useNext && prev?.r.status === "passed" ? await viaNext(act, c.id, prev.key, l.key) : undefined;
      let r;
      try {
        r = await playLesson(act, lctx, solution, { ...hooks, via });
      } finally {
        await hooks.after?.(r);
      }
      prev = { key: l.key, r };
      const row = { course: c.id, lesson: l.key, ...(r.reason ? { reason: r.reason } : {}) };
      if (r.status === "passed") { played.push(row); passed.push(l.key); }
      else if (r.status === "not played") notPlayed.push(row);
      else failed.push(row);
    }
    await checkProgress(act, c, passed);
  }
  return { played, notPlayed, failed };
}

// "next" when the passed lesson's Next link goes to `key`, the next lesson in
// learner order; else the course page. A link to anywhere else is a problem.
async function viaNext(act, course, from, key) {
  let href;
  try { href = await passLinkHref(act); } catch { return undefined; }
  if (href === lessonHash(course, key)) return "next";
  act.recorder.problem({ kind: "next lesson wrong", course, lesson: from, step: "next", detail: `the pass moment's link goes to ${href ?? "nowhere"}, the next lesson is ${key}` });
  return undefined;
}

// The course page counts every lesson, and shows done exactly those passed.
async function checkProgress(act, c, passed) {
  const rec = act.recorder;
  const page = act.page;
  await rec.begin("progress", { course: c.id });
  try {
    await toCourse(act, c.id);
    const seen = await page.evaluate(() => {
      let done = 0, total = 0;
      for (const el of document.querySelectorAll("#view .chapter-head .count")) {
        const m = /(\d+)\s*\/\s*(\d+)/.exec(el.textContent);
        if (m) { done += Number(m[1]); total += Number(m[2]); }
      }
      const keys = [...document.querySelectorAll("#view ol.lessons li.done a")].map((a) => decodeURIComponent(a.getAttribute("href").split("/").pop()));
      return { done, total, keys };
    });
    const want = [...passed].sort();
    const got = [...seen.keys].sort();
    const bad = [];
    if (seen.total !== c.lessons.length) bad.push(`the course page counts ${seen.total} lessons, the course has ${c.lessons.length}`);
    if (seen.done !== passed.length) bad.push(`it says ${seen.done} done, ${passed.length} were passed`);
    if (JSON.stringify(got) !== JSON.stringify(want)) bad.push(`ticked [${got.join(", ")}], passed [${want.join(", ")}]`);
    if (bad.length) rec.problem({ kind: "progress not shown", detail: bad.join("; ") });
  } catch (e) {
    if (!(e instanceof Hang)) rec.problem({ kind: "tester-error", detail: String(e?.message ?? e) });
  } finally {
    await rec.end();
  }
}
