// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// The "doing it on" control (Plan 10 Task 8, design section 3.5): on the
// account and profiles pages' preferences card and on every setup lesson.
import { test } from "node:test";
import assert from "node:assert/strict";
import { walk } from "./fake_dom.mjs";
import { practiceOsControl, prefsCard, prefsSaver } from "../../web/views/account.js";
import { practiceOsBar } from "../../web/views/lesson.js";

const mac = { platform: "MacIntel", userAgent: "Macintosh" };
const find = (el, pred) => walk(el).find((n) => n.tag && pred(n));
const byId = (el, id) => find(el, (n) => n.attrs && n.attrs.id === id);
const tick = (n) => new Promise((r) => setTimeout(r, n || 0));

/** A lesson body (or hint) with OS blocks, as os_blocks.test.mjs builds one. */
function body(names) {
  const blocks = names.map((os) => ({ os, hidden: false, getAttribute: (k) => (k === "data-os" ? os : null) }));
  return { blocks, querySelectorAll: (sel) => (sel === "[data-os]" ? blocks : []) };
}
const shown = (root) => root.blocks.filter((b) => !b.hidden).map((b) => b.os);

test("the control offers detect, the six OSes and the tick box", () => {
  const c = practiceOsControl({ prefs: {}, nav: mac, onChange: () => {} });
  const select = byId(c.el, "pref-os");
  const values = select.children.map((o) => o.attrs.value);
  assert.deepEqual(values, ["", "windows", "macos", "linux-apt", "linux-dnf", "linux-pacman", "linux-other"]);
  assert.equal(select.children[0].textContent, "Detect automatically (macOS)");
  assert.equal(select.value, "");
  const box = byId(c.el, "pref-other-computer");
  assert.equal(box.attrs.type, "checkbox");
  assert.equal(box.checked, false);
  assert.match(c.el.textContent, /I'm practising on a different computer/);
  // No app OS (the server): no line about it.
  assert.doesNotMatch(c.el.textContent, /This app runs on/);
});

test("the control shows the stored choice and the app's OS", () => {
  const c = practiceOsControl({ prefs: { practice_os: "linux-dnf", other_computer: true }, appOs: "linux", nav: mac, onChange: () => {} });
  assert.equal(byId(c.el, "pref-os").value, "linux-dnf");
  assert.equal(byId(c.el, "pref-other-computer").checked, true);
  assert.match(c.el.textContent, /This app runs on Linux\./);
  c.show({ practice_os: null, other_computer: false });
  assert.equal(byId(c.el, "pref-os").value, "");
  assert.equal(byId(c.el, "pref-other-computer").checked, false);
});

test("the control reports each change as the key it stores", () => {
  const changes = [];
  const c = practiceOsControl({ prefs: {}, nav: mac, onChange: (x) => changes.push(x) });
  const select = byId(c.el, "pref-os");
  select.value = "windows";
  select.fire("change");
  select.value = "";
  select.fire("change");
  const box = byId(c.el, "pref-other-computer");
  box.checked = true;
  box.fire("change");
  assert.deepEqual(changes, [{ practice_os: "windows" }, { practice_os: null }, { other_computer: true }]);
});

test("the preferences card carries the control and saves through /api/prefs", async () => {
  const sent = [];
  globalThis.fetch = async (path, init) => {
    sent.push({ path, method: init.method, body: JSON.parse(init.body) });
    const saved = JSON.parse(init.body);
    return { ok: true, status: 200, json: async () => saved, headers: { get: () => null } };
  };
  const saved = [];
  const card = prefsCard(prefsSaver({ game: false, practice_os: null, other_computer: false }, (p) => saved.push(p)), undefined, "macos");
  assert.match(card.textContent, /This app runs on macOS\./);
  const select = byId(card, "pref-os");
  select.value = "linux-pacman";
  select.fire("change");
  await tick();
  assert.equal(sent.length, 1);
  assert.equal(sent[0].method, "PUT");
  assert.equal(sent[0].path, "/api/prefs");
  // The whole object goes, with the other preferences unchanged.
  assert.deepEqual(sent[0].body, { game: false, editor_font_px: null, reduced_motion: null, practice_os: "linux-pacman", other_computer: false });
  assert.equal(saved[0].practice_os, "linux-pacman");
  delete globalThis.fetch;
});

test("a setup lesson's bar re-shows the OS blocks and rebuilds only when the tool mode changes", async () => {
  let prefs = { game: false };
  const content = body(["windows", "macos", "linux-other"]);
  const hint = body(["windows", "macos"]);
  const saves = [];
  let rebuilt = 0;
  const bar = practiceOsBar({
    prefs: () => prefs,
    tool: { direct_ok: true, app_os: "macos" },
    appOs: "macos",
    roots: [content, hint],
    mode: "direct",
    nav: mac,
    save: async (p) => {
      saves.push(p);
      return p;
    },
    onPrefs: (p) => {
      prefs = p;
    },
    rebuild: () => rebuilt++,
  });
  assert.match(bar.textContent, /This app runs on macOS\./);
  const select = byId(bar, "pref-os");
  assert.equal(select.value, "");

  // Windows on a Mac app: the Windows blocks, and the check now pastes.
  select.value = "windows";
  select.fire("change");
  await tick();
  assert.deepEqual(saves.at(-1), { game: false, practice_os: "windows" });
  assert.equal(prefs.practice_os, "windows");
  assert.deepEqual(shown(content), ["windows"]);
  assert.deepEqual(shown(hint), ["windows"]);
  assert.equal(rebuilt, 1);

  // Linux (Arch): blocks change, the mode stays pasted, nothing is rebuilt.
  select.value = "linux-pacman";
  select.fire("change");
  await tick();
  assert.deepEqual(shown(content), ["linux-other"]);
  assert.deepEqual(shown(hint), []);
  assert.equal(rebuilt, 1);

  // Back to detect (a Mac): direct again.
  select.value = "";
  select.fire("change");
  await tick();
  assert.equal(prefs.practice_os, null);
  assert.deepEqual(shown(content), ["macos"]);
  assert.equal(rebuilt, 2);

  // Ticking "different computer" pastes again, on the same OS.
  const box = byId(bar, "pref-other-computer");
  box.checked = true;
  box.fire("change");
  await tick();
  assert.equal(prefs.other_computer, true);
  assert.equal(rebuilt, 3);
});

test("the bar rebuilds when the tool's command for the OS changes, mode or not", async () => {
  // A server lesson (always pasted) whose command differs on Windows.
  let prefs = { practice_os: "macos" };
  let rebuilt = 0;
  const bar = practiceOsBar({
    prefs: () => prefs,
    tool: { direct_ok: false, app_os: null, command: ["python3", "--version"], display: { windows: "py --version" } },
    appOs: null,
    roots: [body(["windows", "macos", "linux-other"])],
    mode: "pasted",
    nav: mac,
    save: async (p) => p,
    onPrefs: (p) => {
      prefs = p;
    },
    rebuild: () => rebuilt++,
  });
  const select = byId(bar, "pref-os");
  // macOS to Linux: the same command, the same mode: no rebuild.
  select.value = "linux-apt";
  select.fire("change");
  await tick();
  assert.equal(rebuilt, 0);
  // Linux to Windows: still pasted, but the box must say py --version.
  select.value = "windows";
  select.fire("change");
  await tick();
  assert.equal(rebuilt, 1);
});

test("a failed save says so and puts the control back", async () => {
  const prefs = { practice_os: "macos" };
  const content = body(["windows", "macos"]);
  let rebuilt = 0;
  const bar = practiceOsBar({
    prefs: () => prefs,
    tool: null,
    appOs: null,
    roots: [content],
    mode: null,
    nav: mac,
    save: async () => {
      throw new Error("offline");
    },
    onPrefs: () => assert.fail("nothing was saved"),
    rebuild: () => rebuilt++,
  });
  const select = byId(bar, "pref-os");
  assert.equal(select.value, "macos");
  select.value = "windows";
  select.fire("change");
  await tick();
  assert.equal(select.value, "macos");
  assert.match(bar.textContent, /Not saved: offline/);
  assert.equal(rebuilt, 0);
});
