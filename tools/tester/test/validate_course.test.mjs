// Pure: the course check command (validate-course.mjs), with a fake runner.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs, testerArgs, runIdFrom, validateDetail, validateStage, checkCourses, report } from "../validate-course.mjs";
import { vettingOf } from "../lib/setup.mjs";

test("defaults: every course, the tester on, no seed or results", () => {
  const o = parseArgs([], { cwd: "/w" });
  assert.deepEqual(o.courses, []);
  assert.equal(o.tester, true);
  assert.equal(o.seed, null);
  assert.equal(o.results, null);
  assert.match(o.modules, /modules$/);
});

test("every flag, paths resolved against the working directory", () => {
  const o = parseArgs(["--course", "a", "--course", "b", "--modules", "m", "--no-tester", "--seed", "7", "--results", "r"], { cwd: "/w" });
  assert.deepEqual(o, { courses: ["a", "b"], modules: path.resolve("/w", "m"), tester: false, seed: 7, results: path.resolve("/w", "r"), help: false });
});

test("bad arguments are refused", () => {
  for (const argv of [["--course"], ["--seed", "x"], ["--mode", "full"], ["--modules", "--no-tester"]]) {
    assert.throws(() => parseArgs(argv), /needs a value|unknown|whole number/, argv.join(" "));
  }
});

test("the tester runs in quick mode with the same courses, modules, seed and results", () => {
  const o = parseArgs(["--course", "a", "--modules", "/m", "--seed", "3", "--results", "/r"]);
  assert.deepEqual(testerArgs(o), ["--mode", "quick", "--modules", "/m", "--course", "a", "--seed", "3", "--results", "/r"]);
  assert.deepEqual(testerArgs(parseArgs(["--modules", "/m"])), ["--mode", "quick", "--modules", "/m"]);
});

test("the run id comes from the tester's first line", () => {
  assert.equal(runIdFrom("building…\ncourse tester: quick run 2026-12-02T01-02-03Z-pinky, seed 9 (replay with --seed 9)\n"), "2026-12-02T01-02-03Z-pinky");
  assert.equal(runIdFrom("nothing here"), null);
});

test("validate's ok lines become the detail; problems are counted", () => {
  assert.equal(validateDetail("ok: a — 3 lessons\nok: b — 2 lessons, 4 should-fail answers\n"), "a — 3 lessons; b — 2 lessons, 4 should-fail answers");
  assert.equal(validateDetail("x.md:3: bad\n1 problems\nok: b — 2 lessons\ny: z\nw: v\n2 problems\n"), "3 problems; b — 2 lessons");
});

test("import vetting: lessons run against their solution, of all, and those checked statically only", () => {
  const job = { lessons_total: 39, lessons_checked: 39, report: { courses: [{ id: "py", skipped_lessons: [{ key: "a", reason: "r" }, { key: "b", reason: "r" }] }] } };
  assert.deepEqual(vettingOf(job, "py"), { course: "py", checked: 37, total: 39, staticallyOnly: 2 });
  assert.deepEqual(vettingOf({}, "py"), { course: "py", checked: 0, total: 0, staticallyOnly: 0 });
});

// A fake world: every command answers as `answers` says, keyed by stage.
function fake({ build = 0, validate = 0, sandbox = 0, tester = 0, runtime = true, summary = null } = {}) {
  const calls = [];
  const deps = {
    env: {},
    listModules: () => [{ id: "a", dir: "/m/a" }, { id: "b", dir: "/m/b" }],
    findRuntime: () => { if (!runtime) throw new Error("sandbox runtime not found at /rt"); return "/rt"; },
    readSummary: (file) => { calls.push(["read", file]); return summary; },
    run: async (cmd, args) => {
      calls.push([cmd, ...args]);
      if (args[0] === "build") return { status: build, stdout: "" };
      if (args[0] === "validate" && args[1] === "--sandbox") return { status: sandbox, stdout: sandbox ? "f:1: bad\n1 problems\n" : "ok: a — 3 lessons\nok: b — 1 lessons\n" };
      if (args[0] === "validate") return { status: validate, stdout: validate ? "f:1: bad\n1 problems\n" : "ok: a — 3 lessons, 2 should-fail answers\nok: b — 1 lessons\n" };
      return { status: tester, stdout: "course tester: quick run R1, seed 1\n" };
    },
  };
  return { deps, calls };
}

