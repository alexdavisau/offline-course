// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Task 8 fix round 1: in-flight guards, patching the board in place,
// lesson titles and the prize list.
import { test } from "node:test";
import assert from "node:assert/strict";
import { inFlight, cardSignature, membersShape, lessonTitle, awardsOf } from "../../web/views/facilitator_console.js";

test("a guarded action runs once while it is in flight (double tap)", async () => {
  const g = inFlight();
  let calls = 0;
  let release;
  const first = g.run("award", () => new Promise((r) => { calls += 1; release = r; }));
  assert.ok(first instanceof Promise);
  assert.equal(g.busy("award"), true);
  assert.equal(g.run("award", () => { calls += 1; }), null, "the second tap is dropped");
  assert.equal(calls, 1);
  // Another key is independent.
  assert.ok(g.run("seat:u1", async () => {}) instanceof Promise);
  release();
  await first;
  assert.equal(g.busy("award"), false);
  assert.ok(g.run("award", async () => { calls += 1; }) instanceof Promise);
  await Promise.resolve();
  assert.equal(calls, 2);
});

test("a failed action frees its key and reports the error", async () => {
  const g = inFlight();
  const changes = [];
  g.onChange = (key, busy) => changes.push([key, busy]);
  await assert.rejects(g.run("state", async () => { throw new Error("409"); }), /409/);
  assert.equal(g.busy("state"), false);
  assert.deepEqual(changes, [["state", true], ["state", false]]);
  assert.equal(g.any(), false);
});

const row = (over = {}) => ({
  team_id: "t1",
  name: "Red",
  rank: 1,
  total: 100,
  lessons: [{ key: "a", state: "passed", place: 1 }],
  current: "a",
  wrong_on_current: 0,
  last_activity_at: 1000,
  members: [{ user_id: "u1", display_name: "Ann", active: true }],
  ...over,
});

test("a card is rebuilt only when what it shows changed", () => {
  const now = 1030;
  assert.equal(cardSignature(row(), now), cardSignature(row(), now));
  assert.equal(cardSignature(row(), now), cardSignature(row(), now + 20), "still 'just now'");
  assert.notEqual(cardSignature(row(), now), cardSignature(row(), now + 120), "'2 min ago'");
  assert.notEqual(cardSignature(row(), now), cardSignature(row({ total: 150 }), now));
  assert.notEqual(cardSignature(row(), now), cardSignature(row({ members: [{ user_id: "u1", display_name: "Ann", active: false }] }), now));
  assert.notEqual(cardSignature(row(), now), cardSignature(row({ rank: 2 }), now));
});

test("the sheet's people are patched unless who sits where changed", () => {
  const teams = [{ id: "t1", name: "Red" }];
  const a = membersShape(row(), teams);
  assert.equal(a, membersShape(row({ members: [{ user_id: "u1", display_name: "Ann", active: false }] }), teams), "activity alone is a patch");
  assert.notEqual(a, membersShape(row({ members: [] }), teams));
  assert.notEqual(a, membersShape(row(), [...teams, { id: "t2", name: "Blue" }]), "a new table changes the Move picker");
  assert.notEqual(a, membersShape(row(), [{ id: "t1", name: "Rouge" }]));
});

test("lessons show their titles, falling back to the key", () => {
  const titles = { "upstream-no-sql": "Clue 1: Upstream" };
  assert.equal(lessonTitle("upstream-no-sql", titles), "Clue 1: Upstream");
  assert.equal(lessonTitle("odd-key", titles), "odd key");
  assert.equal(lessonTitle("odd_key", null), "odd key");
});

test("a table's prizes come from its leaderboard breakdown", () => {
  const board = {
    rows: [
      { team_id: "t1", breakdown: [{ item: "clue", lesson: "a", points: 100 }, { item: "award", label: "Teamwork", award: 7, points: 50 }] },
      { team_id: "t2", breakdown: [{ item: "award", label: "Other", award: 9, points: -20 }] },
    ],
  };
  assert.deepEqual(awardsOf(board, "t1"), [{ award: 7, label: "Teamwork", points: 50 }]);
  assert.deepEqual(awardsOf(board, "t3"), []);
  assert.deepEqual(awardsOf(null, "t1"), []);
});
