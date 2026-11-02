// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Phase 14, completion certificates (Certificates_Design sections 4 and 5):
// the page in both states, the links offered only for a complete course,
// and the print CSS that makes the PDF.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { walk } from "./fake_dom.mjs";
import { certificateBanner, certificateDate, certificateHref, certificatePage, longDate } from "../../web/views/certificate.js";
import { modulePath } from "../../web/views/progress.js";

const find = (el, pred) => walk(el).find((n) => n.tag && pred(n));
const all = (el, pred) => walk(el).filter((n) => n.tag && pred(n));
const hasClass = (n, c) => (n.className || "").split(/\s+/).includes(c);

const EARNED = {
  complete: true,
  name: "Alex Davis",
  phrase: "solved",
  title: "Case 0: The board pack that counted twice",
  completed_on: "2026-11-03",
  lessons: 8,
  issuer: "Training",
  avatar: "detective",
};

test("an earned certificate names the learner, the phrase, the course, the date and the issuer", () => {
  const prints = [];
  const page = certificatePage("case-0", EARNED, () => prints.push(1));
  const sheet = find(page, (n) => hasClass(n, "certificate-sheet"));
  assert.ok(sheet, "the sheet");
  const text = (cls) => find(sheet, (n) => hasClass(n, cls)).textContent;
  assert.equal(text("cert-name"), "Alex Davis");
  assert.equal(text("cert-phrase"), "has solved");
  assert.equal(text("cert-title"), "Case 0: The board pack that counted twice");
  assert.equal(text("cert-meta"), "3 November 2026 · 8 lessons passed");
  assert.equal(text("cert-issuer"), "Issued by Training");
  assert.equal(sheet.attrs["aria-label"], "Certificate: Alex Davis has solved Case 0: The board pack that counted twice");
  // The chosen avatar is the Terry on it, as an image of its served art.
  const img = find(sheet, (n) => n.tag === "img");
  assert.equal(img.attrs.src, "/avatars/detective.svg");
  // Download PDF is the browser's print, and sits outside the sheet.
  const button = find(page, (n) => n.tag === "button");
  assert.equal(button.textContent, "Download PDF");
  assert.ok(!find(sheet, (n) => n.tag === "button"));
  button.fire("click");
  assert.deepEqual(prints, [1]);
  // No "Finish the course" text on an earned one.
  assert.doesNotMatch(page.textContent, /Finish the course/);
});

test("without an avatar the certificate shows plain Terry; one lesson is singular", () => {
  const page = certificatePage("mini", { ...EARNED, avatar: null, lessons: 1 }, () => {});
  assert.equal(find(page, (n) => n.tag === "img").attrs.src, "/avatars/terry.svg");
  assert.match(page.textContent, /1 lesson passed/);
});

