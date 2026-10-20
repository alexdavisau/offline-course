// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Event test mode's pure rules (Plan 2d.1): who may delete, what the
// confirm says, and what the member's screens show for a test event.
import { test } from "node:test";
import assert from "node:assert/strict";
import { deleteAllowed, deleteCopy } from "../../web/views/facilitator_console.js";
import { isTest, TEST_LABEL } from "../../web/views/facilitator_events.js";
import { barModel } from "../../web/views/event_bar.js";
import { landingState, TEST_ENDED } from "../../web/views/event_entry.js";
import { hiddenForTest, TEST_HIDDEN } from "../../web/views/event_leaderboard.js";

const status = (event, more = {}) => ({
  event: { id: "e1", title: "Rehearsal", module_id: "case-0", state: "revealed", elapsed: 65, duration_min: 20, team_mode: "assigned", test: true, ...event },
  team: { id: "t1", name: "Table 1", members: ["Ann"] },
  tables: [],
  can_choose_team: false,
  leaderboard_visible: false,
  ...more,
});

test("only a test event in draft or closed can be deleted", () => {
  for (const state of ["draft", "closed"]) {
    assert.equal(deleteAllowed(true, state), true, state);
    assert.equal(deleteAllowed(false, state), false, `a real event, ${state}`);
  }
  for (const state of ["lobby", "running", "paused", "revealed", undefined]) assert.equal(deleteAllowed(true, state), false, state);
});

test("the delete confirm names what goes and what stays", () => {
  const closed = deleteCopy({ tables: 3, state: "closed" });
  assert.equal(closed.title, "Delete this test event?");
  assert.match(closed.body, /3 tables/);
  assert.match(closed.body, /final leaderboard/);
  assert.match(closed.body, /own practice is kept/);
  assert.match(closed.body, /can't be undone/);
  assert.equal(closed.button, "Delete test event");
  const draft = deleteCopy({ tables: 1, state: "draft" });
  assert.equal(draft.body, "Deletes the event, its 1 table and its list of people. People's own practice is kept. This can't be undone.");
  assert.doesNotMatch(draft.body, /leaderboard/, "nothing was played in a draft");
});

test("a test event is known by its flag, in a detail, a list row or a status", () => {
  assert.equal(isTest({ settings: { test: true } }), true);
  assert.equal(isTest({ test: true }), true);
  assert.equal(isTest({ settings: { test: false } }), false);
  assert.equal(isTest({}), false);
  assert.equal(isTest(null), false);
  assert.equal(TEST_LABEL, "TEST");
});

test("the member bar shows the TEST badge and never a score", () => {
  // Even if a score were sent, the bar shows it only when the board is visible.
  const m = barModel(status({}, { score: 900, rank: 1 }));
  assert.equal(m.test, true);
  assert.equal(m.score, null);
  assert.equal(m.leaderboard, null);
  assert.equal(barModel(status({ test: false })).test, false);
});

test("a closed test event's landing has no leaderboard", () => {
  const s = landingState(status({ state: "closed" }, { notice: "This event ended." }), "e1", null);
  assert.deepEqual(s, { kind: "ended", title: "Rehearsal", leaderboard: false, text: TEST_ENDED });
  assert.equal(TEST_ENDED, "This test event has finished. Results stay hidden for a test event.");
});

test("the projector hides a test event's board from a member", () => {
  assert.equal(TEST_HIDDEN, "Test event — results hidden");
  assert.equal(hiddenForTest(status({}), "e1"), true);
  assert.equal(hiddenForTest(status({}), "e2"), false, "another event of theirs");
  assert.equal(hiddenForTest(status({ test: false }), "e1"), false);
  assert.equal(hiddenForTest({ event: null }, "e1"), false);
});
