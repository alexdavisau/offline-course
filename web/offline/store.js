// Phone storage for offline lessons and waiting answers (Plan 17 Task 8;
// PWA design sections 3.5 and 3.6).
//
// The store holds three things for one person: the downloaded course
// bundles, the answers waiting to sync ("changes", exactly as the server's
// POST /api/offline/answers takes them), and one-off phone notices. All
// durability lives in the backend (idb.js on the phone, memory.js in tests):
// a write method resolves only after the backend has committed, and rejects
// if it could not. Nothing here swallows a failure, so a pass is shown only
// after saveChange has resolved.
//
// Backend interface (every method async):
//   putChange(change)           upsert by change_id; a replace keeps its place
//   changeRecords()             [{change, refused?}] oldest first
//   settle(removeIds, refused)  one commit: delete ids, mark {id: reason}
//   putCourse(bundle)           replace the bundle with that id, atomically
//   getCourse(id) / allCourses() / deleteCourse(id)
//   putNotice(n) / allNotices() / deleteNotice(id)

/** Results that mean the server has dealt with the change for good. */
const FINISHED = new Set(["recorded", "duplicate", "saved_deleted", "discarded"]);

const encoder = new TextEncoder();

export function createStore(backend) {
  return {
    /** Resolves once the change is durably stored; rejects otherwise. An
     * existing change_id is replaced, so saving twice is harmless. */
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

    /** Bytes used: the UTF-8 length of each stored bundle's JSON. */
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

    /** Notices need an id so they can be dismissed; one is made if missing. */
    async addNotice(n) {
      const notice = n.id ? n : { ...n, id: `n${Date.now()}-${Math.random().toString(36).slice(2, 8)}` };
      await backend.putNotice(notice);
      return notice;
    },

    async dismissNotice(id) {
      await backend.deleteNotice(id);
    },
  };
}
