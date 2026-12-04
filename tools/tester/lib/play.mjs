// Plays one lesson as a learner would: open it from the course page, enter
// the reference solution (typed answer, answer boxes, editor files, or a
// story's best path and final answer), Check, and expect the pass moment.
import { Hang, STEP_MS } from "./act.mjs";

// Checks that run code (a script, a command, SQL, or items that may) wait
// for their own time limit plus 5 s (§5); the others, the step limit.
const RUNS_CODE = new Set(["python", "command", "sql_rows", "criteria"]);
export function checkLimitMs(ctx) {
  if (!RUNS_CODE.has(ctx.checkType)) return STEP_MS;
  return ((ctx.checkTimeoutSecs ?? (ctx.checkType === "python" ? 15 : 5)) + 5) * 1000;
}

// Retries of a Check turned away by the run limit before it is a problem.
export const MAX_THROTTLED = 5;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const enc = encodeURIComponent; // as web/ui.js builds hrefs
export const moduleHash = (course) => `#/m/${enc(course)}`;
export const lessonHash = (course, key) => `#/l/${enc(course)}/${enc(key)}`;
export const isStory = (r) => r.request().method() === "POST" && new URL(r.url()).pathname.endsWith("/story");

/**
 * Thrown when a lesson turns out not to be playable here part-way through
 * (the messy pass at phone width): playLesson reports it as not played,
 * with `reason`, rather than as a failure.
 */
export class NotPlayed extends Error {
  constructor(reason) {
    super(reason);
    this.reason = reason;
  }
}

/**
 * At phone width in the server role, a lesson past the phone window shows a
 * card ("Not open on this phone yet", "Do this one on your computer" or
 * "Needs signal") with no work area and no Check (web/views/phone.js
 * `phoneAwayPage`). Returns the not-played reason when that card shows,
 * else null.
 */
export async function phoneAway(page) {
  const card = page.locator("#view .phone-away-page .phone-away h2");
  if (!(await card.count())) return null;
  return `the phone says "${(await card.first().innerText()).trim()}"`;
}

/** Runs `fn` as the recorder's step `name`; the step ends whatever happens. */
async function step(rec, name, ctx, fn) {
  await rec.begin(name, { course: ctx.course, lesson: ctx.key });
  try { return await fn(); } finally { await rec.end(); }
}

/** To the course page: already there, its crumb on a lesson page, or by address. */
export async function toCourse(act, course) {
  const page = act.page;
  const want = moduleHash(course);
  if (await page.evaluate(() => location.hash) === want) return;
  const crumb = page.locator(`.lesson-meta .crumbs a[href="${want}"]`);
  if (await crumb.count()) {
    await showPanel(act, "lesson"); // on a phone the crumb is on the Lesson tab
    await act.click(crumb);
  } else await act.goto(want);
}

/**
 * On a phone a lesson shows one panel at a time, Lesson or Work, behind its
 * tab (lesson.js `setTab`): selects `name` when it isn't showing. A no-op on
 * wider screens and in one-column (answer, story) lessons.
 */
export async function showPanel(act, name) {
  const page = act.page;
  const tab = page.locator(`#view .lesson-tabs #tab-${name}`);
  if (!(await tab.isVisible())) return;
  if (await page.locator("#view section.lesson").getAttribute("data-tab") === name) return;
  await act.click(tab, {
    waitFor: ({ timeout }) => page.waitForFunction((n) => document.querySelector("#view section.lesson")?.dataset.tab === n, name, { timeout }),
  });
}

// The pass moment's link on a passed lesson: "Next lesson", or at the
// course's end "Back to the module" (lesson.js `nextLink`).
export const PASS_LINK = "#view .pass-moment:not([hidden]) a.button.primary";

/** Where the shown pass moment's link goes (its hash), or null when none shows. */
export async function passLinkHref(act) {
  await showPanel(act, "work"); // the outcome is on the Work tab on a phone
  return act.page.evaluate((sel) => document.querySelector(sel)?.getAttribute("href") ?? null, PASS_LINK);
}

/**
 * Opens the lesson: from the course page (going there first) by its row,
 * or with `next`, by the previous lesson's "Next lesson" link (design
 * §4.1). Returns `{notPlayed}` with the server's reason when it can't be
 * played here, else `{story}`: a story's first answer, or null.
 */
