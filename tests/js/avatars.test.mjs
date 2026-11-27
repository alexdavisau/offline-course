// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Phase 13, Terry avatars (Avatars_Design sections 3 and 4): the picker,
// the header image, My progress and the pass panel's "New avatar" line.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { walk } from "./fake_dom.mjs";
import { avatarImg, avatarPicker, avatarStrip, chosenAvatar, newAvatarLines, visibleAvatars } from "../../web/avatars.js";
import { prefsCard, prefsSaver } from "../../web/views/account.js";
import { levelCard } from "../../web/views/progress.js";
import { renderPass } from "../../web/views/lesson.js";

const find = (el, pred) => walk(el).find((n) => n.tag && pred(n));
const all = (el, pred) => walk(el).filter((n) => n.tag && pred(n));
const tiles = (el) => all(el, (n) => n.tag === "button" && n.attrs["data-avatar"]);
const tick = (n) => new Promise((r) => setTimeout(r, n || 0));

/** /api/progress's avatars at level 3, with no course finished. */
const AVATARS = [
  { id: "terry", name: "Terry", unlocked: true, rule: "Yours from the start" },
  { id: "teacher", name: "Teacher Terry", unlocked: true, rule: "Reach level 3" },
  { id: "scientist", name: "Scientist Terry", unlocked: false, rule: "Reach level 5" },
  { id: "detective", name: "Detective Terry", unlocked: false, rule: "Finish a whole course" },
  { id: "terrydactyl", name: "Terrydactyl", unlocked: false, rule: "Reach level 8" },
];

test("an avatar is an image of its served art, never inlined", () => {
  const img = avatarImg("teacher", { size: 92, alt: "Teacher Terry avatar" });
  assert.equal(img.tag, "img");
  assert.equal(img.attrs.src, "/avatars/teacher.svg");
  assert.equal(img.attrs.alt, "Teacher Terry avatar");
  assert.equal(img.attrs.width, "92");
  // Beside a name, the alt is empty.
  assert.equal(avatarImg("terry").attrs.alt, "");
});

test("the picker: unlocked tiles pick, the current one is pressed, locked ones say how", () => {
  const picked = [];
  const p = avatarPicker({ avatars: AVATARS, current: "teacher", game: true, onPick: (id) => picked.push(id) });
  const ts = tiles(p.el);
  assert.deepEqual(ts.map((t) => t.attrs["data-avatar"]), ["terry", "teacher", "scientist", "detective", "terrydactyl"]);
  const [terry, teacher, scientist, detective] = ts;
  assert.equal(terry.attrs.type, "button");
  assert.equal(terry.attrs["aria-label"], "Terry");
  assert.equal(terry.attrs["aria-pressed"], "false");
  assert.equal(teacher.attrs["aria-pressed"], "true");
  assert.match(teacher.className, /current/);
  // Locked: aria-disabled but still focusable (Tab reaches it, so its
  // rule is read out), greyed, and the rule is in its name and on the tile.
  assert.ok(!("disabled" in scientist.attrs));
  assert.equal(scientist.attrs["aria-disabled"], "true");
  assert.ok(!("aria-pressed" in scientist.attrs));
  assert.ok(!("aria-disabled" in terry.attrs));
  assert.match(scientist.className, /locked/);
  assert.equal(scientist.attrs["aria-label"], "Scientist Terry, locked. Reach level 5");
  assert.match(scientist.textContent, /Reach level 5/);
  assert.equal(detective.attrs["aria-label"], "Detective Terry, locked. Finish a whole course");
  // Every tile's image has an empty alt: the button carries the name.
  for (const t of ts) assert.equal(find(t, (n) => n.tag === "img").attrs.alt, "");
  terry.fire("click");
  scientist.fire("click");
  assert.deepEqual(picked, ["terry"]);
  p.show("terry");
  assert.equal(terry.attrs["aria-pressed"], "true");
  assert.equal(teacher.attrs["aria-pressed"], "false");
});

