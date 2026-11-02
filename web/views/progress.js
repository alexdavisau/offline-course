// My progress: level and streak (game layer only), how the passes went,
// each module's chapter path, the activity heatmap and recent events.
// Every graphic carries role="img" and an aria-label with its numbers.

import * as api from "../api.js";
import { h, icon, progressBar, moduleHref, formatNumber } from "../ui.js";
import { avatarImg, avatarName, avatarStrip } from "../avatars.js";
import { certificateHref } from "./certificate.js";

const SVG_NS = "http://www.w3.org/2000/svg";
const DAYS = ["M", "T", "W", "T", "F", "S", "S"];
const DAY_NAMES = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const RING_R = 38;
const RING_C = 2 * Math.PI * RING_R;

function svg(tag, attrs = {}, ...children) {
  const el = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, v);
  for (const c of children) el.append(c);
  return el;
}

const plural = (n, one, many) => `${formatNumber(n)} ${n === 1 ? one : many}`;

/** "YYYY-MM-DD" for the learner's own today. */
function todayString() {
  const d = new Date();
  const p = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

// ---------- level and streak (game layer) ----------

export function levelCard(s) {
  const span = Math.max(1, s.next_level_at - s.level_floor);
  const into = Math.min(span, Math.max(0, s.xp - s.level_floor));
  const pct = Math.round((into / span) * 100);
  const arc = svg("circle", {
    class: "ring-fill",
    cx: 46,
    cy: 46,
    r: RING_R,
    "stroke-dasharray": `${((into / span) * RING_C).toFixed(1)} ${RING_C.toFixed(1)}`,
    transform: "rotate(-90 46 46)",
  });
  if (into === 0) arc.setAttribute("visibility", "hidden");
  const ring = svg(
    "svg",
    { class: "ring", width: 92, height: 92, viewBox: "0 0 92 92", role: "img", "aria-label": `Level ${s.level}, ${formatNumber(s.xp)} of ${formatNumber(s.next_level_at)} XP, ${pct} percent of the way to level ${s.level + 1}` },
    svg("circle", { class: "ring-track", cx: 46, cy: 46, r: RING_R }),
    arc,
    svg("text", { class: "ring-level", x: 46, y: 46, "text-anchor": "middle", "aria-hidden": "true" }, `L${s.level}`),
    svg("text", { class: "ring-label", x: 46, y: 63, "text-anchor": "middle", "aria-hidden": "true" }, "LEVEL"),
  );
  // The learner's avatar beside the ring (Avatars_Design section 4).
  const face = s.avatar ? avatarImg(s.avatar, { size: 92, alt: `${avatarName(s.avatar, s)} avatar`, cls: "level-avatar" }) : null;
  return h(
    "div",
    { class: "card stat-card level-card" },
    face,
    ring,
    h(
      "div",
      { class: "stat-text" },
      h("span", { class: "stat-big" }, `${formatNumber(s.xp)} XP`),
      h("span", { class: "muted" }, `${formatNumber(s.next_level_at - s.xp)} XP to Level ${s.level + 1}`),
    ),
  );
}

function streakCard(s) {
  const today = (new Date().getDay() + 6) % 7; // Monday = 0
  const on = s.week.filter(Boolean).length;
  const dots = s.week.map((done, i) =>
    h(
      "span",
      { class: "day" },
      h("span", { class: `dot${done ? " on" : ""}${i === today ? " today" : ""}` }),
      DAYS[i],
    ),
  );
  const doneDays = DAY_NAMES.filter((_, i) => s.week[i]);
  return h(
    "div",
    { class: "card stat-card streak-card" },
    h(
      "div",
      { class: "streak-head" },
      icon("flame", 26),
      h("span", { class: "stat-big" }, s.streak === 1 ? "1 day" : `${formatNumber(s.streak)} days`),
      h("span", { class: "muted" }, `streak · best ${formatNumber(s.best_streak)}`),
    ),
    h(
      "div",
      {
        class: "week",
        role: "img",
        "aria-label": `This week: lessons passed on ${on} of 7 days${doneDays.length ? ` (${doneDays.join(", ")})` : ""}`,
      },
      dots,
    ),
  );
}

// ---------- how you got there ----------

const MASTERY = [
  { key: "mastered", cls: "m-mastered", label: "mastered: passed on your own", short: "mastered" },
  { key: "learning", cls: "m-learning", label: "learning: passed after a hint", short: "learning" },
  { key: "again", cls: "m-again", label: "needs another go: answer shown", short: "needs another go" },
];

function masteryCard(m) {
  const total = m.mastered + m.learning + m.again;
  const bar = h("div", {
    class: `mastery-bar${total ? "" : " empty"}`,
    role: "img",
    "aria-label": MASTERY.map((x) => `${x.short} ${m[x.key]}`).join(", ").replace(/^./, (c) => c.toUpperCase()),
  });
  for (const x of MASTERY) {
    if (!m[x.key]) continue;
    const seg = h("span", { class: x.cls });
    seg.style.flexGrow = String(m[x.key]);
    bar.append(seg);
  }
  return h(
    "div",
    { class: "card stat-card mastery-card" },
    h("h2", { class: "card-label" }, "How you got there"),
    bar,
    h(
      "ul",
      { class: "mastery-counts" },
      MASTERY.map((x) =>
        h(
          "li",
          {},
          h("span", { class: `swatch ${x.cls}`, "aria-hidden": "true" }),
          h("span", {}, h("b", { class: x.cls }, formatNumber(m[x.key])), ` ${x.label}`),
        ),
      ),
    ),
  );
}

// ---------- module path ----------

function chapterCard(c, i, state) {
  return h(
    "li",
    { class: `step is-${state}` },
    h(
      "div",
      { class: "step-card" },
      h("span", { class: "step-num" }, state === "done" ? icon("check", 12) : null, `Chapter ${i + 1}`),
      h("span", { class: "step-title" }, c.title),
      c.project ? h("span", { class: "step-project" }, c.project) : null,
      progressBar(c.done, c.total, `${c.title}: ${c.done} of ${c.total} lessons done`),
    ),
    h("span", { class: "step-arrow", "aria-hidden": "true" }, icon("arrow", 18)),
  );
}

export function modulePath(m) {
  let current = m.chapters.findIndex((c) => c.done < c.total);
  if (current < 0) current = m.chapters.length;
  const state = (c, i) => (c.total > 0 && c.done >= c.total ? "done" : i === current ? "current" : "later");
  return h(
    "section",
    { class: "card module-path" },
    h(
      "div",
      { class: "path-head" },
      h("h2", {}, h("a", { href: moduleHref(m.id) }, m.title)),
      h("span", { class: "muted" }, `${formatNumber(m.done)} of ${plural(m.total, "lesson", "lessons")} done`),
      // A record, not score: shown with the game layer off too.
      m.certificate ? h("a", { class: "button cert-link", href: certificateHref(m.id), "aria-label": `Certificate for ${m.title}` }, "Certificate") : null,
    ),
    h("ol", { class: "path" }, m.chapters.map((c, i) => chapterCard(c, i, state(c, i)))),
  );
}

// ---------- activity ----------

/** 0..3: none, a little, some, a lot. */
function shade(count) {
  if (count <= 0) return 0;
  if (count <= 2) return 1;
  if (count <= 5) return 2;
  return 3;
}

function activityCard(heat) {
  const today = todayString();
  const past = heat.filter((d) => d.date <= today);
  const activeDays = past.filter((d) => d.count > 0).length;
  const events = past.reduce((n, d) => n + d.count, 0);
  const todays = heat.find((d) => d.date === today);
  const weeks = Math.round(heat.length / 7);
  const label =
    `Activity over the last ${weeks} weeks: ${plural(activeDays, "active day", "active days")}, ` +
    `${plural(events, "check or answer", "checks and answers")}; today ${todays ? todays.count : 0}`;
  const grid = h(
    "div",
    { class: "heat", role: "img", "aria-label": label },
    heat.map((d) =>
      h("span", {
        class: `cell${d.date > today ? " future" : ` s${shade(d.count)}`}${d.date === today ? " today" : ""}`,
        title: d.date > today ? undefined : `${d.date}: ${d.count}`,
      }),
    ),
  );
  return h(
    "section",
    { class: "card activity" },
    h("h2", {}, "Activity"),
    h("div", { class: "heat-scroll" }, grid),
    h(
      "div",
      { class: "legend", "aria-hidden": "true" },
      "Less",
      [0, 1, 2, 3].map((n) => h("span", { class: `cell s${n}` })),
      "More",
    ),
  );
}

// ---------- recent ----------

/** "Passed project after a hint", "Passed after a hint", "Passed", "Answer shown". */
function recentLabel(r) {
  if (r.kind !== "passed") return "Answer shown";
  const what = r.project ? "Passed project" : "Passed";
  return r.aid === "hint" ? `${what} after a hint` : what;
}

function recentCard(recent, mods, game) {
  const names = new Map(mods.map((m) => [m.id, m.title]));
  const list = h("ul", { class: "recent-list" });
  for (const r of recent) {
    const passed = r.kind === "passed";
    list.append(
      h(
        "li",
        {},
        h("span", { class: `dot ${passed ? "passed" : "revealed"}`, "aria-hidden": "true" }),
        h(
          "span",
          { class: "recent-text" },
          `${recentLabel(r)}: `,
          r.title,
          names.size > 1 && names.has(r.module_id) ? h("span", { class: "muted" }, ` · ${names.get(r.module_id)}`) : null,
        ),
        game && r.xp > 0 ? h("span", { class: "recent-xp" }, `+${formatNumber(r.xp)}`, h("span", { class: "visually-hidden" }, " XP")) : null,
      ),
    );
  }
  return h(
    "section",
    { class: "card recent" },
    h("h2", {}, "Recent"),
    recent.length ? list : h("p", { class: "muted" }, "Nothing yet. Pass a lesson and it shows up here."),
  );
}

// ---------- page ----------

export async function progressView(_params, ctx) {
  // Re-read so the page is fresh even if the header's copy is a moment old.
  const s = await api.progress(-new Date().getTimezoneOffset());
  const game = !!(ctx.theme && ctx.theme.game);
  const m = s.mastery;
  const passed = m.mastered + m.learning + m.again;

  const page = h(
    "section",
    { class: "page progress-page" },
    h("h1", {}, passed ? `Nice work, ${ctx.learner.name}` : `Your progress, ${ctx.learner.name}`),
  );
  page.append(h("div", { class: "stats" }, game ? levelCard(s) : null, game ? streakCard(s) : null, masteryCard(m)));
  // Every avatar and how to unlock it: score, so game layer only.
  if (game && Array.isArray(s.avatars) && s.avatars.length) page.append(avatarStrip(s.avatars, s.avatar));
  for (const mod of s.modules) page.append(modulePath(mod));
  if (!s.modules.length) page.append(h("p", { class: "muted" }, "No modules installed yet."));
  page.append(h("div", { class: "split" }, activityCard(s.heat), recentCard(s.recent, s.modules, game)));
  return page;
}