const statuses = (r) => r.stages.map((s) => [s.name, s.status]);

test("all clean: build, validate, the sandbox, then the tester; exit 0", async () => {
  const summary = { imports: [{ course: "a", checked: 3, total: 3, staticallyOnly: 0 }] };
  const { deps, calls } = fake({ summary });
  const r = await checkCourses(parseArgs(["--modules", "/m", "--results", "/res"]), deps);
  assert.deepEqual(statuses(r), [["build", "ok"], ["validate", "ok"], ["validate in the sandbox", "ok"], ["import and tester", "ok"]]);
  assert.equal(r.exit, 0);
  assert.deepEqual(r.imports, summary.imports);
  assert.equal(r.report, path.join("/res", "runs", "R1", "report.html"));
  const cmds = calls.filter((c) => c[0] !== "read").map((c) => c.slice(1, 3).join(" "));
  assert.deepEqual(cmds.slice(0, 3), ["build --locked", "validate /m/a", "validate --sandbox"]);
  assert.ok(calls.some((c) => c[0] === "read" && c[1] === path.join("/res", "runs", "R1", "summary.json")));
  assert.equal(r.stages[1].detail, "a — 3 lessons, 2 should-fail answers; b — 1 lessons");
});

test("only the named courses are checked, and an unknown one is a usage error", async () => {
  const { deps, calls } = fake();
  await checkCourses(parseArgs(["--course", "b", "--no-tester"]), deps);
  assert.ok(calls.some((c) => c.join(" ").endsWith("validate /m/b")));
  assert.ok(!calls.some((c) => c.includes("/m/a")));
  await assert.rejects(checkCourses(parseArgs(["--course", "zz"]), fake().deps), /no course zz/);
});

test("problems in any stage: exit 1, and every stage still runs", async () => {
  for (const which of ["validate", "sandbox", "tester"]) {
    const { deps } = fake({ [which]: 1 });
    const r = await checkCourses(parseArgs([]), deps);
    assert.equal(r.exit, 1, which);
    assert.equal(r.stages.length, 4, which);
    assert.equal(r.stages.filter((s) => s.status === "problems").length, 1, which);
  }
});

test("no sandbox runtime: the sandbox stage could not run, and the exit is 2", async () => {
  const { deps } = fake({ runtime: false });
  const r = await checkCourses(parseArgs(["--no-tester"]), deps);
  const s = r.stages.find((x) => x.name === "validate in the sandbox");
  assert.equal(s.status, "could not run");
  assert.match(s.detail, /sandbox runtime not found/);
  assert.equal(r.exit, 2);
});

test("a tester harness failure could not run (2); a failed build stops everything (2)", async () => {
  let r = await checkCourses(parseArgs([]), fake({ tester: 2 }).deps);
  assert.equal(r.stages[3].status, "could not run");
  assert.equal(r.exit, 2);
  r = await checkCourses(parseArgs([]), fake({ build: 101 }).deps);
  assert.deepEqual(statuses(r), [["build", "could not run"], ["validate", "could not run"], ["validate in the sandbox", "could not run"], ["import and tester", "could not run"]]);
  assert.equal(r.exit, 2);
});

test("--no-tester skips the tester, said so, and doesn't change the exit", async () => {
  const { deps, calls } = fake();
  const r = await checkCourses(parseArgs(["--no-tester"]), deps);
  assert.deepEqual(r.stages[3], { name: "import and tester", status: "skipped", detail: "--no-tester: not imported or played in a browser" });
  assert.equal(r.exit, 0);
  assert.ok(!calls.some((c) => String(c[1]).endsWith("run.mjs")));
});

test("TRAINER_BIN skips the build", async () => {
  const { deps, calls } = fake();
  deps.env = { TRAINER_BIN: "/bin/trainer" };
  const r = await checkCourses(parseArgs(["--no-tester"]), deps);
  assert.equal(r.stages[0].detail, "TRAINER_BIN=/bin/trainer");
  assert.ok(!calls.some((c) => c[1] === "build"));
  assert.ok(calls.some((c) => c[0] === "/bin/trainer" && c[1] === "validate"));
});

