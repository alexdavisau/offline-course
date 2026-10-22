// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Plan 2f Task 1 (R2): one save pipeline per draft. Fake timers and
// promise-controlled `write`/`read`, so every interleaving is chosen here.
import { test } from "node:test";
import assert from "node:assert/strict";
import { draftSaver, SAVE_DELAY_MS, SAVE_TIMEOUT_MS, RETRY_MS, TIMED_OUT, saveTimeoutMs, SLOW_BYTES_PER_S, MAX_SAVE_TIMEOUT_MS } from "../../web/views/drafts.js";

const tick = () => new Promise((r) => setImmediate(r));
const settle = async () => {
  for (let i = 0; i < 5; i++) await tick();
};

/** A saver over a fake screen, fake timers and writes the test answers. */
function rig(over = {}) {
  const timers = new Map();
  let tid = 0;
  const fakeTimers = {
    setTimeout: (fn, ms) => {
      timers.set(++tid, { fn, ms });
      return tid;
    },
    clearTimeout: (id) => timers.delete(id),
  };
  // Fires the timers of one delay (the typing debounce by default), so a
  // save's timeout or retry only runs when a test asks for it.
  const fire = (ms = 600) => {
    const due = [...timers].filter(([, t]) => t.ms === ms);
    for (const [id] of due) timers.delete(id);
    due.forEach(([, t]) => t.fn());
  };
  const R = { screen: "", writes: [], reads: [], applied: [], reports: [], holds: [], holdBases: [], timers };
  const write = (value, baseSeq) =>
    new Promise((resolve, reject) => R.writes.push({ value, baseSeq, resolve, reject }));
  const read = () => new Promise((resolve, reject) => R.reads.push({ resolve, reject }));
  const s = draftSaver({
    snapshot: () => R.screen,
    same: (a, b) => a === b,
    write,
    read,
    apply: (v) => {
      R.applied.push(v);
      R.screen = v;
    },
    report: (kind, detail) => R.reports.push([kind, detail]),
    refused: (e) => e.status === 423,
    hold: (v, b) => {
      R.holds.push(v);
      R.holdBases.push(b);
    },
    timers: fakeTimers,
    ...over,
  });
  const type = (v) => {
    R.screen = v;
    s.edited();
  };
  return { s, R, fire, type };
}

test("the save delay is 600 ms", () => assert.equal(SAVE_DELAY_MS, 600));

test("two saves before the first answer send one request, then one with the first answer's seq", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  s.save();
  type("B");
  s.save();
  await settle();
  assert.equal(R.writes.length, 1, "never two requests in flight");
  assert.equal(R.writes[0].value, "A");
  assert.equal(R.writes[0].baseSeq, 10);
  R.writes[0].resolve({ seq: 11 });
  await settle();
  assert.equal(R.writes.length, 2);
  assert.equal(R.writes[1].value, "B", "the newest snapshot");
  assert.equal(R.writes[1].baseSeq, 11, "sent at the first answer's seq");
  R.writes[1].resolve({ seq: 12 });
  await settle();
  assert.equal(s.seq(), 12);
  assert.equal(R.writes.length, 2, "nothing more to send");
  assert.equal(s.busy(), false);
});

test("out-of-order answers never move seq backwards", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  s.save();
  await settle();
  // A Check's own draft save landed meanwhile, at 12.
  s.adopt(12);
  assert.equal(s.seq(), 12);
  R.writes[0].resolve({ seq: 11 }); // the late autosave answer
  await settle();
  assert.equal(s.seq(), 12, "a late 11 leaves 12");
  s.adopt(9);
  assert.equal(s.seq(), 12, "adopt never goes back either");
});

test("typing after the snapshot survives a conflict and is sent next", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  s.save();
  type("B");
  s.save();
  await settle();
  R.writes[0].resolve({ seq: 11 });
  await settle();
  // B is in flight; C is typed after its snapshot.
  type("C");
  R.writes[1].resolve({ seq: 12, conflict: "answers.toml.conflict" });
  await settle();
  R.reads[0].resolve({ value: "B", seq: 12 }); // B holds the name
  await settle();
  assert.equal(R.screen, "C", "C stays on screen");
  assert.deepEqual(R.applied, [], "apply isn't called");
  assert.equal(R.writes.length, 3, "C is sent next");
  assert.equal(R.writes[2].value, "C");
  assert.equal(R.writes[2].baseSeq, 12, "the page's version holds the name: a plain store");
  assert.deepEqual(R.reports.at(-1), ["kept-typing", "answers.toml.conflict"]);
});

test("a conflict with no typing since shows the stored version", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("mine");
  s.save();
  await settle();
  R.writes[0].resolve({ seq: 12, conflict: "answers.toml.conflict" });
  await settle();
  R.reads[0].resolve({ value: "theirs", seq: 12 });
  await settle();
  assert.deepEqual(R.applied, ["theirs"]);
  assert.deepEqual(R.reports.at(-1), ["shown-other", "answers.toml.conflict"]);
  assert.equal(s.seq(), 12);
  assert.equal(R.writes.length, 1, "nothing more is sent");
});

