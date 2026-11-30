// Fetch wrappers for the local JSON API. Every error body is {"error": "..."}.

import { saveTimeoutMs, TIMED_OUT } from "./views/drafts.js";
import { isStandalone } from "./offline/install.js";

export class ApiError extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

/** What a request that never reached the server fails with (status 0). */
export const UNREACHABLE = "Can't reach the training app. Is it still running?";

/** The same in the installed phone app, where no answer means no signal,
 * for opening a page (a GET)... */
export const NEEDS_SIGNAL = "Needs signal. This opens as soon as you're back online.";
/** ...and for anything else: a save, a draft, a Check. */
export const NEEDS_SIGNAL_RETRY = "Needs signal. Try again when you're back online.";

/** UNREACHABLE, or in the installed phone app NEEDS_SIGNAL for a `method`
 * GET and NEEDS_SIGNAL_RETRY for any other. */
export const unreachableText = (method = "GET") => (!isStandalone() ? UNREACHABLE : method === "GET" ? NEEDS_SIGNAL : NEEDS_SIGNAL_RETRY);

// Called on a 401 from any endpoint but sign-in and /api/me (the server
// role sets it to show the sign-in page).
let onUnauthorised = null;
export function setUnauthorisedHandler(fn) {
  onUnauthorised = fn;
}

/**
 * One API call. With `timeoutMs`, a request still unanswered after it is
 * aborted and fails with status 0 and `timedOut` (a draft save on a dead
 * connection must not hold up Check or Reset). Draft saves get
 * `saveTimeoutMs` of their size, so a large one on a slow link can finish.
 */
async function request(method, path, body, raw, rawType = "application/octet-stream", timeoutMs = 0) {
  const init = { method, headers: {} };
  let timer = null;
  if (timeoutMs > 0) {
    const ctl = new AbortController();
    init.signal = ctl.signal;
    timer = setTimeout(() => ctl.abort(), timeoutMs);
  }
  try {
    return await send(method, path, body, raw, rawType, init);
  } catch (e) {
    if (init.signal && init.signal.aborted) throw Object.assign(new ApiError(0, TIMED_OUT), { timedOut: true });
    throw e;
  } finally {
    if (timer !== null) clearTimeout(timer);
  }
}

async function send(method, path, body, raw, rawType, init) {
  if (raw !== undefined) {
    init.headers["content-type"] = rawType;
    init.body = raw;
  } else if (body !== undefined) {
    init.headers["content-type"] = "application/json";
    init.body = JSON.stringify(body);
  }
  let res;
  try {
    res = await fetch(path, init);
  } catch {
    throw new ApiError(0, unreachableText(method));
  }
  let data = null;
  try {
    data = await res.json();
  } catch {
    // Non-JSON body; fall through with null (or an abort: see request).
  }
  if (init.signal && init.signal.aborted) throw new Error("aborted");
  if (res.status === 401 && onUnauthorised && path !== "/api/login" && path !== "/api/me") onUnauthorised();
  if (!res.ok) {
    const err = new ApiError(res.status, (data && data.error) || `request failed (${res.status})`);
    err.diagnostics = (data && data.diagnostics) || [];
    // An event's settings answer 400 with each problem under `errors`.
    err.errors = (data && Array.isArray(data.errors) && data.errors) || [];
    // A downloaded module's code wants the person's trust first: {id, version, title, origin}.
    err.needsTrust = (data && data.needs_trust) || null;
    // A page save that would replace another device's waiting copy: its name.
    err.unresolvedConflict = (data && data.unresolved_conflict) || null;
    // A dismiss of a `.conflict` copy replaced since it was shown: its name.
    err.copyChanged = (data && data.copy_changed) || null;
    // 429 and 503 say when to try again, in seconds.
    err.retryAfter = Number(res.headers.get("retry-after")) || 0;
    throw err;
  }
  return data;
}

