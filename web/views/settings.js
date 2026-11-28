// Theme configurator (the server's Admin, Themes tab; the local app's
// theme page): pick, duplicate, edit, preview, save, export and import
// themes. Built-ins are read-only. On the server (Phase 15) it is also
// where the admin ticks each theme Enabled and sets who can use it (the
// course visibility editor's list), and makes one the default. The
// default is always enabled for everyone; new, duplicated and imported
// themes start not enabled.
// The form is the model: every edit regenerates the TOML here and asks the
// server to preview it. The preview's CSS variables go on the preview panel
// only (style.setProperty), never into a <style> element.

import * as api from "../api.js";
import { h, icon, errorBox, progressBar, projectBadge, adminNav } from "../ui.js";
import { appName } from "../theme_choice.js";
import { visibilityEditor, visState, visSummary, visChanged, knownPeople } from "./manage_course.js";

const COLOUR_TOKENS = ["ground", "surface", "raised", "line", "text", "muted", "accent", "on_accent", "xp", "pass", "fail"];
const CODE_TOKENS = ["keyword", "string", "number", "comment", "def", "builtin", "operator"];
const ROLES = ["display", "body", "mono"];
const LABELS = { on_accent: "on accent", xp: "XP", def: "definition", builtin: "built-in" };
const MODES = [
  ["dark", "Dark"],
  ["light", "Light"],
  ["both", "Both (follows the system)"],
];
const PREVIEW_DELAY = 250;
const HEX = /^#[0-9a-fA-F]{6}$/;
// Same-origin font files only: vendored families and uploaded theme fonts.
const FONT_URL = /^\/(vendor\/fonts|theme-assets\/[a-z0-9-]{1,40}\/fonts)\/[A-Za-z0-9_-]+(-latin-\d+-normal)?\.woff2$/;

const label = (t) => LABELS[t] || t;

// ---------- TOML ----------

/** A TOML basic string. */
function tomlString(s) {
  const esc = String(s).replace(/[\\"\u0000-\u001f\u007f]/g, (c) => {
    if (c === "\\") return "\\\\";
    if (c === '"') return '\\"';
    return `\\u${c.charCodeAt(0).toString(16).padStart(4, "0")}`;
  });
  return `"${esc}"`;
}

function tomlTable(name, keys, values) {
  return [`[${name}]`, ...keys.map((k) => `${k} = ${tomlString(values[k])}`)].join("\n");
}

/** theme.toml from the form model (the server's parsed theme shape). */
export function themeToml(m) {
  const parts = [
    [`name = ${tomlString(m.display_name)}`, `mode = ${tomlString(m.mode)}`, `radius = ${m.radius}`, `game = ${!!m.game}`].join("\n"),
    tomlTable("colours", COLOUR_TOKENS, m.colours),
  ];
  if (m.mode === "both") parts.push(tomlTable("colours_dark", COLOUR_TOKENS, m.colours_dark));
  parts.push(tomlTable("code", CODE_TOKENS, m.code));
  if (m.mode === "both") parts.push(tomlTable("code_dark", CODE_TOKENS, m.code_dark));
  parts.push(tomlTable("fonts", ROLES, m.fonts));
  return parts.join("\n\n") + "\n";
}

// ---------- live preview ----------

const loadedFaces = new Set();

/** The declarations of the first `:root { … }` block (and its dark twin when it applies). */
function rootVars(css) {
  const blocks = [];
  const first = css.match(/(?:^|\n):root \{\n([^}]*)\}/);
  if (first) blocks.push(first[1]);
  const dark = css.match(/@media \(prefers-color-scheme: dark\) \{\s*:root \{\n([^}]*)\}/);
  if (dark && window.matchMedia("(prefers-color-scheme: dark)").matches) blocks.push(dark[1]);
  const vars = [];
  for (const block of blocks) {
    for (const m of block.matchAll(/^\s*(--[a-z0-9-]+|color-scheme)\s*:\s*([^;\n]+);/gm)) vars.push([m[1], m[2].trim()]);
  }
  return vars;
}

