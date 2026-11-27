// Every role's header, Admin tabs and profile in a real browser (Plan 18
// Task 9; Admin and profile design sections 2 to 8): a learner, a
// facilitator, an admin only and an admin who is also a facilitator, each at
// 1280 by 800, at 390 by 844, and at 390 by 844 as the installed app, in
// light and dark. The header fits 390 px with every link a 44 px target; no
// page a role can open makes a request the server refuses (401 or 403); a
// tab beyond the role, typed by hand, is "Page not found" with no request for
// it; an admin who isn't a facilitator runs an event; every old link lands
// on its new page; and the installed app with no signal still opens stored
// lessons, while Admin, Help and the profile say they need signal.
//
// It needs a scratch server, so it is skipped unless pointed at one:
//   HEADER_TARGET        the server, e.g. http://127.0.0.1:18748 (loopback only)
//   TESTER_ADMIN_USER    its admin, and
//   TESTER_ADMIN_PASSWORD
//   PWA_COURSE_ZIP       test/fixtures/pwa-phone packed (`trainer pack`)
//   HEADER_EVENT_ZIP     test/fixtures/header-event packed (a course an event can play)
//   PWA_ALLOW_REMOTE     set (to 1) for a scratch container on a private network, such as the
//                        nightly's http://trainer:8800 (see pwa_offline.test.mjs)
//   HEADER_RESULTS       where screenshots go (default: the tester's results
//                        folder, ~/.local/share/trainer-tester), under header/<time>/

import { test, before, after } from "node:test";
import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { Client } from "../lib/setup.mjs";
import { assertScratchTarget, isLoopback } from "../lib/guard.mjs";

const TARGET = process.env.HEADER_TARGET;
const ALLOW_REMOTE = !!process.env.PWA_ALLOW_REMOTE;
const SKIP = TARGET && process.env.TESTER_ADMIN_USER && process.env.TESTER_ADMIN_PASSWORD ? false : "set HEADER_TARGET, TESTER_ADMIN_USER and TESTER_ADMIN_PASSWORD (and the course zips) to run the header scenario";
const COURSE = "pwa-phone";
const EVENT_COURSE = "header-event";
const IPHONE = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// What each role should see, written out here rather than read from
// web/nav.js, so the scenario checks the rule instead of repeating it.
const ALL_TABS = ["site", "themes", "users", "courses", "groups", "updates", "sources", "insights"];
const STAFF_TABS = ["courses", "groups", "updates", "sources", "insights"];
const ROLES = {
  learner: { roles: ["learner"], links: ["library", "progress", "get-app"], tabs: [] },
  facilitator: { roles: ["facilitator"], links: ["library", "progress", "events", "admin", "get-app"], tabs: STAFF_TABS },
  admin: { roles: ["admin"], links: ["library", "progress", "events", "admin", "get-app"], tabs: ALL_TABS },
  adminFacilitator: { roles: ["admin", "facilitator"], links: ["library", "progress", "events", "admin", "get-app"], tabs: ALL_TABS },
};
const MODES = {
  desktop: { viewport: { width: 1280, height: 800 } },
  phone: { viewport: { width: 390, height: 844 }, userAgent: IPHONE, isMobile: true, hasTouch: true, deviceScaleFactor: 2 },
  installed: { viewport: { width: 390, height: 844 }, userAgent: IPHONE, isMobile: true, hasTouch: true, deviceScaleFactor: 2, standalone: true },
};
const SCHEMES = ["light", "dark"];
// The no-signal words: what any server-only page shows when its request
// never reaches the server (web/api.js), or the phone pages' "Needs signal".
const NO_SIGNAL = /Can't reach the training app|Needs signal|needs signal/;

/** The installed app: `(display-mode: standalone)` matches; every other query is the browser's. */
function standalone() {
  const real = window.matchMedia.bind(window);
  window.matchMedia = (q) =>
    /display-mode:\s*standalone/.test(q)
      ? { matches: true, media: q, onchange: null, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {}, dispatchEvent: () => false }
      : real(q);
}

