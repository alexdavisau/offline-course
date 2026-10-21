// One save pipeline per draft (the answer boxes, the code editor): Plan 2f
// R2. Pure: the lesson screen gives it the screen, the API and the timers,
// and tests/js/drafts.test.mjs drives every interleaving with fakes.
//
// The rules:
// - One request at a time. A save asked for while one is in flight only
//   marks the draft pending; it goes out, as the newest snapshot, with the
//   in-flight answer's `seq`. So no two saves from a page share a base.
// - `gen` counts edits, so an answer can tell whether typing happened
//   since its snapshot was taken.
// - Reset is a boundary (`epoch`): an answer from before it changes nothing.
// - Within an epoch `seq` never goes back.
// - A conflict answer is resolved by reading what holds the name (see
//   `resolve`): typing made since the snapshot is never overwritten.

/** How long typing rests before the boxes save it. */
export const SAVE_DELAY_MS = 600;

/**
 * A draft's saver. `snapshot()` is the value on screen and `same(a, b)`
 * compares two values; `write(value, baseSeq)` saves, answering
 * `{seq, conflict}`, and `read()` answers `{value, seq}`; `apply(value)`
 * puts a stored value on screen. `report(kind, detail)` tells the page what
 * happened: "saved", "kept-other", "shown-other", "kept-typing" (detail: the
 * name the other version was kept as), "unresolved" (detail: the waiting
 * copy's name), "held" or "error" (detail: the error). `refused(e, value)`
 * is true when the page kept a refused save itself (423 while paused), and
 * `hold(value)` keeps one on this device.
 */
