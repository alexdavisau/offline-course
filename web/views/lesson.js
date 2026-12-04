// Lesson: the chapter strip, the lesson text with its "You'll use" panel and
// hint, and the work column (work area, goals, pass moment and action bar).
// Safety rule: only the server's lesson `html` and `hint_html` go through
// innerHTML; every other string (titles, failures, file contents) is text.
//
// For a member of a live event (the lesson JSON carries `hint` in place of
// `hint_html`, Plan 2d Task 9): a lesson before its time is a card that
// opens by itself when the status poll says so; the hint opens after the
// table's wrong answers and comes from `POST …/hint`; Show answer is off;
// the accusation says only how many are right; a busy check retries; a
// draft refused while paused is kept on the device until play resumes;
// and another copy of a file is a teammate's.

import * as api from "../api.js";
import { openTerminal } from "../terminal.js";
import { linkAction } from "../links.js";
import { h, icon, errorBox, projectBadge, lessonHref, moduleHref } from "../ui.js";
import { seatedText, LOBBY_LINE } from "./event_entry.js";
import { storyArea } from "./story.js";
import { hiddenFile, present } from "./story_view.js";
import { draftSaver, saveTimeoutMs, SAVE_TIMEOUT_MS, TIMED_OUT } from "./drafts.js";
import { osFamily, practiceOs, showOsBlocks, toolCheckMode, toolCommandText } from "../practice_os.js";
import { practiceOsControl } from "./account.js";
import { newAvatarLines } from "../avatars.js";
import { phoneState, phoneLessonState } from "./module.js";
import { phoneAwayPage } from "./phone.js";

// ---------- "doing it on" (tested in tests/js/practice_os_control.test.mjs) ----------

/**
 * A setup lesson's "doing it on" control (design section 3.5). A change is
 * saved with the preferences (`save`, then `onPrefs` with what was kept)
 * and the OS blocks in `roots` show for the new practice OS at once. The
 * tool check's mode decides how the work area is built, so only when it
 * changes does `rebuild` draw the lesson again (no page reload). A failed
 * save puts the control back and says so. `prefs` reads the current ones.
 */
export function practiceOsBar({ prefs, tool, appOs, roots, mode, nav = globalThis.navigator, save, onPrefs, rebuild }) {
  const status = h("p", { class: "meta", role: "status", "aria-live": "polite" });
  let shownMode = mode;
  let shownCommand = tool ? toolCommandText(tool, practiceOs(prefs(), nav)) : null;
  const control = practiceOsControl({
    prefs: prefs(),
    appOs,
    nav,
    onChange: async (change) => {
      const before = prefs();
      status.textContent = "Saving…";
      let saved;
      try {
        saved = await save({ ...before, ...change });
      } catch (e) {
        control.show(before);
        status.textContent = `Not saved: ${e.message}`;
        return;
      }
      status.textContent = "Saved";
      onPrefs(saved);
      const os = practiceOs(saved, nav);
      for (const root of roots) if (root) showOsBlocks(root, os);
      const next = tool ? toolCheckMode(tool, os, saved) : null;
      // The command the box names can change with the OS too (`display`).
      const nextShown = tool ? toolCommandText(tool, os) : null;
      if (next !== shownMode || nextShown !== shownCommand) {
        shownMode = next;
        shownCommand = nextShown;
        rebuild();
      }
    },
  });
  return h("div", { class: "practice-os-bar", role: "group", "aria-label": "Doing it on" }, control.el, status);
}

// ---------- event mode (pure, tested in tests/js/member.test.mjs) ----------

/** A member's hint button for the lesson JSON's `hint`, or null for none. */
export function hintButtonState(hint) {
  if (!hint || !hint.exists) return null;
  if (hint.unlocked) return { label: "Show hint", disabled: false };
  const n = hint.unlocks_after;
  return { label: `Hint opens after ${n} wrong ${n === 1 ? "answer" : "answers"} (${hint.wrong} so far)`, disabled: true };
}

/** An accusation's outcome: how many are right, and nothing per goal. */
export function countOnly(out) {
  return !!out && !out.criteria && !("failures" in out) && typeof out.right === "number" && typeof out.of === "number";
}

export const accusationText = (out) => `${out.right} of ${out.of} right.`;

/** How long a check refused as busy (503) or over the limit (429) waits
 * before it tries again: the server's Retry-After, 1 to 30 s. */
export function retryDelayMs(e) {
  const s = e && e.retryAfter > 0 ? e.retryAfter : 2;
  return Math.min(30, Math.max(1, s)) * 1000;
}

/** Whose the other copy of a draft is: a member shares it with their table. */
export const otherVersion = (member) => (member ? "a teammate's" : "another device's");

/** The most busy checks a member's page retries before it says so. */
const MAX_CHECK_RETRIES = 20;

const sentence = (s) => (/[.!?]$/.test(s) ? s : `${s}.`);

const DRAFT_PREFIX = "offline-course.draft:";

/**
 * Where a member's draft is kept on this device while the event is paused:
 * one person, at one table of one event, on one lesson part (M-1), so a
 * shared tablet never carries it to someone else. Null without all three.
 */
export function draftKey(who, moduleId, key, part) {
  if (!who || !who.user || !who.event || !who.team) return null;
  return `${DRAFT_PREFIX}${who.user}:${who.event}:${who.team}:${moduleId}/${key}:${part}`;
}

/** Drops every draft kept on this device (signing out). */
export function dropKeptDrafts(storage) {
  try {
    const keys = [];
    for (let i = 0; i < storage.length; i++) {
      const k = storage.key(i);
      if (k && k.startsWith(DRAFT_PREFIX)) keys.push(k);
    }
    for (const k of keys) storage.removeItem(k);
  } catch {
    // No storage: nothing was kept.
  }
}

/** Whether `user` has drafts kept on this device (any lesson, any part). */
export function hasKeptDrafts(storage, user) {
  if (!user) return false;
  const mine = `${DRAFT_PREFIX}${user}:`;
  try {
    for (let i = 0; i < storage.length; i++) {
      const k = storage.key(i);
      if (k && k.startsWith(mine)) return true;
    }
  } catch {
    // No storage: nothing was kept.
  }
  return false;
}

/** The answer boxes and editors open now, for `unsavedWork`. */
const liveDrafts = new Set();

/**
 * Whether typing on the open lesson isn't on the server yet: a save
 * pending, in flight, failed or held, or editor changes not saved.
 */
export function unsavedWork() {
  for (const s of liveDrafts) if (s.busy() || s.dirty() || s.held()) return true;
  return false;
}

/**
 * Signing out: the open answer boxes and editors stop for good, so nothing
 * typed is written back, or kept, for the person leaving (N4).
 */
export function discardOpenDrafts() {
  for (const s of liveDrafts) s.discard();
  liveDrafts.clear();
}

/**
 * A kept draft as `{v, base}`: the value, and the stored seq it was based
 * on, so a later visit can tell whether the server moved on (Plan 2f I4).
 * A draft kept before then is a bare value, with no base (null). Null when
 * nothing usable is kept (`ok` says which values are).
 */
export function keptDraft(raw, ok) {
  if (raw && typeof raw === "object" && !Array.isArray(raw) && "v" in raw) return ok(raw.v) ? { v: raw.v, base: raw.base ?? null } : null;
  return ok(raw) ? { v: raw, base: null } : null;
}

/**
 * What a draft's save-state line says for a saver's report (drafts.js).
 * `noun` is what the draft is ("answers", or "version" for a file); `kept`
 * whether the device could keep it. Null for a report that says nothing.
 */
export function draftText(kind, detail, { member, noun, kept, note }) {
  const theirs = otherVersion(member);
  const Theirs = member ? "A teammate's" : "Another device's";
  const keptHere = kept ? "kept on this device" : "it couldn't be kept on this device, so keep this page open";
  switch (kind) {
    case "saved":
      return note ? `Saved · ${theirs} ${noun} ${noun === "answers" ? "are" : "is"} kept as ${note}` : "Saved";
    case "kept-other":
      return `Saved · ${theirs} ${noun} ${noun === "answers" ? "are" : "is"} kept as ${detail}`;
    case "shown-other":
      return noun === "answers"
        ? `${member ? "A teammate" : "Another device"} saved newer answers · yours are kept as ${detail}`
        : `${member ? "A teammate" : "Another device"} saved a newer version · yours is kept as ${detail}`;
    case "kept-typing":
      return `Saving your newest typing · ${theirs} ${noun} ${noun === "answers" ? "are" : "is"} kept as ${detail}`;
    case "unresolved":
      return `${Theirs} copy (${detail}) is waiting: Dismiss it to keep your typing here, or Use it to replace your typing with it${kept ? "" : " · your typing couldn't be kept on this device, so keep this page open"}`;
    case "held":
      return kept ? KEPT : "This couldn't be kept on this device · keep this page open, and it saves when play resumes";
    case "error":
      return `Couldn't save: ${detail && detail.message ? detail.message : String(detail)} · ${keptHere} · trying again`;
    default:
      return null;
  }
}

/** A kept draft's get, set and drop; all do nothing without a key or storage. */
function keeper(storageKey) {
  const run = (fn, fallback = null) => {
    if (!storageKey) return fallback;
    try {
      return fn(window.localStorage);
    } catch {
      return fallback;
    }
  };
  return {
    get: () => run((st) => JSON.parse(st.getItem(storageKey) || "null")),
    // True when it was kept (no key, no storage or a full one: false).
    set: (v) =>
      run((st) => {
        st.setItem(storageKey, JSON.stringify(v));
        return true;
      }, false),
    drop: () => run((st) => st.removeItem(storageKey)),
  };
}

const KEPT = "Kept on this device · it saves when play resumes";

/**
 * Lesson links can only go to the web or to mail; no script URLs, and no
 * `#…` links, which the hash router would open as "Page not found" (see
 * links.js). A dropped link keeps its text.
 */
function neuterLinks(root) {
  for (const a of root.querySelectorAll("a[href]")) {
    if (linkAction(a.getAttribute("href"), location.href) === "keep") a.setAttribute("rel", "noopener noreferrer");
    else a.removeAttribute("href");
  }
}

/**
 * The full-size image dialog: Esc, the close button or a tap outside the
 * picture closes it, and focus goes back to the image that opened it.
 */
function imageViewer() {
  const big = h("img", { class: "viewer-image", alt: "" });
  const close = h("button", { type: "button", class: "viewer-close", "aria-label": "Close image" }, icon("close", 20));
  const dialog = h("dialog", { class: "image-viewer", "aria-label": "Image" }, close, big);
  let opener = null;
  close.addEventListener("click", () => dialog.close());
  // A click on the dialog itself (not the picture or button) is the backdrop.
  dialog.addEventListener("click", (e) => {
    if (e.target === dialog) dialog.close();
  });
  dialog.addEventListener("close", () => {
    big.removeAttribute("src");
    if (opener && opener.isConnected) opener.focus();
    opener = null;
  });
  return {
    dialog,
    open(img, from) {
      big.src = img.getAttribute("src");
      big.alt = img.alt;
      dialog.setAttribute("aria-label", img.alt || "Image");
      opener = from;
      dialog.showModal();
      close.focus();
    },
    dispose() {
      if (dialog.open) dialog.close();
    },
  };
}

/**
 * The trust question for a downloaded module (design §3.12): asked once per
 * module version and server, before its checks or Run first run code on
 * this computer. Focus starts on Cancel; Esc cancels.
 */
function trustDialog() {
  const heading = h("h2", { id: "trust-title", class: "trust-title" });
  const body = h("p", { id: "trust-body" });
  const cancel = h("button", { type: "button", class: "outline" }, "Cancel");
  const yes = h("button", { type: "button", class: "primary" }, "Trust and continue");
  const dialog = h(
    "dialog",
    { class: "trust-dialog", "aria-labelledby": "trust-title", "aria-describedby": "trust-body" },
    heading,
    body,
    h("p", { class: "trust-note" }, "Only continue if you trust that server. You won't be asked again for this version."),
    h("div", { class: "trust-actions" }, cancel, yes),
  );
  let answer = null;
  cancel.addEventListener("click", () => dialog.close("cancel"));
  yes.addEventListener("click", () => dialog.close("trust"));
  dialog.addEventListener("close", () => {
    if (answer) answer(dialog.returnValue === "trust");
    answer = null;
  });
  return {
    dialog,
    /**
     * Resolves true when the person trusts `t` ({id, version, title, origin}).
     * `why` says what the module's code would do.
     */
    ask(
      t,
      why = "This course runs commands on your computer when you run lessons, check your setup or check terminal and Neovim work. Python checks run in the app's built-in Python, which can only see this lesson's files.",
    ) {
      const from = t.origin === "unknown" ? "a server this app has no record of" : t.origin;
      heading.textContent = `Trust \u201c${t.title}\u201d v${t.version} from ${from}?`;
      body.textContent = why;
      dialog.returnValue = "";
      return new Promise((resolve) => {
        answer = resolve;
        dialog.showModal();
        cancel.focus();
      });
    },
    dispose() {
      if (dialog.open) dialog.close();
    },
  };
}

