// One course (#/admin/courses/c/<id>, Plan 2e): its versions with Activate (roll
// back or forward) behind a confirm sheet that names the draft events
// following the change; its visibility (people and groups); its
// assignments with each person's progress; its log; and Remove. While a
// live event uses the course, Activate and Remove are disabled, naming it.
// Also the visibility editor the import form uses. Titles, names and
// diagnostics are set as text.

import * as api from "../api.js";
import { h, errorBox, confirmSheet, adminNav, when, enc, flightLock } from "../ui.js";
import { peoplePicker, personName } from "./manage_groups.js";
import { dueLabel, localToday, statusTag, missingText } from "./reminders.js";

// ---------- the visibility editor's state (pure) ----------

export const VISIBILITY_MODES = {
  all: "Everyone",
  only: "Only…",
  except: "Everyone except…",
};

const sameTarget = (a, b) => (a.user && a.user === b.user) || (a.group && a.group === b.group);

/** The editor's state from a stored rule (`null` or unreadable: everyone). */
export function visState(rule) {
  const mode = rule && VISIBILITY_MODES[rule.mode] ? rule.mode : "all";
  const targets = rule && Array.isArray(rule.targets) ? rule.targets.filter((t) => t && (t.user || t.group)).map((t) => (t.user ? { user: t.user } : { group: t.group })) : [];
  return { mode, targets };
}

/** Switching the mode keeps the targets, so Only and Except can swap. */
export const visMode = (s, mode) => ({ ...s, mode: VISIBILITY_MODES[mode] ? mode : s.mode });
export const visAdd = (s, t) => (s.targets.some((x) => sameTarget(x, t)) ? s : { ...s, targets: [...s.targets, t] });
export const visRemove = (s, t) => ({ ...s, targets: s.targets.filter((x) => !sameTarget(x, t)) });
export const visHas = (s, t) => s.targets.some((x) => sameTarget(x, t));

/** The rule to send: everyone drops the targets. */
export function visRule(s) {
  return s.mode === "all" ? { mode: "all" } : { mode: s.mode, targets: s.targets.map((t) => ({ ...t })) };
}

/** The upload's `visibility` query value: absent for everyone. */
export function visQuery(s) {
  return s.mode === "all" ? null : JSON.stringify(visRule(s));
}

/** What the rule means, in words; `name(target)` names a target. `what`
 * is what the rule is for ("see this course", or "use this theme"). */
export function visSummary(s, name = (t) => t.user || t.group, what = "see this course") {
  if (s.mode === "all") return `Everyone can ${what}.`;
  const names = s.targets.map(name).join(", ");
  if (s.mode === "only") return s.targets.length ? `Only ${names} can ${what} (and admins and facilitators).` : `Nobody but admins and facilitators can ${what}.`;
  return s.targets.length ? `Everyone except ${names} can ${what}.` : `Everyone can ${what} (nobody is excepted).`;
}

/** Whether the editor's state differs from `rule`. */
export function visChanged(s, rule) {
  return JSON.stringify(visRule(s)) !== JSON.stringify(visRule(visState(rule)));
}

let editorSeq = 0;

/**
 * The visibility editor: everyone / only… / everyone except…, and for the
 * last two the people (a search) and groups (a list) they name.
 * `names` maps a user id to how they read; `groups` are the live groups.
 * `legend` and `what` word it for something other than a course (a
 * theme's "Who can use it", Phase 18).
 *
 * `listOnly` (a theme, spec section 4): no mode radios, only the list, and
 * an empty list means everyone, so `value()` reads `all` or `only`. A
 * stored Except or unreadable rule starts it empty. A course never sets it:
 * there `Only([])` keeps meaning nobody.
 */