async function importCourse(admin, zip, label) {
  assert.ok(zip && fs.existsSync(zip), `${label} names a packed fixture course`);
  const up = await admin.must("POST", "/api/manage/courses/upload", { body: fs.readFileSync(zip), headers: { "content-type": "application/zip" } });
  let job;
  for (let i = 0; i < 120; i++) {
    job = await admin.must("GET", `/api/manage/jobs/${up.job}`);
    if (["done", "failed", "refused", "interrupted"].includes(job.state)) break;
    await sleep(500);
  }
  assert.equal(job.state, "done", `import ${label}: ${JSON.stringify(job).slice(0, 300)}`);
}

let who = null; // {role: {username, password, id}}
let browser = null;
let shots = null;
const written = [];

before(async () => {
  if (SKIP) return;
  assertScratchTarget(TARGET, { allowRemote: ALLOW_REMOTE });
  const admin = new Client(TARGET, { allowRemote: ALLOW_REMOTE });
  await admin.must("POST", "/api/login", { json: { username: process.env.TESTER_ADMIN_USER, password: process.env.TESTER_ADMIN_PASSWORD } });
  await importCourse(admin, process.env.PWA_COURSE_ZIP, "PWA_COURSE_ZIP");
  await importCourse(admin, process.env.HEADER_EVENT_ZIP, "HEADER_EVENT_ZIP");
  const tag = crypto.randomBytes(3).toString("hex");
  who = {};
  for (const [role, { roles }] of Object.entries(ROLES)) {
    const username = `hdr-${role.toLowerCase()}-${tag}`;
    const password = crypto.randomBytes(18).toString("base64url");
    const made = await admin.must("POST", "/api/admin/users", { json: { username, roles } });
    const c = new Client(TARGET, { allowRemote: ALLOW_REMOTE });
    await c.must("POST", "/api/invite/redeem", { json: { secret: made.invite_url.split("#/invite/")[1], password } });
    who[role] = { username, password, id: made.user.id };
  }
  // The phone scenarios sync the fixture course.
  await admin.must("POST", "/api/manage/assignments", { json: { course: COURSE, targets: [{ user: who.learner.id }, { user: who.adminFacilitator.id }] } });
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ headless: true, args: isLoopback(new URL(TARGET).hostname) ? [] : [`--unsafely-treat-insecure-origin-as-secure=${new URL(TARGET).origin}`] });
  const stamp = new Date().toISOString().replace(/[:.]/g, "-");
  shots = path.join(process.env.HEADER_RESULTS || path.join(os.homedir(), ".local", "share", "trainer-tester"), "header", stamp);
  fs.mkdirSync(shots, { recursive: true });
});

after(async () => {
  if (browser) await browser.close();
  if (shots) {
    fs.writeFileSync(path.join(shots, "screenshots.txt"), `${written.join("\n")}\n`);
    console.log(`screenshots: ${shots} (${written.length})`);
  }
});

/**
 * A signed-in page for `role` in `mode`: the context, the page, its
 * problems (page errors and console errors) and every `/api/` response.
 */
