// Hash router, learner bootstrap and the header. The library, module,
// lesson and progress views live in views/.
// Strings are always set as text here; see views/lesson.js for the one
// place server-rendered lesson HTML goes in.

import * as api from "./api.js";
import { h, icon, errorBox, xpChip, streakChip, compactChip, helpMenu, adminNav } from "./ui.js";
import { libraryView, offlineLibraryView } from "./views/library.js";
import { moduleView, offlineModuleView } from "./views/module.js";
import { phoneLessonView, phoneWaiting, keptAtSignInText, sessionEnded } from "./views/phone.js";
import { lessonView } from "./views/lesson.js";
import { progressView } from "./views/progress.js";
import { certificateView } from "./views/certificate.js";
import { settingsView } from "./views/settings.js";
import { loginView } from "./views/login.js";
import { inviteView } from "./views/invite.js";
import { accountView, confirmSignOut, endSession, freePhoneSpace, markSigningOut, redrawAfterRefusedSignOut } from "./views/account.js";
import { adminUsersView } from "./views/admin_users.js";
import { siteNameView } from "./views/admin_site.js";
import { profilesView } from "./views/profiles.js";
import { pairView } from "./views/pair.js";
import { getAppView } from "./views/get_app.js";
import { quitButton, stoppedView } from "./views/quit.js";
import { facilitatorEventsView, eventFormView } from "./views/facilitator_events.js";
import { facilitatorRosterView } from "./views/facilitator_roster.js";
import { facilitatorConsoleView } from "./views/facilitator_console.js";
import { eventCardsView } from "./views/event_cards.js";
import { eventLeaderboardView } from "./views/event_leaderboard.js";
import { eventEntryView, eventLinkOf, rememberEventLink, takeEventLink, forgetEventLink } from "./views/event_entry.js";
import { eventBar, pauseOverlay, liveEvent, eventHome, pollMs, statusKey, memberChromeOn } from "./views/event_bar.js";
import { discardOpenDrafts, dropKeptDrafts, hasKeptDrafts, unsavedWork } from "./views/lesson.js";
import { manageCoursesView } from "./views/manage_courses.js";
import { manageCourseView } from "./views/manage_course.js";
import { manageSourcesView } from "./views/manage_sources.js";
import { manageUpdatesView } from "./views/manage_updates.js";
import { manageGroupsView } from "./views/manage_groups.js";
import { insightsRoute } from "./views/manage_insights.js";
import { splitHash } from "./links.js";
import { adminTabs, atLeast, firstAdminTab, oldRoute, topNav } from "./nav.js";
import { authoringView } from "./views/authoring.js";
import { reminders } from "./views/reminders.js";
import { avatarImg, chosenAvatar } from "./avatars.js";
import { appName, showAppName } from "./theme_choice.js";
import { offerInstall, isStandalone, startServiceWorker } from "./offline/install.js";
import { createStore } from "./offline/store.js";
import { openIdb, deleteIdb } from "./offline/idb.js";
import { oneAtATime, syncNow, stillSignedIn } from "./offline/sync.js";

const view = document.getElementById("view");
const brand = document.getElementById("brand");
const headerEnd = document.getElementById("topbar-end");

let siteTheme; // /api/theme: this person's theme as the server worked it out, and the app name
let theme; // siteTheme with the user's preferences applied
let prefs = {}; // /api/prefs (signed in on the server, or the local profile's)
let me; // /api/me; undefined = not yet asked; {role: "server"} without id = signed out
let afterLogin = null; // the page asked for before the sign-in page took over
let learner; // undefined = not yet asked; null = first run
let summary = null; // /api/progress for the header chips and the continue banner
let seq = 0; // bumps on every navigation so slow views never render stale
let leaveHooks = [];
// A member's event (server role): the last /api/event/status reply, and the
// message of a 409 (an event this server version can't read).
let eventStatus = null;
let eventProblem = null;
let eventStart = true; // the first page after loading or signing in: a member starts in their event

const DEFAULT_THEME = { name: "arcade", display_name: "Arcade", game: true, mode: "dark", logo_url: null };

// ---------- header ----------

async function loadTheme() {
  try {
    siteTheme = await api.theme();
  } catch {
    // No signal in the installed app: the theme it last had.
    const kept = keptIdentity();
    siteTheme = (kept && kept.theme) || DEFAULT_THEME;
  }
  applyPrefs();
  const logo = theme.logo_url ? h("img", { class: "logo", src: `${theme.logo_url}?v=${Date.now()}`, alt: "", width: 28, height: 28 }) : icon("mark", 28);
  // The app's name (`app_name`: the admin's on the server, whichever theme
  // is in use) in the header and the browser title; certificates name it too.
  showAppName(theme, brand, logo);
  syncThemeColour();
}

