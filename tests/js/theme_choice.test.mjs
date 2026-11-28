// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Phase 15, the app name and theme choice (Theme_Choice_Design sections 4
// to 6): the picker shows only for two or more themes, says when a saved
// choice isn't available any more, and the header and browser title use
// the admin's app name whichever theme is in use.
import { test } from "node:test";
import assert from "node:assert/strict";
import { walk, FakeEl } from "./fake_dom.mjs";
import { appName, showAppName, themePicker } from "../../web/theme_choice.js";
import { prefsCard, prefsSaver, themeCard } from "../../web/views/account.js";
import { previewBrand, themeTags, themeAccessBody, availabilityCard, settingsView, UNREADABLE_RULE, UNREADABLE_LIST_HINT } from "../../web/views/settings.js";

const find = (el, pred) => walk(el).find((n) => n.tag && pred(n));
const all = (el, pred) => walk(el).filter((n) => n.tag && pred(n));
const radios = (el) => all(el, (n) => n.tag === "input" && n.attrs.type === "radio");

const entry = (name, display_name, accent = "#0E6E66") => ({ name, display_name, mode: "light", swatch: { ground: "#F6F5F1", surface: "#FFFFFF", accent, text: "#1A1A1A" } });

/** /api/theme for someone who may use `names` (the first is the default). */
function apiTheme(names, extra = {}) {
  const eligible = names.map((n) => entry(n, n[0].toUpperCase() + n.slice(1)));
  return { name: names[0], display_name: eligible[0].display_name, app_name: "Acme Academy", default: names[0], eligible, chosen: null, chosen_unavailable: false, ...extra };
}

test("the picker is left out with one theme", () => {
  assert.equal(themePicker({ theme: apiTheme(["arcade"]), onPick() {} }), null);
  assert.equal(themePicker({ theme: { eligible: [] }, onPick() {} }), null);
  assert.equal(themePicker({ theme: {}, onPick() {} }), null);
  // And so from the Theme card.
  const card = themeCard({ theme: apiTheme(["arcade"]), saver: prefsSaver({}, () => {}) });
  assert.equal(find(card, (n) => n.className.includes("theme-picker-pref")), undefined);
  assert.equal(radios(card).length, 0);
  // The preferences card never has one (Plan 18: it moved to the Theme card).
  const prefs = prefsCard(prefsSaver({}, () => {}));
  assert.equal(find(prefs, (n) => n.className.includes("theme-picker-pref")), undefined);
});

test("with two or more themes the picker offers each, with a swatch", () => {
  const picked = [];
  const p = themePicker({ theme: apiTheme(["arcade", "studio", "brand"]), chosen: "studio", onPick: (n) => picked.push(n) });
  const rs = radios(p.el);
  assert.deepEqual(rs.map((r) => r.attrs.value), ["arcade", "studio", "brand"]);
  assert.deepEqual(rs.map((r) => r.checked), [false, true, false]);
  assert.match(p.el.textContent, /Arcade \(default\)/);
  const sw = all(p.el, (n) => n.className === "theme-swatch");
  assert.equal(sw.length, 3);
  assert.equal(sw[1].style.background, "#F6F5F1");
  assert.equal(sw[1].attrs["aria-hidden"], "true");
  // Picking a theme saves its name; the default saves null (follow it).
  rs[2].checked = true;
  rs[2].fire("change");
  rs[0].checked = true;
  rs[0].fire("change");
  assert.deepEqual(picked, ["brand", null]);
  // No choice: the default is checked.
  const q = themePicker({ theme: apiTheme(["arcade", "studio"]), onPick() {} });
  assert.deepEqual(radios(q.el).map((r) => r.checked), [true, false]);
});

