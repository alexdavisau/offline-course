// The messy pass (design §4.2): every course again, but each lesson first
// gets 1 to 4 seeded mistakes (wrong answers, broken code, Hint, Show
// answer, reloads, Back and Forward, phone width, a story's fatal endings),
// and then the right answer must still pass. One seed always makes the same
// mistakes (A4); each lesson draws from its own seed, so `--course` replays
// it too. A wrong answer marked right is a problem; so is anything the
// recorder catches, unless it is the app's friendly refusal of a
// deliberately bad input (lib/expected.mjs).
import { prng, lessonSeed } from "../lib/prng.mjs";
import { isRawError } from "../lib/expected.mjs";
import { Act, checkOverflow } from "../lib/act.mjs";
import { enterSolution, press, showPanel, openLesson, isStory, phoneAway, MAX_THROTTLED } from "../lib/play.mjs";
import { runPass } from "./clean.mjs";

const PHONE = { width: 390, height: 844 }; // §4.2

// ---------- what is typed ----------

export const TEXT = {
  huge: "long ".repeat(2000), // 10 000 characters
  unicode: "😀 مرحبا بالعالم 你好世界 שָׁלוֹם 🇦🇺 é",
  html: "<script>alert(1)</script><b>x</b>",
  sqlShell: "'; DROP TABLE x;-- $(rm -rf ~)",
};

// Broken code by the editor file's language.
const CODE = {
  py: {
    brokenCode: "def broken(:\n    pass\n",
    infiniteLoop: "while True:\n    pass\n",
    printFlood: "for i in range(200000):\n    print('flood', i)\n",
  },
  sql: {
    brokenCode: "SELEC * FORM nowhere;\n",
    infiniteLoop: "WITH RECURSIVE r(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM r) SELECT count(*) FROM r;\n",
    printFlood: "WITH RECURSIVE r(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM r WHERE n < 200000) SELECT n, 'flood' FROM r;\n",
  },
};
const langOf = (ctx) => /\.(py|sql)$/i.exec(ctx.editable?.[0] ?? "")?.[1].toLowerCase() ?? null;

/**
 * One letter or digit changed: the first one, to another that differs
 * even ignoring case (answers are often case-blind), so the answer is wrong
 * however leniently it is matched. With none, one character is added.
 */
export function nearMissText(text) {
  const i = text.search(/[\p{L}\p{N}]/u);
  if (i < 0) return `${text}x`;
  const c = text[i];
  const to = /\d/.test(c) ? String((Number(c) + 1) % 10) : c.toLowerCase() === "q" ? "z" : "q";
  return text.slice(0, i) + to + text.slice(i + 1);
}

const junkText = (rnd) => Array.from({ length: 8 + rnd.int(12) }, () => "bcdfghjklmnpvwxz 7"[rnd.int(18)]).join("").trim() || "zzz";

// ---------- which mistakes a lesson may make ----------

const COMMON = ["empty", "nearMiss", "junk", "huge", "unicode", "html", "sqlShell", "hint", "showAnswer", "reload", "backForward", "leaveAndReturn", "doubleCheck", "phoneWidth"];
const CODE_ONLY = ["brokenCode", "infiniteLoop", "printFlood"];
const STORY_ONLY = ["fatalThenBack", "startAgain"];

// The mistakes a choice lesson can make, by the shape of its questions.
const CHOICE_ONLY = ["wrongSingle", "wrongSet", "underPick"];
// Typed text goes in no box of a choice lesson (Check stays off until a pick).
const TYPED = ["empty", "nearMiss", "junk", "huge", "unicode", "html", "sqlShell"];
const LETTERS = "abcdefgh";
const lettersOf = (key) => key.split(",").filter(Boolean);

/**
 * A choice lesson's wrong solution of `name`, from its key: a wrong single
 * pick (the first wrong letter, on the first required choose-1 question), a wrong set
 * (the last correct swapped for the first wrong, on the first required choose-N), or
 * an under-pick (the last correct dropped, on the first required choose-N). Null when
 * the lesson has no question of that shape. Every other question stays right.
 */
export function choiceWrong(ctx, name) {
  const list = [...ctx.solution.list];
  const want = name === "wrongSingle" ? (n) => n === 1 : (n) => n > 1;
  // Stretch (optional) questions never block a pass, so a wrong answer there proves nothing.
  const i = list.findIndex((key, j) => !ctx.choiceOptional?.[j] && want(lettersOf(key).length));
  if (i < 0) return null;
  const correct = lettersOf(list[i]);
  if (name === "underPick") list[i] = correct.slice(0, -1).join(",");
  else {
    const wrong = [...LETTERS.slice(0, ctx.choiceCounts[i])].find((l) => !correct.includes(l));
    if (wrong === undefined) return null;
    list[i] = (name === "wrongSingle" ? [wrong] : [...correct.slice(0, -1), wrong]).sort().join(",");
  }
  return { kind: "choice", list };
}

