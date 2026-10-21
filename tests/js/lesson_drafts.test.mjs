// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// Plan 2f Task 1 (R2): the review's vm-extraction harness (inputs repro.mjs
// and extra.mjs), turned into assertions. `answerBoxes` and `workArea` are
// cut out of lesson.js and run with stub DOM, API, CodeMirror and timers;
// `draftSaver` is the real one, given the fake timers.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";
import { draftSaver } from "../../web/views/drafts.js";

const src = fs.readFileSync(new URL("../../web/views/lesson.js", import.meta.url), "utf8");
const tick = () => new Promise((r) => setImmediate(r));
const settle = async () => {
  for (let i = 0; i < 6; i++) await tick();
};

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
    setTimeout: (fn) => {
      timers.set(++tid, fn);
      return tid;
    },
    clearTimeout: (id) => timers.delete(id),
  };
  const S = { stored: { answers: [""], seq: 10 }, writes: [], file: { content: "previous answer", seq: 20 }, kept: {} };
  const api = {
    readAnswers: async () => structuredClone(S.stored),
    // Copied into this realm, so deepEqual compares plain arrays.
    writeAnswers: (id, key, answers, seq) => new Promise((resolve, reject) => S.writes.push({ answers: [...answers], seq, resolve, reject })),
    readFile: async () => structuredClone(S.file),
    writeFile: (id, key, name, content, seq) => new Promise((resolve, reject) => S.writes.push({ content, seq, resolve, reject })),
  };
  const errors = [];
  const keep = (part) => ({
    get: () => (part in S.kept ? structuredClone(S.kept[part]) : null),
    set: (v) => {
      S.kept[part] = JSON.parse(JSON.stringify(v));
    },
    drop: () => {
      delete S.kept[part];
    },
  });
  const ctx = { keep, live: () => true, autofocus: () => false, member: false, server: true, showError: (e) => errors.push(e), runCheck() {}, ...over };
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
  };
  vm.createContext(sandbox);
  for (const name of ["answerBoxes", "workArea"]) {
    const a = src.indexOf(`function ${name}(`);
    const b = src.indexOf("\n/**", a);
    vm.runInContext(src.slice(a, b) + `\nglobalThis.${name}=${name};`, sandbox);
  }
  const fire = () => {
    const fns = [...timers.values()];
    timers.clear();
    fns.forEach((f) => f());
  };
  return { sandbox, nodes, S, fire, ctx, cm, typeCm, errors, setValues: () => setValues };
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
  assert.deepEqual(E.S.kept.answers, ["mine"]);
  assert.equal(state.textContent, "· Another device's copy (answers.toml.conflict) is waiting: use it or dismiss it, and your typing here saves");
  type("mine, more");
  input.onchange();
  E.fire();
  await settle();
  assert.equal(E.S.writes.length, 1, "nothing more is sent");
  assert.deepEqual(E.S.kept.answers, ["mine, more"]);
  assert.deepEqual(E.errors, [], "not an error box");
});

test("a kept draft wins on load for anyone, and is saved", async () => {
  const E = env();
  E.S.kept.answers = ["kept"];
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
  assert.deepEqual(E.S.kept.answers, ["A"]);
  assert.equal(state.textContent, "· Kept on this device · it saves when play resumes");
  type("AB");
  E.fire();
  await settle();
  assert.equal(E.S.writes.length, 1);
  assert.deepEqual(E.S.kept.answers, ["AB"]);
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
  assert.deepEqual(E.S.kept.answers, ["A"]);
  E.fire();
  await settle();
  assert.equal(E.S.writes.length, 0, "nothing is sent while paused");
});