test("a swatch never takes a colour that isn't a hex value", () => {
  const theme = apiTheme(["arcade", "studio"]);
  theme.eligible[1].swatch = { ground: "url(x)", accent: "red; background: url(y)" };
  const p = themePicker({ theme, onPick() {} });
  const sw = all(p.el, (n) => n.className === "theme-swatch")[1];
  assert.equal(sw.style.background, undefined);
  assert.equal(sw.style.borderColor, undefined);
});

test("a saved choice that isn't available any more says so and stays", () => {
  const theme = apiTheme(["arcade", "studio"], { chosen: "brand", chosen_unavailable: true });
  const p = themePicker({ theme, chosen: "brand", onPick() {} });
  const note = find(p.el, (n) => n.className.includes("theme-unavailable"));
  assert.equal(note.hidden, false);
  assert.equal(note.textContent, "Your chosen theme isn't available to you any more; you're on Arcade.");
  assert.equal(note.attrs.role, "status");
  // The page is on the default meanwhile.
  assert.deepEqual(radios(p.el).map((r) => r.checked), [true, false]);
  // Picking another clears the note.
  p.show("studio");
  assert.equal(note.hidden, true);
  assert.equal(note.textContent, "");
  p.show(null);
  assert.equal(note.hidden, true);
});

test("the Theme card saves a theme choice with the other keys", async () => {
  const sent = [];
  const saved = [];
  globalThis.fetch = async (url, opts) => {
    sent.push(JSON.parse(opts.body));
    return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => JSON.parse(opts.body), text: async () => opts.body };
  };
  const card = themeCard({ theme: apiTheme(["arcade", "studio"], { chosen: "brand", chosen_unavailable: true }), saver: prefsSaver({ theme: "brand", reduced_motion: null }, (p) => saved.push(p)) });
  const note = find(card, (n) => n.className.includes("theme-unavailable"));
  assert.equal(note.hidden, false);
  const studio = radios(card).find((r) => r.attrs.value === "studio");
  studio.checked = true;
  studio.fire("change");
  await new Promise((r) => setTimeout(r, 10));
  delete globalThis.fetch;
  assert.equal(sent.length, 1, JSON.stringify(sent));
  assert.equal(sent[0].theme, "studio");
  assert.equal(sent[0].reduced_motion, null);
  assert.equal(saved.at(-1).theme, "studio");
  assert.equal(note.hidden, true);
});

test("the header and title use the app name, never the theme's", () => {
  const doc = { title: "Training" };
  const brand = new FakeEl("a");
  const logo = new FakeEl("img");
  const theme = { name: "brand", display_name: "Brand Theme", app_name: "Acme Academy" };
  assert.equal(showAppName(theme, brand, logo, doc), "Acme Academy");
  assert.equal(doc.title, "Acme Academy");
  assert.equal(brand.children[0], logo);
  assert.equal(brand.textContent, "Acme Academy");
  assert.ok(!brand.textContent.includes("Brand Theme"));
  // Another theme, the same name.
  showAppName({ ...theme, name: "studio", display_name: "Studio" }, brand, logo, doc);
  assert.equal(doc.title, "Acme Academy");
  // Before the server answers: "Training".
  assert.equal(appName(undefined), "Training");
  assert.equal(appName({ app_name: "  " }), "Training");
});

test("the configurator's preview and tags follow the server's rules", () => {
  const m = { display_name: "Brand Theme" };
  // Server: the app name whichever theme; local: as its header works it out.
  assert.equal(previewBrand(m, false, "Acme Academy"), "Acme Academy");
  assert.equal(previewBrand(m, true, "Acme Academy"), "Acme Academy");
  assert.equal(previewBrand(m, false), "Brand Theme");
  assert.equal(previewBrand(m, true), "Training");
  const t = { name: "brand", builtin: false, active: false, access: { approved: false } };
  assert.deepEqual(themeTags(t, true).map(([, x]) => x), ["Not enabled"]);
  assert.deepEqual(themeTags({ ...t, active: true, access: { approved: true } }, true).map(([, x]) => x), ["Default"]);
  // The local app has no approval: as before.
  assert.deepEqual(themeTags({ ...t, active: true }).map(([, x]) => x), ["In use"]);
});

