// Module: its tile, overall progress and each chapter's lessons. For a
// member of a live event playing it (lessons carry `locked`), only the
// event's lessons, with their table's progress: it re-reads them on each
// status poll, so a teammate's pass and the reveal show without a reload.

import * as api from "../api.js";
import { h, icon, progressBar, projectBadge, moduleTile, moduleStatus, lessonHref, bestOnComputer, lessonsHere } from "../ui.js";
import { certificateBanner } from "./certificate.js";

function lessonRow(id, l) {
  return h(
    "li",
    { class: l.done ? "done" : "" },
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
      ...chapters.map((c) => {
        const cdone = c.lessons.filter((l) => l.done).length;
        return h(
          "section",
          { class: "chapter card" },
          h("div", { class: "chapter-head" }, h("h2", {}, c.title), h("span", { class: "count" }, `${cdone} / ${c.lessons.length}`)),
          h("ol", { class: "lessons" }, c.lessons.map((l) => lessonRow(id, l))),
        );
      }),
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
