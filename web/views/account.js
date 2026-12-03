// The profile page (#/account, server role): who is signed in, their theme
// and preferences, their certificates, their devices (phone app and local
// app), pairing the local app, and signing out.

import * as api from "../api.js";
import { h, icon } from "../ui.js";
import { PROGRESS_REMINDER } from "./insights_format.js";
import { OS_NAMES, OS_LABELS, detectedLabel, appOsLabel } from "../practice_os.js";
import { avatarPicker, chosenAvatar } from "../avatars.js";
import { themePicker } from "../theme_choice.js";
import { COMPUTER_NAME } from "../offline/install.js";
import { waitingText, assetCacheName } from "../offline/sync.js";
import { dbName } from "../offline/idb.js";
import { syncButton } from "./phone.js";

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

/** Every preference key, so a save always sends the whole object. */
const PREF_DEFAULTS = { game: null, editor_font_px: null, reduced_motion: null, practice_os: null, other_computer: false };

/**
 * The one copy of a person's preferences that the profile's cards share
 * (Theme and Preferences), so two changes made close together are both
 * kept. `save(change)` merges into the latest copy (changes still in
 * flight included) and sends the whole object. On success the newest
 * answer becomes the copy, then `onSaved` and every `onChange` listener get
 * it; an older answer arriving late doesn't undo a newer change. A failure
 * after a later save has already been kept resolves with the copy (that
 * save carried this change). Any other failure puts the keys of that change
 * back to what they were (unless a later change has set them since), and
 * rejects.
 * Returns `{current(), save(change), onChange(fn)}`.
 */
export function prefsSaver(prefs, onSaved = () => {}) {
  let copy = { ...PREF_DEFAULTS, ...prefs };
  const listeners = [];
  let sent = 0; // saves started
  let kept = 0; // the newest save the server has kept
  async function save(change) {
    const n = ++sent;
    const before = copy;
    copy = { ...copy, ...change };
    const mine = copy;
    let answer;
    try {
      answer = await api.savePrefs(copy);
    } catch (e) {
      // A later save the server already kept sent the whole copy, this
      // change included (or a newer value for its keys): nothing is lost,
      // so this save reads as saved (M11).
      if (kept > n) return copy;
      const back = {};
      for (const k of Object.keys(change)) if (Object.is(copy[k], mine[k])) back[k] = before[k];
      copy = { ...copy, ...back };
      throw e;
    }
    if (n === sent) copy = answer;
    if (n > kept) kept = n;
    onSaved(copy);
    for (const fn of listeners) fn(copy);
    return copy;
  }
  return { current: () => copy, save, onChange: (fn) => listeners.push(fn) };
}

/** A card's "Saving…", "Saved" or "Not saved" line around `saver.save`;
 * `undo` puts the card's controls back after a refusal. After a refusal,
 * a later save the server keeps (from either card) that still holds the
 * refused change puts the controls in line with it, so the line goes back
 * to "Saved". One that doesn't hold it leaves "Not saved" in place. */
function saveWith(saver, status, undo) {
  let failed = null; // the refused change, while the line says "Not saved"
  saver.onChange((p) => {
    if (!failed || !Object.keys(failed).every((k) => Object.is(p[k], failed[k]))) return;
    failed = null;
    status.textContent = "Saved";
  });
  return async (change) => {
    failed = null;
    status.textContent = "Saving…";
    try {
      await saver.save(change);
      status.textContent = "Saved";
    } catch (e) {
      undo(saver.current());
      status.textContent = `Not saved: ${e.message}`;
      failed = change;
    }
  };
}

/** The profile's Theme card (spec section 5): the themes this person may
 * use (`theme` is /api/theme), saved through the shared `saver`. With one
 * theme it says so, and still says when a saved choice isn't available. */
