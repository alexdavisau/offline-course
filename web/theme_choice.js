// The app name and a person's theme (Phase 15, Theme_Choice_Design).
// `/api/theme` gives the theme the server worked out for whoever is
// signed in, the admin's `app_name`, and the themes they may use
// (`eligible`, the default first). The name never follows the theme.

import { h } from "./ui.js";

const HEX = /^#[0-9a-fA-F]{6}$/;

/** The app's name: the server's `app_name` (the local app's is worked out
 * there too), or "Training" before it has answered. */
export function appName(theme) {
  const name = theme && typeof theme.app_name === "string" ? theme.app_name.trim() : "";
  return name || "Training";
}

/** Puts the app name in the header brand (after `logo`) and the browser title. */
export function showAppName(theme, brand, logo, doc = globalThis.document) {
  const name = appName(theme);
  brand.replaceChildren(logo, h("span", {}, name));
  doc.title = name;
  return name;
}

/** The themes the picker offers: `eligible` entries with a name. */
function choices(theme) {
  return theme && Array.isArray(theme.eligible) ? theme.eligible.filter((t) => t && typeof t.name === "string") : [];
}

/** A small sample of a theme's colours, set through the CSSOM. */
function swatch(t) {
  const el = h("span", { class: "theme-swatch", "aria-hidden": "true" });
  const s = t.swatch || {};
  const ground = HEX.test(s.ground) ? s.ground : null;
  const accent = HEX.test(s.accent) ? s.accent : null;
  if (ground) el.style.background = ground;
  if (accent) el.style.borderColor = accent;
  const dot = h("span", { class: "theme-swatch-dot" });
  if (accent) dot.style.background = accent;
  el.append(dot);
  return el;
}

/** What the person has now: their choice, or the default (`null`). */
function picked(theme, chosen) {
  const list = choices(theme);
  return chosen && list.some((t) => t.name === chosen) ? chosen : null;
}

/**
 * The theme picker for the profile's Theme card (whose heading names it,
 * so its legend is for screen readers only): one radio per theme the
 * person may use, each with a swatch; the default saves `null` (follow the
 * site default). Shown only with two or more. With a saved choice that
 * isn't available any more, it says so, with only the default left too
 * (then the note alone); otherwise one theme gives `null`. The choice is
 * kept until they pick another. `onPick(name | null)` saves.
 * Returns `{el, show(chosen)}`.
 */
export function themePicker({ theme, chosen = null, onPick }) {
  const list = choices(theme);
  if (!list.length) return null;
  const def = theme.default || list[0].name;
  const defName = (list.find((t) => t.name === def) || list[0]).display_name || def;
  const gone = (c) => !!c && !list.some((t) => t.name === c);
  const noteText = () => `Your chosen theme isn't available to you any more; you're on ${defName}.`;
  const note = h("p", { class: "meta theme-unavailable", role: "status" });
  if (list.length < 2) {
    // One theme: no picker. A saved choice that stopped being available
    // still gets its note, on its own, until it is cleared.
    if (!gone(chosen)) return null;
    const show = (c) => {
      note.hidden = !gone(c);
      note.textContent = gone(c) ? noteText() : "";
    };
    show(chosen);
    return { el: note, show };
  }
  const radios = list.map((t) => {
    const id = `pref-theme-${t.name}`;
    const input = h("input", { type: "radio", id, name: "pref-theme", value: t.name });
    input.addEventListener("change", () => {
      if (input.checked) onPick(t.name === def ? null : t.name);
    });
    const label = h("label", { class: "choice theme-choice", for: id }, input, swatch(t), h("span", {}, t.display_name || t.name), t.name === def ? h("span", { class: "meta" }, " (default)") : null);
    return { input, label, name: t.name };
  });
  const show = (c) => {
    const now = picked(theme, c) || def;
    for (const r of radios) r.input.checked = r.name === now;
    // The server's eligible list decides: a saved name outside it is unavailable.
    note.hidden = !gone(c);
    note.textContent = gone(c) ? noteText() : "";
  };
  show(chosen);
  const el = h("fieldset", { class: "choices theme-picker-pref" }, h("legend", { class: "visually-hidden" }, "Theme"), ...radios.map((r) => r.label), note);
  return { el, show };
}
