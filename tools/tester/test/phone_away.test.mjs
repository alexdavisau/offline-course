// At phone width the server shows a lesson past the phone window as a card
// ("Not open on this phone yet") with no work area. The messy pass treats
// that screen as not played, never as a hang (fake pages, no browser).
import { test } from "node:test";
import assert from "node:assert/strict";
import { enterSolution, openLesson, playLesson, phoneAway, NotPlayed, moduleHash } from "../lib/play.mjs";
import { MISTAKES, stopAtPhoneCard } from "../passes/messy.mjs";

const CARD = "#view .phone-away-page .phone-away h2";

// A page where `counts[selector]` elements exist (0 otherwise); `texts`
// gives their innerText. Every fill or click is recorded; one on an element
// that isn't there throws, as a real step would hang.
function fakePage({ counts = {}, texts = {}, hash = "#/" } = {}) {
  const done = [];
  const loc = (sel) => ({
    count: async () => counts[sel] ?? 0,
    isVisible: async () => (counts[sel] ?? 0) > 0,
    innerText: async () => texts[sel] ?? "",
    getAttribute: async () => null,
    first: () => loc(sel),
    waitFor: async () => {},
    fill: async () => { if (!counts[sel]) throw new Error(`no ${sel} to fill`); done.push(["fill", sel]); },
    click: async () => { if (!counts[sel]) throw new Error(`no ${sel} to click`); done.push(["click", sel]); },
  });
  const page = {
    locator: loc,
    evaluate: async () => hash,
    waitForResponse: () => new Promise(() => {}),
  };
  const recorder = { click() {}, problem: (p) => done.push(["problem", p.kind]), begin: async () => {}, end: async () => {}, context() {} };
  const act = {
    page, recorder, stepMs: 50,
    click: (l) => l.click(),
    fill: (l, t) => l.fill(t),
    goto: async (h) => { done.push(["goto", h]); },
  };
  return { page, act, done };
}

const ctx = { course: "git", key: "why-conflicts", workArea: "answer", editable: [], checkType: "answer" };

test("the phone's card is read as not played, with what it says", async () => {
  const { page } = fakePage({ counts: { [CARD]: 1 }, texts: { [CARD]: " Not open on this phone yet " } });
  assert.equal(await phoneAway(page), 'the phone says "Not open on this phone yet"');
  assert.equal(await phoneAway(fakePage().page), null);
});

test("entering an answer on the phone's card is not played, and types nothing", async () => {
  const { act, done } = fakePage({ counts: { [CARD]: 1 }, texts: { [CARD]: "Not open on this phone yet" } });
  const r = await enterSolution(act, ctx, { kind: "answer", text: "x" });
  assert.deepEqual(r, { status: "not played", reason: 'the phone says "Not open on this phone yet"' });
  assert.deepEqual(done, []);
});

test("a course page at phone width with the lesson locked (no link): opening it is not played", async () => {
  const locked = `#view ol.lessons li.phone-locked[data-lesson="${ctx.key}"]`;
  const { act, done } = fakePage({ counts: { [locked]: 1 }, hash: moduleHash(ctx.course) });
  assert.deepEqual(await openLesson(act, ctx), { notPlayed: 'the phone says "Not open on this phone yet"' });
  assert.deepEqual(done, [], "nothing clicked");
});

test("a lesson link that opens the phone's card is not played", async () => {
  const link = `ol.lessons a[href="#/l/git/why-conflicts"]`;
  const { act } = fakePage({ counts: { [link]: 1, [CARD]: 1 }, texts: { [CARD]: "Do this one on your computer" }, hash: moduleHash(ctx.course) });
  assert.deepEqual(await openLesson(act, ctx), { notPlayed: 'the phone says "Do this one on your computer"' });
});

test("after a mistake at phone width, the phone's card stops the lesson as not played; at desktop width it doesn't look", async () => {
  const { page } = fakePage({ counts: { [CARD]: 1 }, texts: { [CARD]: "Not open on this phone yet" } });
  await assert.rejects(stopAtPhoneCard(page, { phone: { on: true } }), (e) => e instanceof NotPlayed && /Not open on this phone yet/.test(e.reason));
  await stopAtPhoneCard(page, { phone: { on: false } });
});

test("leave and return at phone width to a locked lesson is not played, not a tester error", async () => {
  const locked = `#view ol.lessons li.phone-locked[data-lesson="${ctx.key}"]`;
  const { act } = fakePage({ counts: { [locked]: 1 }, hash: moduleHash(ctx.course) });
  await assert.rejects(MISTAKES.leaveAndReturn(act, { ...ctx, phone: { on: true } }), (e) => e instanceof NotPlayed);
  await assert.rejects(MISTAKES.leaveAndReturn(act, { ...ctx, phone: { on: false } }), (e) => !(e instanceof NotPlayed) && /can't be played after coming back/.test(e.message));
});

test("playLesson reports a lesson the messy pass stopped at the phone's card as not played, with no problem", async () => {
  const link = `ol.lessons a[href="#/l/git/why-conflicts"]`;
  const { act, done } = fakePage({ counts: { [link]: 1 }, hash: moduleHash(ctx.course) });
  const r = await playLesson(act, ctx, { kind: "answer", text: "x" }, {
    wrongFirst: async () => { throw new NotPlayed('the phone says "Not open on this phone yet"'); },
  });
  assert.deepEqual(r, { status: "not played", reason: 'the phone says "Not open on this phone yet"' });
  assert.deepEqual(done.filter(([k]) => k === "problem"), []);
});

test("back at desktop width the current route is drawn again, so a course page drawn at phone width loses its locked rows", async () => {
  const { act, done } = fakePage({ hash: "#/m/git" });
  const { redrawAtDesktop } = await import("../passes/messy.mjs");
  await redrawAtDesktop(act);
  assert.deepEqual(done, [["goto", "#/m/git"]]);
  // A failed redraw doesn't stop the pass.
  await redrawAtDesktop({ ...act, goto: async () => { throw new Error("hang"); } });
});
