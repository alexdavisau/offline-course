// The target guard is pure: it refuses live addresses before any request.
import { test } from "node:test";
import assert from "node:assert/strict";
import { assertScratchTarget } from "../lib/guard.mjs";

// The live hosts are the deployer's: the tester reads them from the environment.
process.env.TESTER_LIVE_HOSTS = "trainer.example.org, 192.0.2.22";

for (const url of [
  "http://192.0.2.22:18747",
  "https://trainer.example.org",
  "http://127.0.0.1:8747",
  "http://localhost:4747",
  "http://TRAINER.example.org:80/x",
  "https://trainer.example.org./",
  "http://192.0.2.22.:80",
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

// A1 hardening: off loopback is refused unless allowRemote; the live list always.
for (const url of ["http://[::ffff:192.0.2.22]:443", "http://[::ffff:c000:216]:18747", "http://[::192.0.2.22]:18747", "http://[::ffff:0:c000:216]/"]) {
  test(`refuses the live address in IPv6 form ${url}, even with allowRemote`, () => {
    assert.throws(() => assertScratchTarget(url), /refusing .*live address/);
    assert.throws(() => assertScratchTarget(url, { allowRemote: true }), /refusing .*live address/);
  });
}

test("a remote scratch server is refused without allowRemote, accepted with it", () => {
  for (const url of ["http://10.0.0.5:18747", "http://tester-scratch:18747", "http://[fd00::5]:18747", "http://0.0.0.0:18747"]) {
    assert.throws(() => assertScratchTarget(url), /refusing .*not a loopback address/, url);
    assert.doesNotThrow(() => assertScratchTarget(url, { allowRemote: true }), url);
  }
});

test("allowRemote with no TESTER_LIVE_HOSTS fails closed, naming the variable", () => {
  const saved = process.env.TESTER_LIVE_HOSTS;
  try {
    for (const v of [undefined, "", " , "]) {
      if (v === undefined) delete process.env.TESTER_LIVE_HOSTS; else process.env.TESTER_LIVE_HOSTS = v;
      assert.throws(() => assertScratchTarget("http://tester-scratch:18747", { allowRemote: true }), /TESTER_LIVE_HOSTS/);
      // Without allowRemote the loopback rule still decides.
      assert.doesNotThrow(() => assertScratchTarget("http://127.0.0.1:18799"));
    }
  } finally {
    process.env.TESTER_LIVE_HOSTS = saved;
  }
});

test("the live list is refused even with allowRemote", () => {
  for (const url of ["http://192.0.2.22:18747", "https://trainer.example.org", "http://10.0.0.5:8747"]) {
    assert.throws(() => assertScratchTarget(url, { allowRemote: true }), /refusing/, url);
  }
});

test("every loopback form is accepted without allowRemote", () => {
  for (const url of ["http://127.0.0.1:18799", "http://127.3.4.5:18799", "http://127.1:18799", "http://localhost:18799", "http://LOCALHOST.:18799", "http://[::1]:18799", "http://[0:0::1]:18799", "http://[::ffff:127.0.0.1]:18799"]) {
    assert.doesNotThrow(() => assertScratchTarget(url), url);
  }
});
