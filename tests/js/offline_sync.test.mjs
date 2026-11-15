// Phase 17 Task 9: the sync engine ("Sync my courses"), tested with a fake
// server api, the in-memory phone store and a fake Cache Storage.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createStore } from "../../web/offline/store.js";
import { memoryBackend } from "../../web/offline/memory.js";
import {
  syncNow, reportText, waitingText, givenTooBig, batches, oneAtATime,
  MAX_CHANGES, MAX_ANSWERS_BYTES, MAX_GIVEN_BYTES, OFFLINE_ASSETS,
} from "../../web/offline/sync.js";

const change = (id, extra = {}) => ({
  change_id: id, module_id: "m1", module_version: "1.0.0", lesson_key: "l1",
  revision: 1, given: "x", phone_passed: true, at: 1_700_000_000, ...extra,
});

const lesson = (key, done = false) => ({ key, title: `Lesson ${key}`, chapter: "C", html: "<p></p>", hint_html: null, revision: 1, spec: { kind: "answer" }, solution: "x", done });

/** A server bundle and its listing row. */
function course(id, { version = "1.0.0", lessons = [lesson("l1"), lesson("l2")], all = null, assets = [], title = `Course ${id}` } = {}) {
  const keys = all || lessons.map((l) => l.key);
  const bundle = {
    id, version, title,
    revision_map: Object.fromEntries(keys.map((k) => [k, 1])),
    window: { online_open: keys, offline_open: lessons.map((l) => l.key), blocked_online: null, blocked_offline: null, start_on_computer: false },
    lessons, assets,
  };
  const bytes = JSON.stringify(bundle).length;
  return { bundle, row: { id, version, title, bytes, lessons: lessons.length } };
}

const apiError = (status) => Object.assign(new Error(`request failed (${status})`), { status });

/** A fake server. `answers(changes)` decides each result (default: recorded). */
function fakeApi({ courses = [], answers = null } = {}) {
  const log = [];
  const api = {
    log,
    courses,
    answerBodies: [],
    async offlineAnswers(changes) {
      log.push("answers");
      api.answerBodies.push(changes);
      if (answers) return answers(changes);
      return { results: changes.map((c) => ({ change_id: c.change_id, status: "recorded", passed: true })) };
    },
    async offlineCourses() {
      log.push("courses");
      return { courses: api.courses.map((c) => c.row) };
    },
    async offlineCourse(id) {
      log.push(`course:${id}`);
      const c = api.courses.find((x) => x.row.id === id);
      if (!c) throw apiError(404);
      return structuredClone(c.bundle);
    },
  };
  return api;
}

/** A fake Cache Storage holding Responses by path. */
function fakeCaches() {
  const stores = new Map();
  const caches = {
    stores,
    failPuts: null, // an Error to throw from put
    async open(name) {
      if (!stores.has(name)) stores.set(name, new Map());
      const m = stores.get(name);
      const key = (r) => (typeof r === "string" ? r : new URL(r.url).pathname);
      return {
        async put(r, res) {
          if (caches.failPuts) throw caches.failPuts;
          m.set(key(r), res);
        },
        async match(r) {
          return m.get(key(r));
        },
        async keys() {
          return [...m.keys()].map((p) => new Request(`https://phone.example${p}`));
        },
        async delete(r) {
          return m.delete(key(r));
        },
      };
    },
  };
  return caches;
}

function fakeFetch() {
  const fetched = [];
  const f = async (path) => {
    fetched.push(path);
    return new Response(`image ${path}`, { status: 200 });
  };
  f.fetched = fetched;
  return f;
}

const cached = (caches) => [...(caches.stores.get(OFFLINE_ASSETS) || new Map()).keys()].sort();

function setup(apiOpts) {
  const backend = memoryBackend();
  const store = createStore(backend);
  const api = fakeApi(apiOpts);
  const caches = fakeCaches();
  const fetch = fakeFetch();
  const run = (extra = {}) => syncNow({ api, store, now: () => 1_700_000_100_000, caches, fetch, ...extra });
  return { backend, store, api, caches, fetch, run };
}

test("sends_before_downloading", async () => {
  const m1 = course("m1", { assets: ["/module-assets/m1/a.png"] });
  const { store, api, caches, run } = setup({ courses: [m1] });
  await store.saveChange(change("a"));
  await store.saveChange(change("b"));
  const r = await run();
  assert.deepEqual(api.log, ["answers", "courses", "course:m1"]);
  assert.deepEqual(api.answerBodies[0].map((c) => c.change_id), ["a", "b"]);
  assert.equal(r.ok, true);
  assert.equal(r.signIn, false);
  assert.equal(r.waiting, 0);
  assert.deepEqual(await store.pendingChanges(), []);
  assert.equal((await store.course("m1")).version, "1.0.0");
  assert.deepEqual(cached(caches), ["/module-assets/m1/a.png"]);
  assert.equal(r.courses, 1);
  assert.equal(r.lessons, 2);
  assert.equal(r.bytes, m1.row.bytes);
  assert.deepEqual(r.problems, []);
});

