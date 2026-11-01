// The OS the learner practises on (design sections 3.4 and 3.5): it picks
// a setup lesson's OS blocks and whether its tool check runs directly or
// reads pasted output. Pure functions. The choice is kept with the
// preferences (`practice_os`, `other_computer`); the control that sets it
// is `practiceOsControl` in views/account.js.

/** The OS names a lesson's blocks may use, as the server renders them. */
export const OS_NAMES = ["windows", "macos", "linux-apt", "linux-dnf", "linux-pacman", "linux-other"];

/** What the control calls each OS name. */
export const OS_LABELS = {
  windows: "Windows",
  macos: "macOS",
  "linux-apt": "Linux: Ubuntu, Debian or Mint",
  "linux-dnf": "Linux: Fedora",
  "linux-pacman": "Linux: Arch",
  "linux-other": "Linux: another distribution",
};

const FAMILY_LABELS = { windows: "Windows", macos: "macOS", linux: "Linux" };

/**
 * The OS this browser runs on. A browser can't tell Linux distributions
 * apart, so any Linux (or a platform it can't read) is `linux-other`.
 */
export function detectOs(nav) {
  if (!nav) return "linux-other";
  const hint = (nav.userAgentData && nav.userAgentData.platform) || "";
  const text = `${hint} ${nav.platform || ""} ${nav.userAgent || ""}`;
  if (/windows|win32|win64/i.test(text)) return "windows";
  // iPhones and iPads read "like Mac OS X": they practise nowhere locally,
  // and a Mac's blocks are the nearest fit.
  if (/mac|iphone|ipad/i.test(text)) return "macos";
  return "linux-other";
}

/**
 * The OS the learner practises on: their choice in `prefs.practice_os`
 * when it is one of OS_NAMES, otherwise the one detected from `nav`.
 */
export function practiceOs(prefs, nav) {
  const chosen = prefs && prefs.practice_os;
  return OS_NAMES.includes(chosen) ? chosen : detectOs(nav);
}

/** `windows`, `macos` or `linux`: the Linux variants are one OS to the app. */
export const osFamily = (os) => (String(os).startsWith("linux") ? "linux" : os);

/**
 * How a tool check runs (design section 3.4): directly only in the local
 * app, practising on the app's own OS with "different computer" unticked;
 * from pasted output everywhere else.
 */
export function checkMode({ isLocalApp, sameOsAsApp, differentComputer } = {}) {
  return isLocalApp && sameOsAsApp && !differentComputer ? "direct" : "pasted";
}

/**
 * The OS detected from `nav`, as "Detect automatically" names it: a browser
 * can't tell the Linux distributions apart, so any Linux is just "Linux".
 */
export function detectedLabel(nav) {
  return FAMILY_LABELS[osFamily(detectOs(nav))];
}

/** The app's OS family (`/api/me`'s or a lesson tool's `app_os`) by name; null for none. */
export const appOsLabel = (family) => FAMILY_LABELS[family] || null;

/**
 * How the lesson JSON's `tool` ({direct_ok, app_os}) runs for a learner
 * practising on `os`: the same OS means the app's own OS family, which
 * the server sends, never the browser's, so a Mac browser on a Linux
 * app (an SSH tunnel) pastes.
 */
export function toolCheckMode(tool, os, prefs = {}) {
  return checkMode({
    isLocalApp: !!(tool && tool.direct_ok),
    sameOsAsApp: !!(tool && tool.app_os) && osFamily(os) === tool.app_os,
    differentComputer: !!prefs && prefs.other_computer === true,
  });
}

/**
 * Shows the lesson's block for `os` and hides the others. A Linux variant
 * with no block of its own shows `linux-other`; with no block either way
 * only the unmarked text shows. Returns the name shown, or null.
 */
export function showOsBlocks(root, os) {
  const blocks = Array.from(root.querySelectorAll("[data-os]"));
  const names = blocks.map((b) => b.getAttribute("data-os"));
  let pick = names.includes(os) ? os : null;
  if (!pick && osFamily(os) === "linux" && names.includes("linux-other")) pick = "linux-other";
  for (const b of blocks) b.hidden = b.getAttribute("data-os") !== pick;
  return pick;
}

/**
 * A tool check's command as the learner types it: the words joined by
 * spaces, a word holding a space or a character a shell treats specially
 * in single quotes (`sh -c 'uname -sr'`). This is POSIX quoting; PowerShell
 * reads single quotes the same way except in a word holding an apostrophe,
 * which it escapes differently. Matches `command_text` in src/check/tool.rs.
 */
export function commandText(argv) {
  return (argv || [])
    .map((w) => (/^[A-Za-z0-9_%+=:./-]+$/.test(w) ? w : `'${String(w).replace(/'/g, "'\\''")}'`))
    .join(" ");
}

/**
 * What the learner types for a tool check when practising on `os`: the
 * lesson's `display` for that OS family where it has one (`py --version`
 * on Windows), otherwise `command` as written (commandText).
 */
export function toolCommandText(tool, os) {
  const shown = tool && tool.display && tool.display[osFamily(os)];
  return typeof shown === "string" && shown.trim() ? shown : commandText(tool && tool.command);
}
