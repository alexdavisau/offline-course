// Real binary and browser: the clean pass over the `greet` fixture, and a
// wrong reference answer caught as "right answer marked wrong".
import { test } from "node:test";
import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { listLessons } from "../lib/catalogue.mjs";
import { buildTrainer, startScratchServer } from "../lib/server.mjs";
import { setupCourses, createLearner } from "../lib/setup.mjs";
import { Recorder } from "../lib/recorder.mjs";
import { Act, signIn } from "../lib/act.mjs";
import { runClean, readSolutions } from "../passes/clean.mjs";

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
const greetDir = path.join(repo, "tests/fixtures_courses/greet");
let server, browser, admin, tmp;

test.before(async () => {
  const bin = buildTrainer(repo);
  server = await startScratchServer({ bin, repo });
  admin = { username: server.adminUser, password: server.adminPassword };
  const r = await setupCourses({ url: server.url, admin, bin, modules: [{ id: "greet", dir: greetDir }] });
  assert.deepEqual(r.installed, ["greet"], JSON.stringify(r.problems));
  browser = await chromium.launch({ channel: "chrome", headless: true });
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "trainer-tester-greet-"));
}, { timeout: 1_800_000 });

test.after(async () => {
  await browser?.close();
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

// A fresh learner, signed in through the UI, then the clean pass.
async function cleanPass(username, moduleDir, artifactsDir = null) {
  const invite = await createLearner({ url: server.url, admin, username });
  const context = await browser.newContext();
  try {
    const page = await context.newPage();
    const recorder = new Recorder().attach(page, { pass: "clean", seed: null, artifactsDir });
    const act = new Act(page, recorder, { baseUrl: server.url });
    await recorder.begin("sign in", { course: null });
    await signIn(act, invite, crypto.randomBytes(18).toString("base64url"));
    await recorder.end();
    const catalogue = [{ id: "greet", dir: moduleDir, lessons: listLessons(moduleDir) }];
    const solutions = readSolutions(catalogue, recorder);
    const out = await runClean({ page, act, recorder, catalogue, solutions, bestPaths: {} });
    await recorder.close();
    return { out, recorder };
  } finally {
    await context.close();
  }
}

test("the clean pass plays every greet lesson the server runs, with no problems", { timeout: 300_000 }, async () => {
  const { out, recorder } = await cleanPass("walker", greetDir);
  assert.deepEqual(recorder.problems, []);
  assert.deepEqual(out.played.map((p) => p.lesson), ["hello", "word"]);
  assert.deepEqual(out.notPlayed.map((n) => [n.course, n.lesson]), [["greet", "tidy"]]);
  assert.match(out.notPlayed[0].reason, /\S/);
  assert.deepEqual(out.failed, []);
  // A played lesson is at least its opening and a Check; tidy, not played, only its Next.
  for (const l of recorder.lessons().filter((x) => x.lesson)) assert.ok(l.clicks >= (l.lesson === "tidy" ? 1 : 2), `${l.lesson}: ${l.clicks} clicks`);
  for (const s of recorder.steps) assert.ok(s.ms > 0, `${s.step} of ${s.lesson}: ${s.ms} ms`);
  const check = recorder.steps.find((s) => s.lesson === "hello" && s.step === "check");
  assert.ok(check.serverMs > 0, `check serverMs ${check.serverMs}`);
  // Check, pass, then Next (§4.1): the first lesson from the course page,
  // each after a pass by its Next link, a timed step of its own with one click.
  const opening = (lesson) => recorder.steps.filter((s) => s.lesson === lesson && ["open", "next"].includes(s.step)).map((s) => [s.step, s.clicks]);
  assert.deepEqual(opening("hello"), [["open", 1]]);
  assert.deepEqual(opening("word"), [["next", 1]]);
  assert.deepEqual(opening("tidy"), [["next", 1]]);
  assert.ok(recorder.steps.find((s) => s.lesson === "word" && s.step === "next").ms > 0);
  // The course's end: back by the course page, where the progress shows.
  assert.equal(recorder.steps.at(-1).step, "progress");
});

test("a wrong reference answer is one 'right answer marked wrong'", { timeout: 300_000 }, async () => {
  const copy = path.join(tmp, "greet");
  fs.cpSync(greetDir, copy, { recursive: true });
  fs.writeFileSync(path.join(copy, "solutions/01-basics/02-word/answer.txt"), "goodbye\n");
  const art = path.join(tmp, "artifacts");
  const { out, recorder } = await cleanPass("walker-wrong", copy, art);
  const wrong = recorder.problems.filter((p) => p.kind === "right answer marked wrong");
  assert.equal(wrong.length, 1, JSON.stringify(recorder.problems));
  assert.equal(wrong[0].lesson, "word");
  assert.equal(wrong[0].step, "check");
  // Its screenshot and trace, and nothing for the steps that went well.
  assert.ok(fs.statSync(wrong[0].screenshot).size > 0, wrong[0].screenshot);
  assert.ok(fs.statSync(wrong[0].trace).size > 0, wrong[0].trace);
  assert.deepEqual(fs.readdirSync(art).sort(), [path.basename(wrong[0].screenshot), path.basename(wrong[0].trace)].sort());
  assert.deepEqual(recorder.problems.filter((p) => p.kind !== "right answer marked wrong"), []);
  assert.deepEqual(out.failed.map((f) => f.lesson), ["word"]);
  // After a lesson that didn't pass, the next one is opened from the course page.
  assert.deepEqual(recorder.steps.filter((s) => ["open", "next"].includes(s.step)).map((s) => [s.lesson, s.step]), [["hello", "open"], ["word", "next"], ["tidy", "open"]]);
});
