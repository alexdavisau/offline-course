// The facilitator console (#/facilitator/e/<id>, server role, facilitator):
// the live board of every table, and the controls (Start, Pause, Resume,
// Reveal, Close, prizes, renaming and moving people). Phone first: one
// column with a bottom sheet; on a tablet two columns and a side panel.
// It polls the board every 3 s with the change token, stops while the tab
// is hidden, and backs off when the server can't be reached, never
// blanking the board. Rows show counts and dots only: never an attempt's
// per-goal failures. There is no messaging or hint control. Every name and
// label is set as text.

import * as api from "../api.js";
import { h, icon } from "../ui.js";
import { STATE_LABELS, bonusModeText, eventHref, statePill } from "./facilitator_events.js";
import { tableSelect, unseatedText } from "./facilitator_roster.js";

export const POLL_MS = 3000;
/** The waits after the first, second and third (and later) failed polls. */
export const BACKOFF_MS = [3000, 6000, 15000];

/** The wait before the next poll, after `failures` failed polls in a row. */
export function backoffMs(failures) {
  if (failures <= 0) return POLL_MS;
  return BACKOFF_MS[Math.min(failures, BACKOFF_MS.length) - 1];
}

/** The one Start / Pause / Resume button: its label and the state it moves
 * to (`to` null: nothing to do from here, shown disabled). */
export function primaryAction(state) {
  switch (state) {
    case "draft":
      return { label: "Open the lobby", to: "lobby" };
    case "lobby":
      return { label: "Start", to: "running" };
    case "running":
      return { label: "Pause", to: "paused" };
    case "paused":
      return { label: "Resume", to: "running" };
    default:
      return { label: STATE_LABELS[state] || "Start", to: null };
  }
}

export const revealAllowed = (state) => state === "running" || state === "paused";
export const closeAllowed = (state) => !!state && state !== "closed";

/** Moves that can't be undone ask first. */
export const needsConfirm = (to) => to === "revealed" || to === "closed";

/** A chapter's title up to its first colon: "Case closed: open this after
 * you accuse" is "Case closed" in a sentence. */
export function shortTitle(title) {
  return String(title).split(":")[0].trim() || String(title);
}

/** "A", "A and B", "A, B and C". */
function listText(items) {
  if (items.length <= 1) return items[0] || "";
  return `${items.slice(0, -1).join(", ")} and ${items[items.length - 1]}`;
}

/** What the confirm sheet says for `to`: its title, the consequence and the
 * confirm button. `gated` is the gated chapters' titles; `state` the event's. */
export function confirmCopy(to, { gated = [], state } = {}) {
  if (to === "revealed") {
    return {
      title: "Reveal now?",
      body: `Opens ${listText(gated) || "the final chapter"} for every table and locks the accusation. This can't be undone.`,
      button: "Reveal",
    };
  }
  if (to === "closed") {
    return {
      title: "Close the event?",
      body:
        state === "revealed"
          ? "Ends the event for every table and keeps the final leaderboard. This can't be undone."
          : "Ends the event before the reveal: every table goes back to their own work and nobody sees a leaderboard. This can't be undone.",
      button: "Close the event",
    };
  }
  return null;
}

function mmss(seconds) {
  const s = Math.max(0, Math.floor(seconds));
  const hh = Math.floor(s / 3600);
  const mm = Math.floor((s % 3600) / 60);
  const ss = String(s % 60).padStart(2, "0");
  return hh ? `${hh}:${String(mm).padStart(2, "0")}:${ss}` : `${mm}:${ss}`;
}

/** The header clock: the time left when a duration is set, else the time run. */
export function clockText(elapsed, remaining) {
  if (remaining !== null && remaining !== undefined) return remaining > 0 ? `${mmss(remaining)} left` : "Time's up";
  return `${mmss(elapsed || 0)} elapsed`;
}

