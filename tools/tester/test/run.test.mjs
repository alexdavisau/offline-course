// Pure: the run command's arguments.
import { test } from "node:test";
import assert from "node:assert/strict";
import path from "node:path";
import { parseArgs, insideRepo, MODES, DEFAULT_RESULTS, recordHistory, gitCommit } from "../run.mjs";

test("defaults: quick, every course, time seed, results under ~/.local/share, short host name", () => {
  const o = parseArgs([], { cwd: "/x", hostname: "Alexs-MBP.local" });
  assert.equal(o.mode, "quick");
  assert.deepEqual(o.courses, []);
  assert.equal(o.seed, null);
  assert.equal(o.results, DEFAULT_RESULTS);
  assert.match(o.results, /\.local[\\/]share[\\/]trainer-tester$/);
  assert.equal(o.machine, "Alexs-MBP");
  assert.equal(o.headed, false);
});

test("every flag, paths resolved against the working directory", () => {
  const o = parseArgs(["--mode", "full", "--course", "a", "--course", "b", "--seed", "42", "--target", "http://127.0.0.1:9", "--results", "r", "--machine", "m", "--headed", "--modules", "mods"], { cwd: "/w" });
  assert.deepEqual(o, { mode: "full", courses: ["a", "b"], seed: 42, target: "http://127.0.0.1:9", allowRemote: false, results: path.resolve("/w", "r"), machine: "m", headed: true, modules: path.resolve("/w", "mods"), help: false });
});

test("--allow-remote-target sets allowRemote; it is off by default", () => {
  assert.equal(parseArgs(["--target", "http://10.0.0.5:18747", "--allow-remote-target"]).allowRemote, true);
  assert.equal(parseArgs(["--target", "http://10.0.0.5:18747"]).allowRemote, false);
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

test("recordHistory: history that can't be written is a warning, not a crash", async () => {
  const fs = await import("node:fs");
  const os = await import("node:os");
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "tester-rec-"));
  fs.mkdirSync(path.join(dir, "history.db")); // a folder where the db should be
  const s = { run_id: "r", machine: "m", mode: "full", status: "ok", ended_ms: 1, steps: [{ pass: "clean", course: "c", lesson: "l", step: "check", clicks: 1, ms: 5, serverMs: null, ok: true }] };
  const out = recordHistory(path.join(dir, "history.db"), s, "m");
  assert.equal(s.status, "ok");
  assert.match(out.error, /\S/);
  assert.deepEqual([out.added, out.comparison, out.trend], [0, null, null]);
  const good = recordHistory(path.join(dir, "ok.db"), s, "m");
  assert.equal(good.error, null);
  assert.equal(good.added, 1);
  assert.equal(good.comparison.building, true);
  fs.rmSync(dir, { recursive: true });
});

test("gitCommit: TESTER_COMMIT wins; outside a git checkout it is null, not a crash", async () => {
  const fs = await import("node:fs");
  const os = await import("node:os");
  assert.equal(gitCommit({ env: { TESTER_COMMIT: " abc1234 " } }), "abc1234");
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "tester-nogit-"));
  try {
    assert.equal(gitCommit({ env: {}, repo: dir }), null);
    assert.equal(gitCommit({ env: { TESTER_COMMIT: "  " }, repo: dir }), null);
  } finally { fs.rmSync(dir, { recursive: true }); }
});
