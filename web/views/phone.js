// The phone app's own screens (Plan 17 Task 10; PWA design sections 3.3,
// 3.5 to 3.7): a lesson checked and saved on the phone, the calm card for a
// lesson the phone can't do now, and Sync my courses with its report.
//
// A lesson the phone checks itself comes from its stored bundle (web/offline/
// store.js). Every Check writes a new change, with a fresh change_id, and
// the screen shows the verdict only once the write has resolved: a failed
// write shows SAVE_FAILED and no pass (review focus 1). The change goes to
// the server with the next sync (web/offline/sync.js).

import { h, icon, lessonHref, moduleHref } from "../ui.js";
import { linkAction } from "../links.js";
import { checkOffline } from "../offline/check.js";
import { givenTooBig, waitingText, reportText } from "../offline/sync.js";

/** Shown in place of a verdict when the phone couldn't store the answer. */
export const SAVE_FAILED = "Couldn't save this answer on the phone. Try again.";
/** An answer over the server's limit for one change (sync.js MAX_GIVEN_BYTES). */
export const TOO_LONG = "That answer is too long for the phone. Shorten it and check again.";

/** A new id for one change: unique per Check, so the server records each once. */
export function newChangeId(c = globalThis.crypto) {
  if (c && typeof c.randomUUID === "function") return c.randomUUID();
  const bytes = new Uint8Array(16);
  if (c && typeof c.getRandomValues === "function") c.getRandomValues(bytes);
  else for (let i = 0; i < bytes.length; i++) bytes[i] = Math.floor(Math.random() * 256);
  return `p-${Date.now().toString(36)}-${[...bytes].map((b) => b.toString(16).padStart(2, "0")).join("")}`;
}

/** Answers still on this phone: waiting to go, and refused ones (still kept). */
export async function phoneWaiting(store) {
  return (await store.pendingChanges()).length + (await store.refused()).length;
}

/** Lesson keys of `moduleId` passed on this phone and not yet confirmed by
 * the server (their change is still stored, waiting or refused). */
export async function phonePassed(store, moduleId) {
  const stored = [...(await store.pendingChanges()), ...(await store.refused()).map((r) => r.change)];
  return new Set(stored.filter((c) => c.module_id === moduleId && c.phone_passed).map((c) => c.lesson_key));
}

/** Server-rendered lesson HTML into `el`, as the lesson page shows it:
 * only web and mail links, and only the module's own images. */
export function lessonHtml(el, html) {
  el.innerHTML = html || "";
  if (typeof el.querySelectorAll !== "function") return el;
  for (const a of el.querySelectorAll("a[href]")) {
    if (linkAction(a.getAttribute("href"), location.href) === "keep") a.setAttribute("rel", "noopener noreferrer");
    else a.removeAttribute("href");
  }
  for (const img of el.querySelectorAll("img")) {
    if (!(img.getAttribute("src") || "").startsWith("/module-assets/")) img.replaceWith(document.createTextNode(img.alt));
  }
  const h1 = el.querySelector("h1");
  if (h1) h1.remove();
  return el;
}

/**
 * Why the phone stops at `key` (by default the window's `blocked_offline`,
 * the first lesson it can't do with no signal): "computer" when it is also
 * the lesson that stops it with signal, else "signal". Null for no stop.
 * A guess from the window, which names lessons, not their reasons.
 */
export function stopState(w, key = w && w.blocked_offline) {
  if (!w || !key) return null;
  return blockers(w, "online").includes(key) ? "computer" : "signal";
}

/**
 * The lessons that stop the phone, one per route at most: `kind` "online"
 * (Computer lessons) or "offline". A server from 0.20 lists every route's
 * (`blockers_*`, backlog T10); an older one names only the first
 * (`blocked_*`).
 */
export function blockers(w, kind) {
  if (!w) return [];
  const list = w[`blockers_${kind}`];
  if (Array.isArray(list)) return list;
  const one = w[`blocked_${kind}`];
  return one ? [one] : [];
}

const AWAY = {
  computer: { icon: "laptop", title: "Do this one on your computer", text: "When it's done on your computer, the next lessons open here." },
  signal: { icon: "cloud", title: "Needs signal", text: "This lesson is checked on the server. It opens as soon as you're back online; nothing you've done is lost." },
  locked: { icon: "lock", title: "Not open on this phone yet", text: "It opens here once the lessons before it are done." },
};

