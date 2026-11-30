// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Plan 18 Task 8 (Admin_And_Profile_Design sections 5 and 6): the profile
// page's cards in order, the Theme and Preferences cards saving through one
// saver, the Certificates card, and the local app's Theme card.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import "./fake_dom.mjs";
import { walk } from "./fake_dom.mjs";
import { accountView, prefsSaver, themeCard, prefsCard, certificatesCard } from "../../web/views/account.js";
import { profilesView } from "../../web/views/profiles.js";

const find = (el, pred) => walk(el).find((n) => n.tag && pred(n));
const all = (el, pred) => walk(el).filter((n) => n.tag && pred(n));
const h2s = (el) => all(el, (n) => n.tag === "h2").map((n) => n.textContent.trim());
const settle = () => new Promise((r) => setTimeout(r, 10));
const answer = (body, status = 200) => ({ ok: status < 400, status, headers: { get: () => "application/json" }, json: async () => body, text: async () => JSON.stringify(body) });

const entry = (name) => ({ name, display_name: name[0].toUpperCase() + name.slice(1), mode: "light", swatch: {} });
const apiTheme = (names, extra = {}) => ({ name: names[0], default: names[0], app_name: "Acme", eligible: names.map(entry), chosen: null, chosen_unavailable: false, ...extra });

/** A fetch stand-in: every GET answers `[]`; each PUT /api/prefs waits
 * until the test settles it, so the test picks the order they answer in. */
function stubPrefs() {
  const puts = [];
  globalThis.fetch = (url, opts = {}) => {
    if (opts.method !== "PUT") return Promise.resolve(answer([]));
    const body = JSON.parse(opts.body);
    return new Promise((resolve) => {
      puts.push({
        body,
        ok: () => resolve(answer(body)),
        fail: () => resolve(answer({ error: "Nope." }, 422)),
      });
    });
  };
  return puts;
}

const ADMIN = { id: "u1", display_name: "Ada", username: "ada", roles: ["admin", "learner"] };

test("profile_sections_in_order", async () => {
  globalThis.fetch = async () => answer([]);
  const page = accountView({ me: ADMIN, onSignOut() {}, prefs: {}, onPrefs() {}, summary: { modules: [] }, theme: apiTheme(["studio", "arcade"]) });
  assert.equal(find(page, (n) => n.tag === "h1").textContent, "Your profile");
  // Details first, without a heading of its own.
  const first = page.children.filter((c) => c.tag === "section")[0];
  assert.ok(find(first, (n) => n.className === "account-details"));
  assert.deepEqual(h2s(page), ["Theme", "Preferences", "Certificates", "Devices", "Pair a device", "Sign out"]);
  assert.ok(!h2s(page).includes("Admin"), "no Admin card for an admin");
  assert.equal(find(page, (n) => n.tag === "a" && n.attrs.href === "#/admin/users"), undefined);
  // The Sign out button still ends the session.
  let out = 0;
  const p2 = accountView({ me: ADMIN, onSignOut: () => out++, prefs: {}, onPrefs() {}, theme: apiTheme(["studio"]) });
  find(p2, (n) => n.tag === "button" && n.textContent.includes("Sign out")).fire("click");
  assert.equal(out, 1);
  // The installed app: Storage after Certificates, then Devices.
  const store = async () => ({ courses: async () => [], refused: async () => [], removedCourses: async () => [] });
  const phone = accountView({ me: ADMIN, onSignOut() {}, prefs: {}, onPrefs() {}, theme: apiTheme(["studio"]), phone: { store, ctx: null } });
  await settle();
  delete globalThis.fetch;
  assert.deepEqual(h2s(phone).map((t) => t.replace(/ .*/, "")), ["Theme", "Preferences", "Certificates", "Storage", "Devices", "Pair", "Sign"]);
});

test("theme_and_prefs_cards_share_one_saver", async () => {
  const puts = stubPrefs();
  const saved = [];
  const saver = prefsSaver({ theme: null, reduced_motion: null }, (p) => saved.push(p));
  const seen = [];
  saver.onChange((p) => seen.push(p));
  const a = saver.save({ theme: "brand" });
  const b = saver.save({ reduced_motion: true });
  assert.equal(puts.length, 2);
  // The second answers first, then the first.
  puts[1].ok();
  await b;
  puts[0].ok();
  await a;
  assert.equal(puts.at(-1).body.theme, "brand");
  assert.equal(puts.at(-1).body.reduced_motion, true);
  assert.equal(saver.current().theme, "brand");
  assert.equal(saver.current().reduced_motion, true);
  assert.equal(saved.length, 2);
  assert.equal(seen.length, 2);
  assert.equal(seen.at(-1).theme, "brand");
  assert.equal(seen.at(-1).reduced_motion, true);

  // The same through the two cards: a theme picked, then Reduce motion
  // ticked before the first save answers.
  const puts2 = stubPrefs();
  const s2 = prefsSaver({}, () => {});
  const tc = themeCard({ theme: apiTheme(["studio", "brand"]), saver: s2 });
  const pc = prefsCard(s2, undefined, null, null);
  const brand = find(tc, (n) => n.tag === "input" && n.attrs.value === "brand");
  brand.checked = true;
  brand.fire("change");
  const motion = find(pc, (n) => n.attrs.id === "pref-motion");
  motion.checked = true;
  motion.fire("change");
  assert.equal(puts2.length, 2);
  puts2[1].ok();
  await settle();
  puts2[0].ok();
  await settle();
  delete globalThis.fetch;
  assert.deepEqual([puts2[1].body.theme, puts2[1].body.reduced_motion], ["brand", true]);
  assert.deepEqual([s2.current().theme, s2.current().reduced_motion], ["brand", true]);
  assert.equal(brand.checked, true);
  assert.equal(motion.checked, true);
});

