// Pure: the recorder's step records, roll-ups and problems, fed by a fake page.
import { test } from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { Recorder } from "../lib/recorder.mjs";

const consoleMsg = (type, text) => ({ type: () => type, text: () => text });
const request = (url, method = "POST", timing = { requestStart: 10, responseStart: 52 }) => ({
  url: () => url, method: () => method, timing: () => timing, failure: () => ({ errorText: "net::ERR_FAILED" }),
});
const response = (url, status, method = "GET") => ({ url: () => url, status: () => status, request: () => request(url, method) });

function setup() {
  const page = new EventEmitter();
  const r = new Recorder();
  r.attach(page, { pass: "clean", seed: 7 });
  return { page, r };
}

// Steps of a fixed length, so the float sums below are the same on every run.
function fakeClock(stepMs) {
  const real = performance.now;
  let t = 0, i = 0, inStep = false;
  performance.now = () => {
    if (inStep) t += stepMs[i++];
    inStep = !inStep;
    return t;
  };
  return () => { performance.now = real; };
}

test("clicks are summed per step and rolled up per lesson and course", async (t) => {
  // 1.3 + 2.6 is 3.9000000000000004 in floats: the roll-up rounds, so the
  // comparison has to as well.
  t.after(fakeClock([1.3, 0, 2.6, 1]));
  const { r } = setup();
  await r.begin("open", { course: "greet", lesson: "hello" }); r.click(); r.click(); await r.end();
  await r.begin("check", { course: "greet", lesson: "hello" }); r.click(); await r.end();
  await r.begin("open", { course: "greet", lesson: "word" }); r.click(); r.click(); r.click(); await r.end();
  await r.begin("open", { course: "other", lesson: "x" }); r.click(); await r.end();

  assert.deepEqual(r.steps.map((s) => s.clicks), [2, 1, 3, 1]);
  for (const s of r.steps) {
    assert.equal(s.pass, "clean");
    assert.equal(s.ok, true);
    assert.equal(typeof s.ms, "number");
    assert.equal(s.serverMs, null);
  }
  const lessons = r.lessons();
  assert.deepEqual(lessons.map((l) => [l.course, l.lesson, l.clicks, l.steps]), [
    ["greet", "hello", 3, 2], ["greet", "word", 3, 1], ["other", "x", 1, 1],
  ]);
  const courses = r.courses();
  assert.deepEqual(courses.map((c) => [c.course, c.clicks, c.lessons]), [["greet", 6, 2], ["other", 1, 1]]);
  assert.deepEqual(lessons.map((l) => l.ms), [1.3, 2.6, 1]);
  assert.equal(courses[0].ms, Math.round((lessons[0].ms + lessons[1].ms) * 10) / 10);
  assert.equal(courses[0].ms, 3.9);
});

test("a problem raised inside a step marks that step not ok, and is tagged with it", async () => {
  const { r } = setup();
  await r.begin("open", { course: "greet", lesson: "word" }); await r.end();
  await r.begin("check", { course: "greet", lesson: "word" });
  r.problem({ kind: "right answer marked wrong", detail: "Your answer must equal hello" });
  const rec = await r.end();
  assert.equal(rec.ok, false);
  assert.equal(r.steps[0].ok, true);
  assert.deepEqual(r.problems, [{
    kind: "right answer marked wrong", detail: "Your answer must equal hello",
    pass: "clean", seed: 7, course: "greet", lesson: "word", step: "check",
  }]);
  assert.equal(r.lessons()[0].ok, false);
});

test("a console.error inside a step becomes a console-error problem tagged with that step", async () => {
  const { page, r } = setup();
  await r.begin("check", { course: "greet", lesson: "hello" });
  page.emit("console", consoleMsg("log", "fine"));
  page.emit("console", consoleMsg("error", "boom"));
  const rec = await r.end();
  assert.equal(rec.ok, false);
  assert.equal(r.problems.length, 1);
  assert.deepEqual(r.problems[0], { kind: "console-error", detail: "boom", pass: "clean", seed: 7, course: "greet", lesson: "hello", step: "check" });
});

test("the browser's own network log lines are not console errors (the response listener covers them)", async () => {
  const { page, r } = setup();
  await r.begin("open", { course: "greet", lesson: "word" });
  page.emit("console", consoleMsg("error", "Failed to load resource: the server responded with a status of 404 (Not Found)"));
  assert.equal((await r.end()).ok, true);
  assert.deepEqual(r.problems, []);
});