export function visibilityEditor({ rule, groups = [], names = new Map(), ctx, onChange = () => {}, legend = "Who sees this course", what = "see this course", noun = "it", listOnly = false }) {
  const listState = (r) => {
    const s = visState(r);
    return { mode: "only", targets: s.mode === "except" ? [] : s.targets };
  };
  let state = listOnly ? listState(rule) : visState(rule);
  const value = () => (listOnly ? { mode: state.targets.length ? "only" : "all", targets: state.targets } : state);
  const n = ++editorSeq;
  const group = `vis-${n}`;
  const groupName = new Map(groups.map((g) => [g.id, g.name]));
  const label = (t) => (t.user ? names.get(t.user) || "A person" : `the group ${groupName.get(t.group) || "that was removed"}`);
  const summary = h("p", { class: "meta vis-summary", "aria-live": "polite" });
  const targetsBox = h("div", { class: "vis-targets" });
  const set = (next) => {
    state = next;
    draw();
    onChange(value());
  };
  const radios = listOnly ? [] : Object.entries(VISIBILITY_MODES).map(([mode, text]) => {
    const id = `${group}-${mode}`;
    const input = h("input", { type: "radio", id, name: group, value: mode, checked: state.mode === mode, onchange: () => set(visMode(state, mode)) });
    return h("label", { class: "choice", for: id }, input, h("span", {}, text));
  });
  const picker = peoplePicker({
    label: "Add a person",
    taken: (id) => visHas(state, { user: id }),
    onPick: (u) => {
      names.set(u.id, personName(u));
      set(visAdd(state, { user: u.id }));
      return true;
    },
    live: ctx ? ctx.live : undefined,
    onLeave: ctx ? ctx.onLeave : undefined,
  });
  const groupSelectId = `${group}-group`;
  const groupSelect = h("select", { id: groupSelectId }, h("option", { value: "" }, groups.length ? "Choose a group" : "No groups yet"), ...groups.map((g) => h("option", { value: g.id }, g.name)));
  const addGroup = h(
    "button",
    {
      type: "button",
      onclick: () => {
        if (groupSelect.value) set(visAdd(state, { group: groupSelect.value }));
        groupSelect.value = "";
      },
    },
    "Add group",
  );
  function draw() {
    summary.textContent = visSummary(value(), label, what);
    if (state.mode === "all") return targetsBox.replaceChildren();
    targetsBox.replaceChildren(
      state.targets.length
        ? h(
            "ul",
            { class: "member-list" },
            ...state.targets.map((t) =>
              h("li", { class: "member-row" }, h("span", { class: "member-name" }, label(t)), h("button", { type: "button", "aria-label": `Take ${label(t)} off the list`, onclick: () => set(visRemove(state, t)) }, "Remove")),
            ),
          )
        : listOnly
          ? "" // an empty theme list needs no hint: its summary says everyone
          : h("p", { class: "meta" }, state.mode === "only" ? `Add the people or groups who may ${what.replace(/ this \w+$/, "")} ${noun}.` : `Add the people or groups who may not ${what.replace(/ this \w+$/, "")} ${noun}.`),
      picker.el,
      h("div", { class: "field" }, h("label", { for: groupSelectId }, "Add a group"), h("div", { class: "inline-row" }, groupSelect, addGroup)),
    );
  }
  draw();
  const el = h("fieldset", { class: "choices visibility-editor" }, h("legend", {}, legend), ...radios, summary, targetsBox);
  return {
    el,
    value,
    // The summary line, which the next change redraws.
    summary,
    reset: (r) => {
      state = listOnly ? listState(r) : visState(r);
      for (const l of radios) {
        const i = l.querySelector("input");
        i.checked = i.value === state.mode;
      }
      draw();
    },
  };
}

/** A best-effort name map for the people a rule or picker names: the
 * first page of the people search, which empty matches everyone. */
export async function knownPeople() {
  const names = new Map();
  try {
    for (const u of await api.managePeople("")) names.set(u.id, personName(u));
  } catch {
    // Names fall back to "A person"; the rule still saves.
  }
  return names;
}

// ---------- versions ----------

/** Compares `MAJOR.MINOR.PATCH` versions. */
export function compareVersions(a, b) {
  const p = (v) => String(v || "").split(".").map((x) => Number(x) || 0);
  const [x, y] = [p(a), p(b)];
  for (let i = 0; i < 3; i++) if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) - (y[i] || 0);
  return 0;
}

/** The button's words for loading `version` while `active` is loaded. */
export function activateLabel(version, active) {
  if (!active) return "Activate";
  return compareVersions(version, active) < 0 ? "Roll back" : "Roll forward";
}

/** The live-event line that disables Activate and Remove; null without one. */
export function liveLine(liveEvents) {
  if (!liveEvents || !liveEvents.length) return null;
  return `In use by the live event ${liveEvents.map((e) => e.title).join(", ")}`;
}

/** The confirm sheet's lines about the draft events that follow a change. */
export function draftLines(drafts, removing = false) {
  if (!drafts || !drafts.length) return [];
  const names = drafts.map((d) => d.title).join(", ");
  return [removing ? `These draft events can't open until the course is back: ${names}.` : `These draft events will follow it: ${names}.`];
}

