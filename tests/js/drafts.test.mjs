// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Plan 2f Task 1 (R2): one save pipeline per draft. Fake timers and
// promise-controlled `write`/`read`, so every interleaving is chosen here.
import { test } from "node:test";
import assert from "node:assert/strict";
import { draftSaver, SAVE_DELAY_MS } from "../../web/views/drafts.js";

const tick = () => new Promise((r) => setImmediate(r));
const settle = async () => {
  for (let i = 0; i < 5; i++) await tick();
};

/** A saver over a fake screen, fake timers and writes the test answers. */
function rig(over = {}) {
  const timers = new Map();
  let tid = 0;
  const fakeTimers = {
    setTimeout: (fn) => {
      timers.set(++tid, fn);
      return tid;
    },
    clearTimeout: (id) => timers.delete(id),
  };
  const fire = () => {
    const fns = [...timers.values()];
    timers.clear();
    fns.forEach((f) => f());
  };
  const R = { screen: "", writes: [], reads: [], applied: [], reports: [], holds: [], timers };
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
    hold: (v) => R.holds.push(v),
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
  type("mine, more");
  assert.deepEqual(R.holds, ["mine", "mine, more"], "typing updates the kept copy");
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
