// "Sync my courses" (Plan 17 Task 9; PWA design sections 3.6, 3.7, 3.8).
//
// syncNow does one sync, in this order:
//   1. sends the waiting answers, oldest first, in batches the server
//      takes, and settles each batch with the server's answer;
//   2. fetches the list of courses this person can take offline;
//   3. downloads each new or changed course, with its images into the
//      service worker's "offline-assets" cache (web/sw.js reads it);
//   4. clears courses that are finished, no longer listed, or replaced by
//      a newer version, and the images no remaining course uses;
//   5. reports the result.
// A lost or failed upload stops the sync with every change kept: the next
// sync sends them again and the server records each once (it dedupes on
// change_id). A 401 means sign in again; nothing is marked refused.
//
// Nothing here deletes a waiting answer: only store.markSettled does,
// for answers the server has confirmed.

/** The images cache web/sw.js serves /module-assets/* from offline. */
export const OFFLINE_ASSETS = "offline-assets";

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

/** Every lesson of the course is passed: all of them are in the bundle
 * (a passed lesson always is: see src/offline/window.rs) and each is done. */
export function isFinished(bundle) {
  const all = Object.keys(bundle.revision_map || {});
  const lessons = bundle.lessons || [];
  return all.length > 0 && lessons.length === all.length && lessons.every((l) => l.done === true);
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
  return (opts = {}) => {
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
}

/**
 * One sync. `manual`: the person pressed Sync my courses, so answers the
 * server refused are sent again first. `caches` and `fetch` default to the
 * browser's. Resolves {ok, courses, lessons, bytes, waiting, problems,
 * signIn}; `ok` is false when anything was left undone.
 */
export async function syncNow({ api, store, now = Date.now, caches = globalThis.caches, fetch = globalThis.fetch, manual = false }) {
  const state = { ok: true, signIn: false, problems: [] };
  if (manual) await store.retryRefused();

  const sent = await sendChanges(api, store, state);
  await addSavedDeletedNotices(store, sent.savedDeleted, now);
  if (sent.carryOn) await refreshCourses({ api, store, caches, fetch }, state);
  return report(store, state);
}

/** Step 1. Stops at the first failed upload, keeping every unsettled change. */
async function sendChanges(api, store, state) {
  const savedDeleted = new Map(); // module_id -> answers saved there
  for (const batch of batches(await store.pendingChanges())) {
    let res;
    try {
      res = await api.offlineAnswers(batch);
    } catch (e) {
      stopped(state, e);
      return { carryOn: false, savedDeleted };
    }
    const results = res && Array.isArray(res.results) ? res.results : null;
    if (!results) {
      stopped(state, null);
      return { carryOn: false, savedDeleted };
    }
    await store.markSettled(results);
    const sentIds = new Map(batch.map((c) => [c.change_id, c]));
    for (const r of results) {
      const c = r.status === "saved_deleted" && sentIds.get(r.change_id);
      if (c) savedDeleted.set(c.module_id, (savedDeleted.get(c.module_id) || 0) + 1);
    }
  }
  return { carryOn: true, savedDeleted };
}

/** A request that failed: a 401 asks for sign-in; anything else is a
 * connection problem. Either way, nothing waiting is touched. */
function stopped(state, e) {
  state.ok = false;
  if (e && e.status === 401) state.signIn = true;
  else state.problems.push("Couldn't reach the server. Your answers are kept on this phone and go next time.");
}

async function addSavedDeletedNotices(store, savedDeleted, now) {
  for (const [moduleId, n] of savedDeleted) {
    const kept = await store.course(moduleId);
    await store.addNotice({ kind: "saved_deleted", module_id: moduleId, at: now(), text: savedDeletedText((kept && kept.title) || moduleId, n) });
  }
}

/** Whether the listing row says the stored bundle is out of date. The
 * listing doesn't carry the window, so its size and lesson count stand in:
 * a new window, or a lesson newly passed, changes the bundle's size. */
function changed(stored, row) {
  return !stored || stored.version !== row.version || !stored.listed || stored.listed.bytes !== row.bytes || stored.listed.lessons !== row.lessons;
}

/** Steps 2 to 4. */
async function refreshCourses({ api, store, caches, fetch }, state) {
  let listing;
  try {
    listing = (await api.offlineCourses()).courses || [];
  } catch (e) {
    stopped(state, e);
    return;
  }
  const assets = caches ? await caches.open(OFFLINE_ASSETS) : null;
  const stored = new Map((await store.courses()).map((b) => [b.id, b]));
  const finished = new Set();
  for (const row of listing) {
    const old = stored.get(row.id);
    if (!changed(old, row)) continue;
    let bundle;
    try {
      bundle = await api.offlineCourse(row.id);
    } catch (e) {
      if (e && e.status === 401) {
        stopped(state, e);
        return;
      }
      state.ok = false;
      state.problems.push(`Couldn't download ${row.title}.`);
      continue;
    }
    bundle = { ...bundle, listed: { bytes: row.bytes, lessons: row.lessons } };
    if (isFinished(bundle)) {
      finished.add(row.id);
      continue;
    }
    try {
      // Images first: if they don't fit, the old bundle stays as it was.
      if (assets) await fetchAssets(assets, fetch, bundle, old);
      await store.putCourse(bundle);
    } catch (e) {
      state.ok = false;
      const title = bundle.title || row.title;
      state.problems.push(isQuota(e) ? `Not enough space on this phone for ${title}.` : `Couldn't download ${title}.`);
    }
  }
  // Courses replaced by a newer version are gone already (one bundle per id).
  const listed = new Set(listing.map((r) => r.id));
  for (const b of await store.courses()) {
    if (finished.has(b.id) || !listed.has(b.id)) await store.removeCourse(b.id);
  }
  if (assets) await pruneAssets(assets, await store.courses());
}

/** Puts `bundle`'s images in the cache: the ones it lacks, or all of them
 * for a new version (the same path may hold a different image). */
async function fetchAssets(cache, fetch, bundle, old) {
  const sameVersion = old && old.version === bundle.version;
  for (const path of bundle.assets || []) {
    if (sameVersion && (await cache.match(path))) continue;
    const res = await fetch(path);
    if (!res.ok) throw new Error(`${path}: ${res.status}`);
    await cache.put(path, res);
  }
}

/** Deletes cached images no stored course uses. */
async function pruneAssets(cache, courses) {
  const used = new Set(courses.flatMap((b) => b.assets || []));
  for (const req of await cache.keys()) {
    const path = new URL(req.url).pathname;
    if (path.startsWith(ASSET_PREFIX) && !used.has(path)) await cache.delete(req);
  }
}

/** Step 5. `waiting` counts refused answers too: they are still on the phone. */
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
    lessons: courses.reduce((n, b) => n + (b.lessons || []).length, 0),
    bytes: courses.reduce((n, b) => n + ((b.listed && b.listed.bytes) || 0), 0),
    waiting: pending.length + refused.length,
    problems: state.problems,
    signIn: state.signIn,
  };
}
