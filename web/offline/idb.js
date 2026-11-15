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

function open(name) {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(name, 1);
    req.onupgradeneeded = () => {
      const db = req.result;
      db.createObjectStore("changes", { keyPath: "change_id" }).createIndex("seq", "seq");
      db.createObjectStore("courses", { keyPath: "id" });
      db.createObjectStore("notices", { keyPath: "id" });
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
    req.onblocked = () => reject(new Error("IndexedDB is blocked"));
  });
}

/** Opens the backend for one user id. Asks the browser once not to evict
 * this storage (guarded: not every browser has navigator.storage). */
export async function openIdb(userId) {
  const db = await open(dbName(userId));
  try {
    if (typeof navigator !== "undefined" && navigator.storage && navigator.storage.persist) {
      await navigator.storage.persist();
    }
  } catch { /* a refusal is fine; it only makes eviction possible */ }

  /** Runs `work(stores)` in one transaction; resolves with `work`'s
   * return value after the commit. */
  function tx(names, mode, work) {
    return new Promise((resolve, reject) => {
      let out;
      let t;
      try {
        t = db.transaction(names, mode);
        const stores = {};
        for (const n of names) stores[n] = t.objectStore(n);
        t.oncomplete = () => resolve(out);
        t.onerror = () => reject(t.error);
        t.onabort = () => reject(t.error || new Error("IndexedDB transaction aborted"));
        out = work(stores, t);
      } catch (e) {
        try { t?.abort(); } catch { /* already finished */ }
        reject(e);
      }
    });
  }
  const result = (req) => new Promise((resolve) => { req.onsuccess = () => resolve(req.result); });

  return {
    putChange(change) {
      return tx(["changes"], "readwrite", ({ changes }) => {
        const got = changes.get(change.change_id);
        got.onsuccess = () => {
          if (got.result) {
            changes.put({ ...got.result, change });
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
  };
}