test("with only the default left, an unavailable saved choice still gets its note", () => {
  const theme = apiTheme(["arcade"], { chosen: "brand", chosen_unavailable: true });
  const p = themePicker({ theme, chosen: "brand", onPick() {} });
  assert.ok(p, "the note shows on its own");
  assert.equal(radios(p.el).length, 0);
  assert.equal(p.el.textContent, "Your chosen theme isn't available to you any more; you're on Arcade.");
  assert.equal(p.el.hidden, false);
  // And so in the Theme card, with no picker.
  const card = themeCard({ theme, saver: prefsSaver({ theme: "brand" }, () => {}) });
  const note = find(card, (n) => n.className.includes("theme-unavailable"));
  assert.equal(note.hidden, false);
  assert.equal(radios(card).length, 0);
  // Without a saved choice there is still nothing.
  assert.equal(themePicker({ theme: apiTheme(["arcade"]), chosen: null, onPick() {} }), null);
  p.show(null);
  assert.equal(p.el.hidden, true);
});

// Plan 18 Task 7 (spec section 4): Enabled, and Who can use it, where an
// empty list means everyone.

const settle = () => new Promise((r) => setTimeout(r, 10));
const liveCtx = { live: () => true, onLeave() {} };

/** A fetch stand-in for the availability card: groups, people, and each
 * PUT to the access route recorded and answered with `answer(body)`. */
function stubAccess(answer) {
  const sent = [];
  globalThis.fetch = async (url, opts = {}) => {
    const body = opts.body ? JSON.parse(opts.body) : null;
    if (opts.method === "PUT") sent.push({ url, body });
    const u = String(url);
    const r = u.includes("/api/manage/groups") ? { groups: [{ id: "g1", name: "Sydney cohort" }] } : u.includes("/api/manage/people") ? [] : answer(body);
    return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => r, text: async () => JSON.stringify(r) };
  };
  return sent;
}

const card = (access) => availabilityCard("brand", { theme: { display_name: "Brand" }, access: { default: false, ...access } }, () => {}, liveCtx);
const saveButton = (c) => find(c, (n) => n.tag === "button" && n.textContent === "Save availability");
const enabledBox = (c) => find(c, (n) => n.attrs.id === "theme-enabled");

test("empty_list_saves_as_all", () => {
  assert.deepEqual(themeAccessBody(true, [], { mode: "all" }, true), { approved: true, visibility: { mode: "all" } });
  // Untouched, a readable rule is still sent as the list reads.
  assert.deepEqual(themeAccessBody(true, [], { mode: "all" }, false), { approved: true, visibility: { mode: "all" } });
});

test("list_saves_as_only", () => {
  assert.deepEqual(themeAccessBody(true, [{ group: "g" }], { mode: "all" }, true), { approved: true, visibility: { mode: "only", targets: [{ group: "g" }] } });
});

test("unticking_keeps_the_list", async () => {
  const stored = { mode: "only", targets: [{ user: "u" }] };
  assert.deepEqual(themeAccessBody(false, [{ user: "u" }], stored, false), { approved: false, visibility: { mode: "only", targets: [{ user: "u" }] } });
  // The card: unticking keeps the list on screen and in the save.
  const sent = stubAccess((b) => ({ name: "brand", approved: b.approved, visibility: b.visibility, default: false }));
  const c = await card({ approved: true, visibility: stored });
  const box = enabledBox(c);
  assert.equal(box.checked, true);
  assert.match(c.textContent, /Ticked: people can choose it in their profile\./);
  assert.equal(find(c, (n) => n.textContent === "Unticked, nobody can choose it. The list is kept, so ticking it again restores it.").hidden, true);
  box.checked = false;
  box.fire("change");
  assert.equal(find(c, (n) => n.textContent === "Unticked, nobody can choose it. The list is kept, so ticking it again restores it.").hidden, false);
  assert.equal(saveButton(c).disabled, false);
  saveButton(c).fire("click");
  await settle();
  delete globalThis.fetch;
  assert.equal(sent.length, 1);
  assert.deepEqual(sent[0].body, { approved: false, visibility: { mode: "only", targets: [{ user: "u" }] } });
});

