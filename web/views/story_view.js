// The story player's pure rules (Adventure_Design §2): the notebook, the path
// review and the path bookkeeping. No DOM here; story.js draws them.

import { formatNumber } from "../ui.js";

/** The notebook: the facts the server sent, newest first, and its label. */
export function notebookItems(facts, opts = {}) {
  const items = [...(facts || [])].reverse();
  return { items, count: items.length, label: `What you know (${formatNumber(items.length, opts)})` };
}

const steps = (n, opts) => `${formatNumber(n, opts)} ${n === 1 ? "step" : "steps"}`;

/**
 * The path review's text: the two lengths, a line per detour, and a verdict
 * when no step was a detour. `best` is the choice texts along the best path, for the chain.
 */
export function reviewLines(review, path, opts = {}) {
  if (!review) return null;
  const same = Array.isArray(path) && path.length === (review.best || []).length && path.every((s, i) => s === review.best[i]);
  const detours = (review.detours || []).map((d) => `Step ${formatNumber(d.step, opts)}: ${d.cost}`);
  return {
    summary: `Your path: ${steps(review.steps, opts)} · Best path: ${steps(review.best_steps, opts)}`,
    detours,
    // The same scenes in the same order is the best path; the same length alone is not.
    verdict: same ? "You took the best path." : review.steps === review.best_steps ? "Your path was as short as the best one." : null,
    best: review.best_choices || [],
  };
}

/**
 * The children that are really there. The DOM's own `append` and
 * `replaceChildren` turn a `null` into the text "null"; `h` skips them.
 */
export const present = (children) => children.flat().filter((c) => c !== null && c !== undefined && c !== false);

/** "Go back to step N": the path's first N scenes. */
export const cutPath = (path, n) => path.slice(0, Math.max(0, n));

/** The saved path is the server's; no file or conflict UI may list it. */
export const hiddenFile = (name) => name === "story_path.txt" || name === "story_path.txt.conflict";