/** Loads the preview's fonts through the FontFace API, same-origin URLs only. */
function loadFonts(css) {
  for (const m of css.matchAll(/@font-face \{ font-family: "([^"]+)"; font-weight: ([0-9 ]+); [^}]*src: url\(([^)]+)\)/g)) {
    const [, family, weight, url] = m;
    const key = `${family}|${weight}|${url}`;
    if (loadedFaces.has(key) || !FONT_URL.test(url) || !("FontFace" in window)) continue;
    loadedFaces.add(key);
    try {
      const face = new FontFace(family, `url(${url})`, { weight });
      document.fonts.add(face);
      face.load().catch(() => {});
    } catch {
      // A family name FontFace rejects: the fallback stack still applies.
    }
  }
}

function applyPreview(panel, css) {
  for (const p of [...panel.style]) if (p.startsWith("--")) panel.style.removeProperty(p);
  for (const [k, v] of rootVars(css)) {
    if (k === "color-scheme") panel.style.colorScheme = v;
    else panel.style.setProperty(k, v);
  }
  loadFonts(css);
}

/** The name the preview's header shows: the server's app name, whichever
 * theme (`siteName`); in the local app, the theme's own for a user theme
 * and "Training" for a built-in, as its header works it out. */
export function previewBrand(m, builtin, siteName = null) {
  if (siteName) return siteName;
  return builtin ? "Training" : m.display_name || "Training";
}

/** A mini library card, lesson header, goals card and buttons. */
function previewContent(m, logoUrl, builtin, siteName = null) {
  const goal = (state, text) =>
    h("li", { class: `goal goal-${state}` }, icon(`goal-${state}`, 20), h("span", { class: "goal-text" }, text));
  const brand = logoUrl ? h("img", { class: "logo", src: logoUrl, alt: "", width: 24, height: 24 }) : icon("mark", 24);
  return [
    h("div", { class: "pv-bar" }, brand, h("span", { class: "pv-brand" }, previewBrand(m, builtin, siteName)), m.game ? h("span", { class: "chip" }, icon("flame"), "3-day streak") : null),
    h(
      "article",
      { class: "card module-card is-progress" },
      h("div", { class: "card-top" }, h("span", { class: "tile tile-def", "aria-hidden": "true" }, "py"), h("span", { class: "tag tag-progress" }, "In progress")),
      h("div", { class: "card-text" }, h("h2", {}, "Python basics"), h("p", { class: "summary" }, "Variables, loops and functions, one small step at a time.")),
      h("div", { class: "card-foot" }, progressBar(6, 15, "Preview: 6 of 15 lessons done"), h("span", { class: "count" }, "6 / 15")),
    ),
    h(
      "div",
      { class: "lesson-meta" },
      h("p", { class: "crumbs" }, "Python basics › Lists"),
      h("div", { class: "chapter-strip", "aria-hidden": "true" }, h("span", { class: "strip-seg done" }), h("span", { class: "strip-seg done" }), h("span", { class: "strip-seg current" }), h("span", { class: "strip-seg" }), h("span", { class: "strip-star" }, icon("star", 18))),
      h("div", { class: "title-row" }, h("h2", { class: "pv-title" }, "Split the bill"), projectBadge(m.game ? 150 : 0)),
      h("p", { class: "pv-body" }, "Write ", h("code", {}, "split(total, people)"), " so everyone pays the same share."),
    ),
    h(
      "section",
      { class: "goals" },
      h("div", { class: "goals-head" }, h("h2", {}, "Goals"), h("span", { class: "count" }, "1 of 3")),
      h("ul", { class: "goal-list" }, goal("pass", "Returns a number"), goal("fail", "Rounds to cents"), goal("open", "Handles one person")),
    ),
    h("pre", { class: "pv-code cm-s-app" }, h("span", { class: "cm-keyword" }, "def"), " ", h("span", { class: "cm-def" }, "split"), "(total, people):\n    ", h("span", { class: "cm-comment" }, "# each pays the same"), "\n    ", h("span", { class: "cm-keyword" }, "return"), " ", h("span", { class: "cm-builtin" }, "round"), "(total ", h("span", { class: "cm-operator" }, "/"), " people, ", h("span", { class: "cm-number" }, "2"), ")"),
    h(
      "div",
      { class: "pv-buttons" },
      h("button", { type: "button", class: "primary", tabindex: "-1" }, "Check"),
      h("button", { type: "button", tabindex: "-1" }, "Hint"),
      h("button", { type: "button", class: "outline", tabindex: "-1" }, "Reset"),
    ),
  ];
}

// ---------- form pieces ----------