/** The calm card for a lesson the phone can't do now (`state`: "computer",
 * "signal" or "locked"), with its text when there is any. No Check. */
export function phoneAwayPage({ moduleId, moduleTitle, title, chapter = null, html = null, state }) {
  const copy = AWAY[state] || AWAY.locked;
  return h(
    "section",
    { class: "page phone-lesson phone-away-page" },
    phoneCrumbs(moduleId, moduleTitle),
    h("div", { class: "phone-lesson-text" }, chapter ? h("p", { class: "phone-lesson-meta" }, chapter) : null, title ? h("h1", {}, title) : null),
    h(
      "div",
      { class: "phone-away", role: "note" },
      h("span", { class: "phone-away-badge", "aria-hidden": "true" }, icon(copy.icon, 22)),
      h("h2", {}, copy.title),
      h("p", {}, copy.text),
    ),
    html ? lessonHtml(h("div", { class: "lesson-body phone-lesson-text" }), html) : null,
    h("div", { class: "phone-actions" }, h("a", { class: "button wide", href: moduleHref(moduleId) }, "Back to the course")),
  );
}

/** The course link, and "Offline" while there's no signal. */
function phoneCrumbs(moduleId, moduleTitle) {
  const offline = globalThis.navigator && globalThis.navigator.onLine === false;
  return h(
    "div",
    { class: "phone-crumbs" },
    h("a", { class: "crumbs", href: moduleHref(moduleId) }, moduleTitle || moduleId),
    offline ? offlineChip() : null,
  );
}

/** The calm "Offline" chip. */
export function offlineChip() {
  return h("span", { class: "phone-chip phone-offline-chip" }, icon("cloud", 14), "Offline");
}

const letter = (i) => String.fromCharCode(97 + i);

/** The work area for `spec`: inputs, and `read()` for what was given (a
 * string for `answer` and `criteria`, one per box or question otherwise). */
function phoneWork(spec, key) {
  if (spec.type === "choice") {
    const groups = spec.items.map((item, n) => {
      const multi = item.options.filter((o) => o.correct).length > 1;
      const inputs = item.options.map((o, i) =>
        h("input", { type: multi ? "checkbox" : "radio", name: `phone-${key}-q${n}`, value: letter(i), class: "phone-option-input" }),
      );
      const texts = item.options.map((o) => {
        const textEl = h("span", { class: "phone-option-text" });
        lessonHtml(textEl, o.text_html || "");
        if (!o.text_html) textEl.textContent = o.text;
        return textEl;
      });
      const rows = item.options.map((o, i) => h("label", { class: "phone-option" }, inputs[i], texts[i]));
      const question = h("div", { class: "phone-question" });
      if (item.question_html) lessonHtml(question, item.question_html);
      else question.textContent = item.label;
      return {
        el: h("fieldset", { class: "phone-choice" }, question, h("p", { class: "meta" }, multi ? "Choose all that apply" : "Choose one"), ...rows),
        read: () => inputs.filter((x) => x.checked).map((x) => x.value).join(","),
        texts,
      };
    });
    return { el: h("div", { class: "phone-work-items" }, groups.map((g) => g.el)), read: () => groups.map((g) => g.read()), first: () => null, texts: groups.map((g) => g.texts) };
  }
  if (spec.type === "answers") {
    const inputs = spec.items.map((item, n) =>
      h("input", { id: `phone-${key}-a${n}`, class: "phone-answer", autocomplete: "off", autocapitalize: "none", spellcheck: "false" }),
    );
    const rows = spec.items.map((item, n) =>
      h("div", { class: "phone-box" }, h("label", { for: `phone-${key}-a${n}` }, item.label, item.optional ? h("span", { class: "meta" }, " (stretch)") : null), inputs[n]),
    );
    return { el: h("div", { class: "phone-work-items" }, rows), read: () => inputs.map((x) => x.value), first: () => inputs[0] };
  }
  const input = h("input", { id: `phone-${key}-answer`, class: "phone-answer", autocomplete: "off", autocapitalize: "none", spellcheck: "false" });
  return {
    el: h("div", { class: "phone-box" }, h("label", { for: `phone-${key}-answer` }, "Your answer"), input),
    read: () => input.value,
    first: () => input,
  };
}

