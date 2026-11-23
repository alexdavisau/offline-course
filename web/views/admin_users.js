// User management (#/admin/users, admin, server role): the list, adding a
// user, copying an invite or reset link, roles, disabling, and each
// person's devices with Remove. There is no email: the admin copies the
// link and sends it however suits.

import * as api from "../api.js";
import { h } from "../ui.js";
import { deviceList } from "./account.js";

const ROLES = [
  ["learner", "Learner"],
  ["facilitator", "Facilitator"],
  ["admin", "Admin"],
];

/** Role checkboxes; `checked` is the roles to tick. `prefix` keeps ids unique. */
function roleBoxes(prefix, checked, onchange) {
  return ROLES.map(([role, label]) => {
    const id = `${prefix}-${role}`;
    const box = h("input", { type: "checkbox", id, value: role, checked: checked.includes(role), onchange });
    return h("label", { class: "role-box", for: id }, box, label);
  });
}

const tickedRoles = (root) => [...root.querySelectorAll('input[type="checkbox"]:checked')].map((b) => b.value);

/** Copies `input`'s text. The clipboard API needs https; the LAN address is
 * plain http, where selecting and copying still works. */
async function copyFrom(input) {
  try {
    await navigator.clipboard.writeText(input.value);
    return true;
  } catch {
    input.focus();
    input.select();
    try {
      return document.execCommand("copy");
    } catch {
      return false;
    }
  }
}

/** A person's devices (PWA design section 3.4), behind a Devices button
 * so the list reads them only when asked; each with its kind and Remove. */
export function userDevices(u) {
  const list = deviceList({
    load: () => api.userDevices(u.id),
    revoke: (d) => api.revokeUserDevice(u.id, d.id),
    ask: (d) =>
      d.kind === "app"
        ? `Remove ${d.name} from ${u.display_name}? It is signed out at once.`
        : `Remove ${d.name} from ${u.display_name}? It stops syncing with this server.`,
    removed: (d) => `${d.name} is removed.`,
    none: "No devices.",
  });
  const body = h("div", { class: "user-devices-list" }, list.el, list.status);
  body.hidden = true;
  const toggle = h(
    "button",
    {
      type: "button",
      "aria-expanded": "false",
      onclick: async () => {
        const open = body.hidden;
        body.hidden = !open;
        toggle.setAttribute("aria-expanded", String(open));
        if (open) await list.show();
      },
    },
    "Devices",
  );
  return h("div", { class: "user-devices" }, toggle, body);
}

