// A throwaway trainer server: build the binary, create an admin, serve on a
// free loopback port with a sandbox, and always clean up after.
import { spawn, spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import { assertScratchTarget } from "./guard.mjs";

// `cargo build` into its own target dir so it never clashes with other runs.
export function buildTrainer(repo) {
  const r = spawnSync(
    "cargo",
    ["build", "--locked", "--no-default-features", "--features", "sandbox", "--target-dir", path.join(repo, "target", "tester")],
    { cwd: repo, stdio: ["ignore", "inherit", "inherit"] },
  );
  if (r.status !== 0) throw new Error(`cargo build failed (status ${r.status})`);
  const bin = path.join(repo, "target", "tester", "debug", "trainer");
  if (!fs.existsSync(bin)) throw new Error(`built binary missing: ${bin}`);
  return bin;
}

// The python-wasi runtime is untracked, so a linked worktree may not have it:
// fall back to the main checkout that owns the worktree.
export function findRuntime(repo) {
  const rel = path.join("third_party", "python-wasi", "runtime");
  const own = path.join(repo, rel);
  if (fs.existsSync(own)) return own;
  const g = spawnSync("git", ["rev-parse", "--path-format=absolute", "--git-common-dir"], { cwd: repo, encoding: "utf8" });
  if (g.status === 0) {
    const main = path.join(path.dirname(g.stdout.trim()), rel);
    if (fs.existsSync(main)) return main;
  }
  throw new Error(`sandbox runtime not found at ${own}`);
}

function freePort() {
  return new Promise((resolve, reject) => {
    const s = net.createServer();
    s.once("error", reject);
    s.listen(0, "127.0.0.1", () => { const { port } = s.address(); s.close(() => resolve(port)); });
  });
}

// Longest we wait for /healthz to answer ok, and for one health request.
export const HEALTH_TIMEOUT_MS = 60_000;
const HEALTH_REQUEST_MS = 5_000;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export async function startScratchServer({ bin, repo, healthTimeoutMs = HEALTH_TIMEOUT_MS }) {
  const dataDir = fs.mkdtempSync(path.join(os.tmpdir(), "trainer-tester-"));
  const adminUser = "tester-admin";
  const adminPassword = crypto.randomBytes(18).toString("base64url");
  const logLines = [];
  const tail = []; // last output lines, for start-up errors
  let child = null;
  let stopped = null;

  // Kills the server and removes the data dir; safe to call any number of times.
  const stop = () => stopped ??= (async () => {
    process.off("exit", onExit); process.off("SIGINT", onSignal); process.off("SIGTERM", onSignal);
    if (child && child.exitCode === null && child.signalCode === null) {
      const gone = new Promise((r) => child.once("exit", r));
      child.kill("SIGTERM");
      if (await Promise.race([gone.then(() => true), sleep(5000).then(() => false)]) === false) {
        child.kill("SIGKILL"); await gone;
      }
    }
    fs.rmSync(dataDir, { recursive: true, force: true });
  })();
  // `exit` handlers are synchronous: kill and delete without awaiting.
  const onExit = () => { try { child?.kill("SIGKILL"); } catch {} fs.rmSync(dataDir, { recursive: true, force: true }); };
  // Cleans up synchronously but exits only when nobody else listens for the
  // signal, so a run command's own SIGINT handler (marking the run folder
  // `interrupted`) still runs and decides when to exit; it may await stop().
  const onSignal = (sig) => { onExit(); if (process.listenerCount(sig) <= 1) process.exit(sig === "SIGINT" ? 130 : 143); };
  process.on("exit", onExit); process.on("SIGINT", onSignal); process.on("SIGTERM", onSignal);

  try {
    const runtime = findRuntime(repo);
    const mk = spawnSync(bin, ["serve", "--data-dir", dataDir, "--create-admin", adminUser, "--password-stdin"], { input: adminPassword + "\n", encoding: "utf8" });
    if (mk.status !== 0) throw new Error(`create-admin failed: ${(mk.stderr || mk.stdout || "").trim().slice(-300)}`);

    // --sandbox-dev-scratch accepts plain folders but wants the slots to exist.
    for (let i = 0; i < 4; i++) fs.mkdirSync(path.join(dataDir, "scratch", String(i)), { recursive: true, mode: 0o700 });
    const port = await freePort();
    const url = `http://127.0.0.1:${port}`;
    assertScratchTarget(url);
    const args = [
      "serve", "--bind", `127.0.0.1:${port}`, "--data-dir", dataDir, "--public-origin", url,
      "--sandbox-runtime", runtime, "--sandbox-scratch", path.join(dataDir, "scratch"), "--sandbox-dev-scratch",
    ];
    child = spawn(bin, args, { stdio: ["ignore", "pipe", "pipe"] });
    // A spawn failure (ENOENT, EACCES) emits `error` and never `exit`.
    const exited = new Promise((resolve) => {
      child.once("exit", (code, signal) => resolve({ code, signal }));
      child.once("error", (e) => { tail.push(String(e.message)); resolve({ code: null, signal: null }); });
    });
    // Keep only lines worth reading later (panics); the rest is noise.
    for (const stream of [child.stdout, child.stderr]) {
      let buf = "";
      stream.on("data", (d) => {
        buf += d;
        const parts = buf.split("\n"); buf = parts.pop();
        for (const l of parts) {
          if (l.includes("panicked")) logLines.push(l);
          tail.push(l); if (tail.length > 20) tail.shift();
        }
      });
    }

    let died = null;
    exited.then((e) => { died = e; });
    const deadline = Date.now() + healthTimeoutMs;
    for (;;) {
      if (died) throw new Error(`server exited during start-up (code ${died.code}, signal ${died.signal}): ${tail.slice(-5).join(" | ")}`);
      try {
        const r = await fetch(`${url}/healthz`, { signal: AbortSignal.timeout(HEALTH_REQUEST_MS) });
        const j = await r.json().catch(() => null);
        if (r.ok && j?.ok === true && j.sandbox === "ok") break;
      } catch { /* not listening yet */ }
      if (Date.now() > deadline) throw new Error(`server not healthy with sandbox ok within ${healthTimeoutMs / 1000}s`);
      await sleep(250);
    }
    return { url, adminUser, adminPassword, dataDir, logLines, pid: child.pid, exited, stop };
  } catch (e) {
    await stop();
    throw e;
  }
}
