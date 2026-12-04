// Phase 17 Task 10: the phone screens (PWA design sections 3.3 to 3.8).
// The phone window on the course page, the lesson checked and saved on the
// phone, the waiting count, signing out with answers still to send, and
// the Storage list. Phone rules only on a phone: a laptop is unchanged.
import { test } from "node:test";
import assert from "node:assert/strict";
import { walk } from "./fake_dom.mjs";
import { readFileSync } from "node:fs";
import { createStore } from "../../web/offline/store.js";
import { memoryBackend } from "../../web/offline/memory.js";
import { chapterCard, phoneState, phoneLessonState, offlineModuleView } from "../../web/views/module.js";
import { moduleCard, waitingBanner, phoneNotices } from "../../web/views/library.js";
import { phoneLessonPage, phoneWaiting, phoneAwayPage, SAVE_FAILED, stopState, keptAtSignInText, nextHref } from "../../web/views/phone.js";
import { storageCard, confirmSignOut, endSession, SIGN_OUT_NEEDS_SIGNAL } from "../../web/views/account.js";
import { phoneRules } from "../../web/offline/install.js";
import { oneAtATime } from "../../web/offline/sync.js";

const text = (el) => el.textContent;
const find = (root, pred) => walk(root).find(pred);
const all = (root, pred) => walk(root).filter(pred);
const button = (root, label) => find(root, (n) => n.tag === "button" && text(n).trim() === label);
const settle = () => new Promise((r) => setTimeout(r, 0));

/** Phone or laptop, for one test: the installed app, a narrow window, or neither. */
function screen({ standalone = false, narrow = false, online = true } = {}) {
  globalThis.matchMedia = (q) => ({ matches: q === "(display-mode: standalone)" ? standalone : q === "(max-width: 800px)" ? narrow : false, media: q, addEventListener() {}, removeEventListener() {} });
  Object.defineProperty(globalThis, "navigator", { value: { userAgent: "test", onLine: online, maxTouchPoints: 0 }, configurable: true });
  globalThis.window = { confirm: () => true, location: { hash: "" } };
}

/** A DOM tree as plain data, to compare two renderings. */
function shape(n) {
  if (!n.children) return { text: n.textContent };
  return { tag: n.tag, cls: n.className, attrs: n.attrs, hidden: n.hidden, kids: n.children.map(shape) };
}

const lesson = (key, done = false) => ({ key, title: `Lesson ${key}`, done, project: false, runs_here: true });
const CHAPTER = { title: "Reading the signs", lessons: ["o1", "o2", "n1", "c1", "o3"].map((k) => lesson(k)) };
// o1, o2 offline-ready; n1 online only; c1 computer only; o3 offline-ready, after it.
const WINDOW = { online_open: ["o1", "o2", "n1"], offline_open: ["o1", "o2"], blocked_online: "c1", blocked_offline: "n1", start_on_computer: false };
const MODULE = { id: "sec", title: "Security", chapters: [CHAPTER], phone: WINDOW, runs_here: true, local_lessons: 0, certificate: null };

// Who is looking: the phone rules are the server role's only.
const SERVER = { role: "server", id: "u1" };
const LOCAL = { role: "local" };
const card0 = (m, me = SERVER) => moduleCard(m, 0, false, null, null, null, me);

const rowOf = (card, key) => find(card, (n) => n.tag === "li" && n.attrs["data-lesson"] === key);
const linkIn = (row) => find(row, (n) => n.tag === "a");

