// Run folders (design §7): one per run, `<resultsDir>/runs/<UTC stamp>-<machine>/`,
// holding summary.json, traces and screenshots. The last 30 are kept.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

// Where runs go by default. Here, with Node's own modules only, so
// validate-course.mjs can name it without loading Playwright.
export const DEFAULT_RESULTS = path.join(os.homedir(), ".local", "share", "trainer-tester");

const STAMP = /^\d{4}-\d{2}-\d{2}T\d{2}-\d{2}-\d{2}Z-/;
const runsDir = (resultsDir) => path.join(resultsDir, "runs");
const safe = (s) => String(s || "unknown").replace(/[^A-Za-z0-9_.-]+/g, "_");

/** A fresh run folder, named by UTC start time and machine; returns its path. */
export function newRunFolder(resultsDir, machine, now = Date.now()) {
  const stamp = new Date(now).toISOString().replace(/\.\d+Z$/, "Z").replace(/:/g, "-");
  const base = `${stamp}-${safe(machine)}`;
  fs.mkdirSync(runsDir(resultsDir), { recursive: true });
  for (let i = 0; ; i++) {
    const dir = path.join(runsDir(resultsDir), i ? `${base}-${i}` : base);
    try { fs.mkdirSync(dir); return dir; } catch (e) { if (e.code !== "EEXIST") throw e; }
  }
}

// Written beside, then renamed in: a crash never leaves half a summary.
function writeJson(file, obj) {
  const tmp = `${file}.tmp`;
  fs.writeFileSync(tmp, JSON.stringify(obj, null, 2));
  fs.renameSync(tmp, file);
}

export function writeSummary(dir, summary) {
  writeJson(path.join(dir, "summary.json"), summary);
}

/** Marks a run folder `interrupted` (Ctrl-C or crash); whatever was written stays. */
export function markInterrupted(dir) {
  const file = path.join(dir, "summary.json");
  let s = {};
  try { s = JSON.parse(fs.readFileSync(file, "utf8")); } catch { /* none yet, or unreadable */ }
  if (["server-died", "harness-failed"].includes(s.status)) return; // already final: that is the truer status
  writeJson(file, { courses: [], problems: [], steps: [], ...s, status: "interrupted" });
}

/** Deletes all but the newest `keep` run folders (names sort by start time). */
export function prune(resultsDir, keep = 30) {
  let names;
  try { names = fs.readdirSync(runsDir(resultsDir)); } catch { return []; }
  const stamped = names.filter((n) => STAMP.test(n)).sort();
  const drop = stamped.slice(0, Math.max(0, stamped.length - keep));
  for (const n of drop) fs.rmSync(path.join(runsDir(resultsDir), n), { recursive: true, force: true });
  return drop;
}
