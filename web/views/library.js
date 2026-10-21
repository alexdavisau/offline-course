// Library: the continue banner, load problems and one card per module.
// In the local app, a paired profile also sees the server's modules it
// hasn't downloaded (each with a Download button), and the offline banner
// (views/offline.js) while the server can't be reached. On the server, a
// member's event shows at the top: the way back to a live one, or a closed
// one's final leaderboard (Plan 2d Task 9), then "Assigned to you" (Plan
// 2e) with due-soon and overdue labels worked out against the viewer's own
// date. In the local app, a newer server version of a module already here
// reads as an update to that card, not as a second card.

import * as api from "../api.js";
import { h, icon, progressBar, moduleTile, moduleStatus, moduleHref, lessonHref, bestOnComputer, lessonsHere } from "../ui.js";
import { offlineBanner } from "./offline.js";
import { liveEvent, eventHome, memberLeaderboardHref } from "./event_bar.js";
import { dueLabel, localToday, isFinished, statusTag, missingText } from "./reminders.js";

/** Compares `MAJOR.MINOR.PATCH` versions. */
function newer(a, b) {
  const p = (v) => String(v || "").split(".").map((x) => Number(x) || 0);
  const [x, y] = [p(a), p(b)];
  for (let i = 0; i < 3; i++) if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0);
  return false;
}

/**
 * The library's lists (local app, paired): modules here, the server's
 * modules not here, and, by id, the newer server version of a module that
 * is here (an update to that card). A server version no newer than the
 * one here is left out.
 */
export function splitOffers(list) {
  const local = list.filter((m) => !m.remote);
  const here = new Map(local.map((m) => [m.id, m]));
  const remote = [];
  const updates = new Map();
  for (const m of list.filter((x) => x.remote)) {
    const mine = here.get(m.id);
    if (!mine) remote.push(m);
    else if (newer(m.version, mine.version) && (!updates.has(m.id) || newer(m.version, updates.get(m.id).version))) updates.set(m.id, m);
  }
  return { local, remote, updates };
}

/** "Assigned to you": each assignment with its due label and progress. */
export function assignedSection(items, today = localToday()) {
  if (!items || !items.length) return null;
  return h(
    "section",
    { class: "assigned", "aria-labelledby": "assigned-title" },
    h("h2", { id: "assigned-title" }, "Assigned to you"),
    h(
      "ul",
      { class: "assigned-list" },
      ...items.map((a) => {
        const due = dueLabel(a.due_on, today, isFinished(a));
        return h(
          "li",
          { class: `assigned-card${due.kind ? ` due-${due.kind}` : ""}`, "data-assignment": a.id },
          h("div", { class: "event-card-head" }, h("h3", {}, h("a", { href: moduleHref(a.course) }, a.title)), statusTag(a.status)),
          h("p", { class: "meta" }, `${a.done} of ${a.total} lessons${a.chapters ? ` in ${a.chapters.length === 1 ? "one chapter" : `${a.chapters.length} chapters`}` : ""}${a.assigned_by ? ` · from ${a.assigned_by}` : ""}`),
          due.text ? h("p", { class: `due-label due-${due.kind}` }, due.text) : null,
          a.status === "chapters_missing" ? h("p", { class: "meta missing-note" }, missingText(a.missing_chapters)) : null,
          progressBar(a.done, a.total, `${a.title}: ${a.done} of ${a.total} lessons done`),
        );
      }),
    ),
  );
}

