// An event's people (#/facilitator/e/<id>/people, server role, facilitator):
// finding learners and adding them, pasting a list of usernames, seating
// and moving people, and taking them off the roster. Until the reveal.
// Every name is set as text.

import * as api from "../api.js";
import { h } from "../ui.js";
import { eventHref } from "./facilitator_events.js";

/** Pasted text as usernames: one per line, trimmed, blanks and repeats dropped. */
export function pastedUsernames(text) {
  const seen = new Set();
  const out = [];
  for (const line of String(text).split(/\r?\n/)) {
    const name = line.trim();
    if (name && !seen.has(name.toLowerCase())) {
      seen.add(name.toLowerCase());
      out.push(name);
    }
  }
  return out;
}

/** `fn` wrapped so a call while the last one is still in flight is
 * dropped (returns null): a double submit sends one request. */
export function singleFlight(fn) {
  let busy = false;
  return (...args) => {
    if (busy) return null;
    busy = true;
    let p;
    try {
      p = Promise.resolve(fn(...args));
    } catch (e) {
      p = Promise.reject(e);
    }
    return p.finally(() => {
      busy = false;
    });
  };
}

export function unseatedText(n) {
  if (n === 0) return "Everyone is seated.";
  return `${n} ${n === 1 ? "person isn't" : "people aren't"} seated yet.`;
}

/** A table picker: "Not seated" and every table. */
export function tableSelect(teams, value, attrs = {}) {
  return h(
    "select",
    attrs,
    h("option", { value: "", selected: !value }, "Not seated"),
    ...teams.map((t) => h("option", { value: t.id, selected: t.id === value }, t.name)),
  );
}

