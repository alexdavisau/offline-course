// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Plan 2f Task 1 (R2): the review's vm-extraction harness (inputs repro.mjs
// and extra.mjs), turned into assertions. `answerBoxes` and `workArea` are
// cut out of lesson.js and run with stub DOM, API, CodeMirror and timers;
// `draftSaver` is the real one, given the fake timers.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";
import { draftSaver, saveTimeoutMs, SAVE_TIMEOUT_MS, RETRY_MS, TIMED_OUT } from "../../web/views/drafts.js";

const src = fs.readFileSync(new URL("../../web/views/lesson.js", import.meta.url), "utf8");
const tick = () => new Promise((r) => setImmediate(r));
const settle = async () => {
  for (let i = 0; i < 6; i++) await tick();
};

/** The functions under test, cut out of lesson.js. */
const EXTRACTED = ["answerBoxes", "answersWork", "workArea", "keptDraft", "draftText", "conflictNotices", "unsavedWork", "discardOpenDrafts"];
const SLICES = {};
for (const name of EXTRACTED) {
  const a = src.indexOf(`function ${name}(`);
  if (a < 0) continue; // an older lesson.js (the fail-before runs)
  const b = name === "conflictNotices" ? src.indexOf("\nfunction localOnlyArea", a) : src.indexOf("\n/**", a);
  SLICES[name] = src.slice(a, b);
}

function env(over = {}) {
  const nodes = [];
  function h(tag, props = {}, ...children) {
    const n = {
      tag,
      ...props,
      value: "",
      children,
      classList: { add() {} },
      append(...xs) {
        this.children.push(...xs);
      },
      setAttribute() {},
      removeAttribute() {},
      focus() {},
      contains: () => false,
      isConnected: false,
    };
    nodes.push(n);
    return n;
  }
  const timers = new Map();
  let tid = 0;
  const fakeTimers = {
    setTimeout: (fn, ms) => {
      timers.set(++tid, { fn, ms });
      return tid;
    },
    clearTimeout: (id) => timers.delete(id),
  };
  const S = { stored: { answers: [""], seq: 10 }, writes: [], file: { content: "previous answer", seq: 20 }, kept: {}, readNames: [], gate: false, pendingReads: [] };
  const api = {
    readAnswers: async () => structuredClone(S.stored),
    // Copied into this realm, so deepEqual compares plain arrays.
    writeAnswers: (id, key, answers, seq) => new Promise((resolve, reject) => S.writes.push({ answers: [...answers], seq, resolve, reject })),
    // With `S.gate`, a read waits in `S.pendingReads` until a test answers it.
    readFile: async (id, key, name) => {
      S.readNames.push(name);
      if (S.gate) return new Promise((resolve, reject) => S.pendingReads.push({ name, resolve, reject }));
      return structuredClone(S.file);
    },
    writeFile: (id, key, name, content, seq) => new Promise((resolve, reject) => S.writes.push({ content, seq, resolve, reject })),
  };
  const errors = [];
  const keep = (part) => ({
    get: () => (part in S.kept ? structuredClone(S.kept[part]) : null),
    // Like the real keeper: true when kept, false when storage refuses.
    set: (v) => {
      if (S.full) return false;
      S.kept[part] = JSON.parse(JSON.stringify(v));
      return true;
    },
    drop: () => {
      delete S.kept[part];
    },
  });
  const conflictsShown = [];
  const ctx = { keep, live: () => true, autofocus: () => false, member: false, server: true, showError: (e) => errors.push(e), showConflict: (c) => conflictsShown.push(c), runCheck() {}, ...over };
  // CodeMirror: `change` handlers fire, with origin "setValue" for setValue.
  let cmValue = "";
  const handlers = {};
  let setValues = 0;
  const cm = {
    getValue: () => cmValue,
    setValue: (v) => {
      cmValue = v;
      setValues++;
      (handlers.change || []).forEach((f) => f(cm, { origin: "setValue" }));
    },
    on: (ev, fn) => (handlers[ev] ||= []).push(fn),
    setOption() {},
    getInputField: () => ({ setAttribute() {} }),
    clearHistory() {},
    refresh() {},
    hasFocus: () => false,
    focus() {},
    execCommand() {},
    somethingSelected: () => false,
  };
  const typeCm = (v) => {
    cmValue = v;
    (handlers.change || []).forEach((f) => f(cm, { origin: "+input" }));
  };
  const sandbox = {
    h,
    api,
    ctx,
    document: { activeElement: null, addEventListener() {}, removeEventListener() {} },
    queueMicrotask,
    setTimeout: fakeTimers.setTimeout,
    clearTimeout: fakeTimers.clearTimeout,
    otherVersion: (member) => (member ? "a teammate's" : "another device's"),
    KEPT: "Kept on this device · it saves when play resumes",
    requestAnimationFrame: () => {},
    CodeMirror: () => cm,
    ResizeObserver: class {
      observe() {}
      disconnect() {}
    },
    EDITOR_MODES: {},
    editorMode: () => "text/plain",
    cardHead: () => ({}),
    draftSaver: (o) => draftSaver({ timers: fakeTimers, ...o }),
    liveDrafts: new Set(),
    SAVE_TIMEOUT_MS,
    saveTimeoutMs,
    TextEncoder,
    TIMED_OUT,
    window: { dispatchEvent: () => reloads.push(1) },
    HashChangeEvent: class {},
    console,
    GOAL_MSG: "goal-msg",
    // The terminal and Neovim branch of workArea, never run here: loud if it is.
    openTerminal: () => {
      throw new Error("openTerminal isn't stubbed");
    },
    // The story branch of workArea, never run here: loud if it is.
    storyArea: () => {
      throw new Error("storyArea isn't stubbed");
    },
    // The choice branch of workArea (lesson_choice.test.mjs), never run here: loud if it is.
    choiceItems: () => {
      throw new Error("choiceItems isn't stubbed");
    },
    pageScheme: () => "light",
    getComputedStyle: () => ({ getPropertyValue: () => "" }),
    NEOVIM_TRUST: "Opening this lesson in Neovim runs the module's own Neovim config",
    SETUP_TRUST: "Opening this lesson's terminal first runs the module's setup command",
  };
  const reloads = [];
  vm.createContext(sandbox);
  for (const [name, code] of Object.entries(SLICES)) vm.runInContext(code + `\nglobalThis.${name}=${name};`, sandbox);
  // Fires the timers of one delay (the typing debounce by default), so a
  // save's timeout or retry only runs when a test asks for it.
  const fire = (ms = 600) => {
    const due = [...timers].filter(([, t]) => t.ms === ms);
    for (const [id] of due) timers.delete(id);
    due.forEach(([, t]) => t.fn());
  };
  return { sandbox, nodes, S, fire, ctx, cm, typeCm, errors, conflictsShown, reloads, fakeTimers, setValues: () => setValues };
}

/** The work area's Reset start; the old code had none (so it fails on what it does). */
const beforeReset = (w) => (w.beforeReset ? w.beforeReset() : Promise.resolve());

/** One answer box, loaded. */
async function boxes(over) {
  const E = env(over);
  const w = E.sandbox.answerBoxes(E.sandbox.h("div"), { panel: null }, "m", "k", { answer_boxes: [{ label: "A" }] }, E.ctx);
  await settle();
  const input = E.nodes.find((n) => n.id === "answer-0");
  const state = E.nodes.find((n) => n.class === "save-state");
  const type = (v) => {
    input.value = v;
    input.oninput();
  };
  return { E, w, input, state, type };
}

test("P1: typing after the snapshot is kept through a conflict and then sent", async () => {
  const { E, input, type } = await boxes();
  type("A");
  input.onchange();
  type("B");
  input.onchange();
  await settle();
  assert.equal(E.S.writes.length, 1, "one save at a time");
  E.S.writes[0].resolve({ seq: 11 });
  await settle();
  assert.equal(E.S.writes[1].seq, 11, "B goes out at A's seq");
  type("C");
  E.S.stored = { answers: ["B"], seq: 12 };
  E.S.writes[1].resolve({ seq: 12, conflict: "answers.toml.conflict" });
  await settle();
  E.fire();
  await settle();
  assert.equal(input.value, "C", "C is kept on screen");
  const sent = E.S.writes.map((w) => w.answers[0]);
  assert.ok(sent.includes("C"), `C is sent: ${JSON.stringify(sent)}`);
  assert.equal(E.S.writes.find((w) => w.answers[0] === "C").seq, 12);
});

test("P2: the next base_seq is the server's 12, never a late 11", async () => {
  const { E, input, type } = await boxes();
  type("A");
  input.onchange();
  type("B");
  input.onchange();
  await settle();
  assert.equal(E.S.writes.length, 1, "B waits: no answer can arrive out of order");
  E.S.writes[0].resolve({ seq: 11 });
  await settle();
  E.S.stored = { answers: ["B"], seq: 12 };
  E.S.writes[1].resolve({ seq: 12 });
  await settle();
  type("D");
  input.onchange();
  await settle();
  assert.equal(E.S.writes[2].seq, 12);
});

test("P3: Check waits for the autosave in flight and sends its seq", async () => {
  const { E, w, input, type } = await boxes();
  type("A");
  input.onchange();
  await settle();
  let ready = false;
  const p = w.beforeCheck().then(() => (ready = true));
  await settle();
  assert.equal(ready, false, "Check waits for the save in flight");
  E.S.writes[0].resolve({ seq: 11 });
  await p;
  assert.equal(w.baseSeq(), 11, "Check's baseSeq() is the autosave's answer");
  assert.equal(E.S.writes.length, 1);
});