test("except_kept_until_replaced", async () => {
  const stored = { mode: "except", targets: [{ user: "u1" }] };
  assert.deepEqual(themeAccessBody(true, [], stored, false), { approved: true });
  const sent = stubAccess((b) => ({ name: "brand", approved: b.approved, visibility: b.visibility || stored, default: false }));
  const c = await card({ approved: false, visibility: stored });
  const legend = find(c, (n) => n.tag === "legend");
  assert.equal(legend.textContent, "Who can use it");
  assert.match(c.textContent, /Everyone except A person can use this theme\./);
  assert.equal(radios(c).length, 0);
  assert.equal(find(c, (n) => n.className.includes("vis-targets")), undefined, "no list editor yet");
  // Saving Enabled alone leaves the rule out.
  enabledBox(c).checked = true;
  enabledBox(c).fire("change");
  saveButton(c).fire("click");
  await settle();
  assert.deepEqual(sent[0].body, { approved: true });
  // Replace with a list swaps in the list editor, empty.
  const replace = find(c, (n) => n.tag === "button" && n.textContent === "Replace with a list");
  replace.fire("click");
  assert.ok(find(c, (n) => n.className.includes("vis-targets")));
  assert.equal(find(c, (n) => n.className.includes("except-box")), undefined);
  assert.equal(find(c, (n) => n.className.includes("vis-summary")).textContent, "Everyone can use this theme.");
  assert.equal(radios(c).length, 0);
  assert.equal(saveButton(c).disabled, false);
  saveButton(c).fire("click");
  await settle();
  delete globalThis.fetch;
  assert.deepEqual(sent[1].body, { approved: true, visibility: { mode: "all" } });
});

test("unreadable_rule_warns_and_is_not_sent_untouched", async () => {
  // The body: the rule is left out until the admin changes the list.
  assert.deepEqual(themeAccessBody(true, [], null, false), { approved: true });
  assert.deepEqual(themeAccessBody(true, [], null, true), { approved: true, visibility: { mode: "all" } });
  assert.deepEqual(themeAccessBody(true, [{ user: "u1" }], undefined, true), { approved: true, visibility: { mode: "only", targets: [{ user: "u1" }] } });

  // The card: a warning above the editor, and saving Enabled alone leaves the rule out.
  const sent = stubAccess((b) => ({ name: "brand", approved: b && b.approved, visibility: null, default: false }));
  const c = await card({ approved: false, visibility: null });
  const warning = find(c, (n) => n.className.includes("rule-unreadable"));
  assert.equal(warning.hidden, false);
  assert.equal(warning.textContent, UNREADABLE_RULE);
  const order = walk(c);
  assert.ok(order.indexOf(warning) < order.findIndex((n) => n.className && n.className.includes("visibility-editor")), "the warning sits above the editor");
  assert.equal(find(c, (n) => n.className.includes("vis-summary")).textContent, UNREADABLE_LIST_HINT);
  enabledBox(c).checked = true;
  enabledBox(c).fire("change");
  assert.equal(saveButton(c).disabled, false);
  saveButton(c).fire("click");
  await settle();
  delete globalThis.fetch;
  assert.equal(sent.length, 1);
  assert.match(sent[0].url, /\/api\/themes\/brand\/access$/);
  assert.deepEqual(sent[0].body, { approved: true });
  // Still unreadable after the save: the warning stays.
  assert.equal(warning.hidden, false);
});

