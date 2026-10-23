// The facilitator's events (#/facilitator, server role, facilitator): the
// list, and the form that creates an event (#/facilitator/new) or edits one
// (#/facilitator/e/<id>/edit). Settings and points change only in draft or
// lobby; the title until the close. A test event (Plan 2d.1) carries a TEST
// badge wherever it shows. Every name is set as text.

import * as api from "../api.js";
import { h, enc, formatDate } from "../ui.js";

export const STATE_LABELS = {
  draft: "Draft",
  lobby: "Lobby",
  running: "Running",
  paused: "Paused",
  revealed: "Revealed",
  closed: "Closed",
};

export const TEAM_MODE_LABELS = {
  assigned: "I'll seat people",
  self_select: "People pick their table",
};

export const BONUS_MODE_LABELS = {
  first: "First to complete",
  fastest: "Fastest to complete",
};

/** What the board and leaderboard say about how bonuses were given. */
export function bonusModeText(mode) {
  if (mode === "first") return "Bonuses for the first solve";
  if (mode === "fastest") return "Bonuses for the fastest solve";
  return null;
}

/** Whether an event's settings and points can still change. */
export function settingsOpen(state) {
  return state === "draft" || state === "lobby";
}

/** A chapter's label in the play and gated choices. */
export function chapterNote(chapter) {
  return chapter.needs_local > 0 ? `Needs the local app: ${chapter.needs_local} lesson${chapter.needs_local === 1 ? "" : "s"}` : "Plays in the browser";
}

/** "Table 1…n", or the names given (blank lines dropped). */
export function tableNames(count, names) {
  const n = Math.max(1, Math.min(30, Math.floor(Number(count) || 1)));
  return Array.from({ length: n }, (_, i) => (names[i] || "").trim() || `Table ${i + 1}`);
}

export const eventHref = (id) => `#/facilitator/e/${enc(id)}`;

/** The TEST badge of a test event (Plan 2d.1): its members never see
 * results. Shown on the console, the list, the cards and the member's
 * screens. */
export const TEST_LABEL = "TEST";
export const TEST_TITLE = "Test event: players never see scores, ranks or the leaderboard";
export function testBadge() {
  return h("span", { class: "tag test-badge", title: TEST_TITLE }, TEST_LABEL);
}

/** Whether an event (a detail, a list row or a member's status event) is a test. */
export const isTest = (ev) => !!(ev && (ev.test || (ev.settings && ev.settings.test)));

export function statePill(state) {
  return h("span", { class: `tag state-pill state-${state || "unknown"}` }, STATE_LABELS[state] || "Unknown");
}

function errorList(e) {
  const box = h("div", { class: "error", role: "alert" });
  if (e.errors && e.errors.length > 1) box.append(h("p", {}, "These settings can't run:"), h("ul", {}, ...e.errors.map((x) => h("li", {}, x))));
  else box.append(h("p", {}, e.message));
  return box;
}

// ---------- the list ----------

export const LIVE_STATES = ["lobby", "running", "paused", "revealed"];

const LIST_TIME_FIELDS = { weekday: "short", day: "numeric", month: "short", hour: "numeric", minute: "2-digit" };
export function timeText(secs, opts = {}) {
  return formatDate(secs * 1000, LIST_TIME_FIELDS, opts);
}

/** Live events first, each part in the server's order (newest first). */
export function listOrder(list) {
  const live = (ev) => !ev.unreadable && LIVE_STATES.includes(ev.state);
  return [...list.filter(live), ...list.filter((ev) => !live(ev))];
}

/** What a live event's card says about how long it has been live and
 * when it closes by itself; null for any other. `fmt` makes a time. */
export function liveNote(ev, fmt = timeText) {
  if (ev.unreadable || !LIVE_STATES.includes(ev.state) || ev.live_since == null) return null;
  const closes = ev.auto_close_at == null ? "" : `. Closes by itself ${fmt(ev.auto_close_at)}`;
  return `Live since ${fmt(ev.live_since)}${closes}`;
}

