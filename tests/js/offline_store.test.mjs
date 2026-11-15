// Phase 17 Task 8: the phone's storage for offline lessons and waiting
// answers, tested through the in-memory backend (idb.js can't run in Node).
import { test } from "node:test";
import assert from "node:assert/strict";
import { createStore } from "../../web/offline/store.js";
import { memoryBackend, openMemory } from "../../web/offline/memory.js";
import { dbName } from "../../web/offline/idb.js";

const change = (id, extra = {}) => ({
  change_id: id, module_id: "m1", module_version: 3, lesson_key: "l1",
  revision: 1, given: "x", phone_passed: true, at: 1_700_000_000, ...extra,
});

test("save_then_pending", async () => {
  const store = createStore(memoryBackend());
  await store.saveChange(change("a"));
  await store.saveChange(change("b", { given: ["p", "q"] }));
  await store.saveChange(change("c"));
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["a", "b", "c"]);
  assert.deepEqual((await store.pendingChanges())[1], change("b", { given: ["p", "q"] }));
});

test("same_id_same_body_is_noop", async () => {
  const store = createStore(memoryBackend());
  await store.saveChange(change("a", { given: ["p", "q"] }));
  await store.saveChange(change("b"));
  await store.saveChange(change("a", { given: ["p", "q"] }));
  const pending = await store.pendingChanges();
  assert.deepEqual(pending.map((c) => c.change_id), ["a", "b"]);
  assert.deepEqual(pending[0].given, ["p", "q"]);
});

test("same_id_different_body_rejects", async () => {
  const store = createStore(memoryBackend());
  await store.saveChange(change("a"));
  await assert.rejects(store.saveChange(change("a", { revision: 2 })), /already saved with different content/);
  assert.equal((await store.pendingChanges())[0].revision, 1);
});

test("save_failure_shows_no_pass", async () => {
  const backend = memoryBackend();
  const store = createStore(backend);
  backend.failWrites = true;
  await assert.rejects(store.saveChange(change("a")), /Quota/);
  backend.failWrites = false;
  assert.deepEqual(await store.pendingChanges(), []);
});

test("settle_keeps_refused", async () => {
  const store = createStore(memoryBackend());
  for (const id of ["r", "d", "s", "x", "f", "w"]) await store.saveChange(change(id));
  await store.markSettled([
    { change_id: "r", status: "recorded", passed: true, xp_awarded: 10 },
    { change_id: "d", status: "duplicate" },
    { change_id: "s", status: "saved_deleted" },
    { change_id: "x", status: "discarded" },
    { change_id: "f", status: "refused", reason: "course changed" },
  ]);
  // "w" got no answer: it stays pending. "f" is kept, with its reason.
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["w"]);
  const refused = await store.refused();
  assert.equal(refused.length, 1);
  assert.equal(refused[0].change.change_id, "f");
  assert.equal(refused[0].reason, "course changed");
  assert.deepEqual(refused[0].change, change("f"));
});

test("remove_course_keeps_pending", async () => {
  const store = createStore(memoryBackend());
  await store.putCourse({ id: "m1", title: "One" });
  await store.saveChange(change("a"));
  await store.removeCourse("m1");
  assert.equal(await store.course("m1"), null);
  assert.deepEqual(await store.courses(), []);
  assert.equal((await store.pendingChanges()).length, 1);
});

test("put_course_failure_keeps_old", async () => {
  const backend = memoryBackend();
  const store = createStore(backend);
  await store.putCourse({ id: "m1", title: "Old" });
  backend.failWrites = true;
  await assert.rejects(store.putCourse({ id: "m1", title: "New" }));
  backend.failWrites = false;
  assert.equal((await store.course("m1")).title, "Old");
  await store.putCourse({ id: "m1", title: "New" });
  assert.equal((await store.course("m1")).title, "New");
  assert.equal((await store.courses()).length, 1);
});

test("usage_per_course", async () => {
  const store = createStore(memoryBackend());
  assert.deepEqual(await store.usage(), { total: 0, perCourse: {} });
  const a = { id: "a", t: "abc" };
  const b = { id: "b", t: "café \u{1F600}" }; // multi-byte: bytes, not characters
  await store.putCourse(a);
  await store.putCourse(b);
  const bytes = (o) => Buffer.byteLength(JSON.stringify(o), "utf8");
  const u = await store.usage();
  assert.deepEqual(u.perCourse, { a: bytes(a), b: bytes(b) });
  assert.equal(u.total, bytes(a) + bytes(b));
  assert.ok(bytes(b) > JSON.stringify(b).length);
});

