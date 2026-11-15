// The account page (#/account, server role): who is signed in, their
// preferences, their devices (phone app and local app), pairing the local
// app, and signing out.

import * as api from "../api.js";
import { h, icon } from "../ui.js";
import { PROGRESS_REMINDER } from "./insights_format.js";
import { OS_NAMES, OS_LABELS, detectedLabel, appOsLabel } from "../practice_os.js";
import { avatarPicker, chosenAvatar } from "../avatars.js";
import { themePicker } from "../theme_choice.js";

/** Shown where a pairing address would be, when the server has no https:// one. */
export const NO_HTTPS = "This server has no https:// address, so a computer can't pair with it yet.";

const FONT_SIZES = [12, 13, 14, 15, 16, 17, 18, 20, 22, 24];

/**
 * "Doing it on" (design section 3.5): the OS the learner practises on
 * ("Detect automatically" stores none) and "I'm practising on a different
 * computer". `appOs` (`/api/me`'s or a lesson tool's `app_os`, the local
 * app only) adds which OS the app itself runs on, which a direct tool check
 * needs to match. `onChange` gets each change as the key it stores; `show`
 * puts stored preferences back on the controls. Returns `{el, show}`.
 */
export function practiceOsControl({ prefs, appOs = null, nav = globalThis.navigator, onChange }) {
  const os = h(
    "select",
    { id: "pref-os" },
    h("option", { value: "" }, `Detect automatically (${detectedLabel(nav)})`),
    OS_NAMES.map((name) => h("option", { value: name }, OS_LABELS[name])),
  );
  const other = h("input", { type: "checkbox", id: "pref-other-computer" });
  const show = (p) => {
    os.value = p && OS_NAMES.includes(p.practice_os) ? p.practice_os : "";
    other.checked = !!p && p.other_computer === true;
  };
  show(prefs);
  os.addEventListener("change", () => onChange({ practice_os: os.value || null }));
  other.addEventListener("change", () => onChange({ other_computer: other.checked }));
  const runsOn = appOsLabel(appOs);
  const el = h(
    "div",
    { class: "practice-os" },
    h("div", { class: "font-row" }, h("label", { for: "pref-os" }, "Doing it on"), os),
    h("label", { class: "switch", for: "pref-other-computer" }, other, "I'm practising on a different computer"),
    runsOn ? h("p", { class: "meta" }, `This app runs on ${runsOn}.`) : null,
  );
  return { el, show };
}

/** The preference controls, each saving on change. `prefs` is /api/prefs;
 * `onSaved` applies what was kept. `note` says where they are kept.
 * `appOs` is the local app's OS (`/api/me`'s `os`), for the "doing it on"
 * control. `avatars` is `{summary, game}` (/api/progress and whether the
 * game layer is on) for the avatar picker, which is left out without it.
 * `theme` is /api/theme, for the theme picker (server role), which shows
 * only when the person may use two or more themes.
 * The local app's profiles page uses it too. */
export function prefsCard(prefs, onSaved, note = "Kept with your account, on every device you sign in on.", appOs = null, avatars = null, theme = null) {
  let current = { game: null, editor_font_px: null, reduced_motion: null, practice_os: null, other_computer: false, ...prefs };
  const status = h("p", { class: "meta", role: "status", "aria-live": "polite" });
  const game = h("input", { type: "checkbox", id: "pref-game", role: "switch", checked: current.game !== false });
  const motion = h("input", { type: "checkbox", id: "pref-motion", role: "switch", checked: current.reduced_motion === true });
  const font = h(
    "select",
    { id: "pref-font" },
    h("option", { value: "" }, "Default"),
    FONT_SIZES.map((px) => h("option", { value: String(px) }, `${px} px`)),
  );
  font.value = current.editor_font_px ? String(current.editor_font_px) : "";
  const doingOn = practiceOsControl({ prefs: current, appOs, onChange: (change) => save(change) });
  const summary = avatars && avatars.summary;
  const picker =
    summary && Array.isArray(summary.avatars) && summary.avatars.length
      ? avatarPicker({ avatars: summary.avatars, current: chosenAvatar(current, summary), game: avatars.game, onPick: (id) => save({ avatar: id }) })
      : null;
  const themes = theme ? themePicker({ theme, chosen: current.theme || null, onPick: (name) => save({ theme: name }) }) : null;
  const show = (p) => {
    if (picker) picker.show(chosenAvatar(p, summary));
    if (themes) themes.show(p.theme || null);
    game.checked = p.game !== false;
    motion.checked = p.reduced_motion === true;
    font.value = p.editor_font_px ? String(p.editor_font_px) : "";
    doingOn.show(p);
  };
  async function save(change) {
    // Taken at once, so a second change made before this one is saved
    // builds on it rather than undoing it.
    const before = current;
    current = { ...current, ...change };
    status.textContent = "Saving…";
    try {
      current = await api.savePrefs(current);
      status.textContent = "Saved";
      if (picker) picker.show(chosenAvatar(current, summary));
      if (themes) themes.show(current.theme || null);
      onSaved(current);
    } catch (e) {
      current = before;
      show(current);
      status.textContent = `Not saved: ${e.message}`;
    }
  }
  // Ticked follows the theme; unticked turns XP and levels off for you only.
  game.addEventListener("change", () => save({ game: game.checked ? null : false }));
  motion.addEventListener("change", () => save({ reduced_motion: motion.checked ? true : null }));
  font.addEventListener("change", () => save({ editor_font_px: font.value ? Number(font.value) : null }));
  return h(
    "section",
    { class: "account-card" },
    h("h2", {}, "Preferences"),
    h("p", { class: "meta" }, note),
    h(
      "div",
      { class: "prefs-form" },
      picker ? picker.el : null,
      themes ? themes.el : null,
      h("label", { class: "switch", for: "pref-game" }, game, "Show XP, levels and streaks"),
      h("label", { class: "switch", for: "pref-motion" }, motion, "Reduce motion"),
      h("div", { class: "font-row" }, h("label", { for: "pref-font" }, "Editor text size"), font),
      doingOn.el,
    ),
    status,
  );
}

