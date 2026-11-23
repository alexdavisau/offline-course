// Phase 17 Task 7: the installable app shell (PWA design sections 3.1 and
// 3.4). The Safari home-screen guide, the long-lived sign-in asked for only
// by the installed app, and the device lists on the account page and in
// the admin's user list, each with its kind and Remove.
import { test } from "node:test";
import assert from "node:assert/strict";
import { walk } from "./fake_dom.mjs";
import { shouldShowInstallGuide, deviceName, installGuide, startServiceWorker } from "../../web/offline/install.js";
import { loginView } from "../../web/views/login.js";
import { devicesCard } from "../../web/views/account.js";
import { userDevices } from "../../web/views/admin_users.js";

const IPHONE_SAFARI = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1";
const IPAD_SAFARI = "Mozilla/5.0 (iPad; CPU OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1";
// iPadOS asks for desktop sites by default: a Mac's user agent, with touch.
const IPAD_DESKTOP = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15";
const IPHONE_CHROME = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/131.0.6778.73 Mobile/15E148 Safari/604.1";
const IPHONE_FIREFOX = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) FxiOS/132.0 Mobile/15E148 Safari/605.1.15";
const ANDROID_CHROME = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";
const ANDROID_TABLET = "Mozilla/5.0 (Linux; Android 14; SM-X710) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const MAC_SAFARI = IPAD_DESKTOP;
const WINDOWS_EDGE = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0";

const text = (el) => el.textContent;
const find = (root, pred) => walk(root).find(pred);
const button = (root, label) => find(root, (n) => n.tag === "button" && text(n) === label);

/** Replaces fetch for one test: answers by "METHOD path", records calls. */
function stubFetch(answers) {
  const calls = [];
  globalThis.fetch = async (path, init = {}) => {
    calls.push({ method: init.method, path, body: init.body ? JSON.parse(init.body) : undefined });
    const a = answers[`${init.method} ${path}`];
    const [status, body] = a === undefined ? [404, { error: "no such endpoint" }] : a;
    return { ok: status < 300, status, json: async () => (body === null ? Promise.reject(new Error("no body")) : body) };
  };
  return calls;
}

const settle = () => new Promise((r) => setTimeout(r, 0));

// ---------- the Safari guide ----------

test("install_guide_only_ios_safari_not_standalone", () => {
  const show = (ua, extra = {}) => shouldShowInstallGuide({ ua, standalone: false, dismissed: false, ...extra });
  assert.equal(show(IPHONE_SAFARI), true, "iPhone Safari");
  assert.equal(show(IPAD_SAFARI), true, "iPad Safari");
  assert.equal(show(IPAD_DESKTOP, { touchPoints: 5 }), true, "iPad asking for desktop sites");
  // Installed already, or dismissed with Not now: never again.
  assert.equal(show(IPHONE_SAFARI, { standalone: true }), false);
  assert.equal(show(IPHONE_SAFARI, { dismissed: true }), false);
  // Not Safari on iOS, or not iOS at all.
  for (const ua of [IPHONE_CHROME, IPHONE_FIREFOX, ANDROID_CHROME, WINDOWS_EDGE, "", undefined]) {
    assert.equal(show(ua), false, String(ua));
  }
  assert.equal(show(MAC_SAFARI), false, "a Mac (no touch) is a laptop");
});

test("the guide says how to add the app, names it, and Not now dismisses it", () => {
  let dismissed = 0;
  const el = installGuide({ appName: "Acme Learning", onDismiss: () => dismissed++ });
  const all = text(el);
  assert.match(all, /Add to your home screen/);
  assert.match(all, /Share/);
  assert.match(all, /Add to Home Screen/);
  assert.match(all, /Open Acme Learning from your home screen and sign in once/);
  button(el, "Not now").fire("click");
  assert.equal(dismissed, 1);
});

// ---------- signing in ----------

