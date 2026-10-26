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
 * when no step was a detour. `best` is the best path's scene ids, for the chain.
 */
export function reviewLines(review, opts = {}) {
  if (!review) return null;
  const detours = (review.detours || []).map((d) => `Step ${formatNumber(d.step, opts)}: ${d.cost}`);
  return {
    summary: `Your path: ${steps(review.steps, opts)} · Best path: ${steps(review.best_steps, opts)}`,
    detours,
    verdict: review.steps === review.best_steps && !detours.length ? "You took the best path." : null,
    best: review.best || [],
  };
}

/** "Go back to step N": the path's first N scenes. */
export const cutPath = (path, n) => path.slice(0, Math.max(0, n));

/** The saved path is the server's; no file or conflict UI may list it. */
export const hiddenFile = (name) => name === "story_path.txt" || name === "story_path.txt.conflict";

/**
 * The learner's whole path after the server's answer `out` to the path
 * `sent`. The server answers with the step and the last scene, not the list,
 * so the path is the one sent, cut to the step the server kept, when that
 * agrees with the scene it answered. A path of its own (`out.path`) wins.
 * `null`: not known (another device moved on, or nothing is remembered).
 */
export function knownPath(sent, out) {
  if (Array.isArray(out.path)) return out.path;
  if (out.step === 1) return [out.scene.id];
  if (!sent) return null;
  const cut = cutPath(sent, out.step);
  return cut.length === out.step && cut[cut.length - 1] === out.scene.id ? cut : null;
}