test("unchanged_course_not_downloaded_again", async () => {
  const m1 = course("m1");
  const { api, run } = setup({ courses: [m1] });
  await run();
  api.log.length = 0;
  await run();
  assert.deepEqual(api.log, ["courses"]);
  // A pass changes the bundle (and so its size): fetched again.
  api.courses = [course("m1", { lessons: [lesson("l1", true), lesson("l2")] })];
  await run();
  assert.deepEqual(api.log, ["courses", "courses", "course:m1"]);
});

test("resend_after_lost_response", async () => {
  const m1 = course("m1");
  let lose = true;
  const seen = new Map();
  const { store, api, run } = setup({
    courses: [m1],
    answers: (changes) => {
      // The server records them, then the reply is lost on the way back.
      const results = changes.map((c) => {
        const status = seen.has(c.change_id) ? "duplicate" : "recorded";
        seen.set(c.change_id, (seen.get(c.change_id) || 0) + 1);
        return { change_id: c.change_id, status };
      });
      if (lose) throw apiError(0);
      return { results };
    },
  });
  await store.saveChange(change("a"));
  await store.saveChange(change("b"));
  const first = await run();
  assert.equal(first.ok, false);
  assert.equal(first.waiting, 2);
  assert.deepEqual(api.log, ["answers"], "no downloads after a lost response");
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["a", "b"]);
  assert.equal(first.problems.length, 1);

  // A server error is the same: kept, stop.
  api.log.length = 0;
  const err = setup({ answers: () => { throw apiError(500); } });
  await err.store.saveChange(change("z"));
  const r500 = await err.run();
  assert.equal(r500.ok, false);
  assert.deepEqual(err.api.log, ["answers"]);
  assert.equal(r500.waiting, 1);

  lose = false;
  const second = await run();
  assert.equal(second.ok, true);
  assert.equal(second.waiting, 0);
  assert.deepEqual(api.answerBodies[1].map((c) => c.change_id), ["a", "b"]);
  assert.deepEqual(api.answerBodies[1], api.answerBodies[0], "the same changes, unchanged");
  assert.deepEqual(await store.pendingChanges(), []);
});

test("unauthorised_keeps_changes", async () => {
  const m1 = course("m1");
  const { store, api, run } = setup({ courses: [m1], answers: () => { throw apiError(401); } });
  await store.saveChange(change("a"));
  await store.saveChange(change("b"));
  const r = await run();
  assert.equal(r.signIn, true);
  assert.equal(r.ok, false);
  assert.equal(r.waiting, 2);
  assert.deepEqual(api.log, ["answers"], "no downloads");
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["a", "b"]);
  assert.deepEqual(await store.refused(), [], "nothing marked refused");
  // Signed in again: they go.
  api.offlineAnswers = async (changes) => ({ results: changes.map((c) => ({ change_id: c.change_id, status: "recorded" })) });
  const again = await run();
  assert.equal(again.signIn, false);
  assert.equal(again.waiting, 0);
});

test("unauthorised_listing_asks_sign_in", async () => {
  const { store, api, run } = setup({ courses: [course("m1")] });
  await store.putCourse(course("m1").bundle);
  api.offlineCourses = async () => { throw apiError(401); };
  const r = await run();
  assert.equal(r.signIn, true);
  assert.ok(await store.course("m1"), "nothing cleared");
});