test("with the game layer off the picker offers only the unlocked avatars, without rules", () => {
  const p = avatarPicker({ avatars: AVATARS, current: "terry", game: false, onPick: () => {} });
  assert.deepEqual(tiles(p.el).map((t) => t.attrs["data-avatar"]), ["terry", "teacher"]);
  assert.doesNotMatch(p.el.textContent, /Reach level|Finish a whole/);
  assert.deepEqual(visibleAvatars(AVATARS, false), [
    { id: "terry", name: "Terry", unlocked: true },
    { id: "teacher", name: "Teacher Terry", unlocked: true },
  ]);
});

test("the chosen avatar: the stored one when listed, Terry when none, else the server's", () => {
  const summary = { avatar: "terry", avatars: AVATARS };
  assert.equal(chosenAvatar({}, summary), "terry");
  assert.equal(chosenAvatar({ avatar: null }, summary), "terry");
  assert.equal(chosenAvatar({ avatar: "teacher" }, summary), "teacher");
  // A later app's id: what the server resolved it to.
  assert.equal(chosenAvatar({ avatar: "brontosaurus" }, summary), "terry");
  // Game off hides a locked choice from the list; the server still names it.
  assert.equal(chosenAvatar({ avatar: "scientist" }, { avatar: "scientist", avatars: AVATARS.slice(0, 2) }), "scientist");
  assert.equal(chosenAvatar({ avatar: "teacher" }, null), "terry");
});

