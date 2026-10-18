// Library: the continue banner, load problems and one card per module.

import * as api from "../api.js";
import { h, icon, progressBar, moduleTile, moduleStatus, moduleHref, lessonHref } from "../ui.js";

function continueBanner(c, mods) {
  const mod = mods.find((m) => m.id === c.module_id);
  const title = mod ? `${mod.title} · ${c.title}` : c.title;
  return h(
    "a",
    { class: "continue", href: lessonHref(c.module_id, c.key) },
    h(
      "span",
      { class: "continue-text" },
      h("span", { class: "eyebrow" }, "Continue where you left off"),
      h("span", { class: "continue-title" }, title),
      h("span", { class: "continue-meta" }, `${c.chapter} · lesson ${c.position} of ${c.of}`),
    ),
    h("span", { class: "button primary", "aria-hidden": "true" }, "Continue", icon("arrow")),
  );
}

function loadProblems(errors) {
  return h(
    "div",
    { class: "banner", role: "status" },
    h("strong", {}, errors.length === 1 ? "1 problem loading modules:" : `${errors.length} problems loading modules:`),
    h("ul", {}, errors.map((e) => h("li", {}, h("code", {}, e)))),
  );
}

function moduleCard(m, index) {
  // `false` on the server for a module whose lessons all run code.
  const here = m.runs_here !== false;
  const status = here ? moduleStatus(m.done, m.total) : { key: "local", label: "Local app" };
  return h(
    "article",
    { class: `card module-card is-${status.key}`, "data-module": m.id },
    h("div", { class: "card-top" }, moduleTile(m, index), h("span", { class: `tag tag-${status.key}` }, status.label)),
    h(
      "div",
      { class: "card-text" },
      // The title link stretches over the whole card (see .module-card in style.css).
      h("h2", {}, h("a", { href: moduleHref(m.id) }, m.title)),
      m.summary ? h("p", { class: "summary" }, m.summary) : null,
    ),
    here
      ? h(
          "div",
          { class: "card-foot" },
          progressBar(m.done, m.total, `${m.title}: ${m.done} of ${m.total} lessons done`),
          h("span", { class: "count" }, `${m.done} / ${m.total}`),
        )
      : h("div", { class: "card-foot" }, h("span", { class: "muted" }, "Do this in the local app")),
  );
}

/** Modules that failed to load (admin only): a 403 means none to show. */
async function loadErrors() {
  try {
    return await api.loadErrors();
  } catch (e) {
    if (e.status === 403) return [];
    throw e;
  }
}

export async function libraryView(_params, ctx) {
  const [mods, errors] = await Promise.all([api.modules(), ctx.admin ? loadErrors() : []]);
  const page = h("section", { class: "page library" });

  if (ctx.summary && ctx.summary.continue) page.append(continueBanner(ctx.summary.continue, mods));
  page.append(h("div", { class: "page-head" }, h("h1", {}, "Library")));
  if (errors.length) page.append(loadProblems(errors));

  if (!mods.length) {
    page.append(h("p", { class: "muted" }, "No modules installed yet."));
    return page;
  }
  page.append(h("div", { class: "cards" }, mods.map((m, i) => moduleCard(m, i))));
  return page;
}