test("unreadable_rule_summary_never_says_everyone_untouched", async () => {
  assert.equal(UNREADABLE_LIST_HINT, "Add people or groups, or leave the list empty for everyone.");
  const sent = stubAccess((b) => ({ name: "brand", approved: b.approved, visibility: null, default: false }));
  const c = await card({ approved: true, visibility: null });
  const summary = () => find(c, (n) => n.className.includes("vis-summary")).textContent;
  // Under the warning, the empty list doesn't claim everyone.
  assert.equal(summary(), UNREADABLE_LIST_HINT);
  assert.doesNotMatch(c.textContent, /Everyone can use this theme\./);
  // Unticking Enabled leaves the list untouched, so the hint stays.
  enabledBox(c).checked = false;
  enabledBox(c).fire("change");
  assert.equal(summary(), UNREADABLE_LIST_HINT);
  // A save that leaves the rule unreadable keeps it too.
  saveButton(c).fire("click");
  await settle();
  assert.deepEqual(sent[0].body, { approved: false });
  assert.equal(summary(), UNREADABLE_LIST_HINT);
  // Touching the list shows what it now means.
  const select = find(c, (n) => n.tag === "select");
  select.value = "g1";
  find(c, (n) => n.tag === "button" && n.textContent === "Add group").fire("click");
  assert.equal(summary(), "Only the group Sydney cohort can use this theme (and admins and facilitators).");
  const remove = find(c, (n) => n.tag === "button" && n.textContent === "Remove");
  remove.fire("click");
  assert.equal(summary(), "Everyone can use this theme.");
  delete globalThis.fetch;
});

test("default_theme_controls_fixed", async () => {
  const c = await availabilityCard("studio", { theme: { display_name: "Studio" }, access: { default: true, approved: true, visibility: { mode: "all" } } }, () => {}, liveCtx);
  const box = enabledBox(c);
  assert.equal(box.checked, true);
  assert.equal(box.disabled, true);
  assert.match(c.textContent, /Enabled/);
  assert.match(c.textContent, /This is the default theme, so it is enabled for everyone\. Make another theme the default to restrict it\./);
  assert.equal(find(c, (n) => n.tag === "button"), undefined, "no Save");
  assert.equal(find(c, (n) => n.tag === "fieldset"), undefined, "no Who can use it");
});

test("theme_links_follow_base", async () => {
  const list = [
    { name: "studio", display_name: "Studio", builtin: true, active: true, access: { approved: true } },
    { name: "brand", display_name: "Brand", builtin: true, active: false, access: { approved: false } },
  ];
  globalThis.window = { addEventListener() {}, removeEventListener() {} };
  globalThis.fetch = async (url) => {
    const u = String(url);
    const r = u.endsWith("/api/themes")
      ? list
      : u.includes("/preview")
        ? { ok: true, css: "", diagnostics: [], warnings: [] }
        : { builtin: true, active: true, theme: { display_name: "Studio", fonts: {} }, families: [], logo_url: null, access: { default: true, approved: true, visibility: { mode: "all" } } };
    return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => r, text: async () => JSON.stringify(r) };
  };
  const me = { role: "server", id: "u1", roles: ["admin"] };
  const page = await settingsView({ name: "studio", base: "#/admin/themes" }, { me, theme: { app_name: "Acme" }, live: () => true, onLeave() {}, reloadTheme: async () => {} });
  await settle();
  delete globalThis.fetch;
  delete globalThis.window;
  const picker = find(page, (n) => n.className === "theme-picker");
  assert.deepEqual(all(picker, (n) => n.tag === "a").map((a) => a.attrs.href), ["#/admin/themes?name=studio", "#/admin/themes?name=brand"]);
  // On the server: the Admin tabs, with Themes current, and no app name card.
  const nav = find(page, (n) => n.tag === "nav" && n.attrs["aria-label"] === "Admin");
  assert.ok(nav);
  assert.equal(find(page, (n) => n.className.includes("app-name-card")), undefined);
  assert.match(picker.textContent, /Not enabled/);
});
