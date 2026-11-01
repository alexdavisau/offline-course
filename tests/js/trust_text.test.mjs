// The trust question's default wording in web/views/lesson.js is the
// server's TRUST_TEXT (src/web/trust.rs), word for word (Plan 10 Task 5):
// read from both sources, so changing one without the other fails here.
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const root = new URL("../../", import.meta.url);

test("lesson.js asks with the server's trust text", () => {
  const rust = readFileSync(new URL("src/web/trust.rs", root), "utf8");
  const js = readFileSync(new URL("web/views/lesson.js", root), "utf8");
  const server = rust.match(/const TRUST_TEXT: &str = "([^"]*)";/);
  assert.ok(server, "TRUST_TEXT not found in src/web/trust.rs");
  const page = js.match(/why = "([^"]*)",?\s*\)\s*\{/);
  assert.ok(page, "the dialog's default `why` not found in web/views/lesson.js");
  assert.equal(page[1], server[1]);
  assert.match(server[1], /^This course runs commands on your computer/);
});