/** A version's vetting record (`{vetting: {sandbox, lessons_run,
 * statically_only}, skipped_files}`) in words. */
export function vettingText(record) {
  const v = record && (record.vetting || record);
  if (!v || typeof v.sandbox !== "boolean") return null;
  const skipped = (v.statically_only || []).length;
  if (v.sandbox) return `Checks ran in the sandbox for ${v.lessons_run} lessons${skipped ? `; ${skipped} checked statically only` : ""}.`;
  return `Checked statically only (no sandbox)${skipped ? `: ${skipped} lessons` : ""}.`;
}

const VERSION_STATES = { active: "Active", ready: "Ready", superseded: "Kept" };

// ---------- the page ----------

/**
 * Which parts of the course page show. A course from the server's
 * `--modules` folder (`kind: "bundled"`, development only) can't be changed
 * (no versions to activate, no visibility, no Remove: the server refuses
 * them), but it can be assigned like any other, so its assignments and
 * their progress show. Whether this person may assign it is the
 * server's `can_assign` (under the `own` scope only admins assign a
 * bundled course, and a facilitator only their own imports), so the form
 * shows only where it would work.
 */
export function coursePageParts(c) {
  const bundled = c.kind === "bundled";
  const manage = !bundled && !!c.can_manage;
  const canAssign = typeof c.can_assign === "boolean" ? c.can_assign : manage;
  return {
    versions: !bundled,
    visibility: !bundled,
    remove: !bundled && c.state !== "removed",
    assignments: true,
    assign: canAssign && c.state !== "removed",
    canManage: manage,
  };
}

/** The note on a course from the server's `--modules` folder (a
 * development server's; a deployed one has none). */
export function bundledText(parts) {
  return `Loaded from the server's --modules folder, so it can't be changed here.${parts.assign ? " It can still be assigned." : ""}`;
}

