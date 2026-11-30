// "Sync my courses" (Plan 17 Task 9; PWA design sections 3.6, 3.7, 3.8).
//
// syncNow does one sync, in this order:
//   1. sends the waiting answers, oldest first, in batches the server
//      takes, and settles each batch with the server's answer;
//   2. fetches the list of courses this person can take offline;
//   3. downloads each new or changed course (its version, window or etag
//      differs from the listing row it was stored with), with its images
//      into this person's "offline-assets-<user id>" cache (web/sw.js
//      reads every person's);
//   4. clears courses the listing marks finished (without fetching them),
//      no longer listed, or replaced by a newer version, and the images
//      none of this person's remaining courses uses;
//   5. reports the result.
// A course the person took off this phone (store.markRemoved) is never
// downloaded again; its mark clears once the listing says it's finished
// or no longer lists it.
// `sameUser()` (optional) is asked before every request and before each
// answer is acted on: once it says no (someone else signed in meanwhile),
// the sync stops at once, and nothing more is settled or stored, so one
// person's answers never go with another's session.
// A lost, failed or timed-out upload stops the sync with every change
// kept: the next sync sends them again and the server records each once
// (it dedupes on change_id). A 401 means sign in again; nothing is marked
// refused. Every request has a time limit, so a hung one never stalls
// syncing for good.
//
// Nothing here deletes a waiting answer: only store.markSettled does,
// for answers the server has confirmed.

import { sameBody } from "./store.js";

/** One person's images cache; web/sw.js serves /module-assets/* offline
 * from any cache named with this prefix. */
export const OFFLINE_ASSETS_PREFIX = "offline-assets-";
export const assetCacheName = (userId) => `${OFFLINE_ASSETS_PREFIX}${userId}`;

/** How long each request may take, in milliseconds. */
export const TIMEOUTS = { answers: 30_000, listing: 30_000, bundle: 120_000, image: 60_000 };

// The server's limits, as in src/web/offline.rs (MAX_CHANGES,
// MAX_ANSWERS_BYTES, MAX_GIVEN_BYTES): keep them in step.
export const MAX_CHANGES = 100;
export const MAX_ANSWERS_BYTES = 16 * 1024 * 1024;
export const MAX_GIVEN_BYTES = 16 * 1024;

const ASSET_PREFIX = "/module-assets/";
const encoder = new TextEncoder();
const utf8 = (text) => encoder.encode(text).length;

/** Whether an answer is more than the server takes for one change: the
 * UTF-8 bytes of its text, every box together (the server's Given::bytes). */
export function givenTooBig(given) {
  const parts = Array.isArray(given) ? given : [given];
  return parts.reduce((n, s) => n + utf8(String(s ?? "")), 0) > MAX_GIVEN_BYTES;
}

/** `changes` in order, split so each upload has at most MAX_CHANGES
 * changes and a body (`{"changes":[...]}`) of at most MAX_ANSWERS_BYTES.
 * A single change over the byte limit goes alone (the server says why). */
export function batches(changes) {
  const empty = utf8(JSON.stringify({ changes: [] }));
  const out = [];
  let batch = [];
  let size = empty;
  for (const c of changes) {
    const bytes = utf8(JSON.stringify(c));
    // Each change after the first adds a comma.
    if (batch.length && (batch.length >= MAX_CHANGES || size + 1 + bytes > MAX_ANSWERS_BYTES)) {
      out.push(batch);
      batch = [];
      size = empty;
    }
    size += (batch.length ? 1 : 0) + bytes;
    batch.push(c);
  }
  if (batch.length) out.push(batch);
  return out;
}

const plural = (n, one, many) => `${n} ${n === 1 ? one : many}`;

/** "4 courses, 212 lessons ready offline, 3.1 MB" (MB = 1,000,000 bytes). */
export function reportText(r) {
  return `${plural(r.courses, "course", "courses")}, ${plural(r.lessons, "lesson", "lessons")} ready offline, ${(r.bytes / 1_000_000).toFixed(1)} MB`;
}

/** "3 answers waiting to sync", "1 answer waiting to sync", or "" for none. */
export function waitingText(n) {
  return n > 0 ? `${plural(n, "answer", "answers")} waiting to sync` : "";
}

/** The phone notice for answers the server saved for a deleted course. */
function savedDeletedText(title, n) {
  return n === 1
    ? `${title} was removed from the server; your 1 answer is saved there.`
    : `${title} was removed from the server; your ${n} answers are saved there.`;
}

function isQuota(e) {
  const name = (e && e.name) || "";
  return name === "QuotaExceededError" || name === "NS_ERROR_DOM_QUOTA_REACHED" || /QuotaExceeded/.test((e && e.message) || "");
}