/** The browser's bar, and the installed app's status bar, take the
 * header's colour (the theme's surface, in the current light or dark). */
function syncThemeColour() {
  const meta = document.querySelector('meta[name="theme-color"]');
  const surface = getComputedStyle(document.documentElement).getPropertyValue("--surface").trim();
  if (meta && surface) meta.setAttribute("content", surface);
}

/** The installable app (Plan 17 Task 7), server role only: the service
 * worker in the installed app (removed from any other page), and in
 * Safari on an iPhone or iPad the home-screen guide. Once per page load. */
let pwaStarted = false;
function startPwa() {
  if (pwaStarted || !isServer()) return;
  pwaStarted = true;
  startServiceWorker().catch((e) => console.error("The app couldn't be set up for offline use:", e));
  offerInstall({ appName: appName(theme), storage: storage() });
  // Sync my courses quietly (design section 3.7): now, if there's signal,
  // and whenever the signal comes back.
  window.addEventListener("online", () => syncCourses());
  if (navigator.onLine) syncCourses();
}

/** The installed app only (design section 3.4): a Safari tab is online only. */
function standalone() {
  return isStandalone();
}

// ---------- the installed app with no signal (design sections 3.5, 3.6) ----------

/** A request that never reached the server (no signal, or it's down). */
const noSignal = (e) => !!e && e.status === 0;

// Who was signed in, kept so the installed app opens with no signal: /api/me,
// /api/learner and /api/theme as they last answered. Standalone only.
const PHONE_IDENTITY = "trainer.phoneIdentity";

function keepIdentity() {
  if (!standalone() || !isServer() || !me.id || !learner) return;
  try {
    storage().setItem(PHONE_IDENTITY, JSON.stringify({ me, learner, theme: siteTheme }));
  } catch {
    // Not kept: with no signal the app asks for the server instead.
  }
}

function keptIdentity() {
  if (!standalone()) return null;
  try {
    const kept = JSON.parse(storage().getItem(PHONE_IDENTITY) || "null");
    return kept && kept.me && kept.me.id && kept.learner ? kept : null;
  } catch {
    return null;
  }
}

function forgetIdentity() {
  try {
    storage().removeItem(PHONE_IDENTITY);
  } catch {
    // Nothing kept.
  }
}

/** `online()`, or with no signal in the installed app, `offline()` (the
 * page from the phone's storage); the network error when there is none. */
async function offlineOr(online, offline) {
  try {
    return await online();
  } catch (e) {
    if (!noSignal(e) || !standalone()) throw e;
    const page = await offline();
    if (!page) throw e;
    return page;
  }
}

// The signed-in person's phone storage, opened once per person.
let phoneStore = null; // {userId, store}
async function phoneStoreFor(userId) {
  if (!phoneStore || phoneStore.userId !== userId) phoneStore = { userId, store: createStore(await openIdb(userId)) };
  return phoneStore.store;
}

/** The phone store for the installed app's signed-in person, else null. */
async function currentPhoneStore() {
  // Not while signing out: the store may be about to be freed (M7).
  return !signingOut && standalone() && isServer() && me && me.id ? phoneStoreFor(me.id) : null;
}

/** The last sync's result (web/offline/sync.js syncNow), for the phone screens. */
let lastSync = null;

/**
 * Sync my courses: one at a time, a trigger during a sync folded into one
 * run after it. `{manual: true}` is the button (it sends refused answers
 * again). Resolves the result, or null where the phone app doesn't sync
 * (not installed, the local app, or nobody signed in). A 401 from the
 * server shows the sign-in page through api.js's handler.
 */
const syncCourses = oneAtATime(async (opts = {}) => {
  if (signingOut || !standalone() || !isServer() || !me || !me.id) return null;
  // The store is this person's: the sync stops the moment someone else
  // (or nobody) is signed in, so their answers never go with another's
  // session (Task 10 review I4).
  // Signing out stops it too, at its next request (final review M2).
  const userId = me.id;
  const sameUser = stillSignedIn(userId, { me: () => me, signingOut: () => signingOut });
  let result;
  try {
    result = await syncNow({ api, store: await phoneStoreFor(userId), userId, manual: !!opts.manual, sameUser });
  } catch (e) {
    console.error("Sync my courses failed:", e);
    return null;
  }
  if (result.otherUser) return null;
  // Signed out (the device removed, or the session ended): every answer
  // stays on the phone and goes after that person signs in again (review
  // focus 3). The 401 went through api.js's unauthorised handler, which
  // shows the sign-in page with the count waiting (final review M1).
  lastSync = result;
  return lastSync;
});