test("P3b: a Check's own draft seq is adopted, and its conflict shows the stored answers", async () => {
  const { E, w, input, type } = await boxes();
  type("checked");
  input.onchange();
  await settle();
  E.S.writes[0].resolve({ seq: 11 });
  await settle();
  E.S.stored = { answers: ["theirs"], seq: 13 };
  w.afterCheck({ seq: 13, conflict: "answers.toml.conflict", passed: false });
  await settle();
  assert.equal(w.baseSeq(), 13);
  assert.equal(input.value, "theirs");
});

test("P4: Reset waits for the save in flight, ignores its answer and takes the reset seq", async () => {
  const { E, w, type } = await boxes();
  type("A");
  E.fire(); // the debounce: a save is in flight
  await settle();
  assert.equal(E.S.writes.length, 1);
  let waited = false;
  const b = beforeReset(w).then(() => (waited = true));
  await settle();
  assert.equal(waited, false, "Reset isn't sent while a pre-reset save is in flight");
  E.S.writes[0].resolve({ seq: 11 });
  await b;
  E.S.stored = { answers: [], seq: 13 };
  await w.afterReset();
  await settle();
  assert.equal(w.baseSeq(), 13, "seq after the reset is 13");
  assert.equal(E.S.writes.length, 1, "no pre-reset draft is sent after the reset");
});

test("P4b: typing pending behind a save is not resurrected after Reset", async () => {
  const { E, w, input, type } = await boxes();
  type("A");
  input.onchange();
  type("AB");
  input.onchange(); // pending behind A
  type("ABC"); // and debounced
  await settle();
  const b = beforeReset(w);
  E.S.writes[0].resolve({ seq: 11 });
  await b;
  E.S.stored = { answers: [], seq: 13 };
  await w.afterReset();
  E.fire();
  await settle();
  assert.equal(E.S.writes.length, 1);
  assert.equal(input.value, "");
});

test("P5: no two editor saves share a base_seq, and a conflict keeps typing made since", async () => {
  const E = env();
  E.S.file = { content: "v0", seq: 30 };
  const w = E.sandbox.workArea("editor", "m", "k", { editable: ["main.py"], answer_boxes: [] }, E.ctx);
  await settle();
  E.typeCm("v1");
  const s1 = w.beforeCheck();
  E.typeCm("v2");
  const s2 = w.beforeCheck();
  await settle();
  assert.equal(E.S.writes.length, 1, "Ctrl-S then Check: one save at a time");
  E.S.writes[0].resolve({ seq: 31 });
  await settle();
  E.typeCm("v3 (typed after second save)");
  E.S.file = { content: "v2", seq: 32 };
  E.S.writes[1].resolve({ seq: 32, conflict: "main.py.conflict" });
  await settle();
  // The page's own v2 holds the name; v3 goes out on top of it.
  for (const x of E.S.writes.slice(2)) x.resolve({ seq: 33 });
  await s1;
  await s2;
  const bases = E.S.writes.map((x) => x.seq);
  assert.equal(new Set(bases).size, bases.length, `distinct base_seqs: ${bases}`);
  assert.deepEqual(bases.slice(0, 2), [30, 31]);
  assert.equal(E.cm.getValue(), "v3 (typed after second save)");
});

test("the editor keeps typing through another device's conflict, and saves it at the stale base", async () => {
  const E = env();
  E.S.file = { content: "v0", seq: 30 };
  const w = E.sandbox.workArea("editor", "m", "k", { editable: ["main.py"], answer_boxes: [] }, E.ctx);
  await settle();
  const loads = E.setValues();
  E.typeCm("mine");
  const s = w.beforeCheck();
  await settle();
  E.typeCm("mine, more");
  E.S.file = { content: "laptop", seq: 32 };
  E.S.writes[0].resolve({ seq: 32, conflict: "main.py.conflict" });
  await settle();
  assert.equal(E.cm.getValue(), "mine, more", "no reload over typing");
  assert.equal(E.setValues(), loads, "setValue isn't called");
  assert.equal(E.S.writes.length, 2);
  assert.equal(E.S.writes[1].content, "mine, more");
  assert.equal(E.S.writes[1].seq, 30, "the stale base: the laptop's version is kept");
  E.S.file = { content: "mine, more", seq: 34 };
  E.S.writes[1].resolve({ seq: 34, conflict: "main.py.conflict" });
  await s;
});

test("the editor shows another device's version when nothing was typed since", async () => {
  const E = env();
  E.S.file = { content: "v0", seq: 30 };
  const w = E.sandbox.workArea("editor", "m", "k", { editable: ["main.py"], answer_boxes: [] }, E.ctx);
  await settle();
  E.typeCm("mine");
  const s = w.beforeCheck();
  await settle();
  E.S.file = { content: "laptop", seq: 32 };
  E.S.writes[0].resolve({ seq: 32, conflict: "main.py.conflict" });
  await s;
  assert.equal(E.cm.getValue(), "laptop");
  const state = E.nodes.find((n) => n.class === "save-state");
  assert.equal(state.textContent, "Another device saved a newer version · yours is kept as main.py.conflict");
});

test("navigation with a save in flight sends no second overlapping request", async () => {
  const { E, w, input, type } = await boxes();
  type("A");
  input.onchange();
  type("AB"); // debounced
  await settle();
  w.dispose();
  await settle();
  assert.equal(E.S.writes.length, 1, "no overlap");
  E.S.writes[0].resolve({ seq: 11 });
  await settle();
  assert.equal(E.S.writes.length, 2, "what was typed since is saved");
  assert.deepEqual(E.S.writes[1].answers, ["AB"]);
  assert.equal(E.S.writes[1].seq, 11);
});

test("one page typing fast never conflicts with itself (a model of the server's rule)", async () => {
  const { E, input, type } = await boxes();
  // files.rs `write`: a stale base with different content is a conflict.
  let row = { content: "", seq: 10 };
  let next = 10;
  const conflicts = [];
  const serve = () => {
    const w = E.S.writes.find((x) => !x.done);
    if (!w) return false;
    w.done = true;
    const content = w.answers.join("\n");
    if (content === row.content) w.resolve({ seq: row.seq });
    else if (w.seq !== row.seq) {
      conflicts.push(w);
      row = { content, seq: (next += 2) };
      w.resolve({ seq: row.seq, conflict: "answers.toml.conflict" });
    } else {
      row = { content, seq: ++next };
      w.resolve({ seq: row.seq });
    }
    return true;
  };
  for (const v of ["a", "ab", "abc", "abcd", "abcde"]) {
    type(v);
    input.onchange();
    if (v.length % 2) E.fire();
  }
  for (let i = 0; i < 20; i++) {
    await settle();
    if (!serve()) break;
  }
  await settle();
  assert.deepEqual(conflicts, [], "no false self-conflict");
  assert.equal(row.content, "abcde", "the newest typing is stored");
});

test("an unresolved copy from another device holds the typing on this device", async () => {
  const { E, input, state, type } = await boxes();
  type("mine");
  input.onchange();
  await settle();
  const e = Object.assign(new Error("answers.toml has another device's copy waiting: use it or dismiss it first"), {
    status: 409,
    unresolvedConflict: "answers.toml.conflict",
  });
  E.S.writes[0].reject(e);
  await settle();
  assert.deepEqual(E.S.kept.answers, { v: ["mine"], base: 10 }, "kept with the base it was sent at");
  assert.equal(state.textContent, "· Another device's copy (answers.toml.conflict) is waiting: Dismiss it to keep your typing here, or Use it to replace your typing with it");
  assert.deepEqual(E.conflictsShown, ["answers.toml.conflict"], "Use it / Dismiss is offered now (I5)");
  type("mine, more");
  input.onchange();
  E.fire();
  await settle();
  assert.equal(E.S.writes.length, 1, "nothing more is sent");
  assert.deepEqual(E.S.kept.answers.v, ["mine, more"]);
  assert.deepEqual(E.errors, [], "not an error box");
});

test("a kept draft wins on load for anyone, and is saved", async () => {
  const E = env();
  E.S.kept.answers = { v: ["kept"], base: 10 }; // kept at the seq still stored
  E.S.stored = { answers: ["stored"], seq: 10 };
  E.sandbox.answerBoxes(E.sandbox.h("div"), {}, "m", "k", { answer_boxes: [{ label: "A" }] }, E.ctx);
  await settle();
  const input = E.nodes.find((n) => n.id === "answer-0");
  assert.equal(input.value, "kept");
  E.fire();
  await settle();
  assert.equal(E.S.writes.length, 1);
  assert.deepEqual(E.S.writes[0].answers, ["kept"]);
  assert.equal(E.S.writes[0].seq, 10);
  E.S.writes[0].resolve({ seq: 11 });
  await settle();
  assert.equal("answers" in E.S.kept, false, "saved: the kept copy goes");
});

test("a member's save refused while paused is kept, and resume sends it once", async () => {
  const { E, w, input, state, type } = await boxes({ member: true });
  type("A");
  input.onchange();
  await settle();
  E.S.writes[0].reject(Object.assign(new Error("paused"), { status: 423 }));
  await settle();
  assert.deepEqual(E.S.kept.answers, { v: ["A"], base: 10 });
  assert.equal(state.textContent, "· Kept on this device · it saves when play resumes");
  type("AB");
  E.fire();
  await settle();
  assert.equal(E.S.writes.length, 1);
  assert.deepEqual(E.S.kept.answers.v, ["AB"]);
  w.resume();
  await settle();
  assert.equal(E.S.writes.length, 2);
  assert.deepEqual(E.S.writes[1].answers, ["AB"]);
  E.S.writes[1].resolve({ seq: 11 });
  await settle();
  assert.equal(E.S.writes.length, 2, "once");
  assert.equal("answers" in E.S.kept, false);
});

