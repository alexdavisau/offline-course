// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// The top bar (Plan 18 Task 5, spec sections 2b and 8): the ? help menu,
// the help page it opens, and the links index.html carries.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { FakeEl, walk } from "./fake_dom.mjs";
import { helpMenu } from "../../web/ui.js";
import { authoringView } from "../../web/views/authoring.js";
import { authoringHref } from "../../web/views/manage_courses.js";

// What the menu needs beyond the shared fake DOM: focus, containment and
// document listeners (the click outside).
let focused = null;
FakeEl.prototype.focus = function () {
  focused = this;
};
FakeEl.prototype.contains = function (n) {
  return walk(this).includes(n);
};
const docListeners = {};
document.addEventListener = (type, fn) => (docListeners[type] ||= []).push(fn);
document.removeEventListener = (type, fn) => (docListeners[type] = (docListeners[type] || []).filter((f) => f !== fn));
const fireDoc = (type, target) => [...(docListeners[type] || [])].forEach((fn) => fn({ target }));

const parts = (menu) => {
  const all = walk(menu);
  return {
    button: all.find((n) => n.tag === "button"),
    list: all.find((n) => n.getAttribute && n.getAttribute("role") === "menu"),
    items: all.filter((n) => n.getAttribute && n.getAttribute("role") === "menuitem"),
  };
};
const key = (el, k) => {
  let stopped = false;
  for (const fn of el.listeners.keydown || []) fn({ key: k, target: el, preventDefault() {}, stopPropagation: () => (stopped = true) });
  return stopped;
};
// A listener on the element or the nearest one above it, as the event bubbles.
const keyIn = (menu, target, k) => {
  for (const fn of menu.listeners.keydown || []) fn({ key: k, target, preventDefault() {} });
};

test("help_menu_opens_and_closes", () => {
  const menu = helpMenu();
  const { button, list, items } = parts(menu);
  assert.equal(menu.className, "help-menu");
  assert.equal(button.getAttribute("aria-label"), "Help");
  assert.equal(button.getAttribute("aria-haspopup"), "menu");
  assert.equal(button.getAttribute("aria-expanded"), "false");
  assert.equal(list.hidden, true);
  assert.equal(items.length, 1);
  assert.equal(items[0].textContent, "Authoring");
  assert.equal(items[0].getAttribute("href"), "#/help/authoring");
  assert.equal(items[0].tag, "a");

  // A click opens it, focus on the first item; a second click closes it.
  button.fire("click");
  assert.equal(button.getAttribute("aria-expanded"), "true");
  assert.equal(list.hidden, false);
  assert.equal(focused, items[0]);
  button.fire("click");
  assert.equal(button.getAttribute("aria-expanded"), "false");
  assert.equal(list.hidden, true);

  // Enter and Space open it from the keyboard.
  for (const k of ["Enter", " "]) {
    focused = null;
    key(button, k);
    assert.equal(button.getAttribute("aria-expanded"), "true", k);
    assert.equal(focused, items[0], k);
    // Escape closes it and puts focus back on the button.
    keyIn(menu, items[0], "Escape");
    assert.equal(button.getAttribute("aria-expanded"), "false");
    assert.equal(list.hidden, true);
    assert.equal(focused, button);
  }

  // Choosing the item closes it too.
  button.fire("click");
  items[0].fire("click");
  assert.equal(button.getAttribute("aria-expanded"), "false");
  assert.equal(focused, button);
  // Closed, nothing listens on the document.
  assert.equal((docListeners.pointerdown || []).length, 0);
});

test("help_menu_click_outside_closes", () => {
  const menu = helpMenu();
  const { button, list, items } = parts(menu);
  button.fire("click");
  // A press inside the menu leaves it open.
  fireDoc("pointerdown", items[0]);
  assert.equal(button.getAttribute("aria-expanded"), "true");
  // One anywhere else closes it.
  fireDoc("pointerdown", new FakeEl("main"));
  assert.equal(button.getAttribute("aria-expanded"), "false");
  assert.equal(list.hidden, true);
  assert.equal((docListeners.pointerdown || []).length, 0);
});

// ---------- the help page ----------

const DOC = {
  html: "<h2 id=\"module-layout\">1. Module layout</h2>",
  toc: [
    { id: "module-layout", title: "1. Module layout", level: 2 },
    { id: "handing-a-course-over", title: "16. Handing a course over", level: 2 },
  ],
};

async function helpPage(me) {
  const was = { fetch: globalThis.fetch, window: globalThis.window };
  const asked = [];
  globalThis.fetch = async (path) => {
    asked.push(path);
    return { ok: true, status: 200, json: async () => DOC, headers: { get: () => null } };
  };
  globalThis.window = { matchMedia: () => ({ matches: true, addEventListener() {}, removeEventListener() {} }) };
  try {
    const page = await authoringView({ section: null }, { me, onLeave() {}, live: () => false });
    return { page, asked };
  } finally {
    globalThis.fetch = was.fetch;
    globalThis.window = was.window;
  }
}

const LEARNER = { role: "server", id: "u1", roles: ["learner"] };
const FACILITATOR = { role: "server", id: "u2", roles: ["facilitator"] };
const ADMIN = { role: "server", id: "u3", roles: ["admin"] };
const LOCAL = { role: "local", roles: ["admin"] };
const intro = (page) => walk(page).find((n) => n.className === "meta").textContent;

test("authoring_page_has_no_admin_tabs", async () => {
  for (const me of [LEARNER, FACILITATOR, ADMIN, LOCAL]) {
    const { page, asked } = await helpPage(me);
    assert.equal(page.className, "page authoring-page");
    assert.ok(!walk(page).some((n) => n.className === "sub-nav"), "no sub-nav");
    const download = walk(page).find((n) => n.textContent === "Download starter module" && n.tag === "a");
    assert.equal(download.getAttribute("href"), "/api/help/starter.zip");
    assert.deepEqual(asked, ["/api/help/authoring"]);
  }
});

test("authoring_intro_per_role", async () => {
  const HANDOVER = "Start from the starter module. To add your course to the library, hand it to an admin: see section 16.";
  assert.equal(intro((await helpPage(LEARNER)).page), HANDOVER);
  for (const me of [FACILITATOR, ADMIN]) assert.match(intro((await helpPage(me)).page), /under Admin, Courses\./);
  // The local app has no admin to hand a course to (Alex, 2026-11-28).
  const local = intro((await helpPage(LOCAL)).page);
  assert.doesNotMatch(local, /hand it to an admin/);
  assert.doesNotMatch(local, /Admin, Courses/);
});

test("diagnostic_links_open_help", () => {
  assert.equal(authoringHref("14.2"), "#/help/authoring?s=14.2");
});

test("index_has_no_manage_or_theme_link", () => {
  const html = fs.readFileSync(new URL("../../web/index.html", import.meta.url), "utf8");
  assert.ok(!html.includes('data-nav="manage"'));
  assert.ok(!html.includes('data-nav="theme"'));
  assert.ok(html.includes('data-nav="admin"'));
  // After Events, as an icon with its text.
  const admin = html.slice(html.indexOf('data-nav="admin"') - 40);
  assert.match(admin, /<a href="#\/admin" data-nav="admin" class="admin-link" aria-label="Admin" hidden>/);
  assert.match(admin, /class="icon admin-icon"/);
  assert.match(admin, /<span class="admin-text">Admin<\/span>/);
  assert.ok(html.indexOf('data-nav="events"') < html.indexOf('data-nav="admin"'));
});