const choiceMistakes = (ctx) => CHOICE_ONLY.filter((n) => choiceWrong(ctx, n));
const isChoice = (ctx) => ctx.checkType === "choice" && ctx.solution?.kind === "choice";

/** The mistakes `ctx`'s work area can make (none where the browser can't play). */
export function validMistakes(ctx) {
  if (isChoice(ctx)) return [...COMMON.filter((n) => !TYPED.includes(n)), ...choiceMistakes(ctx)];
  if (ctx.workArea === "answer") return [...COMMON];
  if (ctx.workArea === "story") return [...COMMON, ...STORY_ONLY];
  if (ctx.workArea === "editor") return [...COMMON, ...(langOf(ctx) ? CODE_ONLY : [])];
  return [];
}

/**
 * What a run draws for a lesson: `force` (`{"course/key": [names]}`) if set,
 * else the draw from the lesson's context WITH its solution, which a choice
 * lesson needs to know its shape (the pass's own ctx has none until the hook).
 */
export function mistakesFor(lctx, solution, seed, force = {}) {
  return force[`${lctx.course}/${lctx.key}`] ?? drawMistakes({ ...lctx, solution }, seed);
}

/** 1 to 4 distinct mistakes for a lesson, from its own seed. */
export function drawMistakes(ctx, seed) {
  // A choice lesson always makes each wrong pick it has; the rest is drawn.
  const always = isChoice(ctx) ? choiceMistakes(ctx) : [];
  const pool = validMistakes(ctx).filter((n) => !always.includes(n));
  if (!pool.length) return always;
  const rnd = prng(lessonSeed(seed, ctx.course, ctx.key));
  const n = Math.min(pool.length, 1 + rnd.int(4));
  return [...always, ...Array.from({ length: n }, () => pool.splice(rnd.int(pool.length), 1)[0])];
}

// ---------- helpers the mistakes share ----------

// The wrong input as readSolution's shape for this lesson: `text` in every
// answer box, or as the editor file.
function wrongSolution(ctx, text) {
  const s = ctx.solution;
  if (s.kind === "choice") return choiceWrong(ctx, choiceMistakes(ctx)[0]);
  if (s.kind === "answers") return { kind: "answers", list: s.list.map(() => text) };
  if (s.kind === "files") return { kind: "files", files: { [Object.keys(s.files)[0]]: text }, removed: [] };
  return { kind: "answer", text };
}

// Presses Check or Run; a refusal by the run limit is waited out and tried
// again, as in playLesson. The response, or null if none was sent.
async function pressThrough(act, ctx, opts) {
  for (let tries = 0; ; tries++) {
    const resp = await press(act, ctx, opts);
    if (!resp || resp.status() !== 429) return resp;
    if (tries >= MAX_THROTTLED) {
      act.recorder.problem({ kind: "throttled", detail: `turned away ${tries + 1} times` });
      return resp;
    }
    const secs = Number(resp.headers()["retry-after"]);
    const wait = Number.isFinite(secs) && secs > 0 ? secs : 1;
    await act.recorder.waitOut(ctx.course, wait); // left out of the mistake's time
  }
}

/**
 * Enters `solution` (a wrong one), Runs it when `run` and the lesson can,
 * Checks, and judges what the page shows. `judged`: the input is surely
 * wrong, so a pass moment is `wrong answer marked right`.
 */
async function tryWrong(act, ctx, name, solution, { judged = true, run = false, double = false } = {}) {
  const page = act.page;
  if (await enterSolution(act, ctx, solution)) return; // can't be entered here: playLesson says why
  if (run && await page.locator("#view .action-bar button.secondary").count()) await pressThrough(act, ctx, { run: true });
  const resp = await pressThrough(act, ctx, { double });
  if (resp && resp.status() >= 500) return; // the recorder's server-error
  if (judged && await page.locator("#view .pass-moment:not([hidden]) .pass-word").count()) {
    act.recorder.problem({ kind: "wrong answer marked right", detail: `${name}: ${preview(solution)}` });
  }
}

