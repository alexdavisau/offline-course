#!/usr/bin/env node
// The course tester's one command (design §3). Builds and starts a scratch
// server (or uses --target), imports the courses, plays them in the browser
// pass by pass with one fresh learner per course per pass, then writes the
// run folder (summary.json, report.html, problem screenshots and traces),
// adds a full run's clean timings to history.db and prints a short summary.
// Exit 0: no problems. 1: problems found. 2: the harness itself failed
// (arguments, build, server, setup) or the run was interrupted.
import { spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { assertScratchTarget } from "./lib/guard.mjs";
import { buildTrainer, startScratchServer } from "./lib/server.mjs";
import { setupCourses, createLearner, storyBestPath } from "./lib/setup.mjs";
import { listModules, listLessons } from "./lib/catalogue.mjs";
import { Recorder } from "./lib/recorder.mjs";
import { Act, Hang, signIn } from "./lib/act.mjs";
import { newRunFolder, writeSummary, markInterrupted, prune } from "./lib/results.mjs";
import { History } from "./lib/history.mjs";
import { compare, NEEDED } from "./lib/compare.mjs";
import { renderReport } from "./lib/report.mjs";
import { runClean, readSolutions } from "./passes/clean.mjs";
import { runMessy } from "./passes/messy.mjs";
import { runMonkey, monkeyScreens } from "./passes/monkey.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, "../..");

// What each mode plays (design §11): clean repeats, messy, monkey.
export const MODES = {
  quick: { clean: 1, messy: true, monkey: false },
  full: { clean: 3, messy: true, monkey: true },
  clean: { clean: 1, messy: false, monkey: false },
  messy: { clean: 0, messy: true, monkey: false },
  monkey: { clean: 0, messy: false, monkey: true },
};
export const DEFAULT_RESULTS = path.join(os.homedir(), ".local", "share", "trainer-tester");
const PHONE = { width: 390, height: 844 }; // the monkey's second width (§5)
const MONKEY_SECS = 30;
const KEEP_RUNS = 30;

export const USAGE = `usage: node run.mjs [--mode quick|full|clean|messy|monkey] [--course ID]... [--seed N]
                   [--target URL [--allow-remote-target]] [--results DIR] [--machine NAME] [--headed] [--modules DIR]`;

class Usage extends Error {}
class ServerDied extends Error {
  constructor(e) { super(`the scratch server exited (code ${e.code}, signal ${e.signal})`); this.exit = e; }
}
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** The command line as options; throws a usage error on anything unknown. */
export function parseArgs(argv, { cwd = process.cwd(), hostname = os.hostname() } = {}) {
  const o = {
    mode: "quick", courses: [], seed: null, target: null, allowRemote: false, results: DEFAULT_RESULTS,
    machine: hostname.split(".")[0] || "unknown", headed: false, modules: path.join(REPO, "modules"), help: false,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const value = () => {
      const v = argv[++i];
      if (v === undefined || v.startsWith("--")) throw new Usage(`${a} needs a value`);
      return v;
    };
    if (a === "--mode") { o.mode = value(); if (!MODES[o.mode]) throw new Usage(`unknown mode ${o.mode}`); }
    else if (a === "--course") o.courses.push(value());
    else if (a === "--seed") {
      const v = value();
      if (!/^\d+$/.test(v) || Number(v) > 0xffffffff) throw new Usage(`--seed wants a whole number from 0 to 4294967295, not ${v}`);
      o.seed = Number(v);
    } else if (a === "--target") o.target = value();
    else if (a === "--allow-remote-target") o.allowRemote = true;
    else if (a === "--results") o.results = path.resolve(cwd, value());
    else if (a === "--machine") o.machine = value();
    else if (a === "--modules") o.modules = path.resolve(cwd, value());
    else if (a === "--headed") o.headed = true;
    else if (a === "--help" || a === "-h") o.help = true;
    else throw new Usage(`unknown argument ${a}`);
  }
  return o;
}

/** Whether `dir` is the repo or inside it (results never go there, §7). */
export function insideRepo(dir, repo = REPO) {
  const rel = path.relative(repo, dir);
  return rel === "" || (!rel.startsWith("..") && !path.isAbsolute(rel));
}

/**
 * The commit for the summary: `TESTER_COMMIT` when set (the nightly image has
 * no `.git`), else the repo's short HEAD (`+dirty` with tracked changes),
 * else null.
 */
export function gitCommit({ env = process.env, repo = REPO } = {}) {
  if (env.TESTER_COMMIT?.trim()) return env.TESTER_COMMIT.trim();
  const head = spawnSync("git", ["rev-parse", "--short", "HEAD"], { cwd: repo, encoding: "utf8" });
  if (head.status !== 0) return null;
  const dirty = spawnSync("git", ["status", "--porcelain", "--untracked-files=no"], { cwd: repo, encoding: "utf8" });
  return head.stdout.trim() + (dirty.stdout?.trim() ? "+dirty" : "");
}

// Per pass, the recorders' run-limit waits added together.
const noThrottle = () => ({ waits: 0, seconds: 0, byCourse: {} });
function addThrottle(into, t) {
  into.waits += t.waits;
  into.seconds = Math.round((into.seconds + t.seconds) * 10) / 10;
  for (const [c, x] of Object.entries(t.byCourse)) {
    const y = (into.byCourse[c] ??= { waits: 0, seconds: 0 });
    y.waits += x.waits; y.seconds = Math.round((y.seconds + x.seconds) * 10) / 10;
  }
}

// The run's state, shared with the signal handler.
const state = { dir: null, server: null, browser: null, interrupted: false, final: false };

async function onSignal(sig) {
  if (state.interrupted) return;
  state.interrupted = true;
  console.error(`\n${sig}: stopping the scratch server and marking the run interrupted`);
  // Let the server's own hook see this signal first: stop() removes it, and
  // a hook left as the sole listener would exit the process (server.mjs).
  await new Promise((r) => setImmediate(r));
  try { await state.server?.stop(); } catch { /* the server's own hook already killed it */ }
  try { await Promise.race([state.browser?.close(), sleep(5000)]); } catch { /* going anyway */ }
  if (state.dir && !state.final) markInterrupted(state.dir);
  console.error(`interrupted: ${state.dir ?? "no run folder yet"}`);
  process.exit(2);
}

/** Runs the command; resolves to the exit code. */
export async function main(argv) {
  let opts;
  try {
    opts = parseArgs(argv);
    if (opts.help) { console.log(USAGE); return 0; }
    // Before anything is built, written or requested (design A1).
    if (opts.allowRemote && !opts.target) throw new Usage("--allow-remote-target needs --target");
    if (opts.target) assertScratchTarget(opts.target, { allowRemote: opts.allowRemote });
    if (insideRepo(opts.results)) throw new Usage(`results must not go inside the repo: ${opts.results}`);
  } catch (e) {
    console.error(`run.mjs: ${e.message}`);
    if (e instanceof Usage) console.error(USAGE);
    return 2;
  }
  const mode = MODES[opts.mode];
  const allowRemote = opts.allowRemote; // only ever with --target: the scratch server is loopback
  const seed = opts.seed ?? Date.now() % 0x7fffffff;

  // Which courses: every module, or those named.
  let catalogue;
  try {
    const all = listModules(opts.modules);
    const unknown = opts.courses.filter((id) => !all.some((m) => m.id === id));
    if (unknown.length) throw new Error(`no such course in ${opts.modules}: ${unknown.join(", ")}`);
    catalogue = all.filter((m) => !opts.courses.length || opts.courses.includes(m.id)).map((m) => ({ ...m, lessons: listLessons(m.dir) }));
  } catch (e) {
    console.error(`run.mjs: ${e.message}`);
    return 2;
  }

  process.on("SIGINT", onSignal);
  process.on("SIGTERM", onSignal);

  const started = Date.now();
  state.dir = newRunFolder(opts.results, opts.machine, started);
  const summary = {
    run_id: path.basename(state.dir), machine: opts.machine, commit: gitCommit(), mode: opts.mode, seed,
    target: opts.target, started_ms: started, ended_ms: null, status: "running",
    courses: [], imports: [], problems: [], steps: [], throttle: { clean: noThrottle(), messy: noThrottle(), monkey: noThrottle() },
    mistakes: [], monkey: [],
  };
  const save = () => { if (!state.interrupted) writeSummary(state.dir, summary); };
  save();
  console.log(`course tester: ${opts.mode} run ${summary.run_id}, seed ${seed}${opts.seed === null ? " (replay with --seed " + seed + ")" : ""}`);

  // ---------- the harness: server, setup ----------
  let url, admin, installed, bestPaths = {};
  try {
    let bin;
    if (opts.target) {
      url = opts.target.replace(/\/$/, "");
      admin = { username: process.env.TESTER_ADMIN_USER, password: process.env.TESTER_ADMIN_PASSWORD };
      if (!admin.username || !admin.password) throw new Error("--target needs TESTER_ADMIN_USER and TESTER_ADMIN_PASSWORD (the target's admin) in the environment");
      bin = process.env.TRAINER_BIN || path.join(REPO, "target", "tester", "debug", "trainer");
      if (!fs.existsSync(bin)) throw new Error(`--target packs courses with ${bin}, which isn't there: set TRAINER_BIN`);
    } else {
      bin = buildTrainer(REPO);
      if (state.interrupted) return 2;
      state.server = await startScratchServer({ bin, repo: REPO });
      url = state.server.url;
      admin = { username: state.server.adminUser, password: state.server.adminPassword };
      console.log(`scratch server ${url} (pid ${state.server.pid}, data ${state.server.dataDir})`);
    }
    const setup = await setupCourses({ url, admin, bin, modules: catalogue, allowRemote });
    installed = new Set(setup.installed);
    summary.imports = setup.vetting;
    for (const p of setup.problems) summary.problems.push({ ...p, pass: "setup", seed, lesson: null, step: "import" });
    // An adventure's best path, from its scene files as the engine reads them.
    if (mode.clean || mode.messy) {
      for (const c of catalogue.filter((x) => installed.has(x.id))) {
        for (const l of c.lessons.filter((x) => x.workArea === "story")) {
          try { bestPaths[`${c.id}/${l.key}`] = await storyBestPath({ url, admin, moduleId: c.id, key: l.key, allowRemote }); }
          catch (e) { summary.problems.push({ kind: "no best path", pass: "setup", seed, course: c.id, lesson: l.key, step: "best path", detail: String(e?.message ?? e) }); }
        }
      }
    }
    // Playwright's own Ctrl-C handler would exit before the run is marked
    // interrupted; this command's handler closes the browser itself.
    state.browser = await chromium.launch({ channel: process.platform === "darwin" ? "chrome" : undefined, headless: !opts.headed, handleSIGINT: false, handleSIGTERM: false });
  } catch (e) {
    if (state.interrupted) return 2;
    console.error(`run.mjs: the harness failed: ${e?.message ?? e}`);
    summary.status = "harness-failed";
    summary.error = String(e?.message ?? e);
    summary.ended_ms = Date.now();
    save();
    state.final = true;
    await shutdown();
    return 2;
  }

  // ---------- the passes ----------
  const playable = catalogue.filter((c) => installed.has(c.id));
  const solutions = readSolutions(playable, null); // an unreadable one: `no solution` in every pass
  const artifactsDir = path.join(state.dir, "artifacts");
  const results = {}; // per pass label: {played, notPlayed, failed, courses}
  let died = null, exitedAs = null;
  let learners = 0;
  state.server?.exited.then((e) => { exitedAs = e; });
  const death = state.server
    ? state.server.exited.then((e) => { if (!state.final && !state.interrupted) return e; return new Promise(() => {}); })
    : new Promise(() => {});

  // One fresh learner, signed in through the UI, in a fresh browser
  // context with its own Recorder (its sign-in state is never reset).
  async function session({ pass, label, throttleKey, course, viewport, fn, repeat = null }) {
    const username = `tester-${pass}-${++learners}-${crypto.randomBytes(3).toString("hex")}`;
    const password = crypto.randomBytes(18).toString("base64url");
    const invite = await createLearner({ url, admin, username, allowRemote });
    const context = await state.browser.newContext(viewport ? { viewport } : {});
    const page = await context.newPage();
    const recorder = new Recorder().attach(page, { pass: label, seed: pass === "clean" ? null : seed, artifactsDir });
    const act = new Act(page, recorder, { baseUrl: url, allowRemote });
    const work = (async () => {
      await recorder.begin("sign in", { course: course ?? null });
      try { await signIn(act, invite, password); } finally { await recorder.end(); }
      return fn({ page, recorder, act });
    })();
    work.catch(() => {});
    let out = null;
    try {
      out = await Promise.race([work, death.then((e) => { throw new ServerDied(e); })]);
    } catch (e) {
      if (e instanceof ServerDied) {
        // The step under way is the problem; what the dying page does next isn't.
        died = e.exit;
        const keepProblems = recorder.problems.length;
        const keepSteps = recorder.steps.length + (recorder.open ? 1 : 0);
        recorder.problem({ kind: "server exited", detail: e.message });
        await context.close().catch(() => {});
        await work.catch(() => {});
        recorder.problems.splice(keepProblems + 1);
        recorder.steps.splice(keepSteps);
        out = null;
      } else if (!state.interrupted) {
        // Sign-in or the pass itself threw (the passes catch per lesson).
        if (!(e instanceof Hang)) recorder.problem({ kind: "tester-error", course, detail: String(e?.message ?? e) });
        out = null;
      }
    } finally {
      await recorder.close().catch(() => {});
      await context.close().catch(() => {});
    }
    for (const s of recorder.steps) summary.steps.push(repeat ? { ...s, repeat } : s);
    summary.problems.push(...recorder.problems);
    addThrottle(summary.throttle[throttleKey], recorder.throttle);
    save();
    return { out, recorder };
  }

  // A clean or messy pass: one learner per course (the run limit is per learner).
  async function lessonPass(pass, repeat, of) {
    const label = pass;
    const r = (results[repeat > 1 ? `${pass} ${repeat}` : pass] = { played: [], notPlayed: [], failed: [], courses: [] });
    for (const c of playable) {
      if (died || state.interrupted) return;
      const t0 = Date.now();
      const cat = [c];
      const { out, recorder } = await session({
        pass, label, throttleKey: pass, course: c.id, repeat: pass === "clean" ? repeat : null,
        fn: ({ page, recorder, act }) => pass === "clean"
          ? runClean({ page, recorder, act, catalogue: cat, solutions, bestPaths })
          : runMessy({ page, recorder, act, catalogue: cat, solutions, bestPaths, seed }),
      });
      if (out) {
        r.played.push(...out.played); r.notPlayed.push(...out.notPlayed); r.failed.push(...out.failed);
        if (out.mistakes) summary.mistakes.push(...out.mistakes);
      } else for (const l of c.lessons) r.failed.push({ course: c.id, lesson: l.key, reason: died ? "the server exited" : "the pass stopped" });
      r.courses.push(...recorder.courses().filter((x) => x.course === c.id));
      const n = (xs) => xs.filter((x) => x.course === c.id).length;
      const tag = pass === "clean" ? `clean ${repeat}/${of}` : pass;
      console.log(`${tag} ${c.id}: ${n(r.played)} played, ${n(r.notPlayed)} not played, ${n(r.failed)} failed, ${recorder.problems.length} problems (${Math.round((Date.now() - t0) / 1000)} s)`);
    }
  }

  // The monkey, at desktop width and, in a second learner, at phone width.
  async function monkeyPass(viewport) {
    if (died || state.interrupted) return;
    const screens = monkeyScreens(playable);
    const label = viewport ? "monkey 390 px" : "monkey";
    const t0 = Date.now();
    const { out, recorder } = await session({
      pass: "monkey", label, throttleKey: "monkey", viewport,
      fn: ({ page, recorder, act }) => runMonkey({ page, recorder, act, seed, seconds: MONKEY_SECS, screens }),
    });
    if (out) summary.monkey.push({ width: viewport?.width ?? "desktop", screens: out.screens });
    console.log(`${label}: ${screens.length} screens, ${recorder.problems.length} problems (${Math.round((Date.now() - t0) / 1000)} s)`);
  }

  // A crash in the tester itself: what was recorded stays, marked interrupted.
  const crashed = async (e) => {
    console.error(`run.mjs: the tester crashed: ${e?.stack ?? e}`);
    summary.error = String(e?.message ?? e);
    summary.ended_ms = Date.now();
    save();
    markInterrupted(state.dir);
    state.final = true;
    await shutdown();
    return 2;
  };

  try {
    for (let i = 1; i <= mode.clean; i++) await lessonPass("clean", i, mode.clean);
    if (mode.messy) await lessonPass("messy", 1, 1);
    if (mode.monkey) { await monkeyPass(null); await monkeyPass(PHONE); }
  } catch (e) {
    if (state.interrupted) return 2;
    // The server going between two steps (creating a learner) fails a
    // request before its exit is seen: give that a moment to arrive.
    if (state.server && !died) await Promise.race([state.server.exited, sleep(2000)]);
    if (exitedAs && !died) {
      died = exitedAs;
      summary.problems.push({ kind: "server exited", pass: "server", seed, course: null, lesson: null, step: null, detail: `${new ServerDied(exitedAs).message}: ${e?.message ?? e}` });
    } else return crashed(e);
  }
  if (state.interrupted) return 2;

  // ---------- results ----------
  for (const l of state.server?.logLines ?? []) summary.problems.push({ kind: "server panic", pass: "server", seed, course: null, lesson: null, step: null, detail: l });
  summary.ended_ms = Date.now();
  summary.status = died ? "server-died" : summary.problems.length ? "problems" : "ok";
  summary.courses = courseRows(catalogue, installed, results);
  summary.results = Object.fromEntries(Object.entries(results).map(([k, v]) => [k, { played: v.played.length, notPlayed: v.notPlayed.length, failed: v.failed.length }]));
  state.final = true; // from here an interrupt changes nothing: the run is complete
  save();

  const { added, comparison, trend, error } = recordHistory(path.join(opts.results, "history.db"), summary, opts.machine);
  summary.history_rows = added;
  if (error) summary.history_error = error;
  summary.comparison = comparison;
  writeSummary(state.dir, summary);
  const report = path.join(state.dir, "report.html");
  fs.writeFileSync(report, renderReport(summary, comparison, trend, { dir: state.dir }));
  prune(opts.results, KEEP_RUNS);
  await shutdown();

  printSummary(summary, results, comparison, report);
  return summary.status === "ok" ? 0 : summary.status === "problems" || summary.status === "server-died" ? 1 : 2;
}

/**
 * Adds a finished run to history.db, then compares (a full run) and reads
 * the trend. The run is final by now, so a history that can't be opened or
 * written (say, locked past its busy timeout by another run) is `error`, a
 * warning: the run keeps its status and its report.
 */
export function recordHistory(dbPath, summary, machine) {
  let history = null;
  try {
    history = new History(dbPath);
    const added = history.addRun(summary); // 0 unless a full run that finished
    const comparison = summary.mode === "full" ? compare(summary, history, machine) : null;
    return { added, comparison, trend: history.trend(machine), error: null };
  } catch (e) {
    return { added: 0, comparison: null, trend: null, error: `history.db: ${e?.message ?? e}` };
  } finally {
    try { history?.close(); } catch { /* already reported */ }
  }
}

async function shutdown() {
  await state.browser?.close().catch(() => {});
  await state.server?.stop().catch(() => {});
}

// One row per course for the report, from the first lesson pass that ran.
function courseRows(catalogue, installed, results) {
  const main = results.clean ?? results.messy ?? null;
  return catalogue.map((c) => {
    if (!installed.has(c.id)) return { id: c.id, played: 0, not_played: [{ lesson: "(all)", reason: "the import failed" }], failed: [], clicks: null, ms: null };
    if (!main) return { id: c.id, played: null, not_played: [], failed: [], clicks: null, ms: null };
    const mine = (xs) => xs.filter((x) => x.course === c.id);
    const totals = main.courses.find((x) => x.course === c.id);
    return {
      id: c.id, played: mine(main.played).length,
      not_played: mine(main.notPlayed).map((n) => ({ lesson: n.lesson, reason: n.reason })),
      failed: mine(main.failed).map((n) => ({ lesson: n.lesson, reason: n.reason })),
      clicks: totals?.clicks ?? null, ms: totals?.ms ?? null,
    };
  });
}

function printSummary(s, results, comparison, report) {
  const main = results.clean ?? results.messy ?? null;
  const out = [];
  const secs = Math.round((s.ended_ms - s.started_ms) / 1000);
  out.push("", `== course tester: ${s.status} (${s.mode} run, seed ${s.seed}, ${Math.floor(secs / 60)} min ${secs % 60} s) ==`);
  const playedCourses = s.courses.filter((c) => c.played).length;
  if (main) {
    out.push(`played      ${main.played.length} lessons in ${playedCourses} of ${s.courses.length} courses`);
    const why = new Map();
    for (const n of main.notPlayed) why.set(n.reason, (why.get(n.reason) ?? 0) + 1);
    for (const c of s.courses) if (c.not_played[0]?.lesson === "(all)") why.set(`${c.id}: the import failed`, c.not_played.length);
    out.push(`not played  ${main.notPlayed.length}${why.size ? ":" : ""}`);
    for (const [r, n] of [...why].sort((a, b) => b[1] - a[1])) out.push(`              ${n} ${r}`);
    out.push(`failed      ${main.failed.length}`);
    for (const [k, v] of Object.entries(results)) if (v !== main) out.push(`  ${k.padEnd(10)}${v.played.length} played, ${v.notPlayed.length} not played, ${v.failed.length} failed`);
  }
  if (s.monkey.length) out.push(`monkey      ${s.monkey.map((m) => `${m.screens.length} screens at ${m.width === "desktop" ? "desktop width" : `${m.width} px`}`).join(", ")}`);
  if (!s.problems.length) out.push("problems    none");
  else {
    const kinds = new Map();
    for (const p of s.problems) kinds.set(`${p.pass} ${p.kind}`, (kinds.get(`${p.pass} ${p.kind}`) ?? 0) + 1);
    out.push(`problems    ${s.problems.length}:`);
    for (const [k, n] of [...kinds].sort((a, b) => b[1] - a[1])) out.push(`              ${n} ${k}`);
  }
  const waits = Object.entries(s.throttle).filter(([, t]) => t.waits);
  if (waits.length) out.push(`run limit   ${waits.map(([k, t]) => `${k} waited ${t.seconds} s (${t.waits} checks)`).join("; ")}`);
  let head;
  if (s.mode !== "full") head = `${s.mode} run: not compared or added to the history`;
  else if (!comparison) head = s.history_error ? "not compared: the history couldn't be read" : "not compared";
  else if (comparison.building) head = `baseline building (${comparison.baseline} of ${NEEDED})`;
  else head = `${comparison.regressions.length} slower, ${comparison.speedups.length} faster, ${comparison.clickChanges.length} click changes (against the last ${comparison.baseline} full runs)`;
  out.push(`comparison  ${head}`);
  if (s.history_error) out.push(`warning     ${s.history_error}; this run isn't in the history`);
  out.push(`report      ${report}`);
  console.log(out.join("\n"));
}

if (process.argv[1] && import.meta.url === pathToFileURL(fs.realpathSync(process.argv[1])).href) {
  main(process.argv.slice(2)).then(
    (code) => { if (!state.interrupted) process.exit(code); },
    (e) => { console.error(e?.stack ?? e); if (!state.interrupted) process.exit(2); },
  );
}