/** The theme follows who is signed in and their choice (server role):
 * a fresh /theme.css and /api/theme, then the header. */
async function reskin() {
  refreshThemeCss();
  await loadTheme();
  renderHeader();
}

/** Applies the user's preferences: `game: false` turns the theme's game
 * layer off for them only; the editor size and reduced motion style the page. */
function applyPrefs() {
  theme = { ...siteTheme, game: !!siteTheme.game && prefs.game !== false };
  document.body.classList.toggle("game-on", theme.game);
  document.body.classList.toggle("game-off", !theme.game);
  document.body.classList.toggle("reduced-motion", prefs.reduced_motion === true);
  const root = document.documentElement.style;
  if (prefs.editor_font_px) root.setProperty("--editor-font-px", `${prefs.editor_font_px}px`);
  else root.removeProperty("--editor-font-px");
}

async function loadPrefs() {
  prefs = {};
  if (isServer() && !me.id) return;
  try {
    prefs = (await api.prefs()) || {};
  } catch (e) {
    // Server: the session ended. Local: no profile yet (first run).
    if (e.status === 401 && isServer()) throw e;
    // Defaults do; the page still works.
  }
}

/** The account page saved new preferences. */
function prefsSaved(saved) {
  const themeBefore = prefs.theme || null;
  prefs = saved || {};
  // The header's avatar follows a new choice at once.
  if (summary) summary.avatar = chosenAvatar(prefs, summary);
  applyPrefs();
  renderHeader();
  // A new theme choice re-skins the page (the server works out which).
  if ((prefs.theme || null) !== themeBefore) reskin();
}

/** Swaps in a fresh /theme.css, keeping the old sheet until the new one loads. */
function refreshThemeCss() {
  const old = document.querySelector('link[rel="stylesheet"][href^="/theme.css"]');
  if (!old) return;
  const fresh = h("link", { rel: "stylesheet", href: `/theme.css?v=${Date.now()}` });
  const done = () => {
    old.remove();
    syncThemeColour();
  };
  fresh.addEventListener("load", done);
  fresh.addEventListener("error", done);
  old.after(fresh);
}

/** After the configurator saves or switches the theme: re-skin without a reload. */
async function reloadTheme() {
  refreshThemeCss();
  await loadTheme();
  renderHeader();
  route();
}

async function loadSummary() {
  try {
    summary = await api.progress(-new Date().getTimezoneOffset());
  } catch (e) {
    if (e.status === 401) throw e;
    summary = null; // the header and banner do without; the page still works
  }
}

// The ? menu (spec section 2b): one, kept across header redraws, so a
// redraw while it is open leaves it open.
let help = null;

function renderHeader() {
  const nav = topNav(me);
  const local = !!me && me.role === "local";
  const end = [];
  if (learner && summary && theme.game) end.push(streakChip(summary), xpChip(summary), compactChip(summary));
  if (nav.help) end.push((help ||= helpMenu()));
  // The learner's avatar (identity, so shown with the game layer off too),
  // or the generic icon when the summary couldn't load.
  const face = () => (summary && summary.avatar ? avatarImg(summary.avatar, { size: 28, cls: "header-avatar" }) : icon("user"));
  // On the server the name opens the profile (an icon on phones);
  // Sign out lives there, not in the header (Plan 18, Open point 1).
  if (learner && isServer() && me.id) end.push(h("a", { class: "learner account-link", href: "#/account", title: "Your profile", "aria-label": `Your profile: ${learner.name}` }, face(), h("span", { class: "account-name" }, learner.name)));
  // In the local app the name opens the profiles page, whose Theme card
  // leads to the theme page.
  else if (learner) end.push(h("a", { class: "learner account-link", href: "#/profiles", title: "Profiles", "aria-label": `Profiles: ${learner.name}` }, face(), h("span", { class: "account-name" }, learner.name)));
  // The local app has no window to close: the page stops it (I2).
  if (local) end.push(quitButton(quitDeps));
  // Each top link from the one rule (web/nav.js): Events and Admin for
  // anyone at least facilitator, Get the app on the server. The installed
  // app is the app, so it has no Get the app.
  for (const a of document.querySelectorAll(".topbar nav [data-nav]")) {
    const k = a.dataset.nav;
    a.hidden = !nav.links.includes(k) || (k === "get-app" && standalone());
  }
  document.body.classList.toggle("signed-out", isServer() && !me.id);
  document.body.classList.toggle("signed-in", isServer() && !!me.id);
  headerEnd.replaceChildren(...end);
}

// ---------- a member's event (server role) ----------

