// Module: its tile, overall progress and each chapter's lessons.

import * as api from "../api.js";
import { h, icon, progressBar, projectBadge, moduleTile, moduleStatus, lessonHref, bestOnComputer, lessonsHere } from "../ui.js";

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
    ),
  );
}

export async function moduleView({ id }, _ctx) {
  const [m, mods] = await Promise.all([api.moduleDetail(id), api.modules()]);
  const index = mods.findIndex((x) => x.id === id);
  const listed = mods[index] || { id, title: m.title };
  const lessons = m.chapters.flatMap((c) => c.lessons);
  const done = lessons.filter((l) => l.done).length;
  // `false` on the server for a module none of whose lessons run here.
  const here = m.runs_here !== false;
  const local = here ? m.local_lessons || 0 : 0;
  const status = here ? moduleStatus(done, lessons.length) : { key: "local", label: "Local app" };

  const page = h(
    "section",
    { class: "page module" },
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
        listed.requires && listed.requires.length ? h("p", { class: "meta" }, `Needs: ${listed.requires.join(", ")}`) : null,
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
  );

  for (const c of m.chapters) {
    const cdone = c.lessons.filter((l) => l.done).length;
    page.append(
      h(
        "section",
        { class: "chapter card" },
        h("div", { class: "chapter-head" }, h("h2", {}, c.title), h("span", { class: "count" }, `${cdone} / ${c.lessons.length}`)),
        h("ol", { class: "lessons" }, c.lessons.map((l) => lessonRow(id, l))),
      ),
    );
  }
  return page;
}
