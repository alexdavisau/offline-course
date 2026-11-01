// The practice OS and the tool check's mode (Plan 10 Task 7, design
// sections 3.4 and 3.5). Task 8 adds storing and the settings control.
import { test } from "node:test";
import assert from "node:assert/strict";
import { detectOs, practiceOs, checkMode, osFamily, toolCheckMode, OS_NAMES, OS_LABELS, detectedLabel, appOsLabel, commandText, toolCommandText } from "../../web/practice_os.js";

const nav = (platform, userAgent = "", uaPlatform) => ({ platform, userAgent, userAgentData: uaPlatform ? { platform: uaPlatform } : undefined });

test("detectOs reads the browser's platform", () => {
  assert.equal(detectOs(nav("Win32", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)")), "windows");
  assert.equal(detectOs(nav("MacIntel", "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_5)")), "macos");
  assert.equal(detectOs(nav("Linux x86_64", "Mozilla/5.0 (X11; Linux x86_64)")), "linux-other");
  assert.equal(detectOs(nav("", "Mozilla/5.0 (X11; Ubuntu; Linux x86_64; rv:130.0) Gecko/20100101 Firefox/130.0")), "linux-other");
  // Client hints win where the browser has them.
  assert.equal(detectOs(nav("", "", "Windows")), "windows");
  assert.equal(detectOs(nav("", "", "macOS")), "macos");
  assert.equal(detectOs(nav("", "", "Linux")), "linux-other");
  // Nothing to go on: no guess is a Linux one.
  assert.equal(detectOs(undefined), "linux-other");
  assert.equal(detectOs({}), "linux-other");
});

test("practiceOs prefers the learner's choice, else detects", () => {
  const mac = nav("MacIntel", "Macintosh");
  assert.equal(practiceOs({}, mac), "macos");
  assert.equal(practiceOs(undefined, mac), "macos");
  assert.equal(practiceOs({ practice_os: "windows" }, mac), "windows");
  assert.equal(practiceOs({ practice_os: "linux-pacman" }, mac), "linux-pacman");
  // A value the app doesn't know is ignored.
  assert.equal(practiceOs({ practice_os: "beos" }, mac), "macos");
});

test("osFamily groups the Linux variants", () => {
  assert.equal(osFamily("linux-apt"), "linux");
  assert.equal(osFamily("linux-other"), "linux");
  assert.equal(osFamily("windows"), "windows");
  assert.equal(osFamily("macos"), "macos");
});

test("checkMode follows the design's table", () => {
  // Local app, same OS, not ticked: direct.
  assert.equal(checkMode({ isLocalApp: true, sameOsAsApp: true, differentComputer: false }), "direct");
  // Local app, a different OS chosen or the box ticked: pasted.
  assert.equal(checkMode({ isLocalApp: true, sameOsAsApp: false, differentComputer: false }), "pasted");
  assert.equal(checkMode({ isLocalApp: true, sameOsAsApp: true, differentComputer: true }), "pasted");
  // Server or phone: pasted, whatever else.
  assert.equal(checkMode({ isLocalApp: false, sameOsAsApp: true, differentComputer: false }), "pasted");
  assert.equal(checkMode({}), "pasted");
});

test("toolCheckMode compares with the app's OS, not the browser's", () => {
  const linuxApp = { direct_ok: true, app_os: "linux" };
  // A Mac browser on a Linux app (an SSH tunnel): the Mac's OS is detected.
  assert.equal(toolCheckMode(linuxApp, practiceOs({}, nav("MacIntel", "Macintosh")), {}), "pasted");
  // Practising on the app's own Linux, any variant: direct.
  assert.equal(toolCheckMode(linuxApp, "linux-other", {}), "direct");
  assert.equal(toolCheckMode(linuxApp, "linux-dnf", {}), "direct");
  assert.equal(toolCheckMode(linuxApp, "linux-dnf", { other_computer: true }), "pasted");
  assert.equal(toolCheckMode({ direct_ok: true, app_os: "macos" }, "macos", {}), "direct");
  assert.equal(toolCheckMode({ direct_ok: true, app_os: "windows" }, "macos"), "pasted");
  // The server: no direct run and no app OS.
  assert.equal(toolCheckMode({ direct_ok: false, app_os: null }, "linux-other", {}), "pasted");
  assert.equal(toolCheckMode(undefined, "macos", {}), "pasted");
});

// ---------- Task 8: the stored setting ----------

test("checkMode: the six rows of the design's table", () => {
  // [where the course runs, practice machine, "different computer" ticked] -> check
  const rows = [
    [true, true, false, "direct"],
    [true, false, false, "pasted"],
    [true, true, true, "pasted"],
    [true, false, true, "pasted"],
    [false, true, false, "pasted"],
    [false, false, true, "pasted"],
  ];
  for (const [isLocalApp, sameOsAsApp, differentComputer, want] of rows) {
    assert.equal(checkMode({ isLocalApp, sameOsAsApp, differentComputer }), want, JSON.stringify({ isLocalApp, sameOsAsApp, differentComputer }));
  }
});

test("toolCheckMode reads the stored other_computer key", () => {
  const app = { direct_ok: true, app_os: "macos" };
  assert.equal(toolCheckMode(app, "macos", { other_computer: true }), "pasted");
  assert.equal(toolCheckMode(app, "macos", { other_computer: false }), "direct");
  assert.equal(toolCheckMode(app, "macos", {}), "direct");
});

test("every OS name has a label, and the detected one reads plainly", () => {
  for (const os of OS_NAMES) assert.ok(OS_LABELS[os], os);
  assert.equal(detectedLabel(nav("MacIntel", "Macintosh")), "macOS");
  assert.equal(detectedLabel(nav("Win32", "Windows NT")), "Windows");
  assert.equal(detectedLabel(nav("Linux x86_64", "X11; Linux")), "Linux");
  assert.equal(appOsLabel("linux"), "Linux");
  assert.equal(appOsLabel("macos"), "macOS");
  assert.equal(appOsLabel(null), null);
});

test("commandText shows a tool's command as the learner types it", () => {
  assert.equal(commandText(["nvim", "--version"]), "nvim --version");
  // A word with a space stays one word: copied as shown, it runs as checked.
  assert.equal(commandText(["sh", "-c", "uname -sr"]), "sh -c 'uname -sr'");
  assert.equal(commandText(["echo", "$0"]), "echo '$0'");
  assert.equal(commandText(["echo", "it's"]), "echo 'it'\\''s'");
  assert.equal(commandText(["printf", ""]), "printf ''");
  assert.equal(commandText(undefined), "");
  // `,` and `@` mean something to PowerShell, so they are quoted too.
  assert.equal(commandText(["echo", "a,b"]), "echo 'a,b'");
  assert.equal(commandText(["echo", "@x"]), "echo '@x'");
});

test("toolCommandText takes the lesson's display for the practice OS family", () => {
  const py = { command: ["python3", "--version"], display: { windows: "py --version" } };
  assert.equal(toolCommandText(py, "windows"), "py --version");
  assert.equal(toolCommandText(py, "macos"), "python3 --version");
  assert.equal(toolCommandText(py, "linux-dnf"), "python3 --version");
  // A Linux display covers every Linux name.
  const lx = { command: ["x"], display: { linux: "x-linux" } };
  assert.equal(toolCommandText(lx, "linux-pacman"), "x-linux");
  assert.equal(toolCommandText(lx, "linux-other"), "x-linux");
  // No display (an older server's lesson JSON) or an empty one: the command.
  assert.equal(toolCommandText({ command: ["sh", "-c", "uname -sr"] }, "windows"), "sh -c 'uname -sr'");
  assert.equal(toolCommandText({ command: ["a"], display: { windows: " " } }, "windows"), "a");
});