test("pause keeps typing still waiting to save", async () => {
  const { E, w, type } = await boxes({ member: true });
  type("A");
  w.pause();
  assert.deepEqual(E.S.kept.answers, { v: ["A"], base: 10 });
  E.fire();
  await settle();
  assert.equal(E.S.writes.length, 0, "nothing is sent while paused");
});

// ---- Fix round 1 ----

/** The editor on main.py, loaded at `file`. */
async function editor(file = { content: "v0", seq: 30 }, over) {
  const E = env(over);
  E.S.file = file;
  const w = E.sandbox.workArea("editor", "m", "k", { editable: ["main.py"], answer_boxes: [] }, E.ctx);
  await settle();
  const state = E.nodes.find((n) => n.class === "save-state");
  return { E, w, state };
}

/** The notices for answers.toml, wired to the work area `w`; returns its buttons. */
function notices(E, w) {
  const n = E.sandbox.conflictNotices("m", "k", [], E.ctx, false, () => w);
  const buttons = (name) => {
    const p = n.node.children.find((c) => c.children.some((x) => x && x.tag === "code" && x.children[0] === `${name}.conflict`));
    if (!p) return null;
    const bs = p.children.filter((x) => x && x.tag === "button");
    return { useIt: bs.find((b) => b.children[0] === "Use it"), dismiss: bs.find((b) => b.children[0] === "Dismiss") };
  };
  return { n, buttons };
}

test("I1: Use it drops the kept typing, and a reload shows the chosen answers", async () => {
  const { E, w, input, type } = await boxes();
  const { n, buttons } = notices(E, w);
  E.ctx.showConflict = (c) => n.add(c);
  type("mine");
  input.onchange();
  await settle();
  E.S.writes[0].reject(Object.assign(new Error("waiting"), { status: 409, unresolvedConflict: "answers.toml.conflict" }));
  await settle();
  assert.ok(E.S.kept.answers, "held");
  const b = buttons("answers.toml");
  assert.ok(b && b.useIt && b.dismiss, "the notice is on screen now (I5)");
  const calls = [];
  // The copy as the notice read it (S.file, seq 20): the one shown (N8).
  E.sandbox.api.readFile = async (id, key, name) => (calls.push(["read", name]), { answers: ["theirs"], seq: 20 });
  E.sandbox.api.dismissFile = async (id, key, name) => calls.push(["dismiss", name]);
  E.sandbox.api.writeAnswers = (id, key, answers, seq) => {
    calls.push(["write", [...answers], seq]);
    E.S.stored = { answers: [...answers], seq: 14 };
    return Promise.resolve({ seq: 14 });
  };
  b.useIt.onclick();
  await settle();
  assert.equal("answers" in E.S.kept, false, "the kept typing is dropped");
  assert.deepEqual(calls.map((c) => c[0]), ["read", "write", "dismiss"]);
  assert.deepEqual(calls[1][1], ["theirs"], "only the chosen answers are written");
  assert.equal(E.reloads.length, 1, "the lesson reloads");
  // The old view leaves; the new one shows the chosen answers.
  w.dispose();
  await settle();
  const again = E.sandbox.answerBoxes(E.sandbox.h("div"), {}, "m", "k", { answer_boxes: [{ label: "A" }] }, E.ctx);
  await settle();
  E.fire();
  await settle();
  const input2 = E.nodes.filter((x) => x.id === "answer-0").at(-1);
  assert.equal(input2.value, "theirs");
  assert.equal(calls.filter((c) => c[0] === "write").length, 1, "nothing of the old typing is saved");
  assert.ok(again);
});

test("I1: Use it sends nothing pending or debounced from before it, even on leaving", async () => {
  const { E, w, input, type } = await boxes();
  const { n, buttons } = notices(E, w);
  n.add("answers.toml");
  type("A");
  input.onchange(); // in flight
  type("AB"); // debounced
  input.onchange(); // and pending
  await settle();
  E.sandbox.api.readFile = async () => ({ answers: ["theirs"], seq: 20 }); // the copy shown (N8)
  E.sandbox.api.dismissFile = async () => {};
  const used = [];
  const write = E.sandbox.api.writeAnswers;
  buttons("answers.toml").useIt.onclick();
  await settle();
  E.sandbox.api.writeAnswers = (id, key, answers, seq) => (used.push([...answers]), Promise.resolve({ seq: 13 }));
  E.S.writes[0].resolve({ seq: 11 }); // the save in flight lands
  await settle();
  w.dispose(); // the reload
  E.fire();
  await settle();
  assert.equal(E.S.writes.length, 1, "no pre-Use-it typing goes out");
  assert.deepEqual(used, [["theirs"]], "only the chosen version");
  assert.ok(write);
});

