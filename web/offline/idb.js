// IndexedDB backend for the phone store (same interface as memory.js; see
// store.js). Kept thin: every method is one transaction, and its promise
// settles on the transaction (oncomplete resolves; onerror or onabort
// rejects), so a quota failure rejects and, being one transaction, leaves
// the earlier data as it was. Storage is per person: each user id has its
// own database, so a second person on the same phone never sees the
// first person's waiting answers. Can't run in Node; the store logic is
// tested through memory.js.

/** The database name for one person. */
export function dbName(userId) {
  return `offline-course-${userId}`;
}

import { sameBody, conflict } from "./store.js";

function open(name) {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(name, 2);
    let gaveUp = false;
    req.onupgradeneeded = (e) => {
      const db = req.result;
      if (e.oldVersion < 1) {
        db.createObjectStore("changes", { keyPath: "change_id" }).createIndex("seq", "seq");
        db.createObjectStore("courses", { keyPath: "id" });
        db.createObjectStore("notices", { keyPath: "id" });
      }
      // Version 2: the courses taken off this phone (Remove from phone).
      if (e.oldVersion < 2) db.createObjectStore("removed", { keyPath: "id" });
    };
    req.onsuccess = () => {
      // After a block we already rejected: don't leave a stray connection.
      if (gaveUp) req.result.close();
      else resolve(req.result);
    };
    req.onerror = () => reject(req.error);
    req.onblocked = () => { gaveUp = true; reject(new Error("IndexedDB is blocked")); };
  });
}

/** Deletes one person's database (`dbName`). Open connections close
 * themselves on the version change (openIdb); if one doesn't, the browser
 * finishes the delete once it does, so a block resolves too. */
export function deleteIdb(name) {
  return new Promise((resolve, reject) => {
    const req = indexedDB.deleteDatabase(name);
    req.onsuccess = () => resolve();
    req.onerror = () => reject(req.error);
    req.onblocked = () => resolve();
  });
}

/** Opens the backend for one user id. Asks the browser once not to evict
 * this storage (guarded: not every browser has navigator.storage). */
export async function openIdb(userId) {
  let db = null; // the cached connection; null once the browser drops it
  async function connect() {
    if (!db) {
      const fresh = await open(dbName(userId));
      fresh.onclose = () => { if (db === fresh) db = null; }; // WebKit drops it when backgrounded
      fresh.onversionchange = () => fresh.close();
      db = fresh;
    }
    return db;
  }
  await connect();
  try {
    // Fire and forget: the answer doesn't change what we do.
    if (typeof navigator !== "undefined" && navigator.storage && navigator.storage.persist) {
      Promise.resolve(navigator.storage.persist()).catch(() => {});
    }
  } catch { /* a refusal is fine; it only makes eviction possible */ }

  /** Runs `work(stores)` in one transaction; resolves with `work`'s
   * return value after the commit. A dropped connection (InvalidStateError
   * when the transaction starts) is reopened and tried once more. */
  async function tx(names, mode, work) {
    let t;
    try {
      t = (await connect()).transaction(names, mode);
    } catch (e) {
      if (e?.name !== "InvalidStateError") throw e;
      db = null;
      t = (await connect()).transaction(names, mode);
    }
    return new Promise((resolve, reject) => {
      let out;
      let failure = null;
      const fail = (e) => { failure = e; try { t.abort(); } catch { /* finished */ } };
      try {
        const stores = {};
        for (const n of names) stores[n] = t.objectStore(n);
        t.oncomplete = () => resolve(out);
        t.onerror = () => reject(t.error);
        t.onabort = () => reject(failure || t.error || new Error("IndexedDB transaction aborted"));
        out = work(stores, fail);
      } catch (e) {
        try { t.abort(); } catch { /* already finished */ }
        reject(e);
      }
    });
  }
  // No onerror here on purpose: a failed request aborts the transaction, which rejects.
  const result = (req) => new Promise((resolve) => { req.onsuccess = () => resolve(req.result); });

  return {
    putChange(change) {
      return tx(["changes"], "readwrite", ({ changes }, fail) => {
        const got = changes.get(change.change_id);
        got.onsuccess = () => {
          if (got.result) {
            // Same id, same body: nothing to do. Different body: refuse.
            if (!sameBody(got.result.change, change)) return fail(conflict(change.change_id));
          } else {
            const last = changes.index("seq").openCursor(null, "prev");
            last.onsuccess = () => {
              const seq = last.result ? last.result.value.seq + 1 : 1;
              changes.put({ change_id: change.change_id, seq, change });
            };
          }
        };
      });
    },
    changeRecords() {
      return tx(["changes"], "readonly", ({ changes }) => {
        const all = changes.index("seq").getAll();
        return result(all).then((rows) => rows.map((r) => ({ change: r.change, ...(r.refused ? { refused: r.refused } : {}) })));
      });
    },
    settle(removeIds, refused) {
      return tx(["changes"], "readwrite", ({ changes }) => {
        for (const id of removeIds) changes.delete(id);
        for (const [id, reason] of Object.entries(refused)) {
          const got = changes.get(id);
          got.onsuccess = () => { if (got.result) changes.put({ ...got.result, refused: reason }); };
        }
      });
    },
    retryRefused() {
      return tx(["changes"], "readwrite", ({ changes }) => {
        const all = changes.getAll();
        all.onsuccess = () => {
          for (const r of all.result) {
            if (r.refused) { const { refused, ...rest } = r; changes.put(rest); }
          }
        };
      });
    },
    putCourse(bundle) {
      // One readwrite transaction: put() replaces the old bundle only when
      // the whole transaction commits.
      return tx(["courses"], "readwrite", ({ courses }) => { courses.put(bundle); });
    },
    getCourse(id) {
      return tx(["courses"], "readonly", ({ courses }) => result(courses.get(id)));
    },
    allCourses() {
      return tx(["courses"], "readonly", ({ courses }) => result(courses.getAll()));
    },
    deleteCourse(id) {
      return tx(["courses"], "readwrite", ({ courses }) => { courses.delete(id); });
    },
    putNotice(n) {
      return tx(["notices"], "readwrite", ({ notices }) => { notices.put(n); });
    },
    allNotices() {
      return tx(["notices"], "readonly", ({ notices }) => result(notices.getAll()));
    },
    deleteNotice(id) {
      return tx(["notices"], "readwrite", ({ notices }) => { notices.delete(id); });
    },
    putRemoved(r) {
      return tx(["removed"], "readwrite", ({ removed }) => { removed.put(r); });
    },
    allRemoved() {
      return tx(["removed"], "readonly", ({ removed }) => result(removed.getAll()));
    },
    deleteRemoved(id) {
      return tx(["removed"], "readwrite", ({ removed }) => { removed.delete(id); });
    },
  };
}