test("the report: one line per stage, the vetting, the result", async () => {
  const summary = { imports: [{ course: "a", checked: 2, total: 3, staticallyOnly: 1 }] };
  const r = await checkCourses(parseArgs(["--results", "/res"]), fake({ sandbox: 1, summary }).deps);
  const text = report(r);
  assert.match(text, /^course check$/m);
  assert.match(text, /^ {2}validate in the sandbox +problems +1 problems$/m);
  assert.match(text, /^ {2}import vetting +a: 2 of 3 lessons run against their solution, 1 checked statically only$/m);
  assert.match(text, /^ {2}tester report +\/res\/runs\/R1\/report\.html$/m);
  assert.match(text, /^result: problems found \(exit 1\)$/m);
  assert.match(report(await checkCourses(parseArgs([]), fake().deps)), /^result: ok \(exit 0\)$/m);
  assert.match(report(await checkCourses(parseArgs([]), fake({ runtime: false }).deps)), /^result: not every stage could run \(exit 2\)$/m);
});

test("validate that couldn't run is never problems: no sandbox start (1, no count), refusals (2), no exit", () => {
  let s = validateStage("v", { status: 1, stdout: "", stderr: "error: the sandbox runtime at /rt failed its check\n" });
  assert.deepEqual(s, { name: "v", status: "could not run", detail: "the sandbox runtime at /rt failed its check" });
  s = validateStage("v", { status: 2, stdout: "", stderr: "error: py: 3 should-fail answers not run: the sandbox was busy — run validate again\n" });
  assert.equal(s.status, "could not run");
  assert.match(s.detail, /sandbox was busy/);
  s = validateStage("v", { status: 2, stdout: "x:1: bad\n1 problems\n", stderr: "error: dl: 1 lesson's check not run: downloaded\n" });
  assert.equal(s.status, "could not run");
  assert.equal(s.detail, "dl: 1 lesson's check not run: downloaded; 1 problems");
  s = validateStage("v", { status: null, stdout: "", error: "trainer: spawn ENOENT" });
  assert.deepEqual(s, { name: "v", status: "could not run", detail: "trainer: spawn ENOENT" });
  assert.equal(validateStage("v", { status: 1, stdout: "f:1: bad\n1 problems\n" }).status, "problems");
});

test("a sandbox that won't start makes the course check exit 2", async () => {
  const { deps } = fake();
  const run = deps.run;
  deps.run = async (cmd, args) => (args[1] === "--sandbox" ? { status: 1, stdout: "", stderr: "error: runtime broken\n" } : run(cmd, args));
  const r = await checkCourses(parseArgs(["--no-tester"]), deps);
  assert.deepEqual(r.stages[2], { name: "validate in the sandbox", status: "could not run", detail: "runtime broken" });
  assert.equal(r.exit, 2);
});

test("a modules folder with no modules is a usage error", async () => {
  const { deps } = fake();
  deps.listModules = () => [];
  await assert.rejects(checkCourses(parseArgs(["--modules", "/empty"]), deps), /no modules in \/empty/);
});

test("one course reads as one course", async () => {
  const { deps } = fake();
  deps.listModules = () => [{ id: "a", dir: "/m/a" }];
  const r = await checkCourses(parseArgs([]), deps);
  assert.equal(r.stages[3].detail, "1 course imported and played clean and messy");
});

test("validate-course.mjs loads without Playwright: nothing it imports, however deep, names it", () => {
  const seen = new Set();
  const walk = (file) => {
    if (seen.has(file)) return;
    seen.add(file);
    const text = fs.readFileSync(file, "utf8");
    for (const [, spec] of text.matchAll(/^\s*import\s[^;]*?from\s+"([^"]+)"/gm)) {
      assert.ok(!spec.includes("playwright"), `${path.basename(file)} imports ${spec}`);
      if (spec.startsWith(".")) walk(path.resolve(path.dirname(file), spec));
    }
  };
  walk(fileURLToPath(new URL("../validate-course.mjs", import.meta.url)));
  assert.ok(seen.size > 1);
});