const seg = encodeURIComponent;
/** A string's size as sent. */
const utf8Bytes = (text) => new TextEncoder().encode(String(text)).length;
const lessonPath = (id, key) => `/api/lessons/${seg(id)}/${seg(key)}`;

export const theme = () => request("GET", "/api/theme");

// The theme configurator. Uploads send the file's raw bytes.
const themePath = (name) => `/api/themes/${seg(name)}`;
export const themes = () => request("GET", "/api/themes");
export const themeDetail = (name) => request("GET", themePath(name));
export const previewTheme = (name, toml) => request("POST", `${themePath(name)}/preview`, { toml });
export const saveTheme = (name, toml) => request("PUT", themePath(name), { toml });
export const useTheme = (name) => request("POST", "/api/themes/active", { name });
export const uploadLogo = (name, file) => request("PUT", `${themePath(name)}/logo`, undefined, file);
export const uploadFont = (name, fileName, file) => request("PUT", `${themePath(name)}/fonts/${seg(fileName)}`, undefined, file);
export const duplicateTheme = (name, newName) => request("POST", `${themePath(name)}/duplicate`, { new_name: newName });
export const exportThemeUrl = (name) => `${themePath(name)}/export`;
export const importTheme = (doc) => request("POST", "/api/themes/import", doc);
// Server role (Phase 15): a theme's approval and who may use it, and the app name.
export const setThemeAccess = (name, change) => request("PUT", `${themePath(name)}/access`, change);
export const setAppName = (appName) => request("PUT", "/api/site", { app_name: appName });
// `tz` is minutes east of UTC, so streaks count the learner's own days.
export const progress = (tz) => request("GET", `/api/progress?tz=${encodeURIComponent(tz)}`);
// A course's certificate (Phase 14): {complete: true, name, phrase, title,
// completed_on, lessons, issuer, avatar}, or {complete: false, title, done,
// total, remaining}. `tz` dates it in the learner's own day.
export const certificate = (id, tz) => request("GET", `/api/certificate/${seg(id)}?tz=${encodeURIComponent(tz)}`);
export const getLearner = () => request("GET", "/api/learner");
// The signed-in user's preferences (server role): {game, editor_font_px,
// reduced_motion}, each null when left to the default. PUT replaces them.
export const prefs = () => request("GET", "/api/prefs");
export const savePrefs = (p) => request("PUT", "/api/prefs", p);
// Who is signed in: {role: "server", id, username, display_name, roles} or
// 401 on the server; {role: "local", roles, display_name} in the local app.
export const me = () => request("GET", "/api/me");
// The local app only: stops it (the header's "Quit app").
export const quitApp = () => request("POST", "/api/local/quit");
// With `deviceName` (the installed app only, Plan 17), the server records a
// named phone-app device and a sign-in that doesn't expire through use.
export const login = (username, password, deviceName = null) =>
  request("POST", "/api/login", deviceName ? { username, password, device_name: deviceName } : { username, password });