/** What Show answer reveals: the lesson's solution, as the learner would give it. */
function solutionNodes(spec, solution) {
  if (!solution || !solution.length) return [h("p", {}, "This lesson has no answer to show.")];
  if (spec.type === "choice") {
    return spec.items.map((item, n) => {
      const picks = String(solution[n] || "").split(",").map((s) => s.trim()).filter(Boolean);
      const shown = picks.map((p) => {
        const o = item.options[p.charCodeAt(0) - 97];
        const el = h("span", { class: "phone-solution-option" });
        if (o && o.text_html) lessonHtml(el, o.text_html);
        else el.textContent = o ? o.text : p;
        return el;
      });
      return h("div", {}, spec.items.length > 1 ? h("strong", {}, `${item.label}: `) : null, ...shown);
    });
  }
  if (spec.type === "answers") return spec.items.map((item, n) => h("p", {}, h("strong", {}, `${item.label}: `), h("code", {}, solution[n] ?? "")));
  return [h("p", {}, h("code", {}, solution[0]))];
}

const blank = (given) => (Array.isArray(given) ? given : [given]).every((g) => String(g ?? "").trim() === "");

/** The next lesson after `lesson` on this phone: the next stored one, else
 * the lesson that stops the phone (its calm card) when there is just one,
 * else the course, which lists every route's stop (backlog T10: the bundle
 * doesn't say which route a stored lesson is on). */
export function nextHref(bundle, lesson) {
  const list = bundle.lessons || [];
  const i = list.findIndex((l) => l.key === lesson.key);
  const next = i >= 0 ? list[i + 1] : undefined;
  if (next) return { href: lessonHref(bundle.id, next.key), label: "Next" };
  const stops = blockers(bundle.window, "offline").filter((k) => k !== lesson.key);
  if (stops.length === 1) return { href: lessonHref(bundle.id, stops[0]), label: "Next" };
  return { href: moduleHref(bundle.id), label: "Back to the course" };
}

/**
 * One stored lesson, checked on the phone. `passed`: already passed (on the
 * server by the last sync, or on this phone since). `waiting`: answers on
 * the phone now. `sync()` (if given) is asked to send after a Check with
 * signal. `now()` is milliseconds.
 */