/** A colour token: a swatch picker and a hex field kept in step. */
function colourRow(set, token, value, onChange) {
  const id = `c-${set}-${token}`;
  const picker = h("input", { type: "color", id, value: HEX.test(value) ? value : "#000000", "aria-label": `${label(token)} colour picker` });
  const text = h("input", { type: "text", value, class: "hex", spellcheck: "false", maxlength: 7, "aria-label": `${label(token)} hex value` });
  picker.addEventListener("input", () => {
    text.value = picker.value.toUpperCase();
    onChange(text.value);
  });
  text.addEventListener("input", () => {
    if (HEX.test(text.value)) picker.value = text.value;
    onChange(text.value);
  });
  return h("div", { class: "colour-row" }, h("label", { for: id }, label(token)), picker, text);
}

function colourGrid(set, tokens, values, onChange) {
  return h(
    "div",
    { class: "colour-grid" },
    tokens.map((t) => colourRow(set, t, values[t], (v) => onChange(t, v))),
  );
}

function field(labelText, control, hint) {
  return h("div", { class: "field" }, h("label", { for: control.id }, labelText), control, hint ? h("p", { class: "meta" }, hint) : null);
}

function select(id, options, value) {
  const el = h("select", { id }, options.map(([v, t]) => h("option", { value: v }, t)));
  el.value = value;
  return el;
}

/** A theme folder name from free text: [a-z0-9-]{1,40}. */
function slug(s) {
  return (
    String(s)
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-+|-+$/g, "")
      .slice(0, 40) || "theme"
  );
}

function uniqueName(base, taken) {
  let n = slug(base);
  for (let i = 2; taken.has(n); i++) n = `${slug(base).slice(0, 36)}-${i}`;
  return n;
}

/** A WOFF2 upload's name: [A-Za-z0-9_-]+.woff2. */
function fontFileName(name) {
  const stem = name.replace(/\.woff2$/i, "").replace(/[^A-Za-z0-9_-]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 100);
  return `${stem || "font"}.woff2`;
}

function messageList(cls, items) {
  return h("ul", { class: cls }, items.map((t) => h("li", {}, t)));
}

// ---------- the screen ----------

/** The tags a theme carries in the list: built-in, the one in use (the
 * default, on the server), not enabled (server), broken. */
export function themeTags(t, server = false) {
  const tags = [];
  if (t.builtin) tags.push(["tag", "Built-in"]);
  if (t.active) tags.push(["tag tag-complete", server ? "Default" : "In use"]);
  if (server && t.access && !t.access.approved) tags.push(["tag", "Not enabled"]);
  if (t.error) tags.push(["tag tag-fail", "Broken"]);
  return tags;
}

/** The theme list, with `name` marked as the one being viewed; each links to `${base}?name=…`. */
function themePicker(list, name, server, base) {
  return h(
    "ul",
    { class: "theme-picker", "aria-label": "Themes" },
    list.map((t) =>
      h(
        "li",
        {},
        h(
          "a",
          { href: `${base}?name=${encodeURIComponent(t.name)}`, class: t.name === name ? "selected" : null, "aria-current": t.name === name ? "true" : null },
          h("span", { class: "theme-name" }, t.display_name),
          t.builtin ? null : h("span", { class: "meta" }, t.name),
          h("span", { class: "theme-tags" }, themeTags(t, server).map(([cls, text]) => h("span", { class: cls }, text))),
        ),
      ),
    ),
  );
}

/** A theme that cannot be loaded: the picker stays, with its problems. */
function brokenThemePage(list, active, name, err, base, nav) {
  const lines = err.diagnostics && err.diagnostics.length ? err.diagnostics : [err.message];
  return h(
    "section",
    { class: "page settings" },
    nav,
    h("div", { class: "page-head" }, h("h1", {}, "Theme"), h("p", { class: "meta" }, `In use: ${active.display_name}`)),
    h(
      "div",
      { class: "settings-grid" },
      h(
        "div",
        { class: "settings-side" },
        themePicker(list, name, false, base),
        h(
          "div",
          { class: "card readonly-note" },
          h("p", {}, `${name} cannot be used until its theme.toml is fixed. Edit themes/${name}/theme.toml in your data folder, then reload this page.`),
          h("div", { class: "diagnostics", role: "alert" }, h("div", { class: "banner" }, h("strong", {}, "This theme can't be used yet:"), messageList("", lines))),
        ),
      ),
    ),
  );
}