/** The member's event, as the library shows it: null for none. */
function eventBanner(status, problem) {
  if (problem) return h("div", { class: "banner event-banner", role: "status" }, problem);
  const ev = status && status.event;
  if (!ev) return null;
  if (liveEvent(status)) {
    return h(
      "div",
      { class: "event-banner live", role: "status" },
      h("span", { class: "event-banner-text" }, h("span", { class: "eyebrow" }, "Your event"), h("strong", {}, ev.title), status.team ? h("span", { class: "meta" }, status.team.name) : null),
      h("a", { class: "button primary", href: eventHome(status) }, "Go to the event", icon("arrow")),
    );
  }
  // Closed in the last week: its final board, or that it ended early.
  return h(
    "div",
    { class: "event-banner closed", role: "status" },
    h("span", { class: "event-banner-text" }, h("span", { class: "eyebrow" }, "Event finished"), h("strong", {}, ev.title), status.notice ? h("span", { class: "meta" }, status.notice) : null),
    status.leaderboard_visible ? h("a", { class: "button", href: memberLeaderboardHref(ev.id) }, "Final leaderboard") : null,
  );
}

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

function moduleCard(m, index, inEvent = false, update = null, onInstalled = null) {
  // `false` on the server for a module none of whose lessons run here.
  // A member's event module counts the event's lessons, which all play here.
  const here = m.runs_here !== false || inEvent;
  // On the server, a module some of whose lessons run here says how many.
  const local = here && !inEvent ? m.local_lessons || 0 : 0;
  const status = here ? moduleStatus(m.done, m.total) : { key: "local", label: "Local app" };
  return h(
    "article",
    { class: `card module-card is-${status.key}`, "data-module": m.id },
    h(
      "div",
      { class: "card-top" },
      moduleTile(m, index),
      h(
        "span",
        { class: "card-tags" },
        h("span", { class: `tag tag-${status.key}` }, status.label),
        local ? bestOnComputer() : null,
      ),
    ),
    h(
      "div",
      { class: "card-text" },
      // The title link stretches over the whole card (see .module-card in style.css).
      h("h2", {}, h("a", { href: moduleHref(m.id) }, m.title)),
      m.summary ? h("p", { class: "summary" }, m.summary) : null,
      local ? h("p", { class: "meta where" }, lessonsHere(m.total - local, m.total)) : null,
    ),
    here
      ? h(
          "div",
          { class: "card-foot" },
          progressBar(m.done, m.total, `${m.title}: ${m.done} of ${m.total} lessons done`),
          h("span", { class: "count" }, `${m.done} / ${m.total}`),
        )
      : h("div", { class: "card-foot" }, h("span", { class: "muted" }, "Do this in the local app")),
    update ? updateOffer(m, update, onInstalled) : null,
  );
}

/** A newer version of a module here, on the paired server (local app). */
function updateOffer(m, update, onInstalled) {
  const msg = h("p", { class: "error", role: "alert", hidden: true });
  const button = downloadButton(update, `Update to ${update.version}`, msg, onInstalled);
  button.setAttribute("aria-label", `Update ${m.title} to version ${update.version}`);
  return h("div", { class: "update-offer", "data-update": update.id }, h("span", { class: "tag tag-update" }, `Update available: ${update.version}`), h("span", { class: "count" }, `You have ${m.version} · ${size(update.size)}`), button, msg);
}

/** Downloads `m` from the paired server; `label` is the button's words. */
function downloadButton(m, label, msg, onInstalled) {
  const button = h(
    "button",
    {
      type: "button",
      class: "primary",
      onclick: async () => {
        button.disabled = true;
        button.textContent = "Downloading…";
        msg.hidden = true;
        try {
          await api.downloadModule(m.id, m.version);
          onInstalled();
        } catch (e) {
          const more = (e.diagnostics || []).slice(0, 5);
          msg.replaceChildren(e.message, more.length ? h("ul", {}, more.map((d) => h("li", {}, h("code", {}, d)))) : "");
          msg.hidden = false;
          button.disabled = false;
          button.textContent = label;
        }
      },
    },
    label,
  );
  return button;
}