export function phoneLessonPage({ bundle, lesson, passed, store, waiting = 0, sync = null, now = Date.now }) {
  const spec = lesson.spec;
  const body = lessonHtml(h("div", { class: "lesson-body" }), lesson.html);
  const verdict = h("div", { class: "phone-verdict", role: "status", "aria-live": "polite" });
  const saved = h("span", { class: "phone-saved" });
  const next = nextHref(bundle, lesson);
  const nextLink = h("a", { class: "button primary big phone-next", href: next.href }, next.label, icon("arrow"));
  const showPassed = (on) => {
    nextLink.hidden = !on;
  };
  const savedNote = (n) => {
    saved.replaceChildren(icon("check", 14), h("span", { class: "note" }, "Saved on this phone", n ? h("br") : null, waitingText(n)));
  };

  // Hint and Show answer: both work with no signal.
  const hintText = h("div", { class: "phone-hint-text" });
  hintText.hidden = true;
  let hintBtn = null;
  if (lesson.hint_html) {
    hintBtn = h("button", { type: "button", class: "outline phone-hint", "aria-expanded": "false", onclick: () => {
      if (hintText.hidden) lessonHtml(hintText, lesson.hint_html);
      hintText.hidden = !hintText.hidden;
      hintBtn.setAttribute("aria-expanded", String(!hintText.hidden));
    } }, icon("bulb"), "Hint");
  }
  const solution = h("div", { class: "phone-solution solution" });
  solution.hidden = true;
  const showAnswer = h("button", { type: "button", class: "outline show-answer", onclick: () => {
    solution.replaceChildren(h("p", { class: "eyebrow" }, "Answer"), ...solutionNodes(spec, lesson.solution));
    solution.hidden = false;
    showAnswer.hidden = true;
  } }, "Show answer");
  showAnswer.hidden = true;

  if (!spec) {
    // Kept for review (passed on a computer): the text only.
    return h(
      "section",
      { class: "page phone-lesson" },
      phoneCrumbs(bundle.id, bundle.title),
      h("div", { class: "phone-lesson-text" }, h("p", { class: "phone-lesson-meta" }, lesson.chapter), h("h1", {}, lesson.title), body),
      h("p", { class: "meta phone-done-note" }, icon("check", 14), " Done"),
      h("div", { class: "phone-actions" }, h("span", { class: "sp" }), nextLink),
    );
  }

  const work = phoneWork(spec, lesson.key);
  const whyShown = new Set();
  let busy = false;
  const check = h("button", { type: "button", class: "primary big phone-check", onclick: () => runCheck() }, "Check");

  async function runCheck() {
    if (busy) return;
    const given = work.read();
    verdict.replaceChildren();
    if (givenTooBig(given)) {
      verdict.replaceChildren(h("p", { class: "phone-calm-msg" }, TOO_LONG));
      return;
    }
    const out = checkOffline(spec, given);
    // Nothing given: say so, as the server would, and store nothing. Never
    // a pass here (every goal optional checks as passed, but nothing was
    // stored), so the usual blank prompt stands in when there's no failure.
    if (blank(given)) {
      const failures = out.failures && out.failures.length ? out.failures : [spec.type === "choice" ? "pick an answer first" : "type an answer first"];
      showVerdict({ ...out, passed: false, failures });
      return;
    }
    busy = true;
    check.disabled = true;
    const change = {
      change_id: newChangeId(),
      module_id: bundle.id,
      module_version: bundle.version,
      lesson_key: lesson.key,
      revision: lesson.revision,
      given,
      phone_passed: !!out.passed,
      at: Math.floor(now() / 1000),
    };
    try {
      await store.saveChange(change);
    } catch (e) {
      console.error("The answer couldn't be stored on the phone:", e);
      verdict.replaceChildren(h("p", { class: "phone-verdict-no", role: "alert" }, SAVE_FAILED));
      busy = false;
      check.disabled = false;
      return;
    }
    let n = 1;
    try {
      n = await phoneWaiting(store);
    } catch {
      // The count is a courtesy; the answer is stored.
    }
    savedNote(n);
    showVerdict(out);
    busy = false;
    check.disabled = false;
    if (sync && globalThis.navigator && globalThis.navigator.onLine !== false) sync();
  }

  function showVerdict(out) {
    if (out.passed) {
      // A choice's `why` text, under the option it explains (shown once).
      if (spec.type === "choice") {
        for (const [n, goal] of (out.criteria || []).entries()) {
          for (const w of goal.why || []) {
            const i = w.letter.charCodeAt(0) - 97;
            const o = spec.items[n].options[i];
            const text = work.texts[n] && work.texts[n][i];
            if (!text || whyShown.has(text)) continue;
            whyShown.add(text);
            const el = h("span", { class: "phone-why" });
            if (o && o.why_html) lessonHtml(el, o.why_html);
            else el.textContent = w.why;
            text.append(el);
          }
        }
      }
      verdict.replaceChildren(h("div", { class: "phone-pass" }, h("span", { class: "pass-tick" }, icon("check", 22)), h("span", { class: "pass-word" }, "Passed")));
      check.hidden = true;
      showPassed(true);
      return;
    }
    verdict.replaceChildren(
      h("div", { class: "phone-verdict-no" }, h("strong", {}, "Not yet. "), ...(out.failures || []).map((f) => h("span", { class: "phone-failure" }, `${f.charAt(0).toUpperCase()}${f.slice(1)}${/[.!?]$/.test(f) ? "" : "."} `))),
    );
    if (lesson.solution && lesson.solution.length && solution.hidden) showAnswer.hidden = false;
  }

  if (waiting && passed) savedNote(waiting);
  showPassed(!!passed);
  return h(
    "section",
    { class: "page phone-lesson", "data-lesson": lesson.key },
    phoneCrumbs(bundle.id, bundle.title),
    h("div", { class: "phone-lesson-text" }, h("p", { class: "phone-lesson-meta" }, lesson.chapter), h("h1", {}, lesson.title), passed ? h("p", { class: "meta phone-done-note" }, icon("check", 14), " Passed") : null, body),
    h("div", { class: "phone-work" }, work.el, verdict, h("div", { class: "phone-help" }, showAnswer), solution, hintText),
    h("div", { class: "phone-actions" }, hintBtn, saved, h("span", { class: "sp" }), check, nextLink),
  );
}

/**
 * The lesson from this phone's storage, or null when the phone has no
 * copy of its course. `ctx.phoneStore()` resolves the store (null outside
 * the installed app). With `needSpec` (online), only a lesson the phone
 * checks itself is shown here; offline, a lesson not stored shows the calm
 * card its place in the phone window calls for.
 */
