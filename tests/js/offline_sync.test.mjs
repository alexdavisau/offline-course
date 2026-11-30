// Phase 17 Task 9: the sync engine ("Sync my courses"), tested with a fake
// server api, the in-memory phone store and a fake Cache Storage.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createStore } from "../../web/offline/store.js";
import { memoryBackend } from "../../web/offline/memory.js";
import {
  syncNow, reportText, waitingText, givenTooBig, batches, oneAtATime,
  MAX_CHANGES, MAX_ANSWERS_BYTES, MAX_GIVEN_BYTES, assetCacheName,
} from "../../web/offline/sync.js";

const change = (id, extra = {}) => ({
  change_id: id, module_id: "m1", module_version: "1.0.0", lesson_key: "l1",
  revision: 1, given: "x", phone_passed: true, at: 1_700_000_000, ...extra,
});

const lesson = (key, done = false) => ({ key, title: `Lesson ${key}`, chapter: "C", html: "<p></p>", hint_html: null, revision: 1, spec: { kind: "answer" }, solution: "x", done });

/** A server bundle and its listing row. */
function course(id, { version = "1.0.0", lessons = [lesson("l1"), lesson("l2")], all = null, assets = [], title = `Course ${id}`, finished = false } = {}) {
  const keys = all || lessons.map((l) => l.key);
  const bundle = {
    id, version, title,
    revision_map: Object.fromEntries(keys.map((k) => [k, 1])),
    window: { online_open: keys, offline_open: lessons.map((l) => l.key), blocked_online: null, blocked_offline: null, start_on_computer: false },
    lessons, assets,
  };
  const text = JSON.stringify(bundle);
  const row = finished
    ? { id, version, title, finished: true, window: bundle.window, etag: null, bytes: 0, lessons: 0 }
    : { id, version, title, finished: false, window: bundle.window, etag: `etag:${text}`, bytes: text.length, lessons: lessons.length };
  return { bundle, row };
}

const apiError = (status) => Object.assign(new Error(`request failed (${status})`), { status });

