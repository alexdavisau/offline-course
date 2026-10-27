// The monkey pass (design §4.3): on each screen, random clicks, typing and
// key presses on whatever is visible, for a fixed time, seeded. It never
// tries to finish anything; it only looks for problems (§5). A short deny
// list keeps it from ending its own run, and from leaving the origin.
import { Act, Hang, checkOverflow } from "../lib/act.mjs";
import { prng, lessonSeed } from "../lib/prng.mjs";
import { lessonHash, moduleHash } from "../lib/play.mjs";

// Work areas that run on the server; terminal and neovim need the Mac app (§4.4).
const SERVER_AREAS = new Set(["answer", "editor", "story"]);

/**
 * The screens to roam, as hashes: the library, then per course its page and
 * one lesson of each work area that runs on the server (an adventure is the
 * `story` one), then My progress and the account page.
 */
export function monkeyScreens(catalogue) {
  const out = ["#/"];
  for (const c of catalogue) {
    out.push(moduleHash(c.id));
    const seen = new Set();
    for (const l of c.lessons) {
      if (!SERVER_AREAS.has(l.workArea) || seen.has(l.workArea)) continue;
      seen.add(l.workArea);
      out.push(lessonHash(c.id, l.key));
    }
  }
  out.push("#/progress", "#/account");
  return out;
}

// Never clicked: whatever would sign out, delete or reset (matched on a
// control's text, label and title).
export const DENY = /sign out|log out|delete|remove|reset password/i;
const TARGETS = "button, a, input, textarea, [role=button], .CodeMirror";
const KEYS = ["Enter", "Escape", "Tab", "Backspace", "ArrowUp"];
const WORDS = ["hello", "x", "SELECT * FROM t;", "<b>x</b>", "print('hi')", "ünï", "😀", "0", "-1", "   ", "a".repeat(300), "' OR 1=1 --", "{{}}", "../../etc/passwd"];
const CLICK_MS = 700; // a target that can't be clicked in this long is skipped
const SETTLE_MS = 20; // let the page react before the next look

// In the page: tags the visible, enabled, allowed targets with
// `data-monkey="n"` and returns whether each takes typing.
function tagTargets({ deny, targets }) {
  const re = new RegExp(deny.source, deny.flags);
  for (const e of document.querySelectorAll("[data-monkey]")) e.removeAttribute("data-monkey");
  const out = [];
  for (const el of document.querySelectorAll(targets)) {
    const tag = el.tagName;
    if (el.matches(":disabled") || el.getAttribute("aria-disabled") === "true" || el.closest("[inert]")) continue;
    if (tag === "INPUT" && ["hidden", "file"].includes(el.type)) continue;
    if (tag === "TEXTAREA" && el.closest(".CodeMirror")) continue; // its editor stands for it
    const r = el.getBoundingClientRect();
    const css = getComputedStyle(el);
    if (r.width < 2 || r.height < 2 || css.visibility !== "visible" || css.pointerEvents === "none") continue;
    // On screen but covered (a dialog over the page): a click would only wait.
    const x = r.left + r.width / 2, y = r.top + r.height / 2;
    if (x >= 0 && y >= 0 && x < innerWidth && y < innerHeight) {
      const hit = document.elementFromPoint(x, y);
      if (hit && !el.contains(hit) && !hit.contains(el)) continue;
    }
    const typable = el.classList.contains("CodeMirror") || tag === "TEXTAREA" || (tag === "INPUT" && !["checkbox", "radio", "button", "submit", "reset", "image", "range", "color"].includes(el.type));
    if (!typable) {
      // Code and typed text are the learner's; only controls are read.
      const said = [el.innerText, el.value, el.getAttribute("aria-label"), el.title].join(" ");
      if (re.test(said)) continue;
    }
    if (tag === "A") {
      let u;
      try { u = new URL(el.href, location.href); } catch { continue; }
      if (!/^https?:$/.test(u.protocol) || u.origin !== location.origin || el.hasAttribute("download")) continue;
    }
    el.setAttribute("data-monkey", String(out.length));
    out.push(typable);
  }
  return out;
}

