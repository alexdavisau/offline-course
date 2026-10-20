// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// The member (table) screens' pure rules (Plan 2d Task 9).
import { test } from "node:test";
import assert from "node:assert/strict";
import { barModel, overlayText, eventHome, liveEvent, rankText, pollMs, statusKey, MEMBER_POLL_MS, IDLE_POLL_MS } from "../../web/views/event_bar.js";
import { landingState, joinLabel, seatedText, eventLinkOf, rememberEventLink, takeEventLink, NOT_ON_LIST, WAIT_TO_BE_SEATED, LOBBY_LINE } from "../../web/views/event_entry.js";
import { hintButtonState, countOnly, accusationText, retryDelayMs, otherVersion } from "../../web/views/lesson.js";

const status = (event, more = {}) => ({
  event: { id: "e1", title: "Case night", module_id: "case-0", state: "running", elapsed: 65, duration_min: 20, team_mode: "assigned", ...event },
  team: { id: "t1", name: "Table 1", members: ["Ann", "Bob"] },
  tables: [],
  can_choose_team: false,
  leaderboard_visible: false,
  ...more,
});

test("the landing says where a member stands", () => {
  assert.deepEqual(landingState({ event: null }, "e1", null), { kind: "not-member", text: NOT_ON_LIST });
  assert.equal(NOT_ON_LIST, "You're not on this event's list. Ask the facilitator to add you.");
  // Another event of theirs is not this one.
  assert.equal(landingState(status({ id: "e2" }), "e1", null).kind, "not-member");

  const seated = landingState(status({ state: "lobby" }), "e1", "t9");
  assert.equal(seated.kind, "seated");
  assert.equal(seated.text, "You're at Table 1.");
  assert.equal(seated.lobby, true, "the lobby line shows");
  assert.equal(LOBBY_LINE, "The facilitator will start the case shortly.");
  assert.equal(seated.canChange, false, "an assigned event never offers a change");

  const waiting = landingState(status({ state: "lobby" }, { team: null }), "e1", "t1");
  assert.deepEqual(waiting, { kind: "waiting", text: WAIT_TO_BE_SEATED });
  assert.equal(WAIT_TO_BE_SEATED, "The facilitator will seat you shortly.");
});

test("self-select: the scanned card's table is preselected; a seat wins over the card", () => {
  const tables = [{ id: "t1", name: "Table 1" }, { id: "t3", name: "Table 3" }];
  const lobby = (team, more = {}) => status({ state: "lobby", team_mode: "self_select" }, { team, tables, can_choose_team: true, ...more });
  const pick = landingState(lobby(null), "e1", "t3");
  assert.equal(pick.kind, "pick");
  assert.equal(pick.selected, "t3");
  assert.deepEqual(pick.tables, tables);
  // A card for a table that isn't there selects nothing.
  assert.equal(landingState(lobby(null), "e1", "nope").selected, null);

  const seated = landingState(lobby({ id: "t1", name: "Table 1", members: [] }), "e1", "t3");
  assert.equal(seated.kind, "seated");
  assert.equal(seated.text, "You're at Table 1.");
  assert.equal(seated.canChange, true, "Change table until play starts");
  // Changing: the picker opens on the current table, not the card's.
  const changing = landingState(lobby({ id: "t1", name: "Table 1", members: [] }), "e1", "t3", true);
  assert.equal(changing.kind, "pick");
  assert.equal(changing.selected, "t1");

  // After Start: no change, and an unseated member waits for the facilitator.
  const started = status({ state: "running", team_mode: "self_select" }, { tables, can_choose_team: false });
  assert.equal(landingState(started, "e1", "t3", true).canChange, false);
  assert.equal(landingState({ ...started, team: null }, "e1", "t3").kind, "waiting");

  assert.equal(joinLabel(tables, "t3"), "Join Table 3");
  assert.equal(joinLabel(tables, null), "Join a table");
  assert.equal(seatedText({ name: "Table 3" }), "You're at Table 3.");
});

test("a closed event: the leaderboard from the reveal, 'This event ended.' when aborted", () => {
  const done = landingState(status({ state: "closed" }, { leaderboard_visible: true }), "e1", null);
  assert.equal(done.kind, "ended");
  assert.equal(done.leaderboard, true);
  const aborted = landingState(status({ state: "closed" }, { notice: "This event ended." }), "e1", null);
  assert.equal(aborted.leaderboard, false);
  assert.equal(aborted.text, "This event ended.");
});

