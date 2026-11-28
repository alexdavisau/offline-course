// Profiles (#/profiles, local app): who is learning on this computer.
// Each profile keeps its own progress and files; only a paired profile
// syncs with a server. Also the profile's preferences, and a way to the
// app's theme page.

import * as api from "../api.js";
import { h, icon } from "../ui.js";
import { prefsCard, prefsSaver } from "./account.js";

/** `onSwitched` reloads the app as the chosen profile; `onPrefs` applies
 * saved preferences. */
export async function profilesView({ prefs, onSwitched, onPrefs }, ctx) {
  const rows = await api.profiles();
  const status = h("p", { class: "meta", role: "status", "aria-live": "polite" });
  const list = h(
    "ul",
    { class: "device-list" },
    rows.map((p) =>
      h(
        "li",
        { class: "device" },
        h("span", { class: "device-name" }, p.name),
        h("span", { class: "meta" }, [p.current ? "In use here" : null, p.paired ? "Syncs with a server" : "On this computer only"].filter(Boolean).join(" · ")),
        p.current
          ? null
          : h(
              "button",
              {
                type: "button",
                class: "outline",
                onclick: async () => {
                  try {
                    await api.useProfile(p.id);
                    onSwitched();
                  } catch (e) {
                    status.textContent = `Couldn't switch: ${e.message}`;
                  }
                },
              },
              `Use ${p.name}`,
            ),
      ),
    ),
  );

  const name = h("input", { id: "new-profile", name: "name", autocomplete: "off", required: true, maxlength: 80 });
  const add = h(
    "form",
    {
      class: "prefs-form",
      onsubmit: async (ev) => {
        ev.preventDefault();
        const n = name.value.trim();
        if (!n) return;
        try {
          await api.createLearner(n); // also switches this browser to it
          onSwitched();
        } catch (e) {
          status.textContent = `Couldn't add the profile: ${e.message}`;
        }
      },
    },
    h("label", { for: "new-profile" }, "Name"),
    name,
    h("p", {}, h("button", { type: "submit", class: "primary" }, "Add profile")),
  );

  return h(
    "section",
    { class: "page account-page" },
    h("h1", {}, "Profiles"),
    h(
      "section",
      { class: "account-card" },
      h("h2", {}, "On this computer"),
      h("p", { class: "meta" }, "Each profile keeps its own progress and files. Only a paired profile syncs with a server."),
      list,
      status,
    ),
    h("section", { class: "account-card" }, h("h2", {}, "Add a profile"), add),
    prefsCard(prefsSaver(prefs, onPrefs), "Kept with this profile, and with your account once it syncs.", ctx.me && ctx.me.os, { summary: ctx.summary, game: !!(ctx.theme && ctx.theme.game) }),
    // The local app's theme page sits with the person (spec section 6).
    h(
      "section",
      { class: "account-card" },
      h("h2", {}, "Theme"),
      h("p", { class: "meta" }, "Choose and edit this app's theme."),
      h("p", {}, h("a", { class: "button", href: "#/settings/theme" }, "Theme settings")),
    ),
    h(
      "section",
      { class: "account-card" },
      h("h2", {}, "Sync"),
      h("p", { class: "meta" }, `Pair ${ctx.learner.name} with a training server so progress and files follow you.`),
      h("p", {}, h("a", { class: "button", href: "#/sync" }, icon("user"), "Sync settings")),
    ),
  );
}