function size(bytes) {
  if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${Math.max(1, Math.round(bytes / 1024))} KB`;
}

/** A module on the paired server that isn't on this computer yet. */
function remoteCard(m, index, onInstalled) {
  const msg = h("p", { class: "error", role: "alert", hidden: true });
  const button = downloadButton(m, "Download", msg, onInstalled);
  return h(
    "article",
    { class: "card module-card is-remote", "data-remote": m.id },
    h("div", { class: "card-top" }, moduleTile(m, index), h("span", { class: "tag tag-remote" }, "On the server")),
    h("div", { class: "card-text" }, h("h2", {}, m.title), m.summary ? h("p", { class: "summary" }, m.summary) : null),
    h("div", { class: "card-foot" }, button, h("span", { class: "count" }, `Version ${m.version} · ${size(m.size)}`)),
    msg,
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

/** "Assigned to you" (server role); nothing when it can't be read. */
async function loadAssigned(ctx) {
  if (!ctx.me || ctx.me.role !== "server" || !ctx.me.id) return [];
  try {
    return (await api.assigned()).assigned;
  } catch (e) {
    if (e.status === 401) throw e;
    return [];
  }
}

export async function libraryView(_params, ctx) {
  const [mods, errors, assigned] = await Promise.all([api.modules(), ctx.admin ? loadErrors() : [], loadAssigned(ctx)]);
  const page = h("section", { class: "page library" });
  const cards = h("div", { class: "cards-area" });

  // Re-reads the modules: after a download, or when the server comes back.
  const refresh = async () => {
    try {
      const fresh = await api.modules();
      if (ctx.live()) render(fresh);
    } catch {
      // Keep what is shown; the next change tries again.
    }
  };
  let offline = false;
  // The module of the member's live event, whose card counts the event's lessons.
  const eventModule = () => {
    const ev = liveEvent(ctx.event ? ctx.event() : null);
    return ev ? ev.module_id : null;
  };
  const render = (list) => {
    const split = splitOffers(list);
    const local = split.local;
    // Offline, the library is what's on this computer.
    const remote = offline ? [] : split.remote;
    const updates = offline ? new Map() : split.updates;
    if (!local.length && !remote.length) {
      cards.replaceChildren(h("p", { class: "muted" }, "No modules installed yet."));
      return;
    }
    cards.replaceChildren(
      local.length ? h("div", { class: "cards" }, local.map((m, i) => moduleCard(m, i, m.id === eventModule(), updates.get(m.id), refresh))) : "",
      remote.length
        ? h(
            "section",
            { class: "remote-modules" },
            h("h2", {}, "On the server"),
            h("p", { class: "muted" }, "Download a module to use it on this computer, online or off."),
            h("div", { class: "cards" }, remote.map((m, i) => remoteCard(m, local.length + i, refresh))),
          )
        : "",
    );
  };

  // The member's event, kept up to date by the status poll.
  const eventSlot = h("div", { class: "event-slot" });
  let eventShown = null;
  const drawEvent = () => {
    const status = ctx.event ? ctx.event() : null;
    const problem = ctx.eventProblem ? ctx.eventProblem() : null;
    const key = JSON.stringify([problem, status && status.event ? { ...status.event, elapsed: 0 } : null, status && status.team, status && status.notice, status && status.leaderboard_visible]);
    if (key === eventShown) return;
    eventShown = key;
    const banner = eventBanner(status, problem);
    eventSlot.replaceChildren(...(banner ? [banner] : []));
  };
  drawEvent();
  if (ctx.onEventStatus) ctx.onEventStatus(drawEvent);
  page.append(eventSlot);
  const mine = assignedSection(assigned);
  if (mine) page.append(mine);
  if (ctx.summary && ctx.summary.continue) page.append(continueBanner(ctx.summary.continue, mods));
  page.append(h("div", { class: "page-head" }, h("h1", {}, "Library")));
  const watch = await offlineBanner(ctx, (now) => {
    offline = now;
    refresh();
  });
  if (watch) {
    offline = watch.offline;
    page.append(watch.banner);
  }
  if (errors.length) page.append(loadProblems(errors));
  render(mods);
  page.append(cards);
  return page;
}
