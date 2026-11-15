// The server's sign-in page: a username, a password and a button. Errors
// (wrong details, too many attempts) show inline under the button.
//
// In the installed app (standalone display mode, PWA design section 3.4)
// the sign-in names this device, which makes it the long-lived phone-app
// sign-in. That test is made here only: a Safari tab never sends a device
// name, so it gets the normal 30-day session.

import * as api from "../api.js";
import { h } from "../ui.js";
import { isStandalone, deviceName } from "../offline/install.js";

/** `onSignedIn` runs after the session cookie is set; `notice` says why it's shown. */
export function loginView({ onSignedIn, notice = null }) {
  const username = h("input", { id: "username", name: "username", autocomplete: "username", autocapitalize: "none", spellcheck: "false", required: true, maxlength: 64 });
  const password = h("input", { id: "password", name: "password", type: "password", autocomplete: "current-password", required: true });
  const msg = h("p", { class: "error", role: "alert", hidden: true });
  const button = h("button", { type: "submit", class: "primary" }, "Sign in");
  const form = h(
    "form",
    {
      class: "first-run login",
      onsubmit: async (ev) => {
        ev.preventDefault();
        if (!username.value || !password.value) return;
        button.disabled = true;
        msg.hidden = true;
        try {
          const nav = globalThis.navigator;
          const device = isStandalone() ? deviceName(nav && nav.userAgent, (nav && nav.maxTouchPoints) || 0) : null;
          await api.login(username.value, password.value, device);
          password.value = "";
          await onSignedIn();
        } catch (e) {
          msg.textContent = e.message;
          msg.hidden = false;
          button.disabled = false;
          password.select();
        }
      },
    },
    h("h1", {}, "Sign in"),
    notice ? h("p", { class: "status", role: "status" }, notice) : null,
    h("label", { for: "username" }, "Username"),
    username,
    h("label", { for: "password" }, "Password"),
    password,
    button,
    msg,
  );
  queueMicrotask(() => username.focus());
  return h("section", { class: "page narrow" }, form);
}
