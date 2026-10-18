// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
import { test } from "node:test";
import assert from "node:assert/strict";
import { linkAction } from "../../web/links.js";

const base = "http://127.0.0.1:4747/#/l/python/for-loops";

test("web and mail links are kept", () => {
  for (const href of ["https://docs.python.org/3/", "http://example.com", "mailto:a@b.c"]) {
    assert.equal(linkAction(href, base), "keep", href);
  }
});

test("in-page # links are dropped, so the hash router never sees them", () => {
  for (const href of ["#", "#totals", "#/l/python/hello", "#section-2"]) {
    assert.equal(linkAction(href, base), "drop", href);
  }
});

test("script, data and other schemes are dropped", () => {
  for (const href of ["javascript:alert(1)", "JavaScript:alert(1)", "data:text/html,x", "file:///etc/passwd", "ftp://x"]) {
    assert.equal(linkAction(href, base), "drop", href);
  }
});

test("relative and scheme-less links are dropped: they would point into the app", () => {
  for (const href of ["notes.html", "../x", "/api/modules", "//example.com/x", "", " https://x"]) {
    assert.equal(linkAction(href, base), href === " https://x" ? "keep" : "drop", JSON.stringify(href));
  }
});
