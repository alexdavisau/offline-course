// Pure: the seeded generator behind the messy pass (design A4).
import { test } from "node:test";
import assert from "node:assert/strict";
import { prng, lessonSeed } from "../lib/prng.mjs";

const first = (seed, n = 5) => { const r = prng(seed); return Array.from({ length: n }, () => r.next()); };

test("the same seed gives the same values; another seed gives others", () => {
  assert.deepEqual(first(42), first(42));
  assert.notDeepEqual(first(42), first(43));
  for (const v of first(42, 1000)) assert.ok(v >= 0 && v < 1, String(v));
});

test("int, pick and chance stay in range and follow the seed", () => {
  const r = prng(7);
  for (let i = 0; i < 500; i++) {
    const n = r.int(4);
    assert.ok(Number.isInteger(n) && n >= 0 && n < 4, String(n));
  }
  const a = prng(9), b = prng(9);
  const arr = ["empty", "junk", "html"];
  for (let i = 0; i < 50; i++) assert.equal(a.pick(arr), b.pick(arr));
  assert.equal(prng(1).chance(0), false);
  assert.equal(prng(1).chance(1), true);
});

test("a lesson's seed depends on the run's seed and the lesson, nothing else", () => {
  assert.equal(lessonSeed(7, "greet", "word"), lessonSeed(7, "greet", "word"));
  assert.notEqual(lessonSeed(7, "greet", "word"), lessonSeed(8, "greet", "word"));
  assert.notEqual(lessonSeed(7, "greet", "word"), lessonSeed(7, "greet", "hello"));
  assert.notEqual(lessonSeed(7, "a", "bc"), lessonSeed(7, "ab", "c"));
  assert.ok(Number.isInteger(lessonSeed(7, "greet", "word")));
});
