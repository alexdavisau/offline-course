// Real binary and browser: the monkey pass over the `greet` fixture takes
// plenty of actions on every screen, never signs itself out, and finds
// nothing wrong in a correct app. Its screens are the right ones.
import { test } from "node:test";
import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { listLessons } from "../lib/catalogue.mjs";
import { buildTrainer, startScratchServer } from "../lib/server.mjs";
import { setupCourses, createLearner } from "../lib/setup.mjs";
import { Recorder } from "../lib/recorder.mjs";
import { Act, signIn } from "../lib/act.mjs";
import { runMonkey, monkeyScreens } from "../passes/monkey.mjs";

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
const greetDir = path.join(repo, "tests/fixtures_courses/greet");
let server, browser;
let learners = 0;

test.before(async () => {
  const bin = buildTrainer(repo);
  server = await startScratchServer({ bin, repo });
  const admin = { username: server.adminUser, password: server.adminPassword };
  server.admin = admin;
  const r = await setupCourses({ url: server.url, admin, bin, modules: [{ id: "greet", dir: greetDir }] });
  assert.deepEqual(r.installed, ["greet"], JSON.stringify(r.problems));
  browser = await chromium.launch({ channel: "chrome", headless: true });
}, { timeout: 1_800_000 });

test.after(async () => {
  await browser?.close();
  await server?.stop();
});

const catalogue = () => [{ id: "greet", dir: greetDir, lessons: listLessons(greetDir) }];

test("monkeyScreens: library, course, one server lesson per work area, adventure, progress, account", () => {
  const cat = [
    ...catalogue(),
    { id: "tale", lessons: [{ key: "a", workArea: "story" }, { key: "b", workArea: "answer" }, { key: "c", workArea: "answer" }] },
  ];
  assert.deepEqual(monkeyScreens(cat), [
    "#/", "#/m/greet", "#/l/greet/hello", "#/l/greet/word", "#/m/tale", "#/l/tale/a", "#/l/tale/b", "#/progress", "#/account",
  ]);
});

test("seed 3 for 5 s a screen: signed in, 20+ actions each, no problems", { timeout: 300_000 }, async () => {
  const invite = await createLearner({ url: server.url, admin: server.admin, username: `monkey-${++learners}` });
  const context = await browser.newContext();
  try {
    const page = await context.newPage();
    const recorder = new Recorder().attach(page, { pass: "monkey", seed: 3 });
    const act = new Act(page, recorder, { baseUrl: server.url });
    await recorder.begin("sign in", { course: null });
    await signIn(act, invite, crypto.randomBytes(18).toString("base64url"));
    await recorder.end();
    const screens = monkeyScreens(catalogue());
    const out = await runMonkey({ page, recorder, act, seed: 3, seconds: 5, screens });
    await recorder.close();
    assert.deepEqual(recorder.problems, [], JSON.stringify(recorder.problems, null, 1));
    assert.deepEqual(out.screens.map((s) => s.screen), screens);
    for (const s of out.screens) assert.ok(s.actions >= 20, `${s.screen}: only ${s.actions} actions`);
    const me = await page.evaluate(() => fetch("/api/me").then((r) => r.json()));
    assert.ok(me.id, `no longer signed in: ${JSON.stringify(me)}`);
    assert.equal(await page.evaluate(() => location.origin), server.url);
  } finally {
    await context.close();
  }
});