async function open(role, modeName, { serviceWorkers = "block" } = {}) {
  const { standalone: installed, ...opts } = MODES[modeName];
  const context = await browser.newContext({ ...opts, colorScheme: "light", serviceWorkers });
  if (installed) await context.addInitScript(standalone);
  // Someone who has already said "Not now" to the phone browser's install
  // guide (web/offline/install.js), so its sheet doesn't cover the header.
  await context.addInitScript(() => {
    try {
      localStorage.setItem("trainer.installGuideDismissed", "1");
    } catch {
      // No storage: the guide shows, and the clicks below report it.
    }
  });
  const me = who[role];
  // Signed in through the context's own request API, so the page shares the cookie.
  const r = await context.request.post(`${TARGET}/api/login`, { data: { username: me.username, password: me.password }, headers: { Origin: TARGET } });
  assert.ok(r.ok(), `sign in as ${role}: ${r.status()}`);
  const page = await context.newPage();
  const problems = [];
  const responses = [];
  page.on("pageerror", (e) => problems.push(`page error: ${e.message}`));
  page.on("console", (m) => {
    if (m.type() === "error" && !/Failed to load resource|ERR_INTERNET_DISCONNECTED|Failed to fetch/.test(m.text())) problems.push(`console.error: ${m.text()}`);
  });
  page.on("response", (res) => {
    const u = new URL(res.url());
    if (u.pathname.startsWith("/api/")) responses.push({ path: u.pathname, status: res.status(), method: res.request().method(), at: page.url() });
  });
  const ready = async () => {
    await page.waitForFunction(() => document.getElementById("view")?.dataset.ready, null, { timeout: 15_000 });
    await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  };
  // Setting the hash it already has fires no hashchange, so no new route:
  // the page drawn is the one asked for.
  const go = async (hash) => {
    await page.evaluate((h) => {
      if (location.hash === h || (h === "#/" && location.hash === "")) return;
      delete document.getElementById("view").dataset.ready;
      location.hash = h;
    }, hash);
    await ready();
  };
  /** A click on a link, waiting for the page it opens (none when it's this page). */
  const follow = async (locator) => {
    const href = await locator.getAttribute("href");
    await page.evaluate((h) => {
      if (location.hash !== h && !(h === "#/" && location.hash === "")) delete document.getElementById("view").dataset.ready;
    }, href);
    await locator.click();
    await ready();
  };
  const scheme = async (s) => {
    await page.emulateMedia({ colorScheme: s });
    await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  };
  const shoot = async (name, { fullPage = false } = {}) => {
    const file = path.join(shots, `${name}.png`);
    await page.screenshot({ path: file, fullPage });
    written.push(file);
  };
  await page.goto(`${TARGET}/#/`);
  await ready();
  // The page's own title: the authoring guide's text mentions "Page not found" itself.
  const heading = async () => (await page.locator("#view h1").first().innerText()).trim();
  return { context, page, problems, responses, ready, go, follow, heading, scheme, shoot, view: page.locator("#view") };
}

const refused = (responses) => responses.filter((r) => r.status === 401 || r.status === 403);
const show = (list) => list.map((r) => `${r.method} ${r.path} ${r.status} (on ${r.at})`).join("; ");

test("header_fits_390_every_role", { skip: SKIP, timeout: 300_000 }, async () => {
  for (const role of Object.keys(ROLES)) {
    for (const mode of Object.keys(MODES)) {
      const p = await open(role, mode);
      try {
        const width = MODES[mode].viewport.width;
        const want = ROLES[role].links.filter((k) => !(k === "get-app" && MODES[mode].standalone));
        for (const s of SCHEMES) {
          await p.scheme(s);
          const at = `${role} ${mode} ${s}`;
          const [sw, cw] = await p.page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
          assert.ok(sw <= width && sw <= cw, `${at}: no sideways scroll (${sw} > ${Math.min(width, cw)})`);
          for (const k of ["library", "progress", "events", "admin", "get-app"]) {
            const link = p.page.locator(`.topbar nav [data-nav="${k}"]`);
            if (!want.includes(k)) {
              assert.equal(await link.isVisible(), false, `${at}: ${k} is hidden`);
              continue;
            }
            assert.ok(await link.isVisible(), `${at}: ${k} is shown`);
            const box = await link.boundingBox();
            assert.ok(box.width >= 44 && box.height >= 44, `${at}: ${k} is at least 44 px (${box.width} by ${box.height})`);
            assert.ok(box.x >= 0 && box.x + box.width <= cw, `${at}: ${k} is inside the screen`);
          }
          const helpButton = p.page.getByRole("button", { name: "Help" });
          assert.ok(await helpButton.isVisible(), `${at}: ? is shown`);
          const hb = await helpButton.boundingBox();
          assert.ok(hb.width >= 44 && hb.height >= 44 && hb.x + hb.width <= cw, `${at}: ? is a 44 px target inside the screen`);
          const profile = p.page.locator(".topbar a.account-link");
          assert.ok(await profile.isVisible(), `${at}: the profile link is shown`);
          assert.match(await profile.getAttribute("aria-label"), /^Your profile: /);
          await p.shoot(`header-${role}-${mode}-${s}`);
          await helpButton.click();
          const item = p.page.getByRole("menuitem", { name: "Authoring" });
          await item.waitFor({ state: "visible", timeout: 5_000 });
          const ib = await item.boundingBox();
          assert.ok(ib.x >= 0 && ib.x + ib.width <= cw, `${at}: the ? menu is inside the screen`);
          await p.shoot(`help-menu-${role}-${mode}-${s}`);
          await p.page.keyboard.press("Escape");
          await item.waitFor({ state: "hidden", timeout: 5_000 });
        }
        assert.deepEqual(p.problems, [], `${role} ${mode}: no page errors`);
      } finally {
        await p.context.close();
      }
    }
  }
});