export async function openLesson(act, ctx, { next = false } = {}) {
  const page = act.page;
  const href = lessonHash(ctx.course, ctx.key);
  let link;
  if (next) {
    await showPanel(act, "work");
    link = page.locator(`${PASS_LINK}[href="${href}"]`);
  } else {
    await toCourse(act, ctx.course);
    // At phone width a lesson past the phone window is a row with no link.
    if (await page.locator(`#view ol.lessons li.phone-locked[data-lesson="${ctx.key}"]`).count()) {
      return { notPlayed: "the phone says \"Not open on this phone yet\"" };
    }
    link = page.locator(`ol.lessons a[href="${href}"]`);
  }
  const first = ctx.workArea === "story" ? page.waitForResponse(isStory, { timeout: act.stepMs }) : null;
  first?.catch(() => {}); // awaited below; a lesson that never opens mustn't leave it unhandled
  await act.click(link);
  const away = await phoneAway(page);
  if (away) return { notPlayed: away };
  // The server's answer to "can it be played here" (design §11).
  const card = page.locator("#view .local-only-card");
  if (await card.count()) {
    const text = (await card.innerText()).replace(/\s+/g, " ");
    const m = /You can read it here, but (.*?)\.?$/.exec(text);
    return { notPlayed: m ? m[1] : text };
  }
  if (!first) return { story: null };
  const story = await (await first).json();
  await page.locator("#view .story-step").waitFor({ timeout: act.stepMs });
  return { story };
}

/**
 * `ctx` is `{course, key, workArea, editable, checkType, checkTimeoutSecs, bestPath?}`; `solution` is readSolution's.
 * Returns `{status: "passed" | "failed" | "not played", reason?}`; problems
 * go to the recorder. `via: "next"` (the clean pass) opens it by the
 * previous lesson's Next link, as the step `next`; else by the course page,
 * as `open`. Two hooks for the messy pass: `beforePath(act, ctx,
 * story)` runs on a story before its best path and returns the story's
 * latest answer (its path a prefix of the best path); `wrongFirst(act, ctx)`
 * runs before the right answer is entered (a story's: at its final question).
 */