/** "just now", "4 min ago", "2 h ago". */
export function agoText(seconds) {
  if (seconds < 60) return "just now";
  if (seconds < 3600) return `${Math.floor(seconds / 60)} min ago`;
  return `${Math.floor(seconds / 3600)} h ago`;
}

const signed = (n) => (n > 0 ? `+${n}` : String(n));

/** One ticker row as text, or null for a kind this version doesn't know. */
export function tickText(t) {
  const d = t.detail || {};
  const table = t.table || "A table";
  const person = t.person || "Someone";
  switch (t.kind) {
    case "transition":
      if (d.to === "lobby") return "Lobby opened";
      if (d.to === "running") return d.from === "paused" ? "Resumed" : "Started";
      if (d.to === "paused") return "Paused";
      if (d.to === "revealed") return "Revealed";
      if (d.to === "closed") return "Closed";
      return null;
    case "award":
      return `${table}: ${signed(d.points)}, ${d.label}`;
    case "void":
      return `${table}: an award was cancelled`;
    case "team_added":
      return `${table} added`;
    case "team_renamed":
      return d.from && d.to ? `${d.from} is now ${d.to}` : `${table} renamed`;
    case "member_added":
      return `${person} joined`;
    case "member_removed":
      return `${person} was removed`;
    case "member_seated":
      return t.table ? `${person} sat at ${t.table}` : `${person} was unseated`;
    case "event_created":
      return "Event created";
    case "title_changed":
      return "Title changed";
    case "settings_changed":
      return "Settings changed";
    default:
      return null;
  }
}

/** A full board with an unchanged poll's live part laid over it: the clock
 * and who is active. */
export function mergeLive(board, live) {
  if (!board || !live) return board;
  const active = new Map();
  for (const t of live.tables || []) for (const m of t.members || []) active.set(m.user_id, m.active);
  return {
    ...board,
    header: { ...board.header, elapsed: live.elapsed, remaining: live.remaining },
    tables: board.tables.map((t) => ({ ...t, members: t.members.map((m) => (active.has(m.user_id) ? { ...m, active: active.get(m.user_id) } : m)) })),
  };
}

/** Tables by rank; unranked ones last, in their order. */
export function byRank(tables) {
  return [...tables].sort((a, b) => (a.rank ?? Infinity) - (b.rank ?? Infinity));
}

const DOT_LABELS = { untouched: "not started", attempted: "tried", hint_unlocked: "hint open", passed: "solved" };
const PLACE_LABELS = { 1: "first", 2: "second", 3: "third" };
const lessonName = (key) => String(key || "").replace(/[-_]+/g, " ");
const time = new Intl.DateTimeFormat("en-AU", { hour: "numeric", minute: "2-digit" });

