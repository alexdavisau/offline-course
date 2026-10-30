// "Quit app" in the local app's header (final review I2): the packaged app
// has no window of its own to close, so the page stops it. It asks first,
// then POSTs /api/local/quit; the app answers, finishes what it was doing
// and exits, and the page says how to start it again.

import { h, icon } from "../ui.js";

export const QUIT_ASK = "Quit the app? This page stops working until you open Offline Course again.";
export const QUIT_ASK_UNSAVED = "Some of your typing isn't saved yet and will be lost.\n\nQuit the app anyway? This page stops working until you open Offline Course again.";

/**
 * Asks, then stops the app. `d`: `confirm(question)`, `quit()` (the
 * request), `unsaved()` (typing not yet saved), `stopped()` (show the
 * stopped page) and `failed(error)`.
 */
export async function quitApp(d) {
  if (!d.confirm(d.unsaved() ? QUIT_ASK_UNSAVED : QUIT_ASK)) return;
  try {
    await d.quit();
  } catch (e) {
    d.failed(e);
    return;
  }
  d.stopped();
}

/** The header button: an icon on phones, as the sign-out button is. */
export function quitButton(d) {
  return h(
    "button",
    { type: "button", class: "outline signout quit", onclick: () => quitApp(d), "aria-label": "Quit app", title: "Quit app" },
    icon("power"),
    h("span", { class: "signout-text quit-text" }, "Quit app"),
  );
}

/** What the page shows once the app has stopped. */
export function stoppedView() {
  return h(
    "main",
    { class: "page" },
    h("h1", {}, "The app has stopped"),
    h("p", {}, "You can close this tab. To carry on, open Offline Course again (or run trainer): your progress is kept."),
  );
}