export async function playLesson(act, ctx, solution, { beforePath, wrongFirst, via } = {}) {
  const rec = act.recorder;
  const page = act.page;
  rec.context({ course: ctx.course, lesson: ctx.key });
  const opening = via === "next" ? "next" : "open";
  let at = opening;
  try {
    let story = null; // the story route's latest answer
    const opened = await step(rec, opening, ctx, () => openLesson(act, ctx, { next: via === "next" }));
    if (opened.notPlayed) return { status: "not played", reason: opened.notPlayed };
    story = opened.story;

    if (solution.kind === "none") {
      if (!solution.reported) rec.problem({ kind: "no solution", course: ctx.course, lesson: ctx.key, step: "open", detail: solution.detail ?? solution.reason });
      return { status: "not played", reason: "no solution" };
    }
    if (solution.kind === "files") {
      if (ctx.workArea !== "editor") return { status: "not played", reason: `a ${ctx.workArea} lesson can't be played in the browser` };
      if (solution.removed.length) return { status: "not played", reason: "needs a file removed" };
      // The editor can't chmod: a solution that sets modes needs a terminal.
      if (solution.modes?.length) return { status: "not played", reason: "needs a file mode set" };
    }

    if (ctx.workArea === "story") {
      const path = ctx.bestPath;
      if (!path) {
        rec.problem({ kind: "no best path", course: ctx.course, lesson: ctx.key, step: "open", detail: "no best path was computed for this adventure" });
        return { status: "not played", reason: "no best path" };
      }
      if (beforePath) {
        at = "before path";
        story = (await beforePath(act, ctx, story)) ?? story;
      }
      // Each best-path step: the choice whose target is that scene, by its
      // place in the story answer the page drew.
      for (let i = story.path.length; i < path.length; i++) {
        at = `choice ${i}`;
        const idx = story.choices.findIndex((c) => c.to === path[i]);
        if (idx < 0) {
          rec.problem({ kind: "story path lost", course: ctx.course, lesson: ctx.key, step: at, detail: `no choice leads to ${path[i]} after ${story.path.join(" > ")}` });
          return { status: "failed", reason: "story path lost" };
        }
        await step(rec, at, ctx, async () => {
          const next = page.waitForResponse(isStory, { timeout: act.stepMs });
          next.catch(() => {});
          await act.click(page.locator("#view .story-choice").nth(idx), {
            waitFor: async ({ timeout }) => {
              story = await (await next).json();
              // Drawn: the busy (disabled) buttons gave way to the new scene.
              await page.locator("#view .story-choice:not([disabled]), #view .story-good, #view .story-fatal").first().waitFor({ timeout });
            },
          });
        });
      }
    }

    if (wrongFirst) {
      at = "wrong first";
      await wrongFirst(act, ctx);
    }

    at = "answer";
    const entered = await step(rec, "answer", ctx, () => enterSolution(act, ctx, solution));
    if (entered) return entered;

    // A Check the run limit turns away (429, designed behaviour) is tried
    // again after its Retry-After, as a learner would. The wait is outside
    // any step, so it isn't time to ready; it is counted on recorder.throttle.
    // The turned-away attempt is its own step (markThrottled), never `check`.
    // A 5xx is never retried: it is a problem (the recorder's) and the step fails.
    at = "check";
    for (let tries = 0; ; tries++) {
      const out = await step(rec, "check", ctx, () => check(act, ctx));
      if (out.status !== "throttled") return out;
      rec.markThrottled();
      if (tries >= MAX_THROTTLED) {
        rec.problem({ kind: "throttled", course: ctx.course, lesson: ctx.key, step: "check", detail: `turned away ${tries + 1} times: ${out.detail}` });
        return { status: "failed", reason: "throttled" };
      }
      await rec.waitOut(ctx.course, out.retryAfter);
    }
  } catch (e) {
    if (e instanceof NotPlayed) return { status: "not played", reason: e.reason };
    if (e instanceof Hang) return { status: "failed", reason: `hang at ${at}` };
    rec.problem({ kind: "tester-error", course: ctx.course, lesson: ctx.key, step: at, detail: String(e?.message ?? e) });
    return { status: "failed", reason: `tester error at ${at}` };
  }
}

/**
 * Puts `solution` (readSolution's shape; the messy pass passes wrong ones
 * too) on the page; a result only when it can't be played.
 */
export async function enterSolution(act, ctx, solution) {
  const page = act.page;
  const away = await phoneAway(page);
  if (away) return { status: "not played", reason: away };
  await showPanel(act, "work");
  const scope = ctx.workArea === "story" ? "#view section.story-final" : "#view";
  if (solution.kind === "answer") {
    await act.fill(page.locator(`${scope} #answer`), solution.text, { waitFor: null });
    return null;
  }
  if (solution.kind === "answers") {
    for (let i = 0; i < solution.list.length; i++) await act.fill(page.locator(`${scope} #answer-${i}`), solution.list[i], { waitFor: null });
    return null;
  }
  if (solution.kind === "choice") {
    for (let i = 0; i < solution.list.length; i++) {
      // Clear ticked boxes first (a radio just moves when another is picked).
      for (const box of await page.locator(`${scope} input[id^="choice-${i}-"]`).all()) {
        if ((await box.getAttribute("type")) === "checkbox" && (await box.isChecked())) await act.click(box, { waitFor: null });
      }
      for (const letter of solution.list[i].split(",").filter(Boolean)) await act.click(page.locator(`${scope} #choice-${i}-${letter}`), { waitFor: null });
    }
    return null;
  }
  // Editor: the stored file must be in before it is replaced, or the load
  // would overwrite it. The page shows one file (its tab names it).
  const state = page.locator("#view .editor-card .save-state");
  await page.waitForFunction(() => /Saved/.test(document.querySelector("#view .editor-card .save-state")?.textContent ?? ""), null, { timeout: act.stepMs })
    .catch((e) => { if (e?.name === "TimeoutError") { act.recorder.problem({ kind: "hang", detail: "the editor's file didn't load" }); throw new Hang("editor load"); } throw e; });
  const shown = (await page.locator("#view .editor-card .file-tab").innerText()).trim();
  for (const [name, content] of Object.entries(solution.files)) {
    if (name !== shown) return { status: "not played", reason: `the editor shows only ${shown}, and the solution changes ${name}` };
    // One paste: setValue isn't an edit the saver sends by itself; the
    // Check saves what is on screen first (beforeCheck, lesson.js).
    await act.evaluate(`paste ${name}`, (c) => document.querySelector("#view .editor .CodeMirror").CodeMirror.setValue(c), content, { waitFor: null });
    const now = await page.evaluate(() => document.querySelector("#view .editor .CodeMirror").CodeMirror.getValue());
    if (now !== content) throw new Error(`the editor holds something other than ${name} after the paste`);
    if (!/Saved/.test(await state.innerText())) throw new Error(`${name}: the editor says "${await state.innerText()}" after the paste`);
  }
  return null;
}