test("a conflict whose stored version is the page's own reports kept-other", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("mine");
  s.save();
  await settle();
  R.writes[0].resolve({ seq: 12, conflict: "answers.toml.conflict" });
  await settle();
  R.reads[0].resolve({ value: "mine", seq: 12 });
  await settle();
  assert.deepEqual(R.applied, []);
  assert.deepEqual(R.reports.at(-1), ["kept-other", "answers.toml.conflict"]);
  assert.equal(R.writes.length, 1);
});

test("forced_conflict_replaces_only_the_pages_own_copy", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("mine");
  s.save();
  await settle();
  type("mine, and more"); // typed while the save was in flight
  R.writes[0].resolve({ seq: 12, conflict: "answers.toml.conflict" });
  await settle();
  R.reads[0].resolve({ value: "theirs", seq: 12 }); // theirs holds the name
  await settle();
  assert.equal(R.screen, "mine, and more", "the screen is kept");
  assert.deepEqual(R.applied, []);
  assert.deepEqual(R.reports.at(-1), ["kept-typing", "answers.toml.conflict"]);
  assert.equal(R.writes.length, 2);
  assert.equal(R.writes[1].value, "mine, and more");
  assert.equal(R.writes[1].baseSeq, 10, "the stale sentBase, so the server's conflict rule keeps theirs");
  assert.equal(s.seq(), 12, "seq itself still moved forward");
});

test("flush waits for the write in flight and the pending snapshot", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  s.save();
  type("B");
  s.save();
  let done = false;
  const f = s.flush().then(() => (done = true));
  await settle();
  assert.equal(done, false, "A is in flight");
  R.writes[0].resolve({ seq: 11 });
  await settle();
  assert.equal(done, false, "B is in flight now");
  R.writes[1].resolve({ seq: 12 });
  await f;
  assert.equal(done, true);
  assert.equal(s.seq(), 12);
  assert.equal(s.busy(), false);
});

test("flush sends typing still waiting on the debounce, once", async () => {
  const { s, R, type, fire } = rig();
  s.start(10);
  type("A");
  assert.equal(R.writes.length, 0, "debounced");
  const f = s.flush();
  await settle();
  assert.equal(R.writes.length, 1);
  R.writes[0].resolve({ seq: 11 });
  await f;
  fire(); // the cancelled debounce never sends again
  await settle();
  assert.equal(R.writes.length, 1);
});

test("the debounce sends the newest snapshot after the delay", async () => {
  const { s, R, type, fire } = rig();
  s.start(10);
  type("A");
  type("AB");
  assert.equal(R.timers.size, 1, "one timer, re-armed");
  fire();
  await settle();
  assert.equal(R.writes.length, 1);
  assert.equal(R.writes[0].value, "AB");
});

test("nothing is sent before start; start sends what was asked for", async () => {
  const { s, R, type } = rig();
  type("early");
  s.save();
  await settle();
  assert.equal(R.writes.length, 0, "loading: nothing to save against yet");
  s.start(7);
  await settle();
  assert.equal(R.writes.length, 1);
  assert.equal(R.writes[0].baseSeq, 7);
});

test("reset is a boundary", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  s.save();
  type("B");
  s.save(); // pending behind A
  await settle();
  let reset = false;
  const b = s.beginReset().then(() => (reset = true));
  await settle();
  assert.equal(reset, false, "beginReset waits for the write in flight");
  R.writes[0].resolve({ seq: 11, conflict: "answers.toml.conflict" }); // a late answer
  await b;
  assert.equal(s.seq(), 10, "the late answer changes nothing");
  assert.equal(R.reads.length, 0, "and starts no conflict read");
  s.endReset(null);
  assert.equal(s.seq(), null, "a starter has no seq");
  await settle();
  assert.equal(R.writes.length, 1, "the pending pre-reset draft is never sent");
  // The pipeline works after the reset.
  type("fresh");
  s.save();
  await settle();
  assert.equal(R.writes.length, 2);
  assert.equal(R.writes[1].value, "fresh");
  assert.equal(R.writes[1].baseSeq, null);
});

test("a conflict read that lands after a reset changes nothing", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  s.save();
  await settle();
  R.writes[0].resolve({ seq: 12, conflict: "x.conflict" });
  await settle();
  const b = s.beginReset();
  R.reads[0].resolve({ value: "theirs", seq: 12 });
  await b;
  s.endReset(13);
  await settle();
  assert.deepEqual(R.applied, [], "the stale read isn't applied");
  assert.equal(s.seq(), 13);
});

test("a 423 while paused holds the newest snapshot; save after resume sends it once", async () => {
  const { s, R, type, fire } = rig();
  s.start(10);
  type("A");
  s.save();
  await settle();
  type("AB"); // typed while the refused save was in flight
  const e = Object.assign(new Error("paused"), { status: 423 });
  R.writes[0].reject(e);
  await settle();
  assert.equal(s.held(), true);
  assert.deepEqual(R.reports.at(-1), ["held", undefined]);
  type("ABC"); // typing while held is kept, not sent
  fire();
  await settle();
  assert.equal(R.writes.length, 1, "nothing is sent while held");
  assert.equal(R.holds.at(-1), "ABC");
  // Play resumed.
  s.save();
  await settle();
  assert.equal(s.held(), false);
  assert.equal(R.writes.length, 2);
  assert.equal(R.writes[1].value, "ABC");
  assert.equal(R.writes[1].baseSeq, 10);
  R.writes[1].resolve({ seq: 11 });
  await settle();
  assert.equal(R.writes.length, 2, "sent once");
  assert.deepEqual(R.reports.at(-1), ["saved", undefined]);
});