test("the event bar: title, table, state, clock; score and rank once visible", () => {
  assert.equal(barModel({ event: null }), null);
  assert.equal(barModel(status({ state: "closed" })), null, "only a live event has a bar");
  const bar = barModel(status({}));
  assert.equal(bar.title, "Case night");
  assert.equal(bar.table, "Table 1");
  assert.equal(bar.state, "Running");
  assert.equal(bar.clock, "18:55 left");
  assert.equal(bar.score, null);
  assert.equal(bar.leaderboard, null);
  assert.equal(barModel(status({ duration_min: null })).clock, "1:05 elapsed");
  assert.equal(barModel(status({ state: "lobby" })).clock, null, "no clock before the start");
  assert.equal(barModel(status({}, { team: null })).table, "No table yet");

  const shown = barModel(status({ state: "revealed" }, { leaderboard_visible: true, score: 340, rank: 2 }));
  assert.equal(shown.score, "340 points · 2nd");
  assert.equal(shown.leaderboard, "#/event/leaderboard/e1");
  assert.deepEqual([1, 2, 3, 4, 11, 12, 13, 21, 22, 101].map(rankText), ["1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "101st"]);
});

test("the pause overlay shows only while paused", () => {
  assert.equal(overlayText(status({ state: "paused" })), "Paused by the facilitator");
  for (const s of ["lobby", "running", "revealed", "closed"]) assert.equal(overlayText(status({ state: s })), null, s);
  assert.equal(overlayText(null), null);
});

test("a member's home: the landing until seated and started, then the module", () => {
  assert.equal(eventHome(status({})), "#/m/case-0");
  assert.equal(eventHome(status({ state: "lobby" })), "#/event/e1");
  assert.equal(eventHome(status({}, { team: null })), "#/event/e1");
  assert.equal(liveEvent(status({ state: "closed" })), null);
  assert.equal(liveEvent(status({ state: "paused" })).id, "e1");
});

test("polls: fast in a live event or on an event page, slow otherwise, backing off on failure", () => {
  assert.equal(pollMs(status({}), false, 0), MEMBER_POLL_MS);
  assert.ok(MEMBER_POLL_MS <= 3000, "the overlay must show within 5 s");
  assert.equal(pollMs({ event: null }, true, 0), MEMBER_POLL_MS);
  assert.equal(pollMs({ event: null }, false, 0), IDLE_POLL_MS);
  assert.equal(pollMs(status({}), false, 3), 15000);
  // The clock alone doesn't count as a change.
  assert.equal(statusKey(status({ elapsed: 1 })), statusKey(status({ elapsed: 99 })));
  assert.notEqual(statusKey(status({})), statusKey(status({ state: "paused" })));
});

test("the event link is remembered for an invite, for a day", () => {
  assert.equal(eventLinkOf("#/event/e1"), "#/event/e1");
  assert.equal(eventLinkOf("#/event/e1/t/t3"), "#/event/e1/t/t3");
  for (const h of ["#/", "#/event/leaderboard/e1", "#/event/e1/x/t3", "#/l/a/b"]) assert.equal(eventLinkOf(h), null, h);
  const store = new Map();
  const storage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v), removeItem: (k) => store.delete(k) };
  rememberEventLink(storage, "#/event/e1/t/t3", 1000);
  assert.equal(takeEventLink(storage, 2000), "#/event/e1/t/t3");
  assert.equal(takeEventLink(storage, 2000), null, "taken once");
  rememberEventLink(storage, "#/event/e1", 0);
  assert.equal(takeEventLink(storage, 25 * 3600 * 1000), null, "stale after a day");
  // Storage that throws (private mode) is no link, never an error.
  const broken = { getItem: () => { throw new Error("no"); }, setItem: () => { throw new Error("no"); }, removeItem: () => {} };
  rememberEventLink(broken, "#/event/e1", 0);
  assert.equal(takeEventLink(broken, 0), null);
});

test("the hint button: disabled with the count until it opens", () => {
  assert.equal(hintButtonState({ exists: false, unlocked: false, wrong: 0, unlocks_after: 2 }), null);
  assert.deepEqual(hintButtonState({ exists: true, unlocked: false, wrong: 1, unlocks_after: 2 }), { label: "Hint opens after 2 wrong answers (1 so far)", disabled: true });
  assert.deepEqual(hintButtonState({ exists: true, unlocked: false, wrong: 0, unlocks_after: 1 }), { label: "Hint opens after 1 wrong answer (0 so far)", disabled: true });
  assert.deepEqual(hintButtonState({ exists: true, unlocked: true, wrong: 2, unlocks_after: 2 }), { label: "Show hint", disabled: false });
});

test("an accusation says only how many are right", () => {
  const out = { passed: false, right: 4, of: 6, optional_met: 0 };
  assert.equal(countOnly(out), true);
  assert.equal(accusationText(out), "4 of 6 right.");
  assert.equal(countOnly({ passed: false, failures: ["x"], criteria: [] }), false);
  assert.equal(countOnly({ passed: false, failures: [] }), false);
});

test("a busy check waits as long as the server says, within bounds", () => {
  assert.equal(retryDelayMs({ retryAfter: 3 }), 3000);
  assert.equal(retryDelayMs({ retryAfter: 0 }), 2000);
  assert.equal(retryDelayMs({}), 2000);
  assert.equal(retryDelayMs({ retryAfter: 600 }), 30000);
});

test("a member's other copy is a teammate's, not another device's", () => {
  assert.equal(otherVersion(true), "a teammate's");
  assert.equal(otherVersion(false), "another device's");
});