/** A time in the viewer's own clock: "3:42 pm" today, else with the date. */
export function localTime(unixSeconds) {
  const d = new Date(unixSeconds * 1000);
  const today = new Date().toDateString() === d.toDateString();
  return today
    ? d.toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" })
    : d.toLocaleString(undefined, { day: "numeric", month: "short", year: "numeric", hour: "numeric", minute: "2-digit" });
}

/** The line under a device's name, starting with its kind. A desktop
 * pairing (the local app): when it was paired and when it last synced. A
 * phone app sign-in (kind "app") never syncs, so only when it signed in.
 * `time` formats Unix seconds. */
export function deviceSummary(d, time = localTime) {
  if (d.kind === "app") return `Phone app, signed in ${time(d.created_at)}`;
  const synced = d.last_seen > d.created_at ? `last synced ${time(d.last_seen)}` : "not synced yet";
  return `Local app, paired ${time(d.created_at)} · ${synced}`;
}

/**
 * A list of someone's live devices of both kinds (PWA design section 3.4),
 * each with its kind and Remove. `load()` reads them; `revoke(d)` removes
 * one after `ask(d)` is confirmed; `removed(d)` is what `status` says then.
 * `show()` draws the list and returns the devices (null when they can't
 * load). Returns `{el, status, show}`.
 */
export function deviceList({ load, revoke, ask, removed, none = "No devices yet." }) {
  const status = h("p", { class: "meta", role: "status", "aria-live": "polite" });
  const el = h("ul", { class: "device-list" });
  async function show() {
    let devices;
    try {
      devices = (await load()).filter((d) => !d.revoked);
    } catch (e) {
      el.replaceChildren(h("li", { class: "meta" }, `Couldn't load the devices: ${e.message}`));
      return null;
    }
    if (!devices.length) {
      el.replaceChildren(h("li", { class: "meta" }, none));
      return devices;
    }
    el.replaceChildren(
      ...devices.map((d) => {
        const remove = h(
          "button",
          {
            type: "button",
            class: "outline",
            onclick: async () => {
              if (!window.confirm(ask(d))) return;
              remove.disabled = true;
              try {
                await revoke(d);
                status.textContent = removed(d);
              } catch (e) {
                status.textContent = `Not removed: ${e.message}`;
              }
              show();
            },
          },
          "Remove",
        );
        return h(
          "li",
          { class: "device" },
          h("span", { class: "device-icon", "aria-hidden": "true" }, icon(d.kind === "app" ? "phone" : "laptop", 18)),
          h("span", { class: "device-text" }, h("span", { class: "device-name" }, d.name), h("span", { class: "meta" }, deviceSummary(d))),
          remove,
        );
      }),
    );
    return devices;
  }
  return { el, status, show };
}

/** The signed-in person's own devices, as the account page lists them. */
function ownDevices() {
  const list = deviceList({
    load: api.devices,
    revoke: (d) => api.revokeDevice(d.id),
    ask: (d) =>
      d.kind === "app"
        ? `Remove ${d.name}? It is signed out and needs to sign in again to use the app.`
        : `Remove ${d.name}? It stops syncing and keeps its own copy; you can pair it again later.`,
    removed: (d) => (d.kind === "app" ? `${d.name} is signed out.` : `${d.name} can no longer sync.`),
  });
  const card = h(
    "section",
    { class: "account-card" },
    h("h2", {}, "Devices"),
    h("p", { class: "meta" }, "The phone app and the local app on your computers, wherever you're signed in."),
    list.el,
    list.status,
  );
  return { card, show: list.show };
}

