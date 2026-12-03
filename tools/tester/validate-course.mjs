#!/usr/bin/env node
// The course check (Phase 20, course validator stage 1): one command that
// runs what already checks a course and reports it in one block.
//
//   1. build      `cargo build --locked --bin trainer` (default features),
//                 unless TRAINER_BIN names a binary
//   2. validate   `trainer validate`: structure, the starter fails, the
//                 solution passes, each should-fail answer fails
//   3. validate in the sandbox
//                 the same in the server's sandbox, as the server runs it
//   4. import and tester
//                 `node run.mjs --mode quick`: imports each course into a
//                 scratch server (the import's vetting), then plays it
//                 clean and messy in a browser
//
// Every stage runs even when an earlier one finds problems (only a failed
// build stops the rest). Exit 0: every stage ran and found nothing. 1:
// problems found. 2: a stage could not run, or bad arguments; a stage that
// could not run never counts as a pass. `--no-tester` leaves stage 4 out on
// purpose (no browser here), and the report says so.
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { listModules } from "./lib/catalogue.mjs";
import { findRuntime } from "./lib/server.mjs";
import { DEFAULT_RESULTS } from "./lib/results.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, "../..");

export const USAGE = `usage: node validate-course.mjs [--course ID]... [--modules DIR] [--no-tester] [--seed N] [--results DIR]`;

class Usage extends Error {}

/** The command line as options; throws a usage error on anything unknown. */
export function parseArgs(argv, { cwd = process.cwd() } = {}) {
  const o = { courses: [], modules: path.join(REPO, "modules"), tester: true, seed: null, results: null, help: false };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const value = () => {
      const v = argv[++i];
      if (v === undefined || v.startsWith("--")) throw new Usage(`${a} needs a value`);
      return v;
    };
    if (a === "--course") o.courses.push(value());
    else if (a === "--modules") o.modules = path.resolve(cwd, value());
    else if (a === "--no-tester") o.tester = false;
    else if (a === "--seed") {
      const v = value();
      if (!/^\d+$/.test(v) || Number(v) > 0xffffffff) throw new Usage(`--seed wants a whole number from 0 to 4294967295, not ${v}`);
      o.seed = Number(v);
    } else if (a === "--results") o.results = path.resolve(cwd, value());
    else if (a === "--help" || a === "-h") o.help = true;
    else throw new Usage(`unknown argument ${a}`);
  }
  return o;
}

/** The tester's arguments: quick mode (clean once, then messy), same scope. */
export function testerArgs(o) {
  const out = ["--mode", "quick", "--modules", o.modules];
  for (const c of o.courses) out.push("--course", c);
  if (o.seed !== null) out.push("--seed", String(o.seed));
  if (o.results) out.push("--results", o.results);
  return out;
}

/** The run folder's name, from the tester's first line. */
export function runIdFrom(stdout) {
  return /^course tester: \S+ run (\S+?),/m.exec(stdout)?.[1] ?? null;
}

/** `validate`'s output as one line: the problems counted, then each ok module. */
export function validateDetail(stdout) {
  const lines = stdout.split("\n");
  const problems = lines.map((l) => /^(\d+) problems$/.exec(l)).filter(Boolean).reduce((n, m) => n + Number(m[1]), 0);
  const ok = lines.filter((l) => l.startsWith("ok: ")).map((l) => l.slice(4));
  return [...(problems ? [`${problems} problems`] : []), ...ok].join("; ");
}

/** stderr's last `error:` line, without the prefix. */
function errorLine(stderr) {
  const lines = (stderr ?? "").split("\n").filter((l) => l.startsWith("error: "));
  return lines.length ? lines[lines.length - 1].slice(7) : null;
}

/**
 * A `validate` run's stage. 0: ok. 1 with a problem count: problems. 1
 * with none (the sandbox didn't start), 2 (checks it refused or turned
 * away, or a usage error), or no exit: it could not run, and never reads
 * as a pass or as problems alone.
 */
export function validateStage(name, r) {
  const detail = validateDetail(r.stdout ?? "");
  if (r.status === 0) return { name, status: "ok", detail };
  if (r.status === 1 && /^\d+ problems$/m.test(r.stdout ?? "")) return { name, status: "problems", detail };
  const why = r.error ?? errorLine(r.stderr) ?? `exit ${r.status ?? "none"}${r.signal ? ` (${r.signal})` : ""}`;
  return { name, status: "could not run", detail: detail ? `${why}; ${detail}` : why };
}

/**
 * Runs the stages and returns `{stages, imports, report, exit}`. `deps`
 * holds everything that touches the world, so the tests can fake it:
 * `run(cmd, args)` resolves to `{status, stdout}`, plus `env`,
 * `listModules`, `findRuntime` and `readSummary`.
 */
