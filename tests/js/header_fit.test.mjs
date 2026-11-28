// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// The phone header never scrolls sideways (Plan 6 final review I6): at
// 390 px the streak and XP chip drops its "XP", and a row that still
// doesn't fit wraps its end onto a line of its own.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import "./fake_dom.mjs";
import { walk } from "./fake_dom.mjs";
import { compactChip } from "../../web/ui.js";

const css = fs.readFileSync(new URL("../../web/style.css", import.meta.url), "utf8");

/** The body of the first `@media (max-width: <px>px)` block holding `needle`. */
function mediaWith(px, needle) {
  const head = `@media (max-width: ${px}px) {`;
  for (let at = css.indexOf(head); at >= 0; at = css.indexOf(head, at + 1)) {
    const end = css.indexOf("\n}", at);
    const body = css.slice(at + head.length, end);
    if (body.includes(needle)) return body;
  }
  return null;
}

test("the compact chip's XP unit is its own span, and the label keeps it", () => {
  const chip = compactChip({ streak: 3, level: 2, xp: 170 });
  const unit = walk(chip).find((n) => n.className === "xp-unit");
  assert.ok(unit, "an xp-unit span");
  assert.equal(unit.textContent, " XP");
  assert.equal(chip.textContent, "3170 XP");
  const xp = chip.children[1];
  assert.equal(xp.getAttribute("aria-label"), "Level 2, 170 XP");
});

test("at 430 px and under the chip drops its unit and the row's sides come in", () => {
  const narrow = mediaWith(430, ".xp-unit");
  assert.ok(narrow, "a 430px block for the chip");
  assert.match(narrow, /\.compact-chip \.xp-unit \{ display: none; \}/);
  assert.match(narrow, /\.game-on \.topbar:has\(\.compact-chip\) \{ padding-left: 8px; padding-right: 8px; \}/);
});

test("at 480 px and under the header wraps rather than overflowing", () => {
  const phone = mediaWith(480, ".topbar-end");
  assert.ok(phone, "a 480px block for the header");
  assert.match(phone, /\.topbar \{ flex-wrap: wrap; \}/);
  assert.match(phone, /\.topbar-end \{ flex: none; \}/);
  // The local app's Quit icon is a 44px target, and wins over the 800px block's 36px.
  assert.match(phone, /\.signout\.quit \{ width: 44px; height: 44px; \}/);
  assert.ok(css.indexOf(".signout.quit { width: 44px; height: 44px; }") > css.indexOf(".signout { padding: 0; width: 36px; height: 36px;"));
  // It comes after the 800px block's `flex-wrap: nowrap`, so it wins.
  assert.ok(css.indexOf(".topbar { flex-wrap: wrap; }") > css.indexOf("flex-wrap: nowrap; }"));
});

test("admin_and_help_are_icons_at_430", () => {
  const narrow = mediaWith(430, ".admin-text");
  assert.ok(narrow, "a 430px block for the Admin link");
  assert.match(narrow, /\.admin-text \{ display: none; \}/);
  assert.match(narrow, /\.admin-link \.admin-icon \{ display: block; \}/);
  // Wide, the Admin link is its text.
  assert.match(css, /^\.admin-link \.admin-icon \{ display: none; \}/m);
  // The ? button stays a 44px target on phones.
  assert.match(narrow, /\.help-menu > button \{ width: 44px; min-width: 44px; height: 44px; min-height: 44px; \}/);
  // Staff's extra links win the room: the streak and XP chip goes.
  assert.match(narrow, /\.topbar:has\(\.admin-link:not\(\[hidden\]\)\) \.compact-chip \{ display: none !important; \}/);
  // The Manage link and the header Sign out are gone.
  assert.doesNotMatch(css, /\.manage-link|\.manage-text/);
  assert.doesNotMatch(css, /\.topbar-end:has\(\.account-link\) \.signout/);
});