// In the page: whether the focused element is one Enter must not press.
function focusDenied({ deny }) {
  const el = document.activeElement;
  if (!el || el === document.body) return false;
  if (el.tagName === "A") { try { if (new URL(el.href, location.href).origin !== location.origin) return true; } catch { return true; } }
  const typing = ["TEXTAREA", "INPUT"].includes(el.tagName) || el.closest(".CodeMirror");
  return !typing && new RegExp(deny.source, deny.flags).test([el.innerText, el.value, el.getAttribute("aria-label"), el.title].join(" "));
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const text = (rnd) => {
  const n = 1 + rnd.int(3);
  return Array.from({ length: n }, () => rnd.pick(WORDS)).join(rnd.chance(0.5) ? " " : "");
};

// Where a screen's hash puts the run, for the recorder's course and lesson.
function whereIs(hash) {
  const [kind, course, lesson] = hash.replace(/^#\/?/, "").split("/").map((s) => (s ? decodeURIComponent(s) : null));
  return { course: kind === "m" || kind === "l" ? course : null, lesson: kind === "l" ? lesson : null };
}

/**
 * Roams each of `screens` (hashes) for `seconds`, as the page already
 * signed in. Returns `{seed, screens: [{screen, actions, ms}]}`; problems
 * go to the recorder, each screen being one step (`monkey <hash>`). Each
 * screen's draws come from the run's `seed` and its hash, so one screen
 * replays alone.
 */
export async function runMonkey({ page, recorder, seed, seconds = 30, screens, act }) {
  if (!Number.isInteger(seed)) throw new Error(`the monkey pass needs an integer seed, not ${seed}`);
  act ??= new Act(page, recorder);
  recorder.seed = seed;
  const context = page.context();
  const origin = new URL(page.url()).origin;
  // A confirm (Show answer, leaving unsaved work) is answered yes, an alert dismissed.
  const onDialog = (d) => (d.type() === "alert" ? d.dismiss() : d.accept()).catch(() => {});
  // A link that opens a tab: it is closed, the roaming stays on this page.
  const onPage = (p) => { if (p !== page) p.close().catch(() => {}); };
  page.on("dialog", onDialog);
  context.on("page", onPage);
  const out = [];
  try {
    for (const screen of screens) {
      const t0 = Date.now();
      const done = { screen, actions: 0 };
      await recorder.begin(`monkey ${screen}`, whereIs(screen));
      try {
        await roam(page, act, recorder, { screen, rnd: prng(lessonSeed(seed, screen, "monkey")), until: t0 + seconds * 1000, origin, done });
        // Sideways scroll at the width the page has now (§5).
        if (await checkOverflow(page)) {
          const w = await page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
          recorder.problem({ kind: "sideways scroll", detail: `on ${screen} the page is ${w[0]} px wide (${w[1]} px shown)` });
        }
      } catch (e) {
        if (!(e instanceof Hang)) recorder.problem({ kind: "tester-error", detail: String(e?.message ?? e) });
      } finally {
        await recorder.end();
      }
      out.push({ ...done, ms: Date.now() - t0 });
    }
  } finally {
    page.off("dialog", onDialog);
    context.off("page", onPage);
  }
  return { seed, screens: out };
}

// One screen: open it, then act at random until the time is up. Whatever
// takes the page off the screen (a link, a button) is followed by a return.
async function roam(page, act, recorder, { screen, rnd, until, origin, done }) {
  const arg = { deny: { source: DENY.source, flags: DENY.flags }, targets: TARGETS };
  const back = async () => {
    if (new URL(page.url()).origin !== origin) await page.goBack({ timeout: 5000 }).catch(() => {});
    if (await page.evaluate(() => location.hash) !== screen) await act.goto(screen);
  };
  await act.goto(screen);
  while (Date.now() < until) {
    const roll = rnd.next();
    try {
      // Inside the try: a full navigation (a link, a reload) can destroy the
      // page's context mid-look, which is the page changing, not a problem.
      await back();
      const typable = await page.evaluate(tagTargets, arg);
      if (!typable.length || roll >= 0.8) {
        // A key press where the focus is, but never Enter on a denied control.
        let key = rnd.pick(KEYS);
        if (key === "Enter" && await page.evaluate(focusDenied, arg)) key = "Escape";
        await page.keyboard.press(key);
      } else {
        const i = rnd.int(typable.length);
        const target = page.locator(`[data-monkey="${i}"]`);
        await target.click({ timeout: CLICK_MS });
        // The click may have moved the focus (a dialog's button, a new
        // view): typing a space into a denied control would press it.
        if (typable[i] && roll >= 0.55 && !(await page.evaluate(focusDenied, arg))) await page.keyboard.type(text(rnd));
      }
    } catch (e) {
      // A target that moved, was covered or went away is the page changing
      // under the monkey, not a problem; a closed page is the run's end.
      if (page.isClosed()) throw e;
      if (e?.name !== "TimeoutError" && !/not attached|detached|not stable|not visible|intercepts|outside of the viewport|Execution context was destroyed/i.test(String(e?.message))) throw e;
      await sleep(SETTLE_MS);
      continue;
    }
    recorder.click();
    done.actions += 1;
    await sleep(SETTLE_MS);
  }
  await back();
}
