// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Phase 15, the app name and theme choice (Theme_Choice_Design sections 4
// to 6): the picker shows only for two or more themes, says when a saved
// choice isn't available any more, and the header and browser title use
// the admin's app name whichever theme is in use.
import { test } from "node:test";
import assert from "node:assert/strict";
import { walk, FakeEl } from "./fake_dom.mjs";
import { appName, showAppName, themePicker } from "../../web/theme_choice.js";
import { prefsCard } from "../../web/views/account.js";
import { previewBrand, themeTags, accessBody, availabilityCard, UNREADABLE_RULE } from "../../web/views/settings.js";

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
  // And so from the preferences card.
  const card = prefsCard({}, () => {}, undefined, null, null, apiTheme(["arcade"]));
  assert.equal(find(card, (n) => n.className.includes("theme-picker-pref")), undefined);
  assert.equal(radios(card).length, 0);
  // Without /api/theme at all (the local app's profiles page): none either.
  const local = prefsCard({}, () => {});
  assert.equal(find(local, (n) => n.className.includes("theme-picker-pref")), undefined);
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

test("the preferences card saves a theme choice with the other keys", async () => {
  const sent = [];
  const saved = [];
  globalThis.fetch = async (url, opts) => {
    sent.push(JSON.parse(opts.body));
    return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => JSON.parse(opts.body), text: async () => opts.body };
  };
  const card = prefsCard({ theme: "brand", reduced_motion: null }, (p) => saved.push(p), undefined, null, null, apiTheme(["arcade", "studio"], { chosen: "brand", chosen_unavailable: true }));
  const note = find(card, (n) => n.className.includes("theme-unavailable"));
  assert.equal(note.hidden, false);
  const studio = radios(card).find((r) => r.attrs.value === "studio");
  studio.checked = true;
  studio.fire("change");
  await new Promise((r) => setTimeout(r, 10));
  delete globalThis.fetch;
  assert.equal(sent.length, 1, JSON.stringify(sent));
  assert.equal(sent[0].theme, "studio");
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
  assert.deepEqual(themeTags(t, true).map(([, x]) => x), ["Unapproved"]);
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
  // And so in the preferences card, with no picker.
  const card = prefsCard({ theme: "brand" }, () => {}, undefined, null, null, theme);
  const note = find(card, (n) => n.className.includes("theme-unavailable"));
  assert.equal(note.hidden, false);
  assert.equal(radios(card).length, 0);
  // Without a saved choice there is still nothing.
  assert.equal(themePicker({ theme: apiTheme(["arcade"]), chosen: null, onPick() {} }), null);
  p.show(null);
  assert.equal(p.el.hidden, true);
});

test("an unreadable rule warns and is never saved as everyone unless chosen", async () => {
  // The body: the rule is left out until the admin changes the editor.
  const all = { mode: "all", targets: [] };
  assert.deepEqual(accessBody(true, all, null, false), { approved: true });
  assert.deepEqual(accessBody(true, all, null, true), { approved: true, visibility: { mode: "all" } });
  const only = { mode: "only", targets: [{ user: "u1" }] };
  assert.deepEqual(accessBody(false, only, { mode: "all" }, false), { approved: false, visibility: { mode: "only", targets: [{ user: "u1" }] } });

  // The card: a warning, and saving the approval alone leaves the rule out.
  const sent = [];
  globalThis.fetch = async (url, opts = {}) => {
    const body = opts.body ? JSON.parse(opts.body) : null;
    if (opts.method === "PUT") sent.push({ url, body });
    const answer = String(url).includes("/api/manage/groups") ? { groups: [] } : String(url).includes("/api/manage/people") ? [] : { name: "brand", approved: body && body.approved, visibility: null, default: false };
    return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => answer, text: async () => JSON.stringify(answer) };
  };
  const detail = { theme: { display_name: "Brand" }, access: { approved: false, visibility: null, default: false } };
  const card = await availabilityCard("brand", detail, () => {}, { live: () => true, onLeave() {} });
  const warning = find(card, (n) => n.className.includes("rule-unreadable"));
  assert.equal(warning.hidden, false);
  assert.equal(warning.textContent, UNREADABLE_RULE);
  const approved = find(card, (n) => n.attrs.id === "theme-approved");
  approved.checked = true;
  approved.fire("change");
  const save = find(card, (n) => n.tag === "button" && n.textContent === "Save availability");
  assert.equal(save.disabled, false);
  save.fire("click");
  await new Promise((r) => setTimeout(r, 10));
  delete globalThis.fetch;
  assert.equal(sent.length, 1);
  assert.match(sent[0].url, /\/api\/themes\/brand\/access$/);
  assert.deepEqual(sent[0].body, { approved: true });
  // Still unreadable after the save: the warning stays.
  assert.equal(warning.hidden, false);
});
