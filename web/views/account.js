// The account page (#/account, server role): who is signed in, and signing
// out. Preferences (Task 7) and pairing keys (Task 8) join it here.

import { h, icon } from "../ui.js";

const ROLE_NAMES = { learner: "Learner", admin: "Admin", facilitator: "Facilitator" };

/** `me` is /api/me; `onSignOut` ends this session. */
export function accountView({ me, onSignOut }) {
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
    h("section", { class: "account-card" }, details, h("p", { class: "meta" }, "Ask an admin to change your name or reset your password.")),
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