/**
 * Lesson images: the server only writes `<img>` for the module's own
 * `/module-assets/` files; anything else is dropped to its alt text. Each
 * image not inside a link becomes a button that opens it full size.
 */
function prepareImages(root, viewer) {
  for (const img of root.querySelectorAll("img")) {
    const src = img.getAttribute("src") || "";
    if (!src.startsWith("/module-assets/")) {
      img.replaceWith(document.createTextNode(img.alt));
      continue;
    }
    // A linked image stays a plain link: a button can't sit inside an <a>.
    if (img.closest("a")) continue;
    const btn = h("button", { type: "button", class: "lesson-image", "aria-haspopup": "dialog", title: "Show full size" });
    img.replaceWith(btn);
    btn.append(img);
    btn.addEventListener("click", () => viewer.open(img, btn));
  }
}

/** The trust dialog's line for a lesson-mode Neovim pane. */
const NEOVIM_TRUST = "Opening this lesson in Neovim runs the module's own Neovim config and plugins on your computer.";
const SETUP_TRUST = "Opening this lesson's terminal first runs the module's setup command on your computer, to prepare the lesson's files.";

/** "light" or "dark": what the page is drawn in right now. */
function pageScheme(theme) {
  if (theme.mode === "light" || theme.mode === "dark") return theme.mode;
  return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
}

// ---------- results ----------

/** One segment per lesson in the chapter; the project is a star. */
function chapterStrip(chapter, key) {
  const done = chapter.lessons.filter((x) => x.done).length;
  return h(
    "div",
    { class: "chapter-strip", role: "img", "aria-label": `Chapter progress: ${done} of ${chapter.lessons.length} lessons done` },
    chapter.lessons.map((x) => {
      const cls = [x.done ? "done" : "", x.key === key ? "current" : ""].join(" ").trim();
      return x.project ? h("span", { class: `strip-star ${cls}` }, icon("star", 18)) : h("span", { class: `strip-seg ${cls}` });
    }),
  );
}

function goalRow(state, name, failures, stretch = false, msgId = null) {
  const sr = stretch
    ? { pass: "Stretch goal, done: ", open: "Stretch goal, not yet: " }[state]
    : { pass: "Done: ", fail: "Not yet: ", open: "Not checked: " }[state];
  return h(
    "li",
    { class: `goal goal-${state}${stretch ? " goal-stretch" : ""}` },
    icon(`goal-${state}`, 20),
    h(
      "span",
      { class: "goal-text" },
      h("span", { class: "visually-hidden" }, sr),
      name,
      stretch ? h("span", { class: "stretch-tag", "aria-hidden": "true" }, "stretch") : null,
      failures && failures.length ? h("ul", { class: "goal-failures", id: msgId }, failures.map((f) => h("li", {}, f))) : null,
    ),
  );
}

/** "3 of 4", plus "· stretch 1 of 2" whenever there are stretch goals. */
function goalCount(results) {
  const required = results.filter((r) => !r.optional);
  const stretch = results.filter((r) => r.optional);
  const met = (xs) => xs.filter((r) => r.passed).length;
  return `${met(required)} of ${required.length}` + (stretch.length ? ` · stretch ${met(stretch)} of ${stretch.length}` : "");
}

/**
 * The goals card. `out` is a check outcome or null (not checked yet). With
 * criteria (or answer boxes), each failure shows under its goal and the
 * top-level list (which repeats them, prefixed) is not shown; without, the
 * top-level list is. `stretch` marks the goals that are optional: they show
 * done or open (never failed) and are counted apart.
 */
function renderGoals(card, goals, stretch, out, title = "Goals", msgPrefix = null) {
  const count = h("span", { class: "count" });
  const list = h("ul", { class: "goal-list" });
  if (out && out.criteria) {
    count.textContent = goalCount(out.criteria);
    // `msgPrefix-i` names goal i's messages, so answer box i can point at them.
    const msgId = (i) => (msgPrefix ? `${msgPrefix}-${i}` : null);
    list.append(...out.criteria.map((c, i) => goalRow(c.passed ? "pass" : c.optional ? "open" : "fail", c.name, c.failures, c.optional, msgId(i))));
  } else if (out) {
    list.append(goalRow(out.passed ? "pass" : "fail", out.passed ? "Passed" : "Not yet", out.passed ? [] : out.failures));
  } else {
    count.textContent = goalCount(goals.map((_, i) => ({ optional: !!stretch[i], passed: false })));
    list.append(...goals.map((g, i) => goalRow("open", g, [], !!stretch[i])));
  }
  card.replaceChildren(h("div", { class: "goals-head" }, h("h2", {}, title), count), list);
  card.hidden = false;
}

/** The pass moment: a tick, "Passed", the XP earned (game on) and Next,
 * then a line for each avatar this pass unlocked (game on). */
export function renderPass(box, out, ctx, nextLink) {
  const xp = ctx.theme.game && out.xp_awarded > 0 ? h("span", { class: "pass-xp" }, `+${out.xp_awarded} XP`) : null;
  const parts = [h("span", { class: "pass-tick" }, icon("check", 22)), h("span", { class: "pass-word" }, "Passed"), xp, h("span", { class: "pass-gap" }), nextLink, ...newAvatarLines(out, ctx)];
  box.replaceChildren(...parts.filter(Boolean));
  box.hidden = false;
}

/** Shows a Run result. Output is set as text, never markup. */
function renderRun(box, out) {
  box.replaceChildren();
  box.hidden = false;
  box.append(h("p", { class: "run-title" }, "Output"));
  const quiet = !out.stdout && !out.stderr && !out.output_lost;
  if (out.stdout) box.append(h("pre", { class: "run-stdout" }, out.stdout));
  if (out.stderr) box.append(h("pre", { class: "run-stderr" }, out.stderr));
  if (quiet) box.append(h("p", { class: "muted run-empty" }, "(nothing was printed)"));
  if (out.output_lost) box.append(h("p", { class: "run-exit" }, "The program's output couldn't be read."));
  if (out.truncated) box.append(h("p", { class: "run-exit" }, "Output was cut off after 1 MiB."));
  if (out.timed_out) box.append(h("p", { class: "run-exit" }, "Stopped: it ran for too long. Is there an infinite loop?"));
  else if (out.exit_code !== 0) {
    const code = out.exit_code === null ? "it was stopped" : `exit code ${out.exit_code}`;
    box.append(h("p", { class: "run-exit" }, `The program ended with an error (${code}).`));
  }
}

// ---------- work areas ----------

// Editor highlighting comes from the editable file's extension alone; the
// framework knows nothing about subjects beyond this map.
const EDITOR_MODES = { py: "python", sql: "text/x-sql", rs: "rust", lua: "lua", toml: "toml", md: "markdown" };

function editorMode(file) {
  const dot = file.lastIndexOf(".");
  const ext = dot > file.lastIndexOf("/") ? file.slice(dot + 1).toLowerCase() : "";
  return EDITOR_MODES[ext] || "text/plain";
}

/** A work card's head: a file tab and, optionally, a status. */
function cardHead(tab, state) {
  return h("div", { class: "work-head" }, h("span", { class: "file-tab" }, tab), state);
}