/**
 * Presses Check (or Run: `run`; `double`: a double click) and waits until it
 * is done. Returns the request's response, or null when none was sent (an
 * empty answer is refused on the page).
 */
export async function press(act, ctx, { run = false, double = false } = {}) {
  const page = act.page;
  await showPanel(act, "work");
  // A Run's own limit is the sandbox's 10 s, as a Check's least (§5).
  const limit = checkLimitMs(run ? { ...ctx, checkTimeoutSecs: Math.max(10, ctx.checkTimeoutSecs ?? 0) } : ctx);
  const route = run ? "/run" : "/check";
  const button = run ? "#view .action-bar button.secondary" : "#view button.primary.check";
  const sent = page.waitForResponse((r) => r.request().method() === "POST" && new URL(r.url()).pathname.endsWith(route), { timeout: limit });
  sent.catch(() => {}); // awaited below; a click that fails mustn't leave it unhandled
  const opts = {
    timeoutMs: limit,
    // Done: the button is enabled again (it is disabled while the request
    // runs) and the status line no longer says "Checking…" or "Running…".
    waitFor: ({ timeout }) => page.waitForFunction((sel) => {
      const b = document.querySelector(sel);
      const s = document.querySelector("#view p.status")?.textContent ?? "";
      return b && !b.disabled && !/…$/.test(s.trim());
    }, button, { timeout }),
  };
  const loc = page.locator(button);
  if (double) await act.dblclick(loc, opts);
  else await act.click(loc, opts);
  // Done means its answer is in, so a request sent has had its response by
  // now; one never sent (an empty answer, refused on the page) needn't be
  // waited for until the limit.
  return Promise.race([sent.catch(() => null), sleep(SENT_GRACE_MS).then(() => null)]);
}
const SENT_GRACE_MS = 1000;

// Check, then the outcome: the pass moment, or what the page said instead.
async function check(act, ctx) {
  const page = act.page;
  const resp = await press(act, ctx);
  // Already a server-error problem (the recorder's listener): no verdict.
  if (resp && resp.status() >= 500) return { status: "failed", reason: `server error ${resp.status()} on Check` };
  if (resp && resp.status() === 429) {
    const secs = Number(resp.headers()["retry-after"]);
    const detail = (await page.locator("#view p.status").innerText().catch(() => "")).trim();
    return { status: "throttled", retryAfter: Number.isFinite(secs) && secs > 0 ? secs : 1, detail };
  }
  const passed = await page.locator("#view .pass-moment:not([hidden]) .pass-word").count();
  if (passed) return { status: "passed" };
  // The app's own error (errorBox) in place of an outcome is not a verdict.
  const error = await page.locator("#view p.status .error, #view p.error[role=alert]:not([hidden])").first();
  if (await error.count()) {
    act.recorder.problem({ kind: "app error", detail: (await error.innerText()).trim() });
    return { status: "failed", reason: "app error on Check" };
  }
  const why = await page.evaluate(() => {
    const v = document.getElementById("view");
    const fails = [...v.querySelectorAll("ul.goal-failures li")].map((x) => x.textContent.trim());
    const goals = [...v.querySelectorAll("li.goal-fail .goal-text")].map((x) => x.textContent.trim());
    const status = v.querySelector("p.status")?.textContent.trim();
    return (fails.length ? fails : goals).join(" | ") || status || "no pass moment";
  });
  act.recorder.problem({ kind: "right answer marked wrong", detail: why });
  return { status: "failed", reason: "right answer marked wrong" };
}