export async function adminUsersView(_params, ctx) {
  const me = ctx.me;
  let users = await api.users();

  // ---------- the link panel ----------
  const linkTitle = h("h2", { id: "link-title" });
  const linkInput = h("input", { id: "link-url", readonly: true, "aria-labelledby": "link-title", spellcheck: "false" });
  const copied = h("span", { class: "meta", role: "status" });
  const copyButton = h(
    "button",
    {
      type: "button",
      class: "primary",
      onclick: async () => {
        copied.textContent = (await copyFrom(linkInput)) ? "Copied" : "Select the link and copy it";
      },
    },
    "Copy link",
  );
  const linkNote = h("p", { class: "meta" });
  const linkPanel = h("section", { class: "account-card link-panel", hidden: true, "aria-live": "polite" }, linkTitle, h("div", { class: "link-row" }, linkInput, copyButton), copied, linkNote);

  function showLink(user, url, purpose) {
    const reset = purpose === "reset";
    linkTitle.textContent = `${reset ? "Reset" : "Invite"} link for ${user.display_name} (${user.username})`;
    linkInput.value = url;
    copied.textContent = "";
    linkNote.textContent = `Send this to ${user.display_name} yourself. It works once and expires in 7 days; making a new one stops this one working.${reset ? " Using it signs them out everywhere and unpairs their devices." : ""}`;
    linkPanel.hidden = false;
    linkInput.focus();
    linkInput.select();
  }

  // ---------- adding a user ----------
  const username = h("input", { id: "new-username", name: "username", autocomplete: "off", autocapitalize: "none", spellcheck: "false", required: true, maxlength: 64 });
  const displayName = h("input", { id: "new-display-name", name: "display_name", autocomplete: "off", required: true, maxlength: 80 });
  const newRoles = h("fieldset", { class: "roles" }, h("legend", {}, "Roles"), ...roleBoxes("new", ["learner"]));
  const addMsg = h("p", { class: "error", role: "alert", hidden: true });
  const addButton = h("button", { type: "submit", class: "primary" }, "Add and make invite link");
  const addForm = h(
    "form",
    {
      class: "account-card add-user",
      onsubmit: async (ev) => {
        ev.preventDefault();
        addMsg.hidden = true;
        addButton.disabled = true;
        try {
          const made = await api.createUser(username.value.trim(), displayName.value.trim(), tickedRoles(newRoles));
          username.value = "";
          displayName.value = "";
          users = await api.users();
          renderList();
          showLink(made.user, made.invite_url, "invite");
        } catch (e) {
          addMsg.textContent = e.message;
          addMsg.hidden = false;
          // The user may exist even though the invite step failed; show
          // them, so "Invite link" on their card is the way to retry.
          try {
            await reload();
          } catch {
            // The error above is the one worth showing.
          }
        }
        addButton.disabled = false;
      },
    },
    h("h2", {}, "Add a user"),
    h("p", { class: "meta" }, "They can't sign in until they open their invite link and choose a password."),
    h("div", { class: "field-pair" }, h("div", {}, h("label", { for: "new-username" }, "Username"), username), h("div", {}, h("label", { for: "new-display-name" }, "Display name"), displayName)),
    newRoles,
    addButton,
    addMsg,
  );

  // ---------- the list ----------
  const list = h("ul", { class: "user-list", "aria-labelledby": "users-heading" });
  const listHeading = h("h2", { id: "users-heading" });

  function status(u) {
    if (u.disabled) return h("span", { class: "tag tag-disabled" }, "Disabled");
    if (!u.password_set) return h("span", { class: "tag tag-progress" }, "Invite pending");
    return h("span", { class: "tag tag-complete" }, "Active");
  }

  function row(u) {
    const self = u.id === me.id;
    const msg = h("p", { class: "error", role: "alert", hidden: true });
    const fail = (e) => {
      msg.textContent = e.message;
      msg.hidden = false;
    };
    const act = async (fn) => {
      msg.hidden = true;
      try {
        await fn();
      } catch (e) {
        fail(e);
      }
    };

    const saveRoles = h("button", { type: "button", hidden: true }, "Save roles");
    const roles = h("fieldset", { class: "roles" }, h("legend", { class: "visually-hidden" }, `Roles for ${u.display_name}`), ...roleBoxes(`u-${u.id}`, u.roles, () => {
      saveRoles.hidden = tickedRoles(roles).sort().join() === [...u.roles].sort().join();
    }));
    saveRoles.addEventListener("click", () =>
      act(async () => {
        await api.updateUser(u.id, { roles: tickedRoles(roles) });
        await reload();
      }),
    );

    const linkButton = u.password_set
      ? h("button", { type: "button", onclick: () => act(async () => showLink(u, (await api.resetLink(u.id)).url, "reset")) }, "Reset link")
      : h("button", { type: "button", onclick: () => act(async () => showLink(u, (await api.inviteLink(u.id)).url, "invite")) }, "Invite link");
    const disableButton = h(
      "button",
      {
        type: "button",
        class: u.disabled ? "" : "danger",
        onclick: () =>
          act(async () => {
            if (!u.disabled && !window.confirm(`Disable ${u.display_name}? They are signed out at once and can't sign in until enabled again.`)) return;
            await api.updateUser(u.id, { disabled: !u.disabled });
            await reload();
          }),
      },
      u.disabled ? "Enable" : "Disable",
    );

    return h(
      "li",
      { class: `user-row${u.disabled ? " is-disabled" : ""}` },
      h("div", { class: "user-head" }, h("div", { class: "user-name" }, h("strong", {}, u.display_name), self ? h("span", { class: "meta" }, " (you)") : null, h("div", { class: "meta" }, u.username)), status(u)),
      h("div", { class: "user-roles" }, roles, saveRoles),
      h("div", { class: "user-actions" }, linkButton, disableButton),
      userDevices(u),
      msg,
    );
  }

  function renderList() {
    listHeading.textContent = `Everyone (${users.length})`;
    list.replaceChildren(...users.map(row));
  }

  async function reload() {
    users = await api.users();
    if (!ctx.live()) return;
    renderList();
  }

  renderList();
  return h(
    "section",
    { class: "page admin-users" },
    h("p", { class: "crumbs" }, h("a", { href: "#/account" }, "Your account"), " / Users"),
    h("h1", {}, "Users"),
    linkPanel,
    addForm,
    h("section", { class: "users-section" }, listHeading, list),
  );
}