export async function manageCourseView({ id }, ctx) {
  const c = await api.manageCourse(id);
  const page = h("section", { class: "page manage-page manage-course" });
  const crumbs = h("p", { class: "crumbs" }, h("a", { href: "#/admin/courses" }, "Courses"));
  const live = liveLine(c.live_events);
  const head = h(
    "div",
    { class: "page-head" },
    h("h1", {}, c.title || c.id),
    h("span", { class: "pill-row" }, c.active_version ? h("span", { class: "tag" }, `Version ${c.active_version}`) : h("span", { class: "tag tag-fail" }, "Removed")),
  );
  page.append(adminNav("courses", ctx.me), crumbs, head, h("p", { class: "meta" }, `Course id ${c.id}`));
  if (live) page.append(h("p", { class: "banner live-hold", role: "status" }, live));
  const parts = coursePageParts(c);
  if (c.kind === "bundled") {
    page.append(h("p", {}, bundledText(parts)));
    const [groupList, names] = await Promise.all([api.groups().then((g) => g.groups).catch(() => []), knownPeople()]);
    page.append(h("h2", {}, "Assignments"), await assignmentsPart(c, groupList, names, parts.assign, ctx));
    return page;
  }
  const reload = () => ctx.live() && window.dispatchEvent(new HashChangeEvent("hashchange"));
  const canManage = parts.canManage;
  if (!canManage) page.append(h("p", { class: "meta" }, "Another facilitator manages this course: you can see it but not change it."));

  // Versions. One Activate in flight at a time.
  const vmsg = h("div", { "aria-live": "polite" });
  const lock = flightLock();
  const activateButtons = [];
  const versions = h(
    "ul",
    { class: "manage-list version-list" },
    ...c.versions.map((v) => {
      const isActive = v.state === "active";
      const button = isActive
        ? null
        : h(
            "button",
            {
              type: "button",
              disabled: !!live || !canManage,
              onclick: () =>
                lock.run(activateButtons, async () => {
                  const word = activateLabel(v.version, c.active_version);
                  const ok = await confirmSheet({
                    title: `${word} ${c.title || c.id} to ${v.version}?`,
                    body: [c.active_version ? `Learners move from ${c.active_version} to ${v.version}. Their progress stays.` : `Version ${v.version} is loaded for learners.`, ...draftLines(c.drafts_following)],
                    button: `${word} to ${v.version}`,
                  });
                  if (!ok) return;
                  vmsg.replaceChildren();
                  try {
                    await api.activateCourse(c.id, v.version);
                    reload();
                  } catch (e) {
                    vmsg.replaceChildren(errorBox(e));
                  }
                }),
            },
            activateLabel(v.version, c.active_version),
          );
      if (button) activateButtons.push(button);
      return h(
        "li",
        { class: `manage-card version-row${isActive ? " is-active" : ""}`, "data-version": v.version },
        h("div", { class: "event-card-head" }, h("h3", {}, v.version), h("span", { class: `tag version-${v.state}` }, VERSION_STATES[v.state] || v.state)),
        h("p", { class: "meta" }, `Installed ${when(v.installed_at)}${v.installed_by ? ` by ${v.installed_by}` : ""}`),
        vettingText(v.vetting) ? h("p", { class: "meta" }, vettingText(v.vetting)) : null,
        button ? h("div", { class: "card-actions" }, button) : null,
        button && live ? h("p", { class: "meta" }, live) : null,
      );
    }),
  );
  page.append(h("h2", {}, "Versions"), versions, vmsg);

  // Visibility.
  const [groupList, names] = await Promise.all([api.groups().then((g) => g.groups).catch(() => []), knownPeople()]);
  const visMsg = h("div", { "aria-live": "polite" });
  const save = h("button", { type: "button", class: "primary", disabled: true }, "Save visibility");
  const editor = visibilityEditor({ rule: c.visibility, groups: groupList, names, ctx, onChange: (s) => (save.disabled = !canManage || !visChanged(s, c.visibility)) });
  save.addEventListener("click", async () => {
    visMsg.replaceChildren();
    save.disabled = true;
    try {
      const r = await api.setVisibility(c.id, visRule(editor.value()));
      c.visibility = r.visibility;
      visMsg.replaceChildren(h("p", { class: "meta" }, "Saved."));
    } catch (e) {
      visMsg.replaceChildren(errorBox(e));
      save.disabled = false;
    }
  });
  page.append(h("h2", {}, "Visibility"), h("div", { class: "manage-card" }, editor.el, h("div", { class: "card-actions" }, save), visMsg));

  // Assignments.
  page.append(h("h2", {}, "Assignments"), await assignmentsPart(c, groupList, names, parts.assign, ctx));

  // The log.
  page.append(
    h("h2", {}, "Log"),
    c.log.length
      ? h("ul", { class: "log-list" }, ...c.log.map((r) => h("li", {}, h("span", { class: "meta" }, when(r.at)), " ", h("strong", {}, r.action), ` ${r.outcome}`, r.actor ? ` · ${r.actor}` : "")))
      : h("p", { class: "meta" }, "Nothing logged yet."),
  );

  // Remove.
  const rmsg = h("div", { "aria-live": "polite" });
  if (parts.remove) {
    const remove = h(
      "button",
      {
        type: "button",
        class: "danger",
        disabled: !!live || !canManage,
        onclick: async () => {
          const ok = await confirmSheet({
            title: `Remove ${c.title || c.id}?`,
            body: ["Learners stop seeing it. Its versions and everyone's progress are kept, and importing it again from the same place brings it back.", ...draftLines(c.drafts_following, true)],
            button: "Remove course",
            danger: true,
          });
          if (!ok) return;
          rmsg.replaceChildren();
          try {
            await api.removeCourse(c.id);
            location.hash = "#/admin/courses";
          } catch (e) {
            rmsg.replaceChildren(errorBox(e));
          }
        },
      },
      "Remove course",
    );
    page.append(h("h2", {}, "Remove"), h("div", { class: "card-actions" }, remove), ...(live ? [h("p", { class: "meta" }, live)] : []), rmsg);
  }
  return page;
}

function targetName(t) {
  if (t.user) return personName(t.user);
  if (t.group) return `Group: ${t.group.name || "removed"}`;
  return "Someone";
}

