// Phase 17 final review: the installed app when its session ends (M1) and
// while signing out waits (M2). M1 goes through api.js's real unauthorised
// handler: a sync's 401 reaches it before syncNow sees the error.
import { test } from "node:test";
import assert from "node:assert/strict";
import "./fake_dom.mjs";
import * as api from "../../web/api.js";
import { createStore } from "../../web/offline/store.js";
import { memoryBackend } from "../../web/offline/memory.js";
import { syncNow, stillSignedIn } from "../../web/offline/sync.js";
import { sessionEnded, keptAtSignInText } from "../../web/views/phone.js";
import { markSigningOut, SIGNING_OUT, freePhoneSpace } from "../../web/views/account.js";

const change = (id) => ({
  change_id: id, module_id: "m1", module_version: "1.0.0", lesson_key: "l1",
  revision: 1, given: "x", phone_passed: true, at: 1_700_000_000,
});

/** fetch answering every request with `status`. */
function answerAll(status) {
  globalThis.fetch = async () => ({ ok: status < 300, status, headers: { get: () => null }, json: async () => ({ error: "signed out" }) });
}

test("a 401 during a sync shows the waiting count at sign-in, through api.js's handler (M1)", async () => {
  const store = createStore(memoryBackend());
  await store.saveChange(change("a"));
  await store.saveChange(change("b"));
  await store.saveChange(change("c"));
  // One refused answer: still on the phone, so it counts.
  await store.markSettled([{ change_id: "c", status: "refused", reason: "unknown course version" }]);
  let me = { role: "server", id: "u1", display_name: "Sam" };
  const order = [];
  let kept = null;
  const onEnd = sessionEnded({
    phone: () => !!me.id,
    store: async () => store,
    me: () => me,
    keep: (w) => {
      order.push("keep");
      kept = w;
    },
    signedOut: () => {
      order.push("signedOut");
      me = { role: "server" };
    },
  });
  let ending = null;
  api.setUnauthorisedHandler(() => {
    ending = onEnd();
  });
  answerAll(401);
  try {
    const r = await syncNow({ api, store, userId: "u1", sameUser: () => me.id === "u1" });
    assert.equal(r.ok, false);
    assert.ok(ending, "the 401 went through the unauthorised handler");
    await ending;
    assert.deepEqual(order, ["keep", "signedOut"], "the count is kept before signing out");
    assert.deepEqual(kept, { n: 3, name: "Sam" }, "pending plus refused");
    assert.equal(keptAtSignInText(kept.n, kept.name), "3 answers waiting to sync, kept on this phone. They go to the server once Sam signs in here again.");
    assert.equal((await store.pendingChanges()).length, 2, "nothing deleted");
  } finally {
    api.setUnauthorisedHandler(null);
  }
});

test("off the installed app a 401 signs out at once, with no count (M1)", () => {
  const calls = [];
  const onEnd = sessionEnded({ phone: () => false, store: async () => assert.fail("no store off the phone"), me: () => ({ id: "u1" }), keep: () => calls.push("keep"), signedOut: () => calls.push("signedOut") });
  onEnd();
  assert.deepEqual(calls, ["signedOut"], "synchronous, as before");
});

test("with nothing waiting the sign-in page gets no line (M1)", async () => {
  const store = createStore(memoryBackend());
  const calls = [];
  const onEnd = sessionEnded({ phone: () => true, store: async () => store, me: () => ({ id: "u1" }), keep: () => calls.push("keep"), signedOut: () => calls.push("signedOut") });
  await onEnd();
  assert.deepEqual(calls, ["signedOut"]);
});

test("401s during one ending share it: signed out once (M1)", async () => {
  const store = createStore(memoryBackend());
  let n = 0;
  const onEnd = sessionEnded({ phone: () => true, store: async () => store, me: () => ({ id: "u1" }), keep: () => {}, signedOut: () => n++ });
  await Promise.all([onEnd(), onEnd(), onEnd()]);
  assert.equal(n, 1);
});

test("signing out stops a running sync at its next request; the one in flight finishes (M2)", async () => {
  const store = createStore(memoryBackend());
  for (let i = 0; i < 150; i++) await store.saveChange(change(`c${i}`)); // two batches
  const me = { id: "u1" };
  let signingOut = false;
  const log = [];
  const fake = {
    async offlineAnswers(changes) {
      log.push("answers");
      // Sign out pressed while this request is on its way.
      signingOut = true;
      return { results: changes.map((c) => ({ change_id: c.change_id, status: "recorded", passed: true })) };
    },
    async offlineCourses() {
      log.push("courses");
      return { courses: [] };
    },
  };
  const r = await syncNow({ api: fake, store, userId: "u1", sameUser: stillSignedIn("u1", { me: () => me, signingOut: () => signingOut }) });
  assert.deepEqual(log, ["answers"], "the request in flight finished; no second batch, no listing");
  assert.equal(r.otherUser, true, "stopped as no longer this person's sync");
  assert.equal((await store.pendingChanges()).length, 150, "every answer stays on the phone");
});

