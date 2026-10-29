// Per-OS lesson blocks (Plan 10 Task 7, design section 3.4): the rendered
// `<div data-os="…">` blocks a lesson shows for the learner's practice OS.
import { test } from "node:test";
import assert from "node:assert/strict";
import { showOsBlocks } from "../../web/practice_os.js";

/** A lesson body holding one block per name, plus unmarked text. */
function body(names) {
  const blocks = names.map((os) => ({ os, hidden: false, getAttribute: (k) => (k === "data-os" ? os : null) }));
  const unmarked = { hidden: false };
  return {
    blocks,
    unmarked,
    querySelectorAll: (sel) => (sel === "[data-os]" ? blocks : []),
  };
}
const shown = (root) => root.blocks.filter((b) => !b.hidden).map((b) => b.os);

test("shows_matching_block", () => {
  const root = body(["windows", "macos", "linux-apt", "linux-dnf", "linux-pacman"]);
  assert.equal(showOsBlocks(root, "macos"), "macos");
  assert.deepEqual(shown(root), ["macos"]);
  showOsBlocks(root, "linux-dnf");
  assert.deepEqual(shown(root), ["linux-dnf"]);
  assert.equal(root.unmarked.hidden, false);
});

test("linux_pacman_falls_back_to_linux_other", () => {
  const root = body(["windows", "macos", "linux-other"]);
  assert.equal(showOsBlocks(root, "linux-pacman"), "linux-other");
  assert.deepEqual(shown(root), ["linux-other"]);
  // An unknown or undetected Linux reads linux-other too.
  showOsBlocks(root, "linux-other");
  assert.deepEqual(shown(root), ["linux-other"]);
});

test("no_block_shows_unmarked_only", () => {
  // Windows with no Windows block (and macOS never falls back to Linux).
  const root = body(["macos", "linux-other"]);
  assert.equal(showOsBlocks(root, "windows"), null);
  assert.deepEqual(shown(root), []);
  assert.equal(root.unmarked.hidden, false);
  const mac = body(["windows", "linux-other"]);
  assert.equal(showOsBlocks(mac, "macos"), null);
  assert.deepEqual(shown(mac), []);
  // A lesson with no blocks at all is untouched.
  const plain = body([]);
  assert.equal(showOsBlocks(plain, "windows"), null);
});