test("pauseKeep keeps typing that isn't saved and stops the debounce", async () => {
  const { s, R, type, fire } = rig();
  s.start(10);
  type("A");
  s.pauseKeep();
  assert.equal(s.held(), true);
  assert.deepEqual(R.holds, ["A"]);
  fire();
  await settle();
  assert.equal(R.writes.length, 0);
  s.save();
  await settle();
  assert.equal(R.writes.length, 1, "resume saves it");
});

test("pauseKeep with everything saved keeps nothing", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  s.save();
  await settle();
  R.writes[0].resolve({ seq: 11 });
  await settle();
  s.pauseKeep();
  assert.equal(s.held(), false);
  assert.deepEqual(R.holds, []);
});

test("a 409 unresolved holds the typing and sends nothing until reload", async () => {
  const { s, R, type, fire } = rig();
  s.start(10);
  type("mine");
  s.save();
  await settle();
  const e = Object.assign(new Error("waiting"), { status: 409, unresolvedConflict: "answers.toml.conflict" });
  R.writes[0].reject(e);
  await settle();
  assert.equal(s.held(), true);
  assert.deepEqual(R.reports.at(-1), ["unresolved", "answers.toml.conflict"]);
  assert.deepEqual(R.holds, ["mine"]);
  assert.deepEqual(R.holdBases, [10], "kept with the base it was sent at");
  // Another device's version holds the name: the stale base stays.
  R.reads[0].resolve({ value: "theirs", seq: 12 });
  await settle();
  type("mine, more");
  assert.deepEqual(R.holds, ["mine", "mine, more"], "typing updates the kept copy");
  assert.equal(R.holdBases.at(-1), 10);
  fire();
  s.save(); // a change event, Ctrl-S or resume: still nothing
  await s.flush();
  await settle();
  assert.equal(R.writes.length, 1, "nothing is sent until the page reloads");
});

test("a failed save keeps the newest snapshot pending and the seq unchanged", async () => {
  const { s, R, type, fire } = rig();
  s.start(10);
  type("A");
  s.save();
  await settle();
  type("AB");
  R.writes[0].reject(Object.assign(new Error("offline"), { status: 0 }));
  await settle();
  assert.equal(s.seq(), 10, "seq unchanged");
  assert.equal(R.reports.at(-1)[0], "error");
  assert.equal(s.held(), false);
  assert.equal(s.busy(), true, "the draft is still pending");
  const f = s.flush(); // the next flush
  await settle();
  // It failed with no answer, so first it asks who holds the name: not it.
  assert.equal(R.reads.length, 1);
  R.reads[0].resolve({ value: "", seq: 10 });
  await settle();
  assert.equal(R.writes.length, 2, "flush sends it");
  assert.equal(R.writes[1].value, "AB", "the newest snapshot");
  assert.equal(R.writes[1].baseSeq, 10);
  R.writes[1].resolve({ seq: 11 });
  await f;
  fire(); // the debounce "AB" armed was cancelled by the flush
  await settle();
  assert.equal(R.writes.length, 2, "sent once");
  assert.equal(s.seq(), 11);
});

test("flush rejects when the save it waited for failed", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  const f = s.flush();
  await settle();
  R.writes[0].reject(Object.assign(new Error("offline"), { status: 0 }));
  await assert.rejects(f, /offline/);
  assert.equal(R.writes.length, 1, "no retry loop");
});

test("a Check's conflict goes through the same path", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("checked");
  // The Check sent "checked" at 10 and was answered with a conflict.
  s.adopt(12, "answers.toml.conflict", "checked");
  await settle();
  assert.equal(R.reads.length, 1);
  R.reads[0].resolve({ value: "theirs", seq: 12 });
  await settle();
  assert.deepEqual(R.applied, ["theirs"]);
  assert.deepEqual(R.reports.at(-1), ["shown-other", "answers.toml.conflict"]);
  assert.equal(s.seq(), 12);
});

test("touched counts an edit without arming a save", async () => {
  const { s, R } = rig();
  s.start(1);
  const g = s.gen();
  R.screen = "x";
  s.touched();
  assert.equal(s.gen(), g + 1);
  assert.equal(R.timers.size, 0, "the editor has no autosave");
});

// ---- Fix round 1 ----

test("I2: a save that never answers times out, so flush and beginReset don't hang", async () => {
  const { s, R, type, fire } = rig();
  s.start(10);
  type("A");
  const f = s.flush();
  await settle();
  assert.equal(R.writes.length, 1); // never answered
  fire(SAVE_TIMEOUT_MS);
  await assert.rejects(f, (e) => e.timedOut === true && e.status === 0 && e.message === TIMED_OUT);
  assert.equal(s.seq(), 10, "seq unchanged");
  assert.deepEqual(R.holds, ["A"], "kept on the device");
  assert.deepEqual(R.holdBases, [10]);
  assert.equal(R.reports.at(-1)[0], "error");
  // Reset doesn't wait for it either.
  type("AB");
  s.save();
  await settle();
  let reset = false;
  const b = s.beginReset().then(() => (reset = true));
  await settle();
  assert.equal(reset, false);
  fire(SAVE_TIMEOUT_MS);
  await b;
  assert.equal(reset, true);
  // The first request answering late changes nothing.
  R.writes[0].resolve({ seq: 99 });
  await settle();
  s.endReset(13);
  assert.equal(s.seq(), 13);
});

