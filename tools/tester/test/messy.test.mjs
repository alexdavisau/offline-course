// Pure: which mistakes a lesson draws, and how a near miss is made.
import { test } from "node:test";
import assert from "node:assert/strict";
import { MISTAKES, validMistakes, drawMistakes, nearMissText, choiceWrong, mistakesFor } from "../passes/messy.mjs";

const answer = { course: "greet", key: "word", workArea: "answer", editable: [] };
const py = { course: "greet", key: "hello", workArea: "editor", editable: ["main.py"] };
const sql = { course: "sql", key: "q", workArea: "editor", editable: ["query.sql"] };
const txt = { course: "c", key: "t", workArea: "editor", editable: ["notes.txt"] };
const story = { course: "g", key: "s", workArea: "story", editable: [] };

test("every named mistake in the brief exists and is a function", () => {
  for (const n of ["empty", "nearMiss", "junk", "huge", "unicode", "html", "sqlShell", "brokenCode", "infiniteLoop", "printFlood",
    "hint", "showAnswer", "reload", "backForward", "leaveAndReturn", "doubleCheck", "phoneWidth", "fatalThenBack", "startAgain"]) {
    assert.equal(typeof MISTAKES[n], "function", n);
  }
});

test("a lesson draws only the mistakes valid for its work area", () => {
  const code = ["brokenCode", "infiniteLoop", "printFlood"];
  const storyOnly = ["fatalThenBack", "startAgain"];
  for (const n of [...code, ...storyOnly]) assert.ok(!validMistakes(answer).includes(n), n);
  for (const n of code) assert.ok(validMistakes(py).includes(n) && validMistakes(sql).includes(n), n);
  for (const n of code) assert.ok(!validMistakes(txt).includes(n), `${n} on a text file`);
  for (const n of storyOnly) assert.ok(validMistakes(story).includes(n), n);
  for (const n of code) assert.ok(!validMistakes(story).includes(n), n);
  for (const n of ["empty", "junk", "hint", "reload", "phoneWidth"]) assert.ok(validMistakes(answer).includes(n), n);
  assert.deepEqual(validMistakes({ ...answer, workArea: "terminal" }), []);
});

test("the same seed draws the same 1 to 4 distinct valid mistakes; another seed differs somewhere", () => {
  const lessons = Array.from({ length: 60 }, (_, i) => ({ ...[answer, py, sql, story][i % 4], key: `k${i}` }));
  const counts = new Set();
  let differs = false;
  for (const l of lessons) {
    const a = drawMistakes(l, 7);
    assert.deepEqual(a, drawMistakes(l, 7));
    assert.ok(a.length >= 1 && a.length <= 4, String(a.length));
    assert.equal(new Set(a).size, a.length, "distinct");
    for (const n of a) assert.ok(validMistakes(l).includes(n), n);
    counts.add(a.length);
    if (JSON.stringify(a) !== JSON.stringify(drawMistakes(l, 8))) differs = true;
  }
  assert.deepEqual([...counts].sort(), [1, 2, 3, 4]);
  assert.ok(differs);
  assert.deepEqual(drawMistakes({ ...answer, workArea: "terminal" }, 7), []);
});

test("a near miss changes exactly one letter or digit, and not just its case", () => {
  for (const [from, to] of [["hello", "qello"], ["Green Blue", "qreen Blue"], ["752 customers", "852 customers"], ["(b)", "(q)"], ["quick", "zuick"], ["9", "0"], ["Q", "z"]]) {
    assert.equal(nearMissText(from), to, from);
  }
  assert.equal(nearMissText("  ...  "), "  ...  x", "nothing to change: one character added");
});

const choice = { course: "q", key: "c", workArea: "answer", editable: [], checkType: "choice", choiceCounts: [3, 4], choiceOptional: [false, false], solution: { kind: "choice", list: ["b", "b,d"] } };

test("a choice lesson draws no typed mistakes, and always its wrong pick, wrong set and under-pick", () => {
  const typed = ["empty", "nearMiss", "junk", "huge", "unicode", "html", "sqlShell"];
  for (const n of typed) assert.ok(!validMistakes(choice).includes(n), n);
  for (const n of ["wrongSingle", "wrongSet", "underPick"]) {
    assert.ok(validMistakes(choice).includes(n), n);
    assert.ok(drawMistakes(choice, 3).includes(n), n);
  }
  // Only the shapes the lesson has: all single questions give no set mistakes.
  const single = { ...choice, choiceCounts: [3], solution: { kind: "choice", list: ["a"] } };
  assert.deepEqual(validMistakes(single).filter((n) => /Single|Set|Pick/.test(n)), ["wrongSingle"]);
});

test("the choice mistakes are the first wrong letter, the last correct swapped, and the last correct dropped", () => {
  assert.deepEqual(choiceWrong(choice, "wrongSingle"), { kind: "choice", list: ["a", "b,d"] });
  assert.deepEqual(choiceWrong(choice, "wrongSet"), { kind: "choice", list: ["b", "a,b"] });
  assert.deepEqual(choiceWrong(choice, "underPick"), { kind: "choice", list: ["b", "b"] });
  // The first wrong letter skips a correct one.
  assert.deepEqual(choiceWrong({ ...choice, solution: { kind: "choice", list: ["a", "a,b"] } }, "wrongSingle"), { kind: "choice", list: ["b", "a,b"] });
});

test("a run's draw (lctx without a solution, as the pass builds it) gives a choice lesson its choice mistakes and no typed ones", () => {
  const { solution, ...lctx } = choice;
  for (const seed of [1, 2, 3, 4, 5]) {
    const names = mistakesFor(lctx, solution, seed);
    for (const n of ["wrongSingle", "wrongSet", "underPick"]) assert.ok(names.includes(n), `${n} seed ${seed}`);
    for (const n of ["empty", "nearMiss", "junk", "huge", "unicode", "html", "sqlShell"]) assert.ok(!names.includes(n), `${n} seed ${seed}`);
  }
  assert.deepEqual(mistakesFor(lctx, solution, 1, { "q/c": ["hint"] }), ["hint"]);
});

test("choice mistakes target required questions only", () => {
  // Only choose-N question is a stretch: wrongSingle stays, set mistakes go.
  const stretch = { ...choice, choiceOptional: [false, true] };
  assert.deepEqual(validMistakes(stretch).filter((n) => /Single|Set|Pick/.test(n)), ["wrongSingle"]);
  // A required choose-N question is targeted, even after a stretch one.
  const two = { ...choice, choiceCounts: [3, 4, 4], choiceOptional: [false, true, false], solution: { kind: "choice", list: ["b", "a,c", "b,d"] } };
  assert.deepEqual(choiceWrong(two, "wrongSet"), { kind: "choice", list: ["b", "a,c", "a,b"] });
  assert.deepEqual(choiceWrong(two, "underPick"), { kind: "choice", list: ["b", "a,c", "b"] });
});