const preview = (s) => JSON.stringify(s.kind === "answer" ? s.text : s.kind === "answers" || s.kind === "choice" ? s.list : Object.values(s.files)[0]).slice(0, 120);

// What is on screen after a mistake: no raw trace in the app's own messages,
// and no markup from the input drawn as markup.
async function lookAtScreen(act, name) {
  const page = act.page;
  const seen = await page.evaluate(() => {
    const v = document.getElementById("view");
    const texts = [...v.querySelectorAll("p.status, p.error, .hint-msg, .outcome-region")].map((x) => x.textContent);
    const bold = [...v.querySelectorAll(".outcome-region b, p.status b, .run-output b")].filter((b) => b.textContent === "x").length;
    return { texts, bold };
  });
  const raw = seen.texts.find(isRawError);
  if (raw) act.recorder.problem({ kind: "raw error on screen", detail: raw.trim().slice(0, 300) });
  if (name === "html" && seen.bold) act.recorder.problem({ kind: "html not escaped", detail: "the answer's <b>x</b> was drawn as bold text" });
}

// After leaving and coming back: the lesson is usable again (a story has
// drawn its scene, and its final question if it was open).
async function settle(act, ctx) {
  if (ctx.workArea !== "story") return;
  const page = act.page;
  await page.locator("#view .story-step").waitFor({ timeout: act.stepMs });
  const s = await ctx.story.latest();
  if (s?.final_unlocked) await page.locator("#view section.story-final:not([hidden])").waitFor({ timeout: act.stepMs });
}

// A story button that posts a new path: wait for its answer and the new scene.
async function storyClick(act, locator) {
  const page = act.page;
  const next = page.waitForResponse(isStory, { timeout: act.stepMs });
  next.catch(() => {});
  await act.click(locator, {
    waitFor: async ({ timeout }) => {
      await next;
      await page.locator("#view .story-choice:not([disabled]), #view .story-good, #view .story-fatal").first().waitFor({ timeout });
    },
  });
}

const isPrefix = (p, of) => p.length <= of.length && p.every((s, i) => s === of[i]);

// Random choices, off the best path where it can, until a fatal ending (or
// none within 40 steps). Returns the story's answer at the ending, or null.
async function toFatal(act, ctx, rnd) {
  for (let i = 0; i < 40; i++) {
    const s = await ctx.story.latest();
    if (s.ending) return s.ending.kind === "good" ? null : s;
    if (!s.choices.length) return null;
    const best = isPrefix(s.path, ctx.bestPath) ? ctx.bestPath[s.path.length] : null;
    const all = s.choices.map((_, j) => j);
    const off = all.filter((j) => s.choices[j].to !== best);
    await storyClick(act, act.page.locator("#view .story-choice").nth(rnd.pick(off.length ? off : all)));
  }
  return null;
}

// Back one step until the path is on the best path again, for playLesson.
async function backToBest(act, ctx) {
  for (let i = 0; i < 60; i++) {
    const s = await ctx.story.latest();
    if (isPrefix(s.path, ctx.bestPath)) return;
    await storyClick(act, act.page.locator("#view .story-step button.text-button"));
  }
  throw new Error("the story never came back to its best path");
}

// ---------- the mistakes ----------

const typed = (name, text) => (act, ctx) => tryWrong(act, ctx, name, wrongSolution(ctx, text));
const code = (name) => (act, ctx) => tryWrong(act, ctx, name, wrongSolution(ctx, CODE[langOf(ctx)][name]), { run: true });

