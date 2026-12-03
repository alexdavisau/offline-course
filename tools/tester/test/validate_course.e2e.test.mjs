// Real binary: the course check over the should-fail fixture, without the
// browser (--no-tester). Clean, it exits 0 with every stage but the tester
// ok and the should-fail answers counted; with a should-fail answer that
// is in fact right, it exits 1 and validate names it. Uses TRAINER_BIN
// when set, else builds `trainer` with cargo.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "../../..");
const script = path.resolve(here, "../validate-course.mjs");
const tmps = [];
test.after(() => { for (const d of tmps) fs.rmSync(d, { recursive: true, force: true }); });

// A modules folder holding a copy of the fixture.
function modulesDir() {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), "trainer-validate-course-"));
  tmps.push(d);
  fs.cpSync(path.join(repo, "tests", "fixtures_should_fail"), path.join(d, "should-fail"), { recursive: true });
  return d;
}

function check(modules) {
  return spawnSync(process.execPath, [script, "--modules", modules, "--no-tester"], { cwd: repo, encoding: "utf8", timeout: 30 * 60_000 });
}

test("a clean course: exit 0, the should-fail answers counted, the tester skipped", () => {
  const r = check(modulesDir());
  assert.equal(r.status, 0, r.stdout + r.stderr);
  assert.match(r.stdout, /^ {2}validate +ok +should-fail — 4 lessons, 5 should-fail answers$/m);
  assert.match(r.stdout, /^ {2}validate in the sandbox +ok +should-fail — 4 lessons, 5 should-fail answers$/m);
  assert.match(r.stdout, /^ {2}import and tester +skipped +--no-tester/m);
  assert.match(r.stdout, /^result: ok \(exit 0\)$/m);
});

test("a should-fail answer the check accepts: exit 1, named by validate", () => {
  const d = modulesDir();
  fs.writeFileSync(path.join(d, "should-fail", "solutions", "01-basics", "01-greet.should-fail.toml"), '[[fail]]\nwhy = "not wrong at all"\nanswer = "hello"\n');
  const r = check(d);
  assert.equal(r.status, 1, r.stdout + r.stderr);
  assert.match(r.stdout, /01-greet\.should-fail\.toml:1: should-fail answer "not wrong at all" passes — the check accepts it/);
  assert.match(r.stdout, /^ {2}validate +problems +1 problems$/m);
  assert.match(r.stdout, /^result: problems found \(exit 1\)$/m);
});