/** The work column's main card. Each kind returns hooks the lesson screen drives. */
function workArea(kind, id, key, l, ctx) {
  const panel = h("div", { class: "work-card" });
  const none = {
    panel,
    answer: () => undefined,
    baseSeq: () => null, // the saved draft's seq, sent with Check
    beforeCheck: async () => {},
    afterCheck: () => {}, // the outcome is on screen
    beforeReset: async () => {}, // Reset is about to be sent: let saves settle
    resetFailed: () => {}, // Reset was refused: carry on as before
    afterReset: async () => {},
    setBusy: () => {},
    shown: () => {}, // the Work tab became visible (phones): re-measure
    pause: () => {}, // an event was paused: keep what isn't saved on the device
    resume: () => {}, // an event's play resumed after a pause
    dispose: () => {},
    canCheck: () => true, // false while there is nothing to check (no pick yet)
    blankText: "Type an answer first.", // said when a Check would send nothing
  };

  // A story: the player, with the final question's answer area inside it.
  if (kind === "story") return storyArea(panel, workArea("answer", id, key, l, ctx), id, key, l, ctx);

  if (kind === "answer" && l.choice_items && l.choice_items.length) return choiceItems(panel, none, id, key, l, ctx);
  if (kind === "answer" && l.answer_boxes.length) return answerBoxes(panel, none, id, key, l, ctx);

  if (kind === "answer") {
    const name = "answer.txt";
    // A setup lesson's tool check (design section 3.4): pasted output goes
    // in a box of many lines; a direct run fills it with what ran.
    const tool = ctx.tool;
    const input = h(tool ? "textarea" : "input", {
      id: "answer",
      class: tool ? "answer tool-paste" : "answer",
      autocomplete: "off",
      spellcheck: false,
      rows: tool ? 6 : undefined,
      oninput: () => {
        if (!saver.held()) state.textContent = "";
        saver.touched(); // counted, not saved: a Check saves it
      },
      onkeydown: (ev) => {
        if (ev.key === "Enter" && !tool) {
          ev.preventDefault();
          ctx.runCheck();
        }
      },
    });
    const state = h("span", { class: "save-state", role: "status" });
    const command = tool ? h("code", {}, tool.shown) : null;
    // A direct run's output, shown under the button after each run.
    const ranOutput = tool && tool.mode === "direct" ? h("pre", { class: "tool-output", hidden: true }) : null;
    panel.classList.add("answer-card");
    if (!tool) panel.append(h("label", { for: "answer" }, "Your answer"), input, h("p", { class: "muted" }, "Press Enter to check. ", state));
    else if (tool.mode === "pasted") panel.append(h("label", { for: "answer" }, "Run ", command, " on the computer you'll practise on and paste what it prints"), input, h("p", { class: "muted" }, "Then press ", h("strong", {}, "Check"), ". ", state));
    else {
      // Kept for the saver, out of sight: the run's output is what is checked.
      input.hidden = true;
      panel.append(h("p", {}, h("strong", {}, "Check my computer"), " runs ", command, " here and reads the version it prints."), input, ranOutput, h("p", { class: "muted" }, state));
    }
    queueMicrotask(() => ctx.autofocus() && !input.hidden && input.focus());
    // Kept on this device, with the seq it was based on: a member's answer
    // not yet checked when the event paused, or a Check refused while
    // paused (M-2), kept until a Check or a save takes it; and a save the
    // saver made itself that failed. A reload gets it back, and it wins.
    const kept = ctx.keep("answer");
    const localDraft = () => keptDraft(kept.get(), (v) => typeof v === "string");
    let keptOk = true; // the device could keep the last one
    let note = null; // where the other version went, while the newest typing saves
    let keptLine = null; // the last line that says whether it was kept
    const say = (kind, detail) => {
      keptLine = ["held", "unresolved", "error"].includes(kind) ? { kind, detail } : null;
      // Kept typing here is sent by the next Check (a save already under way also goes on resume).
      const text = kind === "held" && keptOk ? "Kept on this device · it's saved when you check" : draftText(kind, detail, { member: ctx.member, noun: "answer", kept: keptOk, note });
      if (text !== null && ctx.live()) state.textContent = `· ${text}`;
    };
    const keep = (answer, base) => {
      const was = keptOk;
      keptOk = kept.set({ v: answer, base });
      if (was !== keptOk && keptLine) say(keptLine.kind, keptLine.detail);
    };
    // The answer is saved by a Check (the server keeps it as `answer.txt`
    // in both roles), never as it is typed. The saver (drafts.js) holds its
    // seq and base, resolves a Check's conflict as a save's is (typing made
    // since is never overwritten), and sends only what that leaves to
    // save: the newest typing after a conflict (D2). Typing not yet checked
    // is kept on a pause and sent by the next Check, never by the saver.
    const saver = draftSaver({
      snapshot: () => input.value,
      same: (a, b) => a === b,
      write: (answer, baseSeq) => api.writeFile(id, key, name, answer, baseSeq),
      autosave: false, // a Check saves it; typing not yet checked is never sent
      read: async () => {
        const f = await api.readFile(id, key, name);
        return { value: f.content, seq: f.seq ?? null };
      },
      apply: (answer) => {
        input.value = answer;
      },
      report: (kind, detail) => {
        if (kind === "saved" || kind === "kept-other" || kind === "shown-other") kept.drop();
        if (kind === "kept-typing") note = detail;
        say(kind, detail);
        if (kind === "saved") note = null;
        // A new or waiting copy: offer Use it / Dismiss now (I5).
        if (["kept-other", "shown-other", "kept-typing", "unresolved"].includes(kind)) ctx.showConflict(detail);
        if (kind === "error" && detail && detail.status === 401 && ctx.live()) ctx.showError(detail);
      },
      refused: (e, answer, base) => {
        if (!(ctx.member && e.status === 423)) return false;
        keep(answer, base);
        return true;
      },
      hold: keep,
      // A copy waiting for the answer (N7): its name, or null.
      waiting: async () => {
        try {
          await api.readFile(id, key, `${name}.conflict`);
          return `${name}.conflict`;
        } catch (e) {
          if (e.status === 404) return null;
          throw e;
        }
      },
    });
    // Signing out stops it (N4). An answer typed but not checked was never
    // saved as it was typed, so it doesn't count as unsaved typing there.
    const live = { busy: () => saver.busy(), dirty: () => false, held: () => saver.held(), discard: () => saver.discard() };
    liveDrafts.add(live);
    /**
     * The stored answer, shown on open in both roles (R3). What was kept on
     * this device wins, and typing made while the read was out is never
     * overwritten; the seq is taken either way. When the answer moved on
     * since a draft was kept, the Check goes at the kept base, so the newer
     * answer is kept as a copy, not overwritten (I4).
     */
    const open = async () => {
      const was = localDraft();
      if (was) input.value = was.v;
      const typed = saver.gen();
      let f = null;
      try {
        f = await api.readFile(id, key, name, SAVE_TIMEOUT_MS);
      } catch (e) {
        // Nothing stored yet (404) is a blank start. Otherwise the stored
        // seq is unknown, so a Check goes at no base and the server's
        // conflict rule keeps both.
        saver.start(null, was ? was.base : undefined);
        if (was) saver.touched();
        if (e && e.status === 401) ctx.showError(e);
        else if (!(e && e.status === 404) && ctx.live()) state.textContent = "· Your saved answer couldn't be loaded";
        return;
      }
      const at = f.seq ?? null;
      if (was && was.v === f.content) kept.drop();
      const restore = !!was && was.v !== f.content;
      if (!restore && saver.gen() === typed) input.value = f.content;
      saver.start(at, restore && was.base !== at ? was.base : undefined);
      // Paused while the read was out: what was kept went at no base; keep
      // it again at the base now known (Task 2 M3).
      if (saver.held()) keep(input.value, saver.base());
      if (restore) {
        saver.touched();
        if (was.base !== at) state.textContent = "· Restored what was kept on this device · the newer saved answer is kept as a copy when you check";
        else if (ctx.member) state.textContent = "· Kept on this device · it's saved when you check";
      }
    };
    const reading = open();
    return {
      ...none,
      answer: () => input.value,
      // The base the Check goes at: a deliberate stale base (a kept draft
      // from an older visit, a conflict's newer typing) goes with it (N2).
      baseSeq: () => saver.base(),
      // Check waits for the open's read, so it never conflicts with the
      // learner's own stored answer, and for anything the saver is sending.
      beforeCheck: async () => {
        await reading;
        await saver.flush().catch(() => {});
      },
      draftName: name,
      unsaved: () => saver.busy() || saver.held(),
      // Use it: nothing typed before it is sent after it, and the kept
      // copy goes, so the chosen answer stays (I1).
      discard: async () => {
        await saver.discard();
        kept.drop();
        liveDrafts.delete(live);
      },
      pauseForChoice: async () => {
        await reading;
        return saver.beginReset();
      },
      choiceFailed: () => saver.cancelReset(),
      // Checking: what is checked is what is on screen (M-4).
      setBusy: (on) => {
        input.readOnly = on;
      },
      // Paused: keep here what isn't saved, with its base.
      pause: () => saver.pauseKeep(),
      // Play resumed: save what was kept during the pause.
      resume: () => {
        if (saver.held() || localDraft()) saver.save();
      },
      afterCheck: (out) => {
        // A direct run checked (and saved) what the command printed.
        if (ranOutput && typeof out.output === "string") {
          input.value = out.output;
          ranOutput.textContent = out.output.trim() || "(it printed nothing)";
          ranOutput.hidden = false;
        }
        // The Check saved the answer: what was kept is taken, and its seq,
        // and its conflict, are the saver's.
        kept.drop();
        if ("seq" in out || out.conflict) saver.adopt(out.seq ?? null, out.conflict || null, input.value);
      },
      // Reset is a clean start: nothing typed before it is sent after it,
      // and the stored answer is never put back.
      beforeReset: async () => {
        await reading;
        return saver.beginReset();
      },
      resetFailed: () => saver.cancelReset(),
      afterReset: async () => {
        note = null;
        input.value = "";
        if (ranOutput) ranOutput.hidden = true;
        state.textContent = "";
        kept.drop();
        // Reset re-stamped the answer: pick up its new seq only.
        const f = await api.readFile(id, key, name, SAVE_TIMEOUT_MS).catch(() => null);
        saver.endReset(f ? (f.seq ?? null) : null);
      },
      dispose: () => {
        saver
          .flush()
          .catch(() => {})
          .finally(() => {
            // Left: no more tries from here; a failed save, or typing a
            // Use it or Reset still running held back (N12), is kept on
            // the device and comes back on return.
            saver.leave();
            liveDrafts.delete(live);
          });
      },
    };
  }

  if (kind === "editor") {
    const file = l.editable[0];
    if (!file) {
      panel.append(h("p", { class: "error" }, "This lesson has no editable file."));
      return none;
    }
    const state = h("span", { class: "save-state" });
    const host = h("div", { class: "editor" });
    // Tab indents; Escape then Tab leaves, so keyboard users are never trapped.
    let leaving = false;
    let loading = true; // no content yet: nothing to save, nothing to edit
    let busy = false; // a lesson request is in flight
    let refocus = false; // the editor had focus when the request started
    let waiting = null; // another device's copy waits to be used or dismissed
    // Kept on this device, with the seq it was based on: a member's edits
    // refused while the event is paused (423) or not saved when it paused,
    // anyone's edits while another device's copy waits (409), and a save
    // that failed. A reload gets them back.
    const kept = ctx.keep("editor");
    let keptOk = true; // the device could keep the last one
    let note = null; // where the other version went, while the newest typing saves
    let keptLine = null; // the last line that says whether it was kept
    const say = (kind, detail) => {
      if (["held", "unresolved", "error"].includes(kind)) keptLine = { kind, detail };
      else keptLine = null;
      const text = draftText(kind, detail, { member: ctx.member, noun: "version", kept: keptOk, note });
      if (text !== null && ctx.live()) state.textContent = text;
    };
    // Each keystroke while held keeps again: a keep that now fails (a full
    // device) changes the line that said it was kept (M4).
    const keep = (content, base) => {
      const was = keptOk;
      keptOk = kept.set({ v: content, base });
      if (was !== keptOk && keptLine) say(keptLine.kind, keptLine.detail);
    };
    // One save at a time, the newest edit pending behind it (drafts.js).
    const saver = draftSaver({
      snapshot: () => cm.getValue(),
      same: (a, b) => a === b,
      write: (content, baseSeq) => api.writeFile(id, key, file, content, baseSeq),
      read: async () => {
        const f = await api.readFile(id, key, file);
        return { value: f.content, seq: f.seq ?? null };
      },
      apply: (content) => {
        cm.setValue(content);
        cm.clearHistory(); // undo must not step back past the stored file
      },
      report: (kind, detail) => {
        if (kind === "saved" || kind === "kept-other" || kind === "shown-other") kept.drop();
        if (kind === "unresolved") waiting = detail;
        if (kind === "kept-typing") note = detail;
        say(kind, detail);
        if (kind === "saved") note = null;
        // A new or waiting copy: offer Use it / Dismiss now (I5).
        if (["kept-other", "shown-other", "kept-typing", "unresolved"].includes(kind)) ctx.showConflict(detail);
        if (kind === "error" && detail && detail.status === 401) ctx.showError(detail);
      },
      refused: (e, content, base) => {
        if (!(ctx.member && e.status === 423)) return false;
        keep(content, base);
        return true;
      },
      hold: keep,
      // A copy waiting for the file (N7): its name, or null.
      waiting: async () => {
        try {
          await api.readFile(id, key, `${file}.conflict`);
          return `${file}.conflict`;
        } catch (e) {
          if (e.status === 404) return null;
          throw e;
        }
      },
    });
    liveDrafts.add(saver);
    /** Saves now, after any save in flight; rejects when it didn't land. */
    const save = async () => {
      if (loading) return;
      saver.save();
      await saver.flush();
      // What would be checked isn't what is on screen: say why.
      if (waiting) throw new Error(`${file} has ${otherVersion(ctx.member)} copy waiting: use it or dismiss it first`);
    };
    const saveNow = () => save().catch((e) => ctx.live() && ctx.showError(e));
    const cm = CodeMirror(host, {
      value: "",
      mode: editorMode(file),
      theme: "app",
      lineNumbers: true,
      indentUnit: 4,
      tabSize: 4,
      indentWithTabs: false,
      smartIndent: true,
      matchBrackets: true,
      inputStyle: "contenteditable", // a real editable region for screen readers
      spellcheck: false,
      autocorrect: false,
      autocapitalize: false,
      readOnly: "nocursor",
      extraKeys: {
        Tab: (ed) => ed.execCommand(ed.somethingSelected() ? "indentMore" : "insertSoftTab"),
        "Shift-Tab": "indentLess",
        "Ctrl-S": saveNow,
        "Cmd-S": saveNow,
      },
    });
    const input = cm.getInputField();
    input.setAttribute("aria-label", file);
    input.setAttribute("aria-describedby", "editor-hint");
    // Runs before CodeMirror's own key handling. After Escape, a Tab (or
    // Shift-Tab) is left to the browser, which moves focus out of the editor.
    cm.on("keydown", (_ed, ev) => {
      if (["Shift", "Control", "Alt", "Meta"].includes(ev.key)) return; // Shift-Tab presses Shift first
      const wasLeaving = leaving;
      leaving = ev.key === "Escape";
      if (ev.key === "Tab" && wasLeaving && !ev.ctrlKey && !ev.metaKey && !ev.altKey) ev.codemirrorIgnore = true;
    });
    cm.on("change", (_ed, change) => {
      if (change.origin === "setValue") return;
      if (!saver.held()) state.textContent = "Unsaved changes";
      saver.touched();
    });
    const lock = () => cm.setOption("readOnly", loading || busy ? "nocursor" : false);
    // CodeMirror measures its box: refresh once the panel is shown and on every resize.
    const resized = new ResizeObserver(() => cm.refresh());
    resized.observe(host);
    const hint = h("p", { class: "editor-hint", id: "editor-hint" }, "Tab inserts spaces · Esc then Tab to leave the editor");
    /**
     * Reads the file and shows it; `begin(seq, firstBase)` starts the saver.
     * What was kept on this device wins. When the file moved on since it
     * was kept, its first save goes at the kept base, so the newer version
     * is kept as a copy, not overwritten (I4).
     */
    const load = async (begin) => {
      loading = true;
      lock();
      const f = await api.readFile(id, key, file);
      cm.setValue(f.content);
      cm.clearHistory(); // undo must not step back past the loaded file
      loading = false;
      lock();
      state.textContent = "Saved";
      const at = f.seq ?? null;
      const mine = keptDraft(kept.get(), (v) => typeof v === "string");
      if (mine && mine.v === f.content) kept.drop();
      const restore = mine && mine.v !== f.content;
      begin(at, restore && mine.base !== at ? mine.base : undefined);
      if (restore) {
        cm.setValue(mine.v);
        saver.touched();
        if (mine.base !== at) state.textContent = "Restored what was kept on this device · the newer saved version is kept as a copy when you save";
        else state.textContent = ctx.member ? KEPT : "Unsaved changes";
      }
    };
    // Ctrl-S anywhere on the lesson page; inside the editor extraKeys handles
    // it and prevents the default, so it is not saved twice.
    const onKey = (ev) => {
      if (ev.defaultPrevented) return;
      if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "s") {
        ev.preventDefault();
        saveNow();
      }
    };
    document.addEventListener("keydown", onKey);
    panel.classList.add("editor-card");
    panel.append(cardHead(file, state), host);
    load((s, firstBase) => saver.start(s, firstBase)).catch((e) => ctx.showError(e));
    return {
      ...none,
      after: hint,
      shown: () => cm.refresh(),
      // Check and Run read the stored file: save what is on screen first.
      // A save that fails or times out refuses them, with its reason.
      beforeCheck: save,
      draftName: file,
      unsaved: () => saver.busy() || saver.dirty() || saver.held(),
      // Use it: nothing edited before it is sent after it, and the kept
      // copy goes, so the chosen version stays (I1).
      discard: async () => {
        await saver.discard();
        kept.drop();
        liveDrafts.delete(saver);
      },
      // While Use it writes the chosen version, nothing is sent; if it fails,
      // the editor carries on as it was (N1).
      pauseForChoice: () => saver.beginReset(),
      choiceFailed: () => saver.cancelReset(),
      // Reset is a clean start: nothing edited before it is sent after it.
      beforeReset: () => saver.beginReset(),
      resetFailed: () => saver.cancelReset(),
      afterReset: async () => {
        kept.drop();
        waiting = null;
        note = null;
        let ended = false;
        try {
          await load((s) => {
            ended = true;
            saver.endReset(s);
          });
        } catch (e) {
          // The reset is done, but the file couldn't be read back: end the
          // boundary anyway, so Reset and Use it work again (N10). The
          // editor stays read-only until a load reads the file.
          if (!ended) saver.endReset(null);
          if (ctx.live()) state.textContent = "Reset · the file couldn't be loaded again: reset again, or reload the lesson";
          throw e;
        }
      },
      pause: () => {
        if (!loading) saver.pauseKeep();
      },
      resume: () => {
        if (saver.held() || keptDraft(kept.get(), (v) => typeof v === "string")) saveNow();
      },
      setBusy: (on) => {
        // Read-only "nocursor" drops focus; give it back when the request ends.
        if (on) refocus = cm.hasFocus();
        busy = on;
        lock();
        if (!on && refocus) cm.focus();
      },
      // Leaving the lesson saves the edits, after any save in flight (M2).
      dispose: () => {
        document.removeEventListener("keydown", onKey);
        resized.disconnect();
        if (!loading && saver.dirty()) saver.save();
        saver
          .flush()
          .catch(() => {})
          .finally(() => {
          // Left: no more tries from here; a failed save, or typing a
          // Use it or Reset still running held back (N12), is kept on the
          // device and comes back on return.
          saver.leave();
          liveDrafts.delete(saver);
        });
      },
    };
  }

  if (kind === "terminal" || kind === "neovim") {
    const what = kind === "neovim" ? "Neovim" : "The terminal";
    const host = h("div", { class: "term" });
    const notice = h("div", { class: "notice", hidden: true });
    panel.classList.add("term-card");
    none.before = h("p", { class: "keyboard-note" }, "This lesson works best on a computer with a keyboard.");
    panel.append(cardHead(kind === "neovim" ? l.editable[0] || "Neovim" : "Terminal"), host, notice);
    let session = null;
    let opening = 0; // the latest open(): an older one still waiting stops
    const open = async () => {
      const mine = ++opening;
      if (session) session.dispose();
      session = null;
      host.replaceChildren();
      notice.hidden = true;
      // A lesson-mode Neovim runs a downloaded module's own config as soon
      // as it starts, and a terminal lesson with a setup runs it the first
      // time, so ask for trust before connecting (the socket refuses too,
      // but a browser can't read why). The preflight also runs the setup:
      // if that fails, the panel says why and offers Reopen.
      if (kind === "neovim" || l.setup) {
        let out;
        try {
          out = await ctx.trusted(() => api.ptyReady(id, key), kind === "neovim" ? NEOVIM_TRUST : SETUP_TRUST);
        } catch (e) {
          if (!ctx.live() || mine !== opening) return;
          if (l.setup && e && e.status === 422) {
            notice.replaceChildren(h("span", {}, e.message), h("button", { onclick: open }, "Reopen"));
            notice.hidden = false;
          } else {
            ctx.showError(e);
          }
          return;
        }
        if (!ctx.live() || mine !== opening) return;
        if (out === ctx.UNTRUSTED) {
          notice.replaceChildren(h("span", {}, ctx.NOT_TRUSTED), h("button", { onclick: open }, "Reopen"));
          notice.hidden = false;
          return;
        }
      }
      // Neovim draws in the page's scheme, so its colours suit the panel.
      const url = kind === "neovim" ? `${api.ptyUrl(id, key)}?bg=${pageScheme(ctx.theme)}` : api.ptyUrl(id, key);
      session = openTerminal(host, url, () => {
        notice.replaceChildren(h("span", {}, `${what} closed — press Check, or reopen`), h("button", { onclick: open }, "Reopen"));
        notice.hidden = false;
      });
    };
    // Open once the panel is in the document so fit() can measure it, and
    // once the theme's mono font is in, so xterm measures the right cells.
    const mono = getComputedStyle(document.documentElement).getPropertyValue("--font-mono").trim() || "monospace";
    requestAnimationFrame(() => {
      document.fonts
        .load(`14px ${mono}`)
        .catch(() => {})
        .then(() => {
          if (ctx.live()) open();
        });
    });
    return {
      ...none,
      afterReset: async () => open(),
      dispose: () => session && session.dispose(),
    };
  }

  panel.append(h("p", { class: "muted" }, "This work area isn't available in this version yet."));
  return none;
}