/** The app name (server role, Admin, Site name tab): one field, saved on its own. */
export function appNameCard(ctx) {
  const input = h("input", { id: "app-name", value: appName(ctx.theme), maxlength: 40, autocomplete: "off" });
  const status = h("p", { class: "meta", role: "status", "aria-live": "polite" });
  const save = h("button", { type: "submit", class: "primary" }, "Save name");
  return h(
    "form",
    {
      class: "card app-name-card",
      onsubmit: async (ev) => {
        ev.preventDefault();
        save.disabled = true;
        status.textContent = "";
        try {
          const r = await api.setAppName(input.value);
          input.value = r.app_name;
          status.textContent = "Saved.";
          await ctx.reloadTheme();
        } catch (e) {
          status.textContent = `Not saved: ${e.message}`;
        } finally {
          save.disabled = false;
        }
      },
    },
    field("App name", input, "Shown in the header, the browser tab, the sign-in page and on certificates, whichever theme someone uses. Up to 40 characters."),
    h("div", { class: "save-row" }, save),
    status,
  );
}

/** Shown over the editor when a theme's stored rule can't be read by this
 * version (`visibility: null`): it admits no learner until replaced. */
export const UNREADABLE_RULE = "This rule can't be read by this version; choose who may use it.";
/** The list's summary under that warning, until the list is touched. */
export const UNREADABLE_LIST_HINT = "Add people or groups, or leave the list empty for everyone.";

const readableRule = (r) => !!r && (r.mode === "all" || r.mode === "only");

/**
 * The body of a theme access save (spec section 4). `enabled` is the tick
 * box; `targets` the Who can use it list, where empty means everyone;
 * `stored` the rule as the server sent it (`null`: one this version can't
 * read); `touched` whether the admin changed the list. The list is sent
 * when the stored rule is everyone or a list, or once the admin has changed
 * it, so saving Enabled alone never overwrites an Except or unreadable
 * rule (the server keeps a field left out). An empty list goes as `all`,
 * never `Only([])`, which the default theme refuses.
 */
export function themeAccessBody(enabled, targets, stored, touched) {
  const body = { approved: enabled };
  if (readableRule(stored) || touched) body.visibility = targets.length ? { mode: "only", targets: targets.map((t) => ({ ...t })) } : { mode: "all" };
  return body;
}

/** A theme's Enabled tick box and Who can use it list (server role,
 * `detail.access`). The default is always enabled for everyone, so its
 * tick box is fixed, with a note, and there is nothing to save. */