export async function facilitatorEventsView() {
  const [list, modules] = await Promise.all([api.events(), api.eventModules().catch(() => [])]);
  const titles = new Map(modules.map((m) => [m.id, m.title]));
  const card = (ev) => {
    if (ev.unreadable) {
      return h("li", { class: "event-card is-unreadable" }, h("h2", {}, ev.title || "An event"), h("p", { class: "meta" }, ev.reason));
    }
    const people = `${ev.tables} table${ev.tables === 1 ? "" : "s"} · ${ev.members} ${ev.members === 1 ? "person" : "people"}`;
    const live = liveNote(ev);
    return h(
      "li",
      { class: live ? "event-card is-live" : "event-card" },
      h("div", { class: "event-card-head" }, h("h2", {}, h("a", { href: eventHref(ev.id) }, ev.title)), h("span", { class: "pill-row" }, isTest(ev) ? testBadge() : null, statePill(ev.state))),
      h("p", { class: "meta" }, titles.get(ev.module_id) || ev.module_id),
      h("p", { class: "meta" }, `${TEAM_MODE_LABELS[ev.team_mode] || ""} · ${people}`),
      live ? h("p", { class: "live-note" }, live) : null,
    );
  };
  return h(
    "section",
    { class: "page facilitator-page" },
    h("div", { class: "page-head" }, h("h1", {}, "Events"), h("a", { class: "button primary", href: "#/facilitator/new" }, "New event")),
    list.length ? h("ul", { class: "event-list" }, ...listOrder(list).map(card)) : h("p", { class: "meta" }, "No events yet. Make one for your next session."),
  );
}

// ---------- create and edit ----------

const POINTS = [
  ["clue", "Each clue"],
  ["accusation", "The accusation"],
  ["optional_goal", "Each optional goal"],
  ["debrief", "The debrief"],
];
const BONUSES = [
  ["clue_bonus", "Clue bonuses"],
  ["accusation_bonus", "Accusation bonuses"],
];
const PLACES = ["1st", "2nd", "3rd"];

let fieldSeq = 0;
const fid = (name) => `ev-${name}-${++fieldSeq}`;

function numberField(label, value, { min = 0, max = 1000, name, blank = false } = {}) {
  const id = fid(name || "n");
  const input = h("input", { id, type: "number", inputmode: "numeric", min, max, step: 1, value: value ?? "", required: !blank });
  return { input, el: h("div", { class: "field" }, h("label", { for: id }, label), input) };
}

function radios(name, options, value, disabled) {
  const group = `${name}-${++fieldSeq}`;
  const inputs = [];
  const labels = Object.entries(options).map(([v, label]) => {
    const id = `${group}-${v}`;
    const input = h("input", { type: "radio", id, name: group, value: v, checked: v === value, disabled });
    inputs.push(input);
    return h("label", { class: "choice", for: id }, input, h("span", {}, label));
  });
  return { labels, value: () => (inputs.find((i) => i.checked) || {}).value };
}