test("stillSignedIn: the same person, not signing out (M2)", () => {
  let me = { id: "u1" };
  let out = false;
  const still = stillSignedIn("u1", { me: () => me, signingOut: () => out });
  assert.equal(still(), true);
  out = true;
  assert.equal(still(), false, "signing out");
  out = false;
  me = { id: "u2" };
  assert.equal(still(), false, "someone else");
  me = undefined;
  assert.equal(still(), false, "nobody");
});

test("the sign-out button says Signing out… and is disabled until put back (M2)", () => {
  const button = document.createElement("button");
  button.append("Sign out");
  const restore = markSigningOut(button);
  assert.equal(SIGNING_OUT, "Signing out…");
  assert.equal(button.textContent, "Signing out…");
  assert.equal(button.disabled, true);
  restore();
  assert.equal(button.textContent, "Sign out");
  assert.equal(button.disabled, false);
  assert.equal(typeof markSigningOut(null), "function", "no button: nothing to mark");
});

test("a profile page drawn while signing out keeps Signing out… disabled (re-review)", async () => {
  const { accountView } = await import("../../web/views/account.js");
  const { walk } = await import("./fake_dom.mjs");
  globalThis.fetch = async () => ({ ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => [] });
  const me = { id: "u1", display_name: "Ada", username: "ada", roles: ["learner"] };
  const signOutButton = (page) => walk(page).find((n) => n.tag === "button" && n.attrs && n.attrs["data-sign-out"] !== undefined);
  const during = signOutButton(accountView({ me, onSignOut() {}, prefs: {}, onPrefs() {}, signingOut: true }));
  assert.equal(during.textContent, SIGNING_OUT);
  assert.equal(during.disabled, true);
  const after = signOutButton(accountView({ me, onSignOut() {}, prefs: {}, onPrefs() {} }));
  assert.equal(after.textContent, "Sign out");
  assert.equal(after.disabled, false);
});

test("a refused sign-out redraws only the profile page it replaced (PR #62 review)", async () => {
  const { redrawAfterRefusedSignOut } = await import("../../web/views/account.js");
  const detached = { isConnected: false };
  const shown = { isConnected: true };
  // Still on the profile page, its button replaced meanwhile: draw it again.
  assert.equal(redrawAfterRefusedSignOut(detached, "#/account"), true);
  assert.equal(redrawAfterRefusedSignOut(detached, "#/account?x=1"), true);
  // The person went to a lesson meanwhile: leave it alone (a redraw resets it).
  assert.equal(redrawAfterRefusedSignOut(detached, "#/m/shell/l/hello"), false);
  // The same button still on screen, or none: restore() did the job.
  assert.equal(redrawAfterRefusedSignOut(shown, "#/account"), false);
  assert.equal(redrawAfterRefusedSignOut(null, "#/account"), false);
});

// Backlog M7: after signing out with nothing waiting, the person's stored
// courses and images go (no phantom space, and nothing of theirs is left
// for whoever uses the phone next). Anything waiting keeps it all.
function fakeCaches() {
  const deleted = [];
  return { deleted, delete: async (name) => { deleted.push(name); return true; } };
}

test("signing out with nothing waiting frees this person's space", async () => {
  const store = createStore(memoryBackend());
  await store.putCourse({ id: "m1", title: "M", lessons: [], assets: ["/module-assets/m1/a.png"] });
  const caches = fakeCaches();
  const dropped = [];
  const freed = await freePhoneSpace({ store, userId: "u1", caches, deleteDatabase: async (name) => dropped.push(name) });
  assert.equal(freed, true);
  assert.deepEqual(caches.deleted, ["offline-assets-u1"]);
  assert.deepEqual(dropped, ["offline-course-u1"]);
});

test("signing out with answers waiting or refused keeps everything", async () => {
  for (const settle of [null, { change_id: "a", status: "refused", reason: "no" }]) {
    const store = createStore(memoryBackend());
    await store.saveChange(change("a"));
    if (settle) await store.markSettled([settle]);
    const caches = fakeCaches();
    const dropped = [];
    const freed = await freePhoneSpace({ store, userId: "u1", caches, deleteDatabase: async (name) => dropped.push(name) });
    assert.equal(freed, false);
    assert.deepEqual(caches.deleted, []);
    assert.deepEqual(dropped, []);
    assert.equal((await store.pendingChanges()).length + (await store.refused()).length, 1);
  }
});

test("a failure freeing space never stops the sign-out", async () => {
  const store = createStore(memoryBackend());
  const caches = { delete: async () => { throw new Error("cache gone"); } };
  const freed = await freePhoneSpace({ store, userId: "u1", caches, deleteDatabase: async () => { throw new Error("blocked"); }, log: () => {} });
  assert.equal(freed, false);
});