test("page errors, 5xx, unexpected 4xx and failed requests are problems; an expected 4xx is not", async () => {
  const { page, r } = setup();
  await r.begin("check", { course: "greet", lesson: "hello" });
  page.emit("pageerror", new Error("x is not defined"));
  page.emit("response", response("http://127.0.0.1:1/api/lessons/greet/hello/check", 500));
  page.emit("response", response("http://127.0.0.1:1/api/lessons/greet/hello/files/answer.txt", 404));
  page.emit("response", response("http://127.0.0.1:1/api/lessons/greet/hello/check", 429, "POST"));
  page.emit("response", response("http://127.0.0.1:1/api/lessons/greet/hello", 403));
  page.emit("response", response("http://127.0.0.1:1/api/lessons/greet/hello/files/main.py", 404, "PUT"));
  page.emit("requestfailed", request("http://127.0.0.1:1/api/me", "GET"));
  await r.end();
  assert.deepEqual(r.problems.map((p) => p.kind), ["page-error", "server-error", "client-error", "client-error", "request-failed"]);
  assert.match(r.problems[1].detail, /500/);
  assert.match(r.problems[2].detail, /^403 from GET /);
  assert.match(r.problems[3].detail, /^404 from PUT /);
  assert.match(r.problems[4].detail, /ERR_FAILED/);
});

test("a problem outside any step has no step, and later steps stay ok", async () => {
  const { page, r } = setup();
  page.emit("console", consoleMsg("error", "between steps"));
  await r.begin("open", { course: "greet", lesson: "word" });
  assert.equal((await r.end()).ok, true);
  assert.equal(r.problems[0].step, null);
  assert.equal(r.problems[0].course, null);
});

test("serverMs comes from the step's main request (check, run, story)", async () => {
  const { page, r } = setup();
  await r.begin("check", { course: "greet", lesson: "hello" });
  page.emit("requestfinished", request("http://127.0.0.1:1/api/lessons/greet/hello/files/main.py", "PUT", { requestStart: 1, responseStart: 900 }));
  page.emit("requestfinished", request("http://127.0.0.1:1/api/lessons/greet/hello/check", "POST", { requestStart: 10, responseStart: 52.5 }));
  assert.equal((await r.end()).serverMs, 42.5);
  await r.begin("open", { course: "greet", lesson: "word" });
  page.emit("requestfinished", request("http://127.0.0.1:1/api/lessons/greet/word", "GET"));
  assert.equal((await r.end()).serverMs, null);
});

test("end without begin throws; begin while a step is open ends nothing silently", async () => {
  const { r } = setup();
  await assert.rejects(() => r.end(), /no step/);
  await r.begin("a", { course: "c", lesson: "l" });
  await assert.rejects(() => r.begin("b", { course: "c", lesson: "l" }), /still open/);
});

test("between steps, problems are tagged with where the run is", async () => {
  const { page, r } = setup();
  await r.begin("open", { course: "greet", lesson: "word" });
  await r.end();
  page.emit("console", consoleMsg("error", "after word"));
  r.context({ course: "greet", lesson: "tidy" });
  page.emit("pageerror", new Error("before tidy"));
  assert.deepEqual(r.problems.map((p) => [p.course, p.lesson, p.step]), [["greet", "word", null], ["greet", "tidy", null]]);
});

test("run-limit waits are counted per pass and per course", () => {
  const { r } = setup();
  r.throttled("python", 3);
  r.throttled("python", 1);
  r.throttled("sql", 2);
  assert.deepEqual(r.throttle, { waits: 3, seconds: 6, byCourse: { python: { waits: 2, seconds: 4 }, sql: { waits: 1, seconds: 2 } } });
});

