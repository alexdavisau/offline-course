// The router's ready hook: <main id="view"> carries data-ready="<seq>" once a
// routed view is drawn, and loses it when the next route starts. The browser
// tester waits on it. app.js runs on import, so the page globals are stubbed.

import { test } from "node:test";
import assert from "node:assert/strict";
import { FakeEl } from "./fake_dom.mjs";

// A stand-in for the page chrome app.js touches at load.
const loose = () => {
  const e = new FakeEl("div");
  e.dataset = {};
  e.classList = { toggle() {}, add() {}, remove() {} };
  e.style = { setProperty() {}, removeProperty() {} };
  e.after = () => {};
  e.remove = () => {};
  return e;
};
const makeEl = (tag) => Object.assign(loose(), { tag });
const byId = { view: loose(), brand: loose(), "topbar-end": loose() };
const view = byId.view;
Object.assign(globalThis.document, {
  getElementById: (id) => byId[id] || loose(),
  querySelector: () => loose(),
  querySelectorAll: () => [],
  body: loose(),
  documentElement: loose(),
  hidden: false,
  addEventListener() {},
  createElement: makeEl,
  createElementNS: (_ns, t) => makeEl(t),
});
let hashchange = null;
globalThis.window = { addEventListener: (t, fn) => t === "hashchange" && (hashchange = fn), scrollTo() {}, localStorage: null };
globalThis.location = { hash: "#/" };

// fetch is scripted per test: /api/learner gates on `gate` and may fail.
let gate = Promise.resolve();
let learnerStatus = 500; // the first route fails, so it shows the error box
globalThis.fetch = async (path) => {
  await gate;
  const json = (status, body) => ({ ok: status < 400, status, headers: { get: () => null }, json: async () => body });
  if (path === "/api/learner") return json(learnerStatus, { error: "x" });
  if (path === "/api/theme") return json(200, { name: "arcade", game: true, mode: "dark" });
  if (path === "/api/me") return json(200, { role: "local" });
  return json(404, { error: "none" });
};

const settle = async () => {
  for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
};

await import("../../web/app.js"); // runs the first route
await settle();

test("the error path (show(errorBox)) sets data-ready too", () => {
  assert.match(view.dataset.ready, /^\d+$/);
  assert.ok(view.children.length > 0, "the error box is drawn");
});

test("each route gets a different value, and none shows while it loads", async () => {
  const before = view.dataset.ready;
  learnerStatus = 404; // now a first run: a normal routed view
  let release;
  gate = new Promise((r) => (release = r));
  location.hash = "#/other";
  hashchange();
  await settle();
  assert.equal("ready" in view.dataset, false, "absent between the route starting and show()");
  release();
  await settle();
  assert.match(view.dataset.ready, /^\d+$/);
  assert.notEqual(view.dataset.ready, before);
});
