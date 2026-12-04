// At phone width the server shows a lesson past the phone window as a card
// ("Not open on this phone yet") with no work area. The messy pass goes back
// to the desktop width and plays on; a lesson it can't open at all is not
// played, never a hang. At desktop width the card is the app's bug, so it is
// never a reason to skip (fake pages, no browser).
import { test } from "node:test";
import assert from "node:assert/strict";
import { enterSolution, openLesson, phoneAway, moduleHash } from "../lib/play.mjs";
import { MISTAKES, leavePhoneCard } from "../passes/messy.mjs";

const CARD = "#view .phone-away-page .phone-away h2";

// A page where `counts[selector]` elements exist (0 otherwise); `texts`
// gives their innerText. Every fill or click is recorded; one on an element
// that isn't there throws, as a real step would hang.
function fakePage({ counts = {}, texts = {}, hash = "#/", width = 390 } = {}) {
  const done = [];
  let size = { width, height: 800 };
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
    viewportSize: () => size,
    setViewportSize: async (v) => { size = v; done.push(["width", v.width]); },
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

test("at desktop width the card is never a reason to skip: the app shouldn't show it there", async () => {
  const { page, act } = fakePage({ width: 1280, counts: { [CARD]: 1 }, texts: { [CARD]: "Not open on this phone yet" } });
  assert.equal(await phoneAway(page), null);
  const locked = `#view ol.lessons li.phone-locked[data-lesson="${ctx.key}"]`;
  const link = `ol.lessons a[href="#/l/git/why-conflicts"]`;
  const d = fakePage({ width: 1280, counts: { [locked]: 1, [link]: 1, [CARD]: 1 }, texts: { [CARD]: "Not open on this phone yet" }, hash: moduleHash(ctx.course) });
  const r = await openLesson(d.act, ctx);
  assert.ok(!r.notPlayed, "a locked row or the card at desktop width is the app's bug, not 'not played'");
  await assert.rejects(leavePhoneCard(act, { ...ctx, phone: { on: false } }).then((v) => { if (!v) throw new Error("kept"); }), /kept/);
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

test("after a mistake at phone width, the phone's card sends the lesson back to desktop width to carry on", async () => {
  const { act, done } = fakePage({ counts: { [CARD]: 1 }, texts: { [CARD]: "Not open on this phone yet" }, hash: "#/l/git/why-conflicts" });
  const c = { ...ctx, phone: { on: true }, desktop: { width: 1280, height: 800 } };
  assert.equal(await leavePhoneCard(act, c), true);
  assert.equal(c.phone.on, false);
  assert.deepEqual(done, [["width", 1280], ["goto", "#/l/git/why-conflicts"]]);
  // Not at phone width: nothing to do.
  assert.equal(await leavePhoneCard(act, c), false);
});

test("leave and return at phone width to a locked lesson goes back to desktop width and opens it there", async () => {
  const locked = `#view ol.lessons li.phone-locked[data-lesson="${ctx.key}"]`;
  const link = `ol.lessons a[href="#/l/git/why-conflicts"]`;
  const { act, page, done } = fakePage({ counts: { [locked]: 1, [link]: 1 }, hash: moduleHash(ctx.course) });
  // At desktop width the locked row is gone (the page is drawn again).
  const real = page.locator;
  page.locator = (sel) => (sel === locked && page.viewportSize().width > 800 ? real("none") : real(sel));
  const c = { ...ctx, phone: { on: true }, desktop: { width: 1280, height: 800 } };
  await MISTAKES.leaveAndReturn(act, c);
  assert.equal(c.phone.on, false);
  assert.ok(done.some(([k, v]) => k === "click" && v === link), "the lesson was opened at desktop width");
  // A lesson that can't be opened at desktop width either is a real failure.
  const d = fakePage({ width: 1280, hash: moduleHash(ctx.course) });
  await assert.rejects(MISTAKES.leaveAndReturn(d.act, { ...ctx, phone: { on: false } }), /can't be played after coming back|no /);
});

test("back at desktop width the current route is drawn again, so a course page drawn at phone width loses its locked rows", async () => {
  const { act, done } = fakePage({ hash: "#/m/git" });
  const { redrawAtDesktop } = await import("../passes/messy.mjs");
  await redrawAtDesktop(act);
  assert.deepEqual(done, [["goto", "#/m/git"]]);
  // A failed redraw doesn't stop the pass.
  await redrawAtDesktop({ ...act, goto: async () => { throw new Error("hang"); } });
});