/** The form; `event` is the detail of the one being edited, or null. */
export async function eventFormView({ id }, ctx) {
  const modules = await api.eventModules();
  const event = id ? await api.eventDetail(id) : null;
  if (!event && modules.length === 0) {
    return h("section", { class: "page facilitator-page" }, h("h1", {}, "New event"), h("p", {}, "No module on this server can be played as an event."));
  }
  const open = !event || settingsOpen(event.state);
  const closed = event && event.state === "closed";
  const msg = h("div", { "aria-live": "polite" });

  const title = h("input", { id: "ev-title", maxlength: 80, required: true, value: event ? event.title : "", disabled: closed, autocomplete: "off" });

  // The module, then everything that depends on its chapters.
  let module = event ? modules.find((m) => m.id === event.module_id) : modules[0];
  const moduleSelect = h(
    "select",
    { id: "ev-module", disabled: !!event },
    ...(event && !module ? [h("option", { value: event.module_id }, event.module_id)] : []),
    ...modules.map((m) => h("option", { value: m.id, selected: module && m.id === module.id }, m.title)),
  );

  const chapterBox = h("div", { class: "chapter-choices" });
  const settingsBox = h("div", { class: "settings-fields" });
  let read = () => ({});

  function drawSettings() {
    const s = event ? event.settings : module.defaults;
    const chapters = module ? module.chapters : [];
    // Play chapters: any number of chapters that play here.
    const playBoxes = chapters.map((c) => {
      const cid = fid("play");
      const blocked = c.needs_local > 0;
      const box = h("input", { type: "checkbox", id: cid, value: c.dir, checked: s.play_chapters.includes(c.dir), disabled: !open || blocked });
      return { box, el: h("label", { class: `choice chapter-choice${blocked ? " is-blocked" : ""}`, for: cid }, box, h("span", {}, h("strong", {}, c.title), h("span", { class: "meta" }, chapterNote(c)))) };
    });
    const gatedId = fid("gated");
    const gated = h(
      "select",
      { id: gatedId, disabled: !open },
      ...chapters.map((c) => h("option", { value: c.dir, selected: s.gated_chapters[0] === c.dir, disabled: c.needs_local > 0 }, `${c.title}${c.needs_local > 0 ? ` (${chapterNote(c)})` : ""}`)),
    );
    if (!chapters.length) {
      // The module isn't loaded: show what the event has, unchangeable.
      chapterBox.replaceChildren(h("p", { class: "meta" }, `Plays ${s.play_chapters.join(", ")}; opens ${s.gated_chapters.join(", ")} at the reveal.`));
    } else {
      chapterBox.replaceChildren(
        h("fieldset", { class: "choices" }, h("legend", {}, "Chapters to play"), ...playBoxes.map((p) => p.el)),
        h("div", { class: "field" }, h("label", { for: gatedId }, "Opens at the reveal"), gated),
      );
    }

    const testId = fid("test");
    const testBox = h("input", { type: "checkbox", id: testId, checked: !!s.test, disabled: !open });
    const testField = h(
      "label",
      { class: "choice test-choice", for: testId },
      testBox,
      h("span", {}, h("strong", {}, "Test event"), h("span", { class: "meta" }, "Runs exactly as a real event, but players never see scores, ranks or the leaderboard. You can delete it in draft or once it's closed.")),
    );
    const team = radios("team", TEAM_MODE_LABELS, s.team_mode, !open);
    const bonus = radios("bonus", BONUS_MODE_LABELS, s.bonus_mode || "first", !open);
    const duration = numberField("Duration in minutes (blank for none)", s.duration_min, { min: 1, max: 600, name: "duration", blank: true });
    const hints = numberField("Hint opens after N wrong answers", s.hint_unlock_after ?? 2, { min: 0, max: 10, name: "hints" });
    duration.input.disabled = !open;
    hints.input.disabled = !open;
    const points = {};
    const pointRows = POINTS.map(([key, label]) => {
      const f = numberField(label, s.points[key], { name: key });
      f.input.disabled = !open;
      points[key] = f.input;
      return f.el;
    });
    const bonusRows = BONUSES.map(([key, label]) => {
      const inputs = PLACES.map((place, i) => {
        const f = numberField(place, s.points[key][i], { name: `${key}${i}` });
        f.input.disabled = !open;
        return f;
      });
      points[key] = inputs.map((f) => f.input);
      return h("fieldset", { class: "bonus-row" }, h("legend", {}, label), ...inputs.map((f) => f.el));
    });

    settingsBox.replaceChildren(
      h("fieldset", { class: "choices" }, h("legend", {}, "Rehearsal"), testField),
      h("fieldset", { class: "choices" }, h("legend", {}, "Seating"), ...team.labels),
      h("fieldset", { class: "choices" }, h("legend", {}, "Bonuses"), ...bonus.labels),
      h("div", { class: "field-pair" }, duration.el, hints.el),
      h("details", { class: "advanced" }, h("summary", {}, "Advanced: points"), h("div", { class: "points-grid" }, ...pointRows), ...bonusRows),
    );

    read = () => {
      const num = (input) => Number(input.value);
      const out = {
        test: testBox.checked,
        team_mode: team.value(),
        bonus_mode: bonus.value(),
        duration_min: duration.input.value === "" ? null : num(duration.input),
        hint_unlock_after: num(hints.input),
        points: Object.fromEntries(Object.entries(points).map(([k, v]) => [k, Array.isArray(v) ? v.map(num) : num(v)])),
      };
      if (chapters.length) {
        out.play_chapters = playBoxes.filter((p) => p.box.checked).map((p) => p.box.value);
        out.gated_chapters = [gated.value];
      }
      return out;
    };
  }

  // Tables: a count and names when creating; renames and additions when editing.
  const tablesBox = h("div", { class: "tables-fields" });
  const nameInputs = [];
  const newTables = [];
  let readTables = () => [];
  if (!event) {
    const count = numberField("Number of tables", 4, { min: 1, max: 30, name: "tables" });
    const names = h("div", { class: "table-names" });
    const drawNames = () => {
      const n = Math.max(1, Math.min(30, Math.floor(Number(count.input.value) || 1)));
      while (nameInputs.length < n) {
        const i = nameInputs.length;
        const nid = fid("table");
        const input = h("input", { id: nid, maxlength: 40, placeholder: `Table ${i + 1}`, autocomplete: "off" });
        nameInputs.push({ input, el: h("div", { class: "field" }, h("label", { for: nid }, `Table ${i + 1} name`), input) });
      }
      names.replaceChildren(...nameInputs.slice(0, n).map((x) => x.el));
    };
    count.input.addEventListener("input", drawNames);
    drawNames();
    tablesBox.append(count.el, names);
    readTables = () => tableNames(count.input.value, nameInputs.map((x) => x.input.value));
  } else {
    const rows = event.teams.map((t) => {
      const nid = fid("table");
      const input = h("input", { id: nid, maxlength: 40, value: t.name, disabled: closed || event.state === "revealed", autocomplete: "off" });
      nameInputs.push({ team: t, input });
      return h("div", { class: "field" }, h("label", { for: nid }, `Table ${t.position + 1}`), input);
    });
    const added = h("div", { class: "table-names" });
    const canAdd = ["draft", "lobby", "running"].includes(event.state) && event.teams.length < 30;
    const addButton = h(
      "button",
      {
        type: "button",
        disabled: !canAdd,
        onclick: () => {
          const nid = fid("table");
          const input = h("input", { id: nid, maxlength: 40, placeholder: `Table ${event.teams.length + newTables.length + 1}`, autocomplete: "off" });
          newTables.push(input);
          added.append(h("div", { class: "field" }, h("label", { for: nid }, "New table"), input));
          input.focus();
        },
      },
      "Add a table",
    );
    tablesBox.append(h("div", { class: "table-names" }, ...rows), added, addButton);
  }

  moduleSelect.addEventListener("change", () => {
    module = modules.find((m) => m.id === moduleSelect.value);
    drawSettings();
  });
  if (module || event) drawSettings();

  const save = h("button", { type: "submit", class: "primary" }, event ? "Save changes" : "Create event");
  const form = h(
    "form",
    {
      class: "account-card event-form",
      onsubmit: async (ev) => {
        ev.preventDefault();
        if (save.disabled) return; // already saving
        msg.replaceChildren();
        save.disabled = true;
        try {
          if (!event) {
            const made = await api.createEvent({ title: title.value.trim(), module_id: module.id, settings: read(), names: readTables() });
            if (ctx.live()) location.hash = `${eventHref(made.id)}/people`;
            return;
          }
          // Each step records what it did, so a retry after a failure part
          // way through repeats nothing (no table is added twice).
          const change = {};
          if (!closed && title.value.trim() !== event.title) change.title = title.value.trim();
          if (open) change.settings = read();
          if (Object.keys(change).length) {
            const saved = await api.updateEvent(event.id, change);
            event.title = saved.title;
            event.settings = saved.settings;
          }
          for (const entry of nameInputs) {
            const name = entry.input.value.trim();
            if (!entry.input.disabled && name && name !== entry.team.name) entry.team = await api.renameTable(event.id, entry.team.id, name);
          }
          while (newTables.length) {
            const input = newTables[0];
            await api.addTable(event.id, input.value.trim() || null);
            newTables.shift();
            input.disabled = true;
          }
          if (ctx.live()) location.hash = eventHref(event.id);
        } catch (e) {
          msg.replaceChildren(errorList(e));
          save.disabled = false;
        }
      },
    },
    h("div", { class: "field" }, h("label", { for: "ev-title" }, "Title"), title),
    h("div", { class: "field" }, h("label", { for: "ev-module" }, "Module"), moduleSelect),
    open ? null : h("p", { class: "meta" }, closed ? "This event is closed; nothing changes now." : "The settings are fixed once the event has started."),
    chapterBox,
    h("h2", {}, "Tables"),
    tablesBox,
    settingsBox,
    msg,
    h("div", { class: "form-actions" }, save, h("a", { class: "button", href: event ? eventHref(event.id) : "#/facilitator" }, "Cancel")),
  );

  return h(
    "section",
    { class: "page facilitator-page" },
    h("p", { class: "crumbs" }, h("a", { href: "#/facilitator" }, "Events"), event ? " / " : null, event ? h("a", { href: eventHref(event.id) }, event.title) : null),
    h("h1", {}, event ? "Edit event" : "New event"),
    form,
  );
}