export async function facilitatorRosterView({ id }, ctx) {
  let event = await api.eventDetail(id);
  const before = () => ["draft", "lobby", "running", "paused"].includes(event.state);

  const count = h("p", { class: "roster-count", role: "status" });
  const list = h("ul", { class: "member-list", "aria-label": "People on this event" });
  const listMsg = h("p", { class: "error", role: "alert", hidden: true });

  async function reload() {
    event = await api.eventDetail(id);
    if (ctx.live()) draw();
  }

  const fail = (box) => (e) => {
    box.textContent = e.message;
    box.hidden = false;
  };

  function memberRow(m) {
    const name = m.display_name || m.username || "Unknown person";
    const sid = `seat-${m.user_id}`;
    const seat = tableSelect(event.teams, m.team_id, { id: sid, disabled: !before() });
    // One request at a time per person: their controls are off until it
    // settles and the list is read again.
    const busy = (on) => {
      seat.disabled = on || !before();
      remove.disabled = on || !before();
    };
    seat.addEventListener("change", async () => {
      listMsg.hidden = true;
      busy(true);
      try {
        await api.seatMember(id, m.user_id, seat.value || null);
        await reload();
      } catch (e) {
        fail(listMsg)(e);
        seat.value = m.team_id || "";
        busy(false);
      }
    });
    const remove = h(
      "button",
      {
        type: "button",
        class: "danger",
        disabled: !before(),
        "aria-label": `Remove ${name}`,
        onclick: async () => {
          if (remove.disabled) return;
          listMsg.hidden = true;
          busy(true);
          try {
            await api.removeMember(id, m.user_id);
            await reload();
          } catch (e) {
            fail(listMsg)(e);
            busy(false);
          }
        },
      },
      "Remove",
    );
    return h(
      "li",
      { class: `member-row${m.team_id ? "" : " is-unseated"}` },
      h("div", { class: "member-name" }, h("strong", {}, name), h("span", { class: "meta" }, m.username || "")),
      h("div", { class: "member-actions" }, h("label", { class: "visually-hidden", for: sid }, `Table for ${name}`), seat, remove),
    );
  }

  // ---------- adding ----------
  const seatAt = tableSelect(event.teams, "", { id: "add-seat" });
  const addMsg = h("div", { "aria-live": "polite" });

  function showAdded(r) {
    const parts = [];
    if (r.added.length) parts.push(h("p", { class: "meta" }, `Added ${r.added.map((a) => a.display_name).join(", ")}.`));
    if (r.already.length) parts.push(h("p", { class: "meta" }, `Already on the list: ${r.already.map((a) => a.display_name).join(", ")}.`));
    if (r.refused.length) {
      parts.push(
        h("div", { class: "refused", role: "alert" }, h("p", {}, "Not added:"), h("ul", {}, ...r.refused.map((x) => h("li", {}, h("strong", {}, x.username), ` — ${x.reason}`)))),
      );
    }
    addMsg.replaceChildren(...parts);
  }

  async function add(body) {
    addMsg.replaceChildren();
    try {
      const team = seatAt.value || undefined;
      const r = await api.addMembers(id, team ? { ...body, team } : body);
      showAdded(r);
      await reload();
      return r;
    } catch (e) {
      addMsg.replaceChildren(h("p", { class: "error", role: "alert" }, e.message));
      return null;
    }
  }

  const search = h("input", { id: "people-search", type: "search", autocomplete: "off", autocapitalize: "none", spellcheck: "false", placeholder: "Name or username" });
  const results = h("ul", { class: "search-results", "aria-label": "Search results" });
  let searchSeq = 0;
  let timer = null;
  async function runSearch() {
    const mine = ++searchSeq;
    const q = search.value.trim();
    if (!q) return results.replaceChildren();
    try {
      const found = await api.findUsers(q, id);
      if (mine !== searchSeq || !ctx.live()) return;
      const onList = new Set(event.roster.map((m) => m.user_id));
      results.replaceChildren(
        ...(found.length
          ? found.map((u) => {
              const here = onList.has(u.id);
              const elsewhere = u.live_event && u.live_event.id !== id ? u.live_event : null;
              return h(
                "li",
                { class: "search-row" },
                h("div", { class: "member-name" }, h("strong", {}, u.display_name), h("span", { class: "meta" }, u.username), elsewhere ? h("span", { class: "meta" }, `In ${elsewhere.title}`) : null),
                h(
                  "button",
                  {
                    type: "button",
                    disabled: here || !before(),
                    "aria-label": here ? `${u.display_name} is on the list` : `Add ${u.display_name}`,
                    onclick: async (ev) => {
                      const b = ev.currentTarget;
                      if (b.disabled) return;
                      b.disabled = true;
                      if (await add({ user_ids: [u.id] })) runSearch();
                      else b.disabled = false;
                    },
                  },
                  here ? "Added" : "Add",
                ),
              );
            })
          : [h("li", { class: "meta" }, "Nobody matches.")]),
      );
    } catch (e) {
      results.replaceChildren(h("li", { class: "error" }, e.message));
    }
  }
  search.addEventListener("input", () => {
    clearTimeout(timer);
    timer = setTimeout(runSearch, 250);
  });
  ctx.onLeave(() => clearTimeout(timer));

  const paste = h("textarea", { id: "people-paste", rows: 5, autocapitalize: "none", spellcheck: "false", placeholder: "One username per line" });
  // One paste-add at a time: a double tap or a second submit while the
  // first is in flight sends nothing.
  const addPasted = singleFlight(async () => {
    const usernames = pastedUsernames(paste.value);
    if (!usernames.length) return;
    pasteButton.disabled = true;
    try {
      const r = await add({ usernames });
      // Keep only the names that weren't added, so they can be fixed.
      if (r) paste.value = r.refused.map((x) => x.username).join("\n");
    } finally {
      pasteButton.disabled = false;
    }
  });
  const pasteButton = h("button", { type: "button", onclick: () => addPasted() }, "Add these people");

  function draw() {
    const unseated = event.roster.filter((m) => !m.team_id).length;
    count.textContent = `${event.roster.length} ${event.roster.length === 1 ? "person" : "people"}. ${unseatedText(unseated)}`;
    const rows = [...event.roster].sort((a, b) => (!!a.team_id - !!b.team_id) || (a.display_name || "").localeCompare(b.display_name || ""));
    list.replaceChildren(...(rows.length ? rows.map(memberRow) : [h("li", { class: "meta" }, "Nobody yet. Find people above, or paste their usernames.")]));
  }
  draw();

  const closedNote = before() ? null : h("p", { class: "meta" }, "The roster is fixed from the reveal on.");
  return h(
    "section",
    { class: "page facilitator-page roster-page" },
    h("p", { class: "crumbs" }, h("a", { href: "#/facilitator" }, "Events"), " / ", h("a", { href: eventHref(id) }, event.title), " / People"),
    h("div", { class: "page-head" }, h("h1", {}, "People"), h("a", { class: "button", href: eventHref(id) }, "Back to the board")),
    count,
    closedNote,
    h(
      "section",
      { class: "account-card add-people" },
      h("h2", {}, "Add people"),
      h("div", { class: "field" }, h("label", { for: "add-seat" }, "Seat them at"), seatAt),
      h("div", { class: "field" }, h("label", { for: "people-search" }, "Find someone"), search),
      results,
      h("div", { class: "field" }, h("label", { for: "people-paste" }, "Paste usernames"), paste),
      pasteButton,
      addMsg,
    ),
    h("section", { class: "members-section" }, h("h2", {}, "On this event"), listMsg, list),
  );
}
