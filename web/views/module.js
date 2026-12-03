// Module: its tile, overall progress and each chapter's lessons. For a
// member of a live event playing it (lessons carry `locked`), only the
// event's lessons, with their table's progress: it re-reads them on each
// status poll, so a teammate's pass and the reveal show without a reload.
//
// On a phone (the installed app, or a narrow window: offline/install.js
// onPhone) the course is open up to the next lesson the phone can't do
// (PWA design section 3.3, the module's `phone` window): that lesson says
// where to do it, and the ones after it are locked. With no signal, the
// installed app draws the course from the phone's storage instead
// (offlineModuleView). A laptop sees the page as before.

import * as api from "../api.js";
import { h, icon, progressBar, projectBadge, moduleTile, moduleStatus, lessonHref, bestOnComputer, lessonsHere } from "../ui.js";
import { certificateBanner } from "./certificate.js";
import { phoneRules } from "../offline/install.js";
import { phonePassed, offlineChip, stopState, blockers } from "./phone.js";

/**
 * Where lesson `key` stands on the phone, from the module's phone window:
 * "open"; "computer" (the next lesson the phone can't do: Do this one on
 * your computer); "signal" (offline, the next lesson that needs the
 * server: Needs signal); or "locked" (after one of those).
 */
export function phoneLessonState(w, key, offline) {
  if (offline) {
    if ((w.offline_open || []).includes(key)) return "open";
    if (blockers(w, "offline").includes(key)) return stopState(w, key);
    return "locked";
  }
  if ((w.online_open || []).includes(key)) return "open";
  if (blockers(w, "online").includes(key)) return "computer";
  return "locked";
}

/** The phone rules for module `m` (`{window, offline}`), or null where they
 * don't apply: not the server role on a phone (`me`: /api/me; phoneRules),
 * or no window (an event, or someone else's view). */
export function phoneState(m, offline, me) {
  return m && m.phone && phoneRules(me) ? { window: m.phone, offline } : null;
}

/** What the phone says about a lesson it can't do now. */
export const AWAY_LINE = { computer: "Do this one on your computer", signal: "Needs signal" };

function awayRow(id, l, state) {
  return h(
    "li",
    { class: `phone-away-li${l.done ? " done" : ""}`, "data-lesson": l.key },
    h(
      "a",
      { href: lessonHref(id, l.key) },
      h("span", { class: "tick" }, icon(state === "signal" ? "cloud" : "laptop")),
      h("span", { class: "lesson-title" }, l.title, h("small", {}, AWAY_LINE[state])),
    ),
  );
}

function lockedRow(l) {
  return h(
    "li",
    { class: "phone-locked", "data-lesson": l.key },
    h(
      "span",
      { class: "phone-lesson-locked" },
      h("span", { class: "tick" }, icon("lock")),
      h("span", { class: "visually-hidden" }, "Locked on this phone: "),
      h("span", { class: "lesson-title" }, l.title),
    ),
  );
}

function lessonRow(id, l) {
  return h(
    "li",
    { class: l.done ? "done" : "", "data-lesson": l.key },
    h(
      "a",
      { href: lessonHref(id, l.key) },
      h("span", { class: "tick" }, icon(l.done ? "check" : "circle")),
      h("span", { class: "visually-hidden" }, l.done ? "Done: " : "Not done: "),
      h("span", { class: "lesson-title" }, l.title),
      l.project ? projectBadge() : null,
      l.runs_here === false ? h("span", { class: "tag tag-local" }, "Local app") : null,
      l.locked ? h("span", { class: "tag tag-locked" }, "Not open yet") : null,
    ),
  );
}

/**
 * One chapter's card. `phone` (phoneState) applies the phone window: a
 * lesson the phone can't do says where to do it, the ones after it are
 * locked (not links), and the count says how many are open here. Without
 * it (a laptop) the card is as it always was.
 */
export function chapterCard(id, c, phone = null) {
  const states = c.lessons.map((l) => (phone ? phoneLessonState(phone.window, l.key, phone.offline) : "open"));
  const open = states.filter((s) => s === "open").length;
  const cdone = c.lessons.filter((l) => l.done).length;
  const count = open < c.lessons.length ? `${open} of ${c.lessons.length} here` : `${cdone} / ${c.lessons.length}`;
  return h(
    "section",
    { class: "chapter card" },
    h("div", { class: "chapter-head" }, h("h2", {}, c.title), h("span", { class: "count" }, count)),
    h(
      "ol",
      { class: "lessons" },
      c.lessons.map((l, i) => (states[i] === "open" ? lessonRow(id, l) : states[i] === "locked" ? lockedRow(l) : awayRow(id, l, states[i]))),
    ),
  );
}

/**
 * The course from this phone's storage (the installed app with no
 * signal): the lessons stored for it, by chapter, then the lesson that
 * stops the phone. Null when the phone has no copy of it.
 */
