// Real binary and browser: the run command end to end over the `greet`
// fixture. A quick run is ok and leaves summary.json and report.html; a
// live target is refused before anything happens; Ctrl-C leaves the run
// folder `interrupted`, no scratch server and no scratch data (Review Focus 2).
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { DatabaseSync } from "node:sqlite";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "../../..");
const runJs = path.resolve(here, "../run.mjs");
const tmps = [];
const tmp = () => { const d = fs.mkdtempSync(path.join(os.tmpdir(), "trainer-tester-run-")); tmps.push(d); return d; };
test.after(() => { for (const d of tmps) fs.rmSync(d, { recursive: true, force: true }); });

// Runs run.mjs from the repo root; `onLine(line, child)` sees each stdout line.
function run(args, { onLine } = {}) {
  return new Promise((resolve) => {
    const child = spawn(process.execPath, [runJs, ...args], { cwd: repo, env: { ...process.env, TESTER_LIVE_HOSTS: "trainer.example.org,192.0.2.22" }, stdio: ["ignore", "pipe", "pipe"] });
    let out = "", err = "", buf = "";
    child.stdout.on("data", (d) => {
      out += d; buf += d;
      const lines = buf.split("\n"); buf = lines.pop();
      for (const l of lines) onLine?.(l, child);
    });
    child.stderr.on("data", (d) => { err += d; });
    child.on("exit", (code, signal) => resolve({ code, signal, out, err }));
  });
}

const runFolders = (results) => { try { return fs.readdirSync(path.join(results, "runs")); } catch { return []; } };
const summaryOf = (results) => {
  const [dir] = runFolders(results);
  return { dir: path.join(results, "runs", dir), s: JSON.parse(fs.readFileSync(path.join(results, "runs", dir, "summary.json"), "utf8")) };
};
const alive = (pid) => { try { process.kill(pid, 0); return true; } catch { return false; } };

test("a quick run over greet exits 0 with an ok summary and a report", { timeout: 1_800_000 }, async () => {
  const results = tmp();
  const r = await run(["--modules", "tests/fixtures_courses", "--course", "greet", "--mode", "quick", "--results", results, "--machine", "e2e", "--seed", "7"]);
  assert.equal(r.code, 0, r.out + r.err);
  assert.equal(runFolders(results).length, 1);
  const { dir, s } = summaryOf(results);
  assert.equal(s.status, "ok", JSON.stringify(s.problems, null, 1));
  assert.equal(s.mode, "quick");
  assert.equal(s.seed, 7);
  assert.equal(s.machine, "e2e");
  assert.deepEqual(s.courses.map((c) => [c.id, c.played]), [["greet", 2]]);
  assert.deepEqual(s.courses[0].not_played.map((n) => n.lesson), ["tidy"]);
  assert.deepEqual([...new Set(s.steps.map((x) => x.pass))].sort(), ["clean", "messy"]);
  assert.deepEqual(Object.keys(s.throttle).sort(), ["clean", "messy", "monkey"]);
  assert.ok(fs.statSync(path.join(dir, "report.html")).size > 0);
  // The summary block: played, not played, problems, comparison, report path.
  assert.match(r.out, /seed 7/);
  assert.match(r.out, /played\s+2 lessons/);
  assert.match(r.out, /not played\s+1/);
  assert.match(r.out, /problems\s+none/);
  assert.match(r.out, /quick run: not compared/);
  assert.ok(r.out.includes(path.join(dir, "report.html")), r.out);
  // A quick run's timings never enter the history.
  const db = path.join(results, "history.db");
  if (fs.existsSync(db)) {
    const h = new DatabaseSync(db);
    assert.equal(h.prepare("SELECT count(*) AS n FROM steps").get().n, 0);
    h.close();
  }
});

test("a live or :4747 target is refused with exit 2 before anything is made", { timeout: 60_000 }, async () => {
  for (const target of ["http://127.0.0.1:8747", "http://localhost:4747/", "https://trainer.example.org", "http://192.0.2.22:9999", "http://[::ffff:192.0.2.22]:443", "http://10.0.0.5:18747"]) {
    const results = tmp();
    const t0 = Date.now();
    const r = await run(["--target", target, "--results", results]);
    assert.equal(r.code, 2, `${target}: ${r.out}${r.err}`);
    assert.match(r.err, /refusing/);
    assert.ok(Date.now() - t0 < 10_000, `${target} took ${Date.now() - t0} ms`);
    assert.deepEqual(fs.readdirSync(results), [], `${target} wrote results`);
  }
  // --allow-remote-target lets a remote scratch server through, never a live one.
  const results = tmp();
  const r = await run(["--target", "http://192.0.2.22:18747", "--allow-remote-target", "--results", results]);
  assert.equal(r.code, 2, r.out + r.err);
  assert.match(r.err, /refusing .*live address/);
  assert.deepEqual(fs.readdirSync(results), []);
});

test("Ctrl-C mid-run: run folder interrupted, scratch server gone, its data deleted, no history", { timeout: 1_800_000 }, async () => {
  const results = tmp();
  let server = null, sent = false;
  const r = await run(["--modules", "tests/fixtures_courses", "--course", "greet", "--mode", "quick", "--results", results], {
    onLine: (line, child) => {
      const m = /^scratch server (\S+) \(pid (\d+), data (.+)\)$/.exec(line);
      if (m) server = { url: m[1], pid: Number(m[2]), data: m[3] };
      // Once a pass is under way, as a person pressing Ctrl-C would.
      if (!sent && /^clean 1\/1 /.test(line)) { sent = true; child.kill("SIGINT"); }
    },
  });
  assert.ok(sent, `never reached the clean pass: ${r.out}${r.err}`);
  assert.ok(server, r.out);
  assert.equal(r.code, 2, r.out + r.err);
  const { s } = summaryOf(results);
  assert.equal(s.status, "interrupted");
  assert.equal(alive(server.pid), false, `scratch server ${server.pid} still running`);
  assert.equal(fs.existsSync(server.data), false, `scratch data ${server.data} still there`);
  const db = path.join(results, "history.db");
  if (fs.existsSync(db)) {
    const h = new DatabaseSync(db);
    assert.equal(h.prepare("SELECT count(*) AS n FROM steps").get().n, 0);
    h.close();
  }
});

test("the scratch server dying mid-run: status server-died, exit 1, the problem recorded, no history", { timeout: 1_800_000 }, async () => {
  const results = tmp();
  let server = null, killed = false;
  const r = await run(["--modules", "tests/fixtures_courses", "--course", "greet", "--mode", "quick", "--results", results], {
    onLine: (line) => {
      const m = /^scratch server (\S+) \(pid (\d+), data (.+)\)$/.exec(line);
      if (m) server = { pid: Number(m[2]), data: m[3] };
      if (!killed && server && /^clean 1\/1 /.test(line)) { killed = true; process.kill(server.pid, "SIGKILL"); }
    },
  });
  assert.ok(killed, r.out + r.err);
  assert.equal(r.code, 1, r.out + r.err);
  const { s } = summaryOf(results);
  assert.equal(s.status, "server-died");
  assert.ok(s.problems.some((p) => p.kind === "server exited"), JSON.stringify(s.problems, null, 1));
  // What the clean pass recorded before it is still there.
  assert.ok(s.steps.some((x) => x.pass === "clean" && x.step === "check"));
  assert.equal(fs.existsSync(server.data), false);
  const db = path.join(results, "history.db");
  if (fs.existsSync(db)) {
    const h = new DatabaseSync(db);
    assert.equal(h.prepare("SELECT count(*) AS n FROM steps").get().n, 0);
    h.close();
  }
});
