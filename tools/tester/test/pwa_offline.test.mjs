// The phone app offline, end to end (Plan 17 Task 10; PWA design sections
// 3.3 to 3.8), in a real browser at iPhone size (390 by 844) with the
// installed app's display mode emulated: sign in as a device, sync, go
// offline, pass two lessons up to the one that needs signal, reload and see
// both still passed and waiting, go online, sync, and find them on the
// server. Also the service worker: installed and controlling after the first
// load, the shell and a synced course's images still load offline.
//
// It needs a scratch server, so it is skipped unless pointed at one:
//   PWA_TARGET           the server, e.g. http://127.0.0.1:8811 (loopback only)
//   TESTER_ADMIN_USER    its admin, and
//   TESTER_ADMIN_PASSWORD
//   PWA_COURSE_ZIP       test/fixtures/pwa-phone packed (`trainer pack`)
//   PWA_ALLOW_REMOTE     set (to 1) for a scratch container on a private network, such as the
//                        nightly's http://trainer:8800; the browser is then told that origin
//                        is secure, as a service worker needs (loopback already is)
//   PWA_RESULTS          where screenshots go (default: the tester's results
//                        folder, ~/.local/share/trainer-tester), under pwa/<time>/
// Light and dark screenshots of each screen are written for review.

import { test } from "node:test";
import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { Client } from "../lib/setup.mjs";
import { assertScratchTarget, isLoopback } from "../lib/guard.mjs";

const TARGET = process.env.PWA_TARGET;
const ALLOW_REMOTE = !!process.env.PWA_ALLOW_REMOTE;
const SKIP = TARGET ? false : "set PWA_TARGET (and the admin and course zip) to run the phone app scenario";
const COURSE = "pwa-phone";
const IPHONE = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** Imports the fixture course (or finds it already there), and makes a learner assigned to it. */
async function setUp() {
  assertScratchTarget(TARGET, { allowRemote: ALLOW_REMOTE });
  const admin = new Client(TARGET, { allowRemote: ALLOW_REMOTE });
  await admin.must("POST", "/api/login", { json: { username: process.env.TESTER_ADMIN_USER, password: process.env.TESTER_ADMIN_PASSWORD } });
  const zip = process.env.PWA_COURSE_ZIP;
  assert.ok(zip && fs.existsSync(zip), "PWA_COURSE_ZIP names the packed fixture course");
  const up = await admin.must("POST", "/api/manage/courses/upload", { body: fs.readFileSync(zip), headers: { "content-type": "application/zip" } });
  let job;
  for (let i = 0; i < 120; i++) {
    job = await admin.must("GET", `/api/manage/jobs/${up.job}`);
    if (["done", "failed", "refused", "interrupted"].includes(job.state)) break;
    await sleep(500);
  }
  assert.equal(job.state, "done", `import: ${JSON.stringify(job).slice(0, 300)}`);
  const username = `pwa-${crypto.randomBytes(4).toString("hex")}`;
  const password = crypto.randomBytes(18).toString("base64url");
  const made = await admin.must("POST", "/api/admin/users", { json: { username } });
  const learner = new Client(TARGET, { allowRemote: ALLOW_REMOTE });
  await learner.must("POST", "/api/invite/redeem", { json: { secret: made.invite_url.split("#/invite/")[1], password } });
  await admin.must("POST", "/api/manage/assignments", { json: { course: COURSE, targets: [{ user: made.user.id }] } });
  return { username, password, learner, userId: made.user.id };
}

/** The installed app: `(display-mode: standalone)` matches; every other query is the browser's. */
function standalone() {
  const real = window.matchMedia.bind(window);
  window.matchMedia = (q) =>
    /display-mode:\s*standalone/.test(q)
      ? { matches: true, media: q, onchange: null, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {}, dispatchEvent: () => false }
      : real(q);
}