test("M1: a failed save is kept on the device and tried again with a growing pause", async () => {
  const { s, R, type, fire } = rig();
  s.start(10);
  type("A");
  s.save();
  await settle();
  R.writes[0].reject(Object.assign(new Error("offline"), { status: 0 }));
  await settle();
  assert.deepEqual(R.holds, ["A"]);
  assert.deepEqual(R.holdBases, [10]);
  assert.equal(R.writes.length, 1);
  fire(RETRY_MS[0]);
  await settle();
  R.reads[0].resolve({ value: "", seq: 10 }); // the name isn't the page's
  await settle();
  assert.equal(R.writes.length, 2, "tried again");
  R.writes[1].reject(Object.assign(new Error("offline"), { status: 0 }));
  await settle();
  fire(RETRY_MS[0]);
  await settle();
  assert.equal(R.reads.length, 1);
  assert.equal(R.writes.length, 2, "the second pause is longer");
  fire(RETRY_MS[1]);
  await settle();
  R.reads[1].resolve({ value: "", seq: 10 });
  await settle();
  assert.equal(R.writes.length, 3);
  R.writes[2].resolve({ seq: 11 });
  await settle();
  assert.deepEqual(R.reports.at(-1), ["saved", undefined]);
  assert.equal(s.busy(), false);
});

test("I3: a refused reset keeps and sends typing still on screen, at the server's seq", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  s.save();
  await settle();
  type("A more"); // after the snapshot in flight
  const b = s.beginReset();
  R.writes[0].resolve({ seq: 11 }); // answered during the boundary
  await b;
  await s.cancelReset(); // the reset was refused
  await settle();
  assert.equal(s.seq(), 11, "the late answer counts after all");
  assert.equal(R.writes.length, 2, "the typing still on screen is sent");
  assert.equal(R.writes[1].value, "A more");
  assert.equal(R.writes[1].baseSeq, 11, "at the server's seq: no self-conflict");
  R.writes[1].resolve({ seq: 12 });
  await settle();
  assert.deepEqual(R.reports.at(-1), ["saved", undefined]);
  assert.equal(s.busy(), false);
});

test("I3: a refused reset keeps a forced conflict save forced", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("mine");
  s.save();
  await settle();
  type("mine, more");
  R.writes[0].resolve({ seq: 12, conflict: "x.conflict" });
  await settle();
  // Theirs holds the name; the forced save at 10 is in flight now.
  R.reads[0].resolve({ value: "theirs", seq: 12 });
  await settle();
  assert.equal(R.writes[1].baseSeq, 10);
  const b = s.beginReset();
  R.writes[1].reject(Object.assign(new Error("offline"), { status: 0 }));
  await b;
  await s.cancelReset();
  await settle();
  assert.equal(R.writes.length, 3);
  assert.equal(R.writes[2].value, "mine, more");
  assert.equal(R.writes[2].baseSeq, 10, "still at the stale base");
});

test("I1: discard sends nothing typed before it, even from a flush on leaving", async () => {
  const { s, R, type, fire } = rig();
  s.start(10);
  type("A");
  s.save();
  type("AB"); // debounced and pending behind A
  s.save();
  await settle();
  let done = false;
  const d = s.discard().then(() => (done = true));
  await settle();
  assert.equal(done, false, "waits for the write in flight");
  R.writes[0].resolve({ seq: 11, conflict: "x.conflict" });
  await d;
  type("ABC");
  fire();
  s.save();
  await s.flush(); // dispose on the reload
  await settle();
  assert.equal(R.writes.length, 1, "nothing more is ever sent");
  assert.equal(R.reads.length, 0, "and the late conflict isn't resolved");
  assert.equal(s.busy(), false);
});

test("I4: a kept draft from an older visit is saved at its kept base", async () => {
  const { s, R } = rig();
  R.screen = "kept";
  s.start(20, 12); // the server moved on to 20; the draft was kept at 12
  s.save();
  await settle();
  assert.equal(R.writes[0].baseSeq, 12, "through the conflict rule");
  R.writes[0].resolve({ seq: 22 });
  await settle();
  R.screen = "kept, more";
  s.save();
  await settle();
  assert.equal(R.writes[1].baseSeq, 22, "after that, as usual");
});

test("a 409 whose name holds the page's own save keeps the draft at that seq", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("one");
  s.save();
  await settle();
  R.writes[0].resolve({ seq: 11 });
  await settle();
  type("two");
  s.save();
  await settle();
  R.writes[1].reject(Object.assign(new Error("waiting"), { status: 409, unresolvedConflict: "x.conflict" }));
  await settle();
  assert.deepEqual(R.holdBases, [11]);
  R.reads[0].resolve({ value: "one", seq: 13 }); // its own "one", re-stamped
  await settle();
  assert.equal(R.holds.at(-1), "two");
  assert.equal(R.holdBases.at(-1), 13, "no needless conflict once the copy is dismissed");
});