export const logout = () => request("POST", "/api/logout");
// Invite and reset links: the secret goes in the body, never in a path or
// a query string, so no server or edge log ever records it.
export const inviteLookup = (secret) => request("POST", "/api/invite/lookup", { secret });
export const inviteRedeem = (secret, password) => request("POST", "/api/invite/redeem", { secret, password });
// User management (admin, server role).
const userPath = (id) => `/api/admin/users/${seg(id)}`;
export const users = () => request("GET", "/api/admin/users");
export const createUser = (username, display_name, roles) => request("POST", "/api/admin/users", { username, display_name, roles });
export const updateUser = (id, change) => request("PATCH", userPath(id), change);
export const inviteLink = (id) => request("POST", `${userPath(id)}/invite`);
export const resetLink = (id) => request("POST", `${userPath(id)}/reset`);
// A person's devices of both kinds, and removing one (Plan 17 Task 6).
export const userDevices = (id) => request("GET", `${userPath(id)}/devices`);
export const revokeUserDevice = (id, device) => request("POST", `${userPath(id)}/devices/${seg(device)}/revoke`);
// Device pairing (server role): a single-use key for the local app, valid
// 10 minutes ({key, expires_at, pair_url}), and the signed-in user's devices.
export const pairingKey = () => request("POST", "/api/account/pairing-keys");
export const devices = () => request("GET", "/api/account/devices");
export const revokeDevice = (id) => request("POST", `/api/account/devices/${seg(id)}/revoke`);
// The phone app's offline courses (Plan 17, server role): the list
// {courses: [{id, version, title, bytes, lessons}]}, one course's bundle
// {id, version, title, revision_map, window, lessons, assets}, and the
// answers made offline, {changes: [...]} answered by {results: [{change_id,
// status, reason?, passed?, xp_awarded?}]} (web/offline/sync.js). With
// `timeoutMs`, an unanswered request is aborted (status 0, `timedOut`).
export const offlineCourses = ({ timeoutMs = 0 } = {}) => request("GET", "/api/offline/courses", undefined, undefined, undefined, timeoutMs);
export const offlineCourse = (id, { timeoutMs = 0 } = {}) => request("GET", `/api/offline/courses/${seg(id)}`, undefined, undefined, undefined, timeoutMs);
export const offlineAnswers = (changes, { timeoutMs = 0 } = {}) => request("POST", "/api/offline/answers", { changes }, undefined, undefined, timeoutMs);
// Creates a profile and switches this browser to it (local app).
export const createLearner = (name) => request("POST", "/api/learner", { name });
// Local profiles: [{id, name, current, paired}], and switching this browser.
export const profiles = () => request("GET", "/api/profiles");
export const useProfile = (id) => request("POST", `/api/profiles/${seg(id)}/use`);
// The local app's sync with a server: {state: "unpaired"|"online"|"offline"
// |"error"|"repair", server_url, user, last_ok_at, queued, error}. "repair":
// a plain http:// pairing that sync no longer uses; it can only unpair.
export const syncStatus = () => request("GET", "/api/sync-client/status");
export const syncNow = () => request("POST", "/api/sync-client/now");
export const pairWithServer = (server_url, key) => request("POST", "/api/sync-client/pair", { server_url, key });
export const unpair = () => request("POST", "/api/sync-client/unpair");
// Downloads a module version from the paired server and installs it on this
// computer; a module that fails its checks answers 422 with `diagnostics`.
export const downloadModule = (id, version) => request("POST", `/api/sync-client/download/${seg(id)}/${seg(version)}`);
// Trusts a downloaded module version's code, as it came from its server
// (local app); asked once before its checks or Run first run.
export const trustModule = (id, version) => request("POST", `/api/modules/${seg(id)}/${seg(version)}/trust`);
export const modules = () => request("GET", "/api/modules");
export const loadErrors = () => request("GET", "/api/load-errors");
export const moduleDetail = (id) => request("GET", `/api/modules/${seg(id)}`);
export const lesson = (id, key) => request("GET", lessonPath(id, key));

// `timeoutMs` (optional): abort after it, as a draft save does (a Use it's reads).
export const readFile = (id, key, name, timeoutMs = 0) =>
  request("GET", `${lessonPath(id, key)}/files/${name.split("/").map(seg).join("/")}`, undefined, undefined, undefined, timeoutMs);
// Reads carry the `seq` the file is stored at (null for a starter or in the
// local app); a save sends it back as `base_seq`, so a save from a page that
// fell behind another device keeps both versions. A save answers
// {ok, seq, conflict}: `conflict` names where the other version was kept.
export const writeFile = (id, key, name, content, baseSeq = null) =>
  request("PUT", `${lessonPath(id, key)}/files/${name.split("/").map(seg).join("/")}`, { content, base_seq: baseSeq }, undefined, undefined, saveTimeoutMs(utf8Bytes(content)));

