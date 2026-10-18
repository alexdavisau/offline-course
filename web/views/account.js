// The account page (#/account, server role): who is signed in, their
// preferences, pairing the local app, and signing out.

import * as api from "../api.js";
import { h, icon } from "../ui.js";

const FONT_SIZES = [12, 13, 14, 15, 16, 17, 18, 20, 22, 24];

/** Three controls that each save on change. `prefs` is /api/prefs;
 * `onSaved` applies what the server kept. */
function prefsCard(prefs, onSaved) {
  let current = { game: null, editor_font_px: null, reduced_motion: null, ...prefs };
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
  const show = (p) => {
    game.checked = p.game !== false;
    motion.checked = p.reduced_motion === true;
    font.value = p.editor_font_px ? String(p.editor_font_px) : "";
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
    h("p", { class: "meta" }, "Kept with your account, on every device you sign in on."),
    h(
      "div",
      { class: "prefs-form" },
      h("label", { class: "switch", for: "pref-game" }, game, "Show XP, levels and streaks"),
      h("label", { class: "switch", for: "pref-motion" }, motion, "Reduce motion"),
      h("div", { class: "font-row" }, h("label", { for: "pref-font" }, "Editor text size"), font),
    ),
    status,
  );
}

/** A time in the viewer's own clock: "3:42 pm" today, else with the date. */
function localTime(unixSeconds) {
  const d = new Date(unixSeconds * 1000);
  const today = new Date().toDateString() === d.toDateString();
  return today
    ? d.toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" })
    : d.toLocaleString(undefined, { day: "numeric", month: "short", year: "numeric", hour: "numeric", minute: "2-digit" });
}

/** "Pair a device": a fresh key with its expiry and the address to pair
 * with, and the user's devices, each with Revoke. */
function pairCard() {
  const status = h("p", { class: "meta", role: "status", "aria-live": "polite" });
  const keyBox = h("div", { class: "pair-key", hidden: true });
  const list = h("ul", { class: "device-list" });

  async function showDevices() {
    let devices;
    try {
      devices = await api.devices();
    } catch (e) {
      list.replaceChildren(h("li", { class: "meta" }, `Couldn't load your devices: ${e.message}`));
      return;
    }
    if (!devices.length) {
      list.replaceChildren(h("li", { class: "meta" }, "No devices paired yet."));
      return;
    }
    list.replaceChildren(
      ...devices.map((d) => {
        const revoke = d.revoked
          ? h("span", { class: "meta" }, "Revoked")
          : h(
              "button",
              {
                type: "button",
                class: "outline",
                onclick: async () => {
                  revoke.disabled = true;
                  try {
                    await api.revokeDevice(d.id);
                    status.textContent = `${d.name} can no longer sync.`;
                  } catch (e) {
                    status.textContent = `Not revoked: ${e.message}`;
                  }
                  showDevices();
                },
              },
              "Revoke",
            );
        return h(
          "li",
          { class: d.revoked ? "device revoked" : "device" },
          h("span", { class: "device-name" }, d.name),
          h("span", { class: "meta" }, `Paired ${localTime(d.created_at)} · last synced ${localTime(d.last_seen)}`),
          revoke,
        );
      }),
    );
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
          ? h("p", { class: "meta" }, "Server address: ", h("code", {}, pair_url), ". Sync works on this network only for now.")
          : null,
      );
      keyBox.hidden = false;
    } catch (e) {
      status.textContent = e.message;
    }
  }

  showDevices();
  return h(
    "section",
    { class: "account-card" },
    h("h2", {}, "Pair a device"),
    h("p", { class: "meta" }, "Link the training app on your computer to this account, so your progress and files follow you."),
    h("p", {}, h("button", { type: "button", class: "primary", onclick: makeKey }, "Make a pairing key")),
    keyBox,
    status,
    h("h3", {}, "Your devices"),
    list,
  );
}

const ROLE_NAMES = { learner: "Learner", admin: "Admin", facilitator: "Facilitator" };

/** `me` is /api/me; `onSignOut` ends this session; `prefs` and
 * `onPrefs` are the user's preferences and what applies a saved change. */
export function accountView({ me, onSignOut, prefs, onPrefs }) {
  const roles = (me.roles || []).map((r) => ROLE_NAMES[r] || r).join(", ");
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
    h("section", { class: "account-card" }, details, h("p", { class: "meta" }, "Ask an admin to change your name or reset your password. A reset also unpairs your devices.")),
    prefsCard(prefs || {}, onPrefs),
    pairCard(),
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
