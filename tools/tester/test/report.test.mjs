// Pure: the static report page.
import { test } from "node:test";
import assert from "node:assert/strict";
import { renderReport } from "../lib/report.mjs";

const summary = {
  run_id: "2026-10-27T03-04-05Z-mac", machine: "mac", commit: "abc1234", mode: "full", seed: 42, started_ms: 1792000000000, ended_ms: 1792000600000, status: "problems",
  courses: [{ id: "c1", played: 3, not_played: [{ lesson: "term", reason: "needs a terminal <here>" }], clicks: 12, ms: 3400 }],
  problems: [{ pass: "clean", kind: "console-error", course: "c1", lesson: "l1", step: "check", detail: "boom <script>alert(1)</script>", seed: 42, screenshot: "/res/runs/x/artifacts/0001.png", trace: "/res/runs/x/artifacts/0001.trace.zip" }],
  throttle: { clean: { waits: 3, seconds: 42.5, byCourse: { c1: { waits: 3, seconds: 42.5 } } }, messy: { waits: 0, seconds: 0, byCourse: {} } },
  steps: [],
};
const pts = [{ run_id: "r1", ended_ms: 1000, ms: 500 }, { run_id: "r2", ended_ms: 2000, ms: 650 }];
const trend = { courses: [{ course: "c1", points: pts }], lessons: [{ course: "c1", lesson: "l1", points: pts }] };
const building = { baseline: 3, building: true, regressions: [], speedups: [], clickChanges: [] };
const html = renderReport(summary, building, trend, { dir: "/res/runs/x" });

test("problems come before charts and the comparison", () => {
  const p = html.indexOf('id="problems"');
  assert.ok(p > 0);
  assert.ok(p < html.indexOf('id="comparison"'));
  assert.ok(p < html.indexOf('id="trends"'));
  assert.ok(p < html.indexOf("<svg"));
});

test("problems link to their screenshot and trace relative to the run folder, and are escaped", () => {
  assert.match(html, /href="artifacts\/0001\.png"/);
  assert.match(html, /href="artifacts\/0001\.trace\.zip"/);
  assert.ok(!html.includes("<script>alert(1)"));
  assert.match(html, /boom &lt;script&gt;/);
});

test("no Australia/ and no fixed locale or time zone", () => {
  assert.ok(!html.includes("Australia/"));
  assert.ok(!/en-AU|en-US|timeZone|Intl\.DateTimeFormat\(["']/.test(html));
  assert.match(html, /toLocaleString\(\)/);
  assert.match(html, /data-ms="1792000000000"/);
});

test("run-limit waits are shown, not silent", () => {
  assert.match(html, /waited 42\.5 s for the run limit/);
  assert.match(html, /c1 42\.5 s/);
});

test("baseline building says n of 5; a built baseline lists slower, faster and clicks", () => {
  assert.match(html, /Baseline building \(3 of 5\)/);
  const full = { baseline: 5, building: false, speedups: [{ level: "lesson", course: "c1", lesson: "l1", step: null, base: 900, now: 600, pct: -33.3 }],
    regressions: [{ level: "step", course: "c1", lesson: "l1", step: "check", base: 1000, now: 1300, pct: 30 }], clickChanges: [{ level: "step", course: "c1", lesson: "l1", step: "check", base: 3, now: 4 }] };
  const h2 = renderReport(summary, full, trend);
  assert.match(h2, /Slower \(1\)/);
  assert.match(h2, /\+30 %/);
  assert.match(h2, /Faster \(1\)/);
  assert.match(h2, /Click changes \(1\)/);
});

test("charts are inline SVG; courses table lists what wasn't played; empty inputs render", () => {
  assert.equal((html.match(/<svg /g) || []).length, 2);
  assert.match(html, /needs a terminal &lt;here&gt;/);
  const bare = renderReport({ ...summary, problems: [], throttle: undefined, courses: [] }, null, null);
  assert.match(bare, /None\./);
  assert.match(bare, /No history yet/);
});

test("the run-limit section says the waits are not in the step times", () => {
  assert.match(html, /These waits are not in the step times below\./);
  assert.ok(!/waits are inside the step times/.test(html));
});

test("history that couldn't be written is shown, and the rest of the report still renders", () => {
  const h = renderReport({ ...summary, history_error: "history.db: database is locked" }, null, null);
  assert.match(h, /Not compared: history\.db: database is locked\. This run isn't in the history\./);
  assert.match(h, /id="problems"/);
});