// Dismisses another device's `<name>.conflict` copy. With `seen` ({seq,
// digest}, as the copy was read), a copy replaced since is kept: 409
// `copyChanged`. The seq where there is one, else (on disk) the digest.
const seenQuery = (seen) => {
  if (!seen) return "";
  if (seen.seq !== null && seen.seq !== undefined) return `?seq=${seg(String(seen.seq))}`;
  if (seen.digest) return `?digest=${seg(seen.digest)}`;
  return "";
};
export const dismissFile = (id, key, name, timeoutMs = 0, seen = null) =>
  request("DELETE", `${lessonPath(id, key)}/files/${name.split("/").map(seg).join("/")}${seenQuery(seen)}`, undefined, undefined, undefined, timeoutMs);

// `answer` is sent only for answer lessons; other lessons check their working copy.
// An array is a multi-answer lesson's boxes, in order, sent as `answers`.
// `baseSeq` is the saved draft's `seq`, as on a file save. `os` is a tool
// lesson's practice OS family, so a "no version found" message names the
// command the page showed for it.
export const check = (id, key, answer, baseSeq = null, os = null) =>
  request("POST", `${lessonPath(id, key)}/check`, answer === undefined ? undefined : Array.isArray(answer) ? { answers: answer, base_seq: baseSeq } : { answer, base_seq: baseSeq, ...(os ? { os } : {}) });
// A multi-answer lesson's boxes as typed, kept in the working copy so a reload keeps them.
export const readAnswers = (id, key, timeoutMs = 0) => request("GET", `${lessonPath(id, key)}/answers`, undefined, undefined, undefined, timeoutMs);
export const writeAnswers = (id, key, answers, baseSeq = null) => request("PUT", `${lessonPath(id, key)}/answers`, { answers, base_seq: baseSeq }, undefined, undefined, saveTimeoutMs(utf8Bytes(JSON.stringify(answers))));
// A setup lesson's direct tool run (local app only): runs its command on
// this computer and checks what it prints, as a Check of pasted output;
// answers the outcome with `output`.
export const toolCheck = (id, key, baseSeq = null) => request("POST", `${lessonPath(id, key)}/tool`, { base_seq: baseSeq });
// Runs the lesson's `[run]` command on the saved working copy; records no progress.
export const run = (id, key) => request("POST", `${lessonPath(id, key)}/run`);
// Show answer: returns {files: [{name, content}]} and records a `revealed` event.
export const solution = (id, key) => request("POST", `${lessonPath(id, key)}/solution`);
// The learner opened the hint: recorded so a later pass earns half XP. A
// member of an event gets {hint_html} once their table's wrong answers open it.
export const hint = (id, key) => request("POST", `${lessonPath(id, key)}/hint`);
// A story lesson's player: the path walked so far (scene ids; empty means
// the saved one). Answers the scene it reaches, its visible choices, the
// notebook, the ending and whether the final question is open.
export const story = (id, key, path) => request("POST", `${lessonPath(id, key)}/story`, { path });
export const reset = (id, key) => request("POST", `${lessonPath(id, key)}/reset`);
export const previewCheck = (id, key) => request("POST", `${lessonPath(id, key)}/preview-check`);

// Asked before a lesson's pane connects: resolves when it may open, or
// fails with `needsTrust` when a downloaded module's Neovim config would run.
export const ptyReady = (id, key) => request("POST", `/api/pty/${seg(id)}/${seg(key)}/ready`);
export const ptyUrl = (id, key) => {
  const scheme = location.protocol === "https:" ? "wss:" : "ws:";
  return `${scheme}//${location.host}/api/pty/${seg(id)}/${seg(key)}`;
};

