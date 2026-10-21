// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Task 10 fix-ups from the Task 8 and Task 9 reviews: the console clock
// once play is over, moving people at once, prize cancels kept across
// redraws and refused after the close, and one paste-add at a time.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  consoleClockText,
  prizeCancelAllowed,
  voidErrorText,
  openConfirm,
  rebuildPeopleNow,
} from "../../web/views/facilitator_console.js";
import { singleFlight } from "../../web/views/facilitator_roster.js";

test("the console clock says Revealed, then Ended, never a frozen time left", () => {
  assert.equal(consoleClockText("running", 65, 1135), "18:55 left");
  assert.equal(consoleClockText("paused", 65, null), "1:05 elapsed");
  assert.equal(consoleClockText("revealed", 65, 1135), "Revealed");
  assert.equal(consoleClockText("closed", 65, 1135), "Ended");
  assert.equal(consoleClockText("closed", 65, null), "Ended");
});

test("prizes can be cancelled until the close, and the close's 409 reads plainly", () => {
  for (const s of ["running", "paused", "revealed"]) assert.equal(prizeCancelAllowed(s), true, s);
  assert.equal(prizeCancelAllowed("closed"), false);
  const closed = Object.assign(new Error("Awards can't change once the event is closed: its final board is kept"), { status: 409 });
  assert.equal(voidErrorText(closed), "This event has closed");
  const again = Object.assign(new Error("That award is already voided"), { status: 409 });
  assert.equal(voidErrorText(again), "That award is already voided");
  assert.equal(voidErrorText(Object.assign(new Error("Network down"), { status: 0 })), "Network down");
});

test("an open cancel confirm survives a redraw while its prize stands", () => {
  const awards = [{ award: 7, label: "Tidy", points: 50 }, { award: 9, label: "Fast", points: 20 }];
  assert.equal(openConfirm(9, awards), 9);
  assert.equal(openConfirm(9, [{ award: 7 }]), null, "cancelled elsewhere: closes");
  assert.equal(openConfirm(null, awards), null);
  assert.equal(openConfirm(undefined, awards), null);
});

test("people move at once after the sheet's own move, else when focus leaves", () => {
  assert.equal(rebuildPeopleNow({ shapeChanged: false, focusInside: false, justActed: true }), false);
  assert.equal(rebuildPeopleNow({ shapeChanged: true, focusInside: false, justActed: false }), true);
  assert.equal(rebuildPeopleNow({ shapeChanged: true, focusInside: true, justActed: false }), false, "someone else's change waits for focus to leave");
  assert.equal(rebuildPeopleNow({ shapeChanged: true, focusInside: true, justActed: true }), true, "a settled move shows at once");
});

test("a double submit of the paste-add sends one request", async () => {
  let calls = 0;
  let release;
  const add = singleFlight(() => new Promise((r) => { calls += 1; release = r; }));
  const first = add();
  assert.ok(first instanceof Promise);
  assert.equal(add(), null, "the second submit is dropped");
  assert.equal(calls, 1);
  release();
  await first;
  const third = add();
  assert.ok(third instanceof Promise, "free again once the first settles");
  release();
  await third;
  assert.equal(calls, 2);
  // A failure frees it too.
  const failing = singleFlight(async () => { throw new Error("409"); });
  await assert.rejects(failing(), /409/);
  await assert.rejects(failing(), /409/);
});

test("prizes and renames follow the state while the sheet is open", async () => {
  const { awardsOpen, renameOpen } = await import("../../web/views/facilitator_console.js");
  assert.deepEqual(["lobby", "running", "paused", "revealed", "closed"].map(awardsOpen), [false, true, true, true, false]);
  assert.deepEqual(["lobby", "running", "paused", "revealed", "closed"].map(renameOpen), [true, true, true, false, false]);
});
