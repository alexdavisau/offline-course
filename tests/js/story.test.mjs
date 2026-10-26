// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// The story player's pure rules (Plan 6 Task 5): the notebook and the path review.
import { test } from "node:test";
import assert from "node:assert/strict";
import { notebookItems, reviewLines, cutPath, hiddenFile, knownPath } from "../../web/views/story_view.js";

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
  }, EN);
  assert.equal(lines.summary, "Your path: 9 steps · Best path: 6 steps");
  assert.deepEqual(lines.detours, ["Step 2: Half a day waiting for replies"]);
  assert.equal(lines.verdict, null);
  assert.deepEqual(lines.best, ["start", "channel", "lineage"]);
});

test("the best path takes no detour line and says so", () => {
  const lines = reviewLines({ steps: 4, best_steps: 4, detours: [], best: ["a", "b", "c", "d"] }, EN);
  assert.equal(lines.summary, "Your path: 4 steps · Best path: 4 steps");
  assert.deepEqual(lines.detours, []);
  assert.equal(lines.verdict, "You took the best path.");
});

test("one step is singular", () => {
  assert.equal(reviewLines({ steps: 1, best_steps: 1, detours: [], best: ["a"] }, EN).summary, "Your path: 1 step · Best path: 1 step");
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

test("the path is known when the server's answer agrees with what this device remembers", () => {
  const out = (step, id, more = {}) => ({ step, scene: { id }, ...more });
  // The first scene needs no memory.
  assert.deepEqual(knownPath(null, out(1, "start")), ["start"]);
  // The path that was sent, when the server agrees with it.
  assert.deepEqual(knownPath(["start", "channel"], out(2, "channel")), ["start", "channel"]);
  // The server's own path, if it ever sends one, wins.
  assert.deepEqual(knownPath(null, out(2, "channel", { path: ["start", "channel"] })), ["start", "channel"]);
  // Nothing remembered, mid-story: unknown.
  assert.equal(knownPath(null, out(3, "lineage")), null);
  // Remembered path that disagrees (another device moved on): unknown.
  assert.equal(knownPath(["start", "x"], out(2, "channel")), null);
  // A truncated answer cuts the remembered path to the step the server kept.
  assert.deepEqual(knownPath(["start", "channel", "lineage"], out(2, "channel", { truncated: { reason: "x" } })), ["start", "channel"]);
});
