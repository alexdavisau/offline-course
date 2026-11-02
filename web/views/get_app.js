// Get the app (#/get-app, server role): the packaged local app for the
// visitor's computer first, then the others, how to open an unsigned app
// the first time, the address to paste into pairing, and the steps for a
// machine without a browser (design sections 3.7 and 4).

import * as api from "../api.js";
import { h } from "../ui.js";
import { detectOs, osFamily } from "../practice_os.js";
import { NO_HTTPS } from "./account.js";

const FAMILY_ORDER = ["windows", "macos", "linux"];
const FAMILY_NAMES = { windows: "Windows", macos: "macOS", linux: "Linux", other: "Other" };
// Which kind of file suits a visitor best, per family; Linux by distribution.
const KIND_ORDER = {
  windows: ["msi", "zip"],
  macos: ["dmg"],
  "linux-apt": ["deb", "tar.gz", "rpm"],
  "linux-dnf": ["rpm", "tar.gz", "deb"],
  linux: ["tar.gz", "deb", "rpm"],
};
const KIND_LABELS = {
  msi: "Windows installer (.msi)",
  zip: "Windows archive (.zip)",
  dmg: "macOS disk image (.dmg, Apple silicon and Intel)",
  deb: "Debian, Ubuntu or Mint package (.deb)",
  rpm: "Fedora or RHEL package (.rpm)",
  "tar.gz": "Linux archive (.tar.gz)",
};

/** "28.6 MB". */
export function sizeText(bytes) {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB"];
  let n = bytes / 1024;
  let i = 0;
  while (n >= 1024 && i < units.length - 1) {
    n /= 1024;
    i++;
  }
  return `${n.toFixed(1)} ${units[i]}`;
}

/** What a file is, in words: its kind, and its architecture where that matters. */
export function fileLabel(file) {
  const base = KIND_LABELS[file.kind] || file.name;
  return file.arch && file.arch !== "universal" && file.os === "linux" ? `${base}, ${file.arch}` : base;
}

/**
 * Splits `files` into those for the visitor's computer (`first`, best
 * file first) and the rest (other computers in a fixed order, anything
 * unrecognised last). `os` is one of the practice OS names; it defaults to
 * the one detected from `nav`, and a Linux distribution's name puts its own
 * package first. Nothing is dropped.
 */
export function orderFiles(files, nav, os = detectOs(nav)) {
  const family = osFamily(os);
  const kinds = KIND_ORDER[os] || KIND_ORDER[family] || [];
  const rank = (f) => {
    const fam = FAMILY_ORDER.indexOf(f.os);
    return [fam < 0 ? FAMILY_ORDER.length : fam, Math.max(0, (KIND_ORDER[f.os] || []).indexOf(f.kind))];
  };
  const archRank = (f) => (f.arch === "aarch64" ? 1 : 0);
  const first = files
    .filter((f) => f.os === family)
    .sort((a, b) => kinds.indexOf(a.kind) - kinds.indexOf(b.kind) || archRank(a) - archRank(b));
  const rest = files
    .filter((f) => f.os !== family)
    .sort((a, b) => {
      const [fa, ka] = rank(a);
      const [fb, kb] = rank(b);
      return fa - fb || ka - kb || archRank(a) - archRank(b);
    });
  return { family, first, rest };
}

/** How to open the app the first time: it is not signed (design section 4). */
export function firstLaunchSteps(family) {
  if (family === "macos")
    return [
      "Open the disk image and drag Offline Course to Applications.",
      "The first time, macOS says it can't verify the app. Open System Settings, then Privacy & Security, and choose Open Anyway next to Offline Course.",
      "Open it again and choose Open.",
    ];
  if (family === "windows")
    return [
      "Run the installer, then open Offline Course from the Start menu. Or unzip the archive and double-click trainer.exe: it opens the app in your browser.",
      "The first time, Windows SmartScreen says it protected your PC. Choose More info, then Run anyway.",
    ];
  return [
    "A .deb or .rpm: install it with your package manager, for example sudo apt install ./the-file.deb or sudo dnf install ./the-file.rpm.",
    "A .tar.gz: unpack it, then run ./trainer from the folder it makes. It opens the app in your browser.",
  ];
}

