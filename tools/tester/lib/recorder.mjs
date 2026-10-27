// The recorder: one record per step (clicks, time to ready, the server time
// of its main request) and every problem, tagged with the step it happened
// in, with a screenshot and a Playwright trace of that step (design §5, §6).
// It only listens to a page's events and, given `artifactsDir`, saves files.
import fs from "node:fs";
import path from "node:path";
import { isExpectedClientError, isExpectedError } from "./expected.mjs";

// A step's main request: Check, Run or the story route (§6).
const MAIN = /\/(check|run|story)$/;
// Chrome logs every 4xx/5xx it loads as a console error of its own. Those
// aren't the app's, and the response listener covers the same ground.
const NETWORK_LOG = /^Failed to load resource: /;

// A Check attempt the run limit turned away (markThrottled).
export const THROTTLED_STEP = "check-throttled";

const round = (ms) => Math.round(ms * 10) / 10;
const slug = (s) => String(s ?? "none").replace(/[^A-Za-z0-9_-]+/g, "_").slice(0, 60);

export class Recorder {
  constructor() {
    this.steps = [];
    this.problems = [];
    this.pass = null;
    this.seed = null;
    // Checks the server turned away with its run limit (429), waited for and
    // tried again: per pass, and per course.
    this.throttle = { waits: 0, seconds: 0, byCourse: {} };
    this.at = { course: null, lesson: null }; // where the run is, inside a step or not
    this.open = null; // the step under way: {step, course, lesson, clicks, t0, serverMs, ok, mine}
    this.page = null;
    this.artifactsDir = null;
    this.tracing = false; // the context's tracing is started (first begin)
    this.saved = 0; // artifacts saved, for unique names
    this.signedIn = false; // the learner has finished signing in (signIn sets it)
    this.mistake = null; // the messy mistake under way, by name
    this.expected = []; // deliberate mistakes' friendly refusals met: {status, text, mistake, course, lesson}
    this.pending = new Set(); // error bodies still being read; a step's end waits for them
  }

  /**
   * Listens to `page` for the problems a page can raise by itself. With
   * `artifactsDir`, each step is a trace chunk, and one that ends with
   * problems leaves a screenshot and its trace there.
   */
  attach(page, { pass, seed = null, artifactsDir = null }) {
    this.page = page;
    this.pass = pass;
    this.seed = seed;
    this.artifactsDir = artifactsDir;
    page.on("pageerror", (e) => this.problem({ kind: "page-error", detail: String(e && e.message ? e.message : e) }));
    page.on("console", (m) => {
      if (m.type() !== "error" || NETWORK_LOG.test(m.text())) return;
      this.problem({ kind: "console-error", detail: m.text() });
    });
    page.on("response", (r) => {
      const status = r.status();
      const method = r.request().method();
      const what = `${status} from ${method} ${r.url()}`;
      if (status >= 500) this.problem({ kind: "server-error", detail: what });
      else if (status >= 400 && !isExpectedClientError({ method, url: r.url(), status, signedIn: this.signedIn })) {
        if (this.mistake) this.#judge(r, status, what);
        else this.problem({ kind: "client-error", detail: what });
      }
    });
    page.on("requestfailed", (q) => {
      this.problem({ kind: "request-failed", detail: `${q.method()} ${q.url()}: ${q.failure()?.errorText ?? "failed"}` });
    });
    // The last main request finished in the step is its server time.
    page.on("requestfinished", (q) => {
      if (!this.open || q.method() !== "POST" || !MAIN.test(new URL(q.url()).pathname)) return;
      const t = q.timing();
      if (t && t.requestStart >= 0 && t.responseStart >= 0) this.open.serverMs = round(t.responseStart - t.requestStart);
    });
    return this;
  }