/** Each `(act, ctx, rnd) -> Promise<void>`; `ctx` is the lesson's, with `solution` and (stories) `story`. */
export const MISTAKES = {
  wrongSingle: (act, ctx) => tryWrong(act, ctx, "wrongSingle", choiceWrong(ctx, "wrongSingle")),
  wrongSet: (act, ctx) => tryWrong(act, ctx, "wrongSet", choiceWrong(ctx, "wrongSet")),
  underPick: (act, ctx) => tryWrong(act, ctx, "underPick", choiceWrong(ctx, "underPick")),
  empty: typed("empty", ""),
  nearMiss: (act, ctx) => {
    const s = ctx.solution;
    if (s.kind === "answers") {
      const i = Math.max(0, s.list.findIndex((a) => a.trim()));
      return tryWrong(act, ctx, "nearMiss", { kind: "answers", list: s.list.map((a, j) => (j === i ? nearMissText(a) : a)) });
    }
    if (s.kind === "files") {
      // One character off in code may still work (a comment): not judged.
      const [name, text] = Object.entries(s.files)[0];
      return tryWrong(act, ctx, "nearMiss", { kind: "files", files: { [name]: nearMissText(text) }, removed: [] }, { judged: false });
    }
    return tryWrong(act, ctx, "nearMiss", { kind: "answer", text: nearMissText(s.text) });
  },
  junk: (act, ctx, rnd) => tryWrong(act, ctx, "junk", wrongSolution(ctx, junkText(rnd))),
  huge: typed("huge", TEXT.huge),
  unicode: typed("unicode", TEXT.unicode),
  html: typed("html", TEXT.html),
  sqlShell: typed("sqlShell", TEXT.sqlShell),
  brokenCode: code("brokenCode"),
  infiniteLoop: code("infiniteLoop"),
  printFlood: code("printFlood"),

  hint: async (act, ctx) => {
    const page = act.page;
    await showPanel(act, "lesson"); // on a phone the hint is on the Lesson tab
    const btn = page.locator("#view button.hint");
    if (!(await btn.count()) || !(await btn.isVisible()) || (await btn.getAttribute("aria-expanded")) === "true") return;
    const recorded = page.waitForResponse((r) => r.request().method() === "POST" && new URL(r.url()).pathname.endsWith("/hint"), { timeout: act.stepMs });
    recorded.catch(() => {});
    await act.click(btn, { waitFor: page.locator("#view #lesson-hint:not([hidden])") });
    await recorded.catch(() => null);
  },
  showAnswer: async (act, ctx, rnd) => {
    const page = act.page;
    const btn = page.locator("#view button.show-answer");
    // Offered after a failed Check: fail one first.
    if (!(await btn.isVisible())) await tryWrong(act, ctx, "showAnswer", wrongSolution(ctx, junkText(rnd)));
    if (!(await btn.isVisible())) return;
    await act.click(btn, { waitFor: page.locator("#view .solution:not([hidden])") }); // its confirm() is accepted (runMessy)
  },
  reload: async (act, ctx) => {
    await act.reload();
    await settle(act, ctx);
  },
  backForward: async (act, ctx) => {
    await act.back();
    await act.forward();
    await settle(act, ctx);
  },
  leaveAndReturn: async (act, ctx) => {
    const page = act.page;
    const library = page.locator('header a[data-nav="library"], a[data-nav="library"]').first();
    if (await library.isVisible()) await act.click(library);
    else await act.goto("#/");
    let back = await openLesson(act, ctx);
    // At phone width the lesson may be past the phone window: back to the
    // desktop width, where it opens, so the rest of the lesson is still played.
    if (back.notPlayed && ctx.phone.on) {
      await toDesktop(act, ctx);
      back = await openLesson(act, ctx);
    }
    if (back.notPlayed) throw new Error(`the lesson can't be played after coming back: ${back.notPlayed}`);
    await settle(act, ctx);
  },
  doubleCheck: (act, ctx, rnd) => tryWrong(act, ctx, "doubleCheck", wrongSolution(ctx, junkText(rnd)), { double: true }),
  phoneWidth: async (act, ctx) => {
    await act.page.setViewportSize(PHONE);
    ctx.phone.on = true;
    await phoneOverflow(act);
  },

  fatalThenBack: async (act, ctx, rnd) => {
    const fatal = await toFatal(act, ctx, rnd);
    const go = act.page.locator("#view .story-fatal .story-actions button.primary");
    if (fatal && await go.count()) await storyClick(act, go);
    await backToBest(act, ctx);
  },
  startAgain: async (act, ctx, rnd) => {
    const fatal = await toFatal(act, ctx, rnd);
    if (fatal) await storyClick(act, act.page.locator("#view .story-fatal .story-actions button.outline"));
    await backToBest(act, ctx);
  },
};

// Sideways scroll at phone width (§5), after the layout has settled.
async function phoneOverflow(act) {
  const page = act.page;
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  if (await checkOverflow(page)) {
    const w = await page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
    act.recorder.problem({ kind: "sideways scroll", detail: `at ${PHONE.width} px the page is ${w[0]} px wide (${w[1]} px shown)` });
  }
}

// The latest story answer the page received, in order.
function storyTracker(page) {
  let chain = Promise.resolve();
  let last = null;
  const on = (r) => {
    if (!isStory(r) || r.status() !== 200) return;
    chain = chain.then(() => r.json().then((j) => { last = j; }, () => {}));
  };
  page.on("response", on);
  return { latest: () => chain.then(() => last), stop: () => page.off("response", on) };
}