test("a device name is a short readable label from the user agent", () => {
  assert.equal(deviceName(IPHONE_SAFARI), "iPhone");
  assert.equal(deviceName(IPAD_SAFARI), "iPad");
  assert.equal(deviceName(IPAD_DESKTOP, 5), "iPad");
  assert.equal(deviceName(ANDROID_CHROME), "Android phone");
  assert.equal(deviceName(ANDROID_TABLET), "Android tablet");
  // A mobile browser it doesn't know is a phone.
  assert.equal(deviceName("Mozilla/5.0 (Mobile; rv:48.0) Gecko/48.0 Firefox/48.0 KAIOS/2.5"), "Phone");
  // No mobile signal at all (an installed app on a desktop): a computer, never "Phone".
  for (const ua of [WINDOWS_EDGE, MAC_SAFARI, "", undefined, "x".repeat(500)]) {
    const n = deviceName(ua);
    assert.equal(n, "Computer");
  }
  for (const ua of [IPHONE_SAFARI, ANDROID_CHROME, WINDOWS_EDGE]) {
    const n = deviceName(ua);
    assert.ok(n.length >= 1 && n.length <= 60 && !/[\x00-\x1f\x7f]/.test(n), n);
  }
});

async function signIn({ standalone, ua }) {
  globalThis.matchMedia = (q) => ({ matches: q === "(display-mode: standalone)" ? standalone : false, media: q });
  Object.defineProperty(globalThis, "navigator", { value: { userAgent: ua, maxTouchPoints: 5 }, configurable: true });
  const calls = stubFetch({ "POST /api/login": [200, { ok: true }] });
  let signedIn = 0;
  const page = loginView({ onSignedIn: async () => signedIn++ });
  const inputs = walk(page).filter((n) => n.tag === "input");
  inputs.find((n) => n.attrs.id === "username").value = "ada";
  inputs.find((n) => n.attrs.id === "password").value = "secret";
  find(page, (n) => n.tag === "form").fire("submit");
  await settle();
  assert.equal(signedIn, 1);
  const login = calls.find((c) => c.path === "/api/login");
  return login.body;
}

test("login_sends_device_name_when_standalone", async () => {
  // The installed app asks for the long-lived device sign-in, named.
  const app = await signIn({ standalone: true, ua: IPHONE_SAFARI });
  assert.deepEqual(app, { username: "ada", password: "secret", device_name: "iPhone" });
  // A Safari tab never does: the normal 30-day session.
  const tab = await signIn({ standalone: false, ua: IPHONE_SAFARI });
  assert.deepEqual(tab, { username: "ada", password: "secret" });
  assert.ok(!("device_name" in tab));
});

// ---------- the account page's Devices ----------

const DEVICES = [
  { id: "p1", name: "iPhone", kind: "app", created_at: 1_800_000_000, last_seen: 1_800_000_000, revoked: false },
  { id: "d1", name: "MacBook Pro", kind: "desktop", created_at: 1_800_000_000, last_seen: 1_800_000_100, revoked: false },
  { id: "old", name: "Old Mac", kind: "desktop", created_at: 1, last_seen: 1, revoked: true },
];

test("devices_list_shows_kind_and_remove", async () => {
  const calls = stubFetch({
    "GET /api/account/devices": [200, DEVICES],
    "POST /api/account/devices/p1/revoke": [204, null],
  });
  globalThis.window = { confirm: () => true };
  const card = devicesCard();
  await settle();
  const rows = walk(card).filter((n) => n.tag === "li" && n.className.includes("device"));
  assert.equal(rows.length, 2, "revoked devices are not listed");
  assert.match(text(rows[0]), /iPhone/);
  assert.match(text(rows[0]), /Phone app/);
  assert.match(text(rows[1]), /MacBook Pro/);
  assert.match(text(rows[1]), /Local app/);
  assert.ok(button(rows[0], "Remove") && button(rows[1], "Remove"), "each has Remove");
  button(rows[0], "Remove").fire("click");
  await settle();
  assert.ok(calls.some((c) => c.method === "POST" && c.path === "/api/account/devices/p1/revoke"));
  assert.match(text(card), /iPhone is signed out\./);
});