/**
 * Runs `run(opts)` one at a time: a trigger while one runs is folded into
 * one follow-up run after it (all such triggers share it, and it is
 * `manual` if any of them was). Returns each trigger's run's promise.
 */
export function oneAtATime(run) {
  let current = null;
  let next = null;
  let nextOpts = null;
  const start = (opts) => {
    current = (async () => {
      try {
        return await run(opts);
      } finally {
        current = null;
      }
    })();
    return current;
  };
  const trigger = (opts = {}) => {
    if (next) {
      if (opts.manual) nextOpts.manual = true;
      return next;
    }
    if (!current) return start(opts);
    nextOpts = { ...opts };
    next = current
      .catch(() => {})
      .then(() => {
        const o = nextOpts;
        next = null;
        nextOpts = null;
        return start(o);
      });
    return next;
  };
  /** Resolves once nothing runs or waits to run (failures included). */
  trigger.idle = async () => {
    while (next || current) await (next || current).catch(() => {});
  };
  return trigger;
}

/** A request that took longer than allowed: a network failure. */
function timedOut() {
  return Object.assign(new Error("The server took too long to answer."), { status: 0, timedOut: true });
}

/** `start(ms)` (which may abort itself after `ms`), failing with a
 * timeout after `ms` whatever it does. */
async function timed(ms, start) {
  let timer;
  const limit = new Promise((_, reject) => {
    timer = setTimeout(() => reject(timedOut()), ms);
  });
  try {
    return await Promise.race([start(ms), limit]);
  } finally {
    clearTimeout(timer);
  }
}

/** A sync's `sameUser`: true while `userId` is the one signed in
 * (`me()`, /api/me) and no sign-out is under way (`signingOut()`). Once
 * sign-out starts, the sync stops at its next request; the request in
 * flight finishes with the outgoing person's cookie (final review M2). */
export function stillSignedIn(userId, { me, signingOut }) {
  return () => {
    if (signingOut()) return false;
    const who = me();
    return !!who && who.id === userId;
  };
}

/**
 * One sync. `userId` names this person's images cache. `manual`: the
 * person pressed Sync my courses, so answers the server refused are sent
 * again first. `caches` and `fetch` default to the browser's; `timeouts`
 * to TIMEOUTS. `sameUser()`: whether the person this store belongs to is
 * still the one signed in (see the top). Resolves {ok, courses, lessons,
 * bytes, waiting, problems, signIn, otherUser}; `ok` is false when
 * anything was left undone, `otherUser` when the sync stopped because
 * someone else signed in.
 */
// An answer the server holds an outcome for: recorded now, or recorded
// before and resent after a lost reply ("duplicate" carries the outcome
// stored the first time; M8, M10).
const checked = (r) => r.status === "recorded" || r.status === "duplicate";

export async function syncNow({ api, store, userId, now = Date.now, caches = globalThis.caches, fetch = globalThis.fetch, manual = false, timeouts = TIMEOUTS, sameUser = () => true }) {
  const state = { ok: true, signIn: false, otherUser: false, problems: [] };
  const still = () => {
    if (!state.otherUser && !sameUser()) {
      state.otherUser = true;
      state.ok = false;
    }
    return !state.otherUser;
  };
  const deps = { api, store, now, caches, fetch, timeouts, cacheName: assetCacheName(userId), still };
  if (!still()) return report(store, state);
  if (manual) await store.retryRefused();
  if (await sendChanges(deps, state)) await refreshCourses(deps, state);
  return report(store, state);
}

/** Thrown to stop a sync at once when someone else signed in. */
const OTHER_USER = Symbol("another person signed in");

/** Step 1. Stops at the first failed upload, keeping every unsettled
 * change. Each batch is settled, and its notices written, before the
 * next is sent. Resolves whether to carry on. */
async function sendChanges({ api, store, now, timeouts, still }, state) {
  const notices = new Map(); // notice id -> {count, ours}: this sync's saved_deleted notices
  for (const batch of batches(await store.pendingChanges())) {
    if (!still()) return false;
    let res;
    try {
      res = await timed(timeouts.answers, (timeoutMs) => api.offlineAnswers(batch, { timeoutMs }));
    } catch (e) {
      if (!still()) return false;
      stopped(state, e);
      return false;
    }
    // Answered for someone no longer signed in: settle nothing.
    if (!still()) return false;
    const results = res && Array.isArray(res.results) ? res.results : null;
    if (!results) {
      stopped(state, null);
      return false;
    }
    // Only this batch's changes: an id the phone didn't send (one saved
    // meanwhile, or refused and held back) is never settled by this answer.
    const sent = new Map(batch.map((c) => [c.change_id, c]));
    const mine = results.filter((r) => r && sent.has(r.change_id));
    await store.markSettled(mine);
    await savedDeletedNotices(store, now, notices, mine.filter((r) => r.status === "saved_deleted").map((r) => sent.get(r.change_id)));
    await serverFailNotices(store, now, mine.filter((r) => checked(r) && r.passed === false && sent.get(r.change_id).phone_passed).map((r) => sent.get(r.change_id)));
    await keepPasses(store, mine.filter((r) => checked(r) && r.passed === true).map((r) => sent.get(r.change_id)));
  }
  return true;
}