/**
 * At phone width a reload or a return can show the phone's card for a lesson
 * past its window ("Not open on this phone yet"), with no work area. Rather
 * than stop there (a hang before), the width goes back to the desktop's and
 * the lesson is drawn again, so its other mistakes and its Check still run.
 * True when it did.
 */
export async function leavePhoneCard(act, ctx) {
  if (!ctx.phone?.on || !(await phoneAway(act.page))) return false;
  await toDesktop(act, ctx);
  await settle(act, ctx);
  return true;
}

/** Back to the desktop width, the current route drawn again there. */
async function toDesktop(act, ctx) {
  if (ctx.desktop) await act.page.setViewportSize(ctx.desktop);
  ctx.phone.on = false;
  await redrawAtDesktop(act);
}

/**
 * A resize doesn't redraw the page. A course page drawn at phone width keeps
 * its locked rows (no links) after the width goes back, and the next
 * lesson's `toCourse` finds it already showing, so every later lesson of the
 * course would stop there. Draws the current route again at desktop width.
 */
export async function redrawAtDesktop(act) {
  try {
    const hash = await act.page.evaluate(() => location.hash);
    if (hash) await act.goto(hash);
  } catch { /* a hang is recorded by act; the next lesson opens by its own route */ }
}

// ---------- the pass ----------

/**
 * Like runClean (same arguments, same result) plus `seed`, recorded on
 * every problem, and `mistakes`: what each lesson drew, in order. `force`
 * (`{"course/key": [names]}`) replaces a lesson's draw; `inspect(page,
 * ctx, name)` looks at the page after each mistake (both for tests).
 */
export async function runMessy({ page, recorder, catalogue, solutions, bestPaths = {}, act, seed, force = {}, inspect = null }) {
  if (!Number.isInteger(seed)) throw new Error(`the messy pass needs an integer seed, not ${seed}`);
  act ??= new Act(page, recorder);
  recorder.seed = seed;
  const desktop = page.viewportSize();
  const mistakes = [];
  // Show answer asks first (confirm), and leaving with unsaved work may ask
  // (beforeunload): a learner says yes. An alert is the html mistake's
  // <script> running.
  const onDialog = (d) => {
    if (d.type() === "alert") {
      recorder.problem({ kind: "html not escaped", detail: `a script ran: alert(${d.message()})` });
      return d.dismiss().catch(() => {});
    }
    return d.accept().catch(() => {});
  };
  page.on("dialog", onDialog);

  const lessonHooks = (lctx, solution) => {
    const id = `${lctx.course}/${lctx.key}`;
    const names = mistakesFor(lctx, solution, seed, force);
    mistakes.push({ course: lctx.course, lesson: lctx.key, mistakes: names });
    if (!names.length) return {};
    const rnd = prng(lessonSeed(seed, lctx.course, lctx.key, "do"));
    const story = lctx.workArea === "story" ? storyTracker(page) : null;
    const ctx = { ...lctx, solution, story, phone: { on: false }, desktop };
    const run = async (list) => {
      for (const name of list) {
        await recorder.begin(`mistake ${name}`, { course: lctx.course, lesson: lctx.key });
        recorder.mistake = name;
        try {
          await MISTAKES[name](act, ctx, rnd);
          await leavePhoneCard(act, ctx);
          await lookAtScreen(act, name);
          await inspect?.(page, ctx, name);
        } finally {
          recorder.mistake = null;
          await recorder.end();
        }
      }
    };
    return {
      beforePath: story ? async () => { await run(names.filter((n) => STORY_ONLY.includes(n))); return story.latest(); } : undefined,
      wrongFirst: () => run(names.filter((n) => !STORY_ONLY.includes(n))),
      after: async () => {
        story?.stop();
        if (!ctx.phone.on) return;
        // Still at phone width once the lesson is done: the pass moment too.
        await recorder.begin("phone width", { course: lctx.course, lesson: lctx.key });
        try { await phoneOverflow(act); } catch { /* the page is gone: the lesson's own result says so */ } finally { await recorder.end(); }
        await page.setViewportSize(desktop);
        await recorder.begin("desktop width", { course: lctx.course, lesson: lctx.key });
        try { await redrawAtDesktop(act); } finally { await recorder.end(); }
      },
    };
  };

  try {
    const out = await runPass({ page, recorder, catalogue, solutions, bestPaths, act, lessonHooks });
    return { ...out, seed, mistakes };
  } finally {
    page.off("dialog", onDialog);
    if (desktop) await page.setViewportSize(desktop).catch(() => {});
  }
}
