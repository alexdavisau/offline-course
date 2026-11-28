// GitHub sources (#/admin/sources, Plan 2e Task 5): add a repository
// (owner/name, an optional ref and folder), its write-only token
// ("Token set on <date> by <name>", Replace, Clear), Import now and the
// last check's result. A token is sent once and never shown again; the
// page only ever knows whether one is set. Names are set as text.

import * as api from "../api.js";
import { h, errorBox, confirmSheet, adminNav, when } from "../ui.js";
import { followJob, refusalView } from "./manage_courses.js";
import { courseHref } from "./manage_course.js";

/** What a source's token field says: never the token. */
export function tokenText(secret) {
  if (!secret || !secret.set) return "No token: fine for a public repository.";
  return `Token set on ${when(secret.set_at)}${secret.set_by ? ` by ${secret.set_by}` : ""}`;
}

/** The last check or import of a source, in words. */
export function lastResultText(s) {
  const r = s.last_result;
  if (!s.last_checked_at || !r) return "Not checked yet.";
  const at = `Last check ${when(s.last_checked_at)}`;
  if (r.ok === false) return `${at}: ${r.error}${r.reset ? `; GitHub's limit resets ${when(r.reset)}` : ""}`;
  const commit = r.commit ? ` at commit ${String(r.commit).slice(0, 7)}` : "";
  if (r.unchanged) return `${at}: unchanged${commit}`;
  const refused = (r.courses || []).filter((c) => c.outcome === "refused").map((c) => `${c.id} ${c.version}`);
  if (refused.length) return `${at}: fetched${commit}; refused ${refused.join(", ")} (see Updates)`;
  if (r.problems && r.problems.length) return `${at}: fetched${commit}, but it isn't a course package (see Updates)`;
  return `${at}: fetched${commit}`;
}

let fieldSeq = 0;

function tokenPart(s, ctx, redraw) {
  const msg = h("div", { "aria-live": "polite" });
  const id = `source-token-${s.id}-${++fieldSeq}`;
  // Masked, but never a login password: `new-password` and a non-password
  // name keep browsers and password managers from offering to save it.
  const input = h("input", { id, name: id, type: "password", autocomplete: "new-password", "data-1p-ignore": "true", "data-lpignore": "true", "data-form-type": "other", spellcheck: "false", autocapitalize: "off", maxlength: 255, placeholder: "github_pat_…" });
  const status = h("p", { class: "meta token-status" }, tokenText(s.secret));
  const replacing = () => s.secret.set;
  const cancel = h("button", { type: "button", onclick: () => close() }, "Cancel");
  const form = h(
    "form",
    {
      class: "token-form",
      hidden: s.secret.set || !s.can_manage,
      onsubmit: async (ev) => {
        ev.preventDefault();
        const token = input.value.trim();
        if (!token) return;
        msg.replaceChildren();
        try {
          const r = await api.setSourceToken(s.id, token);
          input.value = "";
          s.secret = r.secret;
          redraw();
        } catch (e) {
          msg.replaceChildren(errorBox(e));
        }
      },
    },
    h("label", { for: id }, replacing() ? "New token" : "Token"),
    h("div", { class: "inline-row" }, input, h("button", { type: "submit" }, "Save token")),
    replacing() ? h("div", { class: "card-actions" }, cancel) : null,
  );
  const replace = h("button", { type: "button", hidden: !s.secret.set || !s.can_manage, onclick: () => open() }, "Replace");
  const clear = h(
    "button",
    {
      type: "button",
      class: "danger",
      hidden: !s.secret.set || !s.can_manage,
      onclick: async () => {
        if (!(await confirmSheet({ title: `Clear the token of ${s.repo}?`, body: ["A private repository can't be fetched without one."], button: "Clear token", danger: true }))) return;
        try {
          const r = await api.clearSourceToken(s.id);
          s.secret = r.secret;
          redraw();
        } catch (e) {
          msg.replaceChildren(errorBox(e));
        }
      },
    },
    "Clear",
  );
  const actions = h("div", { class: "card-actions" }, replace, clear);
  function open() {
    form.hidden = false;
    actions.hidden = true;
    input.focus();
  }
  function close() {
    input.value = "";
    form.hidden = true;
    actions.hidden = false;
    msg.replaceChildren();
    replace.focus();
  }
  return h(
    "div",
    { class: "field token-field" },
    h("p", { class: "field-title" }, "Token (fine-grained, read-only Contents on this repository)"),
    status,
    form,
    actions,
    msg,
  );
}

