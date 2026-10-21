// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// The facilitator console's pure rules (Plan 2d Task 8).
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  primaryAction,
  revealAllowed,
  closeAllowed,
  needsConfirm,
  confirmCopy,
  backoffMs,
  POLL_MS,
  clockText,
  tickText,
  mergeLive,
  byRank,
  shortTitle,
} from "../../web/views/facilitator_console.js";
import { cardUrl, cardOrigin, CARD_LINE, NO_PUBLIC_ORIGIN } from "../../web/views/event_cards.js";
import { bonusModeText, chapterNote, tableNames, settingsOpen, listOrder, liveNote } from "../../web/views/facilitator_events.js";
import { pastedUsernames, unseatedText } from "../../web/views/facilitator_roster.js";

test("the one control button follows the state", () => {
  assert.deepEqual(primaryAction("draft"), { label: "Open the lobby", to: "lobby" });
  assert.deepEqual(primaryAction("lobby"), { label: "Start", to: "running" });
  assert.deepEqual(primaryAction("running"), { label: "Pause", to: "paused" });
  assert.deepEqual(primaryAction("paused"), { label: "Resume", to: "running" });
  assert.equal(primaryAction("revealed").to, null);
  assert.equal(primaryAction("closed").to, null);
});

test("reveal only from running or paused; close until closed", () => {
  for (const s of ["draft", "lobby", "revealed", "closed"]) assert.equal(revealAllowed(s), false, s);
  for (const s of ["running", "paused"]) assert.equal(revealAllowed(s), true, s);
  for (const s of ["draft", "lobby", "running", "paused", "revealed"]) assert.equal(closeAllowed(s), true, s);
  assert.equal(closeAllowed("closed"), false);
});

test("reveal and close ask first; nothing else does", () => {
  assert.equal(needsConfirm("revealed"), true);
  assert.equal(needsConfirm("closed"), true);
  for (const to of ["lobby", "running", "paused"]) assert.equal(needsConfirm(to), false, to);
  // No primary action ever needs a confirm (it would hide Reveal behind Start).
  for (const s of ["draft", "lobby", "running", "paused"]) assert.equal(needsConfirm(primaryAction(s).to), false, s);
});