test("I2: a save that never answers lets the boxes' Check go on, and refuses the editor's with a reason", async () => {
  const B = await boxes();
  B.type("A");
  B.input.onchange();
  await settle();
  const p = B.w.beforeCheck();
  B.E.fire(SAVE_TIMEOUT_MS);
  await p; // resolves: Check sends the boxes itself
  assert.match(B.state.textContent, /^· Couldn't save: Saving took too long, so it stopped · kept on this device · trying again$/);
  assert.deepEqual(B.E.S.kept.answers, { v: ["A"], base: 10 });

  const { E, w, state } = await editor();
  E.typeCm("v1");
  const c = w.beforeCheck();
  await settle();
  E.fire(SAVE_TIMEOUT_MS);
  await assert.rejects(c, (e) => e.message === TIMED_OUT && e.status === 0);
  assert.match(state.textContent, /Couldn't save: Saving took too long/);
  // Reset doesn't wait for a hung save either.
  E.typeCm("v2");
  const r = w.beforeCheck().catch(() => {});
  await settle();
  const b = w.beforeReset();
  E.fire(SAVE_TIMEOUT_MS);
  await b;
  await r;
});

test("I3: a refused Reset keeps the typing on screen and saves it at the server's seq", async () => {
  const { E, w, input, state, type } = await boxes();
  type("A");
  input.onchange();
  await settle();
  type("A more");
  const b = w.beforeReset();
  E.S.writes[0].resolve({ seq: 11 });
  await b;
  w.resetFailed(); // api.reset refused
  await settle();
  E.fire();
  await settle();
  assert.equal(input.value, "A more");
  assert.equal(E.S.writes.length, 2);
  assert.deepEqual(E.S.writes[1].answers, ["A more"]);
  assert.equal(E.S.writes[1].seq, 11, "no self-conflict");
  E.S.writes[1].resolve({ seq: 12 });
  await settle();
  assert.equal(state.textContent, "· Saved", "no false 'another device' line");
});

test("I4: a kept draft from an older visit goes through the conflict rule, as a choice", async () => {
  const E = env();
  E.S.kept.answers = { v: ["laptop typing"], base: 8 };
  E.S.stored = { answers: ["phone final"], seq: 20 };
  E.sandbox.answerBoxes(E.sandbox.h("div"), {}, "m", "k", { answer_boxes: [{ label: "A" }] }, E.ctx);
  await settle();
  const input = E.nodes.find((n) => n.id === "answer-0");
  const state = E.nodes.find((n) => n.class === "save-state");
  assert.equal(input.value, "laptop typing");
  assert.equal(state.textContent, "· Restored what was kept on this device · the newer saved answers are kept as a copy");
  E.fire();
  await settle();
  assert.equal(E.S.writes[0].seq, 8, "at the kept base, not 20: the phone's answers aren't overwritten");
  E.S.stored = { answers: ["laptop typing"], seq: 22 };
  E.S.writes[0].resolve({ seq: 22, conflict: "answers.toml.conflict" });
  await settle();
  assert.deepEqual(E.conflictsShown, ["answers.toml.conflict"], "Use it / Dismiss offers the phone's answers back");
  assert.equal(state.textContent, "· Saved · another device's answers are kept as answers.toml.conflict");
});

test("I4: the editor's kept draft from an older visit saves at its kept base", async () => {
  const E = env();
  E.S.kept.editor = { v: "laptop", base: 25 };
  E.S.file = { content: "phone", seq: 30 };
  const w = E.sandbox.workArea("editor", "m", "k", { editable: ["main.py"], answer_boxes: [] }, E.ctx);
  await settle();
  assert.equal(E.cm.getValue(), "laptop");
  const c = w.beforeCheck();
  await settle();
  assert.equal(E.S.writes[0].seq, 25);
  E.S.file = { content: "laptop", seq: 32 };
  E.S.writes[0].resolve({ seq: 32, conflict: "main.py.conflict" });
  await c;
  assert.deepEqual(E.conflictsShown, ["main.py.conflict"]);
});

test("I5: in the editor, a mid-session 409 shows the notice, and after Dismiss Check works again", async () => {
  const { E, w, state } = await editor();
  const { n, buttons } = notices(E, w);
  E.ctx.showConflict = (c) => n.add(c);
  E.typeCm("mine");
  const c = w.beforeCheck();
  await settle();
  E.S.writes[0].reject(Object.assign(new Error("waiting"), { status: 409, unresolvedConflict: "main.py.conflict" }));
  await assert.rejects(c, /copy waiting: use it or dismiss it first/);
  assert.match(state.textContent, /Dismiss it to keep your typing here, or Use it to replace your typing with it/);
  const b = buttons("main.py");
  assert.ok(b && b.dismiss, "Dismiss is on screen without leaving the lesson");
  const dismissed = [];
  E.sandbox.api.dismissFile = async (id, key, name) => dismissed.push(name);
  b.dismiss.onclick();
  await settle();
  assert.deepEqual(dismissed, ["main.py.conflict"]);
  assert.equal(E.reloads.length, 1, "the lesson reloads itself");
  // The reloaded view: the kept typing is back, and Check saves it.
  w.dispose();
  await settle();
  assert.equal(E.S.writes.length, 1, "the held typing isn't sent by the old view");
  const w2 = E.sandbox.workArea("editor", "m", "k", { editable: ["main.py"], answer_boxes: [] }, E.ctx);
  await settle();
  assert.equal(E.cm.getValue(), "mine");
  const c2 = w2.beforeCheck();
  await settle();
  assert.equal(E.S.writes.length, 2);
  assert.equal(E.S.writes[1].content, "mine");
  E.S.writes[1].resolve({ seq: 31 });
  await c2; // Check goes ahead
});

test("M1: a failed save is kept with its base, says so, and is tried again", async () => {
  const { E, input, state, type } = await boxes();
  type("A");
  input.onchange();
  await settle();
  E.S.writes[0].reject(Object.assign(new Error("Can't reach the training app. Is it still running?"), { status: 0 }));
  await settle();
  assert.deepEqual(E.S.kept.answers, { v: ["A"], base: 10 });
  assert.equal(state.textContent, "· Couldn't save: Can't reach the training app. Is it still running? · kept on this device · trying again");
  assert.deepEqual(E.errors, [], "a line, not an error box");
  E.fire(RETRY_MS[0]);
  await settle();
  assert.equal(E.S.writes.length, 2);
  E.S.writes[1].resolve({ seq: 11 });
  await settle();
  assert.equal("answers" in E.S.kept, false, "saved: the kept copy goes");
  assert.equal(state.textContent, "· Saved");
});

test("M2: the editor saves its edits on leaving; unsaved is true only while they aren't saved", async () => {
  const { E, w } = await editor();
  assert.equal(w.unsaved(), false);
  E.typeCm("edited");
  assert.equal(w.unsaved(), true);
  w.dispose();
  await settle();
  assert.equal(E.S.writes.length, 1, "leaving saves");
  assert.equal(E.S.writes[0].content, "edited");
  E.S.writes[0].resolve({ seq: 31 });
  await settle();
  assert.equal(w.unsaved(), false);

  const B = await boxes();
  assert.equal(B.w.unsaved(), false, "nothing to save: no prompt");
  B.type("x");
  assert.equal(B.w.unsaved(), true, "debounced");
  B.E.fire();
  await settle();
  assert.equal(B.w.unsaved(), true, "in flight");
  B.E.S.writes[0].resolve({ seq: 11 });
  await settle();
  assert.equal(B.w.unsaved(), false);
});

test("M3: unsaved work and kept drafts are seen before signing out", async () => {
  const { E, type } = await boxes();
  assert.equal(E.sandbox.unsavedWork(), false);
  type("x");
  assert.equal(E.sandbox.unsavedWork(), true);
  const { hasKeptDrafts } = await import("../../web/views/lesson.js");
  const store = new Map([["offline-course.draft:u1:-:-:m/k:answers", "{}"], ["other", "1"]]);
  const storage = { get length() { return store.size; }, key: (i) => [...store.keys()][i] };
  assert.equal(hasKeptDrafts(storage, "u1"), true);
  assert.equal(hasKeptDrafts(storage, "u2"), false, "another person's aren't counted");
  assert.equal(hasKeptDrafts(storage, null), false);
});

test("M4: when the device refuses to keep a draft, the page doesn't claim it did", async () => {
  const { E, input, state, type } = await boxes({ member: true });
  E.S.full = true;
  type("A");
  input.onchange();
  await settle();
  E.S.writes[0].reject(Object.assign(new Error("paused"), { status: 423 }));
  await settle();
  assert.equal(state.textContent, "· This couldn't be kept on this device · keep this page open, and it saves when play resumes");
  const B = await boxes();
  B.E.S.full = true;
  B.type("A");
  B.input.onchange();
  await settle();
  B.E.S.writes[0].reject(Object.assign(new Error("offline"), { status: 0 }));
  await settle();
  assert.equal(B.state.textContent, "· Couldn't save: offline · it couldn't be kept on this device, so keep this page open · trying again");
});

test("M6: 'Saved' only once the newest typing's follow-up save lands", async () => {
  const { E, input, state, type } = await boxes();
  type("mine");
  input.onchange();
  await settle();
  type("mine, more");
  E.S.stored = { answers: ["mine"], seq: 12 };
  E.S.writes[0].resolve({ seq: 12, conflict: "answers.toml.conflict" });
  await settle();
  assert.equal(state.textContent, "· Saving your newest typing · another device's answers are kept as answers.toml.conflict");
  E.S.writes[1].resolve({ seq: 13 });
  await settle();
  assert.equal(state.textContent, "· Saved · another device's answers are kept as answers.toml.conflict");
});

test("a 401 keeps the typing on the device and hands the error to the page", async () => {
  const { E, input, type } = await boxes();
  type("A");
  input.onchange();
  await settle();
  E.S.writes[0].reject(Object.assign(new Error("sign in again"), { status: 401 }));
  await settle();
  assert.deepEqual(E.S.kept.answers, { v: ["A"], base: 10 });
  assert.equal(E.errors.length, 1);
  assert.equal(E.errors[0].status, 401);
  E.fire(RETRY_MS[0]);
  await settle();
  assert.equal(E.S.writes.length, 1, "a refusal isn't tried again");
});

test("leaving the lesson stops a failed save's retries; the kept copy stays", async () => {
  const { E, w, input, type } = await boxes();
  type("A");
  input.onchange();
  await settle();
  E.S.writes[0].reject(Object.assign(new Error("offline"), { status: 0 }));
  await settle();
  w.dispose(); // its flush tries once more
  await settle();
  assert.equal(E.S.writes.length, 2);
  E.S.writes[1].reject(Object.assign(new Error("offline"), { status: 0 }));
  await settle();
  for (const ms of RETRY_MS) E.fire(ms);
  await settle();
  assert.equal(E.S.writes.length, 2, "no tries from a page that was left");
  assert.deepEqual(E.S.kept.answers, { v: ["A"], base: 10 }, "offered on return");
  assert.equal(E.sandbox.unsavedWork(), false, "the left page no longer counts");
});

// ---- Fix round 2 ----

/** Boxes held by a 409, with the notice; `fail(name)` makes that API call fail during Use it. */
async function heldWithNotice(fail) {
  const B = await boxes();
  const { n, buttons } = notices(B.E, B.w);
  B.E.ctx.showConflict = (c) => n.add(c);
  B.type("mine");
  B.input.onchange();
  await settle();
  B.E.S.writes[0].reject(Object.assign(new Error("waiting"), { status: 409, unresolvedConflict: "answers.toml.conflict" }));
  await settle();
  const offline = () => Promise.reject(Object.assign(new Error("Can't reach the training app. Is it still running?"), { status: 0 }));
  const api = B.E.sandbox.api;
  api.readFile = fail === "read" ? offline : async () => ({ answers: ["theirs"], seq: 20 }); // the copy shown (N8)
  api.dismissFile = fail === "dismiss" ? offline : async () => {};
  const realWrite = api.writeAnswers;
  api.writeAnswers = (id, key, answers, seq) => (fail === "write" && answers[0] === "theirs" ? offline() : realWrite(id, key, answers, seq));
  return { ...B, buttons };
}

for (const step of ["read", "write"]) {
  test(`N1: a Use it whose ${step} fails keeps the typing, the kept copy and a live saver`, async () => {
    const { E, w, input, type, buttons } = await heldWithNotice(step);
    const msg = () => E.nodes.find((x) => x.class === "meta" && x.role === "status");
    buttons("answers.toml").useIt.onclick();
    await settle();
    assert.equal(E.reloads.length, 0, "nothing changed: no reload");
    assert.match(msg().textContent, /Can't reach the training app/);
    assert.deepEqual(E.S.kept.answers.v, ["mine"], "the kept copy stays");
    assert.equal(input.value, "mine");
    type("mine, more"); // still held by the waiting copy: kept, not lost
    await settle();
    assert.deepEqual(E.S.kept.answers.v, ["mine, more"]);
    assert.equal(w.unsaved(), true, "closing the tab still asks");
    assert.equal(E.sandbox.unsavedWork(), true);
  });
}

test("N1: a Use it whose dismiss fails after the write shows the chosen version", async () => {
  const { E, buttons } = await heldWithNotice("dismiss");
  buttons("answers.toml").useIt.onclick();
  await settle();
  E.S.writes.find((x) => x.answers[0] === "theirs").resolve({ seq: 14 }); // the chosen version is written
  await settle();
  assert.equal(E.reloads.length, 1, "the chosen version is in place: reload to show it");
  assert.equal("answers" in E.S.kept, false, "the old typing won't be saved over it");
});

test("N2: the boxes' Check sends the pending stale base after a failed forced save", async () => {
  // The boxes loaded at 10. X is saved; Y from another device takes the
  // name at 13 meanwhile, and Z is typed while X is in flight.
  const { E, w, input, type } = await boxes();
  type("X");
  input.onchange();
  await settle();
  type("Z");
  E.S.stored = { answers: ["Y"], seq: 13 };
  E.S.writes[0].resolve({ seq: 13, conflict: "answers.toml.conflict" });
  await settle();
  assert.equal(E.S.writes[1].seq, 10, "the forced follow-up goes at the stale base");
  E.S.writes[1].reject(Object.assign(new Error("net"), { status: 0 }));
  await settle();
  const p = w.beforeCheck();
  await settle(); // it reads Y first (not the page's own), so it tries again at 10
  assert.equal(E.S.writes[2].seq, 10);
  E.S.writes[2].reject(Object.assign(new Error("net"), { status: 0 }));
  await p;
  assert.equal(w.baseSeq(), 10, "the Check goes at 10, not 13: Y can't be overwritten");
});

test("N4: signing out stops the open drafts, so nothing is sent or kept for the person leaving", async () => {
  const { E, w, type } = await boxes();
  type("unsaved");
  E.sandbox.discardOpenDrafts();
  w.dispose();
  E.fire();
  await settle();
  assert.equal(E.S.writes.length, 0, "nothing written back");
  assert.equal("answers" in E.S.kept, false, "nothing kept");
  const ed = await editor();
  ed.E.typeCm("unsaved edit");
  ed.E.sandbox.discardOpenDrafts();
  ed.w.dispose(); // the editor saves dirty edits on leaving, but not now
  await settle();
  assert.equal(ed.E.S.writes.length, 0);
});

test("M4: a later keep that the device refuses changes the 'kept' line", async () => {
  const { E, input, state, type } = await heldWithNotice("none");
  assert.doesNotMatch(state.textContent, /couldn't be kept/);
  E.S.full = true;
  type("mine, more");
  await settle();
  assert.match(state.textContent, /your typing couldn't be kept on this device, so keep this page open$/);
  assert.ok(input);
});

// ---- Fix round 3 ----

/** Boxes in the D2 state after a failed follow-up: Y holds the name at 13, Z pending at the stale base 10. */
async function boxesD2() {
  const B = await boxes();
  const { E, input, type } = B;
  type("X");
  input.onchange();
  await settle();
  type("Z");
  E.S.stored = { answers: ["Y"], seq: 13 };
  E.S.writes[0].resolve({ seq: 13, conflict: "answers.toml.conflict" });
  await settle();
  assert.equal(E.S.writes[1].seq, 10);
  E.S.writes[1].reject(Object.assign(new Error("net"), { status: 0 }));
  await settle();
  const { n, buttons } = notices(E, B.w);
  n.add("answers.toml");
  return { ...B, n, buttons };
}

/** No write of Z ever went at Y's seq. */
const neverOverY = (E) => assert.deepEqual(E.S.writes.filter((x) => x.answers[0] === "Z" && x.seq === 13), [], "Y is never plain-stored over");

test("N6: Use it double-clicked while offline leaves Y in place", async () => {
  const { E, buttons, n } = await boxesD2();
  const offline = () => Promise.reject(Object.assign(new Error("offline"), { status: 0 }));
  let reads = 0;
  E.sandbox.api.readFile = (id, key, name) => (name.endsWith(".conflict") ? (reads++, offline()) : offline());
  const b = buttons("answers.toml");
  b.useIt.onclick();
  b.useIt.onclick(); // the second click while the first runs does nothing
  assert.equal(n.choosing(), true);
  assert.equal(b.useIt.disabled, true, "the buttons wait");
  await settle();
  assert.equal(reads, 1, "one choice at a time");
  assert.equal(n.choosing(), false);
  assert.equal(b.useIt.disabled, false);
  // Back online: whatever goes out next goes at the stale base.
  for (let i = 0; i < 3; i++) {
    for (const ms of [600, ...RETRY_MS]) E.fire(ms);
    await settle();
  }
  assert.ok(E.S.writes.slice(2).every((x) => x.seq === 10), JSON.stringify(E.S.writes.map((x) => x.seq)));
  neverOverY(E);
});

test("N6: Reset during a pending Use it is refused, and a hung Use it times out back to the page", async () => {
  const { E, w, buttons, n } = await boxesD2();
  E.sandbox.api.readFile = () => new Promise(() => {}); // never answers
  buttons("answers.toml").useIt.onclick();
  await settle();
  assert.equal(n.choosing(), true);
  assert.equal(await w.beforeReset(), false, "a Reset inside the choice does nothing");
  E.fire(SAVE_TIMEOUT_MS); // the choice's read times out
  await settle();
  assert.equal(n.choosing(), false, "not pending for ever");
  const msg = E.nodes.find((x) => x.class === "meta" && x.role === "status");
  assert.equal(msg.textContent, TIMED_OUT);
  for (let i = 0; i < 3; i++) {
    for (const ms of [600, ...RETRY_MS]) E.fire(ms);
    await settle();
  }
  assert.ok(E.S.writes.length > 2, "the page carries on");
  assert.ok(E.S.writes.slice(2).every((x) => x.seq === 10));
  neverOverY(E);
});

test("N6: while the lesson is busy (a Check, a Reset), Use it and Dismiss wait", async () => {
  const { E, buttons, n } = await boxesD2();
  n.setBusy(true);
  const b = buttons("answers.toml");
  assert.equal(b.useIt.disabled, true);
  assert.equal(b.dismiss.disabled, true);
  let calls = 0;
  E.sandbox.api.dismissFile = async () => calls++;
  b.dismiss.onclick();
  await settle();
  assert.equal(calls, 0);
  n.setBusy(false);
  assert.equal(b.dismiss.disabled, false);
});

test("N7: a save that landed late after another device's shows the notice", async () => {
  const { E, input, state, type } = await boxes();
  type("A");
  input.onchange();
  await settle();
  E.S.writes[0].reject(Object.assign(new Error("net"), { status: 0 })); // it landed, after theirs
  await settle();
  E.S.stored = { answers: ["A"], seq: 12 }; // the page's own holds the name; theirs is the copy
  E.sandbox.api.readFile = async (id, key, name) => {
    if (name === "answers.toml.conflict") return { answers: ["theirs"], seq: 11 };
    throw Object.assign(new Error("no"), { status: 404 });
  };
  type("AB");
  input.onchange();
  await settle();
  assert.deepEqual(E.conflictsShown, ["answers.toml.conflict"], "Use it / Dismiss is offered");
  assert.equal(E.S.writes[1].seq, 12, "on top of its own");
  assert.equal(state.textContent, "· Saving your newest typing · another device's answers are kept as answers.toml.conflict");
  E.S.writes[1].resolve({ seq: 13 });
  await settle();
  assert.equal(state.textContent, "· Saved · another device's answers are kept as answers.toml.conflict", "not a silent Saved");
});

// ---- Fix round 4 (re-review 3: N8 to N12, and the nit) ----

/**
 * files.rs `write` under KeepOtherDevices, and the conditional dismiss,
 * for answers.toml (content = JSON). Every page save is the server's own
 * device, as in `FileStore::save`.
 */
function server() {
  let seq = 10;
  let clock = 100;
  const rows = {};
  const put = (name, value, base, dev) => {
    const content = JSON.stringify(value);
    const at = ++clock;
    const s = rows[name];
    if (s && s.content === content) return { seq: s.seq };
    if (!s || base === s.seq) {
      rows[name] = { content, seq: ++seq, dev, at };
      return { seq: rows[name].seq };
    }
    const inc = { content, dev, at };
    const incomingWins = at > s.at || (at === s.at && dev >= s.dev);
    const [winner, loser] = incomingWins ? [inc, s] : [s, inc];
    const w = rows[name + ".conflict"];
    if (w && w.content !== loser.content && w.dev !== dev) throw Object.assign(new Error("waiting"), { status: 409, unresolvedConflict: name + ".conflict" });
    rows[name] = { ...winner, seq: ++seq };
    rows[name + ".conflict"] = { ...loser, seq: ++seq };
    return { seq: rows[name].seq, conflict: name + ".conflict" };
  };
  // `seen` as api.dismissFile sends it: the seq, else (disk) the digest.
  const dismiss = (name, seen) => {
    const r = rows[name];
    if (!r) throw Object.assign(new Error(`there is no ${name}`), { status: 404 });
    const by = !seen ? null : seen.seq !== null && seen.seq !== undefined ? ["seq", seen.seq] : seen.digest ? ["digest", seen.digest] : null;
    const differs = by && (by[0] === "seq" ? r.seq !== by[1] : r.content !== by[1]);
    if (differs) throw Object.assign(new Error(`${name} changed since it was shown: choose again`), { status: 409, copyChanged: name });
    delete rows[name];
  };
  return { rows, put, dismiss, set: (name, value, dev) => (rows[name] = { content: JSON.stringify(value), seq: ++seq, dev, at: ++clock }) };
}
const everywhere = (srv) => Object.values(srv.rows).map((r) => JSON.parse(r.content)[0]);

/** Answer boxes over `srv`; `onReadAnswers` runs after each read of the name. */
async function boxesOn(srv, onReadAnswers = () => {}, disk = false) {
  const E = env();
  const api = E.sandbox.api;
  const calls = [];
  api.readAnswers = async () => {
    const r = srv.rows["answers.toml"];
    const out = { answers: JSON.parse(r.content), seq: r.seq };
    onReadAnswers(r);
    return out;
  };
  api.writeAnswers = async (id, key, answers, base) => (calls.push(["write", answers[0], base]), srv.put("answers.toml", [...answers], base, "srv"));
  api.readFile = async (id, key, name) => {
    const r = srv.rows[name];
    if (!r) throw Object.assign(new Error("not found"), { status: 404 });
    // The model's digest is the content itself; on disk there is no seq.
    return { answers: JSON.parse(r.content), seq: disk ? null : r.seq, digest: r.content };
  };
  api.dismissFile = async (id, key, name, ms, seen) => (calls.push(["dismiss", name, seen && (seen.seq ?? seen.digest)]), srv.dismiss(name, seen));
  const w = E.sandbox.answerBoxes(E.sandbox.h("div"), { panel: null }, "m", "k", { answer_boxes: [{ label: "A" }] }, E.ctx);
  await settle();
  const { n, buttons } = notices(E, w);
  n.add("answers.toml");
  await settle();
  const msg = () => E.nodes.filter((x) => x.class === "meta" && x.role === "status").at(-1);
  return { E, w, n, buttons, calls, msg };
}

test("N8 (probe A): a Use it whose write meets a teammate's newer save doesn't dismiss that save", async () => {
  const srv = server();
  srv.set("answers.toml", ["mine"], "srv"); // seq 11
  srv.set("answers.toml.conflict", ["V"], "srv"); // a teammate's version, waiting
  let interloper = false;
  const { E, buttons, calls } = await boxesOn(srv, (r) => {
    // The teammate's page autosaves T2 just after Use it read the name.
    if (interloper) srv.put("answers.toml", ["T2"], r.seq, "srv");
  });
  interloper = true;
  buttons("answers.toml").useIt.onclick();
  await settle();
  interloper = false;
  assert.ok(everywhere(srv).includes("T2"), `T2 is stored somewhere: ${JSON.stringify(everywhere(srv))}`);
  assert.ok(everywhere(srv).includes("V"), "and the chosen version");
  assert.deepEqual(calls.filter((c) => c[0] === "dismiss"), [], "the new copy is never dismissed unseen");
  assert.equal(E.reloads.length, 1, "the reload offers the new choice");
});

test("N8: Dismiss of a copy replaced since it was shown is refused, keeps it, and then acts on the new one", async () => {
  const srv = server();
  srv.set("answers.toml", ["mine"], "srv");
  srv.set("answers.toml.conflict", ["V"], "srv"); // shown
  const { E, buttons, calls, msg } = await boxesOn(srv);
  const shownSeq = srv.rows["answers.toml.conflict"].seq;
  srv.set("answers.toml.conflict", ["W"], "srv"); // another page's conflict replaces it
  buttons("answers.toml").dismiss.onclick();
  await settle();
  assert.deepEqual(calls.at(-1), ["dismiss", "answers.toml.conflict", shownSeq], "sent with the seq it was shown at");
  assert.ok(everywhere(srv).includes("W"), "W, never seen, stays");
  assert.equal(E.reloads.length, 0);
  assert.equal(msg().textContent, "answers.toml.conflict changed since it was shown: choose again");
  // The notice now stands for W: a second Dismiss is the person's choice about it.
  buttons("answers.toml").dismiss.onclick();
  await settle();
  assert.equal("answers.toml.conflict" in srv.rows, false);
  assert.equal(E.reloads.length, 1);
});

test("N8: Use it of a copy replaced since it was shown writes nothing and gives the page back", async () => {
  const srv = server();
  srv.set("answers.toml", ["mine"], "srv");
  srv.set("answers.toml.conflict", ["V"], "srv");
  const { E, w, buttons, calls, msg } = await boxesOn(srv);
  srv.set("answers.toml.conflict", ["W"], "srv");
  buttons("answers.toml").useIt.onclick();
  await settle();
  assert.deepEqual(calls, [], "no write, no dismiss");
  assert.equal(msg().textContent, "answers.toml.conflict changed since it was shown: choose again");
  assert.equal(E.reloads.length, 0);
  assert.notEqual(await w.beforeReset(), false, "the choice's boundary was released");
});

test("N8: a Use it with no conflict dismisses at the seq the copy was read at", async () => {
  const srv = server();
  srv.set("answers.toml", ["mine"], "srv");
  srv.set("answers.toml.conflict", ["V"], "srv");
  const { E, buttons, calls } = await boxesOn(srv);
  const shownSeq = srv.rows["answers.toml.conflict"].seq;
  buttons("answers.toml").useIt.onclick();
  await settle();
  assert.deepEqual(calls.at(-1), ["dismiss", "answers.toml.conflict", shownSeq]);
  assert.deepEqual(everywhere(srv), ["V"]);
  assert.equal(E.reloads.length, 1);
});

test("N9 (probe B): a pause during a Use it keeps the forced base, so a reload never plain-stores over Y", async () => {
  const { E, w, buttons } = await boxesD2(); // Y@13 holds the name, X is the copy, Z pending at forced base 10
  assert.equal(E.S.kept.answers.base, 10, "held at the forced base");
  let fail;
  E.sandbox.api.readFile = () => new Promise((_, rej) => (fail = rej)); // the Use it's read is slow
  buttons("answers.toml").useIt.onclick();
  await settle();
  w.pause(); // the event pauses while the Use it runs
  assert.equal(E.S.kept.answers.base, 10, "still the forced base");
  fail(Object.assign(new Error("423 paused"), { status: 423 }));
  await settle();
  // A member reloads during the pause.
  const E2 = env();
  E2.S.kept = structuredClone(E.S.kept);
  E2.S.stored = { answers: ["Y"], seq: 13 };
  E2.sandbox.answerBoxes(E2.sandbox.h("div"), { panel: null }, "m", "k", { answer_boxes: [{ label: "A" }] }, E2.ctx);
  await settle();
  E2.fire();
  await settle();
  assert.deepEqual(E2.S.writes.filter((x) => x.answers[0] === "Z" && x.seq === 13), [], "Z is never plain-stored over Y");
  assert.deepEqual(E2.S.writes.map((x) => [x.answers[0], x.seq]), [["Z", 10]]);
});

test("N10 (probe C): an editor Reset whose re-read fails still ends, so Reset, Use it and saves work again", async () => {
  const { E, w, state } = await editor();
  E.typeCm("typed");
  assert.notEqual(await w.beforeReset(), false);
  const real = E.sandbox.api.readFile;
  E.sandbox.api.readFile = async () => {
    throw Object.assign(new Error("offline"), { status: 0 });
  };
  await assert.rejects(w.afterReset());
  assert.match(state.textContent, /couldn't be loaded again/);
  E.sandbox.api.readFile = real;
  const again = await w.beforeReset();
  assert.equal(again, true, "a second Reset opens");
  await w.afterReset();
  assert.equal(await w.pauseForChoice(), true, "Use it opens");
  await w.choiceFailed();
  const before = E.S.writes.length;
  E.typeCm("typed after the second Reset");
  w.beforeCheck().catch(() => {});
  await settle();
  assert.equal(E.S.writes.length - before, 1, "the page saves again");
});

test("N11 (probe D): a Dismiss that landed but lost its answer, then gets 404, is done", async () => {
  const { E, w, input, type } = await boxes();
  const { n, buttons } = notices(E, w);
  E.ctx.showConflict = (c) => n.add(c);
  type("mine");
  input.onchange();
  await settle();
  E.S.writes[0].reject(Object.assign(new Error("waiting"), { status: 409, unresolvedConflict: "answers.toml.conflict" }));
  await settle();
  let copy = true;
  E.sandbox.api.dismissFile = async () => {
    if (!copy) throw Object.assign(new Error("not found"), { status: 404 });
    copy = false;
    throw Object.assign(new Error("offline"), { status: 0 }); // landed, answer lost
  };
  buttons("answers.toml").dismiss.onclick();
  await settle();
  assert.equal(E.reloads.length, 0, "the first answer was lost: unknown yet");
  buttons("answers.toml").dismiss.onclick();
  await settle();
  assert.equal(E.reloads.length, 1, "404: the copy is gone, so the reload releases the held typing");
  assert.deepEqual(E.S.kept.answers.v, ["mine"], "and the reload gets it back from the device");
});

test("N12 (probe E): leaving during a Use it that then fails keeps the typing waiting to save", async () => {
  const { E, w, type, buttons } = await (async () => {
    const B = await boxes();
    const { buttons, n } = notices(B.E, B.w);
    n.add("answers.toml");
    await settle();
    return { ...B, buttons };
  })();
  type("typed just before Use it"); // in the 600 ms debounce
  let fail;
  E.sandbox.api.readFile = () => new Promise((_, rej) => (fail = rej));
  buttons("answers.toml").useIt.onclick();
  await settle();
  w.dispose(); // hash navigation: no beforeunload
  await settle();
  fail(Object.assign(new Error("offline"), { status: 0 }));
  await settle();
  for (const ms of [600, ...RETRY_MS]) E.fire(ms);
  await settle();
  assert.equal(E.S.writes.length, 0, "nothing sent from a page that was left");
  assert.deepEqual(E.S.kept.answers, { v: ["typed just before Use it"], base: 10 }, "kept on the device, offered on return");
});

test("N12: leaving during a Use it that then succeeds keeps nothing of the old typing", async () => {
  const B = await boxes();
  const { buttons, n } = notices(B.E, B.w);
  n.add("answers.toml");
  await settle();
  const { E, w, type } = B;
  type("typed just before Use it");
  let read;
  E.sandbox.api.readFile = () => new Promise((res) => (read = res));
  E.sandbox.api.dismissFile = async () => {};
  E.sandbox.api.writeAnswers = async () => ({ seq: 12 });
  buttons("answers.toml").useIt.onclick();
  await settle();
  w.dispose();
  await settle();
  read({ answers: ["theirs"], seq: 20 }); // the copy shown
  await settle();
  assert.equal("answers" in E.S.kept, false, "the chosen version wins");
});

test("nit: Use it's write of a large chosen version gets the size-scaled time, not the 20 s floor", async () => {
  const B = await boxes();
  const { E } = B;
  const big = "x".repeat(100_000);
  E.S.file = { content: "", answers: [big], seq: 20 };
  const { n, buttons } = notices(E, B.w);
  n.add("answers.toml");
  await settle();
  let land;
  E.sandbox.api.writeAnswers = () => new Promise((res) => (land = res));
  E.sandbox.api.dismissFile = async () => {};
  buttons("answers.toml").useIt.onclick();
  await settle();
  assert.ok(land, "the chosen version is being written");
  E.fire(SAVE_TIMEOUT_MS); // 20 s pass
  await settle();
  const msg = E.nodes.find((x) => x.class === "meta" && x.role === "status");
  assert.notEqual(msg.textContent, TIMED_OUT, "not cut off at the floor");
  land({ seq: 12 });
  await settle();
  assert.equal(E.reloads.length, 1, "it lands and the lesson reloads");
});

// ---- Fix round 5 (re-review 4) ----

test("the harness gives the cut-out code every name it reads, so no test passes on a ReferenceError", () => {
  // Round 3's probe A passed only because `saveTimeoutMs` was missing: Use
  // it threw before writing. Every module-level name of lesson.js (its
  // imports and declarations) and every browser global the cut-out code
  // names must be in the sandbox.
  const names = new Set();
  for (const m of src.matchAll(/^import\s*(?:\*\s*as\s+(\w+)|\{([^}]*)\})\s*from/gm)) {
    if (m[1]) names.add(m[1]);
    else for (const part of m[2].split(",")) names.add(part.trim().split(/\s+as\s+/).pop());
  }
  for (const m of src.matchAll(/^(?:export\s+)?(?:async\s+)?(?:function\s+(\w+)|(?:const|let)\s+(\w+))/gm)) names.add(m[1] || m[2]);
  for (const g of ["TextEncoder", "window", "document", "setTimeout", "clearTimeout", "HashChangeEvent", "requestAnimationFrame", "ResizeObserver", "CodeMirror", "getComputedStyle", "localStorage", "queueMicrotask", "structuredClone", "AbortController", "location", "confirm", "console"]) names.add(g);
  for (const n of EXTRACTED) names.delete(n);
  names.delete("");
  const code = Object.values(SLICES).join("\n");
  const { sandbox } = env();
  const missing = [...names].filter((n) => new RegExp(`(?<![.\\w$])${n}\\b(?!\\s*:)`).test(code) && !(n in sandbox));
  assert.deepEqual(missing, [], "names the cut-out code reads but the sandbox lacks");
});

test("N13: on disk (no seq), Dismiss sends the digest shown; a copy a sync pull rewrote is refused and kept", async () => {
  const srv = server();
  srv.set("answers.toml", ["mine"], "mac");
  srv.set("answers.toml.conflict", ["S1"], "srv"); // shown
  const { E, buttons, calls, msg } = await boxesOn(srv, () => {}, true);
  const shown = srv.rows["answers.toml.conflict"].content; // the model's digest
  srv.set("answers.toml.conflict", ["S2"], "srv"); // a pull writes the server's newer copy
  buttons("answers.toml").dismiss.onclick();
  await settle();
  assert.deepEqual(calls.at(-1), ["dismiss", "answers.toml.conflict", shown], "the digest, as there is no seq");
  assert.ok(everywhere(srv).includes("S2"), "S2, never seen, stays");
  assert.equal(msg().textContent, "answers.toml.conflict changed since it was shown: choose again");
  assert.equal(E.reloads.length, 0);
  buttons("answers.toml").dismiss.onclick(); // now about S2
  await settle();
  assert.equal("answers.toml.conflict" in srv.rows, false);
  assert.equal(E.reloads.length, 1);
});

test("N13: on disk, Use it of a copy a pull rewrote since it was shown writes nothing", async () => {
  const srv = server();
  srv.set("answers.toml", ["mine"], "mac");
  srv.set("answers.toml.conflict", ["S1"], "srv");
  const { E, w, buttons, calls, msg } = await boxesOn(srv, () => {}, true);
  srv.set("answers.toml.conflict", ["S2"], "srv");
  buttons("answers.toml").useIt.onclick();
  await settle();
  assert.deepEqual(calls, [], "no write, no dismiss");
  assert.equal(msg().textContent, "answers.toml.conflict changed since it was shown: choose again");
  assert.notEqual(await w.beforeReset(), false, "the boundary was given back");
});

test("N13: on disk, an unchanged copy is used and dismissed at its digest", async () => {
  const srv = server();
  srv.set("answers.toml", ["mine"], "mac");
  srv.set("answers.toml.conflict", ["S1"], "srv");
  const { E, buttons, calls } = await boxesOn(srv, () => {}, true);
  buttons("answers.toml").useIt.onclick();
  await settle();
  assert.deepEqual(calls.at(-1), ["dismiss", "answers.toml.conflict", JSON.stringify(["S1"])]);
  assert.deepEqual(everywhere(srv), ["S1"]);
  assert.equal(E.reloads.length, 1);
});

test("nit: Use it of a copy dismissed elsewhere since it was shown reloads, without a 'not found'", async () => {
  const srv = server();
  srv.set("answers.toml", ["mine"], "srv");
  srv.set("answers.toml.conflict", ["V"], "srv");
  const { E, w, buttons, calls, msg } = await boxesOn(srv);
  delete srv.rows["answers.toml.conflict"]; // a teammate dismissed it
  buttons("answers.toml").useIt.onclick();
  await settle();
  assert.deepEqual(calls, [], "nothing written");
  assert.equal(msg().textContent || "", "", "no error line");
  assert.equal(E.reloads.length, 1, "the reload shows what holds the name");
  assert.notEqual(await w.beforeReset(), false, "the boundary was given back first");
});

// ---------- Plan 2f Task 2 (R3): the single answer ----------

/** A single-answer lesson's work area; `setup(E)` runs before it opens. */
async function single(over, setup) {
  const E = env(over);
  if (setup) setup(E);
  const w = E.sandbox.workArea("answer", "m", "k", { answer_boxes: [], editable: [] }, E.ctx);
  const input = E.nodes.find((n) => n.id === "answer");
  const type = (v) => {
    input.value = v;
    input.oninput();
  };
  await settle();
  return { E, w, input, type };
}

/** Answers the oldest read still waiting. */
const answerRead = (E, f) => E.S.pendingReads.shift().resolve(structuredClone(f));

test("R3: single answer restores the stored answer on open, server and local", async () => {
  const srv = await single();
  assert.equal(srv.input.value, "previous answer");
  assert.equal(srv.w.baseSeq(), 20);
  const local = await single({ server: false }, (E) => (E.S.file = { content: "previous answer", seq: null }));
  assert.deepEqual(local.E.S.readNames, ["answer.txt"], "the local app reads it once too (P6)");
  assert.equal(local.input.value, "previous answer");
  assert.equal(local.w.baseSeq(), null);
});

test("R3: nothing stored yet (404) opens blank, and a Check goes at no base", async () => {
  const { input, w } = await single({}, (E) => {
    E.sandbox.api.readFile = async () => {
      throw Object.assign(new Error("not found"), { status: 404 });
    };
  });
  assert.equal(input.value, "");
  assert.equal(w.baseSeq(), null);
});

test("R3: a kept pause draft beats the stored answer, and its base goes with the Check", async () => {
  const same = await single({ member: true }, (E) => (E.S.kept.answer = { v: "kept typing", base: 20 }));
  assert.equal(same.input.value, "kept typing");
  assert.equal(same.w.baseSeq(), 20, "kept at the stored seq: a plain store");
  const older = await single({ member: true }, (E) => (E.S.kept.answer = { v: "kept typing", base: 15 }));
  assert.equal(older.input.value, "kept typing");
  assert.equal(older.w.baseSeq(), 15, "the answer moved on since: the conflict rule keeps both");
  const bare = await single({ member: true }, (E) => (E.S.kept.answer = "kept typing"));
  assert.equal(bare.input.value, "kept typing", "a draft kept before bases (a bare value) wins too");
  assert.equal(bare.w.baseSeq(), null);
  const equal = await single({ member: true }, (E) => (E.S.kept.answer = { v: "previous answer", base: 15 }));
  assert.equal(equal.input.value, "previous answer");
  assert.equal(equal.w.baseSeq(), 20, "a kept draft equal to the stored answer is dropped");
  assert.equal("answer" in equal.E.S.kept, false);
});

test("R3: a pause keeps the answer with the seq it was read at", async () => {
  const { E, w, type } = await single({ member: true });
  type("paused typing");
  w.pause();
  assert.deepEqual(E.S.kept.answer, { v: "paused typing", base: 20 });
  assert.deepEqual(E.S.writes, [], "nothing is sent while paused");
});

test("R3: typing during a slow read is not overwritten (open, and a Check's conflict refresh)", async () => {
  // The open's read.
  const a = await single({}, (E) => (E.S.gate = true));
  a.type("typed while loading");
  answerRead(a.E, { content: "previous answer", seq: 20 });
  await settle();
  assert.equal(a.input.value, "typed while loading");
  assert.equal(a.w.baseSeq(), 20, "the seq is taken either way");
  // A Check's conflict (P7): another device's answer holds the name.
  const b = await single();
  b.type("mine");
  b.E.S.gate = true;
  b.w.afterCheck({ seq: 21, conflict: "answer.txt.conflict", passed: false });
  await settle();
  b.type("newer");
  answerRead(b.E, { content: "other device answer", seq: 21 });
  await settle();
  assert.equal(b.input.value, "newer", "the newer typing stays on screen");
  assert.deepEqual(b.E.conflictsShown, ["answer.txt.conflict"], "the other version is offered");
  assert.equal(b.E.S.writes.at(-1).content, "newer");
  assert.equal(b.E.S.writes.at(-1).seq, 20, "saved at the stale base, so the other answer is kept too (D2)");
});

test("R3: a Check's conflict with nothing typed since shows the other device's answer", async () => {
  const { E, w, input, type } = await single();
  type("mine");
  E.S.file = { content: "other device answer", seq: 21 };
  w.afterCheck({ seq: 21, conflict: "answer.txt.conflict", passed: false });
  await settle();
  assert.equal(input.value, "other device answer");
  assert.equal(w.baseSeq(), 21);
  assert.deepEqual(E.conflictsShown, ["answer.txt.conflict"]);
  assert.deepEqual(E.S.writes, []);
});

test("R3: reset leaves the box blank and takes the new seq", async () => {
  const { E, w, input, type } = await single();
  type("before reset");
  await beforeReset(w);
  E.S.file = { content: "previous answer", seq: 30 }; // never shown again
  await w.afterReset();
  await settle();
  assert.equal(input.value, "");
  assert.equal(w.baseSeq(), 30);
  // Reset while the open's read is still out: it waits, and nothing it read comes back.
  const late = await single({}, (E2) => (E2.S.gate = true));
  let begun = false;
  const b = beforeReset(late.w).then(() => (begun = true));
  await settle();
  assert.equal(begun, false, "Reset waits for the open's read");
  answerRead(late.E, { content: "previous answer", seq: 20 });
  await b;
  const r = late.w.afterReset();
  await settle();
  answerRead(late.E, { content: "previous answer", seq: 31 });
  await r;
  await settle();
  assert.equal(late.input.value, "");
  assert.equal(late.w.baseSeq(), 31);
});

test("R3: Check before the read settles waits for it", async () => {
  const { E, w } = await single({}, (E2) => (E2.S.gate = true));
  let ready = false;
  const p = w.beforeCheck().then(() => (ready = true));
  await settle();
  assert.equal(ready, false, "the Check waits for the open's read");
  assert.equal(w.baseSeq(), null);
  answerRead(E, { content: "previous answer", seq: 20 });
  await p;
  assert.equal(w.baseSeq(), 20, "the Check goes at the read's seq");
});

test("R3: a Check pressed while a conflict's refresh is out sends the version then on screen, at its seq", async () => {
  const { E, w, type } = await single();
  type("mine");
  E.S.gate = true;
  w.afterCheck({ seq: 21, conflict: "answer.txt.conflict", passed: false });
  await settle();
  // Enter again before the refresh has answered: the lesson takes answer()
  // and baseSeq() after beforeCheck, so the two belong together.
  let ready = false;
  const p = w.beforeCheck().then(() => (ready = true));
  await settle();
  assert.equal(ready, false, "the Check waits for the conflict's read");
  answerRead(E, { content: "other device answer", seq: 21 });
  await p;
  assert.equal(w.answer(), "other device answer");
  assert.equal(w.baseSeq(), 21);
});

test("R3: the lesson takes the answer to check after beforeCheck, not before", () => {
  const body = src.slice(src.indexOf("async function runCheck("), src.indexOf("async function checkWithRetries("));
  const wait = body.indexOf("await wa.beforeCheck()");
  assert.ok(wait > 0);
  const after = body.slice(wait);
  assert.match(after, /const sent = wa\.answer\(\);/);
  assert.ok(after.indexOf("checkWithRetries(sent)") > after.indexOf("const sent"));
});

// ---------- Task 2 fix round 1 ----------

test("I1: Check, pause, resume on a shared table: nothing kept, nothing written, no notices", async () => {
  const { E, w, type } = await single({ member: true });
  type("42");
  await w.beforeCheck();
  w.afterCheck({ seq: 21, passed: false });
  E.S.file = { content: "43", seq: 22 }; // a teammate checks after
  w.pause();
  assert.equal("answer" in E.S.kept, false, "the checked answer isn't kept as unsaved");
  w.resume();
  await settle();
  assert.deepEqual(E.S.writes, [], "the stale answer doesn't take the name");
  assert.deepEqual(E.conflictsShown, []);
});

test("M1: a refused Reset or a failed Use it doesn't send unchecked typing", async () => {
  const { E, w, type } = await single();
  type("unchecked");
  await w.beforeReset();
  await w.resetFailed();
  await settle();
  assert.equal(await w.pauseForChoice(), true);
  await w.choiceFailed();
  await settle();
  assert.deepEqual(E.S.writes, []);
  assert.equal(w.answer(), "unchecked");
});

test("M1: a member's unchecked typing kept on pause isn't sent on resume, and a Check takes it", async () => {
  const { E, w, type } = await single({ member: true });
  type("unchecked");
  w.pause();
  assert.deepEqual(E.S.kept.answer, { v: "unchecked", base: 20 });
  w.resume();
  await settle();
  assert.deepEqual(E.S.writes, []);
  assert.deepEqual(E.S.kept.answer, { v: "unchecked", base: 20 }, "kept until a Check takes it");
  w.afterCheck({ seq: 21, passed: false });
  assert.equal("answer" in E.S.kept, false);
});

test("M3: a pause during the open's read is kept again at the read's seq", async () => {
  const { E, w, type } = await single({ member: true }, (E2) => (E2.S.gate = true));
  type("typed early");
  w.pause();
  assert.deepEqual(E.S.kept.answer, { v: "typed early", base: null });
  answerRead(E, { content: "previous answer", seq: 20 });
  await settle();
  assert.deepEqual(E.S.kept.answer, { v: "typed early", base: 20 }, "no needless conflict with its own answer after a reload");
  assert.equal(w.baseSeq(), 20);
});

test("M4: the blank test runs again on the answer taken after the wait, before anything is checked", () => {
  // A conflict's refresh during beforeCheck can show a blank version: it is
  // refused as blank, not checked as a failed attempt.
  const body = src.slice(src.indexOf("async function runCheck("), src.indexOf("async function checkWithRetries("));
  const after = body.slice(body.indexOf("const sent = wa.answer();"));
  const guard = after.search(/!sent\.trim\(\)/);
  assert.ok(guard > 0, "a blank test on `sent`");
  assert.ok(guard < after.indexOf("checkWithRetries(sent)"), "before the Check is sent");
  assert.match(after.slice(guard, after.indexOf("checkWithRetries(sent)")), /Type an answer first\.[\s\S]*return;/);
});

// ---------- Plan 10 Task 7: a setup lesson's tool check ----------

/** The text of a harness node and its children. */
const textOf = (n) => (typeof n === "string" ? n : n && n.children ? n.children.map(textOf).join("") : "");

test("tool, pasted: a box of many lines, named by the command, and Enter doesn't check", async () => {
  let checks = 0;
  const { E, input } = await single({ tool: { mode: "pasted", command: ["nvim", "--version"], shown: "nvim --version" }, runCheck: () => checks++ });
  assert.equal(input.tag, "textarea");
  const label = E.nodes.find((n) => n.tag === "label");
  assert.equal(textOf(label), "Run nvim --version on the computer you'll practise on and paste what it prints");
  input.onkeydown({ key: "Enter", preventDefault() {} });
  assert.equal(checks, 0, "Enter is a new line in pasted output");
  assert.equal(input.hidden, undefined, "the box shows");
});

test("tool, pasted: the box names the command for the practice OS (display)", async () => {
  const { E } = await single({ tool: { mode: "pasted", command: ["python3", "--version"], shown: "py --version" } });
  const label = E.nodes.find((n) => n.tag === "label");
  assert.equal(textOf(label), "Run py --version on the computer you'll practise on and paste what it prints");
});

test("tool, direct: no box to type in; a run's output shows after the Check", async () => {
  const { E, w, input } = await single({ tool: { mode: "direct", command: ["nvim", "--version"], shown: "nvim --version" } });
  assert.equal(input.hidden, true, "the run's output is checked, not typing");
  assert.ok(E.nodes.some((n) => textOf(n).includes("runs nvim --version here")), "it says what runs");
  const pre = E.nodes.find((n) => n.tag === "pre");
  assert.equal(pre.hidden, true, "nothing ran yet");
  w.afterCheck({ passed: true, failures: [], output: "NVIM v0.11.2\n", seq: null });
  assert.equal(pre.hidden, false);
  assert.equal(pre.textContent, "NVIM v0.11.2");
  assert.equal(input.value, "NVIM v0.11.2\n", "what was checked, as the server saved it");
});

test("an answer lesson without a tool keeps its one-line box", async () => {
  let checks = 0;
  const { input } = await single({ runCheck: () => checks++ });
  assert.equal(input.tag, "input");
  input.onkeydown({ key: "Enter", preventDefault() {} });
  assert.equal(checks, 1);
});
