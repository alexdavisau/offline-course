// Pure: the recorder's step records, roll-ups and problems, fed by a fake page.
import { test } from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { Recorder } from "../lib/recorder.mjs";

const consoleMsg = (type, text) => ({ type: () => type, text: () => text });
const request = (url, method = "POST", timing = { requestStart: 10, responseStart: 52 }) => ({
  url: () => url, method: () => method, timing: () => timing, failure: () => ({ errorText: "net::ERR_FAILED" }),
});
const response = (url, status) => ({ url: () => url, status: () => status, request: () => request(url, "GET") });

function setup() {
  const page = new EventEmitter();
  const r = new Recorder();
  r.attach(page, { pass: "clean", seed: 7 });
  return { page, r };
}

test("clicks are summed per step and rolled up per lesson and course", () => {
  const { r } = setup();
  r.begin("open", { course: "greet", lesson: "hello" }); r.click(); r.click(); r.end();
  r.begin("check", { course: "greet", lesson: "hello" }); r.click(); r.end();
  r.begin("open", { course: "greet", lesson: "word" }); r.click(); r.click(); r.click(); r.end();
  r.begin("open", { course: "other", lesson: "x" }); r.click(); r.end();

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

test("a problem raised inside a step marks that step not ok, and is tagged with it", () => {
  const { r } = setup();
  r.begin("open", { course: "greet", lesson: "word" }); r.end();
  r.begin("check", { course: "greet", lesson: "word" });
  r.problem({ kind: "right answer marked wrong", detail: "Your answer must equal hello" });
  const rec = r.end();
  assert.equal(rec.ok, false);
  assert.equal(r.steps[0].ok, true);
  assert.deepEqual(r.problems, [{
    kind: "right answer marked wrong", detail: "Your answer must equal hello",
    pass: "clean", seed: 7, course: "greet", lesson: "word", step: "check",
  }]);
  assert.equal(r.lessons()[0].ok, false);
});

test("a console.error inside a step becomes a console-error problem tagged with that step", () => {
  const { page, r } = setup();
  r.begin("check", { course: "greet", lesson: "hello" });
  page.emit("console", consoleMsg("log", "fine"));
  page.emit("console", consoleMsg("error", "boom"));
  const rec = r.end();
  assert.equal(rec.ok, false);
  assert.equal(r.problems.length, 1);
  assert.deepEqual(r.problems[0], { kind: "console-error", detail: "boom", pass: "clean", seed: 7, course: "greet", lesson: "hello", step: "check" });
});

test("the browser's own network log lines are not console errors (the response listener covers them)", () => {
  const { page, r } = setup();
  r.begin("open", { course: "greet", lesson: "word" });
  page.emit("console", consoleMsg("error", "Failed to load resource: the server responded with a status of 404 (Not Found)"));
  assert.equal(r.end().ok, true);
  assert.deepEqual(r.problems, []);
});

test("page errors, 5xx responses and failed requests are problems; a 4xx is not", () => {
  const { page, r } = setup();
  r.begin("check", { course: "greet", lesson: "hello" });
  page.emit("pageerror", new Error("x is not defined"));
  page.emit("response", response("http://127.0.0.1:1/api/lessons/greet/hello/check", 500));
  page.emit("response", response("http://127.0.0.1:1/api/lessons/greet/hello/files/answer.txt", 404));
  page.emit("requestfailed", request("http://127.0.0.1:1/api/me", "GET"));
  r.end();
  assert.deepEqual(r.problems.map((p) => p.kind), ["page-error", "server-error", "request-failed"]);
  assert.match(r.problems[1].detail, /500/);
  assert.match(r.problems[2].detail, /ERR_FAILED/);
});

test("a problem outside any step has no step, and later steps stay ok", () => {
  const { page, r } = setup();
  page.emit("console", consoleMsg("error", "between steps"));
  r.begin("open", { course: "greet", lesson: "word" });
  assert.equal(r.end().ok, true);
  assert.equal(r.problems[0].step, null);
  assert.equal(r.problems[0].course, null);
});

test("serverMs comes from the step's main request (check, run, story)", () => {
  const { page, r } = setup();
  r.begin("check", { course: "greet", lesson: "hello" });
  page.emit("requestfinished", request("http://127.0.0.1:1/api/lessons/greet/hello/files/main.py", "PUT", { requestStart: 1, responseStart: 900 }));
  page.emit("requestfinished", request("http://127.0.0.1:1/api/lessons/greet/hello/check", "POST", { requestStart: 10, responseStart: 52.5 }));
  assert.equal(r.end().serverMs, 42.5);
  r.begin("open", { course: "greet", lesson: "word" });
  page.emit("requestfinished", request("http://127.0.0.1:1/api/lessons/greet/word", "GET"));
  assert.equal(r.end().serverMs, null);
});

test("end without begin throws; begin while a step is open ends nothing silently", () => {
  const { r } = setup();
  assert.throws(() => r.end(), /no step/);
  r.begin("a", { course: "c", lesson: "l" });
  assert.throws(() => r.begin("b", { course: "c", lesson: "l" }), /still open/);
});
