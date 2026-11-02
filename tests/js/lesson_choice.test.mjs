// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Plan 11 Task 3 (design section 3.6): a choice lesson's questions as round
// buttons or capped tick boxes. `choiceItems`, `answersWork` and `workArea`
// are cut out of lesson.js and run with the shared fake DOM, a stub API and
// the real draftSaver on fake timers.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";
import { FakeEl, walk } from "./fake_dom.mjs";
import { h } from "../../web/ui.js";
import { draftSaver, saveTimeoutMs, SAVE_TIMEOUT_MS, TIMED_OUT } from "../../web/views/drafts.js";

const src = fs.readFileSync(new URL("../../web/views/lesson.js", import.meta.url), "utf8");
const css = fs.readFileSync(new URL("../../web/style.css", import.meta.url), "utf8");
const tick = () => new Promise((r) => setImmediate(r));
const settle = async () => {
  for (let i = 0; i < 6; i++) await tick();
};

const SLICES = {};
for (const name of ["choiceItems", "answersWork", "keptDraft", "draftText"]) {
  const a = src.indexOf(`function ${name}(`);
  if (a < 0) continue; // before the change: the tests fail on what is missing
  SLICES[name] = src.slice(a, src.indexOf("\n/**", a));
}

// What the shared fake DOM leaves out and these views use.
let focused = null;
Object.defineProperty(FakeEl.prototype, "classList", {
  get() {
    const el = this;
    const list = () => el.className.split(/\s+/).filter(Boolean);
    const set = (xs) => (el.className = [...new Set(xs)].join(" "));
    return {
      add: (...c) => set([...list(), ...c]),
      remove: (...c) => set(list().filter((x) => !c.includes(x))),
      toggle: (c, on) => (on ?? !list().includes(c) ? set([...list(), c]) : set(list().filter((x) => x !== c))),
      contains: (c) => list().includes(c),
    };
  },
});
FakeEl.prototype.contains = () => false;
FakeEl.prototype.focus = function () {
  focused = this;
};
FakeEl.prototype.scrollIntoView = () => {};
// As in a browser, replacing the children drops markup set as innerHTML.
const replaceChildren = FakeEl.prototype.replaceChildren;
FakeEl.prototype.replaceChildren = function (...xs) {
  delete this.innerHTML;
  replaceChildren.call(this, ...xs);
};

const LESSON = {
  choice_items: [
    { label: "Item 1", question_html: "<p>Which property was lost?</p>", optional: false, choose: 1, options: ["a", "b", "c"].map((letter) => ({ letter, text_html: `Option ${letter}` })) },
    { label: "Item 2", question_html: "<p>Which <strong>two</strong>?</p>", optional: false, choose: 2, options: ["a", "b", "c", "d"].map((letter) => ({ letter, text_html: `Option ${letter}` })) },
  ],
  answer_boxes: [],
};

async function choice({ stored = { answers: ["", ""], seq: 3 } } = {}) {
  const timers = new Map();
  let tid = 0;
  const fakeTimers = {
    setTimeout: (fn, ms) => (timers.set(++tid, { fn, ms }), tid),
    clearTimeout: (id) => timers.delete(id),
  };
  const S = { stored, writes: [], kept: {}, refreshes: 0 };
  const api = {
    readAnswers: async () => structuredClone(S.stored),
    writeAnswers: (id, key, answers, seq) => new Promise((resolve, reject) => S.writes.push({ answers: [...answers], seq, resolve, reject })),
    readFile: async () => {
      throw Object.assign(new Error("gone"), { status: 404 });
    },
  };
  const ctx = {
    keep: (part) => ({ get: () => S.kept[part] ?? null, set: (v) => ((S.kept[part] = v), true), drop: () => delete S.kept[part] }),
    live: () => true,
    autofocus: () => false,
    member: false,
    showError: (e) => {
      throw e;
    },
    showConflict() {},
    runCheck() {},
    refreshCheck: () => S.refreshes++,
    html: (el, html) => (el.innerHTML = html),
  };
  const sandbox = {
    h,
    api,
    document: { activeElement: null },
    setTimeout: fakeTimers.setTimeout,
    clearTimeout: fakeTimers.clearTimeout,
    otherVersion: (member) => (member ? "a teammate's" : "another device's"),
    KEPT: "Kept on this device · it saves when play resumes",
    requestAnimationFrame: (fn) => fn(),
    draftSaver: (o) => draftSaver({ timers: fakeTimers, ...o }),
    liveDrafts: new Set(),
    SAVE_TIMEOUT_MS,
    saveTimeoutMs,
    TIMED_OUT,
    GOAL_MSG: "goal-msg",
  };
  vm.createContext(sandbox);
  for (const [name, code] of Object.entries(SLICES)) vm.runInContext(code + `\nglobalThis.${name}=${name};`, sandbox);
  const panel = h("div", {});
  const none = { panel, answer: () => undefined, canCheck: () => true };
  const w = sandbox.choiceItems(panel, none, "m", "k", LESSON, ctx);
  await settle();
  const byId = (id) => walk(panel).find((n) => n.attrs && n.attrs.id === id);
  const fire = () => {
    const due = [...timers].filter(([, t]) => t.ms === 600);
    for (const [id] of due) timers.delete(id);
    due.forEach(([, t]) => t.fn());
  };
  const click = (q, letter) => {
    const input = byId(`choice-${q}-${letter}`);
    input.checked = input.attrs.type === "radio" ? true : !input.checked;
    if (input.attrs.type === "radio") for (const x of walk(panel)) if (x !== input && x.attrs && x.attrs.name === input.attrs.name) x.checked = false;
    input.fire("change");
    return input;
  };
  return { w, panel, byId, click, S, fire };
}

