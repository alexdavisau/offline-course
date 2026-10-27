// Real-binary test: the scratch server, an import, a learner, and cleanup.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { listLessons } from "../lib/catalogue.mjs";
import { buildTrainer, startScratchServer } from "../lib/server.mjs";
import { setupCourses, createLearner, storyBestPath, Client } from "../lib/setup.mjs";

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
let bin;
test.before(() => { bin = buildTrainer(repo); }, { timeout: 1_800_000 });

test("start, healthz, import greet, invite, stop removes the data dir", { timeout: 300_000 }, async () => {
  const s = await startScratchServer({ bin, repo });
  try {
    const h = await (await fetch(`${s.url}/healthz`)).json();
    assert.equal(h.ok, true);
    assert.equal(h.sandbox, "ok");
    const admin = { username: s.adminUser, password: s.adminPassword };
    const r = await setupCourses({
      url: s.url, admin, bin,
      modules: [{ id: "greet", dir: path.join(repo, "tests/fixtures_courses/greet") }],
    });
    assert.deepEqual(r.problems, []);
    assert.deepEqual(r.installed, ["greet"]);
    const invite = await createLearner({ url: s.url, admin, username: "walker" });
    assert.match(invite, /#\/invite\//);
  } finally {
    await s.stop();
  }
  assert.equal(fs.existsSync(s.dataDir), false);
});

test("a killed server resolves exited and stop() still cleans up", { timeout: 300_000 }, async () => {
  const s = await startScratchServer({ bin, repo });
  process.kill(s.pid, "SIGKILL");
  const ex = await s.exited;
  assert.ok(ex.signal === "SIGKILL" || ex.code !== 0);
  await s.stop();
  assert.equal(fs.existsSync(s.dataDir), false);
});

test("storyBestPath finds a shortest good ending of a real adventure", { timeout: 300_000 }, async () => {
  const s = await startScratchServer({ bin, repo });
  try {
    const admin = { username: s.adminUser, password: s.adminPassword };
    const dir = path.join(repo, "modules/governance-adventures");
    const r = await setupCourses({ url: s.url, admin, bin, modules: [{ id: "governance-adventures", dir }] });
    assert.deepEqual(r.installed, ["governance-adventures"], JSON.stringify(r.problems));
    const [lesson] = listLessons(dir);
    const p = await storyBestPath({ url: s.url, admin, moduleId: "governance-adventures", key: lesson.key });
    assert.equal(p[0], "start");
    assert.ok(p.length > 1);
    // A second call on the same server works, and agrees.
    assert.deepEqual(await storyBestPath({ url: s.url, admin, moduleId: "governance-adventures", key: lesson.key }), p);
    // Replaying the path as a learner ends in a good ending.
    const c = new Client(s.url);
    await c.must("POST", "/api/login", { json: admin });
    const end = await c.must("POST", `/api/lessons/governance-adventures/${lesson.key}/story`, { json: { path: p } });
    assert.equal(end.ending?.kind, "good");
  } finally {
    await s.stop();
  }
});