export async function checkCourses(o, deps) {
  const all = deps.listModules(o.modules);
  for (const c of o.courses) if (!all.some((m) => m.id === c)) throw new Usage(`no course ${c} in ${o.modules}`);
  const modules = o.courses.length ? all.filter((m) => o.courses.includes(m.id)) : all;
  if (!modules.length) throw new Usage(`no modules in ${o.modules}: --modules names the folder that holds them`);
  const dirs = modules.map((m) => m.dir);
  const stages = [];
  let imports = [], report = null;

  // 1. The binary.
  let bin = deps.env.TRAINER_BIN;
  if (bin) stages.push({ name: "build", status: "ok", detail: `TRAINER_BIN=${bin}` });
  else {
    const r = await deps.run("cargo", ["build", "--locked", "--bin", "trainer"], { cwd: REPO });
    if (r.status === 0) {
      const target = deps.env.CARGO_TARGET_DIR ? path.resolve(REPO, deps.env.CARGO_TARGET_DIR) : path.join(REPO, "target");
      bin = path.join(target, "debug", process.platform === "win32" ? "trainer.exe" : "trainer");
      stages.push({ name: "build", status: "ok", detail: bin });
    } else {
      stages.push({ name: "build", status: "could not run", detail: `cargo build failed (exit ${r.status})` });
      for (const name of ["validate", "validate in the sandbox", "import and tester"]) stages.push({ name, status: "could not run", detail: "the build failed" });
      return finish(stages, imports, report);
    }
  }

  // 2. validate, natively.
  stages.push(validateStage("validate", await deps.run(bin, ["validate", ...dirs])));

  // 3. validate in the sandbox.
  let runtime = null;
  try { runtime = deps.findRuntime(REPO); } catch (e) {
    stages.push({ name: "validate in the sandbox", status: "could not run", detail: String(e?.message ?? e) });
  }
  if (runtime) stages.push(validateStage("validate in the sandbox", await deps.run(bin, ["validate", "--sandbox", "--sandbox-runtime", runtime, ...dirs])));

  // 4. The import's vetting and the tester, clean and messy.
  const name = "import and tester";
  if (!o.tester) stages.push({ name, status: "skipped", detail: "--no-tester: not imported or played in a browser" });
  else {
    const r = await deps.run(process.execPath, [path.join(HERE, "run.mjs"), ...testerArgs(o)], { cwd: HERE });
    const id = runIdFrom(r.stdout ?? "");
    const runDir = id ? path.join(o.results ?? DEFAULT_RESULTS, "runs", id) : null;
    const summary = runDir ? deps.readSummary(path.join(runDir, "summary.json")) : null;
    imports = summary?.imports ?? [];
    if (runDir) report = path.join(runDir, "report.html");
    const problems = summary?.problems?.length;
    if (r.status === 0) stages.push({ name, status: "ok", detail: `${modules.length} course${modules.length === 1 ? "" : "s"} imported and played clean and messy` });
    else if (r.status === 1) stages.push({ name, status: "problems", detail: problems ? `${problems} problems` : "problems found" });
    else stages.push({ name, status: "could not run", detail: summary?.error ?? r.error ?? `the tester exited ${r.status ?? r.signal ?? "early"}` });
  }
  return finish(stages, imports, report);
}

function finish(stages, imports, report) {
  const exit = stages.some((s) => s.status === "could not run") ? 2 : stages.some((s) => s.status === "problems") ? 1 : 0;
  return { stages, imports, report, exit };
}

/** The closing block. */
export function report(r) {
  const w = Math.max(...r.stages.map((s) => s.name.length), "import vetting".length) + 2;
  const out = ["course check"];
  for (const s of r.stages) out.push(`  ${s.name.padEnd(w)}${s.status.padEnd(15)}${s.detail}`.trimEnd());
  for (const v of r.imports) {
    const statically = v.staticallyOnly ? `, ${v.staticallyOnly} checked statically only` : "";
    out.push(`  ${"import vetting".padEnd(w)}${v.course}: ${v.checked} of ${v.total} lessons run against their solution${statically}`);
  }
  if (r.report) out.push(`  ${"tester report".padEnd(w)}${r.report}`);
  const result = { 0: "ok", 1: "problems found", 2: "not every stage could run" }[r.exit];
  out.push(`result: ${result} (exit ${r.exit})`);
  return out.join("\n");
}

/** Runs `cmd`, its output shown as it comes and both streams kept. */
function run(cmd, args, { cwd } = {}) {
  return new Promise((resolve) => {
    const child = spawn(cmd, args, { cwd, stdio: ["ignore", "pipe", "pipe"] });
    let stdout = "", stderr = "";
    child.stdout.on("data", (b) => { stdout += b; process.stdout.write(b); });
    child.stderr.on("data", (b) => { stderr += b; process.stderr.write(b); });
    child.on("error", (e) => resolve({ status: null, stdout, stderr, error: `${cmd}: ${e.message}` }));
    child.on("close", (status, signal) => resolve({ status, signal, stdout, stderr }));
  });
}

function readSummary(file) {
  try { return JSON.parse(fs.readFileSync(file, "utf8")); } catch { return null; }
}

export async function main(argv) {
  let o;
  try { o = parseArgs(argv); } catch (e) {
    if (e instanceof Usage) { console.error(`validate-course.mjs: ${e.message}\n${USAGE}`); return 2; }
    throw e;
  }
  if (o.help) { console.log(USAGE); return 0; }
  let r;
  try {
    r = await checkCourses(o, { run, env: process.env, listModules, findRuntime, readSummary });
  } catch (e) {
    if (e instanceof Usage) { console.error(`validate-course.mjs: ${e.message}\n${USAGE}`); return 2; }
    throw e;
  }
  console.log(`\n${report(r)}`);
  return r.exit;
}

if (process.argv[1] && import.meta.url === pathToFileURL(fs.realpathSync(process.argv[1])).href) {
  main(process.argv.slice(2)).then((code) => process.exit(code), (e) => { console.error(e?.stack ?? e); process.exit(2); });
}