/** Marks the lessons of answers the server recorded as passed done in
 * their stored course (M10). They're no longer waiting, so without this a
 * sync whose course refresh then fails shows them not done until the next
 * one; a refreshed course replaces the mark with the server's own. A
 * failed write only leaves that flicker, so it doesn't stop the sync. */
async function keepPasses(store, changes) {
  const byCourse = new Map();
  for (const c of changes) byCourse.set(c.module_id, [...(byCourse.get(c.module_id) || []), c.lesson_key]);
  for (const [id, keys] of byCourse) {
    const kept = await store.course(id);
    if (!kept || !(kept.lessons || []).some((l) => keys.includes(l.key) && !l.done)) continue;
    const lessons = kept.lessons.map((l) => (keys.includes(l.key) ? { ...l, done: true } : l));
    try {
      await store.putCourse({ ...kept, lessons });
    } catch (e) {
      console.error("A passed lesson couldn't be marked done on this phone:", e);
    }
  }
}

/** One notice per answer the phone passed and the server's own check
 * didn't (M8): the lesson isn't done, and the person should know why. */
async function serverFailNotices(store, now, changes) {
  for (const c of changes) {
    const kept = await store.course(c.module_id);
    const l = kept && (kept.lessons || []).find((x) => x.key === c.lesson_key);
    const where = `${(kept && kept.title) || c.module_id}, ${(l && l.title) || c.lesson_key}`;
    await store.addNotice({ id: `server-fail:${c.change_id}`, kind: "server_fail", module_id: c.module_id, at: now(), text: `${where}: the server checked your answer again and it didn't pass. Open the lesson to try again.` });
  }
}

/** A request that failed: a 401 asks for sign-in; an error status says
 * the server failed, with its number (it was reached); anything else (no
 * answer, a timeout, a reply that can't be read) is a connection problem.
 * `step` is "answers" (sending them) or "courses" (the listing). Either
 * way, nothing waiting is touched. */
function stopped(state, e, step = "answers") {
  state.ok = false;
  const status = e && e.status;
  if (status === 401) state.signIn = true;
  else if (status > 0 && step === "courses") state.problems.push(`The server couldn't send your courses (error ${status}). Try again later.`);
  else if (status > 0) state.problems.push(`The server couldn't take your answers (error ${status}). They're kept on this phone and go next time.`);
  else state.problems.push("Couldn't reach the server. Your answers are kept on this phone and go next time.");
}

/** One notice per course version. A notice already on the phone from an
 * earlier sync is left alone; one this sync wrote counts every batch. */
async function savedDeletedNotices(store, now, notices, changes) {
  const byVersion = new Map();
  for (const c of changes) {
    const id = `saved-deleted:${c.module_id}@${c.module_version}`;
    const v = byVersion.get(id) || { change: c, n: 0 };
    v.n += 1;
    byVersion.set(id, v);
  }
  for (const [id, { change, n }] of byVersion) {
    let seen = notices.get(id);
    if (!seen) {
      const exists = (await store.notices()).some((x) => x.id === id);
      seen = { count: 0, ours: !exists };
      notices.set(id, seen);
    }
    if (!seen.ours) continue;
    seen.count += n;
    const kept = await store.course(change.module_id);
    const title = (kept && kept.title) || change.module_id;
    await store.addNotice(
      { id, kind: "saved_deleted", module_id: change.module_id, module_version: change.module_version, at: now(), text: savedDeletedText(title, seen.count) },
      { replace: true },
    );
  }
}

/** Whether the stored bundle is out of date against its listing row. */
function changed(stored, row) {
  const was = stored && stored.listed;
  return !was || was.version !== row.version || was.etag !== row.etag || !sameBody(was.window, row.window);
}

