// Terry avatars (Avatars_Design sections 3 and 4): the picker in the
// preferences card, the image in the header and on My progress, the strip
// of every avatar, and the pass panel's "New avatar" line. Everything
// shown comes from /api/progress (`avatar`, `avatars`) or a check reply
// (`new_avatars`). The art is shown with <img>, never inlined, so nothing
// in an SVG can run.

import * as api from "./api.js";
import { h } from "./ui.js";

/** The avatar shown when nothing else is known. */
export const DEFAULT_AVATAR = "terry";

/** Where an avatar's art is served. */
export function avatarSrc(id) {
  return `/avatars/${encodeURIComponent(id)}.svg`;
}

/** An avatar's round image. `alt` is "" when its name is shown beside it. */
export function avatarImg(id, { size = 28, alt = "", cls = "" } = {}) {
  return h("img", { class: `avatar${cls ? ` ${cls}` : ""}`, src: avatarSrc(id), alt, width: size, height: size, draggable: "false" });
}

/** The avatar to show for saved `prefs`: the stored choice when the
 * summary lists it (the picker only offers listed ones), Terry when there
 * is none, else what the server resolved it to (`summary.avatar`: a
 * choice that now reads as locked, or Terry for an id it doesn't know). */
export function chosenAvatar(prefs, summary) {
  const id = prefs && prefs.avatar;
  if (!id) return DEFAULT_AVATAR;
  const listed = summary && Array.isArray(summary.avatars) && summary.avatars.some((a) => a.id === id);
  if (listed) return id;
  return (summary && summary.avatar) || DEFAULT_AVATAR;
}

/** An avatar's name from the summary's list; "Terry" when it isn't there. */
export function avatarName(id, summary) {
  const a = summary && Array.isArray(summary.avatars) ? summary.avatars.find((x) => x.id === id) : null;
  return a ? a.name : "Terry";
}

/** The avatars to show: with the game layer off, only the unlocked ones
 * and no rules (the server already does this for a learner's own switch;
 * this covers a theme without the game layer). */
export function visibleAvatars(avatars, game) {
  const list = Array.isArray(avatars) ? avatars : [];
  return game ? list : list.filter((a) => a.unlocked).map(({ rule: _rule, ...a }) => a);
}

/**
 * The picker: a row of round tiles, one button each. Unlocked tiles pick
 * that avatar (the current one is pressed); locked ones are aria-disabled,
 * still focusable, and say how to unlock them. `onPick(id)` saves the choice. Returns `{el, show}`;
 * `show(id)` marks another as current.
 */
export function avatarPicker({ avatars, current, game, onPick }) {
  const list = visibleAvatars(avatars, game);
  const tiles = list.map((a) => {
    const label = a.unlocked ? a.name : `${a.name}, locked. ${a.rule || ""}`.trim();
    const tile = h(
      "button",
      {
        type: "button",
        class: `avatar-tile${a.unlocked ? "" : " locked"}`,
        "aria-label": label,
        title: label,
        // Not `disabled`: Tab still reaches a locked tile, so its name
        // (with the rule) is read out; a click on it does nothing.
        "aria-disabled": a.unlocked ? null : "true",
        "data-avatar": a.id,
        onclick: () => {
          if (a.unlocked) onPick(a.id);
        },
      },
      avatarImg(a.id, { size: 56 }),
      h("span", { class: "avatar-tile-name", "aria-hidden": "true" }, a.unlocked ? a.name : a.rule || a.name),
    );
    return { a, tile };
  });
  const show = (id) => {
    for (const { a, tile } of tiles) {
      const on = a.id === id;
      // A choice that now reads as locked still shows as the current one.
      tile.className = `avatar-tile${a.unlocked ? "" : " locked"}${on ? " current" : ""}`;
      if (a.unlocked) tile.setAttribute("aria-pressed", on ? "true" : "false");
    }
  };
  show(current);
  const el = h(
    "div",
    { class: "avatar-picker" },
    h("span", { class: "avatar-picker-label", id: "avatar-picker-label" }, "Avatar"),
    h("div", { class: "avatar-row", role: "group", "aria-labelledby": "avatar-picker-label" }, tiles.map((t) => t.tile)),
  );
  return { el, show };
}

/** My progress: every avatar, unlocked or locked with its rule (game on only). */
export function avatarStrip(avatars, current) {
  const list = Array.isArray(avatars) ? avatars : [];
  return h(
    "div",
    { class: "card avatar-strip" },
    h("h2", {}, "Avatars"),
    h(
      "ul",
      { class: "avatar-list" },
      list.map((a) =>
        h(
          "li",
          { class: `avatar-item${a.unlocked ? "" : " locked"}${a.id === current ? " current" : ""}` },
          avatarImg(a.id, { size: 56 }),
          h("span", { class: "avatar-item-name" }, a.name),
          h("span", { class: "muted avatar-item-rule" }, a.id === current ? "In use" : a.unlocked ? "Unlocked" : a.rule),
        ),
      ),
    ),
  );
}

/**
 * The pass panel's line for each avatar this pass unlocked: "New avatar:
 * Teacher Terry" and a Use it button that saves it as the preference.
 * Nothing with the game layer off or when the pass unlocked none.
 * `save` and `onSaved` default to /api/prefs and the page's `onPrefs`.
 */
export function newAvatarLines(out, ctx, save = api.savePrefs) {
  if (!(ctx && ctx.theme && ctx.theme.game) || !out || !Array.isArray(out.new_avatars)) return [];
  return out.new_avatars.map((a) => {
    const status = h("span", { class: "muted pass-avatar-status", role: "status", "aria-live": "polite" });
    const use = h(
      "button",
      {
        type: "button",
        class: "outline pass-avatar-use",
        "aria-label": `Use ${a.name} as your avatar`,
        onclick: async () => {
          use.disabled = true;
          status.textContent = "Saving…";
          try {
            // Only the key that changes: the save merges into the rest.
            const saved = await save({ avatar: a.id });
            use.hidden = true;
            status.textContent = "Now your avatar";
            if (ctx.onPrefs) ctx.onPrefs(saved);
          } catch (e) {
            use.disabled = false;
            status.textContent = `Not saved: ${e.message}`;
          }
        },
      },
      "Use it",
    );
    return h("div", { class: "pass-avatar" }, avatarImg(a.id, { size: 40 }), h("span", { class: "pass-avatar-text" }, `New avatar: ${a.name}`), use, status);
  });
}
