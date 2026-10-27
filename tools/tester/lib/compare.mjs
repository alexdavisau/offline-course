// Comparison (design §7): a full run's clean steps against the median of the
// last 5 earlier runs on the same machine. Slower or faster means more than
// 20 % AND at least 100 ms (so tiny steps don't cry wolf); any change in a
// click count is flagged. Steps, lessons (summed steps) and courses (summed lessons).
import { cleanRows, median } from "./history.mjs";

export const NEEDED = 5;
export const PCT = 0.2;
export const MIN_MS = 100;
export const MIN_SAMPLES = 3; // a step needs this many of the baseline runs to have a median

// A lesson or course is only comparable when it holds the same steps in the
// current run and in every baseline run (a failed or new step would otherwise
// make a false speed-up or slowdown); else it is reported as not comparable.
const sig = (g) => [...g.steps].sort().join("|");

// Totals per level for a list of {course, lesson, step, clicks, ms} rows.
function levels(rows) {
  const m = new Map();
  const add = (k, level, row, r) => {
    const g = m.get(k) ?? m.set(k, { level, course: row.course, lesson: level === "course" ? null : row.lesson, step: level === "step" ? row.step : null, ms: 0, clicks: 0, steps: [] }).get(k);
    g.ms += r.ms; g.clicks += r.clicks;
    g.steps.push(JSON.stringify([r.lesson, r.step]));
  };
  for (const r of rows) {
    add(JSON.stringify(["step", r.course, r.lesson, r.step]), "step", r, r);
    add(JSON.stringify(["lesson", r.course, r.lesson]), "lesson", r, r);
    add(JSON.stringify(["course", r.course]), "course", r, r);
  }
  return m;
}

/**
 * `history` is `History#recentRuns` output (or a History); other machines'
 * runs and the current run itself are ignored.
 */
export function compare(current, history, machine) {
  const runs = (typeof history?.recentRuns === "function" ? history.recentRuns(machine, NEEDED + 1) : history ?? [])
    .filter((r) => r.machine === machine && r.run_id !== current.run_id)
    .sort((a, b) => b.ended_ms - a.ended_ms).slice(0, NEEDED);
  const out = { baseline: runs.length, building: runs.length < NEEDED, regressions: [], speedups: [], clickChanges: [], notComparable: [] };
  if (out.building) return out;
  const past = new Map();
  for (const run of runs) for (const [k, g] of levels(run.rows)) (past.get(k) ?? past.set(k, []).get(k)).push(g);
  for (const [k, now] of levels(cleanRows(current))) {
    const was = past.get(k);
    if (!was) continue; // new since the baseline: nothing to compare
    if (now.level === "step") { if (was.length < MIN_SAMPLES) continue; }
    else if (was.length < runs.length || was.some((g) => sig(g) !== sig(now))) {
      out.notComparable.push({ level: now.level, course: now.course, lesson: now.lesson, step: null });
      continue;
    }
    const base = median(was.map((g) => g.ms)), baseClicks = median(was.map((g) => g.clicks));
    const { level, course, lesson, step } = now;
    const diff = now.ms - base;
    const item = { level, course, lesson, step, base, now: Math.round(now.ms * 10) / 10, pct: base ? Math.round((diff / base) * 1000) / 10 : null };
    if (Math.abs(diff) >= MIN_MS && base > 0 && Math.abs(diff) / base > PCT) (diff > 0 ? out.regressions : out.speedups).push(item);
    if (now.clicks !== baseClicks) out.clickChanges.push({ level, course, lesson, step, base: baseClicks, now: now.clicks });
  }
  out.regressions.sort((a, b) => b.now - b.base - (a.now - a.base));
  out.speedups.sort((a, b) => a.now - a.base - (b.now - b.base));
  return out;
}