test("phone_hides_after_blocker", async () => {
  screen({ standalone: true });
  assert.equal(phoneLessonState(WINDOW, "o2", false), "open");
  assert.equal(phoneLessonState(WINDOW, "n1", false), "open");
  assert.equal(phoneLessonState(WINDOW, "c1", false), "computer");
  assert.equal(phoneLessonState(WINDOW, "o3", false), "locked");
  assert.equal(phoneLessonState(WINDOW, "n1", true), "signal");
  assert.equal(phoneLessonState(WINDOW, "c1", true), "locked");

  // Online: open to n1; c1 is for the computer; o3 is locked.
  const online = chapterCard("sec", CHAPTER, phoneState(MODULE, false, SERVER));
  for (const k of ["o1", "o2", "n1"]) assert.ok(linkIn(rowOf(online, k)), `${k} opens`);
  assert.match(text(rowOf(online, "c1")), /Do this one on your computer/);
  assert.ok(linkIn(rowOf(online, "c1")), "the blocker opens to show its text");
  const locked = rowOf(online, "o3");
  assert.ok(locked.className.includes("locked"));
  assert.equal(linkIn(locked), undefined, "a locked lesson isn't a link");
  assert.match(text(locked), /Locked on this phone/);
  assert.match(text(online), /3 of 5 here/);

  // Offline: open to o2; n1 needs signal; c1 and o3 are locked.
  const offline = chapterCard("sec", CHAPTER, phoneState(MODULE, true, SERVER));
  assert.match(text(rowOf(offline, "n1")), /Needs signal/);
  assert.ok(rowOf(offline, "c1").className.includes("locked"));
  assert.ok(rowOf(offline, "o3").className.includes("locked"));

  // A lesson the phone can't do shows its text and a calm card, no Check.
  const away = phoneAwayPage({ moduleId: "sec", moduleTitle: "Security", title: "Find the injection", chapter: "Reading the signs", html: "<p>Concept</p>", state: "computer" });
  assert.match(text(away), /Do this one on your computer/);
  assert.ok(button(away, "Back to the course") || find(away, (n) => n.tag === "a" && text(n) === "Back to the course"));
  assert.equal(button(away, "Check"), undefined);
  const signal = phoneAwayPage({ moduleId: "sec", moduleTitle: "Security", title: "SELECT", state: "signal" });
  assert.match(text(signal), /Needs signal/);

  // The course from the phone's storage, with no signal: the same rule.
  screen({ standalone: true, online: false });
  const store = createStore(memoryBackend());
  await store.putCourse(BUNDLE);
  const page = await offlineModuleView({ id: "sec" }, { phoneStore: async () => store });
  assert.match(text(page), /Colour/);
  assert.match(text(page), /Needs signal/);
});