function sourceCard(s, ctx, redraw) {
  const result = h("div", { class: "import-result", "aria-live": "polite" });
  const importNow = h(
    "button",
    {
      type: "button",
      class: "primary",
      disabled: !s.can_manage,
      onclick: async () => {
        importNow.disabled = true;
        result.replaceChildren(h("p", { class: "job-progress", role: "status" }, "Fetching from GitHub…"));
        try {
          const { job } = await api.importSource(s.id);
          await followJob(job, result, ctx);
          const fresh = (await api.sources()).sources.find((x) => x.id === s.id);
          if (fresh && ctx.live()) {
            Object.assign(s, fresh);
            last.textContent = lastResultText(s);
          }
        } catch (e) {
          if (ctx.live()) result.replaceChildren(refusalView(e));
          const fresh = await api.sources().then((x) => x.sources.find((y) => y.id === s.id)).catch(() => null);
          if (fresh && ctx.live()) last.textContent = lastResultText(Object.assign(s, fresh));
        } finally {
          importNow.disabled = !s.can_manage;
        }
      },
    },
    "Import now",
  );
  const msg = h("div", { "aria-live": "polite" });
  const remove = h(
    "button",
    {
      type: "button",
      class: "danger",
      disabled: !s.can_manage,
      onclick: async () => {
        if (!(await confirmSheet({ title: `Remove the source ${s.repo}?`, body: ["Its token is cleared. A source whose courses are still in the library can't be removed: remove those courses first."], button: "Remove source", danger: true }))) return;
        try {
          await api.removeSource(s.id);
          redraw(s.id);
        } catch (e) {
          msg.replaceChildren(errorBox(e));
        }
      },
    },
    "Remove source",
  );
  const last = h("p", { class: "meta last-result" }, lastResultText(s));
  const where = [s.ref ? `ref ${s.ref}` : "the default branch", s.path ? `folder ${s.path}` : null].filter(Boolean).join(", ");
  return h(
    "li",
    { class: "manage-card source-card", "data-source": s.id },
    h("h2", {}, s.repo),
    h("p", { class: "meta" }, `${where} · added by ${s.added_by || "someone"} ${when(s.added_at)}`),
    s.courses.length ? h("p", { class: "meta" }, "Courses: ", ...s.courses.flatMap((c, i) => [i ? ", " : "", h("a", { href: courseHref(c.id) }, c.id), c.removed ? " (removed)" : ""])) : null,
    last,
    tokenPart(s, ctx, () => redraw()),
    h("div", { class: "card-actions" }, importNow, remove),
    result,
    msg,
  );
}

export async function manageSourcesView(_params, ctx) {
  let list = (await api.sources()).sources;
  const area = h("ul", { class: "manage-list" });
  const draw = (removedId) => {
    if (removedId) list = list.filter((s) => s.id !== removedId);
    area.replaceChildren(...(list.length ? list.map((s) => sourceCard(s, ctx, draw)) : [h("li", { class: "meta" }, "No sources yet.")]));
  };
  const msg = h("div", { "aria-live": "polite" });
  const repo = h("input", { id: "src-repo", required: true, autocomplete: "off", autocapitalize: "off", spellcheck: "false", placeholder: "owner/name" });
  const ref = h("input", { id: "src-ref", autocomplete: "off", autocapitalize: "off", spellcheck: "false", placeholder: "main" });
  const path = h("input", { id: "src-path", autocomplete: "off", autocapitalize: "off", spellcheck: "false", placeholder: "modules" });
  const add = h(
    "form",
    {
      class: "manage-card",
      onsubmit: async (ev) => {
        ev.preventDefault();
        msg.replaceChildren();
        const body = { repo: repo.value.trim() };
        if (ref.value.trim()) body.ref = ref.value.trim();
        if (path.value.trim()) body.path = path.value.trim();
        try {
          const { source } = await api.addSource(body);
          list = [...list.filter((s) => s.id !== source.id), source];
          repo.value = ref.value = path.value = "";
          draw();
        } catch (e) {
          msg.replaceChildren(errorBox(e));
        }
      },
    },
    h("h2", {}, "Add a GitHub repository"),
    h("div", { class: "field" }, h("label", { for: "src-repo" }, "Repository (owner/name)"), repo),
    h("div", { class: "field-pair" }, h("div", { class: "field" }, h("label", { for: "src-ref" }, "Branch, tag or commit (optional)"), ref), h("div", { class: "field" }, h("label", { for: "src-path" }, "Folder (optional)"), path)),
    h("div", { class: "card-actions" }, h("button", { type: "submit", class: "primary" }, "Add source")),
    msg,
  );
  draw();
  return h(
    "section",
    { class: "page manage-page" },
    adminNav("sources", ctx.me),
    h("div", { class: "page-head" }, h("h1", {}, "Sources")),
    h("p", { class: "meta" }, "Courses kept in a GitHub repository. The server checks each one daily; new versions wait under Updates."),
    add,
    area,
  );
}
