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
// - A save that fails, or takes longer than SAVE_TIMEOUT_MS, keeps the
//   newest snapshot pending and on the device (`hold`), and is tried again
//   after a growing pause (RETRY_MS).

/** How long typing rests before the boxes save it. */
export const SAVE_DELAY_MS = 600;

/** How long a small save or a conflict read may take before it counts as failed. */
export const SAVE_TIMEOUT_MS = 20_000;

/** A slow link's upload rate, for a large save's extra time (bytes a second). */
export const SLOW_BYTES_PER_S = 4_096;

/** The longest any save may take, however large. */
export const MAX_SAVE_TIMEOUT_MS = 120_000;

/**
 * How long a save of `bytes` may take: SAVE_TIMEOUT_MS, plus whole seconds
 * for the bytes at SLOW_BYTES_PER_S, at most MAX_SAVE_TIMEOUT_MS. So a
 * 256 KB file on a slow uplink can still finish (Plan 2f N5).
 */
export function saveTimeoutMs(bytes = 0) {
  return Math.min(MAX_SAVE_TIMEOUT_MS, SAVE_TIMEOUT_MS + Math.floor(bytes / SLOW_BYTES_PER_S) * 1000);
}

/** The pauses before a failed save is tried again; the last one repeats. */
export const RETRY_MS = [2_000, 5_000, 10_000, 30_000];

/** The error a save that took too long fails with. */
export const TIMED_OUT = "Saving took too long, so it stopped";

/** How many of the page's own recent snapshots it recognises as its own. */
const OWN_HISTORY = 8;

/**
 * A draft's saver. `snapshot()` is the value on screen and `same(a, b)`
 * compares two values; `write(value, baseSeq)` saves, answering
 * `{seq, conflict}`, and `read()` answers `{value, seq}`; `apply(value)`
 * puts a stored value on screen. `report(kind, detail)` tells the page what
 * happened: "saved", "kept-other", "shown-other", "kept-typing" (detail: the
 * name the other version was kept as), "unresolved" (detail: the waiting
 * copy's name), "held", or "error" (detail: the error; the snapshot was held
 * and a retry is due). `refused(e, value, base)` is true when the page kept
 * a refused save itself (423 while paused), and `hold(value, base)` keeps
 * one on this device with the seq it was based on.
 */
