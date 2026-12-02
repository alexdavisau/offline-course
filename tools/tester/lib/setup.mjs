// Setup over the API: import packs, create learners, and compute an
// adventure's best path. The browser, not this, plays lessons (design A2).
import { spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { assertScratchTarget } from "./guard.mjs";

// Longest one import job may run, and one request may take (a stuck job or
// connection must fail the harness, not hang it).
export const JOB_TIMEOUT_MS = 10 * 60_000;
const REQUEST_TIMEOUT_MS = 60_000;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// A tiny fetch wrapper with a cookie jar and the Origin header writes need.
// `allowRemote`: a scratch server off loopback (--allow-remote-target, guard.mjs).
export class Client {
  constructor(url, { allowRemote = false } = {}) { assertScratchTarget(url, { allowRemote }); this.url = url; this.cookies = new Map(); }
  async req(method, p, { json, body, headers = {} } = {}) {
    const h = { Origin: this.url, ...headers };
    if (this.cookies.size) h.Cookie = [...this.cookies].map(([k, v]) => `${k}=${v}`).join("; ");
    if (json !== undefined) { body = JSON.stringify(json); h["content-type"] = "application/json"; }
    const r = await fetch(this.url + p, { method, headers: h, body, redirect: "manual", signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS) });
    for (const c of r.headers.getSetCookie()) {
      const [kv] = c.split(";"); const i = kv.indexOf("=");
      this.cookies.set(kv.slice(0, i), kv.slice(i + 1));
    }
    const text = await r.text();
    let data = null;
    try { data = text ? JSON.parse(text) : null; } catch { data = text; }
    return { status: r.status, data };
  }
  async must(method, p, opts, ok = [200, 201, 202, 204]) {
    const r = await this.req(method, p, opts);
    if (!ok.includes(r.status)) throw new Error(`${method} ${p}: ${r.status} ${JSON.stringify(r.data).slice(0, 200)}`);
    return r.data;
  }
}

async function adminClient(url, admin, allowRemote) {
  const c = new Client(url, { allowRemote });
  await c.must("POST", "/api/login", { json: { username: admin.username, password: admin.password } });
  return c;
}

// What the import's vetting did for course `id`, from its finished job
// (one course per job): lessons whose check ran on their starter and
// solution in the sandbox, of all its lessons, and those it could only
// check statically (terminal, Neovim and other lessons a server can't run).
export function vettingOf(job, id) {
  const rep = (job?.report?.courses ?? []).find((x) => x.id === id);
  const staticallyOnly = rep?.skipped_lessons?.length ?? 0;
  const total = job?.lessons_total ?? 0;
  return { course: id, checked: Math.max(0, total - staticallyOnly), total, staticallyOnly };
}

export async function setupCourses({ url, admin, bin, modules, allowRemote = false }) {
  const c = await adminClient(url, admin, allowRemote);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "trainer-tester-packs-"));
  const installed = [], problems = [], vetting = [];
  try {
    for (const m of modules) {
      const bad = (detail) => problems.push({ kind: "import", course: m.id, detail });
      try {
        const zip = path.join(tmp, `${m.id}.zip`);
        const pk = spawnSync(bin, ["pack", m.dir, "--out", zip], { encoding: "utf8" });
        if (pk.status !== 0) { bad(`pack failed: ${(pk.stderr || pk.stdout).trim().slice(-300)}`); continue; }
        const up = await c.must("POST", "/api/manage/courses/upload", { body: fs.readFileSync(zip), headers: { "content-type": "application/zip" } });
        let job;
        const deadline = Date.now() + JOB_TIMEOUT_MS;
        for (;;) {
          job = await c.must("GET", `/api/manage/jobs/${up.job}`);
          if (["done", "failed", "refused", "interrupted"].includes(job.state)) break;
          if (Date.now() > deadline) throw new Error(`import job still ${job.state} after ${JOB_TIMEOUT_MS / 1000}s`);
          await sleep(1000);
        }
        if (job.state !== "done") { bad(`import job ${job.state}`); continue; }
        vetting.push(vettingOf(job, m.id));
        const rep = (job.report?.courses ?? []).find((x) => x.id === m.id);
        const diags = rep?.diagnostics ?? [];
        if (rep?.outcome !== "installed") bad(`outcome ${rep?.outcome ?? "missing"}${diags.length ? `: ${diags.join("; ")}` : ""}`);
        else if (diags.length) bad(`diagnostics: ${diags.join("; ")}`);
        else installed.push(m.id);
      } catch (e) { bad(String(e.message ?? e)); }
    }
  } finally { fs.rmSync(tmp, { recursive: true, force: true }); }
  return { installed, problems, vetting };
}

export async function createLearner({ url, admin, username, allowRemote = false }) {
  const c = await adminClient(url, admin, allowRemote);
  const r = await c.must("POST", "/api/admin/users", { json: { username } });
  return r.invite_url;
}

// Shortest good ending of a story lesson, by BFS over (scene, facts); ties go
// to the earlier choice. A separate setup learner so the walker stays fresh.
export async function storyBestPath({ url, admin, moduleId, key, maxDepth = 40, allowRemote = false }) {
  const c = await adminClient(url, admin, allowRemote);
  // A fresh setup learner per call, so any number of calls work on one server.
  const username = `tester-setup-${crypto.randomBytes(4).toString("hex")}`;
  const password = crypto.randomBytes(18).toString("base64url");
  const invite = await createLearner({ url, admin, username, allowRemote });
  const l = new Client(url, { allowRemote });
  await l.must("POST", "/api/invite/redeem", { json: { secret: invite.split("#/invite/")[1], password } });
  const story = `/api/lessons/${moduleId}/${key}/story`;
  const seen = new Set();
  const queue = [["start"]];
  while (queue.length) {
    const p = queue.shift();
    const out = await l.must("POST", story, { json: { path: p } });
    if (out.truncated) continue;
    if (out.ending) { if (out.ending.kind === "good") return p; continue; }
    const st = JSON.stringify([out.scene.id, [...out.facts].sort()]);
    if (seen.has(st) || p.length > maxDepth) continue;
    seen.add(st);
    for (const ch of out.choices) queue.push([...p, ch.to]);
  }
  throw new Error(`${moduleId}/${key}: no good ending reachable`);
}
