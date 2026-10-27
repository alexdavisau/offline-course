// Pure: reading the solutions a pass plays (Review Focus 3, carried from Task 1).
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { listLessons } from "../lib/catalogue.mjs";
import { Recorder } from "../lib/recorder.mjs";
import { readSolutions } from "../passes/clean.mjs";

const lesson = (key) => `+++\nkey = "${key}"\nwork_area = "answer"\n\n[check]\ntype = "answer"\nexpected = "x"\n+++\n# ${key}\n`;

test("a bad answers.toml is one `no solution` problem, and the other lessons are still read", () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "tester-solutions-"));
  try {
    fs.writeFileSync(path.join(dir, "module.toml"), 'id = "tmp"\n');
    for (const [d, key] of [["01-bad", "bad"], ["02-good", "good"]]) {
      fs.mkdirSync(path.join(dir, "01-ch", d), { recursive: true });
      fs.writeFileSync(path.join(dir, "01-ch", d, "lesson.md"), lesson(key));
      fs.mkdirSync(path.join(dir, "solutions", "01-ch", d), { recursive: true });
    }
    fs.writeFileSync(path.join(dir, "solutions/01-ch/01-bad/answers.toml"), "answers = [1, 2]\n");
    fs.writeFileSync(path.join(dir, "solutions/01-ch/02-good/answer.txt"), "x\n");

    const r = new Recorder();
    const sol = readSolutions([{ id: "tmp", dir, lessons: listLessons(dir) }], r);
    assert.equal(r.problems.length, 1);
    assert.equal(r.problems[0].kind, "no solution");
    assert.equal(r.problems[0].course, "tmp");
    assert.equal(r.problems[0].lesson, "bad");
    assert.match(r.problems[0].detail, /bad answers\.toml/);
    // Marked as reported, so playLesson doesn't record it a second time.
    assert.equal(sol["tmp/bad"].kind, "none");
    assert.equal(sol["tmp/bad"].reported, true);
    assert.deepEqual(sol["tmp/good"], { kind: "answer", text: "x" });
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