/** Ids of the main goals card's per-goal messages: `goal-msg-<index>`. */
const GOAL_MSG = "goal-msg";

/**
 * A multi-answer lesson: one labelled box per answer. What is typed is saved
 * to the working copy as you go, so a reload keeps it; Enter moves to the
 * next box, and on the last one it checks. After a Check, failing boxes are
 * marked invalid, point at their goal's message, and the first one gets focus.
 */
function answerBoxes(panel, none, id, key, l, ctx) {
  return answersWork(panel, none, id, key, ctx, (on) => {
    const inputs = [];
    const fields = l.answer_boxes.map((b, i) => {
      const input = h("input", {
        id: `answer-${i}`,
        class: "answer",
        autocomplete: "off",
        autocapitalize: "off",
        spellcheck: false,
        enterkeyhint: i === l.answer_boxes.length - 1 ? "done" : "next",
        oninput: () => {
          input.removeAttribute("aria-invalid");
          on.edited(i);
        },
        onchange: () => on.save(),
        onkeydown: (ev) => {
          if (ev.key !== "Enter") return;
          ev.preventDefault();
          if (inputs[i + 1]) inputs[i + 1].focus();
          else ctx.runCheck();
        },
      });
      inputs.push(input);
      // The tag is for the eye; a screen reader hears "(stretch goal)".
      const tag = b.optional ? [h("span", { class: "stretch-tag", "aria-hidden": "true" }, "stretch"), h("span", { class: "visually-hidden" }, " (stretch goal)")] : [];
      return h("div", { class: "answer-field" }, h("label", { for: `answer-${i}` }, b.label, ...tag), input);
    });
    return {
      classes: ["answer-card", "answer-boxes"],
      fields,
      footer: "Enter moves to the next box. Your answers are kept as you type. ",
      count: inputs.length,
      get: (i) => inputs[i].value,
      set: (i, v) => (inputs[i].value = v),
      empty: (i) => !inputs[i].value,
      focus: (i) => inputs[i].focus({ preventScroll: true }),
      // Checking: what is checked is what is on screen (M-4).
      busy: (on) => {
        for (const x of inputs) x.readOnly = on;
      },
      mark: (criteria) => {
        let target = null;
        let stretchTarget = null;
        criteria.forEach((c, i) => {
          const input = inputs[i];
          if (!input) return;
          const wrong = !c.passed && c.failures.length > 0;
          if (wrong) {
            input.setAttribute("aria-invalid", "true");
            input.setAttribute("aria-describedby", `${GOAL_MSG}-${i}`);
          } else {
            input.removeAttribute("aria-invalid");
            input.removeAttribute("aria-describedby");
          }
          if (wrong && !c.optional && !target) target = input;
          if (wrong && c.optional && !stretchTarget) stretchTarget = input;
        });
        return target || stretchTarget;
      },
      clear: () =>
        inputs.forEach((x) => {
          x.value = "";
          x.removeAttribute("aria-invalid");
          x.removeAttribute("aria-describedby");
        }),
    };
  });
}

/**
 * A choice lesson (design section 3.6): each question a fieldset with its
 * question as the legend and its options as full-width rows, round buttons
 * when one is right and tick boxes headed "Choose N" when N are. A tick past
 * N is refused, with a line saying so. Picks are saved like answer boxes, as
 * each question's sorted letters ("b,d"). After a Check a failed question is
 * marked invalid and the first gets focus; a passed one marks its picks
 * correct and shows each option's why under it.
 */
function choiceItems(panel, none, id, key, l, ctx) {
  const items = l.choice_items;
  const picked = (q) => q.inputs.filter((x) => x.checked);
  const anyPick = () => items.some((_, i) => picked(questions[i]).length > 0);
  let questions = [];
  // What a Check showed on question `q`: gone once its picks change.
  const unmark = (q) => {
    q.fieldset.removeAttribute("aria-invalid");
    q.fieldset.removeAttribute("aria-describedby");
    for (const o of q.options) {
      o.row.classList.remove("correct");
      o.why.replaceChildren();
      o.why.hidden = true;
    }
  };
  const refresh = () => ctx.refreshCheck && ctx.refreshCheck();
  return {
    ...answersWork(panel, none, id, key, ctx, (on) => {
      questions = items.map((item, i) => {
        const several = item.choose > 1;
        const note = h("p", { class: "choice-note", role: "status" });
        const q = { item, note, inputs: [], options: [] };
        const onchange = (input) => {
          if (several && input.checked && picked(q).length > item.choose) {
            input.checked = false;
            note.textContent = `Choose ${item.choose}: untick one first.`;
            return;
          }
          if (!input.checked) note.textContent = "";
          unmark(q);
          refresh();
          on.edited(i);
        };
        q.options = item.options.map((o) => {
          const input = h("input", {
            type: several ? "checkbox" : "radio",
            id: `choice-${i}-${o.letter}`,
            name: `choice-${i}`,
            value: o.letter,
            onchange: () => onchange(input),
          });
          q.inputs.push(input);
          const text = h("span", { class: "choice-text" });
          ctx.html(text, o.text_html);
          const row = h("label", { class: "choice-row", for: input.id }, input, h("span", { class: "choice-letter", "aria-hidden": "true" }, o.letter), text);
          const why = h("div", { class: "choice-why", hidden: true });
          return { letter: o.letter, input, row, why, el: h("div", { class: "choice-option" }, row, why) };
        });
        const question = h("div", { class: "choice-question" });
        ctx.html(question, item.question_html);
        const tag = item.optional ? [h("span", { class: "stretch-tag", "aria-hidden": "true" }, "stretch"), h("span", { class: "visually-hidden" }, " (stretch goal)")] : [];
        const legend = h(
          "legend",
          {},
          h("span", { class: "choice-label" }, item.label, ...tag),
          question,
          several ? h("span", { class: "choice-choose" }, `Choose ${item.choose}`) : null,
        );
        q.fieldset = h("fieldset", { class: "choice-item" }, legend, ...q.options.map((o) => o.el), note);
        return q;
      });
      return {
        classes: ["answer-card", "choice-items"],
        fields: questions.map((q) => q.fieldset),
        footer: "Your picks are kept as you go. ",
        count: questions.length,
        get: (i) =>
          picked(questions[i])
            .map((x) => x.value)
            .sort()
            .join(","),
        set: (i, v) => {
          const want = new Set(v.split(",").map((x) => x.trim()));
          for (const x of questions[i].inputs) x.checked = want.has(x.value);
          questions[i].note.textContent = "";
          unmark(questions[i]);
          refresh();
        },
        empty: (i) => picked(questions[i]).length === 0,
        focus: (i) => questions[i].inputs[0] && questions[i].inputs[0].focus({ preventScroll: true }),
        // Checking: what is checked is what is on screen (M-4).
        busy: (on) => {
          for (const q of questions) for (const x of q.inputs) x.disabled = on;
        },
        mark: (criteria) => {
          let target = null;
          let stretchTarget = null;
          criteria.forEach((c, i) => {
            const q = questions[i];
            if (!q) return;
            unmark(q);
            const wrong = !c.passed && c.failures.length > 0;
            if (wrong) {
              q.fieldset.setAttribute("aria-invalid", "true");
              q.fieldset.setAttribute("aria-describedby", `${GOAL_MSG}-${i}`);
              if (!c.optional && !target) target = q.inputs[0];
              if (c.optional && !stretchTarget) stretchTarget = q.inputs[0];
            }
            if (!c.passed) return;
            // Passed: the picks are the right ones, and each why is shown.
            for (const o of q.options) if (o.input.checked) o.row.classList.add("correct");
            for (const w of c.why || []) {
              const o = q.options.find((x) => x.letter === w.letter);
              if (!o) continue;
              ctx.html(o.why, w.html);
              o.why.hidden = false;
            }
          });
          return target || stretchTarget;
        },
        clear: () => {
          for (const q of questions) {
            for (const x of q.inputs) x.checked = false;
            q.note.textContent = "";
            unmark(q);
          }
          refresh();
        },
      };
    }),
    canCheck: anyPick,
    blankText: "Pick an answer first.",
  };
}

