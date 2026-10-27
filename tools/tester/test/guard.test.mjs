// The target guard is pure: it refuses live addresses before any request.
import { test } from "node:test";
import assert from "node:assert/strict";
import { assertScratchTarget } from "../lib/guard.mjs";

for (const url of [
  "http://192.168.1.22:18747",
  "https://trainer.herpaderpa.cc",
  "http://127.0.0.1:8747",
  "http://localhost:4747",
  "http://TRAINER.herpaderpa.cc:80/x",
  "https://trainer.herpaderpa.cc./",
  "http://192.168.1.22.:80",
  "not a url",
]) {
  test(`refuses ${url}`, () => {
    assert.throws(() => assertScratchTarget(url), new RegExp(`^Error: refusing ${url.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}: `));
  });
}

test("accepts a scratch port on loopback", () => {
  assert.doesNotThrow(() => assertScratchTarget("http://127.0.0.1:18799"));
});

test("refuses live ports on https defaults", () => {
  assert.throws(() => assertScratchTarget("https://127.0.0.1:4747/"), /refusing/);
});
