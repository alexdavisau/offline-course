// Pure: run folders and the history db, on temp dirs and :memory:.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { History } from "../lib/history.mjs";
import { newRunFolder, writeSummary, markInterrupted, prune } from "../lib/results.mjs";

const step = (ms, over = {}) => ({ pass: "clean", course: "c", lesson: "l", step: "check", clicks: 2, ms, serverMs: 10, ok: true, ...over });
export const summary = (over = {}) => ({
  run_id: "r1", machine: "a", commit: "abc", mode: "full", seed: 1, started_ms: 1000, ended_ms: 2000, status: "ok",
  courses: [], problems: [], steps: [step(100), step(300), step(200), step(50, { pass: "messy" })], ...over,
});
const tmp = () => fs.mkdtempSync(path.join(os.tmpdir(), "tester-hist-"));

test("a full run adds one row per step, the median of its repeats", () => {
  const h = new History(":memory:");
  assert.equal(h.addRun(summary()), 1);
  const [run] = h.recentRuns("a", 5);
  assert.equal(run.rows.length, 1);
  assert.equal(run.rows[0].ms, 200);
  assert.equal(run.rows[0].server_ms, 10);
  assert.equal(run.commit, "abc");
});

test("a quick summary adds 0 rows", () => {
  const h = new History(":memory:");
  assert.equal(h.addRun(summary({ mode: "quick" })), 0);
  assert.deepEqual(h.recentRuns("a", 5), []);
});

test("interrupted, server-died and harness-failed summaries add 0 rows", () => {
  const h = new History(":memory:");
  for (const status of ["interrupted", "server-died", "harness-failed"]) assert.equal(h.addRun(summary({ status })), 0, status);
  assert.deepEqual(h.recentRuns("a", 5), []);
});

test("a run with problems still enters, minus the steps that raised them; re-adding replaces", () => {
  const h = new History(":memory:");
  const s = summary({ status: "problems", steps: [step(100), step(900, { ok: false }), step(300)] });
  assert.equal(h.addRun(s), 1);
  assert.equal(h.recentRuns("a", 5)[0].rows[0].ms, 200);
  h.addRun(s);
  assert.equal(h.recentRuns("a", 5).length, 1);
});

test("recentRuns is per machine, newest first, limited to n", () => {
  const h = new History(":memory:");
  for (let i = 1; i <= 4; i++) h.addRun(summary({ run_id: `a${i}`, ended_ms: i }));
  h.addRun(summary({ run_id: "b1", machine: "b", ended_ms: 99 }));
  assert.deepEqual(h.recentRuns("a", 3).map((r) => r.run_id), ["a4", "a3", "a2"]);
  assert.deepEqual(h.recentRuns("b", 3).map((r) => r.run_id), ["b1"]);
});

test("the db persists on disk, creating its folder", () => {
  const dir = tmp();
  const file = path.join(dir, "deep", "history.db");
  const h = new History(file); h.addRun(summary()); h.close();
  const again = new History(file);
  assert.equal(again.recentRuns("a", 5).length, 1);
  again.close(); fs.rmSync(dir, { recursive: true });
});

test("trend gives course totals and the 10 slowest lessons, oldest first", () => {
  const h = new History(":memory:");
  const steps = (ms) => Array.from({ length: 12 }, (_, i) => step(ms * (i + 1), { lesson: `l${i}` }));
  h.addRun(summary({ run_id: "t1", ended_ms: 1, steps: steps(10) }));
  h.addRun(summary({ run_id: "t2", ended_ms: 2, steps: steps(20) }));
  const t = h.trend("a");
  assert.equal(t.lessons.length, 10);
  assert.equal(t.lessons[0].lesson, "l11");
  assert.deepEqual(t.courses[0].points.map((p) => p.ended_ms), [1, 2]);
});

