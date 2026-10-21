// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Task 9 fix round 1: the facilitator's pages, the event module view, the
// clock after the reveal and paused drafts.
import { test } from "node:test";
import assert from "node:assert/strict";
import { memberChromeOn, barModel } from "../../web/views/event_bar.js";
import { eventChapters } from "../../web/views/module.js";
import { draftKey } from "../../web/views/lesson.js";

test("the overlay, bar and member redirects never apply on the facilitator's pages", () => {
  for (const h of ["#/facilitator", "#/facilitator/e/e1", "#/facilitator/e/e1/people", "#/facilitator/new"]) assert.equal(memberChromeOn(h), false, h);
  for (const h of ["", "#/", "#/m/case-0", "#/l/case-0/x", "#/event/e1", "#/event/leaderboard/e1", "#/progress"]) assert.equal(memberChromeOn(h), true, h);
});

test("after the reveal the bar says Revealed, not a frozen time left", () => {
  const st = (state) => ({ event: { id: "e1", title: "T", module_id: "m", state, elapsed: 30, duration_min: 20 }, team: { id: "t1", name: "Table 1" }, leaderboard_visible: state === "revealed" });
  assert.equal(barModel(st("revealed")).clock, null, "no frozen time left");
  assert.equal(barModel(st("revealed")).state, "Revealed");
  assert.equal(barModel(st("running")).clock, "19:30 left");
  assert.equal(barModel(st("paused")).clock, "19:30 left");
});

test("the event module lists the case brief first, then play, then what opens at the end", () => {
  const ch = [
    { title: "The case, with SQL", part: "brief", lessons: [{ key: "reading-lineage" }] },
    { title: "The case, without SQL", part: "play", lessons: [{ key: "a" }, { key: "b" }] },
    { title: "Case closed", part: "gated", lessons: [{ key: "z", locked: true }] },
  ];
  const out = eventChapters([ch[2], ch[1], ch[0]]);
  assert.deepEqual(out.map((c) => c.title), ["Case brief", "The case, without SQL", "Case closed"]);
  assert.equal(out[0].lessons[0].key, "reading-lineage");
  // Outside an event (no parts) the chapters are left as they are.
  const own = [{ title: "One", lessons: [] }, { title: "Two", lessons: [] }];
  assert.equal(eventChapters(own), own);
});

test("a draft kept during a pause belongs to one person at one table", () => {
  const k = draftKey({ user: "u1", event: "e1", team: "t1" }, "case-0", "upstream", "answer");
  assert.equal(k, "offline-course.draft:u1:e1:t1:case-0/upstream:answer");
  assert.notEqual(k, draftKey({ user: "u2", event: "e1", team: "t1" }, "case-0", "upstream", "answer"));
  assert.notEqual(k, draftKey({ user: "u1", event: "e1", team: "t2" }, "case-0", "upstream", "answer"));
  assert.equal(draftKey(null, "case-0", "upstream", "answer"), null, "no member, nothing kept");
});
