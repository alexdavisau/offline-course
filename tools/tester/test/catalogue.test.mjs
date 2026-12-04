import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { listModules, listLessons, readSolution } from "../lib/catalogue.mjs";
import { parseAnswersToml } from "../lib/toml_answers.mjs";

const modules = fileURLToPath(new URL("../../../modules/", import.meta.url));

test("listModules returns the twenty ids, sorted", () => {
  const ids = listModules(modules).map((m) => m.id);
  assert.deepEqual(ids, [
    "ai-fundamentals", "case-0", "case-1", "foundations", "git", "governance-adventures",
    "lua", "neovim-config", "python", "regex", "rust", "security-basics-1", "security-basics-2",
    "security-practitioner-1", "security-practitioner-2", "security-practitioner-3",
    "security-practitioner-4", "shell", "sql", "vim",
  ]);
});

test("listLessons starts at the first lesson in learner order", () => {
  const dir = path.join(modules, "python");
  const lessons = listLessons(dir);
  assert.equal(lessons[0].key, "what-python-does");
  assert.equal(lessons[0].chapterDir, "00-get-set-up");
  assert.equal(lessons[0].lessonDir, "01-what-python-does");
  assert.equal(lessons[0].workArea, "answer");
  assert.ok(!lessons.some((l) => l.chapterDir === "solutions" || l.chapterDir.startsWith("_")));
  const editors = listLessons(path.join(modules, "neovim-config")).filter((l) => l.editable.length);
  assert.ok(editors.some((l) => l.editable.includes("config/nvim/init.lua")));
});

test("an answers lesson returns the list parse_answers_file would", () => {
  const dir = path.join(modules, "foundations");
  const s = readSolution(dir, "01-tables-keys-and-joins", "09-describe-the-tables", {});
  assert.deepEqual(s, {
    kind: "answers",
    list: ["order", "order line", "customer_id", "order_id, line_no", "customer_id", "order_id", "6", "98.00", "44.00", "7001"],
  });
});

test("a single-answer lesson returns trimmed answer.txt", () => {
  const s = readSolution(path.join(modules, "case-0"), "02-without-sql", "03-counted-twice", {});
  assert.equal(s.kind, "answer");
  assert.equal(s.text, s.text.trim());
  assert.ok(s.text.length > 0);
});

test("an editor/terminal solution returns files and .removed entries", () => {
  const s = readSolution(path.join(modules, "shell"), "02-files-and-folders", "06-rm", {});
  assert.equal(s.kind, "files");
  assert.deepEqual(s.removed, ["junk.txt"]);
  assert.ok(!(".removed" in s.files));
});

test("no solution folder gives kind none", () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "cat-"));
  try {
    assert.deepEqual(readSolution(tmp, "01-a", "01-b", {}), { kind: "none", reason: "no solution" });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test("a .removed-only solution skips blank and comment lines", () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "cat-"));
  try {
    const d = path.join(tmp, "solutions", "01-a", "01-b");
    fs.mkdirSync(d, { recursive: true });
    fs.writeFileSync(path.join(d, ".removed"), "# why\n\n  a.txt \nsub/b.txt\n");
    assert.deepEqual(readSolution(tmp, "01-a", "01-b", {}), { kind: "files", files: {}, removed: ["a.txt", "sub/b.txt"], modes: [] });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test("a modes list beside the solution folder is read, and is never a solution file", () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "cat-"));
  try {
    const ch = path.join(tmp, "solutions", "01-a");
    // A task that only changes modes: a list and no solution folder.
    fs.mkdirSync(ch, { recursive: true });
    fs.writeFileSync(path.join(ch, "01-b.modes"), "# chmod\n\n744 kit/report.sh\n 600  kit/my secrets.env \n");
    assert.deepEqual(readSolution(tmp, "01-a", "01-b", {}), {
      kind: "files",
      files: {},
      removed: [],
      modes: [{ mode: "744", path: "kit/report.sh" }, { mode: "600", path: "kit/my secrets.env" }],
    });
    // With a folder too, the list stays out of the files.
    fs.mkdirSync(path.join(ch, "01-c", "kit"), { recursive: true });
    fs.writeFileSync(path.join(ch, "01-c", "kit", "backup.sh"), "cp a b\n");
    fs.writeFileSync(path.join(ch, "01-c.modes"), "750 kit/backup.sh\n");
    const s = readSolution(tmp, "01-a", "01-c", {});
    assert.deepEqual(s.files, { "kit/backup.sh": "cp a b\n" });
    assert.deepEqual(s.modes, [{ mode: "750", path: "kit/backup.sh" }]);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test("parseAnswersToml handles escapes, literals, multi-line arrays, comments", () => {
  assert.deepEqual(parseAnswersToml('answers = ["a\\"b", "x\\ny", \'lit\\n\', ""]'), ['a"b', "x\ny", "lit\\n", ""]);
  assert.deepEqual(parseAnswersToml('# c\nanswers = [\n  "one", # first\n  \'two\',\n]\n'), ["one", "two"]);
});

test("parseAnswersToml rejects bad shapes", () => {
  assert.throws(() => parseAnswersToml('answers = "x"'), /^Error: bad answers\.toml: /);
  assert.throws(() => parseAnswersToml("answers = [1]"), /bad answers\.toml/);
  assert.throws(() => parseAnswersToml('answers = ["x"'), /bad answers\.toml/);
  assert.throws(() => parseAnswersToml('nope = ["x"]'), /bad answers\.toml/);
});

test("each lesson carries its check type and time limit, with the engine's defaults", () => {
  const greet = fileURLToPath(new URL("../../../tests/fixtures_courses/greet/", import.meta.url));
  assert.deepEqual(listLessons(greet).map((l) => [l.key, l.checkType, l.checkTimeoutSecs]), [
    ["hello", "python", 15], ["word", "answer", 5], ["tidy", "command", 5],
  ]);
  // A criteria check runs its items in turn: their limits summed.
  const shell = listLessons(path.join(modules, "shell"));
  const crit = shell.find((l) => l.checkType === "criteria");
  assert.ok(crit && crit.checkTimeoutSecs >= 10, JSON.stringify(crit));
});

test("a choice lesson's solution is the correct letters from its front matter, with no solutions file", () => {
  const quiz = fileURLToPath(new URL("../../../tests/fixtures_choice_api/quiz/", import.meta.url));
  const lessons = listLessons(quiz);
  const pick = lessons.find((l) => l.key === "pick");
  assert.equal(pick.checkType, "choice");
  assert.equal(pick.checkTimeoutSecs, 5);
  assert.deepEqual(pick.choiceCounts, [3, 4]);
  assert.deepEqual(pick.choiceOptional, [false, true]);
  assert.deepEqual(readSolution(quiz, pick.chapterDir, pick.lessonDir, pick), { kind: "choice", list: ["b", "b,d"] });
  // Option letters count only options of the item they sit under.
  const final = lessons.find((l) => l.key === "final");
  assert.equal(readSolution(quiz, final.chapterDir, final.lessonDir, final).kind, "choice");
});
