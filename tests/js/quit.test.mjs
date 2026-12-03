// The local app's "Quit app" control (final review I2): it asks first,
// then stops the app and says so on the page.
import { test } from "node:test";
import assert from "node:assert/strict";
import "./fake_dom.mjs";
import { walk } from "./fake_dom.mjs";
import { quitButton, quitApp, QUIT_ASK, QUIT_ASK_UNSAVED, stoppedView } from "../../web/views/quit.js";

function deps(over = {}) {
  const calls = { asked: [], quit: 0, stopped: 0, failed: [] };
  return {
    calls,
    d: {
      confirm: (q) => (calls.asked.push(q), true),
      quit: async () => {
        calls.quit++;
      },
      unsaved: () => false,
      stopped: () => calls.stopped++,
      failed: (e) => calls.failed.push(e),
      ...over(calls),
    },
  };
}

test("the button is labelled and styled like the header's other button", () => {
  const b = quitButton(deps(() => ({})).d);
  assert.equal(b.tag, "button");
  assert.equal(b.getAttribute("aria-label"), "Quit app");
  assert.match(b.className, /outline/);
  assert.ok(walk(b).some((n) => /\bquit-text\b/.test(n.className) && n.textContent === "Quit app"));
});

test("cancelling the question stops nothing", async () => {
  const { calls, d } = deps((c) => ({ confirm: (q) => (c.asked.push(q), false) }));
  await quitApp(d);
  assert.deepEqual(calls.asked, [QUIT_ASK]);
  assert.equal(calls.quit, 0);
  assert.equal(calls.stopped, 0);
});

test("agreeing stops the app and shows the stopped page", async () => {
  const { calls, d } = deps(() => ({}));
  await quitApp(d);
  assert.equal(calls.quit, 1);
  assert.equal(calls.stopped, 1);
  assert.deepEqual(calls.failed, []);
});

test("unsaved typing is named in the question", async () => {
  const { calls, d } = deps(() => ({ unsaved: () => true }));
  await quitApp(d);
  assert.deepEqual(calls.asked, [QUIT_ASK_UNSAVED]);
});

test("a failed request is reported and the page stays", async () => {
  const err = new Error("nope");
  const { calls, d } = deps(() => ({ quit: async () => { throw err; } }));
  await quitApp(d);
  assert.equal(calls.stopped, 0);
  assert.deepEqual(calls.failed, [err]);
});

test("the quit question names no installer's name", () => {
  assert.doesNotMatch(QUIT_ASK, /Offline Course/);
  assert.doesNotMatch(QUIT_ASK_UNSAVED, /Offline Course/);
});

test("the stopped page says how to start again", () => {
  const text = walk(stoppedView()).map((n) => n.textContent || "").join(" ");
  assert.match(text, /The app has stopped/);
  assert.match(text, /close this tab/);
  assert.match(text, /open the app again/);
  // The Windows Start menu says Trainersaurus and a Mac's Applications folder says
  // Offline Course, so the page names neither.
  assert.doesNotMatch(text, /Offline Course/);
});