// The facilitator console (server role, facilitator). Events are shared by
// every facilitator; settings and points change only in draft or lobby.
const eventPath = (id) => `/api/facilitator/events/${seg(id)}`;
// The modules an event can play here: [{id, title, version, defaults,
// chapters: [{dir, title, lessons, needs_local}]}].
export const eventModules = () => request("GET", "/api/facilitator/modules");
export const events = () => request("GET", "/api/facilitator/events");
// {title, module_id, settings?, names?|tables?}: 201 with the event's detail.
export const createEvent = (body) => request("POST", "/api/facilitator/events", body);
// The event with its settings, `teams`, `roster` and `card_origin`.
export const eventDetail = (id) => request("GET", eventPath(id));
// {title?, settings?, points?}: answers the detail.
export const updateEvent = (id, change) => request("PATCH", eventPath(id), change);
export const addTable = (id, name) => request("POST", `${eventPath(id)}/teams`, name ? { name } : {});
export const renameTable = (id, team, name) => request("PATCH", `${eventPath(id)}/teams/${seg(team)}`, { name });
// Deletes a test event, in draft or once closed (409 with the reason otherwise).
export const deleteEvent = (id) => request("DELETE", eventPath(id));
// `to` is lobby, running, paused, revealed or closed; 409 with the reason.
export const moveEvent = (id, to) => request("POST", `${eventPath(id)}/transition`, { to });
// The live board; with `since` the current token it is {unchanged, token, live}.
export const eventBoard = (id, since) => request("GET", `${eventPath(id)}/board${since ? `?since=${seg(since)}` : ""}`);
export const facilitatorLeaderboard = (id) => request("GET", `${eventPath(id)}/leaderboard`);
// A prize (or penalty) for one table: -1000 to 1000 points, a 1–60 character label.
export const award = (id, team, points, label) => request("POST", `${eventPath(id)}/awards`, { team, points, label });
// Cancels the award at that log `seq` (once; 409 after the close).
export const voidAward = (id, award) => request("POST", `${eventPath(id)}/awards/${seg(String(award))}/void`);
// Enabled accounts with a role (roles are additive) whose username or
// display name contains `q`.
export const findUsers = (q) => request("GET", `/api/facilitator/users?q=${seg(q)}`);
// {user_ids?, usernames?, team?}: {added, refused: [{username, reason}], already}.
export const addMembers = (id, body) => request("POST", `${eventPath(id)}/members`, body);
// `team` is a table's id, or null to unseat.
export const seatMember = (id, user, team) => request("PATCH", `${eventPath(id)}/members/${seg(user)}`, { team });
export const removeMember = (id, user) => request("DELETE", `${eventPath(id)}/members/${seg(user)}`);
// A member's own event's board, from the reveal on (403 before).
export const memberLeaderboard = () => request("GET", "/api/event/leaderboard");
// A member's event (server role): {event: {id, title, module_id, state,
// elapsed, duration_min, team_mode, test}, team, tables, can_choose_team,
// leaderboard_visible, score?, rank?, notice?}, or {event: null}.
export const eventStatus = () => request("GET", "/api/event/status");
// Picks (or switches) table in a self-select event's lobby; answers the status.
export const chooseTeam = (team) => request("POST", "/api/event/team", { team });