export function themeCard({ theme, saver }) {
  const status = h("p", { class: "meta", role: "status", "aria-live": "polite" });
  const count = theme && Array.isArray(theme.eligible) ? theme.eligible.length : 0;
  let picker = null;
  const save = saveWith(saver, status, (p) => picker && picker.show(p.theme || null));
  picker = theme ? themePicker({ theme, chosen: saver.current().theme || null, onPick: (name) => save({ theme: name }) }) : null;
  saver.onChange((p) => picker && picker.show(p.theme || null));
  return h(
    "section",
    { class: "account-card" },
    h("h2", {}, "Theme"),
    count === 1 ? h("p", { class: "meta" }, "Only one theme is available to you.") : null,
    picker ? picker.el : null,
    status,
  );
}

/** The profile's Certificates card: how many are earned (from /api/progress,
 * `summary.modules[].certificate`) and a link to them in My progress. With
 * no summary (no signal), the link only. */
export function certificatesCard(summary) {
  const modules = summary && Array.isArray(summary.modules) ? summary.modules : null;
  const n = modules ? modules.filter((m) => m && m.certificate).length : 0;
  const line = !modules
    ? null
    : n
      ? h("p", { class: "cert-count" }, n === 1 ? "1 certificate earned" : `${n} certificates earned`)
      : h("p", {}, "No certificates yet. You earn one by finishing a course.");
  return h("section", { class: "account-card" }, h("h2", {}, "Certificates"), line, h("p", {}, h("a", { href: "#/progress" }, "Open My progress")));
}

/** The preference controls, each saving on change through `saver`
 * (`prefsSaver`). `note` says where they are kept. `appOs` is the local
 * app's OS (`/api/me`'s `os`), for the "doing it on" control. `avatars` is
 * `{summary, game}` (/api/progress and whether the game layer is on) for
 * the avatar picker, which is left out without it. The theme has its own
 * card (`themeCard`). The local app's profiles page uses it too. */
