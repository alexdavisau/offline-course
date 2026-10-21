// Updates (#/manage/updates, Plan 2e Task 6): a standing line about live
// events, the ready versions with Update per course (disabled, naming the
// event, while one is live), Update all behind a confirm sheet listing
// what it skips and why and the draft events that follow, Check now, the
// last check's time and result, and the versions the checks refused with
// their diagnostics (never applicable). Titles and diagnostics are text.

import * as api from "../api.js";
import { h, errorBox, confirmSheet, manageNav, when } from "../ui.js";
import { diagnosticsList } from "./manage_courses.js";
import { liveLine, courseHref } from "./manage_course.js";

export const STANDING_LINE = "Updates never apply to a course a live event is using. They wait until the event closes.";

/**
 * What Update all would do with `courses` (the Updates list): the ids it
 * applies, what it skips and why, and the draft events that follow.
 */
export function updateAllPlan(courses) {
  const apply = [];
  const skipped = [];
  const drafts = [];
  for (const c of courses) {
    const name = c.title || c.id;
    if (c.live_events && c.live_events.length) skipped.push({ id: c.id, text: `${name}: ${liveLine(c.live_events)}` });
    else if (!c.can_manage) skipped.push({ id: c.id, text: `${name}: another facilitator manages it` });
    else {
      apply.push(c.id);
      for (const d of c.drafts_following || []) drafts.push(`${d.title} (${name})`);
    }
  }
  return { apply, skipped, drafts };
}

/** The last check's result in words; null before the first one. */
export function lastCheckText(last) {
  if (!last) return "No check has run since the server started.";
  const parts = [`Last checked ${when(last.at)}: ${last.sources} source${last.sources === 1 ? "" : "s"}`];
  if (last.new_versions && last.new_versions.length) parts.push(`new: ${last.new_versions.join(", ")}`);
  if (last.unchanged) parts.push(`${last.unchanged} unchanged`);
  if (last.refused && last.refused.length) parts.push(`${last.refused.length} refused`);
  if (last.failed && last.failed.length) parts.push(`failed: ${last.failed.map((f) => `${f.source} (${f.reason})`).join("; ")}`);
  return parts.join(" · ");
}

function applyReport(r) {
  const out = [];
  for (const a of r.applied || []) out.push(h("li", {}, `${a.course}: ${a.from || "none"} to ${a.to}`));
  for (const s of r.skipped || []) out.push(h("li", {}, `${s.id} skipped: ${s.reason}`));
  for (const d of r.drafts_following || []) out.push(h("li", {}, `The draft event ${d.title} follows ${d.course}`));
  return h("ul", { class: "apply-report" }, ...out);
}

// The last Update's report, shown once more after the list re-reads.
let lastApply = null;

export async function manageUpdatesView(_params, ctx) {
  const u = await api.updates();
  const reload = () => ctx.live() && window.dispatchEvent(new HashChangeEvent("hashchange"));
  const msg = h("div", { "aria-live": "polite" });
  if (lastApply) msg.replaceChildren(applyReport(lastApply));
  lastApply = null;
  const run = async (which) => {
    msg.replaceChildren();
    try {
      lastApply = await api.applyUpdates(which);
      reload();
    } catch (e) {
      msg.replaceChildren(errorBox(e));
    }
  };

  const check = h(
    "button",
    {
      type: "button",
      disabled: u.running,
      onclick: async () => {
        check.disabled = true;
        msg.replaceChildren();
        try {
          await api.checkUpdates();
          msg.replaceChildren(h("p", { class: "meta", role: "status" }, "Checking every source…"));
          // The check runs in the background; its result shows when it ends.
          const wait = async () => {
            if (!ctx.live()) return;
            const now = await api.updates().catch(() => null);
            if (now && !now.running) return reload();
            setTimeout(wait, 1000);
          };
          setTimeout(wait, 1000);
        } catch (e) {
          msg.replaceChildren(errorBox(e));
          check.disabled = false;
        }
      },
    },
    u.running ? "Checking…" : "Check now",
  );

  const plan = updateAllPlan(u.courses);
  const all = h(
    "button",
    {
      type: "button",
      class: "primary",
      disabled: !plan.apply.length,
      onclick: async () => {
        const body = [`Updates ${plan.apply.length} course${plan.apply.length === 1 ? "" : "s"}.`];
        if (plan.skipped.length) body.push(h("p", {}, "Skipped:"), h("ul", {}, ...plan.skipped.map((s) => h("li", {}, s.text))));
        if (plan.drafts.length) body.push(h("p", {}, "These draft events will follow:"), h("ul", {}, ...plan.drafts.map((d) => h("li", {}, d))));
        if (await confirmSheet({ title: "Update all?", body, button: "Update all" })) run({ all: true });
      },
    },
    "Update all",
  );

  const cards = u.courses.map((c) => {
    const live = liveLine(c.live_events);
    const button = h(
      "button",
      {
        type: "button",
        class: "primary",
        disabled: !!live || !c.can_manage,
        onclick: async () => {
          const ok = await confirmSheet({
            title: `Update ${c.title || c.id} to ${c.ready_version}?`,
            body: [`Learners move from ${c.active_version || "none"} to ${c.ready_version}. Their progress stays.`, ...(c.drafts_following.length ? [`These draft events will follow it: ${c.drafts_following.map((d) => d.title).join(", ")}.`] : [])],
            button: `Update to ${c.ready_version}`,
          });
          if (ok) run({ courses: [c.id] });
        },
      },
      "Update",
    );
    return h(
      "li",
      { class: "manage-card update-card", "data-course": c.id },
      h("div", { class: "event-card-head" }, h("h2", {}, h("a", { href: courseHref(c.id) }, c.title || c.id)), h("span", { class: "tag tag-update" }, `Update ready: ${c.ready_version}`)),
      h("p", { class: "meta" }, `Now ${c.active_version || "not loaded"}${c.installed_at ? ` · found ${when(c.installed_at)}` : ""}`),
      h("div", { class: "card-actions" }, button),
      live ? h("p", { class: "live-note" }, live) : !c.can_manage ? h("p", { class: "meta" }, "Another facilitator manages this course.") : null,
    );
  });

  const refused = u.refused.map((r) =>
    h(
      "li",
      { class: "manage-card refused-card" },
      h("div", { class: "event-card-head" }, h("h3", {}, r.course ? `${r.course} ${r.version || ""}`.trim() : r.source), h("span", { class: "tag tag-fail" }, "Refused")),
      h("p", { class: "meta" }, `From ${r.source}. Nothing of it was installed, so it can't be applied; fix it at the source.`),
      diagnosticsList(r.diagnostics),
    ),
  );

  return h(
    "section",
    { class: "page manage-page" },
    manageNav("updates"),
    h("div", { class: "page-head" }, h("h1", {}, "Updates")),
    h("p", { class: "banner standing-line" }, STANDING_LINE),
    h("div", { class: "card-actions" }, check, all),
    h("p", { class: "meta last-check" }, lastCheckText(u.last_check)),
    msg,
    h("h2", {}, "Ready to apply"),
    cards.length ? h("ul", { class: "manage-list" }, ...cards) : h("p", { class: "meta" }, "Every course is up to date."),
    refused.length ? h("h2", {}, "Refused versions") : null,
    refused.length ? h("ul", { class: "manage-list" }, ...refused) : null,
  );
}