  // A 4xx during a deliberate mistake: expected with the app's friendly
  // message, else a client-error. The body is read first, and the step
  // waits for it (end), so the problem is still that step's.
  #judge(r, status, what) {
    const mistake = this.mistake;
    const at = { ...this.at };
    const read = (async () => {
      const body = await r.text().catch(() => "");
      let text = body;
      try { text = JSON.parse(body)?.error ?? body; } catch { /* not JSON: as sent */ }
      if (isExpectedError(status, text, mistake)) this.expected.push({ status, text, mistake, ...at });
      else this.problem({ kind: "client-error", detail: `${what}: ${String(text).slice(0, 300)}` });
    })();
    this.pending.add(read);
    read.finally(() => this.pending.delete(read));
  }

  /** Where the run is now, for problems raised between steps. */
  context({ course = null, lesson = null }) {
    this.at = { course, lesson };
  }

  /** Starts a step of `ctx.lesson` in `ctx.course` (and its trace chunk). */
  async begin(step, { course, lesson = null }) {
    if (this.open) throw new Error(`step ${this.open.step} is still open`);
    this.context({ course, lesson });
    this.open = { step, course, lesson, clicks: 0, t0: 0, waited: 0, serverMs: null, ok: true, mine: [] };
    if (this.artifactsDir) {
      const tr = this.page.context().tracing;
      if (!this.tracing) {
        fs.mkdirSync(this.artifactsDir, { recursive: true });
        await tr.start({ screenshots: true, snapshots: true });
        this.tracing = true;
      }
      await tr.startChunk({ title: `${course ?? ""}/${lesson ?? ""}/${step}` });
    }
    this.open.t0 = performance.now(); // the chunk's start isn't the step's time
  }

  /** One press, tap or key press the tester made in the step under way. */
  click(n = 1) {
    if (this.open) this.open.clicks += n;
  }

  /** A Check turned away by the run limit, waited for `seconds`. */
  throttled(course, seconds) {
    const t = this.throttle;
    const c = (t.byCourse[course] ??= { waits: 0, seconds: 0 });
    t.waits += 1; t.seconds = round(t.seconds + seconds);
    c.waits += 1; c.seconds = round(c.seconds + seconds);
  }

  /**
   * Waits out a run-limit refusal of `seconds` and counts it (throttled).
   * Inside a step (the messy pass's mistakes) the wait is left out of the
   * step's time, so no step time ever holds one.
   */
  async waitOut(course, seconds) {
    this.throttled(course, seconds);
    const t0 = performance.now();
    await new Promise((r) => setTimeout(r, seconds * 1000));
    if (this.open) this.open.waited += performance.now() - t0;
  }

  /**
   * Ends the step under way and returns its record. A step with problems
   * leaves its screenshot and trace in `artifactsDir`, named on each problem.
   */
  async end() {
    const o = this.open;
    if (!o) throw new Error("no step is open");
    const ms = round(performance.now() - o.t0 - o.waited); // a run-limit wait isn't time to ready
    while (this.pending.size) await Promise.allSettled([...this.pending]);
    const mine = o.mine;
    try {
      if (this.artifactsDir) {
        const tr = this.page.context().tracing;
        if (mine.length) {
          const base = path.join(this.artifactsDir, `${String(++this.saved).padStart(4, "0")}-${slug(o.course)}-${slug(o.lesson)}-${slug(o.step)}`);
          const screenshot = `${base}.png`;
          const trace = `${base}.trace.zip`;
          // Neither a failed screenshot nor a failed trace may hide the
          // step's own result: the problem just goes without that file.
          const shot = await this.page.screenshot({ path: screenshot, fullPage: true }).then(() => true, () => false);
          const traced = await tr.stopChunk({ path: trace }).then(() => true, () => false);
          for (const p of mine) {
            if (shot) p.screenshot = screenshot;
            if (traced) p.trace = trace;
          }
        } else await tr.stopChunk().catch(() => {});
      }
    } finally {
      this.open = null;
    }
    const rec = { pass: this.pass, course: o.course, lesson: o.lesson, step: o.step, clicks: o.clicks, ms, serverMs: o.serverMs, ok: o.ok };
    this.steps.push(rec);
    return rec;
  }

  /**
   * Marks the step just ended as a Check the run limit turned away: it is
   * renamed `check-throttled` and flagged, so neither history, comparison
   * nor the click and time totals take it for the Check that got a verdict.
   * It stays in `steps`; the waits themselves are on `throttle`.
   */
  markThrottled() {
    const s = this.steps[this.steps.length - 1];
    if (!s) throw new Error("no step has ended");
    s.step = THROTTLED_STEP;
    s.throttled = true;
  }

  /** Stops tracing; call once the pass is over. */
  async close() {
    if (this.tracing) await this.page.context().tracing.stop();
    this.tracing = false;
  }

  /** Records a problem; inside a step it is that step's, and the step is not ok. */
  problem(p) {
    const o = this.open;
    const rec = {
      ...p, pass: this.pass, seed: this.seed,
      course: p.course ?? o?.course ?? this.at.course, lesson: p.lesson ?? o?.lesson ?? this.at.lesson, step: p.step ?? o?.step ?? null,
    };
    if (o) { o.ok = false; o.mine.push(rec); }
    this.problems.push(rec);
  }

  /** Steps rolled up per lesson, in the order first met; turned-away Checks aren't counted. */
  lessons() {
    return rollUp(this.steps.filter((s) => !s.throttled), (s) => `${s.course}\n${s.lesson}`, (s) => ({ pass: s.pass, course: s.course, lesson: s.lesson }), "steps");
  }

  /** Lessons rolled up per course, in the order first met. */
  courses() {
    return rollUp(this.lessons(), (l) => l.course, (l) => ({ pass: l.pass, course: l.course }), "lessons");
  }
}

// Sums clicks and ms (and server ms, where known) over `rows` grouped by `key`.
function rollUp(rows, key, head, countName) {
  const out = new Map();
  for (const r of rows) {
    const k = key(r);
    let g = out.get(k);
    if (!g) out.set(k, (g = { ...head(r), clicks: 0, ms: 0, serverMs: null, [countName]: 0, ok: true }));
    g.clicks += r.clicks;
    g.ms = round(g.ms + r.ms);
    if (r.serverMs !== null) g.serverMs = round((g.serverMs ?? 0) + r.serverMs);
    g[countName] += 1;
    g.ok &&= r.ok;
  }
  return [...out.values()];
}
