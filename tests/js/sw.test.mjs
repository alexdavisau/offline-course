// Phase 17 final review I1: web/sw.js serves the app's pages and shell
// files from the network first (so a server rolled back serves its own
// pages to an installed phone with signal), falling back to the shell
// cache when the network fails or takes over 3 seconds. Run in a vm with
// a fake worker scope, Cache Storage, fetch and timers.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const SRC = fs.readFileSync(new URL("../../web/sw.js", import.meta.url), "utf8").replace("__BUILD_ID__", "b1").replace('["__SHELL_FILES__"]', JSON.stringify(["index.html", "app.js", "style.css"]));
const ORIGIN = "https://app.example";

function fakeCaches() {
  const stores = new Map();
  const key = (r) => (typeof r === "string" ? r : new URL(r.url).pathname);
  return {
    stores,
    async open(name) {
      if (!stores.has(name)) stores.set(name, new Map());
      const m = stores.get(name);
      return {
        async put(r, res) {
          m.set(key(r), await res.text());
        },
        async match(r) {
          const body = m.get(key(r));
          return body === undefined ? undefined : new Response(body, { status: 200 });
        },
        async addAll() {},
      };
    },
    async keys() {
      return [...stores.keys()];
    },
    async delete(n) {
      return stores.delete(n);
    },
  };
}

/** Loads the worker. `fetch` is scripted per test; timers are manual. */
function worker() {
  const listeners = {};
  const timers = [];
  const ctx = {
    caches: fakeCaches(),
    fetch: async () => {
      throw new TypeError("no network");
    },
    setTimeout: (fn, ms) => timers.push({ fn, ms }) - 1,
    clearTimeout: (i) => {
      if (timers[i]) timers[i].fn = null;
    },
    URL,
    Response,
    Promise,
    console,
  };
  ctx.self = { addEventListener: (t, fn) => (listeners[t] = fn), location: { origin: ORIGIN }, skipWaiting() {}, clients: { claim() {} } };
  vm.runInNewContext(SRC, ctx);
  /** Dispatches a GET for `path`; resolves {res, waits}. */
  const get = (path, mode = "no-cors") => {
    const waits = [];
    let answer = null;
    listeners.fetch({ request: { method: "GET", url: `${ORIGIN}${path}`, mode }, respondWith: (p) => (answer = p), waitUntil: (p) => waits.push(p) });
    return { answer, waits };
  };
  const shell = () => ctx.caches.stores.get("shell-b1") || new Map();
  const seed = async (path, body) => (await ctx.caches.open("shell-b1")).put(path, new Response(body));
  return { ctx, get, shell, seed, timers };
}

const flush = async () => {
  for (let i = 0; i < 10; i++) await new Promise((r) => setImmediate(r));
};

test("a shell file: the network's answer wins and the install's copy is kept", async () => {
  const w = worker();
  await w.seed("/app.js", "old app");
  w.ctx.fetch = async () => new Response("new app", { status: 200 });
  const { answer, waits } = w.get("/app.js");
  assert.equal(await (await answer).text(), "new app");
  await Promise.all(waits);
  assert.equal(w.shell().get("/app.js"), "old app", "only the install writes the shell cache, so it stays one build");
});

test("a page: the network's page wins, and the cached /index.html is the install's", async () => {
  const w = worker();
  await w.seed("/index.html", "0.16.0 page");
  w.ctx.fetch = async () => new Response("0.15.0 page", { status: 200 });
  const { answer, waits } = w.get("/", "navigate");
  assert.equal(await (await answer).text(), "0.15.0 page", "a rolled-back server's own page");
  await Promise.all(waits);
  assert.equal(w.shell().get("/index.html"), "0.16.0 page", "offline still opens the one build the worker installed");
});

test("no network: the cached copy", async () => {
  const w = worker();
  await w.seed("/app.js", "cached app");
  await w.seed("/index.html", "cached page");
  assert.equal(await (await w.get("/app.js").answer).text(), "cached app");
  assert.equal(await (await w.get("/lesson/x", "navigate").answer).text(), "cached page", "every page is the one page");
});

test("a server error (a proxy with the server down): the cached copy", async () => {
  const w = worker();
  await w.seed("/app.js", "cached app");
  w.ctx.fetch = async () => new Response("bad gateway", { status: 502 });
  assert.equal(await (await w.get("/app.js").answer).text(), "cached app");
  assert.equal(w.shell().get("/app.js"), "cached app", "an error never replaces the copy");
});

test("a network slower than 3 seconds: the cached copy, and the late answer never mixes builds into the cache", async () => {
  const w = worker();
  await w.seed("/app.js", "cached app");
  let arrive;
  w.ctx.fetch = () => new Promise((r) => (arrive = r));
  const { answer, waits } = w.get("/app.js");
  await flush();
  const wait = w.timers.find((t) => t.fn);
  assert.equal(wait.ms, 3000, "waits 3 seconds for the network");
  wait.fn();
  assert.equal(await (await answer).text(), "cached app");
  arrive(new Response("late app", { status: 200 }));
  await Promise.all(waits);
  assert.equal(w.shell().get("/app.js"), "cached app");
});

test("a slow network with nothing cached: the network's answer when it comes", async () => {
  const w = worker();
  let arrive;
  w.ctx.fetch = () => new Promise((r) => (arrive = r));
  const { answer } = w.get("/app.js");
  await flush();
  w.timers.find((t) => t.fn).fn();
  await flush();
  arrive(new Response("slow app", { status: 200 }));
  assert.equal(await (await answer).text(), "slow app");
});

test("a fast answer clears the 3-second wait", async () => {
  const w = worker();
  w.ctx.fetch = async () => new Response("app", { status: 200 });
  const { answer, waits } = w.get("/app.js");
  await answer;
  await Promise.all(waits);
  assert.ok(w.timers.every((t) => !t.fn), "no timer left running");
});

test("/api/* is never cached, and lesson images still come from any person's offline cache", async () => {
  const w = worker();
  w.ctx.fetch = async () => new Response("{}", { status: 200 });
  const { answer } = w.get("/api/me");
  await answer;
  assert.equal(w.shell().size, 0);
  w.ctx.fetch = async () => {
    throw new TypeError("no network");
  };
  await (await w.ctx.caches.open("offline-assets-u2")).put("/module-assets/m1/a.png", new Response("png"));
  assert.equal(await (await w.get("/module-assets/m1/a.png").answer).text(), "png");
});

test("a non-page answer to a navigation never becomes the cached app page", async () => {
  const w = worker();
  await w.seed("/index.html", "app page");
  w.ctx.fetch = async () => new Response("ok", { status: 200, headers: { "content-type": "text/plain" } });
  const { answer, waits } = w.get("/healthz", "navigate");
  assert.equal(await (await answer).text(), "ok");
  await Promise.all(waits);
  assert.equal(w.shell().get("/index.html"), "app page");
});
