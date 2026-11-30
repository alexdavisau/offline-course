// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Plan 2f Task 1 fix round 1 (I2): a draft save on a dead connection is
// aborted after SAVE_TIMEOUT_MS and fails like any failed save (status 0).
import { test, mock } from "node:test";
import assert from "node:assert/strict";
import * as api from "../../web/api.js";
import { SAVE_TIMEOUT_MS, TIMED_OUT } from "../../web/views/drafts.js";

/** A fetch that never answers, but stops when its request is aborted. */
function hangingFetch(calls) {
  return (path, init) => {
    calls.push({ path, init });
    return new Promise((_, reject) => {
      if (init.signal) init.signal.addEventListener("abort", () => reject(new DOMException("aborted", "AbortError")));
    });
  };
}

for (const [name, call] of [
  ["writeAnswers", () => api.writeAnswers("m", "k", ["a"], 3)],
  ["writeFile", () => api.writeFile("m", "k", "main.py", "x", 3)],
]) {
  test(`${name} is aborted after SAVE_TIMEOUT_MS and fails with status 0`, async () => {
    mock.timers.enable({ apis: ["setTimeout"] });
    const calls = [];
    const was = globalThis.fetch;
    globalThis.fetch = hangingFetch(calls);
    try {
      const p = call();
      let settled = false;
      p.catch(() => {}).finally(() => (settled = true));
      await new Promise((r) => setImmediate(r));
      mock.timers.tick(SAVE_TIMEOUT_MS - 1);
      await new Promise((r) => setImmediate(r));
      assert.equal(settled, false, "still waiting just before the timeout");
      mock.timers.tick(1);
      await assert.rejects(p, (e) => e.status === 0 && e.timedOut === true && e.message === TIMED_OUT);
      assert.equal(calls.length, 1);
      assert.equal(calls[0].init.signal.aborted, true, "the request itself is aborted");
    } finally {
      globalThis.fetch = was;
      mock.timers.reset();
    }
  });
}

test("other calls have no timeout", async () => {
  const calls = [];
  const was = globalThis.fetch;
  globalThis.fetch = async (path, init) => {
    calls.push(init);
    return { ok: true, status: 200, json: async () => ({}), headers: new Map() };
  };
  try {
    await api.readAnswers("m", "k");
    assert.equal(calls[0].signal, undefined);
  } finally {
    globalThis.fetch = was;
  }
});

test("N5: a large editor save gets time for its bytes", async () => {
  const { saveTimeoutMs } = await import("../../web/views/drafts.js");
  mock.timers.enable({ apis: ["setTimeout"] });
  const calls = [];
  const was = globalThis.fetch;
  globalThis.fetch = hangingFetch(calls);
  try {
    const content = "x".repeat(200 * 1024);
    const p = api.writeFile("m", "k", "main.py", content, 3);
    let settled = false;
    p.catch(() => {}).finally(() => (settled = true));
    await new Promise((r) => setImmediate(r));
    mock.timers.tick(SAVE_TIMEOUT_MS);
    await new Promise((r) => setImmediate(r));
    assert.equal(settled, false, "not cut off at the 20 s floor");
    const limit = saveTimeoutMs(new TextEncoder().encode(content).length);
    assert.ok(limit > SAVE_TIMEOUT_MS);
    mock.timers.tick(limit - SAVE_TIMEOUT_MS);
    await assert.rejects(p, (e) => e.timedOut === true);
  } finally {
    globalThis.fetch = was;
    mock.timers.reset();
  }
});

test("N8/N13: dismissFile sends the copy's seq, else (on disk) its digest, else nothing", async () => {
  const paths = [];
  const was = globalThis.fetch;
  globalThis.fetch = async (path) => {
    paths.push(path);
    return { ok: true, status: 204, json: async () => null, headers: new Map() };
  };
  try {
    await api.dismissFile("m", "k", "answers.toml.conflict", 0, { seq: 7, digest: "ab" });
    await api.dismissFile("m", "k", "answers.toml.conflict", 0, { seq: null, digest: "ab" });
    await api.dismissFile("m", "k", "answers.toml.conflict", 0, { seq: null, digest: null });
    await api.dismissFile("m", "k", "answers.toml.conflict");
    assert.deepEqual(paths.map((p) => p.split("answers.toml.conflict")[1]), ["?seq=7", "?digest=ab", "", ""]);
  } finally {
    globalThis.fetch = was;
  }
});

// Admin header follow-up M9: in the installed phone app a request that
// never reaches the server says the phone needs signal, not the local
// app's "Is it still running?", worded for what the request was.
test("a request that never reaches the server: the installed app says it needs signal", async () => {
  const was = { fetch: globalThis.fetch, matchMedia: globalThis.matchMedia };
  globalThis.fetch = async () => {
    throw new TypeError("Failed to fetch");
  };
  try {
    globalThis.matchMedia = (q) => ({ matches: q === "(display-mode: standalone)" });
    // Opening a page (a GET) says it opens once there's signal.
    await assert.rejects(api.modules(), (e) => e.status === 0 && e.message === api.NEEDS_SIGNAL);
    assert.match(api.NEEDS_SIGNAL, /^Needs signal/);
    assert.equal(api.unreachableText(), api.NEEDS_SIGNAL);
    // A save, a draft or a Check (anything else) says to try again, not
    // that something opens: "Not saved: Needs signal. Try again…".
    assert.equal(api.NEEDS_SIGNAL_RETRY, "Needs signal. Try again when you're back online.");
    await assert.rejects(api.savePrefs({ game: false }), (e) => e.status === 0 && e.message === api.NEEDS_SIGNAL_RETRY);
    await assert.rejects(api.writeAnswers("m", "k", ["a"], 3), (e) => e.status === 0 && e.message === api.NEEDS_SIGNAL_RETRY);
    assert.equal(api.unreachableText("PUT"), api.NEEDS_SIGNAL_RETRY);
    // A browser tab or the local app: as before.
    globalThis.matchMedia = () => ({ matches: false });
    await assert.rejects(api.modules(), (e) => e.status === 0 && e.message === api.UNREACHABLE);
    assert.equal(api.unreachableText(), api.UNREACHABLE);
    await assert.rejects(api.savePrefs({ game: false }), (e) => e.status === 0 && e.message === api.UNREACHABLE);
  } finally {
    globalThis.fetch = was.fetch;
    globalThis.matchMedia = was.matchMedia;
  }
});
