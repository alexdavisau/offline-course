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
export function reviewLines(review, opts = {}) {
  if (!review) return null;
  const detours = (review.detours || []).map((d) => `Step ${formatNumber(d.step, opts)}: ${d.cost}`);
  return {
    summary: `Your path: ${steps(review.steps, opts)} · Best path: ${steps(review.best_steps, opts)}`,
    detours,
    verdict: review.steps === review.best_steps && !detours.length ? "You took the best path." : null,
    best: review.best_choices || [],
  };
}

/** "Go back to step N": the path's first N scenes. */
export const cutPath = (path, n) => path.slice(0, Math.max(0, n));

/** The saved path is the server's; no file or conflict UI may list it. */
export const hiddenFile = (name) => name === "story_path.txt" || name === "story_path.txt.conflict";
