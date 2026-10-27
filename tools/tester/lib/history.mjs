// history.db (design §7): one row per step per clean run, on node:sqlite.
// Only a `full` run's clean pass enters it, as the median of its repeats.
import fs from "node:fs";
import path from "node:path";
import { DatabaseSync } from "node:sqlite";

export const median = (xs) => {
  const s = xs.filter((x) => x !== null && x !== undefined).sort((a, b) => a - b);
  if (!s.length) return null;
  const m = s.length >> 1;
  return s.length % 2 ? s[m] : Math.round(((s[m - 1] + s[m]) / 2) * 10) / 10;
};

/** The rows a summary would add: its clean steps, the repeats of each step reduced to the median. */
export function cleanRows(summary) {
  if (summary.mode !== "full" || !["ok", "problems"].includes(summary.status)) return [];
  const groups = new Map();
  for (const s of summary.steps ?? []) {
    if (s.pass !== "clean" || !s.ok) continue; // a step that raised a problem isn't a clean timing
    if (s.throttled) continue; // a Check the run limit turned away isn't the Check's timing
    const k = JSON.stringify([s.course, s.lesson, s.step]);
    if (!groups.has(k)) groups.set(k, []);
    groups.get(k).push(s);
  }
  return [...groups.values()].map((g) => ({
    course: g[0].course, lesson: g[0].lesson, step: g[0].step,
    clicks: median(g.map((s) => s.clicks)), ms: median(g.map((s) => s.ms)), server_ms: median(g.map((s) => s.serverMs)),
  }));
}

// How long a write waits for another run's lock on history.db before failing.
export const BUSY_MS = 10_000;

export class History {
  constructor(dbPath, { busyMs = BUSY_MS } = {}) {
    if (dbPath !== ":memory:") fs.mkdirSync(path.dirname(dbPath), { recursive: true });
    this.db = new DatabaseSync(dbPath);
    this.db.exec(`PRAGMA busy_timeout = ${Math.max(0, Math.floor(busyMs))}`);
    this.db.exec(`CREATE TABLE IF NOT EXISTS steps (
      run_id TEXT NOT NULL, machine TEXT NOT NULL, "commit" TEXT, ended_ms INTEGER NOT NULL,
      course TEXT, lesson TEXT, step TEXT, clicks REAL, ms REAL, server_ms REAL);
      CREATE INDEX IF NOT EXISTS steps_machine ON steps (machine, ended_ms);
      CREATE INDEX IF NOT EXISTS steps_run ON steps (run_id)`);
  }

  /** Adds a run; returns the rows added (0 for a quick, interrupted, server-died or failed run). */
  addRun(summary) {
    const rows = cleanRows(summary);
    if (!rows.length) return 0;
    const ins = this.db.prepare(`INSERT INTO steps (run_id, machine, "commit", ended_ms, course, lesson, step, clicks, ms, server_ms) VALUES (?,?,?,?,?,?,?,?,?,?)`);
    this.db.exec("BEGIN");
    try {
      this.db.prepare("DELETE FROM steps WHERE run_id = ?").run(summary.run_id); // re-adding a run replaces it
      for (const r of rows) ins.run(summary.run_id, summary.machine, summary.commit ?? null, summary.ended_ms, r.course, r.lesson, r.step, r.clicks, r.ms, r.server_ms);
      // Keep the last 30 runs per machine, as the run folders are.
      this.db.prepare(`DELETE FROM steps WHERE machine = ? AND run_id NOT IN (SELECT run_id FROM steps WHERE machine = ? GROUP BY run_id ORDER BY MAX(ended_ms) DESC, run_id DESC LIMIT 30)`).run(summary.machine, summary.machine);
      this.db.exec("COMMIT");
    } catch (e) { this.db.exec("ROLLBACK"); throw e; }
    return rows.length;
  }

  /** The last `n` runs on `machine`, newest first: {run_id, machine, commit, ended_ms, rows}. */
  recentRuns(machine, n = 5) {
    const runs = this.db.prepare(`SELECT run_id, machine, "commit", ended_ms FROM steps WHERE machine = ? GROUP BY run_id ORDER BY ended_ms DESC, run_id DESC LIMIT ?`).all(machine, n);
    const q = this.db.prepare("SELECT course, lesson, step, clicks, ms, server_ms FROM steps WHERE run_id = ?");
    return runs.map((r) => ({ ...r, rows: q.all(r.run_id).map((x) => ({ ...x })) }));
  }

  /** Series for the report: per-course totals and the 10 slowest lessons (by latest run), oldest first. */
  trend(machine, n = 30) {
    const runs = this.recentRuns(machine, n).reverse();
    const courses = new Map(), lessons = new Map();
    for (const run of runs) {
      const c = new Map(), l = new Map();
      for (const r of run.rows) {
        c.set(r.course, (c.get(r.course) ?? 0) + r.ms);
        const k = JSON.stringify([r.course, r.lesson]);
        l.set(k, (l.get(k) ?? 0) + r.ms);
      }
      for (const [k, ms] of c) (courses.get(k) ?? courses.set(k, []).get(k)).push({ run_id: run.run_id, ended_ms: run.ended_ms, ms });
      for (const [k, ms] of l) (lessons.get(k) ?? lessons.set(k, []).get(k)).push({ run_id: run.run_id, ended_ms: run.ended_ms, ms });
    }
    const last = (pts) => pts[pts.length - 1].ms;
    return {
      courses: [...courses].map(([course, points]) => ({ course, points })).sort((a, b) => last(b.points) - last(a.points)),
      lessons: [...lessons].map(([k, points]) => { const [course, lesson] = JSON.parse(k); return { course, lesson, points }; })
        .sort((a, b) => last(b.points) - last(a.points)).slice(0, 10),
    };
  }

  close() { this.db.close(); }
}