const bar = eventBar();
// The assignment reminder (Plan 2e, Alex Q2): once after sign-in.
const reminderSlot = h("div", { class: "reminder-slot" });
const reminder = reminders(reminderSlot);
const overlay = pauseOverlay([view, document.querySelector(".topbar"), bar.el, reminderSlot]);
document.querySelector(".topbar").after(bar.el);
bar.el.after(reminderSlot);
document.body.append(overlay.el);
let statusListeners = new Set();
let pollTimer = null;
let pollToken = 0;
let pollFailures = 0;
let eventKey = statusKey(null);
let firstPoll = null; // resolves once the first poll after sign-in is in

const onEventPage = () => parseHash().parts[0] === "event";

/** Shows a fresh status (or a 409's message) and tells the open screen. */
function eventStatusIn(status, err) {
  const before = eventStatus;
  if (status) eventStatus = status;
  eventProblem = err && err.status === 409 ? err.message : null;
  if (err && err.status === 409) eventStatus = null;
  const key = err ? `error:${err.status}:${err.message}` : statusKey(status);
  const changed = key !== eventKey;
  eventKey = key;
  showMemberChrome();
  for (const fn of statusListeners) fn(eventStatus, err && err.status === 409 ? err : null, changed);
  // The event closed: a member goes back to their own library, unless they
  // are on its pages (the final leaderboard, the landing) or running it
  // from the facilitator's pages.
  if (liveEvent(before) && !liveEvent(eventStatus) && !err && !onEventPage() && memberChromeOn(location.hash)) location.hash = "#/";
}

/** The event bar and pause overlay, for the page shown now: never on the
 * facilitator's pages, so a facilitator seated at a table can always run
 * the event (Resume, Close, Sign out). */
function showMemberChrome() {
  const on = memberChromeOn(location.hash);
  bar.update(on ? eventStatus : null, on ? eventProblem : null);
  const ev = liveEvent(eventStatus);
  overlay.update(on ? eventStatus : null, ev && atLeast(me, "facilitator") ? `#/facilitator/e/${encodeURIComponent(ev.id)}` : null);
}

async function pollEvent() {
  clearTimeout(pollTimer);
  pollTimer = null;
  if (!isServer() || !me.id || document.hidden) return;
  const mine = ++pollToken;
  let err = null;
  try {
    const s = await api.eventStatus();
    if (mine !== pollToken) return;
    pollFailures = 0;
    eventStatusIn(s, null);
  } catch (e) {
    if (mine !== pollToken) return;
    if (e.status === 401) return; // signed out: the sign-in page takes over
    if (e.status === 409) {
      pollFailures = 0;
      eventStatusIn(null, e);
    } else {
      err = e;
      pollFailures += 1; // keep what is shown; try again a little later
    }
  }
  // Fast in a live event, on an event page, or while the event can't be read.
  const fast = onEventPage() || !!eventProblem;
  if (mine === pollToken && !document.hidden) pollTimer = setTimeout(pollEvent, pollMs(eventStatus, fast, err ? pollFailures : 0));
}

/** Starts polling (after sign-in); resolves once the first reply is in. */
function startEventPoll() {
  if (!firstPoll) firstPoll = pollEvent();
  return firstPoll;
}

function stopEventPoll() {
  clearTimeout(pollTimer);
  pollTimer = null;
  pollToken += 1;
  firstPoll = null;
  pollFailures = 0;
  eventStatus = null;
  eventProblem = null;
  eventKey = statusKey(null);
  bar.update(null, null);
  overlay.update(null);
}

document.addEventListener("visibilitychange", () => {
  if (!document.hidden && firstPoll) pollEvent();
});

/** A screen's subscription to each status poll, `fn(status, err, changed)`;
 * dropped when the screen is left. */
function onEventStatus(fn) {
  statusListeners.add(fn);
  onLeave(() => statusListeners.delete(fn));
}

// ---------- signing in (server role) ----------

function isServer() {
  return !!me && me.role === "server";
}

/** Whether this is the local app (its one learner runs the site) or a server admin. */
function siteAdmin() {
  return (!!me && me.role === "local") || atLeast(me, "admin");
}

async function loadMe() {
  try {
    return await api.me();
  } catch (e) {
    if (e.status === 401) return { role: "server" };
    throw e;
  }
}

/** What the sign-in page says first, once: why the session ended. */
let signInNotice = null;
/** Answers on the phone when a sync was told to sign in: the sign-in page
 * says they're kept, until someone signs in. */
let waitingAtSignIn = null; // {n, name}
/** Signing out is under way: no sync starts meanwhile. */
let signingOut = false;