test("a course not complete says what is left, with no sheet and no Download", () => {
  const page = certificatePage("sql", { complete: false, title: "SQL", done: 3, total: 5, remaining: ["Joins", "Grouping"] }, () => {});
  assert.equal(find(page, (n) => n.tag === "h1").textContent, "Finish the course to get its certificate");
  assert.match(page.textContent, /You've done 3 of 5 lessons\./);
  assert.deepEqual(all(page, (n) => n.tag === "li").map((n) => n.textContent), ["Joins", "Grouping"]);
  assert.ok(!find(page, (n) => hasClass(n, "certificate-sheet")));
  assert.ok(!find(page, (n) => n.tag === "button"));
  const back = find(page, (n) => n.tag === "a" && n.textContent === "Back to the course");
  assert.equal(back.attrs.href, "#/m/sql");
});

test("the course page's banner shows only when the certificate is earned", () => {
  assert.equal(certificateBanner("sql", null), null);
  const banner = certificateBanner("sql", { phrase: "completed" });
  assert.match(banner.textContent, /You've completed this course/);
  const link = find(banner, (n) => n.tag === "a");
  assert.equal(link.textContent, "Certificate");
  assert.equal(link.attrs.href, "#/certificate/sql");
  // Nothing the course tester reads as a lesson count or a pass.
  for (const cls of ["count", "pass-moment", "pass-word", "lessons"]) assert.ok(!find(banner, (n) => hasClass(n, cls)), cls);
});

test("My progress offers a Certificate link only on a course whose certificate is earned", () => {
  const mod = (certificate) => ({ id: "case 0", title: "Case 0", done: 8, total: 14, complete: certificate, certificate, chapters: [{ title: "The case", done: 8, total: 14, project: null }] });
  const link = (el) => find(el, (n) => n.tag === "a" && n.textContent === "Certificate");
  assert.ok(!link(modulePath(mod(false))));
  const a = link(modulePath(mod(true)));
  assert.equal(a.attrs.href, "#/certificate/case%200");
  assert.equal(a.attrs["aria-label"], "Certificate for Case 0");
  assert.equal(certificateHref("case 0"), "#/certificate/case%200");
});

test("dates read as day, month and year", () => {
  assert.equal(longDate("2026-01-09"), "9 January 2026");
  assert.equal(longDate("not a date"), "not a date");
});

test("the date is the moment's own local day, with that day's daylight saving", () => {
  // The learner's clock is in Sydney, now on daylight time (+11:00): a
  // date worked out from today's offset would be a day late in winter.
  const before = process.env.TZ;
  process.env.TZ = "Australia/Sydney";
  try {
    const at = (iso) => Date.parse(iso) / 1000;
    // The zone took: +10:00 in winter, +11:00 in summer.
    assert.equal(new Date("2026-07-01T00:00:00Z").getTimezoneOffset(), -600);
    assert.equal(new Date("2026-11-03T00:00:00Z").getTimezoneOffset(), -660);
    // 23:30 on 1 July is standard time (+10:00); at +11:00 it would be 2 July.
    assert.equal(certificateDate({ completed_at: at("2026-07-01T13:30:00Z"), completed_on: "2026-07-02" }), "1 July 2026");
    // The last evening before daylight saving starts (4 October 2026)...
    assert.equal(certificateDate({ completed_at: at("2026-10-03T13:30:00Z") }), "3 October 2026");
    // ...and the first, after it: 23:30 on 4 October is +11:00.
    assert.equal(certificateDate({ completed_at: at("2026-10-04T12:30:00Z") }), "4 October 2026");
    // An older server without `completed_at`: its `completed_on` as it is.
    assert.equal(certificateDate({ completed_on: "2026-11-03" }), "3 November 2026");
    const page = certificatePage("mini", { ...EARNED, completed_at: at("2026-07-01T13:30:00Z"), completed_on: "2026-07-02" }, () => {});
    assert.match(find(page, (n) => hasClass(n, "cert-meta")).textContent, /^1 July 2026 · /);
  } finally {
    if (before === undefined) delete process.env.TZ;
    else process.env.TZ = before;
  }
});

test("the print CSS hides the app and keeps the sheet cream on A4 landscape", () => {
  const css = fs.readFileSync(new URL("../../web/style.css", import.meta.url), "utf8");
  const sheet = css.slice(css.indexOf(".certificate-sheet {"));
  const rule = sheet.slice(0, sheet.indexOf("}"));
  // A fixed paper colour, never a theme token, so dark mode prints cream.
  assert.match(rule, /--cert-paper: #FBF5E6;/);
  assert.match(rule, /background: var\(--cert-paper\);/);
  assert.match(rule, /print-color-adjust: exact;/);
  assert.match(rule, /color-scheme: light;/);
  assert.match(css, /@page certificate \{ size: A4 landscape;/);
  const at = css.indexOf("@media print {");
  assert.ok(at >= 0, "a print block");
  const print = css.slice(at);
  // One page: the sheet is cut to fit A4 landscape rather than spilling
  // onto a blank second page.
  assert.match(print, /width: 297mm; height: 209mm;/);
  assert.match(print, /overflow: hidden;/);
  // The header and everything else around the sheet are hidden.
  assert.match(print, /body:has\(\.certificate-sheet\) > :not\(#view\)/);
  assert.match(print, /\.certificate-page > :not\(\.certificate-sheet\)/);
  assert.match(print, /display: none !important;/);
});
