// In-memory backend for the phone store (tests; same interface as idb.js).
//
// memoryBackend() is one private store. openMemory(userId) mirrors
// openIdb(userId): the same user id gets the same data, a different user id
// gets a separate one. Set `failWrites = true` to make every write reject
// before it changes anything, as a full phone would.

import { sameBody, conflict } from "./store.js";

const shared = new Map();

export function memoryBackend() {
  const changes = new Map(); // Map keeps first-insert order; set() on an existing key keeps its place
  const courses = new Map();
  const notices = new Map();
  const removed = new Map();
  const backend = {
    failWrites: false,
    _check() {
      if (backend.failWrites) throw new Error("QuotaExceededError");
    },
    async putChange(change) {
      backend._check();
      const old = changes.get(change.change_id);
      if (old) {
        if (!sameBody(old.change, change)) throw conflict(change.change_id);
        return;
      }
      changes.set(change.change_id, { change: structuredClone(change) });
    },
    async changeRecords() {
      return structuredClone([...changes.values()]);
    },
    async settle(removeIds, refused) {
      backend._check();
      for (const id of removeIds) changes.delete(id);
      for (const [id, reason] of Object.entries(refused)) {
        const rec = changes.get(id);
        if (rec) rec.refused = reason;
      }
    },
    async retryRefused() {
      backend._check();
      for (const rec of changes.values()) delete rec.refused;
    },
    async putCourse(bundle) {
      backend._check();
      courses.set(bundle.id, structuredClone(bundle));
    },
    async getCourse(id) {
      return structuredClone(courses.get(id));
    },
    async allCourses() {
      return structuredClone([...courses.values()]);
    },
    async deleteCourse(id) {
      backend._check();
      courses.delete(id);
    },
    async putNotice(n) {
      backend._check();
      notices.set(n.id, structuredClone(n));
    },
    async allNotices() {
      return structuredClone([...notices.values()]);
    },
    async deleteNotice(id) {
      backend._check();
      notices.delete(id);
    },
    async putRemoved(r) {
      backend._check();
      removed.set(r.id, structuredClone(r));
    },
    async allRemoved() {
      return structuredClone([...removed.values()]);
    },
    async deleteRemoved(id) {
      backend._check();
      removed.delete(id);
    },
  };
  return backend;
}

/** The backend for one person, shared by every opener with that user id. */
export function openMemory(userId) {
  const key = String(userId);
  if (!shared.has(key)) shared.set(key, memoryBackend());
  return shared.get(key);
}