test("no_403_in_any_role_walk", { skip: SKIP, timeout: 600_000 }, async () => {
  for (const role of Object.keys(ROLES)) {
    for (const mode of Object.keys(MODES)) {
      const p = await open(role, mode);
      try {
        const { tabs } = ROLES[role];
        const links = ROLES[role].links.filter((k) => !(k === "get-app" && MODES[mode].standalone));
        // What any page asks for (the header's progress, the event poll):
        // a page nobody can open, typed by hand.
        await p.go("#/no-such-page");
        await p.go("#/");
        const before = p.responses.length;
        await p.go("#/no-such-page");
        assert.match(await p.heading(), /^Page not found$/);
        const everyPage = new Set(p.responses.slice(before).map((r) => r.path));
        for (const s of SCHEMES) {
          await p.scheme(s);
          for (const k of links) {
            await p.go("#/");
            await p.follow(p.page.locator(`.topbar nav [data-nav="${k}"]`));
            assert.doesNotMatch(await p.heading(), /^Page not found$/, `${role} ${mode}: ${k} opens`);
            if (k === "admin") assert.equal(new URL(p.page.url()).hash, `#/admin/${tabs[0]}`, `${role} ${mode}: Admin opens its first tab`);
          }
          for (const tab of tabs) {
            await p.go(`#/admin/${tab}`);
            const nav = p.page.getByRole("navigation", { name: "Admin" });
            assert.ok(await nav.isVisible(), `${role} ${mode}: ${tab} has the Admin tabs`);
            const shown = await nav.getByRole("link").allInnerTexts();
            assert.equal(shown.length, tabs.length, `${role} ${mode}: the tab row has only the role's tabs (${shown.join(", ")})`);
            if (s === "light" || tab === tabs[0]) await p.shoot(`admin-${tab}-${role}-${mode}-${s}`, { fullPage: true });
          }
          await p.go("#/account");
          assert.match(await p.view.innerText(), /Your profile/);
          await p.go("#/help/authoring");
          assert.doesNotMatch(await p.heading(), /^Page not found$/, `${role} ${mode}: Authoring opens`);
        }
        // Let any request still in flight answer before the count.
        await p.page.waitForLoadState("networkidle");
        assert.equal(refused(p.responses).length, 0, `${role} ${mode}: nothing refused: ${show(refused(p.responses))}`);
        // Each tab beyond the role, typed by hand.
        const hidden = [...ALL_TABS.filter((t) => !tabs.includes(t)), ...(tabs.length ? [] : ["", "courses/c/pwa-phone", "insights/people"])];
        for (const tab of hidden) {
          const hash = tab ? `#/admin/${tab}` : "#/admin";
          const from = p.responses.length;
          await p.go(hash);
          assert.match(await p.heading(), /^Page not found$/, `${role} ${mode}: ${hash} is Page not found`);
          await p.page.waitForLoadState("networkidle");
          const asked = p.responses.slice(from).filter((r) => !everyPage.has(r.path));
          assert.deepEqual(asked.map((r) => `${r.method} ${r.path}`), [], `${role} ${mode}: no request for ${hash}`);
        }
        assert.equal(refused(p.responses).length, 0, `${role} ${mode}: nothing refused: ${show(refused(p.responses))}`);
        assert.deepEqual(p.problems, [], `${role} ${mode}: no page errors`);
      } finally {
        await p.context.close();
      }
    }
  }
});