export async function availabilityCard(name, detail, say, ctx) {
  const a = detail.access;
  if (a.default) {
    return h(
      "div",
      { class: "card availability-card" },
      h("h2", { class: "card-label" }, "Availability"),
      h("label", { class: "switch locked", for: "theme-enabled" }, Object.assign(h("input", { type: "checkbox", id: "theme-enabled" }), { checked: true, disabled: true }), h("span", {}, "Enabled")),
      h("p", { class: "meta" }, "This is the default theme, so it is enabled for everyone. Make another theme the default to restrict it."),
    );
  }
  const [groupList, names] = await Promise.all([api.groups().then((g) => g.groups).catch(() => []), knownPeople()]);
  const groupName = new Map(groupList.map((g) => [g.id, g.name]));
  const targetName = (t) => (t.user ? names.get(t.user) || "A person" : `the group ${groupName.get(t.group) || "that was removed"}`);
  let saved = { approved: !!a.approved, visibility: a.visibility === undefined ? null : a.visibility };
  let touched = false;
  const enabled = Object.assign(h("input", { type: "checkbox", id: "theme-enabled" }), { checked: saved.approved });
  const save = h("button", { type: "button", class: "primary", disabled: true }, "Save availability");
  const msg = h("div", { "aria-live": "polite" });
  const warning = h("p", { class: "banner rule-unreadable", role: "alert", hidden: saved.visibility !== null }, UNREADABLE_RULE);
  const keptNote = Object.assign(h("p", { class: "meta" }, "Unticked, nobody can choose it. The list is kept, so ticking it again restores it."), { hidden: saved.approved });
  const who = h("div", { class: "theme-who" });
  // The list editor; none while a stored Except rule is shown as its text.
  let editor = null;
  const targets = () => (editor ? editor.value().targets : []);
  const ruleChanged = () => (readableRule(saved.visibility) ? visChanged(editor.value(), saved.visibility) : touched);
  const changed = () => enabled.checked !== saved.approved || ruleChanged();
  const refresh = () => {
    save.disabled = !changed();
    keptNote.hidden = enabled.checked;
  };
  const showList = (rule) => {
    editor = visibilityEditor({
      rule,
      groups: groupList,
      names,
      ctx,
      listOnly: true,
      legend: "Who can use it",
      what: "use this theme",
      onChange: () => {
        touched = true;
        refresh();
      },
    });
    who.replaceChildren(editor.el);
    unreadableHint();
  };
  // An unreadable stored rule starts the list empty, whose summary would say
  // everyone under a warning that it admits nobody: until the list is
  // touched, the line says what an empty list does instead.
  const unreadableHint = () => {
    if (editor && saved.visibility === null && !touched) editor.summary.textContent = UNREADABLE_LIST_HINT;
  };
  if (saved.visibility && saved.visibility.mode === "except") {
    const replace = h(
      "button",
      {
        type: "button",
        onclick: () => {
          // Choosing a list is the change: Save then sends it, even empty.
          touched = true;
          showList(null);
          refresh();
        },
      },
      "Replace with a list",
    );
    const summary = visSummary(visState(saved.visibility), targetName, "use this theme");
    who.append(h("fieldset", { class: "choices visibility-editor" }, h("legend", {}, "Who can use it"), h("div", { class: "except-box" }, h("p", { class: "vis-summary" }, summary), replace)));
  } else {
    showList(saved.visibility);
  }
  enabled.addEventListener("change", refresh);
  save.addEventListener("click", async () => {
    msg.replaceChildren();
    save.disabled = true;
    try {
      const r = await api.setThemeAccess(name, themeAccessBody(enabled.checked, targets(), saved.visibility, touched));
      saved = { approved: r.approved, visibility: r.visibility === undefined ? null : r.visibility };
      touched = false;
      warning.hidden = saved.visibility !== null;
      unreadableHint();
      msg.replaceChildren(h("p", { class: "meta" }, "Saved."));
      say(r.approved ? `${detail.theme.display_name} is enabled.` : `${detail.theme.display_name} is not enabled, so nobody can choose it.`);
    } catch (e) {
      msg.replaceChildren(errorBox(e));
      save.disabled = false;
    }
  });
  return h(
    "div",
    { class: "card availability-card" },
    h("h2", { class: "card-label" }, "Availability"),
    h("label", { class: "switch", for: "theme-enabled" }, enabled, h("span", {}, "Enabled")),
    h("p", { class: "meta" }, "Ticked: people can choose it in their profile."),
    warning,
    who,
    keptNote,
    h("div", { class: "card-actions" }, save),
    msg,
  );
}

/**
 * The theme page. `base` is its own route, which every theme link and hash
 * change uses: `#/admin/themes` on the server, under the Admin tabs.
 */