// Course management (server role, admin or facilitator; Plan 2e).
const coursePath = (id) => `/api/manage/courses/${seg(id)}`;
// {courses: [{id, title, kind: "bundled"|"imported", active_version, state,
// source: {kind: "bundled"|"upload"|"source", id?}, imported_by, ready_update,
// live_events: [{id, title, state}], drafts_following: [{id, title}], can_manage}]}.
export const manageCourses = () => request("GET", "/api/manage/courses");
// `query` is the upload's query string (dry_run, visibility); answers 202 {job}
// or 422 with `diagnostics` when the package can't be read at all.
export const uploadCourse = (file, query) => request("POST", `/api/manage/courses/upload${query ? `?${query}` : ""}`, undefined, file, "application/zip");
// A vetting job: {id, state: "waiting"|"running"|"done"|"interrupted", reason?,
// dry_run, lessons_checked, lessons_total, progress, report: {courses, skipped_files}}.
export const importJob = (job) => request("GET", `/api/manage/jobs/${seg(job)}`);
export const manageCourse = (id) => request("GET", coursePath(id));
// Loads a kept version: {course, from, to, drafts_following, boards_kept}.
export const activateCourse = (id, version) => request("POST", `${coursePath(id)}/activate`, { version });
export const removeCourse = (id) => request("DELETE", coursePath(id));
// Answers phones sent for deleted courses (Phase 17): [{module_id,
// module_version, answers, people, first, last}], `first`/`last` in Unix seconds.
export const offlineSaved = () => request("GET", "/api/manage/courses/offline-saved");
// "I've permanently deleted it": {module_id, module_version, deleted}.
export const purgeOfflineSaved = (id, version) => request("POST", `/api/manage/courses/offline-saved/${seg(id)}/${seg(version)}/purge`);
// {mode: "all"} or {mode: "only"|"except", targets: [{user}|{group}]}.
export const setVisibility = (id, rule) => request("PUT", `${coursePath(id)}/visibility`, rule);
// The authoring reference, {html, toc: [{id, title, level}]}, and its
// starter module: for every signed-in person (and the local app).
export const helpStarterZipUrl = "/api/help/starter.zip";
export const helpAuthoring = () => request("GET", "/api/help/authoring");

// GitHub sources. Tokens are write-only: a source carries only
// `secret: {set, set_at, set_by}`.
const sourcePath = (id) => `/api/manage/sources/${seg(id)}`;
export const sources = () => request("GET", "/api/manage/sources");
export const addSource = (body) => request("POST", "/api/manage/sources", body);
export const removeSource = (id) => request("DELETE", sourcePath(id));
// The token goes as the raw body and never comes back.
export const setSourceToken = (id, token) => request("PUT", `${sourcePath(id)}/secret`, undefined, token, "text/plain");
export const clearSourceToken = (id) => request("DELETE", `${sourcePath(id)}/secret`);
// Fetches from GitHub, then vets: 202 {job, commit}.
export const importSource = (id, dryRun) => request("POST", `${sourcePath(id)}/import${dryRun ? "?dry_run=true" : ""}`);

// Updates: {notice, running, last_check, courses: [{id, title, active_version,
// ready_version, vetting, live_events, drafts_following, can_manage}], refused:
// [{source, course, version, diagnostics}]}.
export const updates = () => request("GET", "/api/manage/updates");
export const checkUpdates = () => request("POST", "/api/manage/updates/check");
// `which` is {courses: [id]} or {all: true}: {applied, skipped: [{id, reason}], drafts_following}.
export const applyUpdates = (which) => request("POST", "/api/manage/updates/apply", which);

// People and groups for assignments and visibility.
export const managePeople = (q) => request("GET", `/api/manage/people?q=${seg(q)}`);
export const groups = () => request("GET", "/api/manage/groups");
export const createGroup = (name) => request("POST", "/api/manage/groups", { name });
// {name?, add?: [user id], remove?: [user id]}: answers the group.
export const changeGroup = (id, change) => request("PATCH", `/api/manage/groups/${seg(id)}`, change);
export const removeGroup = (id) => request("DELETE", `/api/manage/groups/${seg(id)}`);

// Assignments.
export const assignments = (course) => request("GET", `/api/manage/assignments${course ? `?course=${seg(course)}` : ""}`);
// {course, targets: [{user}|{group}], due_on?, chapters?}: 201 {assignments}.
export const createAssignment = (body) => request("POST", "/api/manage/assignments", body);
export const changeAssignment = (id, change) => request("PATCH", `/api/manage/assignments/${seg(id)}`, change);
export const removeAssignment = (id) => request("DELETE", `/api/manage/assignments/${seg(id)}`);
// {assignment, people: [{user, done, total, last_activity_at, status, missing_chapters}]}.
export const assignmentProgress = (id) => request("GET", `/api/manage/assignments/${seg(id)}/progress`);
// A learner's own (server role): {assigned: [...], due: [...]}, each
// {id, course, title, chapters, due_on, assigned_by, done, total, status, missing_chapters}.
export const assigned = () => request("GET", "/api/assigned");

