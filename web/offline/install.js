// The installable app (Plan 17 Task 7; PWA design sections 3.1 and 3.4).
//
// iOS has no install prompt, so in Safari on an iPhone or iPad, when the
// app isn't installed, the site shows a short "Add to your home screen"
// guide once; Not now dismisses it for good on that device. The installed
// app (standalone display mode) is the only place that asks for the
// long-lived device sign-in, named from the user agent.

import { h, icon } from "../ui.js";

/** Where "Not now" is remembered (this device's browser storage). */
export const DISMISSED_KEY = "trainer.installGuideDismissed";

/** Whether the page runs as the installed app (spec section 3.4: the sole
 * test for the long-lived sign-in and for offline). */
export function isStandalone(win = globalThis) {
  return !!(win.matchMedia && win.matchMedia("(display-mode: standalone)").matches);
}

/**
 * The service worker (web/sw.js), server role: registered only in the
 * installed app. Any other page (a laptop browser, a Safari tab)
 * unregisters every worker and deletes the "shell-*" caches, cleaning up
 * after a 0.16.0 that registered it everywhere (final review I1). The
 * "offline-assets-*" caches and IndexedDB are never touched, so answers
 * waiting on a phone survive. Browsers without service workers are left
 * alone.
 */
export async function startServiceWorker({ nav = globalThis.navigator, win = globalThis, caches = globalThis.caches } = {}) {
  if (!nav || !("serviceWorker" in nav)) return;
  if (isStandalone(win)) {
    await nav.serviceWorker.register("/sw.js", { scope: "/" });
    return;
  }
  for (const reg of await nav.serviceWorker.getRegistrations()) await reg.unregister();
  if (!caches) return;
  for (const name of await caches.keys()) if (name.startsWith("shell-")) await caches.delete(name);
}

/** iPhone or iPad, from the user agent. iPadOS asks for desktop sites by
 * default and then names a Mac, which has no touch screen. */
function appleDevice(ua, touchPoints) {
  if (/\biPhone\b|\biPod\b/.test(ua)) return "iPhone";
  if (/\biPad\b/.test(ua) || (/\bMacintosh\b/.test(ua) && touchPoints > 1)) return "iPad";
  return null;
}

/** Other browsers on iOS also say "Safari" in their user agent. */
const NOT_SAFARI = /\b(CriOS|FxiOS|EdgiOS|OPiOS|OPT|YaBrowser|GSA|DuckDuckGo|Brave|FBAN|FBAV|Instagram|Line)\//;

/** Whether to show the home-screen guide: Safari on an iPhone or iPad,
 * not installed, not dismissed. `touchPoints` is `navigator.maxTouchPoints`. */
export function shouldShowInstallGuide({ ua, standalone, dismissed, touchPoints = 0 }) {
  if (standalone || dismissed || typeof ua !== "string") return false;
  return !!appleDevice(ua, touchPoints) && /\bSafari\//.test(ua) && !NOT_SAFARI.test(ua);
}

/** Whether the phone rules apply (PWA design section 3.3): the installed
 * app, or a window as narrow as a phone's (the 800 px breakpoint the
 * lesson page's phone layout already uses). A laptop browser and the
 * local app at full width are unchanged. */
export function onPhone(win = globalThis) {
  return isStandalone(win) || !!(win.matchMedia && win.matchMedia("(max-width: 800px)").matches);
}

/** Whether the phone rules apply for `me` (/api/me): only in the server
 * role, and only on a phone (onPhone). The local app keeps its own pages
 * at any width, even though its modules carry a phone window too. */
export function phoneRules(me, win = globalThis) {
  return !!me && me.role === "server" && onPhone(win);
}

/** The name a computer's sign-in gets: an app installed on a desktop. */
export const COMPUTER_NAME = "Computer";

/** A short readable name for this device's sign-in ("iPhone", "iPad",
 * "Android phone", "Android tablet", "Phone" for another mobile browser,
 * else "Computer": no mobile sign in the user agent means a desktop);
 * 1 to 60 characters. */
export function deviceName(ua, touchPoints = 0) {
  const s = typeof ua === "string" ? ua : "";
  const apple = appleDevice(s, touchPoints);
  if (apple) return apple;
  if (/\bAndroid\b/.test(s)) return /\bMobile\b/.test(s) ? "Android phone" : "Android tablet";
  return /Mobi/.test(s) ? "Phone" : COMPUTER_NAME;
}

/** The guide as a bottom sheet (approved mockup, "Get the app"): Terry,
 * the three steps, and Not now, which calls `onDismiss`. */
export function installGuide({ appName, onDismiss }) {
  const key = (name, label) => h("span", { class: "key" }, icon(name, 14), label);
  const sheet = h(
    "dialog",
    { class: "sheet install-sheet", "aria-labelledby": "install-title" },
    h("span", { class: "grab", "aria-hidden": "true" }),
    h("div", { class: "install-head" }, h("img", { src: "/avatars/terry.svg", alt: "", width: 56, height: 56 }), h("h2", { id: "install-title" }, "Add to your home screen")),
    h("p", { class: "meta" }, "The app stays signed in, and simple lessons work with no signal, on a train or a plane."),
    h(
      "ol",
      { class: "install-steps" },
      h("li", {}, h("span", { class: "num" }, "1"), h("span", {}, "Tap ", key("share", "Share"), " in the bar below")),
      h("li", {}, h("span", { class: "num" }, "2"), h("span", {}, "Choose ", key("add-square", "Add to Home Screen"))),
      h("li", {}, h("span", { class: "num" }, "3"), h("span", {}, "Open ", h("b", {}, appName), " from your home screen and sign in once")),
    ),
    h("button", { type: "button", onclick: () => onDismiss() }, "Not now"),
  );
  return sheet;
}

/** Shows the guide when [`shouldShowInstallGuide`] says so. Any way of
 * closing it (Not now, or Escape on a keyboard) dismisses it for good. */
export function offerInstall({ appName, storage, nav = globalThis.navigator, win = globalThis }) {
  let dismissed = false;
  try {
    dismissed = !!storage && storage.getItem(DISMISSED_KEY) === "1";
  } catch {
    // Storage blocked: show it; Not now still closes it for this visit.
  }
  const show = shouldShowInstallGuide({ ua: nav && nav.userAgent, standalone: isStandalone(win), dismissed, touchPoints: (nav && nav.maxTouchPoints) || 0 });
  if (!show) return null;
  const sheet = installGuide({ appName, onDismiss: () => sheet.close() });
  sheet.addEventListener("close", () => {
    try {
      if (storage) storage.setItem(DISMISSED_KEY, "1");
    } catch {
      // Not remembered; it shows again next visit.
    }
    sheet.remove();
  });
  document.body.append(sheet);
  sheet.showModal();
  return sheet;
}
