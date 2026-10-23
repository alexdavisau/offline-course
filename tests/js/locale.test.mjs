// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Phase 5 Task 7: dates and numbers follow the viewer's own locale. No web
// source fixes a locale or zone; a locale reaches a formatter only through
// an `opts` argument that only tests pass.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { formatNumber, when, WHEN_FIELDS } from "../../web/ui.js";
import { dueLabel } from "../../web/views/reminders.js";
import { timeText } from "../../web/views/facilitator_events.js";
import { tickTime } from "../../web/views/facilitator_console.js";

const AT = 1_793_000_000;

function webSources() {
  const out = [];
  for (const dir of ["web", "web/views"]) {
    for (const f of fs.readdirSync(dir)) {
      if (f.endsWith(".js")) out.push([`${dir}/${f}`, fs.readFileSync(`${dir}/${f}`, "utf8")]);
    }
  }
  return out;
}

test("no_web_source_fixes_a_locale_or_zone", () => {
  const files = webSources();
  assert.ok(files.length > 10);
  const only = (re, allowed) => files.filter(([, src]) => re.test(src)).map(([p]) => p).sort().filter((p) => !allowed.includes(p));
  for (const [path, src] of files) {
    assert.ok(!/["']en-[A-Z]{2}["']/.test(src), `${path} fixes a locale`);
    assert.ok(!/["']Australia\//.test(src), `${path} fixes a zone`);
  }
  assert.deepEqual(only(/new Intl\./, ["web/ui.js", "web/views/insights_format.js"]), []);
  assert.deepEqual(only(/timeZone: "UTC"/, ["web/views/reminders.js", "web/views/insights_format.js"]), []);
});

test("formatNumber_follows_the_viewer", () => {
  assert.equal(formatNumber(1234567), new Intl.NumberFormat().format(1234567));
  assert.equal(formatNumber(1234567, { locale: "de-DE" }), "1.234.567");
});

test("when_follows_the_viewer", () => {
  assert.equal(when(null), "never");
  assert.equal(when(AT), new Intl.DateTimeFormat(undefined, WHEN_FIELDS).format(AT * 1000));
  assert.notEqual(
    when(AT, { locale: "en-US", timeZone: "America/New_York" }),
    when(AT, { locale: "en-GB", timeZone: "Australia/Sydney" }),
  );
});

test("event_times_follow_the_viewer", () => {
  const opts = { locale: "en-US", timeZone: "UTC" };
  assert.equal(
    timeText(AT, opts),
    new Intl.DateTimeFormat("en-US", { weekday: "short", day: "numeric", month: "short", hour: "numeric", minute: "2-digit", timeZone: "UTC" }).format(AT * 1000),
  );
  assert.equal(
    tickTime(AT, opts),
    new Intl.DateTimeFormat("en-US", { hour: "numeric", minute: "2-digit", timeZone: "UTC" }).format(AT * 1000),
  );
});

test("due_date_is_the_same_day_in_any_zone", () => {
  for (const timeZone of ["Pacific/Pago_Pago", "Pacific/Kiritimati"]) {
    assert.equal(dueLabel("2026-10-22", "2026-10-21", false, { locale: "en-GB", timeZone }).text, "Due tomorrow (Thu 22 Oct)");
  }
});