/**
 * Forget who was signed in and show the sign-in page, then come back here.
 * `expired`: the session ended by itself (a 401), so the typing kept on
 * this device stays, keyed to that person, for when they sign in again.
 */
function signedOut(expired = false) {
  stopEventPoll();
  reminder.reset();
  // Drafts kept on this device are that person's only: signing out drops
  // them, after stopping the open ones so nothing is written back.
  if (!expired) {
    discardOpenDrafts();
    dropKeptDrafts(storage());
  }
  else if (me && me.id) signInNotice = hasKeptDrafts(storage(), me.id) || unsavedWork() ? "Your session ended. What you typed is kept on this device and comes back when you sign in again." : "Your session ended. Sign in again to carry on.";
  me = { role: "server" };
  learner = undefined;
  summary = null;
  prefs = {};
  forgetIdentity();
  if (siteTheme) applyPrefs();
  renderHeader();
  // Signed out: the default theme again.
  if (siteTheme) reskin();
  if (location.hash === "#/login") return route();
  if (!afterLogin) afterLogin = location.hash || "#/";
  location.hash = "#/login";
}

// A session can end at any request (expired, signed out elsewhere,
// disabled). In the installed app the sign-in page then says how many
// answers are waiting on the phone (final review M1).
const sessionEnd = sessionEnded({
  phone: () => standalone() && isServer() && !!me && !!me.id,
  store: currentPhoneStore,
  me: () => me,
  keep: (w) => (waitingAtSignIn = w),
  signedOut: () => {
    if (isServer()) signedOut(true);
  },
});
api.setUnauthorisedHandler(() => {
  if (isServer()) sessionEnd();
});

async function signedIn() {
  waitingAtSignIn = null;
  stopEventPoll();
  reminder.reset();
  me = await api.me();
  await loadPrefs();
  // Their own theme from now on.
  await reskin();
  applyPrefs();
  learner = undefined;
  eventStart = true;
  if (navigator.onLine) syncCourses();
  const to = afterLogin || "#/";
  afterLogin = null;
  location.hash = to;
}

/** An invite or reset link was used: the new session is this browser's now. */
async function invited() {
  stopEventPoll();
  reminder.reset();
  me = await api.me();
  await loadPrefs();
  await reskin();
  applyPrefs();
  learner = undefined;
  summary = null;
  afterLogin = null;
  eventStart = true;
  // Replace the link's history entry, so its secret leaves the address bar
  // and Back can't return to a used link. An event link opened before the
  // invite (a table card's QR code) is where they were going (P31).
  location.replace(takeEventLink(storage()) || "#/");
}

/** localStorage, or a stand-in that keeps nothing where it can't be used. */
function storage() {
  try {
    return window.localStorage;
  } catch {
    return { getItem: () => null, setItem: () => {}, removeItem: () => {} };
  }
}

async function signOut(ev) {
  const button = (ev && ev.currentTarget) || null;
  // Whose phone storage to free once signed out (the installed app only).
  const leaving = standalone() && isServer() && me && me.id ? me.id : null;
  // The installed app: answers not on the server yet stay on the phone, but
  // say so and offer to sync first (design section 3.6).
  if (standalone() && isServer() && me.id) {
    let waiting = 0;
    try {
      waiting = await phoneWaiting(await phoneStoreFor(me.id));
    } catch (e) {
      console.error("Couldn't count the answers waiting on this phone:", e);
    }
    if (!(await confirmSignOut({ waiting, confirm: (q) => confirm(q), sync: () => syncCourses({ manual: true }).then(() => route()) }))) return;
  }
  // Typing not on the server yet would be lost from this device: ask first (M3).
  if ((unsavedWork() || hasKeptDrafts(storage(), me && me.id)) && !confirm("Some of your typing isn't saved to the server yet, and signing out removes it from this device.\n\nPress OK to sign out anyway, or Cancel to stay.")) return;
  // A sync in flight finishes first, and none starts until this is done;
  // with no signal the session can't end (its cookie would stay live), so
  // the person stays signed in and nothing is cleared (review I3, I4).
  // The button says so meanwhile (final review M2).
  signingOut = true;
  const restore = markSigningOut(button);
  let ended = false;
  try {
    ended = await endSession({ logout: () => api.logout(), refuse: (msg) => alert(msg), syncIdle: () => syncCourses.idle() });
  } finally {
    signingOut = false;
    if (!ended) restore();
  }
  if (!ended) {
    // The profile was drawn again meanwhile, with its button at "Signing
    // out…": draw it once more, as it is now (only if it's still showing).
    if (redrawAfterRefusedSignOut(button, location.hash)) route();
    return;
  }
  // Nothing typed is sent, or kept, once the person chose to leave (N4).
  discardOpenDrafts();
  afterLogin = null;
  // The installed app: with nothing waiting, their stored courses and
  // images go too (backlog M7). The cached store is dropped first, so the
  // next sign-in opens a fresh one.
  if (leaving) {
    // No sync starts and no answer is saved while it is freed.
    signingOut = true;
    try {
      const store = await phoneStoreFor(leaving);
      phoneStore = null;
      await freePhoneSpace({ store, userId: leaving, deleteDatabase: deleteIdb });
    } catch (e) {
      phoneStore = null;
      console.error("The phone's storage couldn't be opened after signing out:", e);
    } finally {
      signingOut = false;
    }
  }
  signedOut();
}

