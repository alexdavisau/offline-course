// The recorder: one record per step (clicks, time to ready, the server time
// of its main request) and every problem, tagged with the step it happened
// in (design §5, §6). Pure: it only listens to a page's events.

// A step's main request: Check, Run or the story route (§6).
const MAIN = /\/(check|run|story)$/;
// Chrome logs every 4xx/5xx it loads as a console error of its own. Those
// aren't the app's: 5xx and failed requests are caught by their own
// listeners, and a 4xx is often expected (an answer not saved yet).
const NETWORK_LOG = /^Failed to load resource: /;

const round = (ms) => Math.round(ms * 10) / 10;

export class Recorder {
  constructor() {
    this.steps = [];
    this.problems = [];
    this.pass = null;
    this.seed = null;
    this.throttled = 0; // Checks the server turned away for pace, then tried again
    this.open = null; // the step under way: {step, course, lesson, clicks, t0, serverMs, ok}
  }

  /** Listens to `page` for the problems a page can raise by itself. */
  attach(page, { pass, seed = null }) {
    this.pass = pass;
    this.seed = seed;
    page.on("pageerror", (e) => this.problem({ kind: "page-error", detail: String(e && e.message ? e.message : e) }));
    page.on("console", (m) => {
      if (m.type() !== "error" || NETWORK_LOG.test(m.text())) return;
      this.problem({ kind: "console-error", detail: m.text() });
    });
    page.on("response", (r) => {
      if (r.status() >= 500) this.problem({ kind: "server-error", detail: `${r.status()} from ${r.request().method()} ${r.url()}` });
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

  /** Starts a step of `ctx.lesson` in `ctx.course`. */
  begin(step, { course, lesson = null }) {
    if (this.open) throw new Error(`step ${this.open.step} is still open`);
    this.open = { step, course, lesson, clicks: 0, t0: performance.now(), serverMs: null, ok: true };
  }

  /** One press, tap or key press the tester made in the step under way. */
  click(n = 1) {
    if (this.open) this.open.clicks += n;
  }

  /** Ends the step under way and returns its record. */
  end() {
    const o = this.open;
    if (!o) throw new Error("no step is open");
    this.open = null;
    const rec = { pass: this.pass, course: o.course, lesson: o.lesson, step: o.step, clicks: o.clicks, ms: round(performance.now() - o.t0), serverMs: o.serverMs, ok: o.ok };
    this.steps.push(rec);
    return rec;
  }

  /** Records a problem; inside a step it is that step's, and the step is not ok. */
  problem(p) {
    const o = this.open;
    if (o) o.ok = false;
    this.problems.push({ ...p, pass: this.pass, seed: this.seed, course: p.course ?? o?.course ?? null, lesson: p.lesson ?? o?.lesson ?? null, step: p.step ?? o?.step ?? null });
  }

  /** Steps rolled up per lesson, in the order first met. */
  lessons() {
    return rollUp(this.steps, (s) => `${s.course}\n${s.lesson}`, (s) => ({ pass: s.pass, course: s.course, lesson: s.lesson }), "steps");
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