test("the header shows the avatar in the account link", () => {
  const app = fs.readFileSync(new URL("../../web/app.js", import.meta.url), "utf8");
  const header = app.slice(app.indexOf("function renderHeader"), app.indexOf("// ---------- a member's event"));
  assert.match(header, /avatarImg\(summary\.avatar, \{ size: 28/);
  // Both links (account and profiles) use it, with the user icon only as the fallback.
  assert.equal(header.match(/face\(\), h\("span", \{ class: "account-name" \}/g).length, 2);
  // A saved choice reaches the header at once.
  assert.match(app, /summary\.avatar = chosenAvatar\(prefs, summary\)/);
});

test("the preferences card carries the picker and saves the choice", async () => {
  const sent = [];
  globalThis.fetch = async (path, init) => {
    sent.push(JSON.parse(init.body));
    const saved = JSON.parse(init.body);
    return { ok: true, status: 200, json: async () => saved, headers: { get: () => null } };
  };
  const saved = [];
  const card = prefsCard(prefsSaver({ game: null, avatar: null }, (p) => saved.push(p)), undefined, null, { summary: { avatar: "terry", avatars: AVATARS }, game: true });
  const ts = tiles(card);
  assert.equal(ts.length, 5);
  assert.equal(ts[0].attrs["aria-pressed"], "true");
  ts[1].fire("click");
  await tick();
  assert.equal(sent.length, 1);
  assert.equal(sent[0].avatar, "teacher");
  assert.equal(saved[0].avatar, "teacher");
  assert.equal(ts[1].attrs["aria-pressed"], "true");
  assert.equal(ts[0].attrs["aria-pressed"], "false");
  delete globalThis.fetch;
});

test("a refused choice says why and keeps the current one", async () => {
  globalThis.fetch = async () => ({ ok: false, status: 422, json: async () => ({ error: "Teacher Terry unlocks at level 3." }), headers: { get: () => null } });
  const card = prefsCard(prefsSaver({ avatar: null }, () => assert.fail("nothing saved")), undefined, null, { summary: { avatar: "terry", avatars: AVATARS }, game: true });
  const ts = tiles(card);
  ts[1].fire("click");
  await tick();
  assert.match(card.textContent, /Not saved: Teacher Terry unlocks at level 3\./);
  assert.equal(ts[0].attrs["aria-pressed"], "true");
  assert.equal(ts[1].attrs["aria-pressed"], "false");
  delete globalThis.fetch;
});

test("without the progress summary the card has no picker", () => {
  const card = prefsCard(prefsSaver({}, () => {}));
  assert.equal(tiles(card).length, 0);
});

test("My progress: the level card shows the avatar, the strip every one with its rule", () => {
  const s = { xp: 600, level: 3, level_floor: 500, next_level_at: 900, avatar: "teacher", avatars: AVATARS };
  const card = levelCard(s);
  const img = find(card, (n) => n.tag === "img");
  assert.equal(img.attrs.src, "/avatars/teacher.svg");
  assert.equal(img.attrs.alt, "Teacher Terry avatar");
  assert.equal(img.attrs.width, "92");

  const strip = avatarStrip(AVATARS, "teacher");
  const items = all(strip, (n) => n.tag === "li");
  assert.equal(items.length, 5);
  assert.match(items[1].className, /current/);
  assert.match(items[1].textContent, /In use/);
  assert.match(items[0].textContent, /Unlocked/);
  assert.match(items[2].className, /locked/);
  assert.match(items[2].textContent, /Scientist TerryReach level 5/);
});

/** A lesson's context, game on or off, saving through `onPrefs`. */
const ctxWith = (game, saved = []) => ({ theme: { game }, onPrefs: (p) => saved.push(p) });

test("a pass that unlocks an avatar adds the line with Use it", async () => {
  const out = { passed: true, xp_awarded: 150, new_avatars: [{ id: "detective", name: "Detective Terry" }] };
  const saved = [];
  const sent = [];
  const lines = newAvatarLines(out, ctxWith(true, saved), async (p) => {
    sent.push(p);
    return { ...p, game: null };
  });
  assert.equal(lines.length, 1);
  assert.match(lines[0].textContent, /New avatar: Detective Terry/);
  const use = find(lines[0], (n) => n.tag === "button");
  assert.equal(use.textContent, "Use it");
  assert.equal(use.attrs["aria-label"], "Use Detective Terry as your avatar");
  use.fire("click");
  await tick();
  // Only the avatar is sent: the save merges into the rest.
  assert.deepEqual(sent, [{ avatar: "detective" }]);
  assert.equal(saved[0].avatar, "detective");
  assert.equal(use.hidden, true);
  assert.match(lines[0].textContent, /Now your avatar/);
});

test("a failed Use it says so and can be tried again", async () => {
  const lines = newAvatarLines({ new_avatars: [{ id: "teacher", name: "Teacher Terry" }] }, ctxWith(true), async () => {
    throw new Error("offline");
  });
  const use = find(lines[0], (n) => n.tag === "button");
  use.fire("click");
  await tick();
  assert.match(lines[0].textContent, /Not saved: offline/);
  assert.equal(use.disabled, false);
  assert.equal(use.hidden, false);
});

test("no line without new avatars or with the game layer off", () => {
  assert.deepEqual(newAvatarLines({ passed: true, xp_awarded: 20 }, ctxWith(true)), []);
  assert.deepEqual(newAvatarLines({ new_avatars: [{ id: "teacher", name: "Teacher Terry" }] }, ctxWith(false)), []);
});

test("the pass panel keeps its Passed word and adds the line after Next", () => {
  const box = document.createElement("div");
  const next = document.createElement("a");
  renderPass(box, { passed: true, xp_awarded: 50, new_avatars: [{ id: "teacher", name: "Teacher Terry" }] }, ctxWith(true), next);
  assert.ok(find(box, (n) => n.className === "pass-word"));
  const last = box.children.at(-1);
  assert.equal(last.className, "pass-avatar");
  assert.ok(box.children.indexOf(next) < box.children.indexOf(last));
  // The course tester finds a pass by `.pass-word`; the line has none.
  assert.equal(all(last, (n) => n.className === "pass-word").length, 0);
});