test("M5: a callback that throws releases the saver and says so", async () => {
  let boom = true;
  const { s, R } = rig({
    snapshot: () => {
      if (boom) throw new Error("snapshot broke");
      return "fine";
    },
  });
  s.start(10);
  s.save();
  await assert.rejects(s.flush(), /snapshot broke/);
  assert.equal(R.reports.at(-1)[0], "error");
  assert.equal(R.reports.at(-1)[1].message, "snapshot broke");
  boom = false;
  s.save();
  await settle();
  assert.equal(R.writes.length, 1, "the pipeline still works");
  assert.equal(R.writes[0].value, "fine");
  R.writes[0].resolve({ seq: 11 });
  await settle();
  assert.equal(s.busy(), false);
});

test("M5: an apply that throws in a conflict releases the saver too", async () => {
  const { s, R, type } = rig({
    apply: () => {
      throw new Error("apply broke");
    },
  });
  s.start(10);
  type("mine");
  const f = s.flush();
  await settle();
  R.writes[0].resolve({ seq: 12, conflict: "x.conflict" });
  await settle();
  R.reads[0].resolve({ value: "theirs", seq: 12 });
  await assert.rejects(f, /apply broke/);
  await settle();
  s.save();
  await settle();
  assert.equal(R.writes.length, 2, "not stuck in flight");
});

test("dirty is true until the server has the edits", async () => {
  const { s, R } = rig();
  s.start(1);
  assert.equal(s.dirty(), false);
  R.screen = "x";
  s.touched();
  assert.equal(s.dirty(), true);
  s.save();
  await settle();
  R.writes[0].resolve({ seq: 2 });
  await settle();
  assert.equal(s.dirty(), false);
});

// ---- Fix round 2 ----

/** The reviewer's probe 2: theirs (Y) holds the name at 3, the page's X is the copy, Z pending at the stale base 1. */
async function d2FollowUpFailed() {
  const r = rig();
  const { s, R, type } = r;
  s.start(1);
  type("X");
  s.save();
  await settle();
  type("Z"); // typed during the flight
  R.writes[0].resolve({ seq: 3, conflict: "answers.toml.conflict" });
  await settle();
  R.reads[0].resolve({ value: "Y", seq: 3 });
  await settle();
  assert.equal(R.writes[1].baseSeq, 1, "the deliberate stale base");
  R.writes[1].reject(Object.assign(new Error("net"), { status: 0 }));
  await settle();
  return r;
}

test("N2: after a failed forced save, a Check goes at the stale base, never a plain overwrite", async () => {
  const { s, R } = await d2FollowUpFailed();
  assert.equal(s.seq(), 3);
  assert.equal(s.base(), 1, "what a Check must send (baseSeq)");
  // The boxes' beforeCheck: it asks who holds the name (Y, not its own),
  // tries again at 1, fails again, and the Check goes on.
  const f = s.flush();
  await settle();
  R.reads[1].resolve({ value: "Y", seq: 3 });
  await settle();
  assert.equal(R.writes[2].baseSeq, 1);
  R.writes[2].reject(Object.assign(new Error("net"), { status: 0 }));
  await assert.rejects(f);
  assert.equal(s.base(), 1, "the Check still goes at the stale base");
});

test("N2/N3: a Check's save uses up the forced base, and the next save goes at the Check's seq", async () => {
  const { s, R, type } = await d2FollowUpFailed();
  // The Check sent Z at 1: the server kept Y as the copy and Z holds the name at 4.
  s.adopt(4, "answers.toml.conflict", "Z");
  await settle();
  R.reads.at(-1).resolve({ value: "Z", seq: 4 });
  await settle();
  assert.equal(s.base(), 4);
  const before = R.writes.length - 1; // the pending save went out after the Check's conflict
  type("Z2");
  s.save();
  let next = 5;
  for (let i = 0; i < 4; i++) {
    await settle();
    for (const w of R.writes) if (!w.done) (w.done = true), w.resolve({ seq: next++ });
  }
  await settle();
  const after = R.writes.slice(before);
  assert.ok(after.length >= 1);
  for (const w of after) assert.ok(w.baseSeq >= 4, `not 1: no conflict with itself (${w.baseSeq})`);
  assert.equal(R.writes.at(-1).value, "Z2");
});

test("N3 (probe 1): after a failed save and a Check, the next typing goes at the Check's seq", async () => {
  const { s, R, type } = rig();
  s.start(1);
  type("A");
  s.save();
  await settle();
  R.writes[0].reject(Object.assign(new Error("net"), { status: 0 }));
  await settle();
  s.adopt(2, null, "A"); // the Check saved the boxes at 1 -> 2
  assert.equal(s.base(), 2);
  type("AB");
  s.save();
  await settle();
  assert.equal(R.reads.length, 0, "the Check's answer already told it where the name is");
  assert.equal(R.writes.at(-1).baseSeq, 2);
});