export async function phoneLessonView({ id, key }, ctx, { needSpec = false } = {}) {
  const store = ctx.phoneStore ? await ctx.phoneStore() : null;
  if (!store) return null;
  const bundle = await store.course(id);
  if (!bundle) return null;
  const lesson = (bundle.lessons || []).find((l) => l.key === key);
  if (needSpec && !(lesson && lesson.spec)) return null;
  if (!lesson) {
    const w = bundle.window || {};
    const state = blockers(w, "offline").includes(key) ? stopState(w, key) : "locked";
    return phoneAwayPage({ moduleId: id, moduleTitle: bundle.title, title: null, state });
  }
  const passed = lesson.done || (await phonePassed(store, id)).has(key);
  const waiting = await phoneWaiting(store);
  return phoneLessonPage({ bundle, lesson, passed, store, waiting, sync: ctx.syncCourses ? () => ctx.syncCourses() : null });
}

/** The sign-in page's line for answers a sync left on the phone when the
 * session ended: they're that person's, so they go only once the same
 * person (`name`, if known) signs in here again, never for someone else. */
export function keptAtSignInText(n, name = null) {
  if (!n) return null;
  const who = name ? name : "the same person";
  return `${waitingText(n)}, kept on this phone. They go to the server once ${who} signs in here again.`;
}

/**
 * What a 401 from any request does in the server role (api.js's
 * unauthorised handler; a sync's 401 reaches it before the sync sees the
 * error). In the installed app (`phone()`), the answers on this phone
 * (pending plus refused, in `store()`) are counted first and, if any,
 * `keep({n, name})` hands them to the sign-in page (keptAtSignInText);
 * then `signedOut()`. Anywhere else it signs out at once, as before.
 * Calls made while one is counting share it, so it signs out once.
 * Returns a promise for the run, settled once signed out.
 */
export function sessionEnded({ phone, store, me, keep, signedOut }) {
  let running = null;
  return () => {
    if (running) return running;
    if (!phone()) {
      signedOut();
      return Promise.resolve();
    }
    const who = me();
    const name = (who && (who.display_name || who.username)) || null;
    running = (async () => {
      try {
        const s = await store();
        const n = s ? await phoneWaiting(s) : 0;
        if (n) keep({ n, name });
      } catch (e) {
        console.error("Couldn't count the answers waiting on this phone:", e);
      }
      signedOut();
    })().finally(() => {
      running = null;
    });
    return running;
  };
}

/** "Sync my courses": runs `ctx.syncCourses({manual: true})` and shows the
 * report. `onDone()` runs when the report is closed (to draw the page again). */
export function syncButton(ctx, onDone = () => {}) {
  const offline = globalThis.navigator && globalThis.navigator.onLine === false;
  const btn = h("button", { type: "button", class: "small phone-sync", disabled: offline, onclick: async () => {
    btn.disabled = true;
    label.textContent = "Syncing…";
    let result = null;
    try {
      result = await ctx.syncCourses({ manual: true });
    } finally {
      btn.disabled = false;
      label.textContent = "Sync my courses";
    }
    // Signed out meanwhile (a 401): the sign-in page has taken over.
    if (!result || result.signIn) return;
    showSyncReport(result, onDone);
  } }, icon("sync"));
  const label = h("span", {}, "Sync my courses");
  btn.append(label);
  return btn;
}

/** The report's content: the spec's line, what's still waiting, and any problems. */
export function syncReportBody(result) {
  return [
    h("p", { class: "eyebrow" }, "Sync my courses"),
    h("p", { class: "phone-report" }, reportText(result)),
    result.waiting ? h("p", { class: "meta" }, `${waitingText(result.waiting)}.`) : null,
    result.problems && result.problems.length ? h("ul", { class: "phone-problems" }, result.problems.map((p) => h("li", {}, p))) : null,
  ];
}

function showSyncReport(result, onDone) {
  const done = h("button", { type: "button", class: "primary big" }, "Done");
  const sheet = h("dialog", { class: "sheet phone-sync-sheet", "aria-label": "Sync my courses" }, h("span", { class: "grab", "aria-hidden": "true" }), ...syncReportBody(result).filter(Boolean), done);
  done.addEventListener("click", () => sheet.close());
  sheet.addEventListener("close", () => {
    sheet.remove();
    onDone();
  });
  document.body.append(sheet);
  sheet.showModal();
}