test("pwa_offline: sign in, sync, pass offline across the blocker, reload, sync back", { skip: SKIP, timeout: 240_000 }, async () => {
  const { chromium } = await import("playwright");
  const who = await setUp();
  const stamp = new Date().toISOString().replace(/[:.]/g, "-");
  const shots = path.join(process.env.PWA_RESULTS || path.join(os.homedir(), ".local", "share", "trainer-tester"), "pwa", stamp);
  fs.mkdirSync(shots, { recursive: true });
  const written = [];
  const problems = [];

  const browser = await chromium.launch({ headless: true, args: isLoopback(new URL(TARGET).hostname) ? [] : [`--unsafely-treat-insecure-origin-as-secure=${new URL(TARGET).origin}`] });
  try {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, userAgent: IPHONE, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: "light", serviceWorkers: "allow" });
    await context.addInitScript(standalone);
    const page = await context.newPage();
    page.on("pageerror", (e) => problems.push(`page error: ${e.message}`));
    page.on("console", (m) => {
      // Requests that fail with no signal are the point of the offline half.
      if (m.type() === "error" && !/Failed to load resource|ERR_INTERNET_DISCONNECTED|Failed to fetch/.test(m.text())) problems.push(`console.error: ${m.text()}`);
    });
    const view = page.locator("#view");
    const ready = async () => {
      await page.waitForFunction(() => document.getElementById("view")?.dataset.ready, null, { timeout: 15_000 });
      await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
    };
    const go = async (hash) => {
      await page.evaluate((h) => {
        delete document.getElementById("view").dataset.ready;
        location.hash = h;
      }, hash);
      await ready();
    };
    /** Light and dark, and no sideways scroll at 390 px. */
    const shoot = async (name) => {
      for (const scheme of ["light", "dark"]) {
        await page.emulateMedia({ colorScheme: scheme });
        await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
        const file = path.join(shots, `${name}-${scheme}.png`);
        await page.screenshot({ path: file, fullPage: true });
        written.push(file);
      }
      await page.emulateMedia({ colorScheme: "light" });
      const [sw, cw] = await page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
      assert.ok(sw <= cw, `${name}: no sideways scroll at 390 px (${sw} > ${cw})`);
    };
    const syncByButton = async () => {
      await page.locator("#view button.phone-sync").click();
      const sheet = page.locator("dialog.phone-sync-sheet[open]");
      await sheet.waitFor({ timeout: 30_000 });
      return sheet;
    };

    // ---- sign in once, as this device ----
    const login = page.waitForRequest((r) => r.url().endsWith("/api/login") && r.method() === "POST");
    await page.goto(`${TARGET}/#/login`);
    await page.locator("#username").fill(who.username);
    await page.locator("#password").fill(who.password);
    await page.locator("#view form button[type=submit]").click();
    assert.equal((await login).postDataJSON().device_name, "iPhone", "the installed app names the device");
    await page.waitForFunction(() => location.hash === "#/" && document.getElementById("view")?.dataset.ready);

    // ---- the service worker: installed and controlling ----
    await page.waitForFunction(() => navigator.serviceWorker && navigator.serviceWorker.ready.then(() => true), null, { timeout: 20_000 });
    // The first load wasn't controlled yet; a reload is (and caches the theme).
    await page.reload();
    await ready();
    assert.ok(await page.evaluate(() => !!navigator.serviceWorker.controller), "the service worker controls the page");
    assert.ok(await page.evaluate(async () => (await caches.keys()).some((k) => k.startsWith("shell-"))), "the shell is cached");

    // ---- sync, online ----
    let sheet = await syncByButton();
    assert.match(await sheet.innerText(), /1 course, 2 lessons ready offline, \d+\.\d MB/);
    await shoot("01-sync-report");
    await sheet.locator("button", { hasText: "Done" }).click();
    await ready();
    assert.match(await view.innerText(), /2 lessons ready on this phone/);
    await shoot("02-library-online");
    const asset = `/module-assets/${COURSE}/red.png`;
    assert.ok(await page.evaluate(async ([name, p]) => !!(await (await caches.open(name)).match(p)), [`offline-assets-${who.userId}`, asset]), "the course's image is cached for offline");

    // The course page online: open to the lesson that needs a computer; the one after it locked.
    await go(`#/m/${COURSE}`);
    assert.match(await view.innerText(), /Do this one on your computer/);
    assert.match(await view.innerText(), /Locked on this phone/i);
    await shoot("03-course-online");
    await go(`#/l/${COURSE}/shell`);
    assert.match(await view.innerText(), /Do this one on your computer/);
    assert.equal(await page.locator("#view button.phone-check").count(), 0, "no Check on a lesson the phone can't do");
    await shoot("04-lesson-computer");

    // A wrong first try, online (checked on the phone, sent at once).
    await go(`#/l/${COURSE}/colour`);
    await page.locator("#view input.phone-answer").fill("blue");
    await page.locator("#view button.phone-check").click();
    await page.locator("#view .phone-verdict-no").waitFor();
    await page.locator("#view button.show-answer").waitFor();
    await page.locator("#view button.phone-hint").click();
    await shoot("05-lesson-wrong-first-try");
    await go("#/");
    sheet = await syncByButton();
    assert.doesNotMatch(await sheet.innerText(), /waiting to sync/, "the wrong try was sent");
    await sheet.locator("button", { hasText: "Done" }).click();
    await ready();

    await go("#/account");
    await page.locator("#view .phone-storage-item").first().waitFor();
    assert.match(await view.innerText(), /Remove from phone/);
    assert.match(await view.innerText(), /MB on this phone/);
    await shoot("06-account-storage");

    // ---- no signal ----
    await context.setOffline(true);
    await page.goto(`${TARGET}/#/`);
    await ready();
    assert.ok(await page.evaluate(() => !!navigator.serviceWorker.controller), "offline, the shell came from the service worker");
    assert.match(await view.innerText(), /Offline/);
    assert.match(await view.innerText(), /2 lessons ready on this phone/);
    assert.match(await view.innerText(), /Next: Needs signal/);
    await shoot("07-library-offline");
    await go(`#/m/${COURSE}`);
    assert.match(await view.innerText(), /Needs signal/);
    await shoot("08-course-offline");

    // Lesson 1, offline: its image from the phone's cache, then a pass.
    await go(`#/l/${COURSE}/colour`);
    await page.waitForFunction(() => [...document.querySelectorAll("#view img")].some((i) => i.complete && i.naturalWidth > 0), null, { timeout: 10_000 });
    await page.locator("#view input.phone-answer").fill("Red");
    await page.locator("#view button.phone-check").click();
    await page.locator("#view .phone-pass").waitFor();
    assert.match(await view.innerText(), /Saved on this phone/);
    assert.match(await view.innerText(), /1 answer waiting to sync/);
    await shoot("09-lesson-passed-offline");

    // Lesson 2 by Next: a choice, passed offline.
    await page.locator("#view a.phone-next").click();
    await ready();
    await page.locator("#view label.phone-option", { hasText: "apple" }).click();
    await shoot("10-choice-offline");
    await page.locator("#view button.phone-check").click();
    await page.locator("#view .phone-pass").waitFor();
    assert.match(await view.innerText(), /2 answers waiting to sync/);
    assert.match(await view.innerText(), /grows on a tree from its flower/);
    await shoot("11-choice-passed-offline");

    // Next is the blocker: it needs signal, calmly.
    await page.locator("#view a.phone-next").click();
    await ready();
    assert.match(await view.innerText(), /Needs signal/);
    await shoot("12-lesson-needs-signal");

    // Reload with no signal: both still passed, both waiting.
    await page.reload();
    await ready();
    await go("#/");
    assert.match(await view.innerText(), /2 answers waiting to sync/);
    await shoot("13-library-waiting");
    await go(`#/m/${COURSE}`);
    const course = await view.innerText();
    assert.match(course, /The colour of a stop sign/);
    assert.equal(await page.locator("#view ol.lessons li.done").count(), 2, "both lessons show passed");
    await go(`#/l/${COURSE}/colour`);
    assert.match(await view.innerText(), /Passed/);

    // ---- signal again: sync, and the server has both ----
    await context.setOffline(false);
    await go("#/");
    sheet = await syncByButton();
    assert.doesNotMatch(await sheet.innerText(), /waiting to sync/);
    await shoot("14-sync-after-offline");
    await sheet.locator("button", { hasText: "Done" }).click();
    await ready();
    assert.doesNotMatch(await view.innerText(), /waiting to sync/);
    const progress = await who.learner.must("GET", "/api/progress?tz=0");
    const mine = progress.modules.find((m) => m.id === COURSE);
    assert.equal(mine.done, 2, `the server has both passes: ${JSON.stringify(mine)}`);
    await shoot("15-library-synced");

    assert.deepEqual(problems, [], "no page errors");
  } finally {
    await browser.close();
    fs.writeFileSync(path.join(shots, "screenshots.txt"), `${written.join("\n")}\n`);
    console.log(`screenshots: ${shots} (${written.length})`);
  }
});
