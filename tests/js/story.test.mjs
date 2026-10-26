// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// The story player's pure rules (Plan 6 Task 5): the notebook and the path review.
import { test } from "node:test";
import assert from "node:assert/strict";
import { notebookItems, reviewLines, cutPath, hiddenFile, present } from "../../web/views/story_view.js";

const EN = { locale: "en-AU" };

test("the notebook is newest first, with a count label", () => {
  const nb = notebookItems(["Orders come from the shop feed", "The feed runs nightly", "Lineage shows a copy"], EN);
  assert.deepEqual(nb.items, ["Lineage shows a copy", "The feed runs nightly", "Orders come from the shop feed"]);
  assert.equal(nb.count, 3);
  assert.equal(nb.label, "What you know (3)");
});

test("an empty notebook still has a label and no items", () => {
  const nb = notebookItems([], EN);
  assert.deepEqual(nb.items, []);
  assert.equal(nb.label, "What you know (0)");
  assert.deepEqual(notebookItems(undefined).items, []);
});

test("the notebook does not change the server's list", () => {
  const facts = ["a", "b"];
  notebookItems(facts);
  assert.deepEqual(facts, ["a", "b"]);
});

test("the review compares the path with the best path and names each detour", () => {
  const lines = reviewLines({
    steps: 9,
    best_steps: 6,
    detours: [{ step: 2, cost: "Half a day waiting for replies" }],
    best: ["start", "channel", "lineage"],
    best_choices: ["Ask in the channel", "Check the lineage"],
  }, ["start", "x", "y", "z", "channel", "lineage", "a", "b", "fix"], EN);
  assert.equal(lines.summary, "Your path: 9 steps · Best path: 6 steps");
  assert.deepEqual(lines.detours, ["Step 2: Half a day waiting for replies"]);
  assert.equal(lines.verdict, null);
  assert.deepEqual(lines.best, ["Ask in the channel", "Check the lineage"]);
});

test("the best path takes no detour line and says so", () => {
  const lines = reviewLines({ steps: 4, best_steps: 4, detours: [], best: ["a", "b", "c", "d"], best_choices: ["a", "b", "c"] }, ["a", "b", "c", "d"], EN);
  assert.equal(lines.summary, "Your path: 4 steps · Best path: 4 steps");
  assert.deepEqual(lines.detours, []);
  assert.equal(lines.verdict, "You took the best path.");
});

test("one step is singular", () => {
  assert.equal(reviewLines({ steps: 1, best_steps: 1, detours: [], best: ["a"], best_choices: [] }, ["a"], EN).summary, "Your path: 1 step · Best path: 1 step");
});

test("a missing review gives nothing to show", () => {
  assert.equal(reviewLines(null), null);
});

test("going back to step N keeps the first N scenes", () => {
  assert.deepEqual(cutPath(["a", "b", "c", "d"], 2), ["a", "b"]);
  assert.deepEqual(cutPath(["a", "b"], 0), []);
  assert.deepEqual(cutPath(["a", "b"], 9), ["a", "b"]);
});

test("the saved path is never listed as a file", () => {
  assert.equal(hiddenFile("story_path.txt"), true);
  assert.equal(hiddenFile("story_path.txt.conflict"), true);
  assert.equal(hiddenFile("answer.txt"), false);
  assert.equal(hiddenFile("answer.txt.conflict"), false);
});

test("the same length is not the best path", () => {
  const review = { steps: 4, best_steps: 4, detours: [{ step: 3, cost: "A loop" }], best: ["start", "channel", "lineage", "fix"], best_choices: ["a", "b", "c"] };
  const lines = reviewLines(review, ["start", "channel", "start", "fix"], EN);
  assert.equal(lines.verdict, "Your path was as short as the best one.");
  assert.equal(reviewLines({ ...review, detours: [] }, ["start", "channel", "lineage", "fix"], EN).verdict, "You took the best path.");
  // A longer path says neither.
  assert.equal(reviewLines({ ...review, steps: 6 }, ["start", "channel", "start", "channel", "lineage", "fix"], EN).verdict, null);
});

test("no child is a null that the DOM would print as text", () => {
  const kids = present([null, "a", undefined, false, [null, "b"]]);
  assert.deepEqual(kids, ["a", "b"]);
  assert.ok(!kids.some((k) => String(k) === "null"));
  // The review's own lines hold no null either.
  const lines = reviewLines({ steps: 2, best_steps: 2, detours: [], best: ["a", "b"], best_choices: ["x"] }, ["a", "b"], EN);
  assert.ok(Object.values(lines).flat().every((v) => v === null || typeof v === "string"));
});