test("admin_without_facilitator_runs_an_event", { skip: SKIP, timeout: 300_000 }, async () => {
  for (const mode of Object.keys(MODES)) {
    for (const s of SCHEMES) {
      const p = await open("admin", mode);
      try {
        await p.scheme(s);
        await p.follow(p.page.locator('.topbar nav [data-nav="events"]'));
        assert.equal(new URL(p.page.url()).hash, "#/facilitator");
        await p.follow(p.view.getByRole("link", { name: "New event" }));
        await p.page.locator("#ev-title").fill(`Header ${mode} ${s}`);
        await p.page.locator("#ev-module").selectOption(EVENT_COURSE);
        await p.view.getByText("Test event", { exact: true }).click();
        await p.view.getByRole("button", { name: "Create event" }).click();
        await p.page.waitForFunction(() => /^#\/facilitator\/e\/[^/]+\/people$/.test(location.hash) && document.getElementById("view")?.dataset.ready, null, { timeout: 15_000 });
        const id = new URL(p.page.url()).hash.split("/")[3];
        await p.go(`#/facilitator/e/${id}`);
        const primary = p.page.locator("button.bar-primary");
        assert.equal((await primary.innerText()).trim(), "Open the lobby");
        await primary.click();
        await p.page.waitForFunction(() => document.querySelector("button.bar-primary")?.textContent.trim() === "Start", null, { timeout: 15_000 });
        assert.match(await p.view.innerText(), /Lobby/);
        await p.shoot(`event-lobby-admin-${mode}-${s}`, { fullPage: true });
        assert.equal(refused(p.responses).length, 0, `admin ${mode}: nothing refused: ${show(refused(p.responses))}`);
        assert.deepEqual(p.problems, [], `admin ${mode}: no page errors`);
      } finally {
        await p.context.close();
      }
    }
  }
});

test("old_links_land", { skip: SKIP, timeout: 300_000 }, async () => {
  const OLD = [
    ["#/manage", "#/admin/courses"],
    [`#/manage/c/${COURSE}`, `#/admin/courses/c/${COURSE}`],
    ["#/manage/updates", "#/admin/updates"],
    ["#/manage/sources", "#/admin/sources"],
    ["#/manage/groups", "#/admin/groups"],
    ["#/manage/insights", "#/admin/insights"],
    [`#/manage/insights/c/${COURSE}`, `#/admin/insights/c/${COURSE}`],
    ["#/manage/authoring?s=2", "#/help/authoring?s=2"],
    ["#/settings/theme?name=default", "#/admin/themes?name=default"],
  ];
  for (const mode of Object.keys(MODES)) {
    const p = await open("admin", mode);
    try {
      for (const s of SCHEMES) {
        await p.scheme(s);
        for (const [old, now] of OLD) {
          await p.go("#/");
          const depth = await p.page.evaluate(() => history.length);
          await p.page.evaluate((h) => {
            delete document.getElementById("view").dataset.ready;
            location.hash = h;
          }, old);
          await p.page.waitForFunction((want) => location.hash === want && document.getElementById("view")?.dataset.ready, now, { timeout: 15_000 });
          assert.doesNotMatch(await p.heading(), /^Page not found$/, `${mode}: ${old} lands on a page`);
          // The typed hash adds one entry; the redirect replaces it, adding none.
          assert.equal(await p.page.evaluate(() => history.length), depth + 1, `${mode}: ${old} adds no extra history entry`);
        }
      }
      await p.page.waitForLoadState("networkidle");
      assert.equal(refused(p.responses).length, 0, `admin ${mode}: nothing refused: ${show(refused(p.responses))}`);
      assert.deepEqual(p.problems, [], `admin ${mode}: no page errors`);
    } finally {
      await p.context.close();
    }
  }
});

/** The installed app, signed in as `role`, with the fixture course synced and the service worker in control. */
async function installedAndSynced(role) {
  const p = await open(role, "installed", { serviceWorkers: "allow" });
  await p.page.waitForFunction(() => navigator.serviceWorker && navigator.serviceWorker.ready.then(() => true), null, { timeout: 20_000 });
  await p.page.reload();
  await p.ready();
  assert.ok(await p.page.evaluate(() => !!navigator.serviceWorker.controller), "the service worker controls the page");
  await p.page.locator("#view button.phone-sync").click();
  const sheet = p.page.locator("dialog.phone-sync-sheet[open]");
  await sheet.waitFor({ timeout: 30_000 });
  assert.match(await sheet.innerText(), /2 lessons ready offline/);
  await sheet.locator("button", { hasText: "Done" }).click();
  await p.ready();
  return p;
}

test("offline_admin_and_help_need_signal", { skip: SKIP, timeout: 300_000 }, async () => {
  const p = await installedAndSynced("adminFacilitator");
  try {
    // The profile online first, so its stored-course card is known to work.
    await p.go("#/account");
    await p.page.locator("#view .phone-storage-item").first().waitFor();
    await p.context.setOffline(true);
    await p.page.goto(`${TARGET}/#/`);
    await p.ready();
    assert.ok(await p.page.evaluate(() => !!navigator.serviceWorker.controller), "offline, the shell came from the service worker");
    assert.match(await p.view.innerText(), /2 lessons ready on this phone/);
    for (const s of SCHEMES) {
      await p.scheme(s);
      const [sw, cw] = await p.page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
      assert.ok(sw <= cw, `offline ${s}: no sideways scroll (${sw} > ${cw})`);

      await p.go("#/");
      await p.follow(p.page.locator('.topbar nav [data-nav="admin"]'));
      assert.match(await p.view.innerText(), NO_SIGNAL, `offline ${s}: Admin says it needs signal`);
      await p.shoot(`offline-admin-${s}`, { fullPage: true });

      await p.go("#/");
      await p.page.getByRole("button", { name: "Help" }).click();
      await p.follow(p.page.getByRole("menuitem", { name: "Authoring" }));
      assert.match(await p.view.innerText(), NO_SIGNAL, `offline ${s}: Authoring says it needs signal`);
      await p.shoot(`offline-authoring-${s}`, { fullPage: true });

      await p.go("#/");
      await p.follow(p.page.locator(".topbar a.account-link"));
      assert.match(await p.view.innerText(), NO_SIGNAL, `offline ${s}: the profile says it needs signal`);
      await p.shoot(`offline-profile-${s}`, { fullPage: true });

      // A synced lesson still opens from the phone's store.
      await p.go(`#/l/${COURSE}/colour`);
      await p.page.locator("#view .phone-lesson button.phone-check").waitFor();
      assert.match(await p.view.innerText(), /The colour of a stop sign/);
      await p.shoot(`offline-lesson-${s}`, { fullPage: true });
    }
    assert.deepEqual(p.problems, [], "no page errors");
  } finally {
    await p.context.close();
  }
});

test("phone_lesson_unchanged", { skip: SKIP, timeout: 300_000 }, async () => {
  const p = await installedAndSynced("learner");
  try {
    await p.go(`#/l/${COURSE}/colour`);
    const lesson = p.page.locator("#view .phone-lesson");
    await lesson.waitFor();
    const height = MODES.installed.viewport.height;
    /** In thumb reach: on screen, in the lower half, with no scrolling needed. */
    const inReach = async (loc, what) => {
      const box = await loc.boundingBox();
      assert.ok(box, `${what} is shown`);
      assert.ok(box.y >= height / 2 && box.y + box.height <= height, `${what} is in thumb reach (top ${box.y}, bottom ${box.y + box.height} of ${height})`);
      assert.ok(box.height >= 44, `${what} is at least 44 px tall`);
    };
    for (const s of SCHEMES) {
      await p.scheme(s);
      await inReach(p.page.locator("#view button.phone-check"), `Check (${s})`);
      await p.shoot(`phone-lesson-${s}`);
    }
    await p.page.locator("#view input.phone-answer").fill("Red");
    await p.page.locator("#view button.phone-check").click();
    await p.page.locator("#view .phone-pass").waitFor();
    for (const s of SCHEMES) {
      await p.scheme(s);
      await inReach(p.page.locator("#view a.phone-next"), `Next (${s})`);
      const [sw, cw] = await p.page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
      assert.ok(sw <= cw, `phone lesson ${s}: no sideways scroll`);
      await p.shoot(`phone-lesson-passed-${s}`);
    }
    assert.deepEqual(p.problems, [], "no page errors");
  } finally {
    await p.context.close();
  }
});