const fieldsets = (panel) => walk(panel).filter((n) => n.tag === "fieldset");

test("renders_radios_for_one_and_checkboxes_for_several", async () => {
  const { panel, byId } = await choice();
  const a0 = byId("choice-0-a");
  assert.equal(a0.attrs.type, "radio");
  assert.equal(a0.attrs.name, "choice-0");
  assert.equal(byId("choice-0-c").attrs.name, "choice-0");
  assert.equal(byId("choice-1-a").attrs.type, "checkbox");
  const [f0, f1] = fieldsets(panel);
  assert.ok(walk(f0).some((n) => n.tag === "legend" && walk(n).some((x) => x.innerHTML === "<p>Which property was lost?</p>")), "the question is the legend");
  assert.ok(walk(f1).some((n) => n.className && n.className.includes("choice-choose") && n.textContent === "Choose 2"));
  assert.ok(!walk(f0).some((n) => n.className && n.className.includes("choice-choose")), "no Choose 1");
  assert.ok(walk(panel).some((n) => n.innerHTML === "Option c"), "option text is the server's html");
});

test("cap_refuses_extra_tick", async () => {
  const { panel, click, byId } = await choice();
  click(1, "a");
  click(1, "b");
  const c = click(1, "c");
  assert.equal(c.checked, false, "the third tick is refused");
  const note = walk(fieldsets(panel)[1]).find((n) => n.className && n.className.includes("choice-note"));
  assert.equal(note.textContent, "Choose 2: untick one first.");
  click(1, "a");
  assert.equal(note.textContent, "", "unticking clears the note");
  click(1, "c");
  assert.equal(byId("choice-1-c").checked, true);
});

test("row_is_the_label", async () => {
  const { panel } = await choice();
  const inputs = walk(panel).filter((n) => n.tag === "input");
  assert.equal(inputs.length, 7);
  const labels = walk(panel).filter((n) => n.tag === "label");
  for (const input of inputs) {
    const label = labels.find((l) => walk(l).includes(input));
    assert.ok(label, `${input.attrs.id} sits in its label`);
    assert.ok(label.className.includes("choice-row"));
  }
  const rule = css.match(/^\.choice-row\s*\{([^}]*)\}/m);
  assert.ok(rule, ".choice-row has a rule");
  assert.match(rule[1], /min-height:\s*44px/);
  assert.match(rule[1], /overflow-wrap:\s*anywhere/);
});

test("answer_values_are_sorted_letters", async () => {
  const { w, click, S, fire } = await choice();
  assert.deepEqual([...w.answer()], ["", ""]);
  click(1, "d");
  click(1, "b");
  assert.deepEqual([...w.answer()], ["", "b,d"]);
  fire();
  await settle();
  assert.deepEqual(S.writes[0].answers, ["", "b,d"], "saved through the answers saver");
  assert.equal(w.draftName, "answers.toml");
  click(0, "c");
  assert.deepEqual([...w.answer()], ["c", "b,d"]);
});