test("quota_error_keeps_old_bundle", async () => {
  const old = course("m1", { version: "1.0.0", title: "Old title" });
  const m2 = course("m2");
  const { backend, store, api, caches, run } = setup({ courses: [old, m2] });
  await run();
  await store.saveChange(change("q", { module_id: "m2" }));
  api.answerBodies.length = 0;

  // A new version arrives but the phone is full.
  const next = course("m1", { version: "2.0.0", title: "Security basics", lessons: [lesson("l1"), lesson("l2"), lesson("l3")] });
  const next2 = course("m2", { version: "2.0.0" });
  api.courses = [next, next2];
  const realPut = backend.putCourse;
  backend.putCourse = async (b) => {
    if (b.id === "m1") throw new DOMException("The quota has been exceeded.", "QuotaExceededError");
    return realPut(b);
  };
  api.offlineAnswers = async () => ({ results: [] }); // the server hasn't answered for this change yet
  const r = await run();
  assert.equal((await store.course("m1")).version, "1.0.0", "old bundle still there");
  assert.equal((await store.course("m2")).version, "2.0.0", "other courses carry on");
  assert.ok(r.problems.includes("Not enough space on this phone for Security basics."), JSON.stringify(r.problems));
  assert.equal(r.ok, false);
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["q"], "queued changes untouched");

  // An asset write out of space: the same.
  backend.putCourse = realPut;
  api.courses = [course("m1", { version: "3.0.0", title: "Security basics", assets: ["/module-assets/m1/big.png"] }), next2];
  caches.failPuts = new DOMException("full", "QuotaExceededError");
  const r2 = await run();
  assert.equal((await store.course("m1")).version, "1.0.0");
  assert.ok(r2.problems.includes("Not enough space on this phone for Security basics."));
});

test("finished_course_cleared", async () => {
  const m1 = course("m1", { assets: ["/module-assets/m1/a.png"] });
  const m2 = course("m2", { assets: ["/module-assets/m2/b.png"] });
  const { store, api, caches, run } = setup({ courses: [m1, m2] });
  await run();
  assert.equal((await store.courses()).length, 2);
  // Every lesson of m1 passed (every lesson is in the bundle and done).
  api.courses = [course("m1", { lessons: [lesson("l1", true), lesson("l2", true)], assets: ["/module-assets/m1/a.png"] }), m2];
  const r = await run();
  assert.equal(await store.course("m1"), null);
  assert.ok(await store.course("m2"));
  assert.deepEqual(cached(caches), ["/module-assets/m2/b.png"], "its images go too");
  assert.equal(r.courses, 1);

  // Not finished: some lessons are not in the bundle (a computer lesson ahead).
  const partial = setup({ courses: [course("m3", { lessons: [lesson("l1", true)], all: ["l1", "l2"] })] });
  await partial.run();
  assert.ok(await partial.store.course("m3"));
});

test("unlisted_course_cleared_pending_kept", async () => {
  const m1 = course("m1", { assets: ["/module-assets/m1/a.png", "/module-assets/m1/shared.png"] });
  const m2 = course("m2", { assets: ["/module-assets/m2/b.png"] });
  const { store, api, caches, run } = setup({ courses: [m1, m2] });
  await run();
  await store.saveChange(change("p", { module_id: "m1" }));
  api.offlineAnswers = async () => ({ results: [] }); // no answer for it this time
  api.courses = [m2];
  const r = await run();
  assert.equal(await store.course("m1"), null);
  assert.ok(await store.course("m2"));
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["p"]);
  assert.equal(r.waiting, 1);
  assert.deepEqual(cached(caches), ["/module-assets/m2/b.png"]);
});

test("older_version_replaced", async () => {
  const { store, api, caches, fetch, run } = setup({ courses: [course("m1", { assets: ["/module-assets/m1/a.png", "/module-assets/m1/old.png"] })] });
  await run();
  api.courses = [course("m1", { version: "2.0.0", assets: ["/module-assets/m1/a.png"] })];
  fetch.fetched.length = 0;
  await run();
  assert.equal((await store.course("m1")).version, "2.0.0");
  assert.equal((await store.courses()).length, 1);
  assert.deepEqual(fetch.fetched, ["/module-assets/m1/a.png"], "a new version's images are fetched again");
  assert.deepEqual(cached(caches), ["/module-assets/m1/a.png"]);
});

test("saved_deleted_adds_notice", async () => {
  const gone = course("security-practitioner-2", { title: "Security Practitioner 2" });
  const { store, api, run } = setup({
    courses: [gone],
    answers: (changes) => ({ results: changes.map((c) => ({ change_id: c.change_id, status: "saved_deleted" })) }),
  });
  await run();
  api.courses = [];
  for (const id of ["a", "b", "c", "d", "e"]) await store.saveChange(change(id, { module_id: "security-practitioner-2" }));
  await store.saveChange(change("f", { module_id: "unknown-course" }));
  const r = await run();
  const texts = (await store.notices()).map((n) => n.text).sort();
  assert.deepEqual(texts, [
    "Security Practitioner 2 was removed from the server; your 5 answers are saved there.",
    "unknown-course was removed from the server; your 1 answer is saved there.",
  ]);
  assert.equal(r.waiting, 0);
  assert.equal(await store.course("security-practitioner-2"), null);
});

