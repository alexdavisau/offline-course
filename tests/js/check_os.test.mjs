// A tool lesson's pasted Check names the practice OS family, so the
// server's "no version found" message names the command the page showed
// (final review M1); other checks send the body as before.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as api from "../../web/api.js";

async function bodyOf(call) {
  const was = globalThis.fetch;
  let sent;
  globalThis.fetch = async (_path, init) => {
    sent = init.body === undefined ? undefined : JSON.parse(init.body);
    return { ok: true, status: 200, json: async () => ({}) };
  };
  try {
    await call();
  } finally {
    globalThis.fetch = was;
  }
  return sent;
}

test("a tool check sends the OS family", async () => {
  assert.deepEqual(await bodyOf(() => api.check("m", "k", "NVIM v0.9", 4, "windows")), { answer: "NVIM v0.9", base_seq: 4, os: "windows" });
});

test("other checks send no os", async () => {
  assert.deepEqual(await bodyOf(() => api.check("m", "k", "blue", 2)), { answer: "blue", base_seq: 2 });
  assert.deepEqual(await bodyOf(() => api.check("m", "k", ["a", "b"], null)), { answers: ["a", "b"], base_seq: null });
  assert.equal(await bodyOf(() => api.check("m", "k")), undefined);
});