test("with artifactsDir, a step with problems keeps a screenshot and its trace chunk; a clean one keeps nothing", async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "recorder-test-"));
  try {
    const calls = [];
    const tracing = {
      start: async (o) => calls.push(["start", o]),
      startChunk: async (o) => calls.push(["startChunk", o.title]),
      stopChunk: async (o) => { calls.push(["stopChunk", o?.path ?? null]); if (o?.path) fs.writeFileSync(o.path, "zip"); },
      stop: async () => calls.push(["stop"]),
    };
    const page = new EventEmitter();
    page.context = () => ({ tracing });
    page.screenshot = async ({ path: p }) => fs.writeFileSync(p, "png");
    const r = new Recorder().attach(page, { pass: "clean", seed: 1, artifactsDir: path.join(dir, "art") });
    await r.begin("open", { course: "greet", lesson: "word" });
    await r.end();
    await r.begin("check", { course: "greet", lesson: "word" });
    r.problem({ kind: "right answer marked wrong", detail: "no" });
    page.emit("console", consoleMsg("error", "boom"));
    await r.end();
    await r.close();
    assert.deepEqual(calls.map((c) => c[0]), ["start", "startChunk", "stopChunk", "startChunk", "stopChunk", "stop"]);
    assert.equal(calls[2][1], null);
    assert.equal(r.problems.length, 2);
    for (const p of r.problems) {
      assert.ok(fs.existsSync(p.screenshot), p.screenshot);
      assert.ok(fs.existsSync(p.trace), p.trace);
      assert.match(path.basename(p.trace), /greet-word-check\.trace\.zip$/);
    }
    assert.equal(r.problems[0].trace, calls[4][1]);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("without artifactsDir nothing is traced or saved", async () => {
  const page = new EventEmitter();
  page.context = () => { throw new Error("no tracing expected"); };
  const r = new Recorder().attach(page, { pass: "clean" });
  await r.begin("check", { course: "c", lesson: "l" });
  r.problem({ kind: "x", detail: "y" });
  await r.end();
  await r.close();
  assert.equal(r.problems[0].screenshot, undefined);
  assert.equal(r.problems[0].trace, undefined);
});

test("a failing stopChunk doesn't mask the step: it ends, keeps its screenshot and no trace", async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "recorder-test-"));
  try {
    const tracing = {
      start: async () => {}, startChunk: async () => {}, stop: async () => {},
      stopChunk: async () => { throw new Error("tracing broke"); },
    };
    const page = new EventEmitter();
    page.context = () => ({ tracing });
    page.screenshot = async ({ path: p }) => fs.writeFileSync(p, "png");
    const r = new Recorder().attach(page, { pass: "messy", seed: 3, artifactsDir: dir });
    await r.begin("check", { course: "greet", lesson: "word" });
    r.problem({ kind: "right answer marked wrong", detail: "no" });
    const rec = await r.end();
    assert.equal(rec.ok, false);
    assert.equal(r.open, null);
    assert.ok(fs.existsSync(r.problems[0].screenshot));
    assert.equal(r.problems[0].trace, undefined);
    await r.begin("open", { course: "greet", lesson: "hello" });
    assert.equal((await r.end()).ok, true, "a clean step's failing stopChunk is ignored too");
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("a 401 from /api/me is expected before sign-in, and a lost session after it", async () => {
  const { page, r } = setup();
  await r.begin("sign in", { course: null });
  page.emit("response", response("http://127.0.0.1:1/api/me", 401));
  r.signedIn = true;
  await r.end();
  assert.deepEqual(r.problems, []);
  await r.begin("open", { course: "greet", lesson: "word" });
  page.emit("response", response("http://127.0.0.1:1/api/me", 401));
  await r.end();
  assert.deepEqual(r.problems.map((p) => [p.kind, p.step]), [["client-error", "open"]]);
});

// A response whose body is `{"error": text}`, read asynchronously as Playwright does.
const errorResponse = (url, status, text, method = "POST") => ({
  ...response(url, status, method),
  text: () => new Promise((res) => setTimeout(() => res(JSON.stringify({ error: text })), 5)),
});

test("during a mistake, a 4xx with the app's friendly text is expected and noted; other text is a client-error", async (t) => {
  const { EXPECTED_CLIENT_ERRORS } = await import("../lib/expected.mjs");
  const entry = { method: "POST", status: 413, path: /\/check$/, text: /^Your answer is too long/, example: "Your answer is too long", why: "test" };
  EXPECTED_CLIENT_ERRORS.push(entry);
  t.after(() => EXPECTED_CLIENT_ERRORS.splice(EXPECTED_CLIENT_ERRORS.indexOf(entry), 1));
  const { status, example } = entry;
  const url = "http://127.0.0.1:1/api/lessons/greet/word/check";
  const { page, r } = setup();
  await r.begin("mistake huge", { course: "greet", lesson: "word" });
  r.mistake = "huge";
  page.emit("response", errorResponse(url, status, example));
  page.emit("response", errorResponse(url, status, "thread 'main' panicked at src/x.rs:1:1"));
  const rec = await r.end(); // waits for both bodies
  r.mistake = null;
  assert.equal(rec.ok, false);
  assert.deepEqual(r.problems.map((p) => [p.kind, p.step]), [["client-error", "mistake huge"]]);
  assert.match(r.problems[0].detail, /panicked/);
  assert.deepEqual(r.expected.map((e) => [e.status, e.text, e.mistake]), [[status, example, "huge"]]);
  // The same answer without a mistake under way is a valid input refused.
  await r.begin("check", { course: "greet", lesson: "word" });
  page.emit("response", errorResponse(url, status, example));
  await r.end();
  assert.equal(r.problems.length, 2);
});

test("a Check turned away by the run limit is its own step, left out of the click and time totals", async () => {
  const { r } = setup();
  await r.begin("open", { course: "c", lesson: "l" }); r.click(); await r.end();
  await r.begin("check", { course: "c", lesson: "l" }); r.click(); await r.end();
  r.markThrottled();
  await r.begin("check", { course: "c", lesson: "l" }); r.click(); await r.end();
  assert.deepEqual(r.steps.map((s) => [s.step, !!s.throttled]), [["open", false], ["check-throttled", true], ["check", false]]);
  const [l] = r.lessons();
  assert.equal(l.clicks, 2);
  assert.equal(l.steps, 2);
  assert.equal(l.ms, Math.round((r.steps[0].ms + r.steps[2].ms) * 10) / 10);
  assert.equal(r.courses()[0].clicks, 2);
  assert.throws(() => new Recorder().markThrottled(), /no step/);
});

test("a run-limit wait inside a step (the messy pass) is left out of its time, and counted", async () => {
  const { r } = setup();
  await r.begin("mistake empty", { course: "c", lesson: "l" });
  await r.waitOut("c", 0.3);
  const s = await r.end();
  assert.ok(s.ms < 150, `${s.ms} ms`);
  await r.waitOut("c", 0.1); // between steps: only counted
  assert.deepEqual(r.throttle, { waits: 2, seconds: 0.4, byCourse: { c: { waits: 2, seconds: 0.4 } } });
});