/**
 * The answers draft behind answer boxes and choice questions: saved to the
 * working copy as it changes (one save at a time, conflicts offered as Use
 * it / Dismiss, kept on the device while refused), restored on load, sent
 * with Check and cleared by Reset. `build(on)` draws the fields, calling
 * `on.edited(i)` when field `i` changes and `on.save()` to save now, and
 * returns the view: `{ classes, fields, footer, count, get(i), set(i, v),
 * empty(i), focus(i), busy(on), mark(criteria) (the input to focus, or
 * null), clear() }`.
 */
function answersWork(panel, none, id, key, ctx, build) {
  const touched = new Set(); // fields changed while the saved answers load
  let loading = true; // the saved answers aren't in yet
  let focusedOnce = false;
  const state = h("span", { class: "save-state", role: "status" });
  const problem = h("p", { class: "answer-problem", role: "alert", hidden: true });
  const view = build({
    edited: (i) => {
      if (loading) touched.add(i);
      if (!saver.held()) state.textContent = "";
      saver.edited();
    },
    save: () => saver.save(),
  });
  const all = Array.from({ length: view.count }, (_, i) => i);
  const values = () => all.map((i) => view.get(i));
  const sameAnswers = (a, b) => all.every((i) => (a[i] || "") === (b[i] || ""));
  // Kept on this device, with the seq it was based on: a member's save
  // refused while the event is paused (423) or not made when it paused,
  // anyone's typing while another device's copy waits (409), and a save
  // that failed. It wins when the lesson loads.
  const kept = ctx.keep("answers");
  const localDraft = () => keptDraft(kept.get(), Array.isArray);
  let keptOk = true; // the device could keep the last one
  let note = null; // where the other version went, while the newest typing saves
  const show = (text) => {
    if (ctx.live()) state.textContent = text;
  };
  let keptLine = null; // the last line that says whether it was kept
  const say = (kind, detail) => {
    keptLine = ["held", "unresolved", "error"].includes(kind) ? { kind, detail } : null;
    const text = draftText(kind, detail, { member: ctx.member, noun: "answers", kept: keptOk, note });
    if (text !== null) show(`· ${text}`);
  };
  // Each keystroke while held keeps again: a keep that now fails (a full
  // device) changes the line that said it was kept (M4).
  const keep = (answers, base) => {
    const was = keptOk;
    keptOk = kept.set({ v: answers, base });
    if (was !== keptOk && keptLine) say(keptLine.kind, keptLine.detail);
  };
  // One save at a time, the newest typing pending behind it (drafts.js).
  const saver = draftSaver({
    snapshot: values,
    same: sameAnswers,
    write: (answers, baseSeq) => api.writeAnswers(id, key, answers, baseSeq),
    read: async () => {
      const saved = await api.readAnswers(id, key);
      return { value: saved.answers, seq: saved.seq ?? null };
    },
    apply: (answers) => all.forEach((i) => view.set(i, answers[i] || "")),
    report: (kind, detail) => {
      if (kind === "saved" || kind === "kept-other" || kind === "shown-other") kept.drop();
      if (kind === "kept-typing") note = detail;
      say(kind, detail);
      if (kind === "saved") note = null;
      // A new or waiting copy: offer Use it / Dismiss now (I5).
      if (["kept-other", "shown-other", "kept-typing", "unresolved"].includes(kind)) ctx.showConflict(detail);
      // The session ended: the typing is kept; the sign-in page says so.
      if (kind === "error" && detail && detail.status === 401 && ctx.live()) ctx.showError(detail);
    },
    refused: (e, answers, base) => {
      if (!(ctx.member && e.status === 423)) return false;
      keep(answers, base);
      return true;
    },
    hold: keep,
    // A copy waiting for the boxes (N7): its name, or null.
    waiting: async () => {
      try {
        await api.readFile(id, key, `answers.toml.conflict`);
        return `answers.toml.conflict`;
      } catch (e) {
        if (e.status === 404) return null;
        throw e;
      }
    },
  });
  liveDrafts.add(saver);
  // The first empty field gets focus once, when the fields are on screen.
  const focusFirstEmpty = () => {
    if (focusedOnce || loading || !panel.isConnected || panel.offsetParent === null) return;
    focusedOnce = true;
    if (!view.count || panel.contains(document.activeElement)) return;
    const first = all.find((i) => view.empty(i));
    view.focus(first === undefined ? 0 : first);
  };
  const load = async () => {
    const saved = await api.readAnswers(id, key);
    // Typing that happened during the load wins over the saved draft.
    all.forEach((i) => {
      if (!touched.has(i)) view.set(i, saved.answers[i] || "");
    });
    problem.textContent = saved.problem ? "Your saved answers couldn't be read, so you're starting fresh." : "";
    problem.hidden = !saved.problem;
    // What was kept on this device wins, and is saved again. When the
    // answers moved on since it was kept, it is saved at the kept base, so
    // the newer answers are kept as a copy to choose from, not overwritten.
    const at = saved.seq ?? null;
    const was = localDraft();
    let firstBase;
    if (was && sameAnswers(was.v, saved.answers)) kept.drop();
    else if (was) {
      all.forEach((i) => {
        if (!touched.has(i)) view.set(i, was.v[i] || "");
        touched.add(i);
      });
      if (was.base !== at) {
        firstBase = was.base;
        show("· Restored what was kept on this device · the newer saved answers are kept as a copy");
      }
    }
    loading = false;
    saver.start(at, firstBase);
    if (touched.size) saver.edited();
  };
  panel.classList.add(...view.classes);
  panel.append(problem, ...view.fields, h("p", { class: "muted" }, view.footer, state));
  load()
    .then(() => ctx.live() && ctx.autofocus() && focusFirstEmpty())
    .catch((e) => ctx.live() && ctx.showError(e));
  return {
    ...none,
    answer: values,
    // The base the pending save would go at: a deliberate stale base (a
    // conflict's follow-up) goes with the Check, never a plain overwrite (N2).
    baseSeq: () => saver.base(),
    // Phones: the Work tab became visible.
    shown: focusFirstEmpty,
    // Check saves the answers itself: first let the save in flight land, so
    // the Check is sent at its seq. A save that failed or timed out doesn't
    // stop the Check, which sends the answers anyway.
    beforeCheck: () => saver.flush().catch(() => {}),
    draftName: "answers.toml",
    unsaved: () => saver.busy() || saver.held(),
    // Use it: nothing typed before it is sent after it, and the kept copy
    // goes, so the chosen answers stay (I1).
    discard: async () => {
      await saver.discard();
      kept.drop();
      liveDrafts.delete(saver);
    },
    // While Use it writes the chosen version, nothing is sent; if it fails,
    // the page carries on as it was (N1).
    pauseForChoice: () => saver.beginReset(),
    choiceFailed: () => saver.cancelReset(),
    setBusy: (on) => view.busy(on),
    // Paused: keep here what isn't saved.
    pause: () => saver.pauseKeep(),
    // Play resumed: save what was kept during the pause.
    resume: () => {
      if (saver.held() || localDraft()) saver.save();
    },
    afterCheck: (out) => {
      // The Check saved the answers: its seq, and its conflict, are the saver's.
      if ("seq" in out || out.conflict) saver.adopt(out.seq ?? null, out.conflict || null, values());
      if (!out.criteria) return;
      const to = view.mark(out.criteria);
      // After the goals card has scrolled into view (showWork), so this wins.
      if (to) requestAnimationFrame(() => {
        to.focus({ preventScroll: true });
        to.scrollIntoView({ block: "center" });
      });
    },
    // Reset is a clean start: nothing typed before it is sent after it.
    beforeReset: () => saver.beginReset(),
    resetFailed: () => saver.cancelReset(),
    afterReset: async () => {
      note = null;
      view.clear();
      problem.hidden = true;
      state.textContent = "";
      kept.drop();
      // Reset re-stamped the draft: pick up its new seq.
      const saved = await api.readAnswers(id, key).catch(() => null);
      saver.endReset(saved ? (saved.seq ?? null) : null);
    },
    // Leaving the lesson saves what was typed since the last save, after
    // any save in flight.
    dispose: () => {
      saver
        .flush()
        .catch(() => {})
        .finally(() => {
          // Left: no more tries from here; a failed save, or typing a
          // Use it or Reset still running held back (N12), is kept on the
          // device and comes back on return.
          saver.leave();
          liveDrafts.delete(saver);
        });
    },
  };
}

/**
 * In place of the work area, for a lesson this server can't check (it runs
 * code or a terminal): the reason, and where to do it.
 */
/**
 * Another device's version of a file, kept by sync as `<name>.conflict`:
 * "Use it" makes it the file, "Dismiss" drops it. Either reloads the lesson.
 */