test("drafts_restore_and_keep_the_cap", async () => {
  const { byId, click } = await choice({ stored: { answers: ["a", "b,d"], seq: 4 } });
  assert.equal(byId("choice-0-a").checked, true);
  assert.equal(byId("choice-0-b").checked, false);
  assert.equal(byId("choice-1-b").checked, true);
  assert.equal(byId("choice-1-d").checked, true);
  assert.equal(click(1, "a").checked, false, "a third tick is refused");
});

test("check_enabled_rule", async () => {
  const { w, click, S } = await choice();
  assert.equal(w.canCheck(), false, "no picks anywhere");
  const before = S.refreshes;
  click(1, "c");
  assert.equal(w.canCheck(), true);
  assert.ok(S.refreshes > before, "the page is told to look again");
  click(1, "c");
  assert.equal(w.canCheck(), false, "unticked again");
  assert.equal(w.blankText, "Pick an answer first.");
});

test("why_shows_after_pass_only", async () => {
  const { w, panel, click, byId } = await choice();
  click(0, "b");
  click(1, "a");
  click(1, "c");
  focused = null;
  w.afterCheck({
    passed: false,
    criteria: [
      { name: "Item 1", passed: true, failures: [], optional: false, why: [{ letter: "b", html: "<p>Altered.</p>" }] },
      { name: "Item 2", passed: false, failures: ["Not quite."], optional: false, why: [{ letter: "a", html: "<p>Leaked.</p>" }] },
    ],
  });
  const [f0, f1] = fieldsets(panel);
  const whyB = walk(f0).find((n) => n.innerHTML === "<p>Altered.</p>");
  assert.ok(whyB, "why under b");
  const optB = walk(f0).find((n) => n.className && n.className.includes("choice-option") && walk(n).includes(byId("choice-0-b")));
  assert.ok(walk(optB).includes(whyB), "inside option b's row group");
  const rowB = walk(optB).find((n) => n.tag === "label");
  assert.ok(rowB.className.includes("correct"), "picked option marked correct");
  assert.ok(!walk(f0).find((n) => n.tag === "label" && walk(n).includes(byId("choice-0-a"))).className.includes("correct"));
  assert.equal(f0.getAttribute("aria-invalid"), null);
  assert.equal(f1.getAttribute("aria-invalid"), "true");
  assert.equal(focused, byId("choice-1-a"), "focus on the failed question's first input");
  assert.ok(!walk(f1).some((n) => n.innerHTML === "<p>Leaked.</p>"), "no why from a failed question");
  assert.ok(!walk(f1).some((n) => n.tag === "label" && n.className.includes("correct")), "no marks on a failed question");
  // A new pick on a question clears what the check showed there.
  click(1, "c");
  assert.equal(f1.getAttribute("aria-invalid"), null);
  click(0, "a");
  assert.ok(!walk(f0).some((n) => n.innerHTML === "<p>Altered.</p>"));
  assert.ok(!walk(f0).some((n) => n.tag === "label" && n.className.includes("correct")));
});

test("reset_clears_picks", async () => {
  const { w, panel, click, byId } = await choice({ stored: { answers: ["a", "b,d"], seq: 4 } });
  click(1, "b");
  click(1, "c");
  w.afterCheck({ passed: true, criteria: [{ name: "Item 1", passed: true, failures: [], optional: false, why: [{ letter: "a", html: "<p>Yes.</p>" }] }, { name: "Item 2", passed: true, failures: [], optional: false }] });
  await w.beforeReset();
  await w.afterReset();
  for (const n of walk(panel).filter((x) => x.tag === "input")) assert.equal(n.checked, false, n.attrs.id);
  assert.ok(!walk(panel).some((n) => n.innerHTML === "<p>Yes.</p>"), "why gone");
  assert.ok(!walk(panel).some((n) => n.tag === "label" && n.className.includes("correct")));
  assert.deepEqual([...w.answer()], ["", ""]);
  assert.equal(w.canCheck(), false);
  assert.equal(byId("choice-0-a").checked, false);
});

test("picked_correct_option_keeps_pass_colour", () => {
  assert.match(css, /\.choice-row\.correct:has\(input:checked\)[^{]*\{[^}]*var\(--pass\)/);
});