export async function settingsView({ name: wanted, base = "#/settings/theme" }, ctx) {
  const server = !!(ctx.me && ctx.me.role === "server");
  const nav = server ? adminNav("themes", ctx.me) : null;
  const list = await api.themes();
  const active = list.find((t) => t.active) || list[0];
  const name = wanted && list.some((t) => t.name === wanted) ? wanted : active.name;
  let detail;
  try {
    detail = await api.themeDetail(name);
  } catch (e) {
    if (e.status !== 422) throw e;
    return brokenThemePage(list, active, name, e, base, nav);
  }
  const taken = new Set(list.map((t) => t.name));
  const builtin = detail.builtin;
  const m = structuredClone(detail.theme);
  let logoUrl = detail.logo_url;

  const page = h("section", { class: "page settings" });
  if (nav) page.append(nav);
  page.append(h("div", { class: "page-head" }, h("h1", {}, "Theme"), h("p", { class: "meta" }, `${server ? "Default" : "In use"}: ${active.display_name}`)));
  // The server's app name, whichever theme: the header's, and the preview's.
  const siteName = server ? appName(ctx.theme) : null;

  // ----- picker -----
  const picker = themePicker(list, name, server, base);

  const status = h("p", { class: "status-line", role: "status" });
  const say = (text, isError) => {
    status.textContent = text;
    status.classList.toggle("error", !!isError);
  };

  // ----- duplicate -----
  const dupName = h("input", { id: "dup-name", value: uniqueName(`${name}-copy`, taken), maxlength: 40, pattern: "[a-z0-9\\-]{1,40}", spellcheck: "false" });
  const dupForm = h(
    "form",
    {
      class: "inline-form",
      hidden: true,
      onsubmit: async (ev) => {
        ev.preventDefault();
        const target = dupName.value.trim();
        if (!/^[a-z0-9-]{1,40}$/.test(target)) return say("Theme names use only a–z, 0–9 and - (1 to 40 characters).", true);
        if (taken.has(target)) return say(`A theme called ${target} already exists.`, true);
        try {
          // The server copies the TOML, logo and fonts, named "<old> copy".
          await api.duplicateTheme(name, target);
          location.hash = `${base}?name=${encodeURIComponent(target)}`;
        } catch (e) {
          say(e.diagnostics.length ? e.diagnostics.join("\n") : e.message, true);
        }
      },
    },
    field("New theme name", dupName, "Lower-case letters, digits and hyphens. This is its folder name."),
    h("button", { type: "submit", class: "primary" }, "Create copy"),
  );

  // ----- import -----
  const importFile = h("input", { type: "file", accept: ".json,application/json", hidden: true });
  const importAs = h("input", { id: "import-as", maxlength: 40, spellcheck: "false" });
  let pendingDoc = null;
  const importRetry = h(
    "form",
    {
      class: "inline-form",
      hidden: true,
      onsubmit: (ev) => {
        ev.preventDefault();
        if (pendingDoc) doImport({ ...pendingDoc, name: importAs.value.trim() });
      },
    },
    field("Import it as", importAs),
    h("button", { type: "submit", class: "primary" }, "Import"),
  );
  async function doImport(doc) {
    try {
      const r = await api.importTheme(doc);
      location.hash = `${base}?name=${encodeURIComponent(r.name)}`;
    } catch (e) {
      if (e.status === 409 || /reserved/.test(e.message)) {
        pendingDoc = doc;
        importAs.value = uniqueName(`${doc.name}-2`, taken);
        importRetry.hidden = false;
        say(`${e.message}. Choose another name.`, true);
      } else {
        say(e.diagnostics.length ? e.diagnostics.join("\n") : e.message, true);
      }
    }
  }
  importFile.addEventListener("change", async () => {
    const f = importFile.files[0];
    importFile.value = "";
    if (!f) return;
    let doc;
    try {
      doc = JSON.parse(await f.text());
    } catch {
      return say(`${f.name} is not a theme export (expected JSON).`, true);
    }
    if (!doc || typeof doc !== "object") return say(`${f.name} is not a theme export.`, true);
    if (typeof doc.name !== "string") doc.name = slug(f.name.replace(/\.theme\.json$|\.json$/i, ""));
    doImport(doc);
  });

  const actions = h(
    "div",
    { class: "theme-actions" },
    h(
      "button",
      {
        type: "button",
        class: detail.active ? null : "primary",
        disabled: detail.active,
        onclick: async () => {
          try {
            await api.useTheme(name);
            await ctx.reloadTheme();
          } catch (e) {
            say(e.message, true);
          }
        },
      },
      detail.active ? (server ? "Default" : "In use") : server ? "Make default" : "Use this theme",
    ),
    h(
      "button",
      {
        type: "button",
        onclick: () => {
          dupForm.hidden = !dupForm.hidden;
          if (!dupForm.hidden) dupName.focus();
        },
      },
      "Duplicate to edit",
    ),
    h("a", { class: "button", href: api.exportThemeUrl(name), download: `${name}.theme.json` }, "Export"),
    h("button", { type: "button", onclick: () => importFile.click() }, "Import…"),
    importFile,
  );

  // ----- preview panel -----
  const panel = h("div", { class: "theme-preview", role: "region", "aria-label": "Theme preview" });
  const renderPanel = () => panel.replaceChildren(...previewContent(m, logoUrl, builtin, siteName));
  renderPanel();

  const warnings = h("div", { class: "warnings", role: "status", "aria-live": "polite" });
  const diagnostics = h("div", { class: "diagnostics", role: "alert" });

  function showResult(r) {
    if (r.ok) applyPreview(panel, r.css);
    diagnostics.replaceChildren(r.diagnostics.length ? h("div", { class: "banner" }, h("strong", {}, "This theme can't be saved yet:"), messageList("", r.diagnostics)) : "");
    warnings.replaceChildren(
      r.warnings.length
        ? h(
            "div",
            { class: "contrast-warnings" },
            h("strong", {}, r.warnings.length === 1 ? "1 contrast warning" : `${r.warnings.length} contrast warnings`),
            h("p", { class: "meta" }, "Text should reach 4.5:1 against its background, and icons and ticks 3:1 (WCAG AA)."),
            messageList("", r.warnings),
          )
        : "",
    );
  }

  let previewSeq = 0;
  let timer;
  let dirty = false;
  const saveButton = h("button", { type: "submit", class: "primary" }, "Save");
  const dirtyNote = h("span", { class: "meta", hidden: true }, "Unsaved changes");

  async function runPreview() {
    const seq = ++previewSeq;
    try {
      const r = await api.previewTheme(name, themeToml(m));
      if (seq === previewSeq && ctx.live()) showResult(r);
    } catch (e) {
      if (seq === previewSeq) say(e.message, true);
    }
  }
  function edited() {
    dirty = true;
    dirtyNote.hidden = false;
    renderPanel();
    clearTimeout(timer);
    timer = setTimeout(runPreview, PREVIEW_DELAY);
  }
  ctx.onLeave(() => clearTimeout(timer));

  // ----- availability (server role) -----
  const availability = server && detail.access ? await availabilityCard(name, detail, say, ctx) : null;

  // ----- editor (user themes) -----
  let editor;
  if (builtin) {
    editor = h(
      "div",
      { class: "card readonly-note" },
      h("p", {}, `${detail.theme.display_name} is a built-in theme, so it is read-only. Duplicate it to make your own version.`),
    );
  } else {
    const uploadedFonts = [];
    const fontOptions = () => {
      const opts = [["system", "System"], ...detail.families.map((f) => [f, f])];
      for (const r of ROLES) if (m.fonts[r].startsWith("fonts/") && !opts.some(([v]) => v === m.fonts[r])) opts.push([m.fonts[r], `Uploaded: ${m.fonts[r].slice(6)}`]);
      for (const f of uploadedFonts) if (!opts.some(([v]) => v === f)) opts.push([f, `Uploaded: ${f.slice(6)}`]);
      return opts;
    };
    const fontSelects = ROLES.map((r) => {
      const s = select(`font-${r}`, fontOptions(), m.fonts[r]);
      s.addEventListener("change", () => {
        m.fonts[r] = s.value;
        edited();
      });
      return s;
    });
    const refreshFontOptions = () =>
      fontSelects.forEach((s, i) => {
        s.replaceChildren(...fontOptions().map(([v, t]) => h("option", { value: v }, t)));
        s.value = m.fonts[ROLES[i]];
      });

    const displayName = h("input", { id: "display-name", value: m.display_name, maxlength: 60 });
    displayName.addEventListener("input", () => {
      m.display_name = displayName.value;
      edited();
    });

    const mode = select("mode", MODES, m.mode);
    const darkBox = h("div");
    const codeDarkBox = h("div");
    const renderDark = () => {
      darkBox.replaceChildren(
        m.mode === "both"
          ? h(
              "fieldset",
              {},
              h("legend", {}, "Dark colours"),
              colourGrid("dark", COLOUR_TOKENS, m.colours_dark, (t, v) => {
                m.colours_dark[t] = v;
                edited();
              }),
            )
          : "",
      );
      codeDarkBox.replaceChildren(
        m.mode === "both"
          ? h(
              "div",
              {},
              h("h3", { class: "sub" }, "Dark code colours"),
              colourGrid("code-dark", CODE_TOKENS, m.code_dark, (t, v) => {
                m.code_dark[t] = v;
                edited();
              }),
            )
          : "",
      );
    };
    mode.addEventListener("change", () => {
      m.mode = mode.value;
      if (m.mode === "both") {
        m.colours_dark = m.colours_dark || { ...m.colours };
        m.code_dark = m.code_dark || { ...m.code };
      } else {
        m.colours_dark = null;
        m.code_dark = null;
      }
      renderDark();
      edited();
    });
    renderDark();

    const radius = h("input", { type: "range", id: "radius", min: 0, max: 32, step: 1, value: m.radius });
    const radiusOut = h("output", { for: "radius" }, `${radius.value}px`);
    radius.addEventListener("input", () => {
      m.radius = Number(radius.value);
      radiusOut.textContent = `${m.radius}px`;
      edited();
    });

    const game = h("input", { type: "checkbox", id: "game", role: "switch", checked: m.game });
    game.addEventListener("change", () => {
      m.game = game.checked;
      edited();
    });

    const fontFile = h("input", { type: "file", id: "font-file", accept: ".woff2,font/woff2" });
    fontFile.addEventListener("change", async () => {
      const f = fontFile.files[0];
      fontFile.value = "";
      if (!f) return;
      const file = fontFileName(f.name);
      try {
        await api.uploadFont(name, file, f);
        uploadedFonts.push(`fonts/${file}`);
        refreshFontOptions();
        say(`Uploaded ${file}. Choose it in a font list above.`);
      } catch (e) {
        say(e.message, true);
      }
    });

    const logoImg = h("img", { class: "logo-current", alt: "Current logo", width: 48, height: 48, hidden: !logoUrl, src: logoUrl || null });
    const logoFile = h("input", { type: "file", id: "logo-file", accept: "image/png,image/webp" });
    logoFile.addEventListener("change", async () => {
      const f = logoFile.files[0];
      logoFile.value = "";
      if (!f) return;
      try {
        const r = await api.uploadLogo(name, f);
        logoUrl = `${r.logo_url}?v=${Date.now()}`;
        logoImg.src = logoUrl;
        logoImg.hidden = false;
        renderPanel();
        say("Logo uploaded.");
        if (detail.active) await ctx.reloadTheme();
      } catch (e) {
        say(e.message, true);
      }
    });

    const form = h(
      "form",
      {
        class: "theme-form",
        onsubmit: async (ev) => {
          ev.preventDefault();
          saveButton.disabled = true;
          try {
            await api.saveTheme(name, themeToml(m));
            dirty = false;
            dirtyNote.hidden = true;
            say("Saved.");
            if (detail.active) await ctx.reloadTheme();
          } catch (e) {
            if (e.diagnostics.length) showResult({ ok: false, diagnostics: e.diagnostics, warnings: [] });
            say(e.message, true);
          } finally {
            saveButton.disabled = false;
          }
        },
      },
      field("Display name", displayName, server ? "The theme's name in the theme lists. The app name is set above." : "Shown in the header when this theme is in use."),
      field("Mode", mode),
      h("fieldset", {}, h("legend", {}, "Colours"), colourGrid("light", COLOUR_TOKENS, m.colours, (t, v) => {
        m.colours[t] = v;
        edited();
      })),
      darkBox,
      warnings,
      h(
        "details",
        { class: "code-colours" },
        h("summary", {}, "Code colours"),
        colourGrid("code", CODE_TOKENS, m.code, (t, v) => {
          m.code[t] = v;
          edited();
        }),
        codeDarkBox,
      ),
      h(
        "fieldset",
        {},
        h("legend", {}, "Fonts"),
        h("div", { class: "font-grid" }, ROLES.map((r, i) => field({ display: "Headings", body: "Body text", mono: "Code" }[r], fontSelects[i]))),
        field("Upload a WOFF2 font", fontFile, "Up to 1 MB. It then appears in the font lists."),
      ),
      h(
        "fieldset",
        {},
        h("legend", {}, "Shape and extras"),
        h("div", { class: "field" }, h("label", { for: "radius" }, "Corner radius"), h("div", { class: "range-row" }, radius, radiusOut)),
        h("label", { class: "switch", for: "game" }, game, h("span", {}, "Game features (XP, levels and streaks)")),
        h("div", { class: "field" }, h("label", { for: "logo-file" }, "Logo"), h("div", { class: "logo-row" }, logoImg, logoFile), h("p", { class: "meta" }, "PNG or WebP, up to 512 KB.")),
      ),
      diagnostics,
      h("div", { class: "save-row" }, saveButton, dirtyNote),
    );
    editor = form;
  }

  page.append(
    h(
      "div",
      { class: "settings-grid" },
      h("div", { class: "settings-side" }, picker, actions, dupForm, importRetry, status, availability, editor),
      h("div", { class: "preview-col" }, h("h2", { class: "card-label" }, builtin ? "Preview" : "Live preview"), panel),
    ),
  );

  // Built-ins have no form: their warnings sit under the read-only note.
  if (builtin) editor.append(warnings, diagnostics);
  // Paint the preview from the server once.
  runPreview();
  const guard = (ev) => {
    if (dirty) ev.preventDefault();
  };
  window.addEventListener("beforeunload", guard);
  ctx.onLeave(() => window.removeEventListener("beforeunload", guard));
  return page;
}