function conflictNotices(id, key, names, ctx, member = false, work = () => null, busy = () => {}) {
  const GONE = "gone"; // a copy no longer there
  /** A copy's identity as read: its seq (the server) and content digest (both, on disk only the digest). */
  const identity = (f) => ({ seq: f.seq ?? null, digest: f.digest ?? null });
  const reload = () => window.dispatchEvent(new HashChangeEvent("hashchange"));
  const box = h("div", { class: "conflicts" });
  const shown = new Map(); // name -> the notice's `look` (re-reads the copy shown)
  const buttons = []; // every notice's Use it and Dismiss
  let choosing = false; // a Use it or Dismiss is running
  let outside = false; // the lesson is busy with a request (a Check, a Reset)
  const lock = () => {
    for (const b of buttons) b.disabled = choosing || outside;
  };
  /** A choice's request, failing after `ms` so it can't stay pending (N6). */
  const within = (p, ms = SAVE_TIMEOUT_MS) =>
    new Promise((resolve, reject) => {
      const t = setTimeout(() => reject(Object.assign(new Error(TIMED_OUT), { status: 0, timedOut: true })), ms);
      p.then(
        (v) => {
          clearTimeout(t);
          resolve(v);
        },
        (e) => {
          clearTimeout(t);
          reject(e);
        },
      );
    });
  const notice = (name) => {
    const copy = `${name}.conflict`;
    const msg = h("span", { class: "meta", role: "status" });
    // The copy as it was shown: `{seq, digest}` as it was read (on disk
    // there is no seq, and the digest of its content stands for it: N13),
    // GONE once it isn't there. So Use it and Dismiss act on that copy
    // only, never on a newer one put there since (N8).
    let seen;
    let looking = null;
    const look = () =>
      (looking = within(api.readFile(id, key, copy, SAVE_TIMEOUT_MS)).then(
        (f) => {
          seen = identity(f);
        },
        (e) => {
          seen = e && e.status === 404 ? GONE : undefined;
        },
      ));
    look();
    /** The shown copy's seq; read again once if the first read failed. */
    const shownSeq = async () => {
      await looking;
      if (seen === undefined) await look();
      if (seen === undefined) throw new Error(member ? "Your teammate's version couldn't be read: try again in a moment." : "The other version couldn't be read: try again in a moment.");
      return seen;
    };
    /** Whether the copy read as `f` is still the one shown, `at`. */
    const same = (at, f) => {
      const now = identity(f);
      if (at.seq !== null && now.seq !== null) return at.seq === now.seq;
      if (at.digest !== null && now.digest !== null) return at.digest === now.digest;
      return true; // nothing to tell them apart by (an older server)
    };
    /** The copy is no longer the one shown: say so, and show the new one. */
    const changed = () => {
      look();
      return Object.assign(new Error(`${copy} changed since it was shown: choose again`), { status: 409, copyChanged: copy });
    };
    /** Dismisses the copy shown as `at` ({seq, digest}); one already gone counts as done (N11). */
    const dismissAt = async (at) => {
      try {
        await within(api.dismissFile(id, key, copy, SAVE_TIMEOUT_MS, at));
      } catch (e) {
        // Gone: a dismiss whose answer was lost landed, or another page
        // dismissed it. Either way the copy is no longer waiting.
        if (e && e.status === 404) return;
        if (e && e.copyChanged) look();
        throw e;
      }
    };
    // One choice at a time, and none during a Check or Reset: a second
    // boundary inside the first would lose what the first one kept (N6).
    const act = async (fn) => {
      if (choosing || outside) return;
      choosing = true;
      lock();
      busy(true);
      let done = false;
      try {
        await fn();
        done = true;
        reload();
      } catch (e) {
        if (ctx.live()) msg.textContent = e.message;
      } finally {
        choosing = false;
        if (!done) {
          lock();
          busy(false);
        }
      }
    };
    const useIt = async () => {
      // Nothing waits any more: the reload shows what holds the name, and
      // the page's typing is left as it is.
      const at = await shownSeq();
      if (at === GONE) return;
      // The chosen version stays: nothing typed before this is saved after
      // it, and what was kept on the device goes (I1), but only once it is
      // in place (N1).
      const wa = work();
      const mine = !!(wa && wa.discard && wa.draftName === name);
      if (mine && (await wa.pauseForChoice()) === false) throw new Error("The lesson is still saving or resetting: try again in a moment.");
      let chosen = false;
      let f;
      try {
        f = await within(api.readFile(id, key, copy, SAVE_TIMEOUT_MS));
      } catch (e) {
        if (mine) await wa.choiceFailed();
        // Gone since it was shown (dismissed elsewhere): nothing waits any
        // more, so the reload shows what holds the name, typing kept.
        if (e && e.status === 404) return;
        throw e;
      }
      try {
        // Replaced since it was shown: not this one (N8, N13).
        if (!same(at, f)) throw changed();
        let out;
        if (name === "answers.toml") {
          // Answer boxes go back through the answers route.
          if (!Array.isArray(f.answers)) throw new Error(member ? "Your teammate's answers can't be read." : "The other device's answers can't be read.");
          const current = await within(api.readAnswers(id, key, SAVE_TIMEOUT_MS));
          const bytes = new TextEncoder().encode(JSON.stringify(f.answers)).length;
          out = await within(api.writeAnswers(id, key, f.answers, current.seq ?? null), saveTimeoutMs(bytes));
        } else {
          // Saved against the file as it stands, so it replaces it outright.
          const current = await within(api.readFile(id, key, name, SAVE_TIMEOUT_MS));
          const bytes = new TextEncoder().encode(String(f.content)).length;
          out = await within(api.writeFile(id, key, name, f.content, current.seq ?? null), saveTimeoutMs(bytes));
        }
        chosen = true;
        // Another save landed between the read and the write, so the chosen
        // version went through the conflict rule and one of the two is the
        // copy now: it is a new choice, offered by the reload, never
        // dismissed unseen (N8).
        if (!(out && out.conflict)) await dismissAt(identity(f));
      } catch (e) {
        // Not chosen: the page carries on, its typing and kept copy as they
        // were. Chosen, but the copy is still there: show the chosen version.
        if (mine && !chosen) await wa.choiceFailed();
        if (chosen) {
          if (mine) await wa.discard();
          reload();
        }
        throw e;
      }
      if (mine) await wa.discard();
    };
    const useBtn = h("button", { type: "button", class: "outline", onclick: () => act(useIt) }, "Use it");
    const dismiss = async () => {
      const at = await shownSeq();
      if (at !== GONE) await dismissAt(at);
    };
    const dismissBtn = h("button", { type: "button", class: "text-button", onclick: () => act(dismiss) }, "Dismiss");
    buttons.push(useBtn, dismissBtn);
    lock();
    shown.set(name, () => !choosing && look());
    return h(
      "p",
      { class: "conflict-notice", role: "alert" },
      member ? "A teammate's version is in " : "Your other device saved a different version. It's in ",
      h("code", {}, copy),
      ". ",
      useBtn,
      " ",
      dismissBtn,
      " ",
      msg,
    );
  };
  /**
   * Shows the notice for `name` (or its `.conflict` copy's name), once.
   * Shown again (the page's own save made a new copy, and says so), it
   * reads which copy it stands for again.
   */
  const add = (name) => {
    const n = name.endsWith(".conflict") ? name.slice(0, -".conflict".length) : name;
    if (shown.has(n)) {
      shown.get(n)();
      return;
    }
    box.append(notice(n));
  };
  for (const n of names || []) add(n);
  return {
    node: box,
    add,
    /** The lesson started or ended a request: no choice meanwhile. */
    setBusy: (on) => {
      outside = on;
      lock();
    },
    choosing: () => choosing,
  };
}

function localOnlyArea(l) {
  const reason = l.local_reason || "this lesson needs your computer";
  const panel = h(
    "div",
    { class: "work-card local-only-card", role: "note" },
    h("p", { class: "local-only-title" }, "Do this in the local app"),
    h("p", { class: "muted" }, `You can read it here, but ${reason}.`),
  );
  const noop = () => {};
  return {
    panel,
    answer: () => undefined,
    baseSeq: () => null,
    beforeCheck: async () => {},
    afterCheck: noop,
    beforeReset: async () => {},
    resetFailed: noop,
    afterReset: async () => {},
    setBusy: noop,
    shown: noop,
    pause: noop,
    resume: noop,
    dispose: noop,
  };
}

/**
 * A member's lesson before its time (`{key, title, locked, reason}`): the
 * lobby line, or "The facilitator opens this at the end." It asks again
 * on each status poll (a card is small), and opens without a reload.
 */
function lockedLesson(l, id, key, m, ctx) {
  const text = h("p", { class: "entry-lead" });
  const draw = () => {
    const st = ctx.event();
    const lobby = st && st.event && st.event.state === "lobby";
    text.textContent = lobby && st.team ? `${seatedText(st.team)} ${LOBBY_LINE}` : sentence(l.reason || "This isn't open yet");
  };
  draw();
  // Asks on every poll, not only on a change: a change seen while an
  // earlier ask was out must not leave the card shut.
  let asking = false;
  ctx.onEventStatus((_s, err) => {
    if (err || asking) return;
    asking = true;
    draw();
    api
      .lesson(id, key)
      .then((fresh) => {
        if (!ctx.live()) return;
        if (!fresh.locked) window.dispatchEvent(new HashChangeEvent("hashchange"));
        else {
          l = fresh;
          draw();
        }
      })
      .catch(() => {}) // the next change asks again
      .finally(() => (asking = false));
  });
  return h(
    "section",
    { class: "page narrow locked-lesson" },
    h("p", { class: "crumbs" }, h("a", { href: moduleHref(id) }, m.title)),
    h("h1", {}, l.title),
    h("div", { class: "locked-card", role: "status" }, icon("info"), text),
  );
}

// ---------- the screen ----------

/**
 * On a phone (PWA design section 3.3), a lesson past the phone window: the
 * next one the phone can't do shows its text and "Do this one on your
 * computer" in place of the work area; one after it is locked. Null when
 * the phone rules don't apply or the lesson is open on the phone.
 */
function phoneBlocked(l, id, key, m, me) {
  const phone = phoneState(m, false, me);
  if (!phone) return null;
  const state = phoneLessonState(phone.window, key, false);
  if (state === "open") return null;
  const chapter = m.chapters.find((c) => c.lessons.some((x) => x.key === key));
  return phoneAwayPage({ moduleId: id, moduleTitle: m.title, title: l.title, chapter: chapter ? chapter.title : null, html: state === "locked" ? null : l.html, state });
}

