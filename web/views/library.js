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
import { phoneRules } from "../offline/install.js";
import { waitingText } from "../offline/sync.js";
import { phonePassed, phoneWaiting, syncButton, offlineChip, stopState } from "./phone.js";
import { AWAY_LINE } from "./module.js";

const lessonsWord = (n) => `${n} ${n === 1 ? "lesson" : "lessons"}`;
/** Lessons in a stored bundle the phone can check itself. */
const offlineReady = (bundle) => (bundle.lessons || []).filter((l) => l.spec != null).length;

/**
 * A card's phone lines (PWA design section 3.3): on a phone, for a module
 * with a phone window (`phone_ready`, the lessons open on a phone now),
 * either "Start on your computer" or how many lessons are ready on this
 * phone. `bundle` is the installed app's stored copy of the course, if
 * any: its lessons are the ones ready with no signal, and with none
 * stored (a browser tab, or the app before its first sync) no count shows.
 * `me` (/api/me): the phone rules are the server role's only (phoneRules).
 * Null elsewhere.
 */
export function phoneLines(m, bundle = null, me = null) {
  if (!phoneRules(me) || typeof m.phone_ready !== "number") return null;
  if (m.phone_ready === 0 && m.total > 0) {
    return { tag: h("span", { class: "tag phone-tag-calm" }, "Start on your computer"), lines: [h("p", { class: "where phone-calm" }, icon("laptop"), "The first lesson needs your computer. Once it's done there, the next lessons open here.")] };
  }
  if (!bundle) return null;
  const ready = offlineReady(bundle);
  const lines = [h("p", { class: "where phone-ready" }, icon("phone"), `${lessonsWord(ready)} ready on this phone`)];
  if (m.phone_ready > ready) lines.push(h("p", { class: "where phone-calm" }, icon("cloud"), "The rest work here with signal"));
  return { tag: null, lines };
}

/** "3 answers waiting to sync", in violet (news, not a fault); null for none. */
export function waitingBanner(n) {
  if (!n) return null;
  return h(
    "div",
    { class: "phone-notice waiting", role: "status" },
    icon("sync", 18),
    h("div", { class: "body" }, h("strong", {}, waitingText(n)), h("span", { class: "sub" }, "Saved on this phone. They go to the server by themselves when you have signal.")),
  );
}

/** The phone's one-off notices (a deleted course's saved answers), each
 * with OK, which clears it for good. Null when there are none. The text
 * is the one sync stored (web/offline/sync.js). */
export async function phoneNotices(store) {
  let list = await store.notices();
  if (!list.length) return null;
  const box = h("div", { class: "phone-notices" });
  const draw = () =>
    box.replaceChildren(
      ...list.map((n) =>
        h(
          "div",
          { class: "phone-notice info", role: "status" },
          icon("info", 18),
          h(
            "div",
            { class: "body" },
            h("span", {}, n.text),
            h("div", { class: "acts" }, h("button", { type: "button", class: "small", onclick: async () => {
              try {
                await store.dismissNotice(n.id);
              } catch (e) {
                console.error("The notice couldn't be cleared:", e);
                return;
              }
              list = list.filter((x) => x.id !== n.id);
              draw();
            } }, "OK")),
          ),
        ),
      ),
    );
  draw();
  return box;
}

/** The library from this phone's storage (the installed app with no
 * signal): each stored course, how much of it is here, and what stops it. */
export async function offlineLibraryView(_params, ctx) {
  const store = ctx.phoneStore ? await ctx.phoneStore() : null;
  if (!store) return null;
  const bundles = await store.courses();
  const page = h("section", { class: "page library phone-library" });
  const banner = waitingBanner(await phoneWaiting(store));
  if (banner) page.append(banner);
  const notices = await phoneNotices(store);
  if (notices) page.append(notices);
  page.append(h("div", { class: "page-head" }, h("h1", {}, "Library"), offlineChip()));
  if (!bundles.length) {
    page.append(h("p", { class: "muted" }, "Nothing is on this phone yet. With signal, Sync my courses downloads the courses you're working on."));
    return page;
  }
  const cards = [];
  for (const [i, b] of bundles.entries()) {
    const passed = await phonePassed(store, b.id);
    const total = Object.keys(b.revision_map || {}).length || (b.lessons || []).length;
    const done = (b.lessons || []).filter((l) => l.done || passed.has(l.key)).length;
    const status = moduleStatus(done, total);
    const w = b.window || {};
    const stop = stopState(w);
    cards.push(
      h(
        "article",
        { class: `card module-card is-${status.key}`, "data-module": b.id },
        h("div", { class: "card-top" }, moduleTile(b, i), h("span", { class: "card-tags" }, h("span", { class: `tag tag-${status.key}` }, status.label))),
        h(
          "div",
          { class: "card-text" },
          h("h2", {}, h("a", { href: moduleHref(b.id) }, b.title)),
          h("p", { class: "where phone-ready" }, icon("phone"), `${lessonsWord(offlineReady(b))} ready on this phone`),
          stop ? h("p", { class: "where phone-calm" }, icon(stop === "signal" ? "cloud" : "laptop"), `Next: ${AWAY_LINE[stop]}`) : null,
        ),
        h("div", { class: "card-foot" }, progressBar(done, total, `${b.title}: ${done} of ${total} lessons done`), h("span", { class: "count" }, `${done} / ${total}`)),
      ),
    );
  }
  page.append(h("div", { class: "cards-area" }, h("div", { class: "cards" }, cards)));
  return page;
}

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

/** One module's card. `bundle`: the installed app's stored copy of it;
 * `me`: who is looking (/api/me), for the phone lines. */
export function moduleCard(m, index, inEvent = false, update = null, onInstalled = null, bundle = null, me = null) {
  // `false` on the server for a module none of whose lessons run here.
  // A member's event module counts the event's lessons, which all play here.
  const here = m.runs_here !== false || inEvent;
  // On the server, a module some of whose lessons run here says how many.
  const local = here && !inEvent ? m.local_lessons || 0 : 0;
  const status = here ? moduleStatus(m.done, m.total) : { key: "local", label: "Local app" };
  // On a phone: what this phone can do of it (never for an event's module).
  const phone = here && !inEvent ? phoneLines(m, bundle, me) : null;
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
        phone && phone.tag ? phone.tag : h("span", { class: `tag tag-${status.key}` }, status.label),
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
      ...(phone ? phone.lines : []),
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
  // The installed app: its stored courses, waiting answers and notices.
  const store = ctx.phoneStore ? await ctx.phoneStore() : null;
  const bundles = store ? new Map((await store.courses()).map((b) => [b.id, b])) : new Map();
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
      local.length ? h("div", { class: "cards" }, local.map((m, i) => moduleCard(m, i, m.id === eventModule(), updates.get(m.id), refresh, bundles.get(m.id) || null, ctx.me))) : "",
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
  if (store) {
    const banner = waitingBanner(await phoneWaiting(store));
    if (banner) page.append(banner);
    const notices = await phoneNotices(store);
    if (notices) page.append(notices);
  }
  if (ctx.summary && ctx.summary.continue) page.append(continueBanner(ctx.summary.continue, mods));
  // Sync my courses: the installed app, in the library header (design section 3.7).
  page.append(h("div", { class: "page-head" }, h("h1", {}, "Library"), store ? syncButton(ctx, () => ctx.live() && ctx.rerender()) : null));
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