test("failed_save_restores_only_that_change", async () => {
  const puts = stubPrefs();
  const saved = [];
  const saver = prefsSaver({ theme: null, reduced_motion: null, game: null }, (p) => saved.push(p));
  // The first is kept; the second fails and goes back; the first stays.
  const a = saver.save({ theme: "brand" });
  puts[0].ok();
  await a;
  const b = saver.save({ reduced_motion: true });
  puts[1].fail();
  await assert.rejects(b, /Nope\./);
  assert.equal(saver.current().theme, "brand");
  assert.equal(saver.current().reduced_motion, null);
  assert.equal(saved.length, 1, "a failed save isn't reported as saved");

  // One fails while a later one is still waiting: only its own key goes back.
  const c = saver.save({ game: false });
  const d = saver.save({ reduced_motion: true });
  puts[2].fail();
  await assert.rejects(c);
  assert.equal(saver.current().game, null);
  assert.equal(saver.current().reduced_motion, true);
  puts[3].ok();
  await d;
  assert.equal(saver.current().reduced_motion, true);
  assert.equal(saver.current().theme, "brand");

  // The card puts its control back and says why.
  const s2 = prefsSaver({ reduced_motion: null }, () => {});
  const card = prefsCard(s2, undefined, null, null);
  const motion = find(card, (n) => n.attrs.id === "pref-motion");
  motion.checked = true;
  motion.fire("change");
  puts[4].fail();
  await settle();
  delete globalThis.fetch;
  assert.equal(motion.checked, false);
  assert.match(card.textContent, /Not saved: Nope\./);
});

test("certificates_count_and_link", () => {
  const summary = (n) => ({ modules: [...Array(4)].map((_, i) => ({ id: `m${i}`, certificate: i < n ? { id: `c${i}` } : null })) });
  const text = (card) => all(card, (n) => n.tag === "p").map((p) => p.textContent);
  const link = (card) => find(card, (n) => n.tag === "a");
  for (const [n, line] of [
    [0, "No certificates yet. You earn one by finishing a course."],
    [1, "1 certificate earned"],
    [3, "3 certificates earned"],
  ]) {
    const card = certificatesCard(summary(n));
    assert.equal(find(card, (x) => x.tag === "h2").textContent, "Certificates");
    assert.ok(text(card).includes(line), `${n}: ${text(card)}`);
    assert.equal(link(card).attrs.href, "#/progress");
    assert.equal(link(card).textContent, "Open My progress");
  }
  // No summary (no signal): the link only.
  const none = certificatesCard(null);
  assert.deepEqual(text(none), ["Open My progress"]);
  assert.equal(link(none).attrs.href, "#/progress");
});

test("one theme says so, and keeps the unavailable note", () => {
  const saver = prefsSaver({}, () => {});
  const one = themeCard({ theme: apiTheme(["studio"]), saver });
  assert.match(one.textContent, /Only one theme is available to you\./);
  assert.equal(find(one, (n) => n.className.includes("theme-unavailable")), undefined);
  const gone = themeCard({ theme: apiTheme(["studio"], { chosen: "brand", chosen_unavailable: true }), saver: prefsSaver({ theme: "brand" }, () => {}) });
  assert.match(gone.textContent, /Only one theme is available to you\./);
  assert.equal(find(gone, (n) => n.className.includes("theme-unavailable")).hidden, false);
});

test("only_one_theme_line_needs_exactly_one", () => {
  const line = /Only one theme is available to you\./;
  assert.match(themeCard({ theme: apiTheme(["studio"]), saver: prefsSaver({}, () => {}) }).textContent, line);
  // /api/theme failed, or names none: the card knows of no theme, so it says nothing about how many.
  assert.doesNotMatch(themeCard({ theme: null, saver: prefsSaver({}, () => {}) }).textContent, line);
  assert.doesNotMatch(themeCard({ theme: { eligible: [] }, saver: prefsSaver({}, () => {}) }).textContent, line);
  assert.doesNotMatch(themeCard({ theme: apiTheme(["studio", "brand"]), saver: prefsSaver({}, () => {}) }).textContent, line);
});