test("refused_shown_and_retried_on_manual_sync", async () => {
  let refuse = true;
  const m1 = course("m1");
  const { store, api, run } = setup({
    courses: [m1],
    answers: (changes) => ({
      results: changes.map((c) => (refuse && c.change_id === "bad"
        ? { change_id: c.change_id, status: "refused", reason: "unknown course version" }
        : { change_id: c.change_id, status: "recorded" })),
    }),
  });
  await run();
  await store.saveChange(change("bad"));
  await store.saveChange(change("good"));
  const r = await run();
  assert.equal(r.waiting, 1, "a refused change still counts as waiting");
  assert.deepEqual(r.problems, ["Course m1, Lesson l1: unknown course version"]);
  // Automatic syncs don't send it again.
  api.answerBodies.length = 0;
  await run();
  assert.deepEqual(api.answerBodies, []);
  // The button does.
  refuse = false;
  const manual = await run({ manual: true });
  assert.deepEqual(api.answerBodies[0].map((c) => c.change_id), ["bad"]);
  assert.equal(manual.waiting, 0);
  assert.deepEqual(manual.problems, []);
});

test("batches_respect_server_limits", async () => {
  assert.equal(MAX_CHANGES, 100);
  assert.equal(MAX_ANSWERS_BYTES, 16 * 1024 * 1024);
  assert.equal(MAX_GIVEN_BYTES, 16 * 1024);
  const many = Array.from({ length: 250 }, (_, i) => change(`c${i}`));
  const byCount = batches(many);
  assert.deepEqual(byCount.map((b) => b.length), [100, 100, 50]);
  assert.deepEqual(byCount.flat().map((c) => c.change_id), many.map((c) => c.change_id), "order kept");
  // Big answers: split by body size, never over the limit.
  const big = "é".repeat(4 * 1024 * 1024); // 8 MiB of UTF-8, JSON as is
  const huge = [change("h1", { given: big }), change("h2", { given: big }), change("h3")];
  const bySize = batches(huge);
  assert.deepEqual(bySize.map((b) => b.map((c) => c.change_id)), [["h1"], ["h2", "h3"]]);
  for (const b of bySize) assert.ok(new TextEncoder().encode(JSON.stringify({ changes: b })).length <= MAX_ANSWERS_BYTES);

  const { store, api, run } = setup({ courses: [] });
  for (const c of many) await store.saveChange(c);
  await run();
  assert.deepEqual(api.answerBodies.map((b) => b.length), [100, 100, 50]);
});

test("given_too_big", () => {
  assert.equal(givenTooBig("a".repeat(MAX_GIVEN_BYTES)), false);
  assert.equal(givenTooBig("a".repeat(MAX_GIVEN_BYTES + 1)), true);
  // UTF-8 bytes, not characters.
  assert.equal(givenTooBig("é".repeat(MAX_GIVEN_BYTES / 2)), false);
  assert.equal(givenTooBig("é".repeat(MAX_GIVEN_BYTES / 2 + 1)), true);
  // Boxes add up.
  assert.equal(givenTooBig(["a".repeat(MAX_GIVEN_BYTES / 2), "b".repeat(MAX_GIVEN_BYTES / 2)]), false);
  assert.equal(givenTooBig(["a".repeat(MAX_GIVEN_BYTES / 2), "b".repeat(MAX_GIVEN_BYTES / 2 + 1)]), true);
});

test("report_and_waiting_text", () => {
  assert.equal(reportText({ courses: 4, lessons: 212, bytes: 3_100_000 }), "4 courses, 212 lessons ready offline, 3.1 MB");
  assert.equal(reportText({ courses: 0, lessons: 0, bytes: 0 }), "0 courses, 0 lessons ready offline, 0.0 MB");
  assert.equal(reportText({ courses: 1, lessons: 1, bytes: 40_000 }), "1 course, 1 lesson ready offline, 0.0 MB");
  assert.equal(waitingText(3), "3 answers waiting to sync");
  assert.equal(waitingText(1), "1 answer waiting to sync");
  assert.equal(waitingText(0), "");
});

test("one_sync_at_a_time", async () => {
  const calls = [];
  let release;
  const run = oneAtATime(async (opts) => {
    calls.push(opts);
    if (calls.length === 1) await new Promise((r) => { release = r; });
    return calls.length;
  });
  const first = run({});
  const second = run({});
  const third = run({ manual: true });
  assert.equal(second, third, "a second and third trigger share one follow-up");
  assert.equal(calls.length, 1, "no parallel run");
  release();
  assert.equal(await first, 1);
  assert.equal(await second, 2);
  assert.deepEqual(calls, [{}, { manual: true }], "the follow-up keeps the button's retry");
  assert.equal(await run({}), 3, "free again afterwards");
});