test("notices_add_and_dismiss", async () => {
  const store = createStore(memoryBackend());
  await store.addNotice({ id: "n1", text: "Removed" });
  const made = await store.addNotice({ text: "Another" });
  assert.ok(made.id);
  assert.equal((await store.notices()).length, 2);
  await store.dismissNotice("n1");
  assert.deepEqual((await store.notices()).map((n) => n.id), [made.id]);
});

test("stores_are_per_person", async () => {
  const alice = createStore(openMemory("u-alice"));
  const bob = createStore(openMemory("u-bob"));
  await alice.saveChange(change("a"));
  await alice.putCourse({ id: "m1" });
  assert.deepEqual(await bob.pendingChanges(), []);
  assert.deepEqual(await bob.courses(), []);
  // the same person reopening sees their own data
  assert.equal((await createStore(openMemory("u-alice")).pendingChanges()).length, 1);
  // and the IndexedDB database is named per person
  assert.notEqual(dbName("u-alice"), dbName("u-bob"));
  assert.match(dbName("u-alice"), /u-alice/);
});

test("retry_refused_resends", async () => {
  const store = createStore(memoryBackend());
  for (const id of ["a", "b", "c"]) await store.saveChange(change(id));
  await store.markSettled([
    { change_id: "a", status: "refused", reason: "x" },
    { change_id: "c", status: "refused", reason: "y" },
  ]);
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["b"]);
  await store.retryRefused();
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["a", "b", "c"]);
  assert.deepEqual(await store.refused(), []);
});

test("settle_failure_changes_nothing", async () => {
  const backend = memoryBackend();
  const store = createStore(backend);
  await store.saveChange(change("a"));
  await store.saveChange(change("b"));
  backend.failWrites = true;
  await assert.rejects(store.markSettled([
    { change_id: "a", status: "recorded" },
    { change_id: "b", status: "refused", reason: "no" },
  ]));
  backend.failWrites = false;
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["a", "b"]);
  assert.deepEqual(await store.refused(), []);
});

test("removed_courses_mark_and_unmark", async () => {
  const store = createStore(memoryBackend());
  assert.deepEqual(await store.removedCourses(), []);
  await store.markRemoved("m1", "Shell");
  await store.markRemoved("m2");
  assert.deepEqual(await store.removedCourses(), [{ id: "m1", title: "Shell" }, { id: "m2", title: "m2" }]);
  // Marking again keeps one entry.
  await store.markRemoved("m1", "Shell");
  assert.equal((await store.removedCourses()).length, 2);
  await store.unmarkRemoved("m1");
  assert.deepEqual((await store.removedCourses()).map((r) => r.id), ["m2"]);
  // Per person, like everything else in the store.
  const alice = createStore(openMemory("u-removed-alice"));
  await alice.markRemoved("m1");
  assert.deepEqual(await createStore(openMemory("u-removed-bob")).removedCourses(), []);
  // A full phone: the mark fails loudly and nothing changes.
  const full = memoryBackend();
  const fullStore = createStore(full);
  full.failWrites = true;
  await assert.rejects(fullStore.markRemoved("m1"));
  assert.deepEqual(await fullStore.removedCourses(), []);
});

/** A stand-in for indexedDB.open that runs one upgrade from `oldVersion`. */
function fakeIndexedDb(oldVersion) {
  const made = [];
  const db = {
    createObjectStore(name) {
      made.push(name);
      return { createIndex() {} };
    },
    close() {},
  };
  return {
    made,
    asked: null,
    open(_name, version) {
      this.asked = version;
      const req = { result: db };
      setTimeout(() => {
        req.onupgradeneeded({ oldVersion, newVersion: version });
        req.onsuccess();
      }, 0);
      return req;
    },
  };
}

test("idb_upgrade_adds_removed_store_only", async () => {
  const { openIdb } = await import("../../web/offline/idb.js");
  const real = globalThis.indexedDB;
  try {
    // A phone with version 1's data: only the new store is made.
    const old = fakeIndexedDb(1);
    globalThis.indexedDB = old;
    await openIdb("u-upgrade");
    assert.equal(old.asked, 2);
    assert.deepEqual(old.made, ["removed"]);
    // A new phone: every store.
    const fresh = fakeIndexedDb(0);
    globalThis.indexedDB = fresh;
    await openIdb("u-new");
    assert.deepEqual(fresh.made, ["changes", "courses", "notices", "removed"]);
  } finally {
    globalThis.indexedDB = real;
  }
});