test("not_saved_clears_when_a_later_save_keeps_it", async () => {
  const puts = stubPrefs();
  const saver = prefsSaver({}, () => {});
  const tc = themeCard({ theme: apiTheme(["studio", "brand"]), saver });
  const pc = prefsCard(saver, undefined, null, null);
  // The card's own line is its last status (the picker has one of its own).
  const status = (card) => all(card, (n) => n.attrs.role === "status").at(-1).textContent;
  const brand = find(tc, (n) => n.tag === "input" && n.attrs.value === "brand");
  brand.checked = true;
  brand.fire("change");
  const motion = find(pc, (n) => n.attrs.id === "pref-motion");
  motion.checked = true;
  motion.fire("change");
  // The theme's save fails first: its card says so.
  puts[0].fail();
  await settle();
  assert.match(status(tc), /^Not saved: Nope\./);
  // The later save carried the theme and is kept: both cards match the server, and say Saved.
  puts[1].ok();
  await settle();
  delete globalThis.fetch;
  assert.equal(puts[1].body.theme, "brand");
  assert.equal(saver.current().theme, "brand");
  assert.equal(brand.checked, true);
  assert.equal(status(tc), "Saved");
  assert.equal(status(pc), "Saved");
});

// Admin header follow-up M11: the later save comes back first and is
// kept, then the earlier one fails. The kept save carried the earlier
// change, so nothing is unsaved: the card says Saved, not Not saved.
test("reverse_order_failure_after_a_kept_save_reads_saved", async () => {
  const puts = stubPrefs();
  const saver = prefsSaver({}, () => {});
  const tc = themeCard({ theme: apiTheme(["studio", "brand"]), saver });
  const pc = prefsCard(saver, undefined, null, null);
  const status = (card) => all(card, (n) => n.attrs.role === "status").at(-1).textContent;
  const brand = find(tc, (n) => n.tag === "input" && n.attrs.value === "brand");
  brand.checked = true;
  brand.fire("change");
  const motion = find(pc, (n) => n.attrs.id === "pref-motion");
  motion.checked = true;
  motion.fire("change");
  // The later save (Preferences, carrying the theme too) answers first.
  puts[1].ok();
  await settle();
  // Then the theme's own save fails.
  puts[0].fail();
  await settle();
  delete globalThis.fetch;
  assert.equal(puts[1].body.theme, "brand");
  assert.equal(saver.current().theme, "brand");
  assert.equal(brand.checked, true);
  assert.equal(status(tc), "Saved");
  assert.equal(status(pc), "Saved");
});

test("not_saved_stays_when_a_later_save_lacks_the_change", async () => {
  const puts = stubPrefs();
  const saver = prefsSaver({}, () => {});
  const tc = themeCard({ theme: apiTheme(["studio", "brand"]), saver });
  const pc = prefsCard(saver, undefined, null, null);
  const status = (card) => all(card, (n) => n.attrs.role === "status").at(-1).textContent;
  const brand = find(tc, (n) => n.tag === "input" && n.attrs.value === "brand");
  brand.checked = true;
  brand.fire("change");
  // The theme's save fails and is undone before anything else is sent.
  puts[0].fail();
  await settle();
  assert.match(status(tc), /^Not saved: Nope\./);
  // A later Preferences save doesn't carry the theme: the theme card still says Not saved.
  const motion = find(pc, (n) => n.attrs.id === "pref-motion");
  motion.checked = true;
  motion.fire("change");
  puts[1].ok();
  await settle();
  delete globalThis.fetch;
  assert.notEqual(puts[1].body.theme, "brand");
  assert.match(status(tc), /^Not saved: Nope\./);
  assert.equal(status(pc), "Saved");
});

test("local_profiles_has_theme_card", async () => {
  globalThis.fetch = async () => answer([]);
  const ctx = { me: { os: null }, summary: null, theme: { game: false }, learner: { name: "Alex" } };
  const page = await profilesView({ prefs: {}, onSwitched() {}, onPrefs() {} }, ctx);
  delete globalThis.fetch;
  assert.deepEqual(h2s(page), ["On this computer", "Add a profile", "Preferences", "Theme", "Sync"]);
  const card = page.children.filter((c) => c.tag === "section")[3];
  assert.ok(all(card, (n) => n.tag === "p").some((p) => p.textContent === "Choose and edit this app's theme."));
  const a = find(card, (n) => n.tag === "a");
  assert.equal(a.attrs.href, "#/settings/theme");
  assert.equal(a.textContent, "Theme settings");
  // No picker locally: the theme page is where it's chosen.
  assert.equal(find(page, (n) => n.className.includes("theme-picker-pref")), undefined);
});

test("the header names the profile, and the local Theme link is gone", () => {
  const src = fs.readFileSync(new URL("../../web/app.js", import.meta.url), "utf8");
  assert.ok(src.includes('href: "#/account", title: "Your profile", "aria-label": `Your profile: ${learner.name}`'));
  assert.ok(!src.includes("Your account"));
  // The local app reaches its theme page from the profiles page's Theme card.
  assert.ok(!src.includes("localThemeLink"));
  assert.ok(!src.includes('"data-nav": "theme"'));
});
