// What the tester does to the page: each action is one click (a press, a
// tap or a key press), counted on the recorder's step, and returns once the
// next screen is ready: the router's `data-ready` (design §6), or the
// condition given. No next screen within the step limit is a `hang`.
import { assertScratchTarget } from "./guard.mjs";

export const STEP_MS = 15_000; // the default step limit (§5)

/** Thrown after a `hang` is recorded: the step can't go on. */
export class Hang extends Error {}

// The route's number once drawn; absent while a route loads (web/app.js).
const readyNow = () => document.getElementById("view")?.dataset.ready ?? null;

export class Act {
  /**
   * `baseUrl` is the scratch server; without it, the page's own origin.
   * `allowRemote`: it may be off loopback (--allow-remote-target, guard.mjs).
   */
  constructor(page, recorder, { baseUrl = null, stepMs = STEP_MS, allowRemote = false } = {}) {
    this.allowRemote = allowRemote;
    this.page = page;
    this.recorder = recorder;
    this.baseUrl = baseUrl ? baseUrl.replace(/\/$/, "") : null;
    this.stepMs = stepMs;
  }

  click(locator, opts) {
    return this.#act(`click ${locator}`, (timeout) => locator.click({ timeout }), opts);
  }
  /** A double click counts as two. */
  dblclick(locator, opts) {
    this.recorder.click();
    return this.#act(`double-click ${locator}`, (timeout) => locator.dblclick({ timeout }), opts);
  }
  fill(locator, text, opts) {
    return this.#act(`fill ${locator}`, (timeout) => locator.fill(text, { timeout }), opts);
  }
  type(text, opts) {
    return this.#act("type", () => this.page.keyboard.type(text), opts);
  }
  press(key, opts) {
    return this.#act(`press ${key}`, () => this.page.keyboard.press(key), opts);
  }
  /** One paste-like action done in the page: `fn(arg)` runs there. */
  evaluate(what, fn, arg, opts) {
    return this.#act(what, () => this.page.evaluate(fn, arg), opts);
  }
  /** Opens `hash` (`#/…`): the first time by URL, then as the address bar would. */
  goto(hash, opts) {
    const base = this.baseUrl ?? new URL(this.page.url()).origin;
    assertScratchTarget(base, { allowRemote: this.allowRemote });
    const there = this.page.url().startsWith(base + "/");
    return this.#act(`goto ${hash}`, (timeout) => (there
      ? this.page.evaluate((h) => {
        if (location.hash === h) window.dispatchEvent(new HashChangeEvent("hashchange"));
        else location.hash = h;
      }, hash)
      : this.page.goto(`${base}/${hash}`, { timeout })), opts);
  }
  /** The browser's Back and Forward buttons (the hash routes stay in one document). */
  back(opts) {
    return this.#act("back", (timeout) => this.page.goBack({ timeout }), opts);
  }
  forward(opts) {
    return this.#act("forward", (timeout) => this.page.goForward({ timeout }), opts);
  }
  /** A reload starts a new document, so any `data-ready` is the next one. */
  reload(opts) {
    return this.#act("reload", (timeout) => this.page.reload({ timeout }), { fresh: true, ...opts });
  }

  /**
   * Counts one click, does `action`, then waits: `waitFor` a Locator (until
   * visible), a function `({timeout}) => Promise`, `null` for no wait, or
   * by default a `data-ready` different from the one before.
   */
  async #act(what, action, { waitFor, timeoutMs = this.stepMs, fresh = false } = {}) {
    this.recorder.click();
    const t0 = Date.now();
    const left = () => Math.max(1, timeoutMs - (Date.now() - t0));
    const before = fresh || waitFor !== undefined ? null : await this.page.evaluate(readyNow).catch(() => null);
    try {
      await action(left());
      if (waitFor === null) return;
      if (waitFor === undefined) {
        await this.page.waitForFunction((b) => {
          const r = document.getElementById("view")?.dataset.ready;
          return r !== undefined && r !== b;
        }, before, { timeout: left() });
      } else if (typeof waitFor === "function") await waitFor({ timeout: left() });
      else await waitFor.waitFor({ state: "visible", timeout: left() });
    } catch (e) {
      if (e?.name !== "TimeoutError") throw e;
      this.recorder.problem({ kind: "hang", detail: `${what}: no next screen within ${timeoutMs / 1000} s` });
      throw new Hang(what);
    }
  }
}

/** Signs in through the invite page (`#/invite/<secret>`), as a learner would. */
export async function signIn(act, inviteUrl, password) {
  const hash = new URL(inviteUrl).hash;
  if (!hash.startsWith("#/invite/")) throw new Error(`not an invite link: ${inviteUrl}`);
  const page = act.page;
  await act.goto(hash);
  await act.fill(page.locator("#new-password"), password, { waitFor: null });
  await act.fill(page.locator("#confirm-password"), password, { waitFor: null });
  // Signed in, the app routes to the library (`invited`, web/app.js).
  await act.click(page.locator("form.invite button[type=submit]"));
  const at = await page.evaluate(() => location.hash);
  if (at !== "#/") throw new Error(`signing in ended at ${at}, not the library`);
  act.recorder.signedIn = true; // from now on, a 401 from /api/me is a lost session
}

/** Sideways scroll on the page (§5). */
export function checkOverflow(page) {
  return page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
}