/** What "Quit app" needs from the page. */
const quitDeps = {
  confirm: (q) => confirm(q),
  quit: api.quitApp,
  unsaved: unsavedWork,
  stopped() {
    // Typing left unsaved was agreed to be lost: no "leave this page?" prompt.
    discardOpenDrafts();
    document.body.replaceChildren(stoppedView());
    document.title = `${appName(theme)} (stopped)`;
  },
  failed: (e) => alert(`The app didn't stop: ${e.message}`),
};

/** Re-reads progress after a pass so the XP and streak chips keep up. */
async function refreshHeader() {
  // A lesson passed: send it and fetch what that opened.
  syncCourses();
  try {
    await loadSummary();
  } catch {
    return;
  }
  renderHeader();
}

/** The local app switched (or added) a profile: start again as it. */
async function switchedProfile() {
  learner = undefined;
  summary = null;
  me = undefined;
  location.hash = "#/";
  route();
}

/** The learner vanished mid-view (e.g. a fresh data dir): ask again. */
function lostLearner() {
  learner = undefined;
  route();
}

// ---------- routing ----------

function onLeave(fn) {
  leaveHooks.push(fn);
}

function parseHash() {
  return splitHash(location.hash);
}

function setNav(name) {
  for (const a of document.querySelectorAll("[data-nav]")) {
    const on = a.dataset.nav === name;
    a.classList.toggle("active", on);
    if (on) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  }
}

// The page last shown, so a new page can start at the top.
let shownHash = null;

/** How long the local app's first page may take before "Loading courses…" shows. */
const LOADING_AFTER_MS = 150;