/** Steps 2 to 4. */
async function refreshCourses({ api, store, caches, fetch, timeouts, cacheName, still }, state) {
  if (!still()) return;
  let listing;
  try {
    listing = (await timed(timeouts.listing, (timeoutMs) => api.offlineCourses({ timeoutMs }))).courses || [];
  } catch (e) {
    if (still()) stopped(state, e, "courses");
    return;
  }
  if (!still()) return;
  // Taken off this phone: not downloaded again. The mark goes once the
  // course is finished or no longer listed (nothing left to keep off).
  const live = new Map(listing.filter((r) => !r.finished).map((r) => [r.id, r]));
  const removed = new Set();
  for (const r of await store.removedCourses()) {
    if (live.has(r.id)) removed.add(r.id);
    else await store.unmarkRemoved(r.id);
  }
  const assets = caches ? await caches.open(cacheName) : null;
  const stored = new Map((await store.courses()).map((b) => [b.id, b]));
  for (const row of listing) {
    const old = stored.get(row.id);
    if (row.finished || removed.has(row.id) || !changed(old, row)) continue;
    if (!still()) return;
    let bundle;
    try {
      bundle = await timed(timeouts.bundle, (timeoutMs) => api.offlineCourse(row.id, { timeoutMs }));
    } catch (e) {
      if (!still()) return;
      if (e && e.status === 401) {
        stopped(state, e);
        return;
      }
      state.ok = false;
      state.problems.push(`Couldn't download ${row.title}.`);
      continue;
    }
    if (!still()) return;
    bundle = { ...bundle, listed: { version: row.version, etag: row.etag, window: row.window, bytes: row.bytes } };
    try {
      // Images first: if they don't fit, the old bundle stays as it was.
      if (assets) await fetchAssets(assets, fetch, timeouts.image, bundle, old, still);
      // Removed from the phone while it downloaded: not put back.
      if ((await store.removedCourses()).some((r) => r.id === row.id)) {
        removed.add(row.id);
        continue;
      }
      await store.putCourse(bundle);
    } catch (e) {
      if (e === OTHER_USER || !still()) return;
      state.ok = false;
      const title = bundle.title || row.title;
      state.problems.push(isQuota(e) ? `Not enough space on this phone for ${title}.` : `Couldn't download ${title}.`);
    }
  }
  if (!still()) return;
  // Courses replaced by a newer version are gone already (one bundle per id).
  const keep = new Set([...live.keys()].filter((id) => !removed.has(id)));
  for (const b of await store.courses()) {
    if (!keep.has(b.id)) await store.removeCourse(b.id);
  }
  if (assets) await pruneAssets(assets, await store.courses());
}

/** Puts `bundle`'s images in the cache: the ones it lacks, or all of them
 * for a new version (the same path may hold a different image). An image
 * the server no longer has (404) is skipped; the lesson shows without it. */
async function fetchAssets(cache, fetch, ms, bundle, old, still = () => true) {
  const sameVersion = old && old.version === bundle.version;
  for (const path of bundle.assets || []) {
    if (sameVersion && (await cache.match(path))) continue;
    if (!still()) throw OTHER_USER;
    const ctl = new AbortController();
    const res = await timed(ms, () => fetch(path, { signal: ctl.signal })).catch((e) => {
      ctl.abort(); // a timed-out fetch stops too
      throw e;
    });
    if (!still()) throw OTHER_USER;
    if (res.status === 404) continue;
    if (!res.ok) throw new Error(`${path}: ${res.status}`);
    await cache.put(path, res);
  }
}

/** Deletes cached images none of this person's stored courses uses. */
async function pruneAssets(cache, courses) {
  const used = new Set(courses.flatMap((b) => b.assets || []));
  for (const req of await cache.keys()) {
    const path = new URL(req.url).pathname;
    if (path.startsWith(ASSET_PREFIX) && !used.has(path)) await cache.delete(req);
  }
}

/** Step 5. `waiting` counts refused answers too: they are still on the
 * phone. `lessons` counts those that can be done offline (with a check
 * spec), not passed computer lessons kept for review. */
async function report(store, state) {
  const courses = await store.courses();
  const pending = await store.pendingChanges();
  const refused = await store.refused();
  const byId = new Map(courses.map((b) => [b.id, b]));
  for (const { change, reason } of refused) {
    const b = byId.get(change.module_id);
    const l = b && (b.lessons || []).find((x) => x.key === change.lesson_key);
    state.problems.push(`${(b && b.title) || change.module_id}, ${(l && l.title) || change.lesson_key}: ${reason}`);
  }
  return {
    ok: state.ok,
    courses: courses.length,
    lessons: courses.reduce((n, b) => n + (b.lessons || []).filter((l) => l.spec != null).length, 0),
    bytes: courses.reduce((n, b) => n + ((b.listed && b.listed.bytes) || 0), 0),
    waiting: pending.length + refused.length,
    problems: state.problems,
    signIn: state.signIn,
    otherUser: state.otherUser,
  };
}