test("laptop_width_unchanged", () => {
  screen({ standalone: false, narrow: false });
  assert.equal(phoneState(MODULE, false, SERVER), null, "no phone rules on a laptop");
  const { phone: _, ...plain } = MODULE;
  const withWindow = chapterCard("sec", CHAPTER, phoneState(MODULE, false, SERVER));
  const without = chapterCard("sec", CHAPTER, phoneState(plain, false, SERVER));
  assert.deepEqual(shape(withWindow), shape(without));
  assert.doesNotMatch(text(withWindow), /computer|signal|Locked|here/);
  // Every lesson is a link, as before.
  for (const l of CHAPTER.lessons) assert.ok(linkIn(rowOf(withWindow, l.key)), l.key);

  const card = { id: "sec", title: "Security", summary: "S", total: 5, done: 1, runs_here: true, local_lessons: 0 };
  assert.deepEqual(shape(card0({ ...card, phone_ready: 0 })), shape(card0(card)));
  assert.doesNotMatch(text(card0({ ...card, phone_ready: 0 })), /computer|phone/);

  // A narrow window is a phone.
  screen({ narrow: true });
  assert.notEqual(phoneState(MODULE, false, SERVER), null);

  // The phone's styles touch only the phone's own classes: a laptop's
  // lesson header (.lesson-meta) and the settings theme preview keep theirs.
  const css = readFileSync(new URL("../../web/style.css", import.meta.url), "utf8");
  const start = css.lastIndexOf("/*", css.indexOf("the phone app (Phase 17 Task 10)"));
  assert.ok(start > 0, "the phone section is marked");
  const before = css.slice(0, start);
  const phoneCss = css.slice(start).replace(/\/\*[\s\S]*?\*\//g, "");
  const selectors = [...phoneCss.matchAll(/([^{}]+)\{([^{}]*)\}/g)]
    .map(([, sel, body]) => ({ sel: sel.trim(), body }))
    .filter(({ sel }) => !sel.startsWith("@"));
  assert.ok(selectors.length > 20);
  for (const { sel, body } of selectors) {
    if (sel === ":root, .theme-preview") {
      assert.match(body.trim(), /^--[a-z-]+:[^;]+;?$/, "only a new custom property there");
      continue;
    }
    for (const one of sel.split(",")) assert.match(one, /phone-/, `phone-only selector: ${one.trim()}`);
  }
  assert.equal([...css.matchAll(/(^|\})\s*\.lesson-meta\s*\{/g)].length, 1, "one .lesson-meta rule, the laptop's");
  assert.ok(before.includes(".lesson-meta { display: flex;"));
  const away = phoneAwayPage({ moduleId: "sec", moduleTitle: "Security", title: "T", chapter: "C", state: "computer" });
  assert.ok(find(away, (n) => n.className === "phone-lesson-meta"));
  assert.equal(find(away, (n) => n.className === "lesson-meta"), undefined);
});

test("local_app_narrow_unchanged", () => {
  // The local app in a narrow window, or even installed: its modules carry
  // a phone window too, but the phone rules are the server role's only.
  for (const opts of [{ narrow: true }, { standalone: true }]) {
    screen(opts);
    assert.equal(phoneRules(LOCAL), false);
    assert.equal(phoneRules(SERVER), true);
    assert.equal(phoneRules(null), false);
    assert.equal(phoneState(MODULE, false, LOCAL), null);
    assert.equal(phoneState(MODULE, true, LOCAL), null);
    const { phone: _, ...plain } = MODULE;
    const local = chapterCard("sec", CHAPTER, phoneState(MODULE, false, LOCAL));
    assert.deepEqual(shape(local), shape(chapterCard("sec", CHAPTER, phoneState(plain, false, LOCAL))));
    assert.doesNotMatch(text(local), /computer|signal|Locked|here/);
    for (const l of CHAPTER.lessons) assert.ok(linkIn(rowOf(local, l.key)), l.key);
    const card = { id: "sec", title: "Security", summary: "S", total: 5, done: 1, runs_here: true, local_lessons: 0 };
    assert.deepEqual(shape(card0({ ...card, phone_ready: 0 }, LOCAL)), shape(card0(card, LOCAL)));
    assert.doesNotMatch(text(card0({ ...card, phone_ready: 3 }, LOCAL)), /computer|phone/);
  }
});

test("stop_state_shared_guess", () => {
  assert.equal(stopState(WINDOW), "signal");
  assert.equal(stopState(WINDOW, "c1"), "computer");
  assert.equal(stopState({ ...WINDOW, blocked_offline: "c1" }), "computer");
  assert.equal(stopState({ ...WINDOW, blocked_offline: null }), null);
  assert.equal(stopState(null), null);
});

test("start_on_computer_card", () => {
  screen({ narrow: true });
  const card = { id: "sh", title: "Shell", summary: "Terminals.", total: 12, done: 0, runs_here: true, local_lessons: 0 };
  const first = card0({ ...card, phone_ready: 0 });
  assert.match(text(first), /Start on your computer/);
  assert.doesNotMatch(text(first), /ready on this phone/);
  // Ready on this phone means stored on it: the installed app's copy.
  const stored = (n) => ({ id: "sh", lessons: Array.from({ length: n }, (_, i) => ({ key: `l${i}`, spec: {} })) });
  const cardWith = (m, bundle) => moduleCard(m, 0, false, null, null, bundle, SERVER);
  assert.match(text(cardWith({ ...card, phone_ready: 5 }, stored(5))), /5 lessons ready on this phone/);
  assert.match(text(cardWith({ ...card, phone_ready: 1 }, stored(1))), /1 lesson ready on this phone/);
  // Nothing stored (a phone-width browser tab, or the app before its first
  // sync): no count, though the server would open 5 lessons here.
  const none = card0({ ...card, phone_ready: 5 });
  assert.doesNotMatch(text(none), /ready on this phone/);
  assert.deepEqual(shape(none), shape(card0(card)));
  // No phone window (another person's view, an event): nothing added.
  assert.doesNotMatch(text(card0(card)), /computer|phone/);
});

// ---------- a lesson on the phone ----------

const answerLesson = {
  key: "o1", title: "Colour", chapter: "Reading the signs", html: "<h1>Colour</h1><p>Which colour?</p>",
  hint_html: "<p>Think of a fire engine.</p>", revision: 2,
  spec: { type: "answer", expected: "red", match: "case_insensitive", hint: null }, solution: ["red"], done: false,
};
const choiceLesson = {
  key: "o2", title: "Pick", chapter: "Reading the signs", html: "<p>Pick one.</p>", hint_html: null, revision: 1,
  spec: { type: "choice", items: [{ label: "q1", hint: null, optional: false, question_html: "<p>Which?</p>", options: [
    { text: "a", correct: false, why: null, text_html: "<p>Alpha</p>", why_html: null },
    { text: "b", correct: true, why: "Because.", text_html: "<p>Beta</p>", why_html: "<p>Because.</p>" },
  ] }] },
  solution: ["b"], done: false,
};
const BUNDLE = {
  id: "sec", version: "1.0.0", title: "Security",
  revision_map: { o1: 2, o2: 1, n1: 1, c1: 1, o3: 1 },
  window: WINDOW, lessons: [answerLesson, choiceLesson], assets: [],
  listed: { version: "1.0.0", etag: "e", window: WINDOW, bytes: 400_000 },
};

/** A backend whose next putChange waits until `release()` (or fails with `fail()`). */
function slowBackend() {
  const b = memoryBackend();
  const put = b.putChange.bind(b);
  b.waiting = [];
  b.putChange = (c) => new Promise((resolve, reject) => b.waiting.push({ release: () => put(c).then(resolve, reject), fail: () => reject(new Error("QuotaExceededError")) }));
  return b;
}

function typeAnswer(page, value) {
  const input = find(page, (n) => n.tag === "input" && n.className.includes("phone-answer"));
  input.value = value;
}

test("offline_check_saves_before_pass", async () => {
  screen({ standalone: true, online: false });
  const backend = slowBackend();
  const store = createStore(backend);
  const page = phoneLessonPage({ bundle: BUNDLE, lesson: answerLesson, passed: false, store, waiting: 0 });
  typeAnswer(page, "Red");
  button(page, "Check").fire("click");
  await settle();
  assert.equal(backend.waiting.length, 1, "the answer is being written");
  assert.doesNotMatch(text(page), /Passed/, "no pass before the write is done");
  backend.waiting[0].release();
  await settle();
  await settle();
  assert.match(text(page), /Passed/);
  assert.match(text(page), /Saved on this phone/);
  assert.match(text(page), /1 answer waiting to sync/);
  const [saved] = await store.pendingChanges();
  assert.equal(saved.module_id, "sec");
  assert.equal(saved.module_version, "1.0.0");
  assert.equal(saved.lesson_key, "o1");
  assert.equal(saved.revision, 2);
  assert.equal(saved.given, "Red");
  assert.equal(saved.phone_passed, true);
  assert.ok(Number.isInteger(saved.at) && saved.at > 1_600_000_000 && saved.at < 100_000_000_000, "Unix seconds");

  // A failed write: the exact message, and no pass.
  const failing = slowBackend();
  const page2 = phoneLessonPage({ bundle: BUNDLE, lesson: answerLesson, passed: false, store: createStore(failing), waiting: 0 });
  typeAnswer(page2, "red");
  button(page2, "Check").fire("click");
  await settle();
  const logged = [];
  const realError = console.error;
  console.error = (...a) => logged.push(a.join(" "));
  try {
    failing.waiting[0].fail();
    await settle();
    await settle();
  } finally {
    console.error = realError;
  }
  assert.equal(logged.length, 1, "the failed write is logged, not swallowed");
  assert.equal(SAVE_FAILED, "Couldn't save this answer on the phone. Try again.");
  assert.match(text(page2), /Couldn't save this answer on the phone\. Try again\./);
  assert.doesNotMatch(text(page2), /Passed/);

  // Every Check is a new change, with its own id.
  const store3 = createStore(memoryBackend());
  const page3 = phoneLessonPage({ bundle: BUNDLE, lesson: answerLesson, passed: false, store: store3, waiting: 0 });
  typeAnswer(page3, "blue");
  button(page3, "Check").fire("click");
  await settle();
  await settle();
  assert.doesNotMatch(text(page3), /Passed/);
  assert.match(text(page3), /Not yet/);
  typeAnswer(page3, "red");
  button(page3, "Check").fire("click");
  await settle();
  await settle();
  const ids = (await store3.pendingChanges()).map((c) => c.change_id);
  assert.equal(ids.length, 2);
  assert.notEqual(ids[0], ids[1]);
  assert.deepEqual((await store3.pendingChanges()).map((c) => c.phone_passed), [false, true]);

  // Too long for the phone: not saved, and a calm message.
  const store4 = createStore(memoryBackend());
  const page4 = phoneLessonPage({ bundle: BUNDLE, lesson: answerLesson, passed: false, store: store4, waiting: 0 });
  typeAnswer(page4, "x".repeat(20_000));
  button(page4, "Check").fire("click");
  await settle();
  await settle();
  assert.match(text(page4), /too long for the phone/);
  assert.deepEqual(await store4.pendingChanges(), []);

  // A choice: the picks go as letters, one string per question.
  const store5 = createStore(memoryBackend());
  const page5 = phoneLessonPage({ bundle: BUNDLE, lesson: choiceLesson, passed: false, store: store5, waiting: 0 });
  const radios = all(page5, (n) => n.tag === "input" && n.attrs.type === "radio");
  assert.equal(radios.length, 2);
  radios[1].checked = true;
  button(page5, "Check").fire("click");
  await settle();
  await settle();
  assert.match(text(page5), /Passed/);
  const why = find(page5, (n) => n.className === "phone-why");
  assert.equal(why && why.innerHTML, "<p>Because.</p>", "the why shows with its option");
  assert.deepEqual((await store5.pendingChanges())[0].given, ["b"]);
});

test("offline_hint_and_show_answer", async () => {
  screen({ standalone: true, online: false });
  const store = createStore(memoryBackend());
  const page = phoneLessonPage({ bundle: BUNDLE, lesson: answerLesson, passed: false, store, waiting: 0 });
  const hint = find(page, (n) => n.className && n.className.includes("phone-hint-text"));
  assert.equal(hint.hidden, true);
  button(page, "Hint").fire("click");
  assert.equal(hint.hidden, false);
  assert.equal(hint.innerHTML, answerLesson.hint_html);

  const show = button(page, "Show answer");
  assert.equal(show.hidden, true, "offered after a failed Check");
  typeAnswer(page, "blue");
  button(page, "Check").fire("click");
  await settle();
  await settle();
  assert.equal(show.hidden, false);
  show.fire("click");
  const sol = find(page, (n) => n.className && n.className.includes("phone-solution"));
  assert.equal(sol.hidden, false);
  assert.match(text(sol), /red/);
});

test("waiting_banner_counts", async () => {
  const store = createStore(memoryBackend());
  const c = (id) => ({ change_id: id, module_id: "sec", module_version: "1.0.0", lesson_key: "o1", revision: 1, given: "x", phone_passed: false, at: 1_700_000_000 });
  for (const id of ["a", "b", "r"]) await store.saveChange(c(id));
  await store.markSettled([{ change_id: "r", status: "refused", reason: "no such lesson" }]);
  // Refused answers are still on the phone: they count.
  assert.equal(await phoneWaiting(store), 3);
  assert.match(text(waitingBanner(3)), /3 answers waiting to sync/);
  assert.match(text(waitingBanner(1)), /1 answer waiting to sync/);
  assert.equal(waitingBanner(0), null);
});

test("saved_deleted notices show once each, with a dismiss", async () => {
  const store = createStore(memoryBackend());
  await store.addNotice({ id: "saved-deleted:sp@1", kind: "saved_deleted", text: "Security was removed from the server; your 5 answers are saved there." });
  const box = await phoneNotices(store);
  assert.match(text(box), /Security was removed from the server; your 5 answers are saved there\./);
  button(box, "OK").fire("click");
  await settle();
  assert.deepEqual(await store.notices(), []);
  assert.equal(text(box), "");
  assert.equal(await phoneNotices(createStore(memoryBackend())), null);
});

test("sign_out_with_pending_warns", async () => {
  let asked = null;
  let synced = 0;
  const sync = () => synced++;
  // Nothing waiting: no question.
  assert.equal(await confirmSignOut({ waiting: 0, confirm: () => assert.fail("asked"), sync }), true);
  // Waiting: asks; Cancel stays and syncs.
  assert.equal(await confirmSignOut({ waiting: 2, confirm: (q) => ((asked = q), false), sync }), false);
  assert.match(asked, /2 answers waiting to sync/);
  assert.match(asked, /stay on this phone/);
  assert.equal(synced, 1);
  // OK signs out anyway (the answers stay on the phone).
  assert.equal(await confirmSignOut({ waiting: 1, confirm: () => true, sync }), true);
  assert.equal(synced, 1);
});

test("storage_remove_from_phone", async () => {
  screen({ standalone: true });
  const store = createStore(memoryBackend());
  await store.putCourse(BUNDLE);
  await store.putCourse({ ...BUNDLE, id: "sql", title: "SQL", lessons: [answerLesson], listed: { ...BUNDLE.listed, bytes: 1_200_000 } });
  const c = (id, extra) => ({ change_id: id, module_id: "sec", module_version: "1.0.0", lesson_key: "o1", revision: 1, given: "x", phone_passed: true, at: 1_700_000_000, ...extra });
  await store.saveChange(c("a"));
  await store.saveChange(c("r", { lesson_key: "o2" }));
  await store.markSettled([{ change_id: "r", status: "refused", reason: "course changed" }]);
  const card = storageCard({ store: async () => store, userId: "u1" });
  await card.show();
  assert.match(text(card.el), /1\.6 MB on this phone/);
  assert.match(text(card.el), /0\.4 MB/);
  assert.match(text(card.el), /1\.2 MB/);
  // A refused answer is listed with its reason, under its course's title.
  assert.match(text(card.el), /Security, Pick: course changed/);
  const removes = all(card.el, (n) => n.tag === "button" && text(n) === "Remove from phone");
  assert.equal(removes.length, 2);
  removes[0].fire("click");
  await settle();
  await settle();
  assert.equal(await store.course("sec"), null);
  assert.ok(await store.course("sql"));
  // Waiting answers stay, and the refused one now names the course id.
  assert.equal((await store.pendingChanges()).length, 1);
  assert.equal((await store.refused()).length, 1);
  assert.match(text(card.el), /1\.2 MB on this phone/);
  assert.match(text(card.el), /sec, o2: course changed/);
});

test("blank_answer_never_passes", async () => {
  screen({ standalone: true, online: false });
  // Every box a stretch: the check would pass a blank, but nothing is stored.
  const stretch = {
    ...answerLesson, key: "o9",
    spec: { type: "answers", items: [
      { label: "First", expected: "a", match: "exact", hint: null, optional: true },
      { label: "Second", expected: "b", match: "exact", hint: null, optional: true },
    ] },
    solution: ["a", "b"],
  };
  for (const l of [stretch, answerLesson, choiceLesson]) {
    const store = createStore(memoryBackend());
    const page = phoneLessonPage({ bundle: BUNDLE, lesson: l, passed: false, store, waiting: 0 });
    button(page, "Check").fire("click");
    await settle();
    await settle();
    assert.doesNotMatch(text(page), /Passed/, `${l.key}: no pass for a blank`);
    assert.match(text(page), /Not yet/);
    assert.match(text(page), l.spec.type === "choice" ? /Pick an answer first|pick an answer first/i : /answer first/i);
    assert.deepEqual(await store.pendingChanges(), [], "nothing stored");
    assert.equal(find(page, (n) => n.className && n.className.includes("phone-next")).hidden, true, "no Next");
  }
});

test("offline_sign_out_refused", async () => {
  const refused = [];
  const refuse = (m) => refused.push(m);
  let logouts = 0;
  // No signal: refused before anything is asked of the server.
  assert.equal(await endSession({ logout: async () => logouts++, refuse, online: () => false }), false);
  assert.equal(logouts, 0);
  assert.deepEqual(refused, ["Signing out needs signal."]);
  assert.equal(SIGN_OUT_NEEDS_SIGNAL, "Signing out needs signal.");
  // The request never reached the server (status 0): refused too.
  const unreachable = Object.assign(new Error("offline"), { status: 0 });
  assert.equal(await endSession({ logout: async () => { throw unreachable; }, refuse, online: () => true }), false);
  assert.deepEqual(refused, [SIGN_OUT_NEEDS_SIGNAL, SIGN_OUT_NEEDS_SIGNAL]);
  // The server answered: the session is over either way.
  assert.equal(await endSession({ logout: async () => { throw Object.assign(new Error("gone"), { status: 401 }); }, refuse, online: () => true }), true);
  assert.equal(await endSession({ logout: async () => {}, refuse, online: () => true }), true);
  assert.equal(refused.length, 2);
});

test("sign_out_waits_for_sync", async () => {
  // A sync in flight finishes before the logout goes, so A's answers never
  // go with B's cookie.
  const order = [];
  let release;
  const sync = oneAtATime(async () => {
    order.push("sync start");
    await new Promise((r) => (release = r));
    order.push("sync end");
  });
  sync();
  const ending = endSession({ logout: async () => order.push("logout"), refuse: () => assert.fail("refused"), syncIdle: () => sync.idle(), online: () => true });
  await settle();
  assert.deepEqual(order, ["sync start"], "logout waits");
  release();
  assert.equal(await ending, true);
  assert.deepEqual(order, ["sync start", "sync end", "logout"]);
});

test("sign_in_notice_names_the_same_person", () => {
  assert.equal(keptAtSignInText(0), null);
  const named = keptAtSignInText(3, "Sam");
  assert.match(named, /3 answers waiting to sync, kept on this phone/);
  assert.match(named, /once Sam signs in here again/);
  assert.match(keptAtSignInText(1), /once the same person signs in here again/);
  assert.doesNotMatch(keptAtSignInText(2), /once you're signed in/);
});

test("storage_remove_sticks", async () => {
  screen({ standalone: true });
  const store = createStore(memoryBackend());
  await store.putCourse(BUNDLE);
  const synced = [];
  const ctx = { syncCourses: async (o) => { synced.push(o); await store.putCourse(BUNDLE); return { ok: true, courses: 1, lessons: 2, bytes: 1, waiting: 0, problems: [] }; } };
  const card = storageCard({ store: async () => store, userId: "u1", ctx });
  await card.show();
  assert.doesNotMatch(text(card.el), /Not on this phone/);
  button(card.el, "Remove from phone").fire("click");
  await settle();
  await settle();
  assert.equal(await store.course("sec"), null);
  assert.deepEqual(await store.removedCourses(), [{ id: "sec", title: "Security" }], "kept off for later syncs");
  assert.match(text(card.el), /Not on this phone/);
  const back = button(card.el, "Put back on phone");
  assert.ok(back);
  back.fire("click");
  for (let i = 0; i < 6; i++) await settle();
  assert.deepEqual(await store.removedCourses(), []);
  assert.deepEqual(synced, [{ manual: true }], "put back syncs at once");
  assert.ok(await store.course("sec"));
  assert.doesNotMatch(text(card.el), /Not on this phone/);
});

// Backlog T10: a server from 0.20 lists every route's blocker, so a later
// route's computer lesson shows its card too (not "locked").
test("second_route_blocker_shows_its_card", () => {
  // Two routes: s1 s2(computer) and n1 n2(computer); offline, s2 and n2 stop.
  const w = {
    online_open: ["s1", "n1"], offline_open: ["s1", "n1"],
    blocked_online: "s2", blocked_offline: "s2",
    blockers_online: ["s2", "n2"], blockers_offline: ["s2", "n2"],
    start_on_computer: false,
  };
  assert.equal(phoneLessonState(w, "n2", false), "computer");
  assert.equal(phoneLessonState(w, "n2", true), "computer");
  assert.equal(stopState(w, "n2"), "computer");
  // A route stopped offline by a Needs-signal lesson.
  const signal = { ...w, blockers_offline: ["s2", "n2", "q1"] };
  assert.equal(phoneLessonState(signal, "q1", true), "signal");
  // An older server's window, with only the first: as before.
  const old = { ...w, blockers_online: undefined, blockers_offline: undefined };
  assert.equal(phoneLessonState(old, "s2", false), "computer");
  assert.equal(phoneLessonState(old, "n2", false), "locked");
});

// Review of T10: the stored course offline shows every route's stop, and
// Next from a route's last stored lesson goes to the stop only when there
// is just one (the bundle doesn't say which route a lesson is on).
test("offline_course_shows_every_routes_stop", async () => {
  screen({ standalone: true, online: false });
  const w = { online_open: ["s1", "n1"], offline_open: ["s1", "n1"], blocked_online: "s2", blocked_offline: "s2", blockers_online: ["s2"], blockers_offline: ["s2", "n2"], start_on_computer: false };
  const lesson = (key, chapter) => ({ key, title: `T ${key}`, chapter, spec: { type: "answer" }, done: false });
  const bundle = { id: "rt", title: "Routes", window: w, revision_map: { s1: 1, s2: 1, n1: 1, n2: 1 }, lessons: [lesson("s1", "SQL"), lesson("n1", "No SQL")], assets: [] };
  const store = createStore(memoryBackend());
  await store.putCourse(bundle);
  const page = await offlineModuleView({ id: "rt" }, { phoneStore: async () => store });
  assert.ok(rowOf(page, "s2"), "route 1's stop");
  assert.ok(rowOf(page, "n2"), "route 2's stop");
  assert.match(text(rowOf(page, "s2")), /Do this one on your computer/);
  assert.match(text(rowOf(page, "n2")), /Needs signal/);
  assert.equal(nextHref(bundle, bundle.lessons[1]).label, "Back to the course");
  assert.equal(nextHref(bundle, bundle.lessons[0]).label, "Next");
  const one = { ...bundle, window: { ...w, blockers_offline: ["s2"] } };
  assert.match(nextHref(one, one.lessons[1]).href, /s2/);
});
