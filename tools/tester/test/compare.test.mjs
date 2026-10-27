// Pure: the comparison against the last 5 runs on the same machine.
import { test } from "node:test";
import assert from "node:assert/strict";
import { compare } from "../lib/compare.mjs";

const row = (ms, clicks = 3, over = {}) => ({ course: "c", lesson: "l", step: "check", clicks, ms, server_ms: null, ...over });
const run = (i, ms, machine = "a", clicks = 3) => ({ run_id: `h${i}${machine}`, machine, ended_ms: i, rows: [row(ms, clicks)] });
const hist = (n, ms = 1000, machine = "a") => Array.from({ length: n }, (_, i) => run(i + 1, ms, machine));
const current = (ms, clicks = 3, over = {}) => ({
  run_id: "now", machine: "a", mode: "full", status: "ok", ended_ms: 100,
  steps: [{ pass: "clean", course: "c", lesson: "l", step: "check", clicks, ms, serverMs: null, ok: true }], ...over,
});

test("fewer than 5 earlier runs: building, nothing claimed", () => {
  const c = compare(current(5000), hist(4), "a");
  assert.equal(c.building, true);
  assert.equal(c.baseline, 4);
  assert.deepEqual([c.regressions, c.speedups, c.clickChanges], [[], [], []]);
});

test("5 runs at 1000 ms and 1250 ms now: a regression at every level", () => {
  const c = compare(current(1250), hist(5), "a");
  assert.equal(c.building, false);
  assert.deepEqual(c.regressions.map((r) => r.level).sort(), ["course", "lesson", "step"]);
  const step = c.regressions.find((r) => r.level === "step");
  assert.equal(step.base, 1000);
  assert.equal(step.now, 1250);
  assert.equal(step.pct, 25);
});

test("1150 ms (15 %) is not a regression", () => {
  assert.deepEqual(compare(current(1150), hist(5), "a").regressions, []);
});

test("50 to 80 ms (60 % but under 100 ms) is not a regression", () => {
  assert.deepEqual(compare(current(80), hist(5, 50), "a").regressions, []);
});

test("20 % exactly is not flagged, but 100 ms and over 20 % is", () => {
  assert.deepEqual(compare(current(1200), hist(5), "a").regressions, []);
  assert.equal(compare(current(1201), hist(5), "a").regressions.length, 3);
});

test("faster is reported too", () => {
  const c = compare(current(700), hist(5), "a");
  assert.equal(c.regressions.length, 0);
  assert.equal(c.speedups.length, 3);
});

test("a click count 3 to 4 is a click change", () => {
  const c = compare(current(1000, 4), hist(5), "a");
  assert.equal(c.clickChanges.length, 3);
  assert.deepEqual([c.clickChanges[0].base, c.clickChanges[0].now], [3, 4]);
});

test("another machine's history is ignored", () => {
  const c = compare(current(5000), hist(5, 1000, "b"), "a");
  assert.equal(c.building, true);
  assert.equal(c.baseline, 0);
  assert.deepEqual(c.regressions, []);
});

test("only the last 5 count, by time; the median ignores one odd run", () => {
  const h = [...hist(5), run(9, 9000), run(0, 9000)];
  assert.deepEqual(compare(current(1000), h, "a").regressions, []);
});

test("the current run in the history is not its own baseline", () => {
  const h = [...hist(4), { ...run(5, 9999), run_id: "now" }];
  assert.equal(compare(current(1000), h, "a").building, true);
});

test("a quick current run has nothing to compare", () => {
  const c = compare(current(5000, 3, { mode: "quick" }), hist(5), "a");
  assert.deepEqual([c.regressions, c.speedups, c.clickChanges], [[], [], []]);
});

// Two-step lesson helpers for the comparable-set rules.
const two = (a, b) => [row(a, 3, { step: "open" }), row(b, 3, { step: "check" })];
const hist2 = (n = 5) => Array.from({ length: n }, (_, i) => ({ run_id: `h${i}`, machine: "a", ended_ms: i + 1, rows: two(500, 500) }));
const cur2 = (a, b) => current(0, 3, { steps: [["open", a], ["check", b]].filter(([, m]) => m !== null).map(([step, ms]) => ({ pass: "clean", course: "c", lesson: "l", step, clicks: 3, ms, serverMs: null, ok: true })) });

test("a failing step in the current run: no false speed-up, lesson and course not comparable", () => {
  const c = compare(cur2(500, null), hist2(), "a"); // check dropped (ok:false rows are not kept)
  assert.deepEqual(c.speedups, []);
  assert.deepEqual(c.notComparable.map((n) => n.level).sort(), ["course", "lesson"]);
  assert.deepEqual(c.clickChanges, []);
});

test("a step missing from the baseline: no false slowdown, not comparable", () => {
  const h = hist2().map((r, i) => (i < 2 ? { ...r, rows: [r.rows[0]] } : r)); // two older runs lacked check
  const c = compare(cur2(500, 500), h, "a");
  assert.deepEqual(c.regressions, []);
  assert.deepEqual(c.notComparable.map((n) => n.level).sort(), ["course", "lesson"]);
});

test("same step sets still compare at lesson level", () => {
  assert.equal(compare(cur2(900, 900), hist2(), "a").regressions.filter((r) => r.level === "lesson").length, 1);
});

test("a step with fewer than 3 baseline samples gets no claim", () => {
  const h = hist2().map((r, i) => (i < 3 ? { ...r, rows: [r.rows[0]] } : r)); // check seen in 2 of 5
  const c = compare(cur2(500, 5000), h, "a");
  assert.ok(!c.regressions.some((r) => r.level === "step" && r.step === "check"));
});

test("a throttled Check attempt in the current run is not compared", () => {
  const throttled = { pass: "clean", course: "c", lesson: "l", step: "check-throttled", throttled: true, clicks: 1, ms: 67, serverMs: 0.5, ok: true };
  const c = compare(current(1000, 3, { steps: [throttled, ...current(1000).steps] }), hist(5), "a");
  assert.deepEqual([c.regressions, c.speedups, c.clickChanges, c.notComparable], [[], [], [], []]);
});