export async function facilitatorConsoleView({ id }, ctx) {
  const event = await api.eventDetail(id);
  let gated = [];
  try {
    const m = (await api.eventModules()).find((x) => x.id === event.module_id);
    if (m) gated = m.chapters.filter((c) => event.settings.gated_chapters.includes(c.dir)).map((c) => shortTitle(c.title));
  } catch {
    // The confirm copy names "the final chapter" instead.
  }

  let board = null;
  let token = null;
  let state = event.state;
  let failures = 0;
  let timer = null;
  let alive = true;
  let pollSeq = 0;
  let openTeam = null; // the table whose sheet is open
  let clock = { elapsed: 0, remaining: null, at: performance.now() };

  // ---------- the header ----------
  const pillBox = h("span", {}, statePill(state));
  const clockEl = h("span", { class: "console-clock", role: "timer", "aria-live": "off" }, "");
  const unseatedEl = h("a", { class: "console-unseated", href: `${eventHref(id)}/people` });
  const bonusEl = h("span", { class: "meta console-bonus" });
  const reconnect = h("span", { class: "console-reconnect", role: "status", hidden: true }, "Reconnecting…");
  const tickerSummary = h("summary", {}, "Nothing yet");
  const tickerList = h("ol", { class: "ticker-list" });
  const ticker = h("details", { class: "ticker" }, tickerSummary, tickerList);
  const warning = h("p", { class: "console-warning", role: "alert", hidden: true });
  const actionMsg = h("p", { class: "error", role: "alert", hidden: true });
  const header = h(
    "header",
    { class: "console-head" },
    h("div", { class: "console-title" }, h("h1", {}, event.title), pillBox, reconnect),
    h("div", { class: "console-meta" }, clockEl, unseatedEl, bonusEl),
    ticker,
    warning,
    actionMsg,
  );

  const grid = h("div", { class: "board-grid", "aria-label": "Tables" }, h("p", { class: "meta" }, "Loading the board…"));

  function showError(e) {
    actionMsg.textContent = e.message;
    actionMsg.hidden = false;
  }

  // ---------- the table sheet ----------
  const sheet = h("dialog", { class: "sheet table-sheet", "aria-labelledby": "sheet-title" });
  sheet.addEventListener("close", () => {
    openTeam = null;
  });

  function teamsOf() {
    return board ? board.tables.map((t) => ({ id: t.team_id, name: t.name })) : event.teams;
  }

  function drawSheetMembers(row, box) {
    const before = ["draft", "lobby", "running", "paused"].includes(state);
    box.replaceChildren(
      ...(row.members.length
        ? row.members.map((m) => {
            const sid = `sheet-seat-${m.user_id}`;
            const seat = tableSelect(teamsOf(), row.team_id, { id: sid, disabled: !before });
            seat.addEventListener("change", () => act(() => api.seatMember(id, m.user_id, seat.value || null)));
            return h(
              "li",
              { class: "member-row" },
              h("div", { class: "member-name" }, h("span", { class: `active-dot${m.active ? " is-active" : ""}`, "aria-hidden": "true" }), h("strong", {}, m.display_name), h("span", { class: "visually-hidden" }, m.active ? " (active)" : " (not active)")),
              h(
                "div",
                { class: "member-actions" },
                h("label", { class: "visually-hidden", for: sid }, `Move ${m.display_name}`),
                seat,
                h("button", { type: "button", class: "danger", disabled: !before, "aria-label": `Remove ${m.display_name}`, onclick: () => act(() => api.removeMember(id, m.user_id)) }, "Remove"),
              ),
            );
          })
        : [h("li", { class: "meta" }, "Nobody at this table yet.")]),
    );
  }

  let sheetMembers = null;
  let sheetTitle = null;

  function openSheet(row) {
    openTeam = row.team_id;
    actionMsg.hidden = true;
    const msg = h("p", { class: "error", role: "alert", hidden: true });
    const done = h("p", { class: "meta", role: "status" });
    const sheetAct = async (fn, ok) => {
      msg.hidden = true;
      done.textContent = "";
      try {
        await fn();
        if (ok) done.textContent = ok;
        poll();
      } catch (e) {
        msg.textContent = e.message;
        msg.hidden = false;
      }
    };
    sheetTitle = h("h2", { id: "sheet-title" }, row.name);
    const name = h("input", { id: "sheet-name", maxlength: 40, value: row.name, autocomplete: "off", disabled: state === "revealed" || state === "closed" });
    const rename = h(
      "form",
      {
        class: "sheet-row",
        onsubmit: (ev) => {
          ev.preventDefault();
          const v = name.value.trim();
          if (v && v !== row.name) sheetAct(() => api.renameTable(id, row.team_id, v), "Renamed.");
        },
      },
      h("label", { for: "sheet-name" }, "Table name"),
      h("div", { class: "inline-row" }, name, h("button", { type: "submit", disabled: name.disabled }, "Rename")),
    );
    sheetMembers = h("ul", { class: "member-list" });
    drawSheetMembers(row, sheetMembers);

    const awardOpen = ["running", "paused", "revealed"].includes(state);
    const label = h("input", { id: "award-label", maxlength: 60, autocomplete: "off", placeholder: "What for? e.g. Best teamwork" });
    const points = h("input", { id: "award-points", type: "number", inputmode: "numeric", min: -1000, max: 1000, step: 1, placeholder: "Points" });
    const give = (n) => {
      const text = label.value.trim();
      if (!text) {
        msg.textContent = "Say what the prize is for.";
        msg.hidden = false;
        label.focus();
        return;
      }
      sheetAct(() => api.award(id, row.team_id, n, text), `${signed(n)} given to ${row.name}.`);
    };
    const awardBox = h(
      "fieldset",
      { class: "award-box", disabled: !awardOpen },
      h("legend", {}, "Award points"),
      awardOpen ? null : h("p", { class: "meta" }, "Prizes open once the event starts."),
      h("label", { for: "award-label" }, "Label"),
      label,
      h("div", { class: "inline-row" }, h("button", { type: "button", onclick: () => give(50) }, "+50"), h("button", { type: "button", onclick: () => give(100) }, "+100")),
      h("label", { for: "award-points" }, "Or a custom amount"),
      h(
        "div",
        { class: "inline-row" },
        points,
        h(
          "button",
          {
            type: "button",
            onclick: () => {
              const n = Number(points.value);
              if (!Number.isInteger(n) || n === 0 || Math.abs(n) > 1000) {
                msg.textContent = "Give a whole number from -1000 to 1000.";
                msg.hidden = false;
                return;
              }
              give(n);
            },
          },
          "Award",
        ),
      ),
    );
    // Seating and removal report through the sheet while it's open.
    act = (fn) => sheetAct(fn);
    sheet.replaceChildren(
      h("div", { class: "sheet-head" }, sheetTitle, h("button", { type: "button", class: "sheet-close", "aria-label": "Close", onclick: () => sheet.close() }, icon("close"))),
      rename,
      h("h3", {}, "People"),
      sheetMembers,
      awardBox,
      done,
      msg,
    );
    sheet.showModal();
  }
  sheet.addEventListener("close", () => {
    act = boardAct;
    sheetMembers = null;
  });

  // ---------- actions ----------
  const boardAct = async (fn) => {
    actionMsg.hidden = true;
    try {
      await fn();
      poll();
    } catch (e) {
      showError(e);
    }
  };
  let act = boardAct;

  async function move(to) {
    closeMenu();
    actionMsg.hidden = true;
    try {
      const ev = await api.moveEvent(id, to);
      state = ev.state;
      drawControls();
      poll();
    } catch (e) {
      showError(e);
    }
  }

  // The confirm sheet sits at the top of the screen, away from the bottom
  // bar the opening tap came from.
  const confirmSheet = h("dialog", { class: "sheet confirm-sheet", "aria-labelledby": "confirm-title" });
  function confirmMove(to) {
    closeMenu();
    const copy = confirmCopy(to, { gated, state });
    confirmSheet.replaceChildren(
      h("h2", { id: "confirm-title" }, copy.title),
      h("p", {}, copy.body),
      h(
        "div",
        { class: "confirm-actions" },
        h(
          "button",
          {
            type: "button",
            class: "primary confirm-yes",
            onclick: () => {
              confirmSheet.close();
              move(to);
            },
          },
          copy.button,
        ),
        h("button", { type: "button", class: "confirm-no", onclick: () => confirmSheet.close() }, "Cancel"),
      ),
    );
    confirmSheet.showModal();
    // Nothing is focused by default, so a second tap can't confirm.
    confirmSheet.querySelector(".confirm-no").focus();
  }

  // ---------- the bottom bar ----------
  const primary = h("button", { type: "button", class: "primary bar-primary" });
  primary.addEventListener("click", () => {
    const a = primaryAction(state);
    if (a.to) (needsConfirm(a.to) ? confirmMove : move)(a.to);
  });
  const reveal = h("button", { type: "button", class: "bar-reveal", onclick: () => confirmMove("revealed") }, "Reveal");
  const leaderboard = h("a", { class: "button bar-leaderboard", href: `#/event/leaderboard/${encodeURIComponent(id)}` }, "Leaderboard");
  const closeItem = h("button", { type: "button", class: "danger", role: "menuitem", onclick: () => confirmMove("closed") }, "Close the event");
  const menu = h(
    "div",
    { class: "bar-menu", id: "console-menu", role: "menu", hidden: true },
    h("a", { class: "button", role: "menuitem", href: `${eventHref(id)}/people` }, "People"),
    h("a", { class: "button", role: "menuitem", href: `${eventHref(id)}/cards` }, "Cards"),
    h("a", { class: "button", role: "menuitem", href: `${eventHref(id)}/edit` }, "Settings"),
    closeItem,
  );
  const more = h("button", { type: "button", class: "bar-more", "aria-haspopup": "menu", "aria-expanded": "false", "aria-controls": "console-menu" }, "More");
  function closeMenu() {
    menu.hidden = true;
    more.setAttribute("aria-expanded", "false");
  }
  more.addEventListener("click", () => {
    menu.hidden = !menu.hidden;
    more.setAttribute("aria-expanded", String(!menu.hidden));
  });
  const bar = h("nav", { class: "console-bar", "aria-label": "Event controls" }, menu, h("div", { class: "bar-buttons" }, primary, reveal, leaderboard, more));

  function drawControls() {
    const a = primaryAction(state);
    primary.textContent = a.label;
    primary.disabled = !a.to;
    reveal.disabled = !revealAllowed(state);
    closeItem.disabled = !closeAllowed(state);
    pillBox.replaceChildren(statePill(state));
  }

  // ---------- the board ----------
  function tableCard(row) {
    const now = Date.now() / 1000;
    const dots = row.lessons.map((l) => {
      const place = l.place && PLACE_LABELS[l.place] ? `, ${PLACE_LABELS[l.place]}` : "";
      const text = `${lessonName(l.key)}: ${DOT_LABELS[l.state] || l.state}${place}`;
      return h("span", { class: `dot dot-${l.state}`, title: text }, h("span", { class: "visually-hidden" }, text), l.place && l.place <= 3 ? h("span", { class: "dot-place", "aria-hidden": "true" }, String(l.place)) : null);
    });
    const members = row.members.length
      ? row.members.map((m) => h("span", { class: "member-chip" }, h("span", { class: `active-dot${m.active ? " is-active" : ""}`, "aria-hidden": "true" }), m.display_name, h("span", { class: "visually-hidden" }, m.active ? " (active)" : " (not active)")))
      : [h("span", { class: "meta" }, "Nobody seated")];
    const wrong = row.current ? (row.wrong_on_current ? `${row.wrong_on_current} wrong on ${lessonName(row.current)}` : `On ${lessonName(row.current)}`) : null;
    const last = row.last_activity_at ? `Last activity ${agoText(now - row.last_activity_at)}` : "No activity yet";
    return h(
      "button",
      { type: "button", class: "table-card", "data-team": row.team_id, onclick: () => openSheet(row) },
      h("span", { class: "table-card-head" }, h("span", { class: "table-rank" }, row.rank ? `#${row.rank}` : "–"), h("span", { class: "table-name" }, row.name), h("span", { class: "table-total" }, `${row.total} pts`)),
      h("span", { class: "dots" }, ...dots),
      h("span", { class: "members" }, ...members),
      h("span", { class: "table-foot meta" }, wrong ? h("span", {}, wrong) : null, h("span", {}, last)),
    );
  }

  function render() {
    if (!board) return;
    state = board.header.state || state;
    drawControls();
    const n = board.header.unseated.count;
    unseatedEl.textContent = n ? unseatedText(n) : "Everyone is seated.";
    unseatedEl.classList.toggle("has-unseated", n > 0);
    bonusEl.textContent = bonusModeText(board.bonus_mode) || "";
    clock = { elapsed: board.header.elapsed, remaining: board.header.remaining, at: performance.now() };
    tickClock();
    const ticks = board.header.ticker.map((t) => [t, tickText(t)]).filter(([, text]) => text);
    tickerSummary.textContent = ticks.length ? `${time.format(new Date(ticks[0][0].at * 1000))} ${ticks[0][1]}` : "Nothing yet";
    tickerList.replaceChildren(...ticks.map(([t, text]) => h("li", {}, h("span", { class: "meta" }, time.format(new Date(t.at * 1000))), " ", text)));

    const focused = document.activeElement && document.activeElement.dataset ? document.activeElement.dataset.team : null;
    const rows = byRank(board.tables);
    grid.replaceChildren(...(rows.length ? rows.map(tableCard) : [h("p", { class: "meta" }, "No tables yet.")]));
    if (focused) {
      const again = grid.querySelector(`[data-team="${CSS.escape(focused)}"]`);
      if (again) again.focus();
    }
    if (openTeam && sheetMembers) {
      const row = board.tables.find((t) => t.team_id === openTeam);
      if (row) {
        drawSheetMembers(row, sheetMembers);
        sheetTitle.textContent = row.name;
      }
    }
  }

  function tickClock() {
    const running = state === "running";
    const delta = running ? (performance.now() - clock.at) / 1000 : 0;
    const remaining = clock.remaining === null || clock.remaining === undefined ? null : Math.max(0, clock.remaining - delta);
    clockEl.textContent = clockText(clock.elapsed + delta, remaining);
  }

  // ---------- polling ----------
  function schedule() {
    clearTimeout(timer);
    timer = null;
    if (!alive || document.hidden) return;
    timer = setTimeout(poll, backoffMs(failures));
  }

  async function poll() {
    clearTimeout(timer);
    timer = null;
    if (!alive || document.hidden) return;
    const mine = ++pollSeq;
    try {
      const r = await api.eventBoard(id, token);
      if (!alive || mine !== pollSeq) return;
      failures = 0;
      reconnect.hidden = true;
      warning.hidden = true;
      if (r.unchanged) board = mergeLive(board, r.live);
      else {
        board = r;
        token = r.token;
      }
      render();
    } catch (e) {
      if (!alive || mine !== pollSeq) return;
      if (e.status === 401) return; // the sign-in page takes over
      if (e.status === 409) {
        // The module can't draw the board (missing, or another version
        // loaded): say so, keep what was shown, and keep asking.
        failures = 0;
        reconnect.hidden = true;
        warning.textContent = e.message;
        warning.hidden = false;
      } else {
        failures += 1;
        reconnect.hidden = false;
      }
    }
    if (mine === pollSeq) schedule();
  }

  const onVisibility = () => {
    if (document.hidden) {
      clearTimeout(timer);
      timer = null;
    } else {
      poll();
    }
  };
  document.addEventListener("visibilitychange", onVisibility);
  const clockTimer = setInterval(tickClock, 1000);
  const onKey = (ev) => {
    if (ev.key === "Escape") closeMenu();
  };
  document.addEventListener("keydown", onKey);
  ctx.onLeave(() => {
    alive = false;
    clearTimeout(timer);
    clearInterval(clockTimer);
    document.removeEventListener("visibilitychange", onVisibility);
    document.removeEventListener("keydown", onKey);
    if (sheet.open) sheet.close();
    if (confirmSheet.open) confirmSheet.close();
  });

  drawControls();
  unseatedEl.textContent = unseatedText(event.roster.filter((m) => !m.team_id).length);
  tickClock();
  await poll();

  return h(
    "section",
    { class: "page facilitator-page console-page" },
    h("p", { class: "crumbs" }, h("a", { href: "#/facilitator" }, "Events"), " / ", event.title),
    header,
    grid,
    bar,
    sheet,
    confirmSheet,
  );
}
