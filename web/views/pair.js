// Sync (#/sync, local app): pair this profile with a training server,
// see how sync is going, sync now, or unpair. Sync is HTTPS only: an older
// plain http:// pairing shows the repair card, which can only unpair.

import * as api from "../api.js";
import { h } from "../ui.js";
import { localTime } from "./account.js";

const STATES = {
  online: "Syncing",
  offline: "Offline: can't reach the server. Your work is kept here and goes up when it can.",
  error: "Sync has stopped",
  repair: "Pair again",
};

function statusCard(s, refresh) {
  const msg = h("p", { class: "meta", role: "status", "aria-live": "polite" });
  const busy = (on) => {
    for (const b of buttons) b.disabled = on;
  };
  const act = async (fn, doing) => {
    busy(true);
    msg.textContent = doing;
    try {
      await fn();
      refresh();
    } catch (e) {
      msg.textContent = e.message;
      busy(false);
    }
  };
  const repair = s.state === "repair";
  const buttons = [
    repair ? null : h("button", { type: "button", class: "primary", onclick: () => act(api.syncNow, "Syncing…") }, "Sync now"),
    h(
      "button",
      {
        type: "button",
        class: repair ? "primary" : "outline",
        onclick: () => {
          if (confirm("Unpair this profile? Its progress and files stay on this computer.")) act(api.unpair, "Unpairing…");
        },
      },
      "Unpair",
    ),
  ].filter(Boolean);
  return h(
    "section",
    { class: "account-card" },
    h("h2", {}, STATES[s.state] || s.state),
    h("p", {}, "Paired with ", h("strong", {}, s.user || "your account"), " at ", h("code", {}, s.server_url), "."),
    s.last_ok_at ? h("p", { class: "meta" }, `Last synced ${localTime(s.last_ok_at)}.`) : null,
    s.queued ? h("p", { class: "meta" }, `${s.queued} change${s.queued === 1 ? "" : "s"} waiting to go up.`) : null,
    s.error ? h("p", { class: s.state === "offline" ? "meta" : "error", role: "alert" }, s.error) : null,
    h("p", {}, ...buttons),
    msg,
  );
}

function pairForm(refresh) {
  const url = h("input", { id: "pair-url", name: "server_url", type: "url", placeholder: "https://trainer.herpaderpa.cc", required: true, autocomplete: "url" });
  const key = h("input", { id: "pair-key", name: "key", required: true, autocomplete: "off", spellcheck: false });
  const msg = h("p", { class: "error", role: "alert", hidden: true });
  const button = h("button", { type: "submit", class: "primary" }, "Pair");
  return h(
    "section",
    { class: "account-card" },
    h("h2", {}, "Pair with a server"),
    h("p", { class: "meta" }, "On the server, open your account page and make a pairing key. Enter the server address it shows and the key here."),
    h(
      "form",
      {
        class: "prefs-form",
        onsubmit: async (ev) => {
          ev.preventDefault();
          button.disabled = true;
          msg.hidden = true;
          try {
            await api.pairWithServer(url.value.trim(), key.value.trim());
            refresh();
          } catch (e) {
            msg.textContent = e.message;
            msg.hidden = false;
            button.disabled = false;
          }
        },
      },
      h("label", { for: "pair-url" }, "Server address"),
      url,
      h("label", { for: "pair-key" }, "Pairing key"),
      key,
      h("p", {}, button),
      msg,
    ),
    h("p", { class: "meta" }, "Pair with the server's https:// address, as shown on its account page."),
  );
}

export async function pairView(_params, ctx) {
  const root = h("section", { class: "page account-page" });
  const render = async () => {
    const s = await api.syncStatus();
    if (!ctx.live()) return;
    root.replaceChildren(
      h("h1", {}, "Sync"),
      h("p", { class: "meta" }, `Profile: ${ctx.learner.name}`),
      s.state === "unpaired" ? pairForm(refresh) : statusCard(s, refresh),
    );
  };
  const refresh = () => render().catch((e) => ctx.live() && root.replaceChildren(h("p", { class: "error" }, e.message)));
  await render();
  return root;
}
