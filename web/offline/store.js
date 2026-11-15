// Phone storage for offline lessons and waiting answers (Plan 17 Task 8;
// PWA design sections 3.5 and 3.6).
//
// The store holds four things for one person: the downloaded course
// bundles, the answers waiting to sync ("changes", exactly as the server's
// POST /api/offline/answers takes them), one-off phone notices, and the
// courses the person took off this phone (Remove from phone), which a
// sync doesn't download again. All
// durability lives in the backend (idb.js on the phone, memory.js in tests):
// a write method resolves only after the backend has committed, and rejects
// if it could not. Nothing here swallows a failure, so a pass is shown only
// after saveChange has resolved.
//
// Backend interface (every method async):
//   putChange(change)           same id + same body: no-op; different body: rejects
//   changeRecords()             [{change, refused?}] oldest first
//   retryRefused()              clear every refused mark
//   settle(removeIds, refused)  one commit: delete ids, mark {id: reason}
//   putCourse(bundle)           replace the bundle with that id, atomically
//   getCourse(id) / allCourses() / deleteCourse(id)
//   putNotice(n) / allNotices() / deleteNotice(id)
//   putRemoved({id, title}) / allRemoved() / deleteRemoved(id)

/** Results that mean the server has dealt with the change for good. */
const FINISHED = new Set(["recorded", "duplicate", "saved_deleted", "discarded"]);

/** change_id is per content: the same id with the same body is the same change. */
export function sameBody(a, b) {
  if (a === b) return true;
  if (typeof a !== "object" || typeof b !== "object" || !a || !b) return false;
  if (Array.isArray(a) !== Array.isArray(b)) return false;
  const ka = Object.keys(a);
  if (ka.length !== Object.keys(b).length) return false;
  return ka.every((k) => Object.hasOwn(b, k) && sameBody(a[k], b[k]));
}

export function conflict(id) {
  return new Error(`Change ${id} is already saved with different content.`);
}

const encoder = new TextEncoder();

export function createStore(backend) {
  return {
    /** Resolves once the change is durably stored; rejects otherwise.
     * change_id is per content: saving the same id with the same body is a
     * no-op; the same id with a different body rejects. */
    async saveChange(change) {
      if (!change || typeof change.change_id !== "string" || !change.change_id) {
        throw new Error("A change needs a change_id.");
      }
      await backend.putChange(change);
    },

    /** Changes still to send, oldest first. Refused ones are not here: the
     * server said no, and resending won't change that (see refused()). */
    async pendingChanges() {
      return (await backend.changeRecords()).filter((r) => !r.refused).map((r) => r.change);
    },

    /** Changes the server refused, with its reason: [{change, reason}]. */
    async refused() {
      return (await backend.changeRecords())
        .filter((r) => r.refused)
        .map((r) => ({ change: r.change, reason: r.refused }));
    },

    /** Puts every refused change back in pendingChanges(), order kept. */
    async retryRefused() {
      await backend.retryRefused();
    },

    /** Applies the server's answers: finished ones are removed; `refused`
     * ones stay, marked with their reason. Anything else stays pending. */
    async markSettled(results) {
      const remove = [];
      const refused = {};
      for (const r of results || []) {
        if (FINISHED.has(r.status)) remove.push(r.change_id);
        else if (r.status === "refused") refused[r.change_id] = r.reason || "refused";
      }
      if (remove.length || Object.keys(refused).length) await backend.settle(remove, refused);
    },

    /** Replaces the stored bundle with the same id in one step; if the write
     * fails the old bundle is still there. */
    async putCourse(bundle) {
      if (!bundle || bundle.id === undefined || bundle.id === null) {
        throw new Error("A course bundle needs an id.");
      }
      await backend.putCourse(bundle);
    },

    async course(id) {
      return (await backend.getCourse(id)) ?? null;
    },

    async courses() {
      return backend.allCourses();
    },

    /** Removes the downloaded course only; waiting changes are never touched. */
    async removeCourse(id) {
      await backend.deleteCourse(id);
    },

    /** Bytes used: the UTF-8 length of each stored bundle's JSON (not
     * IndexedDB's on-disk size, which the browser doesn't report). */
    async usage() {
      const perCourse = {};
      let total = 0;
      for (const b of await backend.allCourses()) {
        const bytes = encoder.encode(JSON.stringify(b)).length;
        perCourse[b.id] = bytes;
        total += bytes;
      }
      return { total, perCourse };
    },

    async notices() {
      return backend.allNotices();
    },

    /** Notices need an id so they can be dismissed; one is made if missing.
     * A notice whose id is already stored is left as it is (the stored one
     * is returned), unless `replace` is set. */
    async addNotice(n, { replace = false } = {}) {
      if (n.id && !replace) {
        const old = (await backend.allNotices()).find((x) => x.id === n.id);
        if (old) return old;
      }
      const notice = n.id ? n : { ...n, id: `n${Date.now()}-${Math.random().toString(36).slice(2, 8)}` };
      await backend.putNotice(notice);
      return notice;
    },

    async dismissNotice(id) {
      await backend.deleteNotice(id);
    },

    /** Courses taken off this phone, [{id, title}]: syncs skip them. */
    async removedCourses() {
      return backend.allRemoved();
    },

    /** Keeps course `id` off this phone until unmarkRemoved (or until the
     * listing says it's finished or drops it). `title` is for Storage. */
    async markRemoved(id, title = null) {
      await backend.putRemoved({ id, title: title || String(id) });
    },

    /** Lets syncs download course `id` again. */
    async unmarkRemoved(id) {
      await backend.deleteRemoved(id);
    },
  };
}
