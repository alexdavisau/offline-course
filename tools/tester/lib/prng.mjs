// The messy and monkey passes' only source of chance (design A4): mulberry32,
// a small 32-bit generator, so one seed always replays the same run.

/** `prng(seed)`: next() in [0, 1), int(n) in [0, n), pick(arr), chance(p). */
export function prng(seed) {
  let a = seed >>> 0;
  const next = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  const int = (n) => Math.floor(next() * n);
  return { next, int, pick: (arr) => arr[int(arr.length)], chance: (p) => next() < p };
}

/**
 * A lesson's own seed from the run's seed and its names (FNV-1a), so a
 * lesson draws the same whatever ran before it (`--course` replays it too).
 */
export function lessonSeed(seed, ...names) {
  let h = 0x811c9dc5;
  for (const ch of [String(seed), ...names].join("\n")) {
    h ^= ch.codePointAt(0);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h;
}