export function draftSaver({ snapshot, same, write, read, apply, report, refused = () => false, hold = () => {}, timers = globalThis, delayMs = SAVE_DELAY_MS }) {
  let seq = null; // the stored seq this draft was read or saved at
  let ready = false; // start() has run: there is a base to save against
  let gen = 0; // edits so far
  let ackGen = 0; // the edits the server has
  let epoch = 0; // Reset boundaries
  let pending = false; // the newest snapshot is still to go
  let nextBase; // a conflict's follow-up save goes at this base, not `seq`
  let flight = null; // the cycle running: a promise of { error } or {}
  let timer = null;
  let holding = null; // null, "paused" (423) or "unresolved" (409)
  let resetting = false; // between beginReset and endReset

  const forward = (s) => {
    if (s !== null && s !== undefined && (seq === null || s > seq)) seq = s;
  };
  const cancelTimer = () => {
    if (timer !== null) timers.clearTimeout(timer);
    timer = null;
  };

  /** Runs `task` after the flight before it; it is the flight meanwhile. */
  const fly = (task) => {
    const before = flight;
    const p = (async () => {
      if (before) await before;
      return (await task()) || {};
    })();
    flight = p;
    p.then((out) => {
      if (flight !== p) return;
      flight = null;
      if (!out.error) kick();
    });
    return p;
  };

  /** Starts sending the pending draft, unless something stops it. */
  const kick = () => {
    if (flight) return flight;
    if (!pending || !ready || holding || resetting) return null;
    return fly(cycle);
  };

  /** Sends the newest snapshot until nothing is pending. */
  async function cycle() {
    while (pending && ready && !holding && !resetting) {
      pending = false;
      cancelTimer();
      const ep = epoch;
      const g = gen;
      const sent = snapshot();
      const base = nextBase !== undefined ? nextBase : seq;
      nextBase = undefined;
      let r;
      try {
        r = await write(sent, base);
      } catch (e) {
        if (ep !== epoch) return {};
        return failed(e, base);
      }
      if (ep !== epoch) return {};
      forward(r && r.seq);
      if (!r || !r.conflict) {
        ackGen = Math.max(ackGen, g);
        report("saved");
        continue;
      }
      const out = await resolve(ep, g, sent, base, r.conflict);
      if (out) return out;
    }
    return {};
  }

  /** A save that didn't land: the draft stays pending, `seq` unchanged. */
  function failed(e, base) {
    pending = true;
    nextBase = base; // a forced conflict save stays forced
    if (e && e.unresolvedConflict) {
      holding = "unresolved";
      cancelTimer();
      hold(snapshot());
      report("unresolved", e.unresolvedConflict);
      return {};
    }
    if (refused(e, snapshot())) {
      holding = "paused";
      cancelTimer();
      report("held");
      return {};
    }
    report("error", e);
    return { error: e };
  }

  /**
   * The save of `sent` (edit `g`, at `base`) was answered with a conflict:
   * read what holds the name now. Null to carry on, else the cycle's end.
   */
  async function resolve(ep, g, sent, base, keptAs) {
    let stored;
    try {
      stored = await read();
    } catch (e) {
      if (ep !== epoch) return {};
      // Who holds the name is unknown: send again at the stale base, so
      // the server's conflict rule decides and keeps both.
      pending = true;
      nextBase = base;
      report("error", e);
      return { error: e };
    }
    if (ep !== epoch) return {};
    forward(stored.seq);
    if (same(stored.value, sent)) {
      // The page's version holds the name; the other is the copy.
      if (gen === g) {
        ackGen = Math.max(ackGen, g);
        report("kept-other", keptAs);
      } else {
        report("kept-typing", keptAs);
        pending = true;
        nextBase = stored.seq ?? seq; // a plain store on top of its own
      }
    } else if (gen === g) {
      // The other version holds the name, and nothing was typed since.
      apply(stored.value);
      ackGen = gen;
      report("shown-other", keptAs);
    } else {
      // The other version holds the name, and there is newer typing: keep
      // the screen and save it at the stale base on purpose, so it goes
      // through the conflict rule. The other version stays; only the
      // page's own superseded copy is replaced (Plan 2f D2).
      report("kept-typing", keptAs);
      pending = true;
      nextBase = base;
    }
    return null;
  }

  const api = {
    /** The draft is loaded at `s`: saves can go. */
    start(s) {
      seq = s ?? null;
      ready = true;
      kick();
    },
    /** An edit: counted, and saved after the delay. */
    edited() {
      gen++;
      if (holding) {
        hold(snapshot());
        return;
      }
      cancelTimer();
      timer = timers.setTimeout(() => {
        timer = null;
        api.save();
      }, delayMs);
    },
    /** An edit that isn't saved by itself (the editor). */
    touched() {
      gen++;
      if (holding) hold(snapshot());
    },
    /** Save the newest snapshot as soon as nothing is in flight. */
    save() {
      if (holding === "unresolved") {
        hold(snapshot()); // waits for the other copy to be used or dismissed
        return;
      }
      holding = null; // play resumed
      cancelTimer();
      pending = true;
      kick();
    },
    /** Resolves once nothing is in flight or pending; rejects if a save failed. */
    async flush() {
      if (timer !== null) {
        cancelTimer();
        if (!holding) pending = true;
      }
      for (;;) {
        const p = flight || kick();
        if (!p) return;
        const out = await p;
        if (out.error) throw out.error;
      }
    },
    /** Reset is starting: nothing from before it is sent or believed. */
    async beginReset() {
      epoch++;
      resetting = true;
      cancelTimer();
      pending = false;
      nextBase = undefined;
      if (flight) await flight;
    },
    /** Reset is done: the draft is at `s` (null for a starter). */
    endReset(s) {
      seq = s ?? null;
      resetting = false;
      pending = false;
      nextBase = undefined;
      ackGen = gen;
      if (holding === "unresolved") holding = null; // Reset dropped the copies
      kick();
    },
    /**
     * A Check saved the draft itself, at `s`. With `conflict`, the Check's
     * `sent` value went through the conflict rule: resolved as a save's is.
     */
    adopt(s, conflict = null, sent = undefined) {
      const base = seq;
      const g = gen;
      const ep = epoch;
      forward(s);
      if (!conflict) return;
      const value = sent === undefined ? snapshot() : sent;
      fly(() => resolve(ep, g, value, base, conflict));
    },
    /** Paused: keep on this device what isn't saved, and send nothing. */
    pauseKeep() {
      const unsaved = timer !== null || pending || gen !== ackGen;
      cancelTimer();
      if (!unsaved || holding === "unresolved") return;
      holding = "paused";
      pending = true;
      hold(snapshot());
      report("held");
    },
    seq: () => seq,
    gen: () => gen,
    busy: () => flight !== null || pending || timer !== null,
    held: () => holding !== null,
  };
  return api;
}