for (const [cause, fail] of [
  ["a timeout", (R, fire) => fire(saveTimeoutMs(JSON.stringify("A").length))],
  ["a network failure", (R) => R.writes[0].reject(Object.assign(new Error("net"), { status: 0 }))],
]) {
  test(`N3: a save that landed despite ${cause} goes on from its seq, without a conflict with itself`, async () => {
    const { s, R, type, fire } = rig();
    s.start(10);
    type("A");
    s.save();
    await settle();
    fail(R, fire); // but the server stored "A" at 11
    await settle();
    type("AB");
    s.save();
    await settle();
    assert.equal(R.reads.length, 1, "it asks who holds the name first");
    R.reads[0].resolve({ value: "A", seq: 11 });
    await settle();
    assert.equal(R.writes.length, 2);
    assert.equal(R.writes[1].value, "AB");
    assert.equal(R.writes[1].baseSeq, 11, "on top of its own save");
    R.writes[1].resolve({ seq: 12 });
    await settle();
    assert.deepEqual(R.reports.at(-1), ["saved", undefined], "no false 'another device' line");
  });
}

test("N3: when the name isn't the page's own, the retry keeps its base", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  s.save();
  await settle();
  R.writes[0].reject(Object.assign(new Error("net"), { status: 0 }));
  await settle();
  s.save();
  await settle();
  R.reads[0].resolve({ value: "theirs", seq: 15 });
  await settle();
  assert.equal(R.writes[1].baseSeq, 10, "the conflict rule decides");
});

test("N5: the save timeout grows with the size, between a floor and a cap", () => {
  assert.equal(saveTimeoutMs(0), SAVE_TIMEOUT_MS);
  assert.equal(saveTimeoutMs(SLOW_BYTES_PER_S - 1), SAVE_TIMEOUT_MS);
  assert.equal(saveTimeoutMs(256 * 1024), SAVE_TIMEOUT_MS + 64_000, "256 KB at 4 KB/s");
  assert.equal(saveTimeoutMs(10 * 1024 * 1024), MAX_SAVE_TIMEOUT_MS);
});

test("N5: a large save isn't cut off at the floor", async () => {
  const { s, R, fire } = rig();
  s.start(10);
  R.screen = "x".repeat(200 * 1024);
  s.save();
  await settle();
  fire(SAVE_TIMEOUT_MS);
  await settle();
  assert.equal(R.reports.length, 0, "still going at 20 s");
  fire(saveTimeoutMs(JSON.stringify(R.screen).length));
  await settle();
  assert.equal(R.reports.at(-1)[1].timedOut, true, "but not for ever");
});

// ---- Fix round 3 ----

test("N6 (the reviewer's probe): a second boundary inside the first keeps the forced base", async () => {
  const { s, R } = await d2FollowUpFailed(); // Y holds the name at 3; Z pending at base 1
  const first = await s.beginReset();
  const second = await s.beginReset();
  await s.cancelReset(); // the first choice failed
  await s.cancelReset(); // the second's cancel finds nothing open
  await settle();
  R.reads.at(-1).resolve({ value: "Y", seq: 3 }); // the recheck: not the page's own
  await settle();
  const after = R.writes.slice(2);
  assert.equal(after.length, 1);
  assert.equal(after[0].value, "Z");
  assert.equal(after[0].baseSeq, 1, "never at 3: Y is never plain-stored over");
  assert.equal(first, true, "the first opens it");
  assert.equal(second, false, "a second one does nothing");
});

test("N6: a write answered during the boundary still counts after a nested call", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("A");
  s.save();
  await settle();
  type("A more");
  const b = s.beginReset();
  R.writes[0].resolve({ seq: 11 });
  await b;
  const nested = await s.beginReset();
  await s.cancelReset();
  await settle();
  assert.equal(s.seq(), 11, "the late answer wasn't dropped by the second call");
  assert.equal(R.writes[1].baseSeq, 11);
  assert.equal(nested, false);
});

test("N7: a late landing that made another device's save the copy is offered, not a silent Saved", async () => {
  const waits = [];
  const { s, R, type } = rig({ waiting: () => (waits.push(1), Promise.resolve("answers.toml.conflict")) });
  s.start(10);
  type("A");
  s.save();
  await settle();
  R.writes[0].reject(Object.assign(new Error("net"), { status: 0 })); // but it landed, after theirs
  await settle();
  type("AB");
  s.save();
  await settle();
  R.reads[0].resolve({ value: "A", seq: 12 }); // the page's own holds the name
  await settle();
  assert.equal(waits.length, 1, "it looks for a waiting copy");
  assert.deepEqual(R.reports.at(-1), ["kept-typing", "answers.toml.conflict"]);
  R.writes[1].resolve({ seq: 13 });
  await settle();
  assert.deepEqual(R.reports.at(-1), ["saved", undefined]);
});

test("N7: no copy waiting, no notice", async () => {
  const { s, R, type } = rig({ waiting: () => Promise.resolve(null) });
  s.start(10);
  type("A");
  s.save();
  await settle();
  R.writes[0].reject(Object.assign(new Error("net"), { status: 0 }));
  await settle();
  s.save();
  await settle();
  R.reads[0].resolve({ value: "A", seq: 11 });
  await settle();
  assert.equal(R.reports.filter(([k]) => k === "kept-typing").length, 0);
});

// ---- Fix round 4 (re-review 3) ----