/** For a computer with no browser, reached from another (design section 3.7). */
export const HEADLESS_STEPS = [
  "On the remote machine, run: trainer local",
  "On your laptop, open a tunnel: ssh -L 4747:127.0.0.1:4747 you@host",
  "In your laptop's browser, go to http://127.0.0.1:4747",
];

function fileRow(file, primary) {
  return h(
    "li",
    { class: "get-app-file" },
    h("a", { class: primary ? "button primary" : "button outline", href: `/downloads/${encodeURIComponent(file.name)}`, download: file.name }, `Download ${fileLabel(file)}`),
    h("span", { class: "meta" }, ` ${sizeText(file.bytes)}`),
    h("details", {}, h("summary", { class: "meta" }, "Checksum"), h("code", { class: "get-app-sum" }, file.sha256, "  ", file.name)),
  );
}

// The installers offered may be older than the server (apps release monthly,
// the server deploys any time); say so when they are.
export function versionLine(list) {
  const line = `Version ${list.app_version}.`;
  return list.app_version === list.version ? line : `${line} This server runs ${list.version}; the app works with it.`;
}

export async function getAppView({ prefs = {}, nav = globalThis.navigator } = {}) {
  const root = h("div", { class: "get-app" }, h("h1", {}, "Get the app"));
  let list;
  try {
    list = await api.downloads();
  } catch (e) {
    root.append(h("p", { class: "error", role: "alert" }, e.message));
    return root;
  }
  const { first, rest, family } = orderFiles(list.files, nav, linuxPick(prefs, nav));
  root.append(h("p", { class: "meta" }, "The local app runs on your own computer and keeps working offline. Your progress syncs back here when it can."));
  if (!list.files.length) {
    root.append(h("p", {}, "This server has no downloads yet. Ask your admin to add them."));
  } else {
    root.append(
      h("section", { class: "account-card" }, h("h2", {}, `For your computer (${FAMILY_NAMES[family]})`), first.length ? h("ul", { class: "get-app-files" }, first.map((f) => fileRow(f, true))) : h("p", {}, "There is no download for this computer yet. The others are below.")),
    );
    if (rest.length) root.append(h("section", { class: "account-card" }, h("h2", {}, "Other computers"), h("ul", { class: "get-app-files" }, rest.map((f) => fileRow(f, false)))));
    root.append(h("p", { class: "meta" }, versionLine(list)));
  }
  root.append(
    h("section", { class: "account-card" }, h("h2", {}, "The first time you open it"), h("p", { class: "meta" }, "The app isn't signed yet, so your computer will ask before it runs it."), h("ol", {}, firstLaunchSteps(family).map((s) => h("li", {}, s)))),
    h("section", { class: "account-card" }, h("h2", {}, "Pair it with this server"), h("p", {}, "In the app, open Sync and enter this address and a pairing key. Make the key on ", h("a", { href: "#/account" }, "your account page"), "."), list.origin ? h("p", {}, h("code", { class: "get-app-address" }, list.origin)) : h("p", { class: "meta" }, NO_HTTPS)),
    h("section", { class: "account-card" }, h("h2", {}, "A machine with no browser"), h("ol", {}, HEADLESS_STEPS.map((s) => h("li", {}, s)))),
  );
  return root;
}

// A Linux visitor who has said which distribution they use gets its package first.
function linuxPick(prefs, nav) {
  const os = detectOs(nav);
  const pick = prefs && prefs.practice_os;
  return osFamily(os) === "linux" && typeof pick === "string" && pick.startsWith("linux-") ? pick : os;
}