async function assignmentsPart(c, groupList, names, canAssign, ctx) {
  const box = h("div", { class: "assignments" });
  const list = (await api.assignments(c.id)).assignments;
  const today = localToday();
  const rows = await Promise.all(
    list.map(async (a) => {
      let progress = null;
      try {
        progress = await api.assignmentProgress(a.id);
      } catch (e) {
        progress = { error: e };
      }
      return { a, progress };
    }),
  );
  const msg = h("div", { "aria-live": "polite" });
  const items = rows.map(({ a, progress }) => {
    const due = dueLabel(a.due_on, today);
    const people = progress && progress.people;
    return h(
      "li",
      { class: "manage-card assignment-card", "data-assignment": a.id },
      h("div", { class: "event-card-head" }, h("h3", {}, targetName(a.target)), a.due_on ? h("span", { class: `due-label due-${due.kind}` }, due.text) : h("span", { class: "meta" }, "No due date")),
      h("p", { class: "meta" }, `${a.chapters ? `Chapters: ${a.chapters.join(", ")}` : "The whole course"}${a.assigned_by ? ` · assigned by ${a.assigned_by}` : ""}`),
      progress && progress.error ? errorBox(progress.error) : null,
      people
        ? people.length
          ? h(
              "ul",
              { class: "progress-list" },
              ...people.map((p) =>
                h(
                  "li",
                  { class: `progress-row status-${p.status}` },
                  h("span", { class: "member-name" }, personName(p.user)),
                  h("span", { class: "progress-count" }, `${p.done} / ${p.total}`),
                  statusTag(p.status),
                  p.status === "chapters_missing" ? h("p", { class: "meta missing-note" }, missingText(p.missing_chapters)) : null,
                ),
              ),
            )
          : h("p", { class: "meta" }, "It reaches nobody yet.")
        : null,
      canAssign
        ? h(
            "div",
            { class: "card-actions" },
            h(
              "button",
              {
                type: "button",
                onclick: async () => {
                  const ok = await confirmSheet({ title: `Remove the assignment for ${targetName(a.target)}?`, body: ["Their progress stays; only the assignment goes."], button: "Remove assignment", danger: true });
                  if (!ok) return;
                  try {
                    await api.removeAssignment(a.id);
                    window.dispatchEvent(new HashChangeEvent("hashchange"));
                  } catch (e) {
                    msg.replaceChildren(errorBox(e));
                  }
                },
              },
              "Remove assignment",
            ),
          )
        : null,
    );
  });
  box.append(items.length ? h("ul", { class: "manage-list" }, ...items) : h("p", { class: "meta" }, "Nobody is assigned this course."), msg);
  if (canAssign) box.append(newAssignment(c, groupList, names, ctx));
  return box;
}

/** The form for a new assignment: one person or one group, an optional
 * due date, the whole course. */
function newAssignment(c, groupList, names, ctx) {
  const msg = h("div", { "aria-live": "polite" });
  let target = null;
  const chosen = h("p", { class: "meta assign-target", "aria-live": "polite" }, "Choose a person or a group.");
  const choose = (t, text) => {
    target = t;
    chosen.textContent = `Assigning to ${text}.`;
  };
  const picker = peoplePicker({
    label: "A person",
    onPick: (u) => {
      names.set(u.id, personName(u));
      choose({ user: u.id }, personName(u));
      return false;
    },
    live: ctx.live,
    onLeave: ctx.onLeave,
  });
  const gid = `assign-group-${c.id}`;
  const groupSelect = h(
    "select",
    { id: gid, onchange: () => groupSelect.value && choose({ group: groupSelect.value }, `the group ${groupList.find((g) => g.id === groupSelect.value).name}`) },
    h("option", { value: "" }, groupList.length ? "Choose a group" : "No groups yet"),
    ...groupList.map((g) => h("option", { value: g.id }, g.name)),
  );
  const did = `assign-due-${c.id}`;
  const due = h("input", { id: did, type: "date" });
  const submit = h("button", { type: "submit", class: "primary" }, "Assign");
  return h(
    "form",
    {
      class: "manage-card new-assignment",
      onsubmit: async (ev) => {
        ev.preventDefault();
        msg.replaceChildren();
        if (!target) return msg.replaceChildren(h("p", { class: "error", role: "alert" }, "Choose a person or a group first."));
        submit.disabled = true;
        try {
          await api.createAssignment({ course: c.id, targets: [target], ...(due.value ? { due_on: due.value } : {}) });
          window.dispatchEvent(new HashChangeEvent("hashchange"));
        } catch (e) {
          msg.replaceChildren(errorBox(e));
          submit.disabled = false;
        }
      },
    },
    h("h3", {}, "Assign this course"),
    picker.el,
    h("div", { class: "field" }, h("label", { for: gid }, "Or a group"), groupSelect),
    chosen,
    h("div", { class: "field" }, h("label", { for: did }, "Due on (optional)"), due),
    h("div", { class: "card-actions" }, submit),
    msg,
  );
}

export const courseHref = (id) => `#/admin/courses/c/${enc(id)}`;