// The packaged apps this server offers (server role): {version, origin,
// files: [{name, os, arch, kind, bytes, sha256}]}; each file is at
// /downloads/<name>.
export const downloads = () => request("GET", "/api/downloads");

// Manage → Insights (Plan 2g; server role, admin or facilitator). Every
// view nests `meta: {computed_at, rows_read, skipped_rows, anomalies}`;
// times are Unix seconds and ratios `{n, d, pct}` (pct null for small
// numbers). `flags` are `{includeDisabled, includeStaff}`, and People's
// also `course`. A refresh within 30 s of the last fails 429 with
// `retryAfter`.
const INSIGHTS = "/api/manage/insights";
/** The path of an Insights table (`courses|funnel|lesson|people`), without its query. */
function insightsPath(table, { course, key } = {}) {
  switch (table) {
    case "courses":
      return `${INSIGHTS}/courses`;
    case "funnel":
      return `${INSIGHTS}/courses/${seg(course)}`;
    case "lesson":
      return `${INSIGHTS}/courses/${seg(course)}/lessons/${seg(key)}`;
    case "people":
      return `${INSIGHTS}/people`;
    default:
      throw new Error(`no Insights table ${table}`);
  }
}
/** The query: People's course, a lesson CSV's part, the two flags, then the format. */
function insightsQuery(table, p = {}, format) {
  const q = [];
  if (table === "people" && p.course) q.push(`course=${seg(p.course)}`);
  if (table === "lesson" && p.part) q.push(`part=${seg(p.part)}`);
  if (p.includeDisabled) q.push("include_disabled=true");
  if (p.includeStaff) q.push("include_staff=true");
  if (format) q.push(`format=${format}`);
  return q.length ? `?${q.join("&")}` : "";
}
const insightsUrl = (table, p, format) => `${insightsPath(table, p)}${insightsQuery(table, p, format)}`;
// {meta, removed_courses, courses: [{id, title, visibility, started, finished,
// completion, median_finish_secs, active_7d, active_30d, stopped, event_play: {tables, events}}]}.
export const insightsCourses = (flags = {}) => request("GET", insightsUrl("courses", flags));
// {meta, course: {id, title, version, active_since}, starters, older_version_people,
// rows: [{key, title, chapter_title, passed, stuck, stall}], stall_points: [key]}.
export const insightsFunnel = (course, flags = {}) => request("GET", insightsUrl("funnel", { ...flags, course }));
// {meta, course_id, key, title, revision, revision_since, pass_rate, attempts_median,
// first_time, abp_approximate, hint_rate, reveal_rate, needed_answer,
// reasons: [{label, attempts, people}], median_time_secs, timed_from_open,
// timed_from_first_event, stuck: [{user_id, display_name, username, since}]}.
export const insightsLesson = (course, key, flags = {}) => request("GET", insightsUrl("lesson", { ...flags, course, key }));
// {meta, people: [{user_id, display_name, username, started, finished, stopped: [course],
// last_active, stuck_on: [{course, key, title}], assignments: [{assignment_id, course,
// status, due_on, due, done, total}]}]}.
export const insightsPeople = (flags = {}) => request("GET", insightsUrl("people", flags));
// 200 {computed_at}; 429 within 30 s of the last, with `retryAfter`.
export const insightsRefresh = () => request("POST", `${INSIGHTS}/refresh`);
/**
 * A table's Download CSV link with the screen's filters: `table` is
 * courses, funnel, lesson or people; `course` and `key` are path segments
 * for the funnel and a lesson, `course` People's filter; `part`
 * (figures, reasons or stuck) picks one of a lesson's tables.
 */
export const insightsCsvHref = (table, params = {}) => insightsUrl(table, params, "csv");
