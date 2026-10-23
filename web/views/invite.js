// The page an invite or reset link opens (#/invite/<secret>): "Set your
// password". The secret is read from the fragment, which never reaches a
// server, and is sent only in request bodies (api.inviteLookup and
// api.inviteRedeem), never in a path or a query string.

import * as api from "../api.js";
import { h, errorBox } from "../ui.js";
import { PROGRESS_NOTICE } from "./insights_format.js";

const MIN_CHARS = 12;

/** `secret` is the fragment's last part; `onDone` runs once signed in. */
export async function inviteView({ secret }, { onDone }) {
  let link;
  try {
    link = await api.inviteLookup(secret);
  } catch (e) {
    if (e.status !== 410) return h("section", { class: "page narrow" }, errorBox(e));
    return h(
      "section",
      { class: "page narrow invite" },
      h("h1", {}, "This link no longer works"),
      h("p", {}, "It has expired or has already been used. Each link works once, for 7 days."),
      h("p", {}, "Ask your admin for a new one. If you have already set a password, ", h("a", { href: "#/login" }, "sign in"), "."),
    );
  }

  const reset = link.purpose === "reset";
  const password = h("input", { id: "new-password", name: "new-password", type: "password", autocomplete: "new-password", required: true, minlength: MIN_CHARS, "aria-describedby": "password-rules" });
  const confirm = h("input", { id: "confirm-password", name: "confirm-password", type: "password", autocomplete: "new-password", required: true });
  const msg = h("p", { class: "error", role: "alert", hidden: true });
  const button = h("button", { type: "submit", class: "primary" }, reset ? "Set new password" : "Set password and start");
  const fail = (text) => {
    msg.textContent = text;
    msg.hidden = false;
    button.disabled = false;
  };
  // The username field lets a password manager save the pair.
  const username = h("input", { id: "invite-username", name: "username", autocomplete: "username", value: link.username, readonly: true });

  const form = h(
    "form",
    {
      class: "first-run login invite",
      onsubmit: async (ev) => {
        ev.preventDefault();
        msg.hidden = true;
        if ([...password.value].length < MIN_CHARS) return fail(`Use a password of at least ${MIN_CHARS} characters.`);
        if (password.value !== confirm.value) return fail("The two passwords don't match.");
        button.disabled = true;
        try {
          await api.inviteRedeem(secret, password.value);
          password.value = "";
          confirm.value = "";
          await onDone();
        } catch (e) {
          fail(e.message);
          if (e.status === 410) button.disabled = true;
        }
      },
    },
    h("h1", {}, reset ? "Choose a new password" : "Set your password"),
    h("p", { class: "muted" }, reset ? "This signs you out on every other device." : "Welcome! Choose a password to finish setting up your account."),
    h("label", { for: "invite-username" }, "Username"),
    username,
    h("label", { for: "new-password" }, "New password"),
    password,
    h(
      "ul",
      { id: "password-rules", class: "rules meta" },
      h("li", {}, `At least ${MIN_CHARS} characters. A short phrase of a few words works well.`),
      h("li", {}, "Not your username, and not a common password."),
      h("li", {}, "No need for symbols or capitals."),
    ),
    h("label", { for: "confirm-password" }, "Type it again"),
    confirm,
    reset ? null : h("p", { class: "meta" }, PROGRESS_NOTICE),
    button,
    msg,
  );
  queueMicrotask(() => password.focus());
  return h("section", { class: "page narrow" }, form);
}
