// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
import { test } from "node:test";
import assert from "node:assert/strict";
import { bannerKind, pollRequest, RETRY_MS } from "../../web/views/offline.js";

test("offline polls try the server every 30 s", () => {
  assert.equal(RETRY_MS, 30000);
  assert.equal(pollRequest(true, 0, RETRY_MS - 1), "status");
  assert.equal(pollRequest(true, 0, RETRY_MS), "now");
  assert.equal(pollRequest(true, 1000, 1000 + 4 * 30000), "now");
});

test("online polls only read the status", () => {
  assert.equal(pollRequest(false, 0, 10 * RETRY_MS), "status");
  assert.equal(pollRequest(null, 0, 10 * RETRY_MS), "status");
});

test("the library banner shows offline and repair, nothing else", () => {
  assert.equal(bannerKind("offline"), "offline");
  assert.equal(bannerKind("repair"), "repair");
  for (const s of ["online", "error", "unpaired", undefined]) assert.equal(bannerKind(s), null);
});