export function draftSaver({
  snapshot,
  same,
  write,
  read,
  apply,
  report,
  refused = () => false,
  hold = () => {},
  waiting = async () => null, // the name of a `.conflict` copy waiting for this draft, or null
  timers = globalThis,
  delayMs = SAVE_DELAY_MS,
  timeoutMs = saveTimeoutMs, // a number, or bytes -> ms
  retryMs = RETRY_MS,
  // False for a draft that is saved by something else (a Check), never as
  // it is typed: edits not yet sent are kept on a pause but are only sent
  // when the saver itself owes a save (a conflict's follow-up, a retry).
  autosave = true,
}) {
  let seq = null; // the stored seq this draft was read or saved at
  let ready = false; // start() has run: there is a base to save against
  let gen = 0; // edits so far
  let ackGen = 0; // the edits the server has
  let epoch = 0; // Reset boundaries
  let pending = false; // the newest snapshot is still to go
  let nextBase; // a conflict's follow-up save goes at this base, not `seq`
  let flight = null; // the cycle running: a promise of { error } or {}
  let timer = null; // the typing debounce
  let retryTimer = null; // a failed save's next try
  let failures = 0; // failed tries in a row
  let recheck = false; // a save failed without an answer: it may have landed
  let holding = null; // null, "paused" (423) or "unresolved" (409)
  let resetting = null; // between beginReset and endReset: what to restore if it fails
  let ignored = null; // a write answered after a reset started
  let discarded = false; // the person chose another version: nothing more is sent
  const own = []; // the page's recent snapshots

  const forward = (s) => {
    if (s !== null && s !== undefined && (seq === null || s > seq)) seq = s;
  };
  const cancelTimer = () => {
    if (timer !== null) timers.clearTimeout(timer);
    timer = null;
  };
  const cancelRetry = () => {
    if (retryTimer !== null) timers.clearTimeout(retryTimer);
    retryTimer = null;
  };
  let sendingAt; // the base of the write (or its conflict's read) in flight, while it is
  let resolvingAt; // the stale base of a conflict whose read is out, while it is
  /**
   * The base the next save goes at. While a boundary is open (a Reset, a
   * Use it), the one it would restore: its captured forced base, else the
   * base of a write in flight or answered during it, else `seq`. So a
   * draft held meanwhile (a pause, Ctrl-S, typing while unresolved) is
   * kept at that base, never a newer one (N9). With no boundary open,
   * while a conflict's read is out, the conflict's stale base: who holds
   * the name isn't known yet, so a draft held meanwhile goes through the
   * conflict rule (N15).
   */
  const base = () => {
    if (resetting) {
      if (resetting.nextBase !== undefined) return resetting.nextBase;
      if (ignored) return ignored.r && !ignored.r.conflict ? (ignored.r.seq ?? ignored.at) : ignored.at;
      if (sendingAt !== undefined) return sendingAt;
      return seq;
    }
    if (nextBase !== undefined) return nextBase;
    if (resolvingAt !== undefined) return resolvingAt;
    // A write in flight goes at its own base, which is `seq` for a plain
    // save and the stale base for a forced one (Task 2 M2).
    return sendingAt !== undefined ? sendingAt : seq;
  };
  const isOwn = (v) => own.some((x) => same(x, v));
  /** Calls a page callback; one that throws doesn't stop the pipeline. */
  const safely = (fn) => {
    try {
      return fn();
    } catch (e) {
      console.error(e);
      return undefined;
    }
  };

  /** How long a request carrying `value` may take. */
  const limit = (value) => {
    if (typeof timeoutMs === "number") return timeoutMs;
    let bytes = 0;
    try {
      bytes = new TextEncoder().encode(JSON.stringify(value ?? "")).length;
    } catch {
      // Not serialisable: the floor.
    }
    return timeoutMs(bytes);
  };

  /** `p`, or a failure after `ms` (its later answer is dropped). */
  const bounded = (p, ms = limit("")) =>
    new Promise((resolve, reject) => {
      const t = timers.setTimeout(() => reject(Object.assign(new Error(TIMED_OUT), { status: 0, timedOut: true })), ms);
      Promise.resolve(p).then(
        (v) => {
          timers.clearTimeout(t);
          resolve(v);
        },
        (e) => {
          timers.clearTimeout(t);
          reject(e);
        },
      );
    });

  /** Runs `task` after the flight before it; it is the flight meanwhile. */
  const fly = (task) => {
    const before = flight;
    const p = (async () => {
      if (before) await before;
      return (await task()) || {};
    })().catch((e) => {
      // A page callback threw (snapshot, apply, report): release the
      // pipeline, keep the draft pending, and say so.
      pending = true;
      safely(() => report("error", e));
      return { error: e };
    });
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
    if (!pending || !ready || holding || resetting || discarded) return null;
    return fly(cycle);
  };

  /** Sends the newest snapshot until nothing is pending. */
  async function cycle() {
    while (pending && ready && !holding && !resetting && !discarded) {
      pending = false;
      cancelTimer();
      cancelRetry();
      const ep = epoch;
      // The last save failed with no answer (no connection, a timeout), so
      // it may have landed: if the name holds one of the page's own
      // snapshots, go on from its seq, not as a conflict with itself (N3).
      if (recheck) {
        recheck = false;
        try {
          const st = await bounded(read());
          if (ep !== epoch) return {};
          if (isOwn(st.value)) {
            forward(st.seq);
            nextBase = st.seq ?? null;
            // It landed after another device's save, which is now the copy:
            // say so and offer it, not a silent "Saved" (N7).
            let copy = null;
            try {
              copy = await bounded(waiting());
            } catch {
              // Unknown: the lesson lists it when next opened.
            }
            if (ep !== epoch) return {};
            if (copy) report("kept-typing", copy);
          }
        } catch (e) {
          if (ep !== epoch) return {};
          return failed(e, base());
        }
      }
      const g = gen;
      const sent = snapshot();
      const at = base();
      nextBase = undefined;
      own.push(sent);
      if (own.length > OWN_HISTORY) own.shift();
      let r;
      sendingAt = at;
      try {
        r = await bounded(write(sent, at), limit(sent));
      } catch (e) {
        sendingAt = undefined;
        if (ep !== epoch) {
          ignored = { ep, g, sent, at, r: null };
          return {};
        }
        return failed(e, at);
      }
      sendingAt = undefined;
      if (ep !== epoch) {
        ignored = { ep, g, sent, at, r };
        return {};
      }
      failures = 0;
      forward(r && r.seq);
      if (!r || !r.conflict) {
        ackGen = Math.max(ackGen, g);
        report("saved");
        // Paused while it was out: what was kept then went at its base;
        // keep the newest typing again at the base now known (Task 2 M2).
        if (holding === "paused" && pending) hold(snapshot(), base());
        continue;
      }
      const out = await resolve(ep, g, sent, at, r.conflict);
      if (out) return out;
    }
    return {};
  }

  /** A save that didn't land: the draft stays pending, `seq` unchanged. */
  function failed(e, at) {
    pending = true;
    nextBase = at; // a forced conflict save stays forced
    if (e && e.unresolvedConflict) {
      holding = "unresolved";
      cancelTimer();
      hold(snapshot(), at);
      report("unresolved", e.unresolvedConflict);
      // When the name holds the page's own earlier save, the kept draft can
      // go at its seq once the copy is dismissed, without a needless
      // conflict of the page with itself.
      const ep = epoch;
      fly(async () => {
        try {
          const st = await bounded(read());
          if (ep === epoch && holding === "unresolved" && isOwn(st.value)) {
            forward(st.seq);
            nextBase = st.seq ?? null;
            hold(snapshot(), nextBase);
          }
        } catch {
          // Unknown: the stale base stays, and the conflict rule decides.
        }
      });
      return {};
    }
    if (refused(e, snapshot(), at)) {
      holding = "paused";
      cancelTimer();
      report("held");
      return {};
    }
    // Kept on the device until it lands, and tried again after a pause
    // when trying again can help (no connection, a timeout, a busy or
    // failing server); a refusal (a 401, a 413) isn't repeated.
    hold(snapshot(), at);
    report("error", e);
    const status = e && e.status;
    if (!(status === undefined || status === 0 || status === 429 || status >= 500)) return { error: e };
    if (status === undefined || status === 0) recheck = true;
    const wait = retryMs[Math.min(failures, retryMs.length - 1)];
    failures++;
    cancelRetry();
    retryTimer = timers.setTimeout(() => {
      retryTimer = null;
      if (holding || discarded) return;
      pending = true;
      kick();
    }, wait);
    return { error: e };
  }

  /**
   * The save of `sent` (edit `g`, at `at`) was answered with a conflict:
   * read what holds the name now. Null to carry on, else the cycle's end.
   */
  async function resolve(ep, g, sent, at, keptAs) {
    const answered = seq; // the conflict answer's seq, already taken
    /**
     * A boundary opened while the read was out: keep the conflict as a
     * late answer, so a refused Reset or a failed Use it resolves it
     * again, and `base()` meanwhile is the stale `at` (N14).
     */
    const late = () => {
      if (resetting && !ignored) ignored = { ep, g, sent, at, r: { seq: answered, conflict: keptAs } };
      return {};
    };
    let stored;
    sendingAt = at; // what a hold during the read goes at
    resolvingAt = at;
    try {
      stored = await bounded(read());
    } catch (e) {
      resolvingAt = undefined;
      if (ep !== epoch) return late();
      // Who holds the name is unknown: send again at the stale base, so
      // the server's conflict rule decides and keeps both.
      return failed(e, at);
    } finally {
      sendingAt = undefined;
    }
    resolvingAt = undefined;
    if (ep !== epoch) return late();
    forward(stored.seq);
    if (same(stored.value, sent) || (gen !== g && isOwn(stored.value))) {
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
      nextBase = at;
    }
    // Paused during the read: what was kept then went at the stale base;
    // keep it again at the base now known (N15).
    if (holding === "paused" && pending) hold(snapshot(), base());
    return null;
  }

  const api = {
    /**
     * The draft is loaded at `s`: saves can go. With `firstBase`, the first
     * save goes at that base instead (a kept draft from an older visit), so
     * a newer stored version goes through the conflict rule.
     */
    start(s, firstBase) {
      seq = s ?? null;
      if (firstBase !== undefined) nextBase = firstBase;
      ready = true;
      kick();
    },
    /** An edit: counted, and saved after the delay. */
    edited() {
      gen++;
      if (discarded) return;
      if (holding) {
        hold(snapshot(), base());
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
      if (holding && !discarded) hold(snapshot(), base());
    },
    /** Save the newest snapshot as soon as nothing is in flight. */
    save() {
      if (discarded) return;
      if (holding === "unresolved") {
        hold(snapshot(), base()); // waits for the other copy to be used or dismissed
        return;
      }
      // Without autosave, only a save the saver owes goes (a pending or
      // retried one), never typing not yet checked (Task 2 M1).
      const owed = pending || retryTimer !== null;
      holding = null; // play resumed
      cancelTimer();
      cancelRetry();
      if (autosave || owed) pending = true;
      kick();
    },
    /** Resolves once nothing is in flight or pending; rejects if a save failed. */
    async flush() {
      if (timer !== null || retryTimer !== null) {
        cancelTimer();
        cancelRetry();
        if (!holding && !discarded) pending = true;
      }
      for (;;) {
        const p = flight || kick();
        if (!p) return;
        const out = await p;
        if (out.error) throw out.error;
      }
    },
    /** Reset is starting: nothing from before it is sent or believed. */
    /**
     * Opens the boundary; true when it did. One is open at a time: a second
     * call while one is open does nothing and answers false, so the first
     * one's capture stays (N6), and only its opener may end or cancel it.
     */
    async beginReset() {
      if (resetting) {
        if (flight) await flight;
        return false;
      }
      epoch++;
      resetting = { pending: pending || timer !== null || retryTimer !== null, nextBase, before: seq };
      ignored = null;
      cancelTimer();
      cancelRetry();
      pending = false;
      nextBase = undefined;
      if (flight) await flight;
      return true;
    },
    /** Whether a boundary (a Reset or a Use it) is open. */
    bounding: () => resetting !== null,
    /** Reset is done: the draft is at `s` (null for a starter). */
    endReset(s) {
      seq = s ?? null;
      resetting = null;
      ignored = null;
      pending = false;
      nextBase = undefined;
      ackGen = gen;
      failures = 0;
      recheck = false;
      own.length = 0;
      if (holding === "unresolved") holding = null; // Reset dropped the copies
      kick();
    },
    /**
     * Reset was refused: what is on screen is still the draft. The write
     * answered during the boundary counts after all, and anything not yet
     * saved goes out at the right base.
     */
    async cancelReset() {
      const was = resetting;
      const late = ignored;
      resetting = null;
      ignored = null;
      if (!was) return;
      if (was.nextBase !== undefined) nextBase = was.nextBase;
      // A save that failed during the boundary goes again at its own base.
      else if (late && !late.r) nextBase = late.at;
      if (late && late.r) {
        forward(late.r.seq);
        if (!late.r.conflict) ackGen = Math.max(ackGen, late.g);
        else {
          await fly(() => resolve(epoch, late.g, late.sent, late.at, late.r.conflict));
          return;
        }
      }
      if (was.pending || (autosave && gen !== ackGen)) {
        pending = true;
        kick();
      }
    },
    /**
     * The person chose another version (Use it): stop for good, so nothing
     * typed before it is sent after it. Waits for a save in flight.
     */
    async discard() {
      discarded = true;
      epoch++;
      cancelTimer();
      cancelRetry();
      pending = false;
      nextBase = undefined;
      holding = null;
      if (flight) await flight;
    },
    /**
     * The page is left. While a boundary is open (a Use it or Reset still
     * running), typing not yet sent is kept on this device first, at the
     * base the boundary would restore: if the choice fails, it comes back
     * on return; if it succeeds, the choice drops it (N12). Then `discard`.
     */
    async leave() {
      if (resetting && !discarded && (resetting.pending || gen !== ackGen)) hold(snapshot(), base());
      await api.discard();
    },
    /**
     * A Check saved the draft itself, at `s`. With `conflict`, the Check's
     * `sent` value went through the conflict rule: resolved as a save's is.
     */
    adopt(s, conflict = null, sent = undefined) {
      // The Check was sent at base() (N2): its save stands for the pending
      // one, so a forced or retry base is used up.
      const at = base();
      const g = gen;
      const ep = epoch;
      nextBase = undefined;
      recheck = false;
      forward(s);
      // The Check stored `sent` (the screen is read-only meanwhile): its
      // edits are acknowledged, so a pause doesn't keep it again as
      // unsaved, nor a resume send it (Task 2 I1).
      if (!conflict && !discarded) ackGen = Math.max(ackGen, g);
      if (!conflict || discarded) return;
      const value = sent === undefined ? snapshot() : sent;
      fly(() => resolve(ep, g, value, at, conflict));
    },
    /** Paused: keep on this device what isn't saved, and send nothing. */
    pauseKeep() {
      const unsaved = timer !== null || pending || gen !== ackGen;
      const owed = pending || retryTimer !== null;
      cancelTimer();
      cancelRetry();
      if (!unsaved || holding === "unresolved" || discarded) return;
      holding = "paused";
      if (autosave || owed) pending = true;
      hold(snapshot(), base());
      report("held");
    },
    seq: () => seq,
    gen: () => gen,
    /** The base the next save goes at (kept with a held draft, and sent by a Check). */
    base,
    /** A save is in flight, pending, failed or waiting on the debounce. */
    busy: () => !discarded && (flight !== null || pending || timer !== null || retryTimer !== null),
    /** Edits the server doesn't have yet. */
    dirty: () => !discarded && gen !== ackGen,
    held: () => holding !== null,
  };
  return api;
}