export async function lessonView({ id, key, preview }, ctx) {
  const [l, m] = await Promise.all([api.lesson(id, key), api.moduleDetail(id)]);
  // Navigated away meanwhile: open no session and bind no keys for a stale view.
  if (!ctx.live()) return null;
  if (l.locked) return lockedLesson(l, id, key, m, ctx);
  const away = preview ? null : phoneBlocked(l, id, key, m, ctx.me);
  if (away) return away;
  // A member of a live event playing this module: the JSON has `hint`
  // (whether and when it opens) in place of the hint itself.
  const member = !!l.hint && typeof l.hint === "object";
  // A member's kept drafts are theirs, at their table, in this event (M-1).
  const seat = member && ctx.event ? ctx.event() : null;
  const who = seat && seat.event && seat.team ? { user: ctx.me && ctx.me.id, event: seat.event.id, team: seat.team.id } : null;
  // Anyone else's (signed in on the server) are theirs on this lesson, kept
  // while another device's copy waits (Plan 2f R2).
  const own = ctx.me && ctx.me.id ? { user: ctx.me.id, event: "-", team: "-" } : null;
  const keep = (part) => keeper(draftKey(member ? who : own, id, key, part));
  const flat = m.chapters.flatMap((c) => c.lessons);
  const idx = flat.findIndex((x) => x.key === key);
  const next = idx >= 0 ? flat[idx + 1] : undefined;
  const game = !!ctx.theme.game;
  // `false` on the server for a lesson it can't run (a terminal or Neovim,
  // a host command, or Python and SQL without a sandbox): read-only, no actions.
  const here = l.runs_here !== false;
  const isStory = l.story === true;

  // The server's lesson text; its `# ` title moves into the header row.
  const content = h("div", { class: "lesson-body" });
  content.innerHTML = l.html; // server-rendered and escaped; see api.rs `lesson`
  neuterLinks(content);
  // The OS the learner practises on picks the body's OS blocks and how a
  // tool check runs (design sections 3.4 and 3.5).
  const prefs = (ctx.prefs && ctx.prefs()) || {};
  const os = practiceOs(prefs, navigator);
  showOsBlocks(content, os);
  const toolMode = l.tool ? toolCheckMode(l.tool, os, prefs) : null;
  const direct = toolMode === "direct";
  // A lesson that names the course's setup lesson, not yet passed: a
  // pointer to it above the body. It never locks this lesson.
  const setupNotice =
    l.needs_setup && !l.needs_setup.done
      ? h("p", { class: "setup-notice", role: "note" }, icon("info"), "Finish ", h("a", { href: lessonHref(id, l.needs_setup.key) }, h("strong", {}, l.needs_setup.title)), " first.")
      : null;
  const viewer = imageViewer();
  const trust = trustDialog();
  ctx.onLeave(() => trust.dispose());
  const UNTRUSTED = Symbol("untrusted");
  /**
   * Runs `call`; when a downloaded module's code needs trust first, asks,
   * records the answer and tries once more. UNTRUSTED when declined. `why`
   * replaces the dialog's line about what the code does.
   */
  async function trusted(call, why) {
    try {
      return await call();
    } catch (e) {
      if (!e.needsTrust) throw e;
      if (!(await trust.ask(e.needsTrust, why))) return UNTRUSTED;
      await api.trustModule(e.needsTrust.id, e.needsTrust.version);
      return await call();
    }
  }
  const NOT_TRUSTED = "Nothing ran: this module's code isn't trusted on this computer.";
  ctx.onLeave(() => viewer.dispose());
  prepareImages(content, viewer);
  const h1 = content.querySelector("h1");
  if (h1) h1.remove();
  const titleRow = h(
    "div",
    { class: "title-row" },
    h("h1", {}, l.title),
    // `xp` comes from the server: what a pass is worth now, after any hint.
    l.project ? projectBadge(game ? l.xp : 0) : null,
  );
  // After a hint the server's figure drops; show the new one.
  const refreshBadge = async () => {
    if (!l.project || !game) return;
    const fresh = await api.lesson(id, key);
    const old = titleRow.querySelector(".badge.project");
    if (ctx.live() && old) old.replaceWith(projectBadge(fresh.xp));
  };

  const uses = l.builds_on.length
    ? h(
        "section",
        { class: "uses", "aria-labelledby": "uses-label" },
        h("h2", { class: "uses-label", id: "uses-label" }, icon("info"), "You'll use"),
        h(
          "ul",
          { class: "uses-chips" },
          l.builds_on.map((b) => h("li", {}, b.title)),
        ),
      )
    : null;

  const status = h("p", { class: "status", role: "status" });
  const goals = h("section", { class: "goals", hidden: true });
  if (l.goals.length) renderGoals(goals, l.goals, l.stretch, null);
  const passBox = h("div", { class: "pass-moment", hidden: true });
  const previewResult = h("section", { class: "goals preview-result", hidden: true });
  const checkBtn = h("button", { class: "primary check", onclick: () => runCheck() }, direct ? "Check my computer" : "Check");
  const resetBtn = h("button", { class: "text-button", onclick: () => runReset() }, "Reset");
  // `run_here`: the Run works here (on the server, a Python or SQL Run in
  // its sandbox; never a `[run] cmd`).
  const canRun = here && l.run && l.run_here !== false && l.work_area === "editor";
  const runBtn = canRun ? h("button", { class: "secondary", onclick: () => runRun() }, "Run") : null;
  const runOutput = h("div", { class: "run-output", "aria-live": "polite", hidden: true });

  // Hint: only when the lesson has one; opening it is recorded once per view.
  const hintBox = h("div", { class: "hint-box", id: "lesson-hint", hidden: true });
  let hintBtn = null;
  let hintLabel = null;
  let hintRecorded = false;
  // A member's hint: locked until the table's wrong answers open it, then
  // fetched from the hint route, whose answer (not the flag) decides.
  let hintLocked = false;
  let hintFetched = false;
  let hintBusy = false;
  let hintKey = null;
  const hintMsg = h("p", { class: "hint-msg meta", role: "status", hidden: true });
  const drawMemberHint = (hint) => {
    const st = hintButtonState(hint);
    const k = JSON.stringify(st);
    if (!hintBtn || hintFetched || k === hintKey) return;
    hintKey = k;
    hintLocked = st.disabled;
    hintLabel.textContent = st.label;
    hintBtn.disabled = st.disabled || hintBusy;
  };
  if (member && here && hintButtonState(l.hint)) {
    hintLabel = h("span", {});
    hintBtn = h(
      "button",
      { type: "button", class: "outline hint", "aria-expanded": "false", "aria-controls": "lesson-hint", onclick: () => memberHint() },
      icon("bulb"),
      hintLabel,
    );
    drawMemberHint(l.hint);
  } else if (l.hint_html && here && !isStory) {
    hintBox.innerHTML = l.hint_html; // server-rendered and escaped, like `html`
    neuterLinks(hintBox);
    prepareImages(hintBox, viewer);
    showOsBlocks(hintBox, os);
    hintLabel = h("span", {}, "Show a hint");
    hintBtn = h(
      "button",
      { class: "outline hint", "aria-expanded": "false", "aria-controls": "lesson-hint", onclick: () => toggleHint() },
      icon("bulb"),
      hintLabel,
    );
  }
  const memberHint = async () => {
    // Once fetched, the button shows and hides it, like any hint.
    if (hintFetched) return toggleHint();
    if (hintBusy || hintLocked) return; // a double tap asks once
    hintBusy = true;
    hintBtn.disabled = true;
    hintMsg.hidden = true;
    try {
      const out = await api.hint(id, key);
      if (!ctx.live()) return;
      hintBox.innerHTML = out.hint_html; // server-rendered and escaped, like `html`
      neuterLinks(hintBox);
      prepareImages(hintBox, viewer);
      hintFetched = true;
      hintRecorded = true;
      toggleHint();
      refreshBadge().catch(() => {});
    } catch (e) {
      if (!ctx.live()) return;
      // Refused (paused, after the reveal, not open yet): say why.
      hintMsg.textContent = e.message;
      hintMsg.hidden = false;
    } finally {
      hintBusy = false;
      if (ctx.live() && hintBtn) hintBtn.disabled = hintLocked && !hintFetched;
    }
  };
  const toggleHint = () => {
    hintBox.hidden = !hintBox.hidden;
    hintBtn.setAttribute("aria-expanded", String(!hintBox.hidden));
    hintLabel.textContent = hintBox.hidden ? (member ? "Show hint" : "Show a hint") : "Hide hint";
    if (!hintBox.hidden && phone.matches) hintBox.scrollIntoView({ block: "nearest" }); // on the Lesson tab, under its button
    // Preview is for authors checking a lesson: nothing is recorded.
    if (!hintBox.hidden && !hintRecorded && !preview) {
      hintRecorded = true;
      api
        .hint(id, key)
        .then(
          // Recorded; a failed badge refresh must not record the hint again.
          () => refreshBadge().catch((e) => ctx.live() && showError(e)),
          (e) => {
            hintRecorded = false; // try again next time it opens
            if (ctx.live()) showError(e);
          },
        );
    }
  };

  // Show answer: offered after a failed Check; read-only, never touches the editor.
  const answerBtn = h("button", { class: "outline show-answer", hidden: true, onclick: () => showAnswer() }, "Show answer");
  const answerBox = h("div", { class: "solution", hidden: true });
  let revealed = false; // the answer is on screen; don't offer it again until Reset
  const previewBtn = preview && here ? h("button", { class: "preview", onclick: () => runPreview() }, "Run check against solution") : null;

  const showError = (e) => {
    if (e.status === 401) return ctx.lostLearner();
    // A busy server (503) or a learner's run limit (429) isn't an error in
    // their work: say it plainly, as a status, with when to try again.
    if (e.status === 429 || e.status === 503) {
      const wait = e.retryAfter && !/\d+ seconds|moment/.test(e.message) ? ` Try again in ${e.retryAfter} s.` : "";
      status.textContent = `${e.message}.${wait}`;
      showWork(status);
      return;
    }
    status.replaceChildren(errorBox(e));
    showWork(status); // the status line lives on the Work tab
  };
  // ---- phones (<= 800px): Lesson and Work tabs, or one column ----
  // Answer lessons have no editor to give room to, and the learner needs the
  // lesson's data while answering, so on phones they stack text and boxes in
  // one scrolling column. Every other work area gets Lesson and Work tabs.
  const phone = window.matchMedia("(max-width: 800px)");
  const stacked = l.work_area === "answer" || l.work_area === "story";
  // In one column the boxes sit below the text: focusing one on load would
  // jump the page (and raise a phone's keyboard) before anything is read.
  const autofocus = () => !(stacked && phone.matches);
  // Another device's copies: those there at open, and any a save meets
  // later, each with Use it and Dismiss (I5).
  let notices = null;
  const showConflict = (copy) => notices && notices.add(copy);
  // A story's final question opens at a good ending: only then do Check,
  // Hint and Show answer exist on the page (the server refuses them before).
  const helpRow = isStory ? h("div", { class: "help-row", hidden: true }) : null;
  const actionBar = here ? h("div", { class: "action-bar", hidden: isStory }, null) : null;
  let storyHint = false; // the hint button was built for this unlock
  const storyUnlocked = async (on) => {
    if (!actionBar) return;
    actionBar.hidden = !on;
    helpRow.hidden = !on;
    if (!on) {
      helpRow.replaceChildren();
      hintBox.hidden = true;
      return;
    }
    helpRow.append(answerBtn);
    if (storyHint) {
      if (hintBtn) helpRow.prepend(hintBtn);
      return;
    }
    storyHint = true;
    try {
      // The hint comes with the lesson once the ending is reached.
      const fresh = await api.lesson(id, key);
      if (!ctx.live() || !fresh.hint_html) return;
      hintBox.innerHTML = fresh.hint_html; // server-rendered and escaped, like `html`
      neuterLinks(hintBox);
      prepareImages(hintBox, viewer);
      hintLabel = h("span", {}, "Show a hint");
      hintBtn = h("button", { class: "outline hint", "aria-expanded": "false", "aria-controls": "lesson-hint", onclick: () => toggleHint() }, icon("bulb"), hintLabel);
      helpRow.prepend(hintBtn);
    } catch {
      storyHint = false; // the next unlock asks again
    }
  };
  const storyHooks = {
    setUnlocked: (on) => storyUnlocked(on),
    passed: () => !!(l.chapter.lessons.find((x) => x.key === key) || {}).done,
  };
  const wa = here
    ? workArea(l.work_area, id, key, l, { story: storyHooks, html: (el, html) => { el.innerHTML = html; neuterLinks(el); prepareImages(el, viewer); }, live: ctx.live, theme: ctx.theme, showError, runCheck: () => runCheck(), tool: l.tool ? { mode: toolMode, command: l.tool.command, shown: toolCommandText(l.tool, os) } : null, autofocus, server: !!(ctx.me && ctx.me.role === "server"), trusted, UNTRUSTED, NOT_TRUSTED, member, keep, showConflict, refreshCheck: () => refreshCheck() })
    : localOnlyArea(l);
  notices = here ? conflictNotices(id, key, (l.conflicts || []).filter((n) => !hiddenFile(n)), ctx, member, () => wa, (on) => busy(on, true)) : null;
  // Closing the tab while a save is pending, in flight or failed asks first (M2).
  const onUnload = (ev) => {
    if (!wa.unsaved || !wa.unsaved()) return;
    ev.preventDefault();
    ev.returnValue = "";
  };
  window.addEventListener("beforeunload", onUnload);
  ctx.onLeave(() => window.removeEventListener("beforeunload", onUnload));
  /** A request is running (`fromChoice`: a Use it or Dismiss): its buttons wait. */
  let busyNow = false;
  const busy = (on, fromChoice = false) => {
    busyNow = on;
    for (const b of [runBtn, checkBtn, resetBtn, hintBtn, answerBtn, previewBtn]) if (b) b.disabled = on;
    if (!on) refreshCheck();
    // A member's hint stays disabled until it opens.
    if (hintBtn && !on) hintBtn.disabled = hintBusy || (hintLocked && !hintFetched);
    wa.setBusy(on);
    if (notices && !fromChoice) notices.setBusy(on);
  };
  ctx.onLeave(() => wa.dispose());
  // Check waits for something to check (a choice lesson's first pick).
  function refreshCheck() {
    if (!busyNow && wa.canCheck) checkBtn.disabled = !wa.canCheck();
  }
  refreshCheck();

  const ch = l.chapter;
  let strip = chapterStrip(ch, key);
  const nextLink = next
    ? h("a", { class: "button primary", href: lessonHref(id, next.key) }, "Next lesson", icon("arrow"))
    : h("a", { class: "button primary", href: moduleHref(id) }, "Back to the module", icon("arrow"));

  // The tab selection lives in this view only; a new lesson starts on Lesson.
  // A stacked lesson shows both panels ("all") and has no tab bar.
  const tabButtons = {};
  const root = h("section", { class: `lesson work-${l.work_area}`, "data-tab": stacked ? "all" : "lesson" });
  function setTab(name) {
    root.dataset.tab = name;
    for (const [k, b] of Object.entries(tabButtons)) {
      b.setAttribute("aria-selected", String(k === name));
      b.tabIndex = k === name ? 0 : -1;
    }
    if (name === "work") wa.shown(); // CodeMirror and xterm measure their box
  }
  /** Switches to Work on a phone (unless stacked) and brings `node` (a result) into view. */
  function showWork(node) {
    if (!phone.matches) return;
    if (!stacked) setTab("work");
    if (node) requestAnimationFrame(() => node.scrollIntoView({ block: "nearest" }));
  }
  const tabBar = h(
    "div",
    {
      class: "lesson-tabs",
      role: "tablist",
      "aria-label": "Lesson sections",
      onkeydown: (ev) => {
        if (ev.key !== "ArrowLeft" && ev.key !== "ArrowRight") return;
        ev.preventDefault();
        const to = root.dataset.tab === "lesson" ? "work" : "lesson";
        setTab(to);
        tabButtons[to].focus();
      },
    },
    ...[
      ["lesson", "Lesson"],
      ["work", "Work"],
    ].map(([k, label]) => (tabButtons[k] = h("button", { type: "button", role: "tab", id: `tab-${k}`, "aria-selected": String(k === "lesson"), tabindex: k === "lesson" ? 0 : -1, onclick: () => setTab(k) }, label))),
  );

  async function runCheck() {
    if (checkBtn.disabled) return;
    // An empty answer isn't an attempt: say so here, so it never counts as
    // the failed Check that offers Show answer.
    const typed = wa.answer();
    // A direct tool run checks what the command prints, not the box.
    const blank = !direct && (Array.isArray(typed) ? typed.every((a) => !a.trim()) : typed !== undefined && !typed.trim());
    if (blank) {
      status.textContent = wa.blankText || "Type an answer first.";
      return;
    }
    busy(true);
    status.textContent = "Checking…";
    try {
      await wa.beforeCheck();
      // What is checked is what is on screen once the saves have settled:
      // a conflict's refresh may have shown another version meanwhile, and
      // the base sent is that version's (M-4).
      const sent = wa.answer();
      if (!direct && (Array.isArray(sent) ? sent.every((a) => !a.trim()) : sent !== undefined && !sent.trim())) {
        status.textContent = wa.blankText || "Type an answer first.";
        return;
      }
      const out = direct ? await trusted(() => api.toolCheck(id, key, wa.baseSeq())) : await checkWithRetries(sent);
      if (out === null) return; // left the page while waiting to retry
      if (out === UNTRUSTED) {
        status.textContent = NOT_TRUSTED;
        return;
      }
      status.textContent = "";
      if (countOnly(out)) renderCount(goals, out);
      else if (out.criteria || !out.passed) renderGoals(goals, l.goals, l.stretch, out, "Goals", GOAL_MSG);
      else goals.hidden = !l.goals.length; // a single check: the pass moment says it
      if (out.passed) {
        renderPass(passBox, out, ctx, nextLink);
        showWork(passBox);
        const here = ch.lessons.find((x) => x.key === key);
        if (here && !here.done) {
          here.done = true;
          strip.replaceWith((strip = chapterStrip(ch, key)));
        }
        ctx.refreshHeader();
      } else {
        passBox.hidden = true;
        showWork(goals);
        // Show answer is off in an event.
        if (!revealed && !member) answerBtn.hidden = false;
      }
      wa.afterCheck(out);
      // A wrong answer may have opened the hint.
      if (member) refreshMember();
    } catch (e) {
      // Paused while checking: keep what was typed on this device.
      if (member && e.status === 423) wa.pause();
      showError(e);
    } finally {
      busy(false);
    }
  }

  /**
   * A member's check that the server refuses as busy (503) or over the
   * limit (429) isn't an attempt: it shows "Checking…" and tries again
   * after Retry-After (P11). Null when the page was left meanwhile.
   */
  async function checkWithRetries(typed) {
    for (let tries = 0; ; tries++) {
      try {
        return await trusted(() => api.check(id, key, typed, wa.baseSeq(), l.tool ? osFamily(os) : null));
      } catch (e) {
        const busyServer = e.status === 503 || e.status === 429;
        if (!member || !busyServer || tries >= MAX_CHECK_RETRIES) throw e;
        status.textContent = "Checking…";
        await new Promise((r) => setTimeout(r, retryDelayMs(e)));
        if (!ctx.live()) return null;
      }
    }
  }

  /** The accusation's result: the count, and no goal-by-goal list. */
  function renderCount(card, out) {
    card.replaceChildren(
      h("div", { class: "goals-head" }, h("h2", {}, "Goals"), h("span", { class: "count" }, `${out.right} of ${out.of}`)),
      h("p", { class: "count-only" }, accusationText(out)),
    );
    card.hidden = false;
  }

  // ---- a member's lesson follows the event (each status poll) ----
  const solved = h("p", { class: "table-solved", role: "status", hidden: true }, icon("check", 16), "Your table has solved this.");
  const isDone = (lessons) => !!(lessons.find((x) => x.key === key) || {}).done;
  if (member) solved.hidden = !isDone(ch.lessons);
  let refreshing = false;
  let stripKey = JSON.stringify(ch.lessons);
  /** Re-reads the lesson: a teammate's pass, the hint opening, a lock. */
  async function refreshMember() {
    if (refreshing) return;
    refreshing = true;
    try {
      const fresh = await api.lesson(id, key);
      if (!ctx.live()) return;
      // The event moved on and locked it (or a module change): show the card.
      if (fresh.locked) return window.dispatchEvent(new HashChangeEvent("hashchange"));
      if (fresh.hint) drawMemberHint(fresh.hint);
      const k = JSON.stringify(fresh.chapter.lessons);
      if (k !== stripKey) {
        stripKey = k;
        ch.lessons = fresh.chapter.lessons;
        strip.replaceWith((strip = chapterStrip(ch, key)));
        solved.hidden = !isDone(ch.lessons);
      }
    } catch {
      // Keep what is shown; the next poll tries again.
    } finally {
      refreshing = false;
    }
  }
  if (member) {
    ctx.onEventStatus((st, err, changed) => {
      if (err || !st || !st.event) return;
      // Paused: keep what isn't saved. Resumed: save what was kept.
      if (changed && st.event.state === "paused") wa.pause();
      if (changed && st.event.state === "running") wa.resume();
      refreshMember();
    });
  }

  async function runRun() {
    if (!runBtn || runBtn.disabled) return;
    busy(true);
    status.textContent = "Running…";
    try {
      await wa.beforeCheck();
      const out = await trusted(() => api.run(id, key));
      if (out === UNTRUSTED) {
        status.textContent = NOT_TRUSTED;
        return;
      }
      status.textContent = "";
      renderRun(runOutput, out);
      showWork(runOutput);
    } catch (e) {
      showError(e);
    } finally {
      busy(false);
    }
  }

  async function showAnswer() {
    const ask = hintBtn
      ? "Try the hint first?\n\nPress OK to show the answer anyway, or Cancel to keep trying."
      : "Show the answer?\n\nPress OK to show it, or Cancel to keep trying.";
    if (!confirm(ask)) return;
    busy(true);
    try {
      const sol = await api.solution(id, key);
      answerBox.replaceChildren(
        h("p", { class: "solution-title" }, "Answer (read-only — your work is unchanged)"),
        ...sol.files.flatMap((f) =>
          f.deleted
            ? [h("p", { class: "solution-name" }, h("code", {}, f.name), " (deleted)")]
            : f.binary
              ? [h("p", { class: "solution-name" }, h("code", {}, f.name), " (new, not text)")]
              : [h("p", { class: "solution-name" }, h("code", {}, f.name), f.new ? " (new)" : ""), h("pre", {}, f.content)],
        ),
      );
      answerBox.hidden = false;
      answerBtn.hidden = true;
      revealed = true;
      showWork(answerBox);
    } catch (e) {
      showError(e);
    } finally {
      busy(false);
    }
  }

  async function runReset() {
    // Not while a Use it or Dismiss runs: one boundary at a time (N6).
    if (resetBtn.disabled || (notices && notices.choosing())) return;
    if (!confirm("Reset this lesson to its starting files? Your changes will be lost.")) return;
    busy(true);
    try {
      // A save in flight lands first, and nothing typed before the reset
      // is sent after it.
      if ((await wa.beforeReset()) === false) {
        status.textContent = "The lesson is still busy with another choice: try Reset again in a moment.";
        return;
      }
      try {
        await api.reset(id, key);
      } catch (e) {
        wa.resetFailed();
        throw e;
      }
      await wa.afterReset();
      if (l.goals.length) renderGoals(goals, l.goals, l.stretch, null);
      else goals.hidden = true;
      passBox.hidden = true;
      runOutput.hidden = true;
      answerBox.hidden = true;
      answerBox.replaceChildren();
      revealed = false;
      status.textContent = "Lesson reset.";
    } catch (e) {
      showError(e);
    } finally {
      busy(false);
    }
  }

  async function runPreview() {
    busy(true);
    try {
      const out = await trusted(() => api.previewCheck(id, key));
      if (out === UNTRUSTED) {
        status.textContent = NOT_TRUSTED;
        return;
      }
      renderGoals(previewResult, l.goals, l.stretch, out, out.passed ? "Solution passes" : "Solution fails");
      showWork(previewResult);
    } catch (e) {
      showError(e);
    } finally {
      busy(false);
    }
  }

  const pos = ch.lessons.findIndex((x) => x.key === key);
  const crumbs = h(
    "p",
    { class: "crumbs" },
    h("a", { href: moduleHref(id) }, m.title),
    ` · Chapter ${ch.index}: ${ch.title}`,
    pos >= 0 ? ` · lesson ${pos + 1} of ${ch.lessons.length}` : "",
  );

  // A setup lesson (a tool check, or OS blocks in its body): the "doing it
  // on" control, above the text it changes. The app's OS is the lesson
  // tool's, else /api/me's (the local app only).
  const setupLesson = !!l.tool || content.querySelectorAll("[data-os]").length > 0;
  const osBar =
    setupLesson && ctx.onPrefs
      ? practiceOsBar({
          prefs: () => (ctx.prefs && ctx.prefs()) || {},
          tool: l.tool,
          appOs: (l.tool && l.tool.app_os) || (ctx.me && ctx.me.os) || null,
          roots: [content, hintBox],
          mode: toolMode,
          save: api.savePrefs,
          onPrefs: ctx.onPrefs,
          rebuild: () => ctx.live() && ctx.rerender(),
        })
      : null;

  const left = h(
    "div",
    { class: "lesson-text" },
    h("div", { class: "lesson-meta" }, crumbs, strip),
    titleRow,
    member ? solved : null,
    setupNotice,
    osBar,
    uses,
    content,
    isStory ? helpRow : hintBtn || answerBtn ? h("div", { class: "help-row" }, hintBtn, answerBtn) : null,
    member ? hintMsg : null,
    hintBox,
  );

  if (canRun) wa.panel.append(runOutput);
  const right = h(
    "div",
    { class: "work" },
    notices ? notices.node : null,
    wa.before,
    wa.panel,
    wa.after,
    answerBox,
    // Only check outcomes are announced; navigation is not.
    h("div", { class: "outcome-region", "aria-live": "polite" }, goals, passBox),
    h("div", { class: "outcome-region", "aria-live": "polite" }, previewResult),
    status,
    here ? (actionBar.append(...present([runBtn, checkBtn, previewBtn, h("span", { class: "spacer" }), isStory ? null : resetBtn])), actionBar) : null,
  );
  // The panels are tab panels only while the tabs show (phones); on wider
  // screens both sit side by side and the hidden tabs must not label them.
  const panels = [[left, "lesson"], [right, "work"]];
  for (const [el, k] of panels) el.id = `panel-${k}`;
  const tabRoles = () => {
    for (const [el, k] of panels) {
      if (phone.matches && !stacked) {
        el.setAttribute("role", "tabpanel");
        el.setAttribute("aria-labelledby", `tab-${k}`);
      } else {
        el.removeAttribute("role");
        el.removeAttribute("aria-labelledby");
      }
    }
  };
  tabRoles();
  phone.addEventListener("change", tabRoles);
  ctx.onLeave(() => phone.removeEventListener("change", tabRoles));
  tabButtons.lesson.setAttribute("aria-controls", "panel-lesson");
  tabButtons.work.setAttribute("aria-controls", "panel-work");
  root.append(...(stacked ? [] : [tabBar]), left, right, viewer.dialog, trust.dialog);
  return root;
}