export async function offlineModuleView({ id }, ctx) {
  const store = ctx.phoneStore ? await ctx.phoneStore() : null;
  const bundle = store ? await store.course(id) : null;
  if (!bundle) return null;
  const passed = await phonePassed(store, id);
  const lessons = (bundle.lessons || []).map((l) => ({ key: l.key, title: l.title, chapter: l.chapter, done: l.done || passed.has(l.key) }));
  const chapters = [];
  for (const l of lessons) {
    const last = chapters[chapters.length - 1];
    if (last && last.title === l.chapter) last.lessons.push(l);
    else chapters.push({ title: l.chapter, lessons: [l] });
  }
  const total = Object.keys(bundle.revision_map || {}).length || lessons.length;
  const done = lessons.filter((l) => l.done).length;
  const w = bundle.window || {};
  // Every route's stop (backlog T10), each with its calm card.
  const stops = blockers(w, "offline");
  const status = moduleStatus(done, total);
  return h(
    "section",
    { class: "page module phone-module" },
    h("div", { class: "phone-crumbs" }, h("a", { class: "crumbs", href: "#/" }, "Library"), offlineChip()),
    h(
      "div",
      { class: "module-head" },
      moduleTile(bundle, 0, "large"),
      h(
        "div",
        { class: "module-head-text" },
        h("h1", {}, bundle.title),
        h(
          "div",
          { class: "card-foot" },
          h("span", { class: `tag tag-${status.key}` }, status.label),
          progressBar(done, total, `${bundle.title}: ${done} of ${total} lessons done`),
          h("span", { class: "count" }, `${done} / ${total}`),
        ),
      ),
    ),
    ...chapters.map((c) =>
      h(
        "section",
        { class: "chapter card" },
        h("div", { class: "chapter-head" }, h("h2", {}, c.title), h("span", { class: "count" }, `${c.lessons.filter((l) => l.done).length} / ${c.lessons.length} on this phone`)),
        h("ol", { class: "lessons" }, c.lessons.map((l) => lessonRow(id, l))),
      ),
    ),
    stops.length
      ? h(
          "section",
          { class: "chapter card" },
          h(
            "ol",
            { class: "lessons" },
            stops.map((key, n) => awayRow(id, { key, title: n === 0 ? "The next lesson" : "The next lesson on another route", done: false }, stopState(w, key))),
          ),
        )
      : null,
  );
}

/** The order a member sees an event's chapters in: the case brief (the
 * lessons the play builds on, from another chapter) first, under its own
 * heading, then the play, then what opens at the end. Without `part` (not
 * an event) the chapters are returned as they are. */
export function eventChapters(chapters) {
  if (!chapters.some((c) => c.part)) return chapters;
  const order = { brief: 0, play: 1, gated: 2 };
  return [...chapters]
    .sort((a, b) => (order[a.part] ?? 1) - (order[b.part] ?? 1))
    .map((c) => (c.part === "brief" ? { ...c, title: "Case brief" } : c));
}

export async function moduleView({ id }, ctx) {
  const [m, mods] = await Promise.all([api.moduleDetail(id), api.modules()]);
  const index = mods.findIndex((x) => x.id === id);
  const listed = mods[index] || { id, title: m.title };
  const page = h("section", { class: "page module" });
  let shown = null;

  function draw(m) {
    const key = JSON.stringify(m);
    if (key === shown) return;
    shown = key;
    // In an event: its lessons only (play, brief and what opens at the
    // end), counted as the event's, with no "local app" line.
    const inEvent = m.chapters.some((c) => c.part);
    const chapters = eventChapters(m.chapters);
    const lessons = chapters.flatMap((c) => c.lessons);
    const done = lessons.filter((l) => l.done).length;
    // `false` on the server for a module none of whose lessons run here.
    const here = m.runs_here !== false || inEvent;
    const local = here && !inEvent ? m.local_lessons || 0 : 0;
    const status = here ? moduleStatus(done, lessons.length) : { key: "local", label: "Local app" };
    const phone = phoneState(m, false, ctx.me);
    page.replaceChildren(
      h("p", { class: "crumbs" }, h("a", { href: "#/" }, "Library"), " › ", m.title),
      h(
        "div",
        { class: "module-head" },
        moduleTile(listed, index, "large"),
        h(
          "div",
          { class: "module-head-text" },
          h("h1", {}, m.title),
          listed.summary ? h("p", { class: "summary" }, listed.summary) : null,
          inEvent ? h("p", { class: "meta" }, `${lessons.length} lessons in this event`) : null,
          local ? h("p", { class: "meta where" }, bestOnComputer(), " ", lessonsHere(lessons.length - local, lessons.length)) : null,
          h(
            "div",
            { class: "card-foot" },
            h("span", { class: `tag tag-${status.key}` }, status.label),
            progressBar(done, lessons.length, `${m.title}: ${done} of ${lessons.length} lessons done`),
            h("span", { class: "count" }, `${done} / ${lessons.length}`),
          ),
        ),
      ),
      // Earned its certificate (never in an event: the server sends none).
      ...[certificateBanner(id, m.certificate)].filter(Boolean),
      ...chapters.map((c) => chapterCard(id, c, phone)),
    );
  }
  draw(m);

  // A member's view of the event's module follows each status poll.
  const member = m.chapters.some((c) => c.lessons.some((l) => "locked" in l));
  if (member && ctx.onEventStatus) {
    let asking = false;
    ctx.onEventStatus((_s, err) => {
      if (err || asking) return;
      asking = true;
      api
        .moduleDetail(id)
        .then((fresh) => ctx.live() && draw(fresh))
        .catch(() => {}) // keep what is shown; the next poll asks again
        .finally(() => (asking = false));
    });
  }
  return page;
}