export function prefsCard(saver, note = "Kept with your account, on every device you sign in on.", appOs = null, avatars = null) {
  const current = saver.current();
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
  const summary = avatars && avatars.summary;
  let picker = null;
  let doingOn = null;
  const show = (p) => {
    if (picker) picker.show(chosenAvatar(p, summary));
    game.checked = p.game !== false;
    motion.checked = p.reduced_motion === true;
    font.value = p.editor_font_px ? String(p.editor_font_px) : "";
    doingOn.show(p);
  };
  const save = saveWith(saver, status, show);
  doingOn = practiceOsControl({ prefs: current, appOs, onChange: (change) => save(change) });
  picker =
    summary && Array.isArray(summary.avatars) && summary.avatars.length
      ? avatarPicker({ avatars: summary.avatars, current: chosenAvatar(current, summary), game: avatars.game, onPick: (id) => save({ avatar: id }) })
      : null;
  saver.onChange(show);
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
 * phone app sign-in (kind "app") never syncs: when it signed in, and when
 * it was last used once the server has noted a use (to the hour).
 * `time` formats Unix seconds. */
export function deviceSummary(d, time = localTime) {
  if (d.kind === "app") {
    const used = d.last_seen > d.created_at ? ` · last used ${time(d.last_seen)}` : "";
    return `${installedOnComputer(d) ? "Installed app" : "Phone app"}, signed in ${time(d.created_at)}${used}`;
  }
  const synced = d.last_seen > d.created_at ? `last synced ${time(d.last_seen)}` : "not synced yet";
  return `Local app, paired ${time(d.created_at)} · ${synced}`;
}

/** An app sign-in from a desktop (offline/install.js names it "Computer"). */
const installedOnComputer = (d) => d.kind === "app" && d.name === COMPUTER_NAME;

/** The marker for the device the list is read from (`this_device`, the
 * server's word for the asking app sign-in), or null. */
export function thisDeviceLabel(d) {
  if (!d || d.this_device !== true) return null;
  return installedOnComputer(d) ? "This computer" : "This phone";
}

/** The device's icon: a phone for a phone app sign-in, else a laptop. */
export function deviceKindIcon(d) {
  return d.kind === "app" && !installedOnComputer(d) ? "phone" : "laptop";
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
          h("span", { class: "device-icon", "aria-hidden": "true" }, icon(deviceKindIcon(d), 18)),
          h(
            "span",
            { class: "device-text" },
            h("span", { class: "device-name" }, d.name, thisDeviceLabel(d) ? h("span", { class: "this-device" }, thisDeviceLabel(d)) : null),
            h("span", { class: "meta" }, deviceSummary(d)),
          ),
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

// ---------- the phone app: Storage, and signing out with answers waiting ----------

const mb = (bytes) => `${(bytes / 1_000_000).toFixed(1)} MB`;

/** What signing out asks while answers are still on this phone. */
export function pendingSignOutText(n) {
  return `${waitingText(n)}. They stay on this phone and go to the server when you sign in here again.\n\nPress OK to sign out anyway, or Cancel to stay and sync them first.`;
}

/** Signing out with answers waiting warns first (design section 3.6):
 * resolves whether to go ahead. Cancel starts a sync (`sync()`) instead. */
export async function confirmSignOut({ waiting, confirm, sync }) {
  if (!waiting) return true;
  if (confirm(pendingSignOutText(waiting))) return true;
  sync();
  return false;
}

/** The sign-out button's label while signing out waits (a sync in flight
 * finishing, then the server). */
export const SIGNING_OUT = "Signing out…";

/** Shows SIGNING_OUT on `button` and disables it; returns the function
 * that puts it back (signing out refused or cancelled). No button: a no-op. */
export function markSigningOut(button) {
  if (!button) return () => {};
  const children = [...(button.childNodes || button.children)];
  const disabled = button.disabled;
  button.replaceChildren(SIGNING_OUT);
  button.disabled = true;
  return () => {
    button.replaceChildren(...children);
    button.disabled = disabled;
  };
}

/** Whether a refused sign-out should draw the page again: its `button`
 * was replaced by a redraw meanwhile, and the page at `hash` is still the
 * profile. Anywhere else a redraw would reset what the person opened. */
export function redrawAfterRefusedSignOut(button, hash) {
  return !!button && !button.isConnected && String(hash || "").split("?")[0] === "#/account";
}

/** Shown, and nothing cleared, when signing out can't reach the server. */
export const SIGN_OUT_NEEDS_SIGNAL = "Signing out needs signal.";

/**
 * Ends the session on the server: first waits for a sync in flight
 * (`syncIdle()`, bounded by the sync's time limits), so no answer goes
 * with the next person's session, then `logout()`. With no signal
 * (`online()` false, or the request never reached the server) it refuses
 * with `refuse(SIGN_OUT_NEEDS_SIGNAL)` and resolves false: the person
 * stays signed in and nothing is cleared, as the cookie would stay live.
 * Resolves true otherwise (any answer from the server ends the session).
 */
export async function endSession({ logout, refuse, syncIdle = async () => {}, online = () => !(globalThis.navigator && globalThis.navigator.onLine === false) }) {
  if (!online()) {
    refuse(SIGN_OUT_NEEDS_SIGNAL);
    return false;
  }
  await syncIdle();
  try {
    await logout();
  } catch (e) {
    if (!e || e.status === 0) {
      refuse(SIGN_OUT_NEEDS_SIGNAL);
      return false;
    }
    // The server answered (the cookie is cleared or already gone).
  }
  return true;
}

/** Removes a course's download (and its images no other stored course
 * uses) from the phone, and keeps it off: syncs skip it until it's put
 * back. Its waiting answers are never touched. */
export async function removeFromPhone(store, id, { userId = null, caches = globalThis.caches } = {}) {
  const bundle = await store.course(id);
  // Marked first: a sync running now doesn't put it back.
  await store.markRemoved(id, bundle && bundle.title);
  await store.removeCourse(id);
  if (!bundle || !caches || userId === null) return;
  const used = new Set((await store.courses()).flatMap((b) => b.assets || []));
  const cache = await caches.open(assetCacheName(userId));
  for (const path of bundle.assets || []) if (!used.has(path)) await cache.delete(path);
}

/**
 * After signing out of the installed app (backlog M7): when the person has
 * no answers waiting or refused on this phone, deletes their storage (the
 * stored courses, notices and Remove-from-phone marks) and their images
 * cache, so nothing of theirs takes space or is left for the next person.
 * With anything waiting, everything stays for when they sign in again.
 * `deleteDatabase(name)` deletes one IndexedDB database. Resolves whether
 * it freed the space; a failure is logged, never thrown, so sign-out goes
 * on regardless.
 */
export async function freePhoneSpace({ store, userId, deleteDatabase, caches = globalThis.caches, log = console.error }) {
  try {
    if ((await store.pendingChanges()).length || (await store.refused()).length) return false;
    // The courses first: a failure after it leaves only unused images.
    await deleteDatabase(dbName(userId));
    if (caches) await caches.delete(assetCacheName(userId));
    return true;
  } catch (e) {
    log("The phone's storage wasn't freed after signing out:", e);
    return false;
  }
}

/**
 * The installed app's Storage (design section 3.8): the space each stored
 * course takes (the size the sync report counts, `listed.bytes`) with
 * Remove from phone, the total, answers the server refused with why, and
 * Sync my courses. `store()` resolves the phone store. Returns `{el, show}`.
 */
export function storageCard({ store, userId = null, ctx = null, caches = globalThis.caches }) {
  const total = h("span", { class: "count" });
  const list = h("ul", { class: "phone-storage-list" });
  const refusedBox = h("div", { class: "phone-refused" });
  const removedBox = h("div", { class: "phone-removed" });
  const status = h("p", { class: "meta", role: "status", "aria-live": "polite" });
  async function show() {
    let s;
    let courses;
    let refused;
    let removed;
    try {
      s = await store();
      courses = await s.courses();
      refused = await s.refused();
      removed = await s.removedCourses();
    } catch (e) {
      list.replaceChildren(h("li", { class: "meta" }, `Couldn't read this phone's storage: ${e.message}`));
      return;
    }
    const bytes = (b) => (b.listed && b.listed.bytes) || 0;
    total.textContent = `${mb(courses.reduce((n, b) => n + bytes(b), 0))} on this phone`;
    list.replaceChildren(
      ...(courses.length
        ? courses.map((b) => {
            const n = (b.lessons || []).filter((l) => l.spec != null).length;
            const remove = h("button", { type: "button", class: "outline small", onclick: async () => {
              remove.disabled = true;
              try {
                await removeFromPhone(s, b.id, { userId, caches });
                status.textContent = `${b.title} is off this phone. Its answers stay until they're sent.`;
              } catch (e) {
                status.textContent = `Not removed: ${e.message}`;
              }
              await show();
            } }, "Remove from phone");
            return h(
              "li",
              { class: "phone-storage-item", "data-course": b.id },
              h("span", { class: "device-text" }, h("span", { class: "device-name" }, b.title), h("span", { class: "meta" }, `${mb(bytes(b))} · ${n} ${n === 1 ? "lesson" : "lessons"}`)),
              remove,
            );
          })
        : [h("li", { class: "meta" }, "Nothing on this phone yet. Sync my courses downloads the courses you're working on.")]),
    );
    removedBox.replaceChildren(
      ...(removed.length
        ? [
            h("h3", {}, "Not on this phone"),
            h(
              "ul",
              { class: "phone-storage-list" },
              removed.map((r) => {
                const back = h("button", { type: "button", class: "outline small", onclick: async () => {
                  back.disabled = true;
                  try {
                    await s.unmarkRemoved(r.id);
                  } catch (e) {
                    status.textContent = `Not put back: ${e.message}`;
                    await show();
                    return;
                  }
                  status.textContent = `${r.title} goes back on this phone with the next sync.`;
                  await show();
                  if (ctx && ctx.syncCourses && !(globalThis.navigator && globalThis.navigator.onLine === false)) {
                    await ctx.syncCourses({ manual: true });
                    await show();
                  }
                } }, "Put back on phone");
                return h("li", { class: "phone-storage-item phone-removed-item", "data-course": r.id }, h("span", { class: "device-text" }, h("span", { class: "device-name" }, r.title)), back);
              }),
            ),
          ]
        : []),
    );
    const byId = new Map(courses.map((b) => [b.id, b]));
    refusedBox.replaceChildren(
      ...(refused.length
        ? [
            h("h3", {}, "Answers the server didn't take"),
            h("p", { class: "meta" }, "They stay on this phone. Sync my courses sends them again."),
            h(
              "ul",
              { class: "phone-refused-list" },
              refused.map(({ change, reason }) => {
                const b = byId.get(change.module_id);
                const l = b && (b.lessons || []).find((x) => x.key === change.lesson_key);
                return h("li", {}, `${(b && b.title) || change.module_id}, ${(l && l.title) || change.lesson_key}: ${reason}`);
              }),
            ),
          ]
        : []),
    );
  }
  const el = h(
    "section",
    { class: "account-card phone-storage" },
    h("h2", {}, "Storage ", total),
    h("p", { class: "meta" }, "Courses kept on this phone for when there's no signal."),
    list,
    removedBox,
    status,
    refusedBox,
    ctx ? h("p", {}, syncButton(ctx, () => show())) : null,
  );
  return { el, show };
}

const ROLE_NAMES = { learner: "Learner", admin: "Admin", facilitator: "Facilitator" };

/** The profile (#/account, spec section 5). `me` is /api/me; `onSignOut`
 * ends this session; `prefs` and `onPrefs` are the user's preferences and
 * what applies a saved change; `summary` (/api/progress) feeds the avatar
 * picker and the certificate count, `game` the avatar picker; `theme` is
 * /api/theme for the Theme card. In order: Details, Theme, Preferences,
 * Certificates, Storage (the installed app only), Devices, Pair a device,
 * Sign out. `signingOut`: a sign-out is under way, so the page drawn
 * meanwhile keeps its button at SIGNING_OUT, disabled. */
export function accountView({ me, onSignOut, prefs, onPrefs, summary = null, game = true, theme = null, phone = null, signingOut = false }) {
  // The installed app: what this phone keeps (`phone` is {store, ctx}).
  const storage = phone ? storageCard({ store: phone.store, userId: me.id, ctx: phone.ctx }) : null;
  if (storage) storage.show();
  const roles = (me.roles || []).map((r) => ROLE_NAMES[r] || r).join(", ");
  const devices = ownDevices();
  // One saver for the Theme and Preferences cards (Review focus 3).
  const saver = prefsSaver(prefs || {}, onPrefs);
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
  return h(
    "section",
    { class: "page account-page" },
    h("h1", {}, "Your profile"),
    h("section", { class: "account-card" }, details, h("p", { class: "meta" }, "Ask an admin to change your name or reset your password. A reset also unpairs your devices."), h("p", { class: "meta" }, PROGRESS_REMINDER)),
    themeCard({ theme, saver }),
    prefsCard(saver, undefined, me && me.os, { summary, game }),
    certificatesCard(summary),
    storage ? storage.el : null,
    devices.card,
    pairCard(devices.show),
    h(
      "section",
      { class: "account-card" },
      h("h2", {}, "Sign out"),
      h("p", { class: "meta" }, "Ends this session on this device only."),
      h("p", {}, signOutButton(onSignOut, signingOut)),
    ),
  );
}

/** The Sign out button, already at SIGNING_OUT while one is under way. */
function signOutButton(onSignOut, signingOut) {
  const button = h("button", { type: "button", class: "outline", "data-sign-out": true, onclick: onSignOut }, icon("sign-out"), "Sign out");
  if (signingOut) markSigningOut(button);
  return button;
}