test("N9: during a boundary, base() is the forced base it would restore, so a pause keeps that one", async () => {
  const { s, R } = await d2FollowUpFailed(); // Y holds the name at 3; Z pending at base 1
  assert.equal(await s.beginReset(), true); // a Use it starts
  assert.equal(s.base(), 1, "not 3: the forced base");
  s.pauseKeep(); // the event pauses during the choice
  assert.equal(R.holdBases.at(-1), 1, "kept at the forced base, so a reload goes through the conflict rule");
  await s.cancelReset();
  assert.equal(s.base(), 1);
});

test("N9: during a boundary, a forced write still in flight lends its base to a hold", async () => {
  const { s, R, type } = rig();
  s.start(1);
  type("X");
  s.save();
  await settle();
  type("Z");
  R.writes[0].resolve({ seq: 3, conflict: "answers.toml.conflict" });
  await settle();
  R.reads[0].resolve({ value: "Y", seq: 3 });
  await settle();
  assert.equal(R.writes[1].baseSeq, 1, "Z in flight at the stale base");
  const b = s.beginReset();
  assert.equal(s.base(), 1, "the in-flight write's base, not seq 3");
  R.writes[1].reject(Object.assign(new Error("net"), { status: 0 }));
  await b;
  assert.equal(s.base(), 1, "the failed write's base");
  s.pauseKeep(); // the event pauses during the choice
  assert.equal(R.holdBases.at(-1), 1);
});

test("N12: leaving during a boundary keeps typing that wasn't sent, at the base it would go at", async () => {
  const { s, R, type } = rig();
  s.start(10);
  type("typed just before Use it"); // in the debounce
  assert.equal(await s.beginReset(), true); // the Use it starts
  await s.leave(); // the page is left
  assert.deepEqual(R.holds.at(-1), "typed just before Use it");
  assert.equal(R.holdBases.at(-1), 10);
  await s.cancelReset(); // the Use it fails later
  await settle();
  assert.equal(R.writes.length, 0, "nothing sent from a page that was left");
});

test("N12: leaving with no boundary open and nothing unsaved keeps nothing", async () => {
  const { s, R } = rig();
  s.start(10);
  await s.leave();
  assert.equal(R.holds.length, 0);
});

// ---- Fix round 5 (re-review 4) ----

/** X sent at 1, Z typed, the answer a conflict at 3 (Y holds the name), and its read out. */
async function conflictReadOut() {
  const r = rig();
  const { s, R, type } = r;
  s.start(1);
  type("X");
  s.save();
  await settle();
  type("Z"); // newer typing
  R.writes[0].resolve({ seq: 3, conflict: "answers.toml.conflict" });
  await settle();
  assert.equal(R.reads.length, 1, "resolve's read is in flight");
  return r;
}

test("N14 (probe F2): a boundary opened during a conflict's read keeps the forced base; a cancel never plain-stores over Y", async () => {
  const { s, R, fire } = await conflictReadOut();
  const b = s.beginReset();
  R.reads[0].resolve({ value: "Y", seq: 3 });
  await b;
  assert.equal(s.base(), 1, "the stale base while the boundary is open");
  const c = s.cancelReset(); // the Reset or Use it failed
  await settle();
  R.reads.at(-1).resolve({ value: "Y", seq: 3 }); // resolved again: still Y
  await c;
  await settle();
  fire();
  await settle();
  const after = R.writes.slice(1).map((w) => [w.value, w.baseSeq]);
  assert.deepEqual(after.filter(([v, b]) => v === "Z" && b === 3), [], "never [Z, 3]");
  assert.deepEqual(after, [["Z", 1]], "Z goes through the conflict rule");
});

test("N14 (probe F): a pause during that boundary keeps the stale base, so a reload is safe too", async () => {
  const { s, R } = await conflictReadOut();
  const b = s.beginReset();
  s.pauseKeep(); // while the read is still out
  assert.equal(R.holdBases.at(-1), 1);
  R.reads[0].resolve({ value: "Y", seq: 3 });
  await b;
  s.pauseKeep();
  assert.equal(R.holdBases.at(-1), 1, "and after it answered");
});

test("N14: a conflict read that fails during the boundary is resolved again after a cancel", async () => {
  const { s, R, fire } = await conflictReadOut();
  const b = s.beginReset();
  R.reads[0].reject(Object.assign(new Error("net"), { status: 0 }));
  await b;
  const c = s.cancelReset();
  await settle();
  R.reads.at(-1).resolve({ value: "Y", seq: 3 });
  await c;
  await settle();
  fire();
  await settle();
  assert.deepEqual(R.writes.slice(1).map((w) => [w.value, w.baseSeq]), [["Z", 1]]);
});

test("N15 (probe G): a pause with no boundary while a conflict's read is out never keeps Z at base 3", async () => {
  const { s, R } = await conflictReadOut();
  s.pauseKeep(); // no boundary open: the event pauses during the read
  assert.equal(s.base(), 1, "the stale base while the read is out");
  R.reads[0].resolve({ value: "Y", seq: 3 }); // Y holds the name
  await settle();
  assert.deepEqual(R.holds, R.holds.map(() => "Z"));
  assert.ok(R.holds.length > 0, "Z is kept");
  assert.deepEqual(R.holdBases.filter((b) => b === 3), [], `never [Z, 3]: ${JSON.stringify(R.holdBases)}`);
  assert.equal(R.holdBases.at(-1), 1, "a reload goes through the conflict rule");
  assert.equal(s.base(), 1);
});

