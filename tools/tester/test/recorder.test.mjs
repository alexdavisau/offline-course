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

test("clicks are summed per step and rolled up per lesson and course", async () => {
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
  assert.equal(courses[0].ms, lessons[0].ms + lessons[1].ms);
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
