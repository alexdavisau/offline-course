// "Get the app" page's pure rules (Plan 10 Task 11): the visitor's OS first,
// the unsigned first-launch steps, the headless steps.
import { test } from "node:test";
import assert from "node:assert/strict";
import { orderFiles, firstLaunchSteps, HEADLESS_STEPS, fileLabel, sizeText, versionLine } from "../../web/views/get_app.js";

const nav = (platform, userAgent = "") => ({ platform, userAgent });
const f = (name, os, arch, kind, bytes = 30_000_000) => ({ name, os, arch, kind, bytes, sha256: "ab".repeat(32) });
const FILES = [
  f("t-linux-x86_64.tar.gz", "linux", "x86_64", "tar.gz"),
  f("t-linux-x86_64.deb", "linux", "x86_64", "deb"),
  f("t-linux-x86_64.rpm", "linux", "x86_64", "rpm"),
  f("t-macos-universal.dmg", "macos", "universal", "dmg"),
  f("t-windows-x86_64.zip", "windows", "x86_64", "zip"),
  f("t-windows-x86_64.msi", "windows", "x86_64", "msi"),
  f("t-odd.blob", "other", "", "other"),
];
const names = (xs) => xs.map((x) => x.name);

test("get_app_puts_detected_os_first", () => {
  const win = orderFiles(FILES, nav("Win32", "Windows NT 10.0"));
  assert.deepEqual(names(win.first), ["t-windows-x86_64.msi", "t-windows-x86_64.zip"]);
  assert.equal(win.family, "windows");
  assert.equal(names(win.rest).includes("t-windows-x86_64.msi"), false);
  assert.equal(win.first.length + win.rest.length, FILES.length, "nothing is dropped");
  assert.equal(names(win.rest).at(-1), "t-odd.blob", "unrecognised files go last");

  const mac = orderFiles(FILES, nav("MacIntel", "Macintosh"));
  assert.deepEqual(names(mac.first), ["t-macos-universal.dmg"]);
  assert.equal(mac.family, "macos");

  // Linux: the package manager's file first for a known distribution.
  const lin = orderFiles(FILES, nav("Linux x86_64", "X11; Linux"));
  assert.equal(lin.family, "linux");
  assert.deepEqual(names(lin.first), ["t-linux-x86_64.tar.gz", "t-linux-x86_64.deb", "t-linux-x86_64.rpm"]);
  const apt = orderFiles(FILES, nav("Linux x86_64", "X11; Ubuntu; Linux"), "linux-apt");
  assert.equal(apt.first[0].kind, "deb");
  const dnf = orderFiles(FILES, nav("Linux x86_64", "X11; Linux"), "linux-dnf");
  assert.equal(dnf.first[0].kind, "rpm");
});

test("an empty list stays empty", () => {
  const r = orderFiles([], nav("Win32", "Windows"));
  assert.deepEqual([r.first, r.rest], [[], []]);
});

test("first-launch steps per OS", () => {
  assert.match(firstLaunchSteps("macos").join(" "), /Privacy & Security/);
  const win = firstLaunchSteps("windows").join(" ");
  assert.match(win, /More info/);
  assert.match(win, /Run anyway/);
  // The zip has no shortcut: trainer.exe on its own opens the app (I1).
  assert.match(win, /double-click trainer\.exe/);
  assert.match(win, /Start menu/);
  assert.match(win, /open Trainersaurus from the Start menu/);
  assert.match(firstLaunchSteps("linux").join(" "), /\.\/trainer from the folder/);
});

test("headless steps name the three commands", () => {
  const t = HEADLESS_STEPS.join("\n");
  assert.match(t, /trainer local/);
  assert.match(t, /ssh -L 4747:127\.0\.0\.1:4747 you@host/);
  assert.match(t, /http:\/\/127\.0\.0\.1:4747/);
});

test("labels and sizes read plainly", () => {
  assert.equal(sizeText(30_000_000), "28.6 MB");
  assert.equal(sizeText(900), "900 B");
  assert.match(fileLabel(FILES[1]), /Debian|Ubuntu/);
  assert.match(fileLabel(FILES[3]), /macOS/);
  assert.match(fileLabel(FILES[5]), /installer/i);
});

test("the version line names the app's version, and the server's when they differ", () => {
  assert.equal(versionLine({ version: "0.11.0", app_version: "0.11.0" }), "Version 0.11.0.");
  assert.equal(versionLine({ version: "0.11.0", app_version: "0.10.1" }), "Version 0.10.1. This server runs 0.11.0; the app works with it.");
});