test("run folders are UTC-stamped, unique, and the last 30 are kept", () => {
  const dir = tmp();
  const a = newRunFolder(dir, "my mac", Date.UTC(2026, 9, 27, 3, 4, 5));
  assert.equal(path.basename(a), "2026-10-27T03-04-05Z-my_mac");
  const b = newRunFolder(dir, "my mac", Date.UTC(2026, 9, 27, 3, 4, 5));
  assert.notEqual(a, b);
  for (let i = 0; i < 33; i++) newRunFolder(dir, "m", Date.UTC(2026, 0, 1, 0, 0, i));
  const dropped = prune(dir, 30);
  assert.equal(fs.readdirSync(path.join(dir, "runs")).length, 30);
  assert.equal(dropped.length, 5);
  assert.ok(fs.existsSync(a), "the newest survive");
  fs.rmSync(dir, { recursive: true });
});

test("markInterrupted keeps what was written and flips the status; works with none", () => {
  const dir = tmp();
  const a = newRunFolder(dir, "m");
  writeSummary(a, summary());
  markInterrupted(a);
  const s = JSON.parse(fs.readFileSync(path.join(a, "summary.json"), "utf8"));
  assert.equal(s.status, "interrupted");
  assert.equal(s.steps.length, 4);
  const b = newRunFolder(dir, "m", Date.now() + 5000);
  markInterrupted(b);
  assert.equal(JSON.parse(fs.readFileSync(path.join(b, "summary.json"), "utf8")).status, "interrupted");
  fs.rmSync(dir, { recursive: true });
});

test("addRun keeps only the last 30 runs per machine", () => {
  const h = new History(":memory:");
  for (let i = 1; i <= 33; i++) h.addRun(summary({ run_id: `a${i}`, ended_ms: i }));
  h.addRun(summary({ run_id: "b1", machine: "b", ended_ms: 1 }));
  assert.equal(h.recentRuns("a", 100).length, 30);
  assert.equal(h.recentRuns("a", 100).at(-1).run_id, "a4");
  assert.equal(h.recentRuns("b", 100).length, 1);
});

test("markInterrupted leaves a final server-died or harness-failed status alone", () => {
  const dir = tmp();
  for (const status of ["server-died", "harness-failed"]) {
    const a = newRunFolder(dir, status);
    writeSummary(a, summary({ status }));
    markInterrupted(a);
    assert.equal(JSON.parse(fs.readFileSync(path.join(a, "summary.json"), "utf8")).status, status);
  }
  fs.rmSync(dir, { recursive: true });
});

test("a Check turned away by the run limit adds no row of its own and isn't in the median", () => {
  const h = new History(":memory:");
  const throttled = (ms) => step(ms, { step: "check-throttled", throttled: true, serverMs: 0.5 });
  // Three repeats, each throttled once: the real Checks are 1070, 1074, 1080.
  const s = summary({ steps: [throttled(67), step(1070), throttled(68), step(1074), throttled(66), step(1080)] });
  assert.equal(h.addRun(s), 1);
  const [row] = h.recentRuns("a", 5)[0].rows;
  assert.deepEqual([row.step, row.ms, row.server_ms], ["check", 1074, 10]);
  // Flagged but named check (an older summary): still left out.
  assert.equal(h.addRun(summary({ run_id: "r2", steps: [step(60, { throttled: true }), step(1000)] })), 1);
  assert.equal(h.recentRuns("a", 5)[0].rows[0].ms, 1000);
});

test("history.db waits for a concurrent run's lock rather than failing at once", () => {
  const dir = tmp();
  const file = path.join(dir, "history.db");
  const a = new History(file);
  assert.equal(a.db.prepare("PRAGMA busy_timeout").get().timeout, 10_000);
  const b = new History(file, { busyMs: 300 });
  a.db.exec("BEGIN EXCLUSIVE");
  const t0 = Date.now();
  assert.throws(() => b.addRun(summary()), /locked|busy/i);
  assert.ok(Date.now() - t0 >= 250, `gave up after ${Date.now() - t0} ms`);
  a.db.exec("COMMIT");
  assert.equal(b.addRun(summary()), 1);
  a.close(); b.close(); fs.rmSync(dir, { recursive: true });
});
