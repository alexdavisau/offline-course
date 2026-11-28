// Standing groups (#/admin/groups, Plan 2e Alex Q3): list, add, rename,
// add and remove members, remove. Groups are for assignments and course
// visibility; event tables stay separate. Also the people picker the
// course page uses. Group and display names are set as text.

import * as api from "../api.js";
import { h, errorBox, confirmSheet, adminNav } from "../ui.js";

/** A person as the manage screens name them. */
export function personName(p) {
  if (!p) return "Someone";
  if (p.display_name && p.username) return `${p.display_name} (${p.username})`;
  return p.display_name || p.username || "An account that's gone";
}

let pickerSeq = 0;

/**
 * Search for people by name (enabled learners, as the roster picker): each
 * result has an Add button, disabled for those `taken(id)` names.
 * `onPick(person)` resolves true once they're added.
 */
export function peoplePicker({ label = "Find a person", onPick, taken = () => false, live = () => true, onLeave }) {
  const id = `people-search-${++pickerSeq}`;
  const search = h("input", { id, type: "search", autocomplete: "off", placeholder: "Name or username", enterkeyhint: "search" });
  const results = h("ul", { class: "search-results", "aria-live": "polite" });
  let seq = 0;
  let timer = null;
  async function run() {
    const mine = ++seq;
    const q = search.value.trim();
    if (!q) return results.replaceChildren();
    try {
      const found = await api.managePeople(q);
      if (mine !== seq || !live()) return;
      results.replaceChildren(
        ...(found.length
          ? found.map((u) => {
              const has = taken(u.id);
              const b = h(
                "button",
                {
                  type: "button",
                  disabled: has,
                  "aria-label": has ? `${u.display_name} is already here` : `Add ${u.display_name}`,
                  onclick: async () => {
                    b.disabled = true;
                    if (await onPick(u)) run();
                    else b.disabled = false;
                  },
                },
                has ? "Added" : "Add",
              );
              return h("li", { class: "search-row" }, h("div", { class: "member-name" }, h("strong", {}, u.display_name), h("span", { class: "meta" }, u.username)), b);
            })
          : [h("li", { class: "meta" }, "Nobody matches.")]),
      );
    } catch (e) {
      results.replaceChildren(h("li", { class: "error" }, e.message));
    }
  }
  search.addEventListener("input", () => {
    clearTimeout(timer);
    timer = setTimeout(run, 250);
  });
  if (onLeave) onLeave(() => clearTimeout(timer));
  return { el: h("div", { class: "field people-picker" }, h("label", { for: id }, label), search, results), refresh: run };
}

function groupCard(g, ctx, redraw) {
  const msg = h("div", { "aria-live": "polite" });
  const fail = (e) => msg.replaceChildren(errorBox(e));
  const change = async (body) => {
    msg.replaceChildren();
    try {
      const fresh = await api.changeGroup(g.id, body);
      Object.assign(g, fresh);
      redraw();
      return true;
    } catch (e) {
      fail(e);
      return false;
    }
  };
  const nameId = `group-name-${g.id}`;
  const name = h("input", { id: nameId, value: g.name, maxlength: 80, autocomplete: "off" });
  const rename = h("form", {
    class: "inline-row",
    onsubmit: async (ev) => {
      ev.preventDefault();
      const to = name.value.trim();
      if (to && to !== g.name) await change({ name: to });
    },
  }, name, h("button", { type: "submit" }, "Rename"));
  const members = g.members.length
    ? h(
        "ul",
        { class: "member-list" },
        ...g.members.map((m) =>
          h(
            "li",
            { class: "member-row" },
            h("div", { class: "member-name" }, h("strong", {}, m.display_name || "An account that's gone"), m.username ? h("span", { class: "meta" }, m.username) : null),
            h("button", { type: "button", "aria-label": `Remove ${m.display_name || m.id} from ${g.name}`, onclick: () => change({ remove: [m.id] }) }, "Remove"),
          ),
        ),
      )
    : h("p", { class: "meta" }, "No members yet.");
  const picker = peoplePicker({
    label: `Add people to ${g.name}`,
    taken: (id) => g.members.some((m) => m.id === id),
    onPick: (u) => change({ add: [u.id] }),
    live: ctx.live,
    onLeave: ctx.onLeave,
  });
  const remove = h(
    "button",
    {
      type: "button",
      class: "danger",
      onclick: async () => {
        const ok = await confirmSheet({
          title: `Remove the group ${g.name}?`,
          body: ["Its members stay. A group that a course's visibility or an assignment names can't be removed until they stop naming it."],
          button: "Remove group",
          danger: true,
        });
        if (!ok) return;
        try {
          await api.removeGroup(g.id);
          redraw(g.id);
        } catch (e) {
          fail(e);
        }
      },
    },
    "Remove group",
  );
  return h(
    "li",
    { class: "manage-card group-card", "data-group": g.id },
    h("h2", {}, g.name),
    h("p", { class: "meta" }, `${g.members.length} ${g.members.length === 1 ? "member" : "members"}`),
    h("div", { class: "field" }, h("label", { for: nameId }, "Name"), rename),
    members,
    picker.el,
    msg,
    h("div", { class: "card-actions" }, remove),
  );
}

export async function manageGroupsView(_params, ctx) {
  let list = (await api.groups()).groups;
  const area = h("ul", { class: "manage-list" });
  const draw = (removedId) => {
    if (removedId) list = list.filter((g) => g.id !== removedId);
    list.sort((a, b) => a.name.localeCompare(b.name));
    area.replaceChildren(...(list.length ? list.map((g) => groupCard(g, ctx, draw)) : [h("li", { class: "meta" }, "No groups yet.")]));
  };
  const msg = h("div", { "aria-live": "polite" });
  const name = h("input", { id: "new-group", maxlength: 80, required: true, autocomplete: "off" });
  const add = h(
    "form",
    {
      class: "manage-card",
      onsubmit: async (ev) => {
        ev.preventDefault();
        msg.replaceChildren();
        try {
          const g = await api.createGroup(name.value.trim());
          list.push(g);
          name.value = "";
          draw();
        } catch (e) {
          msg.replaceChildren(errorBox(e));
        }
      },
    },
    h("h2", {}, "New group"),
    h("div", { class: "field" }, h("label", { for: "new-group" }, "Group name"), h("div", { class: "inline-row" }, name, h("button", { type: "submit", class: "primary" }, "Add group"))),
    msg,
  );
  draw();
  return h(
    "section",
    { class: "page manage-page" },
    adminNav("groups", ctx.me),
    h("div", { class: "page-head" }, h("h1", {}, "Groups")),
    h("p", { class: "meta" }, "Standing groups for assignments and course visibility. A person can be in several. Event tables are separate."),
    add,
    area,
  );
}
