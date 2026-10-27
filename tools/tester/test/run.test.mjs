// Pure: the run command's arguments.
import { test } from "node:test";
import assert from "node:assert/strict";
import path from "node:path";
import { parseArgs, insideRepo, MODES, DEFAULT_RESULTS } from "../run.mjs";

test("defaults: quick, every course, time seed, results under ~/.local/share, short host name", () => {
  const o = parseArgs([], { cwd: "/x", hostname: "Alexs-MBP.local" });
  assert.equal(o.mode, "quick");
  assert.deepEqual(o.courses, []);
  assert.equal(o.seed, null);
  assert.equal(o.results, DEFAULT_RESULTS);
  assert.match(o.results, /\.local\/share\/trainer-tester$/);
  assert.equal(o.machine, "Alexs-MBP");
  assert.equal(o.headed, false);
});

test("every flag, paths resolved against the working directory", () => {
  const o = parseArgs(["--mode", "full", "--course", "a", "--course", "b", "--seed", "42", "--target", "http://127.0.0.1:9", "--results", "r", "--machine", "m", "--headed", "--modules", "mods"], { cwd: "/w" });
  assert.deepEqual(o, { mode: "full", courses: ["a", "b"], seed: 42, target: "http://127.0.0.1:9", results: "/w/r", machine: "m", headed: true, modules: "/w/mods", help: false });
});

test("bad arguments are refused", () => {
  for (const argv of [["--mode", "all"], ["--seed", "-1"], ["--seed", "1.5"], ["--seed", "99999999999"], ["--course"], ["--course", "--headed"], ["--nope"]]) {
    assert.throws(() => parseArgs(argv), /needs a value|unknown|whole number/, argv.join(" "));
  }
});

test("modes: quick is clean once and messy; full is clean three times, messy and monkey", () => {
  assert.deepEqual(MODES.quick, { clean: 1, messy: true, monkey: false });
  assert.deepEqual(MODES.full, { clean: 3, messy: true, monkey: true });
});

test("results inside the repo are refused", () => {
  assert.equal(insideRepo("/r", "/r"), true);
  assert.equal(insideRepo("/r/out", "/r"), true);
  assert.equal(insideRepo("/r2/out", "/r"), false);
  assert.equal(insideRepo(path.resolve("/elsewhere"), "/r"), false);
});
