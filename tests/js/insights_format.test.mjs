// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Phase 6 Task 7: the pure helpers the Insights screens use for a story
// lesson's Endings, Common wrong turns and Abandoned (Adventure_Design §3.5).
import { test } from "node:test";
import assert from "node:assert/strict";
import { endingKindText, fatalBeforeRows, abandonedText, countText } from "../../web/views/insights_format.js";

test("an ending's kind reads as a word", () => {
  assert.equal(endingKindText("fatal"), "Fatal");
  assert.equal(endingKindText("good"), "Good");
  assert.equal(endingKindText("other"), "—");
});

test("counts are formatted in the viewer's locale", () => {
  assert.equal(countText(1234, { locale: "en" }), "1,234");
  assert.equal(countText(1234, { locale: "de" }), "1.234");
  assert.equal(countText(null, { locale: "en" }), "0");
});

test("fatal endings before giving up sort by number, not as text", () => {
  assert.deepEqual(fatalBeforeRows({ 10: 1, 2: 2, 0: 3 }), [
    { fatal: 0, people: 3 },
    { fatal: 2, people: 2 },
    { fatal: 10, people: 1 },
  ]);
  assert.deepEqual(fatalBeforeRows({}), []);
  assert.deepEqual(fatalBeforeRows(undefined), []);
});

test("the abandoned summary gives the count and the median", () => {
  assert.equal(abandonedText({ people: 0, median_fatal_before: 0 }), "No one has abandoned this lesson");
  assert.equal(abandonedText({ people: 1, median_fatal_before: 2 }, { locale: "en" }), "1 person abandoned it, after a median of 2 fatal endings");
  assert.equal(abandonedText({ people: 1200, median_fatal_before: 1.5 }, { locale: "en" }), "1,200 people abandoned it, after a median of 1.5 fatal endings");
  assert.equal(abandonedText({ people: 3, median_fatal_before: 1 }, { locale: "en" }), "3 people abandoned it, after a median of 1 fatal ending");
});