test("N15: typing held while a conflict's read is out keeps the stale base too", async () => {
  const { s, R, type } = await conflictReadOut();
  s.pauseKeep();
  type("Z2"); // held: kept again at base()
  assert.equal(R.holdBases.at(-1), 1);
  R.reads[0].resolve({ value: "Y", seq: 3 });
  await settle();
  assert.deepEqual(R.holdBases.filter((b) => b === 3), []);
});

test("N15: a pause while a Check's conflict read is out (adopt) keeps the stale base", async () => {
  const { s, R, type } = rig();
  s.start(1);
  type("X");
  s.adopt(3, "answer.txt.conflict", "X"); // the Check sent X at 1
  type("Z");
  await settle();
  assert.equal(R.reads.length, 1, "adopt's read is in flight");
  s.pauseKeep();
  assert.equal(R.holdBases.at(-1), 1);
  R.reads[0].resolve({ value: "Y", seq: 3 });
  await settle();
  assert.deepEqual(R.holdBases.filter((b) => b === 3), []);
  assert.equal(s.base(), 1, "the next Check goes through the conflict rule");
  assert.deepEqual(R.writes, [], "paused: nothing is sent");
});

test("N15: when the page's own version holds the name, the paused draft is kept again at the new seq", async () => {
  const { s, R } = await conflictReadOut();
  s.pauseKeep();
  assert.equal(R.holdBases.at(-1), 1);
  R.reads[0].resolve({ value: "X", seq: 3 }); // the page's X holds the name
  await settle();
  assert.equal(R.holdBases.at(-1), 3, "no needless conflict with its own save after a reload");
  assert.equal(R.holds.at(-1), "Z");
});

// ---------- Task 2 fix round 1 ----------

test("I1: a Check that stored the draft with no conflict acknowledges its edits", async () => {
  const { s, R } = rig();
  s.start(20);
  R.screen = "42";
  s.touched(); // a Check's beforeCheck has flushed any debounce
  s.adopt(21, null, "42");
  assert.equal(s.dirty(), false, "the Check stored it");
  s.pauseKeep();
  assert.deepEqual(R.holds, [], "nothing unsaved to keep");
});

test("M1: with autosave off, a cancelled boundary doesn't send unchecked typing", async () => {
  const { s, R } = rig({ autosave: false });
  s.start(20);
  R.screen = "unchecked";
  s.touched();
  assert.equal(await s.beginReset(), true);
  await s.cancelReset();
  await settle();
  assert.deepEqual(R.writes, [], "never saved as typed");
});

test("M1: with autosave off, a pause keeps unchecked typing and resume sends nothing", async () => {
  const { s, R } = rig({ autosave: false });
  s.start(20);
  R.screen = "unchecked";
  s.touched();
  s.pauseKeep();
  assert.deepEqual(R.holds, ["unchecked"]);
  assert.deepEqual(R.holdBases, [20]);
  s.save(); // play resumed
  await settle();
  assert.deepEqual(R.writes, [], "kept until a Check takes it");
  assert.equal(s.held(), false, "play goes on");
  R.screen = "more";
  s.touched();
  assert.deepEqual(R.holds, ["unchecked"], "no longer held after resume");
});

test("M1: with autosave off, a real follow-up save refused while paused still goes on resume", async () => {
  const { s, R } = rig({ autosave: false });
  s.start(1);
  R.screen = "X";
  s.touched();
  s.adopt(3, "answer.txt.conflict", "X");
  R.screen = "Z";
  s.touched();
  await settle();
  R.reads[0].resolve({ value: "Y", seq: 3 }); // D2: Z goes at the stale base 1
  await settle();
  assert.deepEqual(R.writes.map((w) => [w.value, w.baseSeq]), [["Z", 1]]);
  R.writes[0].reject(Object.assign(new Error("paused"), { status: 423 }));
  await settle();
  assert.equal(s.held(), true);
  s.save();
  await settle();
  assert.deepEqual(R.writes.slice(1).map((w) => [w.value, w.baseSeq]), [["Z", 1]], "sent again at its own base");
});

test("M2: a pause while a forced follow-up write is in flight keeps its stale base, then the known one", async () => {
  const { s, R } = await conflictReadOut();
  R.reads[0].resolve({ value: "Y", seq: 3 }); // D2: Z goes out at base 1
  await settle();
  assert.deepEqual(R.writes.slice(1).map((w) => [w.value, w.baseSeq]), [["Z", 1]]);
  assert.equal(s.base(), 1, "the in-flight write's base, not seq 3");
  s.pauseKeep();
  assert.equal(R.holdBases.at(-1), 1, "a reload goes through the conflict rule");
  R.screen = "Z2";
  s.touched();
  assert.equal(R.holdBases.at(-1), 1);
  R.writes[1].resolve({ seq: 4 }); // Z landed
  await settle();
  assert.equal(R.holds.at(-1), "Z2", "the newest typing is still kept");
  assert.equal(R.holdBases.at(-1), 4, "kept again at the base now known");
});