/** The account page's Devices card, its list read at once. */
export function devicesCard() {
  const own = ownDevices();
  own.show();
  return own.card;
}

/** "Pair a device": a fresh key with its expiry and the address to pair
 * with. While a key is shown the device list (`showDevices`, which
 * returns the devices) is checked every few seconds; the key goes away
 * once a new device pairs or it expires. */
function pairCard(showDevices) {
  const status = h("p", { class: "meta", role: "status", "aria-live": "polite" });
  const keyBox = h("div", { class: "pair-key", hidden: true });
  let known = new Set();
  let watch = null;

  function stopWatching() {
    if (watch) clearInterval(watch);
    watch = null;
  }

  function hideKey(message) {
    stopWatching();
    keyBox.hidden = true;
    keyBox.replaceChildren();
    status.textContent = message;
  }

  async function makeKey() {
    status.textContent = "";
    try {
      const { key, expires_at, pair_url } = await api.pairingKey();
      keyBox.replaceChildren(
        h("p", {}, "Type this key into the local app's Pair screen:"),
        h("p", { class: "pair-key-value", "aria-label": `Pairing key ${key.split("").join(" ")}` }, key),
        h("p", { class: "meta" }, `It works once, until ${localTime(expires_at)}.`),
        pair_url
          ? h("p", { class: "meta" }, "Server address: ", h("code", {}, pair_url), ".")
          : h("p", { class: "meta" }, NO_HTTPS),
      );
      keyBox.hidden = false;
      stopWatching();
      watch = setInterval(async () => {
        if (!keyBox.isConnected) return stopWatching();
        if (Date.now() / 1000 >= expires_at) return hideKey("That key has expired. Make a new one when you're ready.");
        const devices = await showDevices();
        const added = devices && devices.find((d) => !known.has(d.id));
        if (devices) known = new Set(devices.map((d) => d.id));
        if (added) hideKey(`Paired ${added.name}.`);
      }, 4000);
    } catch (e) {
      status.textContent = e.message;
    }
  }

  showDevices().then((devices) => {
    if (devices) known = new Set(devices.map((d) => d.id));
  });
  return h(
    "section",
    { class: "account-card" },
    h("h2", {}, "Pair a device"),
    h("p", { class: "meta" }, "Link the training app on your computer to this account, so your progress and files follow you."),
    h("p", {}, h("button", { type: "button", class: "primary", onclick: makeKey }, "Make a pairing key")),
    keyBox,
    status,
  );
}

const ROLE_NAMES = { learner: "Learner", admin: "Admin", facilitator: "Facilitator" };

/** `me` is /api/me; `onSignOut` ends this session; `prefs` and
 * `onPrefs` are the user's preferences and what applies a saved change;
 * `summary` (/api/progress) and `game` feed the avatar picker. */
export function accountView({ me, onSignOut, prefs, onPrefs, summary = null, game = true, theme = null }) {
  const roles = (me.roles || []).map((r) => ROLE_NAMES[r] || r).join(", ");
  const devices = ownDevices();
  const details = h(
    "dl",
    { class: "account-details" },
    h("dt", {}, "Name"),
    h("dd", {}, me.display_name),
    h("dt", {}, "Username"),
    h("dd", {}, me.username),
    h("dt", {}, "Roles"),
    h("dd", {}, roles || "None"),
  );
  const admin = (me.roles || []).includes("admin")
    ? h(
        "section",
        { class: "account-card" },
        h("h2", {}, "Admin"),
        h("p", { class: "meta" }, "Add people, send invite and reset links, and change roles."),
        h("p", {}, h("a", { class: "button", href: "#/admin/users" }, "Manage users")),
      )
    : null;
  return h(
    "section",
    { class: "page account-page" },
    h("h1", {}, "Your account"),
    h("section", { class: "account-card" }, details, h("p", { class: "meta" }, "Ask an admin to change your name or reset your password. A reset also unpairs your devices."), h("p", { class: "meta" }, PROGRESS_REMINDER)),
    prefsCard(prefs || {}, onPrefs, undefined, me && me.os, { summary, game }, theme),
    devices.card,
    pairCard(devices.show),
    admin,
    h(
      "section",
      { class: "account-card" },
      h("h2", {}, "Sign out"),
      h("p", { class: "meta" }, "Ends this session on this device only."),
      h("p", {}, h("button", { type: "button", class: "outline", onclick: onSignOut }, icon("sign-out"), "Sign out")),
    ),
  );
}