async function route() {
  for (const fn of leaveHooks.splice(0)) fn();
  // Leaving or entering the facilitator's pages shows or hides the bar and overlay.
  showMemberChrome();
  const token = ++seq;
  const live = () => token === seq;
  // The tester's signal: absent while this route loads, the route's number once drawn.
  delete view.dataset.ready;
  // The local app's first page, while it is still loading its courses,
  // says so rather than leaving the window blank. Armed once `me` says
  // which app this is: `/api/me` answers before the courses have loaded.
  const armLoading = () => {
    if (isServer() || view.firstChild) return;
    setTimeout(() => {
      if (live() && !view.firstChild) view.replaceChildren(h("section", { class: "page" }, h("p", { class: "muted", role: "status" }, "Loading courses…")));
    }, LOADING_AFTER_MS);
  };
  const show = (...nodes) => {
    if (!live()) return;
    view.replaceChildren(...nodes);
    view.dataset.ready = String(token);
    // A new page starts at the top; a re-render of the same page keeps its place.
    if (location.hash !== shownHash) window.scrollTo(0, 0);
    shownHash = location.hash;
  };

  try {
    if (siteTheme === undefined) await loadTheme();
    if (me === undefined) {
      try {
        me = await loadMe();
      } catch (e) {
        // The installed app with no signal opens as who was signed in.
        const kept = noSignal(e) ? keptIdentity() : null;
        if (!kept) throw e;
        me = kept.me;
        learner = kept.learner;
      }
      armLoading();
      await loadPrefs();
      applyPrefs();
    }
    startPwa();
    if (!live()) return;
    // An old link (spec section 7) moves to its new place, keeping its
    // query and adding no history entry; the next route() shows it.
    const asked = parseHash();
    const moved = oldRoute(asked.parts, asked.params, me);
    if (moved) {
      location.replace(moved);
      return;
    }
    const first = parseHash().parts;
    // An invite or reset link opens whether or not someone is signed in here.
    if (isServer() && first[0] === "invite" && first.length === 2) {
      renderHeader();
      setNav(null);
      return show(await inviteView({ secret: first[1] }, { onDone: invited }));
    }
    const onLogin = first[0] === "login";
    if (isServer() && !me.id) {
      if (!onLogin) {
        // An event link: kept for an invite redeemed next (P31).
        if (eventLinkOf(location.hash)) rememberEventLink(storage(), location.hash);
        afterLogin = location.hash || "#/";
        location.hash = "#/login";
        return;
      }
      renderHeader();
      setNav(null);
      const kept = waitingAtSignIn ? keptAtSignInText(waitingAtSignIn.n, waitingAtSignIn.name) : null;
      const notice = [signInNotice, kept].filter(Boolean).join(" ") || null;
      signInNotice = null;
      return show(loginView({ onSignedIn: signedIn, notice }));
    }
    if (onLogin) {
      // Already signed in (or the local app, which has no sign-in).
      location.hash = "#/";
      return;
    }
    if (learner === undefined) {
      try {
        learner = await api.getLearner();
      } catch (e) {
        const kept = noSignal(e) ? keptIdentity() : null;
        if (kept && kept.me.id === me.id) learner = kept.learner;
        else if (e.status !== 404) throw e;
        else learner = null;
      }
    }
    if (!learner) {
      summary = null;
      renderHeader();
      setNav(null);
      return show(firstRun());
    }
    await loadSummary();
    if (!live()) return;
    renderHeader();
    if (isServer() && me.id) {
      await startEventPoll();
      reminder.show();
    }
    if (!live()) return;
    keepIdentity();
    // `onPrefs` and `rerender`: a setup lesson's "doing it on" control saves
    // a preference and, when the tool check's mode changes, draws the page again.
    const ctx = { theme, prefs: () => prefs, onPrefs: prefsSaved, rerender: route, learner, summary, live, onLeave, refreshHeader, syncCourses, lastSync: () => lastSync, phoneStore: currentPhoneStore, lostLearner, reloadTheme, admin: siteAdmin(), me, event: () => eventStatus, eventProblem: () => eventProblem, onEventStatus };

    const { parts, params } = parseHash();
    // A member of a live event starts in it: the landing until the case
    // starts, then its module.
    const starting = eventStart;
    eventStart = false;
    if (starting && parts.length === 0 && liveEvent(eventStatus)) {
      location.replace(eventHome(eventStatus));
      return;
    }
    if (parts.length === 0) {
      setNav("library");
      show(await offlineOr(() => libraryView({}, ctx), () => offlineLibraryView({}, ctx)));
    } else if (parts[0] === "m" && parts.length === 2) {
      setNav("library");
      show(await offlineOr(() => moduleView({ id: parts[1] }, ctx), () => offlineModuleView({ id: parts[1] }, ctx)));
    } else if (parts[0] === "l" && parts.length === 3) {
      setNav("library");
      const at = { id: parts[1], key: parts[2] };
      const preview = params.get("preview") === "1";
      // The installed app checks a stored lesson on the phone, with signal
      // or without (design section 3.5); anything else goes to the server.
      const onPhone = preview ? null : await phoneLessonView(at, ctx, { needSpec: true });
      show(onPhone || (await offlineOr(() => lessonView({ ...at, preview }, ctx), () => phoneLessonView(at, ctx))));
    } else if (parts[0] === "certificate" && parts.length === 2) {
      setNav("progress");
      show(await certificateView({ id: parts[1] }, ctx));
    } else if (parts[0] === "progress" && parts.length === 1) {
      setNav("progress");
      show(await progressView({}, ctx));
    } else if (parts[0] === "account" && parts.length === 1 && isServer()) {
      setNav(null);
      show(accountView({ me, onSignOut: signOut, signingOut, prefs, onPrefs: prefsSaved, summary, game: !!theme.game, theme: siteTheme, phone: standalone() && me.id ? { store: () => phoneStoreFor(me.id), ctx } : null }));
    } else if (parts[0] === "get-app" && parts.length === 1 && isServer() && me.id) {
      setNav("get-app");
      show(await getAppView({ prefs }));
    } else if (parts[0] === "profiles" && parts.length === 1 && !isServer()) {
      setNav(null);
      show(await profilesView({ prefs, onSwitched: switchedProfile, onPrefs: prefsSaved }, ctx));
    } else if (parts[0] === "sync" && parts.length === 1 && !isServer()) {
      setNav(null);
      show(await pairView({}, ctx));
    } else if (parts[0] === "facilitator" && atLeast(me, "facilitator")) {
      setNav("events");
      const [, e, id, sub] = parts;
      if (parts.length === 1) show(await facilitatorEventsView({}, ctx));
      else if (e === "new" && parts.length === 2) show(await eventFormView({}, ctx));
      else if (e === "e" && parts.length === 3) show(await facilitatorConsoleView({ id }, ctx));
      else if (e === "e" && parts.length === 4 && sub === "people") show(await facilitatorRosterView({ id }, ctx));
      else if (e === "e" && parts.length === 4 && sub === "cards") show(await eventCardsView({ id }, ctx));
      else if (e === "e" && parts.length === 4 && sub === "edit") show(await eventFormView({ id }, ctx));
      else show(notFound());
    } else if (parts[0] === "event" && parts[1] === "leaderboard" && parts.length === 3 && isServer()) {
      setNav(null);
      show(await eventLeaderboardView({ id: parts[2] }, ctx));
    } else if (parts[0] === "event" && isServer() && (parts.length === 2 || (parts.length === 4 && parts[2] === "t"))) {
      // The event landing, from an event link or a table card's QR code.
      setNav(null);
      forgetEventLink(storage());
      show(await eventEntryView({ id: parts[1], team: parts[3] || null }, ctx));
    } else if (parts[0] === "admin" && parts.length === 1 && firstAdminTab(me)) {
      // The Admin link (spec section 3): Site name for an admin, Courses
      // for a facilitator.
      location.replace(`#/admin/${firstAdminTab(me)}`);
      return;
    } else if (parts[0] === "admin" && adminTabs(me).some((t) => t.key === parts[1])) {
      // A tab `me` may open (web/nav.js); any other is Page not found below,
      // never a page whose requests the server refuses.
      setNav("admin");
      const [, tab, sub, id] = parts;
      const two = parts.length === 2;
      // The installed app with no signal: Admin is the server's, so it says
      // so as other server-only pages do, rather than a form that can't save.
      if (standalone() && navigator.onLine === false) show(h("section", { class: "page manage-page" }, h("h1", {}, "Admin"), adminNav(tab, me), errorBox(new Error(api.NEEDS_SIGNAL))));
      else if (tab === "site" && two) show(siteNameView(ctx));
      else if (tab === "themes" && two) show(await settingsView({ name: params.get("name"), base: "#/admin/themes" }, ctx));
      else if (tab === "users" && two) show(await adminUsersView({}, ctx));
      else if (tab === "courses" && two) show(await manageCoursesView({}, ctx));
      else if (tab === "courses" && sub === "c" && parts.length === 4) show(await manageCourseView({ id }, ctx));
      else if (tab === "groups" && two) show(await manageGroupsView({}, ctx));
      else if (tab === "updates" && two) show(await manageUpdatesView({}, ctx));
      else if (tab === "sources" && two) show(await manageSourcesView({}, ctx));
      else if (tab === "insights") {
        const r = insightsRoute(parts, params);
        show(r ? await r.view(r.params, ctx) : notFound());
      } else show(notFound());
    } else if (parts[0] === "help" && parts[1] === "authoring" && parts.length === 2 && topNav(me).help) {
      // The ? menu's guide (spec section 8): every signed-in person, and the local app.
      setNav(null);
      show(await authoringView({ section: params.get("s") }, ctx));
    } else if (parts[0] === "settings" && parts[1] === "theme" && parts.length === 2 && siteAdmin()) {
      setNav(null);
      show(await settingsView({ name: params.get("name") }, ctx));
    } else {
      setNav(null);
      show(notFound());
    }
  } catch (e) {
    if (e.status === 401) {
      // Server: the unauthorised handler has gone to the sign-in page.
      if (isServer()) return;
      // Local: the learner vanished (e.g. a fresh data dir): ask again.
      learner = undefined;
      if (live()) return route();
      return;
    }
    show(h("section", { class: "page" }, errorBox(e)));
  }
}

function notFound() {
  return h("section", { class: "page" }, h("h1", {}, "Page not found"), h("p", {}, h("a", { href: "#/" }, "Back to the library")));
}

// ---------- first run ----------

function firstRun() {
  const input = h("input", { id: "name", name: "name", autocomplete: "name", required: true, maxlength: 80 });
  const msg = h("p", { class: "error", role: "alert", hidden: true });
  const button = h("button", { type: "submit", class: "primary" }, "Start learning");
  const form = h(
    "form",
    {
      class: "first-run",
      onsubmit: async (ev) => {
        ev.preventDefault();
        const name = input.value.trim();
        if (!name) return;
        button.disabled = true;
        try {
          learner = await api.createLearner(name);
          route(); // carry on to whatever page was asked for
        } catch (e) {
          if (e.status === 409) {
            learner = undefined;
            return route();
          }
          msg.textContent = e.message;
          msg.hidden = false;
          button.disabled = false;
        }
      },
    },
    h("h1", {}, "Welcome"),
    h("label", { for: "name" }, "What's your name?"),
    input,
    button,
    msg,
  );
  queueMicrotask(() => input.focus());
  return h("section", { class: "page narrow" }, form);
}

window.addEventListener("hashchange", route);
route();