test("Remove does nothing when the person cancels", async () => {
  const calls = stubFetch({ "GET /api/account/devices": [200, DEVICES] });
  globalThis.window = { confirm: () => false };
  const card = devicesCard();
  await settle();
  button(card, "Remove").fire("click");
  await settle();
  assert.ok(!calls.some((c) => c.method === "POST"));
});

// ---------- the admin's user list ----------

test("admin_user_devices_remove", async () => {
  const user = { id: "u-kim", display_name: "Kim", username: "kim" };
  const calls = stubFetch({
    "GET /api/admin/users/u-kim/devices": [200, DEVICES],
    "POST /api/admin/users/u-kim/devices/d1/revoke": [204, null],
  });
  let asked = "";
  globalThis.window = { confirm: (q) => ((asked = q), true) };
  const panel = userDevices(user);
  button(panel, "Devices").fire("click");
  await settle();
  const rows = walk(panel).filter((n) => n.tag === "li" && n.className.includes("device"));
  assert.equal(rows.length, 2);
  assert.match(text(rows[0]), /Phone app/);
  assert.match(text(rows[1]), /Local app/);
  button(rows[1], "Remove").fire("click");
  await settle();
  assert.match(asked, /MacBook Pro/);
  assert.match(asked, /Kim/);
  assert.ok(calls.some((c) => c.method === "POST" && c.path === "/api/admin/users/u-kim/devices/d1/revoke"));
  // The list is read again after the change.
  assert.equal(calls.filter((c) => c.method === "GET").length, 2);
});

test("a person with no devices says so", async () => {
  stubFetch({ "GET /api/admin/users/u-lee/devices": [200, []] });
  const panel = userDevices({ id: "u-lee", display_name: "Lee", username: "lee" });
  button(panel, "Devices").fire("click");
  await settle();
  assert.match(text(panel), /No devices/);
});

// ---------- the service worker: the installed app only (final review I1) ----------

/** A window whose `(display-mode: standalone)` is `standalone`. */
const win = (standalone) => ({ matchMedia: (q) => ({ matches: standalone && /display-mode:\s*standalone/.test(q) }) });

/** navigator.serviceWorker with `regs` registered; records calls. */
function fakeNav(regs = []) {
  const calls = [];
  const serviceWorker = {
    async register(url, opts) {
      calls.push(["register", url, opts]);
      return {};
    },
    async getRegistrations() {
      calls.push(["getRegistrations"]);
      return regs.map((name) => ({ unregister: async () => (calls.push(["unregister", name]), true) }));
    },
  };
  return { calls, nav: { serviceWorker } };
}

function fakeCacheNames(names) {
  const left = new Set(names);
  return { left, keys: async () => [...left], delete: async (n) => left.delete(n) };
}

test("the worker is registered only in the installed app", async () => {
  const { calls, nav } = fakeNav();
  const caches = fakeCacheNames(["shell-abc", "offline-assets-u1"]);
  await startServiceWorker({ nav, win: win(true), caches });
  assert.deepEqual(calls, [["register", "/sw.js", { scope: "/" }]]);
  assert.deepEqual([...caches.left], ["shell-abc", "offline-assets-u1"], "nothing cleared in the app");
});

test("a page that isn't the installed app unregisters every worker and drops the shell caches, keeping waiting images", async () => {
  const { calls, nav } = fakeNav(["one", "two"]);
  const caches = fakeCacheNames(["shell-old", "shell-new", "offline-assets-u1", "offline-assets-u2", "other"]);
  await startServiceWorker({ nav, win: win(false), caches });
  assert.deepEqual(calls, [["getRegistrations"], ["unregister", "one"], ["unregister", "two"]], "never registers");
  assert.deepEqual([...caches.left], ["offline-assets-u1", "offline-assets-u2", "other"]);
});

test("a browser without service workers is left alone", async () => {
  const caches = fakeCacheNames(["shell-x"]);
  await startServiceWorker({ nav: {}, win: win(false), caches });
  await startServiceWorker({ nav: {}, win: win(true), caches });
  await startServiceWorker({ nav: undefined, win: win(false), caches: undefined });
  assert.deepEqual([...caches.left], ["shell-x"]);
});