/** A fake server. `answers(changes)` decides each result (default: recorded). */
function fakeApi({ courses = [], answers = null } = {}) {
  const log = [];
  const api = {
    log,
    courses,
    answerBodies: [],
    async offlineAnswers(changes, _opts) {
      log.push("answers");
      api.answerBodies.push(changes);
      if (answers) return answers(changes);
      return { results: changes.map((c) => ({ change_id: c.change_id, status: "recorded", passed: true })) };
    },
    async offlineCourses() {
      log.push("courses");
      return { courses: api.courses.map((c) => c.row) };
    },
    async offlineCourse(id, _opts) {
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
    if (f.missing.has(path)) return new Response("no", { status: 404 });
    return new Response(`image ${path}`, { status: 200 });
  };
  f.missing = new Set();
  f.fetched = fetched;
  return f;
}

const USER = "u1";
const cached = (caches, user = USER) => [...(caches.stores.get(assetCacheName(user)) || new Map()).keys()].sort();

function setup(apiOpts) {
  const backend = memoryBackend();
  const store = createStore(backend);
  const api = fakeApi(apiOpts);
  const caches = fakeCaches();
  const fetch = fakeFetch();
  const run = (extra = {}) => syncNow({ api, store, userId: USER, now: () => 1_700_000_100_000, caches, fetch, ...extra });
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
  // A pass changes the bundle (and so its etag): fetched again.
  api.courses = [course("m1", { lessons: [lesson("l1", true), lesson("l2")] })];
  await run();
  assert.deepEqual(api.log, ["courses", "courses", "course:m1"]);
  // A new window alone: fetched again.
  api.log.length = 0;
  const moved = course("m1", { lessons: [lesson("l1", true), lesson("l2")] });
  moved.row.window = { ...moved.row.window, blocked_online: "l3" };
  api.courses = [moved];
  await run();
  assert.deepEqual(api.log, ["courses", "course:m1"]);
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
  // It was reached, so it says the server failed, with the error (M9).
  assert.deepEqual(r500.problems, ["The server couldn't take your answers (error 500). They're kept on this phone and go next time."]);
  assert.match(first.problems[0], /^Couldn't reach the server/, "no answer at all still reads as unreachable");
  const listing = setup({});
  listing.api.offlineCourses = async () => { throw apiError(503); };
  assert.deepEqual((await listing.run()).problems, ["The server couldn't send your courses (error 503). Try again later."]);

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
  // The server says m1 is finished: cleared without fetching its bundle.
  api.courses = [course("m1", { finished: true }), m2];
  api.log.length = 0;
  const r = await run();
  assert.deepEqual(api.log, ["courses"]);
  assert.equal(await store.course("m1"), null);
  assert.ok(await store.course("m2"));
  assert.deepEqual(cached(caches), ["/module-assets/m2/b.png"], "its images go too");
  assert.equal(r.courses, 1);

  // A finished course never stored is never fetched.
  const fresh = setup({ courses: [course("m3", { finished: true })] });
  const r3 = await fresh.run();
  assert.deepEqual(fresh.api.log, ["courses"]);
  assert.equal(r3.courses, 0);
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
  // The same answers sent again (a lost reply): still one notice per version.
  const n = (await store.notices()).length;
  for (const id of ["a", "b"]) await store.saveChange(change(id, { module_id: "security-practitioner-2" }));
  await run();
  assert.equal((await store.notices()).length, n);
  assert.ok((await store.notices()).some((x) => x.text.includes("your 5 answers")), "the earlier notice is left as it was");
  // Another version of the same course: its own notice.
  await store.saveChange(change("g", { module_id: "security-practitioner-2", module_version: "2.0.0" }));
  await run();
  assert.equal((await store.notices()).length, n + 1);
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

test("settle_ignores_ids_not_sent", async () => {
  // "held" is refused, so an automatic sync doesn't send it; "during" is
  // saved while the upload is on its way. The server's answer names both.
  const { store, api, run } = setup({ courses: [] });
  await store.saveChange(change("held"));
  await store.markSettled([{ change_id: "held", status: "refused", reason: "no" }]);
  await store.saveChange(change("sent"));
  api.offlineAnswers = async (changes) => {
    await store.saveChange(change("during"));
    return { results: [...changes, { change_id: "held" }, { change_id: "during" }].map((c) => ({ change_id: c.change_id, status: "recorded" })) };
  };
  const r = await run();
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["during"], "saved during the sync: kept");
  assert.deepEqual((await store.refused()).map((x) => x.change.change_id), ["held"], "not sent: not settled");
  assert.equal(r.waiting, 2);
});

test("result_without_change_id_stays_pending", async () => {
  const { store, api, run } = setup({ courses: [] });
  await store.saveChange(change("a"));
  await store.saveChange(change("b"));
  api.offlineAnswers = async () => ({ results: [{ change_id: "a", status: "recorded" }, { status: "recorded" }, { change_id: null, status: "recorded" }] });
  const r = await run();
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["b"]);
  assert.equal(r.waiting, 1);
});

test("later_batch_failure_keeps_earlier_settled", async () => {
  const { store, api, run } = setup({ courses: [course("m1")] });
  for (let i = 0; i < 150; i++) await store.saveChange(change(`c${i}`));
  let calls = 0;
  api.offlineAnswers = async (changes) => {
    api.log.push("answers");
    if (++calls === 2) throw apiError(503);
    return { results: changes.map((c) => ({ change_id: c.change_id, status: "recorded" })) };
  };
  const r = await run();
  assert.equal(r.ok, false);
  assert.deepEqual(api.log, ["answers", "answers"], "no downloads");
  const left = (await store.pendingChanges()).map((c) => c.change_id);
  assert.equal(left.length, 50);
  assert.equal(left[0], "c100");
  assert.equal(r.waiting, 50);
});

test("notice_kept_when_later_batch_fails", async () => {
  const { store, api, run } = setup({ courses: [] });
  for (let i = 0; i < 120; i++) await store.saveChange(change(`c${i}`, { module_id: "gone" }));
  let calls = 0;
  let atSecond = null;
  api.offlineAnswers = async (changes) => {
    if (++calls === 2) {
      // The first batch's notice is already stored before the next goes.
      atSecond = (await store.notices()).map((n) => n.text);
      throw apiError(0);
    }
    return { results: changes.map((c) => ({ change_id: c.change_id, status: "saved_deleted" })) };
  };
  await run();
  assert.deepEqual(atSecond, ["gone was removed from the server; your 100 answers are saved there."]);
  assert.deepEqual((await store.notices()).map((n) => n.text), ["gone was removed from the server; your 100 answers are saved there."]);
  // Both batches in one sync: one notice counting them all.
  const both = setup({ courses: [] });
  for (let i = 0; i < 120; i++) await both.store.saveChange(change(`c${i}`, { module_id: "gone" }));
  both.api.offlineAnswers = async (changes) => ({ results: changes.map((c) => ({ change_id: c.change_id, status: "saved_deleted" })) });
  await both.run();
  assert.deepEqual((await both.store.notices()).map((n) => n.text), ["gone was removed from the server; your 120 answers are saved there."]);
});

test("hung_request_times_out_and_next_sync_runs", async () => {
  const timeouts = { answers: 20, listing: 20, bundle: 20, image: 20 };
  const { store, api, run } = setup({ courses: [course("m1", { assets: ["/module-assets/m1/a.png"] })] });
  await store.saveChange(change("a"));
  const hang = () => new Promise(() => {});
  const realAnswers = api.offlineAnswers;
  const seen = [];
  api.offlineAnswers = (changes, opts) => {
    seen.push(opts);
    return hang();
  };
  const sync = oneAtATime((opts) => run({ timeouts, ...opts }));
  const r = await sync();
  assert.equal(r.ok, false);
  assert.equal(r.waiting, 1, "kept");
  assert.deepEqual(api.log, [], "no downloads");
  assert.ok(r.problems[0].startsWith("Couldn't reach the server"));
  assert.deepEqual(seen, [{ timeoutMs: 20 }], "the api aborts its own request too");
  // The next sync isn't stuck behind it.
  api.offlineAnswers = realAnswers;
  const realCourses = api.offlineCourses;
  api.offlineCourses = hang;
  const r2 = await sync();
  assert.equal(r2.waiting, 0);
  assert.equal(r2.ok, false, "the listing timed out");
  // A hung bundle skips that course; a hung image does the same.
  api.offlineCourses = realCourses;
  const realCourse = api.offlineCourse;
  api.offlineCourse = hang;
  const r3 = await sync();
  assert.deepEqual(r3.problems, ["Couldn't download Course m1."]);
  api.offlineCourse = realCourse;
  const r4 = await sync({ fetch: () => hang() });
  assert.deepEqual(r4.problems, ["Couldn't download Course m1."]);
  assert.equal(await store.course("m1"), null);
  const r5 = await sync();
  assert.equal(r5.ok, true);
  assert.ok(await store.course("m1"));
});

test("missing_image_skipped", async () => {
  const { store, caches, fetch, run } = setup({ courses: [course("m1", { assets: ["/module-assets/m1/a.png", "/module-assets/m1/gone.png"] })] });
  fetch.missing.add("/module-assets/m1/gone.png");
  const r = await run();
  assert.equal(r.ok, true);
  assert.ok(await store.course("m1"));
  assert.deepEqual(cached(caches), ["/module-assets/m1/a.png"]);
  // Another failure still stops the course.
  const bad = setup({ courses: [course("m1", { assets: ["/module-assets/m1/a.png"] })] });
  const f = async () => new Response("x", { status: 500 });
  const r2 = await bad.run({ fetch: f });
  assert.equal(await bad.store.course("m1"), null);
  assert.deepEqual(r2.problems, ["Couldn't download Course m1."]);
});

test("images_cached_per_person", async () => {
  const m1 = course("m1", { assets: ["/module-assets/m1/a.png"] });
  const { caches, api, run } = setup({ courses: [m1] });
  caches.stores.set(assetCacheName("someone-else"), new Map([["/module-assets/m9/x.png", new Response("x")]]));
  await run();
  assert.deepEqual(cached(caches), ["/module-assets/m1/a.png"]);
  api.courses = [];
  await run();
  assert.deepEqual(cached(caches), [], "pruned");
  assert.deepEqual(cached(caches, "someone-else"), ["/module-assets/m9/x.png"], "another person's images untouched");
});

test("report_counts_offline_lessons_only", async () => {
  const review = { ...lesson("cmd", true), spec: null };
  const { run } = setup({ courses: [course("m1", { lessons: [lesson("l1"), review, lesson("l2")] })] });
  const r = await run();
  assert.equal(r.lessons, 2);
});

test("sync_stops_when_person_changes", async () => {
  // Someone else signs in while the answers are on their way: the server's
  // answer settles nothing, and nothing more is sent, listed or stored.
  const m1 = course("m1", { assets: ["/module-assets/m1/a.png"] });
  const { store, api, caches, fetch, run } = setup({ courses: [m1] });
  await store.saveChange(change("a"));
  await store.saveChange(change("b"));
  let same = true;
  const realAnswers = api.offlineAnswers;
  api.offlineAnswers = async (changes, opts) => {
    const res = await realAnswers(changes, opts);
    same = false; // the person changed while this request was out
    return res;
  };
  const r = await run({ sameUser: () => same });
  assert.equal(r.otherUser, true);
  assert.equal(r.ok, false);
  assert.deepEqual(api.log, ["answers"], "no listing or download after the change");
  assert.deepEqual((await store.pendingChanges()).map((c) => c.change_id), ["a", "b"], "nothing settled");
  assert.deepEqual(await store.courses(), []);
  assert.deepEqual(fetch.fetched, []);
  assert.deepEqual(cached(caches), []);

  // Already someone else before it starts: no request at all.
  const s2 = setup({ courses: [m1] });
  await s2.store.saveChange(change("a"));
  const r2 = await s2.run({ sameUser: () => false });
  assert.equal(r2.otherUser, true);
  assert.deepEqual(s2.api.log, []);

  // Between batches: the second batch never goes.
  const s3 = setup({ courses: [m1] });
  for (let i = 0; i < MAX_CHANGES + 1; i++) await s3.store.saveChange(change(`c${i}`));
  let calls = 0;
  const r3 = await s3.run({ sameUser: () => calls++ < 3 });
  assert.equal(r3.otherUser, true);
  assert.equal(s3.api.answerBodies.length, 1);
  assert.equal((await s3.store.pendingChanges()).length, 1, "the first batch settled before the change; the rest kept");
  assert.ok(!s3.api.log.includes("courses"));

  // During the downloads: the bundle isn't stored, and its images aren't fetched.
  const s4 = setup({ courses: [m1] });
  let ok = true;
  const realCourse = s4.api.offlineCourse;
  s4.api.offlineCourse = async (id, opts) => {
    const b = await realCourse(id, opts);
    ok = false;
    return b;
  };
  const r4 = await s4.run({ sameUser: () => ok });
  assert.equal(r4.otherUser, true);
  assert.deepEqual(await s4.store.courses(), []);
  assert.deepEqual(s4.fetch.fetched, []);

  // Between images: the bundle isn't stored.
  const m2 = course("m2", { assets: ["/module-assets/m2/a.png", "/module-assets/m2/b.png"] });
  const s5 = setup({ courses: [m2] });
  let fine = true;
  const realFetch = s5.fetch;
  const fetchOne = async (path, opts) => {
    const res = await realFetch(path, opts);
    fine = false;
    return res;
  };
  const r5 = await syncNow({ api: s5.api, store: s5.store, userId: USER, caches: s5.caches, fetch: fetchOne, sameUser: () => fine });
  assert.equal(r5.otherUser, true);
  assert.deepEqual(realFetch.fetched, ["/module-assets/m2/a.png"]);
  assert.deepEqual(await s5.store.courses(), []);
  assert.deepEqual(cached(s5.caches), []);
});

test("removed_course_not_downloaded_again", async () => {
  const m1 = course("m1");
  const m2 = course("m2");
  const { store, api, run } = setup({ courses: [m1, m2] });
  await run();
  assert.equal((await store.courses()).length, 2);
  // Removed from the phone: syncs, manual ones too, leave it off.
  await store.markRemoved("m1", "Course m1");
  await store.removeCourse("m1");
  api.log.length = 0;
  m1.row.etag = "etag:changed"; // even a changed course stays off
  await run();
  await run({ manual: true });
  assert.ok(!api.log.includes("course:m1"));
  assert.deepEqual((await store.courses()).map((b) => b.id), ["m2"]);
  assert.deepEqual((await store.removedCourses()).map((r) => r.id), ["m1"]);
  // A copy that survived a failed remove goes on the next sync.
  await store.putCourse(m1.bundle);
  await run();
  assert.deepEqual((await store.courses()).map((b) => b.id), ["m2"]);
  // Put back: downloaded again.
  await store.unmarkRemoved("m1");
  await run();
  assert.deepEqual((await store.courses()).map((b) => b.id).sort(), ["m1", "m2"]);
});

test("removed_mark_clears_when_finished_or_unlisted", async () => {
  const m1 = course("m1");
  const m2 = course("m2");
  const { store, api, run } = setup({ courses: [m1, m2] });
  await store.markRemoved("m1");
  await store.markRemoved("m2");
  await run();
  assert.deepEqual((await store.removedCourses()).map((r) => r.id).sort(), ["m1", "m2"], "still listed: kept off");
  api.courses = [course("m1", { finished: true })];
  await run();
  assert.deepEqual(await store.removedCourses(), [], "finished (m1) and no longer listed (m2) clear");
  assert.deepEqual(await store.courses(), []);
});

test("removed_while_downloading_not_put_back", async () => {
  const m1 = course("m1");
  const { store, api, run } = setup({ courses: [m1] });
  const realCourse = api.offlineCourse;
  api.offlineCourse = async (id, opts) => {
    const b = await realCourse(id, opts);
    await store.markRemoved(id); // Remove from phone pressed meanwhile
    return b;
  };
  await run();
  assert.deepEqual(await store.courses(), []);
});

test("idle_waits_for_runs_in_flight_and_queued", async () => {
  const gates = [];
  const order = [];
  const serial = oneAtATime(async () => {
    order.push("start");
    await new Promise((r) => gates.push(r));
    order.push("end");
  });
  await serial.idle(); // nothing running: at once
  serial();
  serial(); // queued behind it
  let idle = false;
  const waiting = serial.idle().then(() => (idle = true));
  await new Promise((r) => setTimeout(r, 0));
  gates.shift()();
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(idle, false, "the queued run still has to finish");
  gates.shift()();
  await waiting;
  assert.deepEqual(order, ["start", "end", "start", "end"]);
});

// Phase 17 review M8: the server checks a phone's pass again; when it
// disagrees, the phone says so instead of the pass quietly vanishing.
test("server_fail_of_a_phone_pass_adds_notice", async () => {
  const m1 = course("m1", { title: "Shell basics" });
  const { store, run } = setup({
    courses: [m1],
    answers: (changes) => ({ results: changes.map((c) => ({ change_id: c.change_id, status: "recorded", passed: c.change_id !== "b" })) }),
  });
  await run(); // the course is on the phone first
  await store.saveChange(change("a")); // passed on both
  await store.saveChange(change("b", { lesson_key: "l2" })); // the server disagrees
  await store.saveChange(change("c", { phone_passed: false })); // a wrong answer, wrong on both
  const r = await run();
  assert.equal(r.waiting, 0);
  const notices = await store.notices();
  assert.deepEqual(notices.map((n) => n.text), [
    "Shell basics, Lesson l2: the server checked your answer again and it didn't pass. Open the lesson to try again.",
  ]);
  // Sent again (a lost reply, a duplicate): still one notice.
  await store.saveChange(change("b", { lesson_key: "l2" }));
  await run();
  assert.equal((await store.notices()).length, 1);
});

// Phase 17 review M10: an answer the server recorded as passed stays
// passed on the phone when the rest of the sync (the course refresh)
// fails, rather than flickering back to not done until the next sync.
test("settled_pass_kept_when_the_refresh_fails", async () => {
  const m1 = course("m1");
  const { store, api, run } = setup({
    courses: [m1],
    answers: (changes) => ({ results: changes.map((c) => ({ change_id: c.change_id, status: "recorded", passed: c.phone_passed })) }),
  });
  await run();
  assert.equal((await store.course("m1")).lessons[0].done, false);
  await store.saveChange(change("a")); // l1, passed on the phone and the server
  await store.saveChange(change("b", { lesson_key: "l2", phone_passed: false }));
  api.offlineCourses = async () => {
    throw Object.assign(new Error("request failed (502)"), { status: 502 });
  };
  const r = await run();
  assert.equal(r.ok, false);
  assert.equal(r.waiting, 0, "both answers settled");
  const kept = await store.course("m1");
  assert.deepEqual(kept.lessons.map((l) => [l.key, l.done]), [["l1", true], ["l2", false]]);
});

// PR #62 review: the first reply was lost, so the resend comes back
// "duplicate" carrying the outcome stored the first time. It still shows
// the server's fail (M8) and keeps the pass when the refresh fails (M10).
test("duplicate_reply_with_its_outcome_still_notices_and_keeps", async () => {
  const m1 = course("m1", { title: "Shell basics" });
  const { store, api, run } = setup({
    courses: [m1],
    answers: (changes) => ({ results: changes.map((c) => ({ change_id: c.change_id, status: "duplicate", passed: c.change_id === "a" })) }),
  });
  await run();
  await store.saveChange(change("a")); // l1: passed on both
  await store.saveChange(change("b", { lesson_key: "l2" })); // l2: the server failed it
  api.offlineCourses = async () => {
    throw Object.assign(new Error("request failed (502)"), { status: 502 });
  };
  const r = await run();
  assert.equal(r.waiting, 0);
  assert.deepEqual((await store.notices()).map((n) => n.text), [
    "Shell basics, Lesson l2: the server checked your answer again and it didn't pass. Open the lesson to try again.",
  ]);
  const kept = await store.course("m1");
  assert.deepEqual(kept.lessons.map((l) => [l.key, l.done]), [["l1", true], ["l2", false]]);
});