test("the confirm sheets name the consequence", () => {
  assert.equal(
    confirmCopy("revealed", { gated: ["Case closed"] }).body,
    "Opens Case closed for every table and locks the accusation. This can't be undone.",
  );
  assert.match(confirmCopy("revealed", { gated: [] }).body, /^Opens the final chapter for every table/);
  assert.match(confirmCopy("closed", { state: "revealed" }).body, /keeps the final leaderboard\. This can't be undone\.$/);
  assert.match(confirmCopy("closed", { state: "running" }).body, /before the reveal.*nobody sees a leaderboard\. This can't be undone\.$/);
  assert.equal(confirmCopy("running"), null);
  assert.equal(shortTitle("Case closed: open this after you accuse"), "Case closed");
  assert.equal(shortTitle("Debrief"), "Debrief");
});

test("failed polls back off 3 s, 6 s, then 15 s", () => {
  assert.equal(POLL_MS, 3000);
  assert.deepEqual([0, 1, 2, 3, 4, 10].map(backoffMs), [3000, 3000, 6000, 15000, 15000, 15000]);
});

test("the clock shows time left when there is a duration", () => {
  assert.equal(clockText(65, null), "1:05 elapsed");
  assert.equal(clockText(3725, undefined), "1:02:05 elapsed");
  assert.equal(clockText(65, 1135), "18:55 left");
  assert.equal(clockText(1200, 0), "Time's up");
});

test("ticker rows read as text; unknown kinds are skipped", () => {
  assert.equal(tickText({ kind: "transition", detail: { from: "lobby", to: "running" } }), "Started");
  assert.equal(tickText({ kind: "transition", detail: { from: "paused", to: "running" } }), "Resumed");
  assert.equal(tickText({ kind: "transition", detail: { from: "running", to: "closed" } }), "Closed");
  assert.equal(tickText({ kind: "transition", detail: { from: "running", to: "closed", auto: true } }), "Closed by itself: a day without a start or resume");
  assert.equal(tickText({ kind: "award", table: "Table 2", detail: { points: 50, label: "Teamwork" } }), "Table 2: +50, Teamwork");
  assert.equal(tickText({ kind: "member_seated", person: "Ann", table: "Table 1", detail: {} }), "Ann sat at Table 1");
  assert.equal(tickText({ kind: "member_seated", person: "Ann", detail: {} }), "Ann was unseated");
  assert.equal(tickText({ kind: "something_new", detail: {} }), null);
});

test("an unchanged poll moves only the clock and who is active", () => {
  const board = {
    token: "3.9",
    header: { state: "running", elapsed: 10, remaining: 50, ticker: [] },
    tables: [{ team_id: "t1", name: "A", members: [{ user_id: "u1", display_name: "Ann", active: false }] }],
  };
  const next = mergeLive(board, { elapsed: 13, remaining: 47, tables: [{ team_id: "t1", members: [{ user_id: "u1", active: true }] }] });
  assert.equal(next.header.elapsed, 13);
  assert.equal(next.header.remaining, 47);
  assert.equal(next.tables[0].members[0].active, true);
  assert.equal(next.tables[0].members[0].display_name, "Ann");
  assert.equal(next.token, "3.9");
  assert.equal(board.tables[0].members[0].active, false, "the old board is left as it was");
  assert.equal(mergeLive(null, {}), null);
});

test("tables sort by rank, unranked last", () => {
  const rows = [{ rank: null, name: "x" }, { rank: 2, name: "b" }, { rank: 1, name: "a" }];
  assert.deepEqual(byRank(rows).map((r) => r.name), ["a", "b", "x"]);
});

test("qr_payload_is_plain_event_url", () => {
  const origin = "https://course.example.net";
  assert.equal(cardUrl(origin, "e1"), "https://course.example.net/#/event/e1");
  assert.equal(cardUrl(origin, "e1", "t9"), "https://course.example.net/#/event/e1/t/t9");
  // Only the origin of what it's given: no path, query or fragment rides along.
  assert.equal(cardUrl("https://course.example.net/some/path?x=1#y", "e1", "t9"), "https://course.example.net/#/event/e1/t/t9");
  assert.equal(cardUrl("http://192.168.1.22:8747/", "e1"), "http://192.168.1.22:8747/#/event/e1");
  // Ids are encoded, so one can't add a query or another path.
  const odd = cardUrl(origin, "e?1&x=2", "t/../u");
  assert.ok(!odd.includes("?"), odd);
  assert.equal(odd, "https://course.example.net/#/event/e%3F1%26x%3D2/t/t%2F..%2Fu");
  const uuid = "6f08ac15-8faa-431e-8f87-d6727e92e6c9";
  const url = cardUrl(origin, uuid, uuid);
  assert.equal(url.replace(`${origin}/#/event/`, "").split("/t/").join(" "), `${uuid} ${uuid}`);
  assert.equal(CARD_LINE, "Sign in as yourself. One person types the accusation");
});

test("cards fall back to the page's own origin when the server has no public one", () => {
  const page = "http://127.0.0.1:4800";
  assert.deepEqual(cardOrigin("https://course.example.net", page), { origin: "https://course.example.net", fallback: false });
  for (const none of ["", null, undefined, "not a url"]) {
    assert.deepEqual(cardOrigin(none, page), { origin: page, fallback: true }, String(none));
  }
  // The fallback still makes a working link, never a thrown error.
  assert.equal(cardUrl(cardOrigin("", page).origin, "e1", "t9"), "http://127.0.0.1:4800/#/event/e1/t/t9");
  assert.equal(NO_PUBLIC_ORIGIN, "No public address is set; cards use this page's address.");
});

test("labels for the board and the form", () => {
  assert.equal(bonusModeText("first"), "Bonuses for the first solve");
  assert.equal(bonusModeText("fastest"), "Bonuses for the fastest solve");
  assert.equal(bonusModeText(null), null);
  assert.equal(chapterNote({ needs_local: 0 }), "Plays in the browser");
  assert.equal(chapterNote({ needs_local: 1 }), "Needs the local app: 1 lesson");
  assert.equal(chapterNote({ needs_local: 5 }), "Needs the local app: 5 lessons");
  assert.deepEqual(tableNames(3, ["Red", " ", ""]), ["Red", "Table 2", "Table 3"]);
  assert.equal(tableNames(99, []).length, 30);
  assert.equal(settingsOpen("lobby"), true);
  assert.equal(settingsOpen("running"), false);
});

test("pasted usernames and the unseated count", () => {
  assert.deepEqual(pastedUsernames(" ann\r\nbob\n\nAnn\n  cy  "), ["ann", "bob", "cy"]);
  assert.equal(unseatedText(0), "Everyone is seated.");
  assert.equal(unseatedText(1), "1 person isn't seated yet.");
  assert.equal(unseatedText(3), "3 people aren't seated yet.");
});

test("live events list first, saying when they close by themselves", () => {
  const list = [
    { id: "d", state: "draft" },
    { id: "r", state: "running", live_since: 100, auto_close_at: 86500 },
    { id: "c", state: "closed" },
    { id: "u", unreadable: true, state: null },
    { id: "l", state: "lobby", live_since: 50, auto_close_at: 86450 },
  ];
  assert.deepEqual(listOrder(list).map((e) => e.id), ["r", "l", "d", "c", "u"]);
  const fmt = (t) => `t${t}`;
  assert.equal(liveNote(list[1], fmt), "Live since t100. Closes by itself t86500");
  for (const ev of [list[0], list[2], list[3]]) assert.equal(liveNote(ev, fmt), null, ev.id);
  // The real formatter gives text, never a throw.
  assert.match(liveNote(list[4]), /^Live since .+\. Closes by itself .+/);
});
