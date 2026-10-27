// Real binary and browser: the messy pass over the `greet` fixture is
// replayable from its seed (A4), finds nothing wrong in a correct app, and
// shows HTML typed as an answer as text.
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
import { readSolutions } from "../passes/clean.mjs";
import { runMessy } from "../passes/messy.mjs";

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
const greetDir = path.join(repo, "tests/fixtures_courses/greet");
let server, browser, admin, tmp, bin;
let learners = 0;

test.before(async () => {
  bin = buildTrainer(repo);
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "trainer-tester-messy-"));
  server = await startScratchServer({ bin, repo });
  admin = { username: server.adminUser, password: server.adminPassword };
  const r = await setupCourses({ url: server.url, admin, bin, modules: [{ id: "greet", dir: greetDir }] });
  assert.deepEqual(r.installed, ["greet"], JSON.stringify(r.problems));
  browser = await chromium.launch({ channel: "chrome", headless: true });
}, { timeout: 1_800_000 });

test.after(async () => {
  await browser?.close();
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

// A fresh learner, signed in through the UI, then the messy pass; `inspect`
// looks at the page before it closes.
async function messyPass(seed, { force, inspect, id = "greet", dir = greetDir } = {}) {
  const invite = await createLearner({ url: server.url, admin, username: `messy-${++learners}` });
  const context = await browser.newContext();
  try {
    const page = await context.newPage();
    const recorder = new Recorder().attach(page, { pass: "messy", seed });
    const act = new Act(page, recorder, { baseUrl: server.url });
    await recorder.begin("sign in", { course: null });
    await signIn(act, invite, crypto.randomBytes(18).toString("base64url"));
    await recorder.end();
    const catalogue = [{ id, dir, lessons: listLessons(dir) }];
    const out = await runMessy({ page, act, recorder, catalogue, solutions: readSolutions(catalogue, recorder), seed, force, inspect });
    await recorder.close();
    return { out, recorder };
  } finally {
    await context.close();
  }
}

test("seed 7 run twice makes the same mistakes, finishes the playable lessons, and finds no problems", { timeout: 600_000 }, async () => {
  const a = await messyPass(7);
  const b = await messyPass(7);
  assert.deepEqual(a.recorder.problems, [], JSON.stringify(a.recorder.problems, null, 1));
  assert.deepEqual(b.recorder.problems, [], JSON.stringify(b.recorder.problems, null, 1));
  assert.ok(a.out.mistakes.some((m) => m.mistakes.length > 0));
  assert.deepEqual(a.out.mistakes, b.out.mistakes);
  // What was done, mistake by mistake, is the same too, not only what was drawn.
  const done = (r) => r.recorder.steps.filter((s) => s.step.startsWith("mistake ")).map((s) => [s.lesson, s.step]);
  assert.deepEqual(done(a), done(b));
  assert.deepEqual(a.out.played.map((p) => p.lesson), ["hello", "word"]);
  assert.deepEqual(a.out.notPlayed.map((n) => n.lesson), ["tidy"]);
  assert.deepEqual(a.out.failed, []);
});

test("HTML typed as an answer is shown as text: no <b> is drawn in the result area", { timeout: 300_000 }, async () => {
  const seen = [];
  const { out, recorder } = await messyPass(1, {
    force: { "greet/word": ["html"] },
    // After the html mistake's Check, before the right answer replaces it.
    inspect: async (page, ctx, name) => {
      if (name !== "html") return;
      seen.push(await page.evaluate(() => ({
        bold: document.querySelectorAll("#view .work b").length,
        text: document.querySelector("#view .work")?.textContent ?? "",
      })));
    },
  });
  assert.deepEqual(recorder.problems, [], JSON.stringify(recorder.problems, null, 1));
  assert.deepEqual(out.mistakes.find((m) => m.lesson === "word").mistakes, ["html"]);
  assert.equal(seen.length, 1);
  assert.equal(seen[0].bold, 0);
  assert.match(seen[0].text, /<b>x<\/b>/, "the tags are on screen as text");
  assert.ok(out.played.some((p) => p.lesson === "word"));
});

test("a check that accepts anything is caught: junk is 'wrong answer marked right', with the seed", { timeout: 300_000 }, async () => {
  // A copy of greet, under its own id, whose `word` takes any answer.
  const dir = path.join(tmp, "lax");
  fs.cpSync(greetDir, dir, { recursive: true });
  const toml = path.join(dir, "module.toml");
  fs.writeFileSync(toml, fs.readFileSync(toml, "utf8").replace(/^id\s*=\s*"greet"/m, 'id = "greet-lax"'));
  const word = path.join(dir, "01-basics/02-word/lesson.md");
  fs.writeFileSync(word, fs.readFileSync(word, "utf8").replace('expected = "hello"', 'expected = ".+"\nmatch = "regex"'));
  const r = await setupCourses({ url: server.url, admin, bin, modules: [{ id: "greet-lax", dir }] });
  assert.deepEqual(r.installed, ["greet-lax"], JSON.stringify(r.problems));
  const { recorder } = await messyPass(11, { id: "greet-lax", dir, force: { "greet-lax/word": ["junk"], "greet-lax/hello": [] } });
  assert.deepEqual(recorder.problems.map((p) => [p.kind, p.lesson, p.step, p.seed]), [["wrong answer marked right", "word", "mistake junk", 11]]);
});
