// Shared DOM helpers, icons and the small pieces several views draw.
// Strings always become text nodes; nothing here writes markup.

const SVG_NS = "http://www.w3.org/2000/svg";

/** Builds an element. String children become text nodes, never markup. */
export function h(tag, attrs = {}, ...children) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (k === "class") el.className = v;
    else el.setAttribute(k, v === true ? "" : v);
  }
  for (const c of children.flat()) {
    if (c === undefined || c === null || c === false) continue;
    el.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
  return el;
}

function svg(tag, attrs = {}, ...children) {
  const el = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, v);
  el.append(...children);
  return el;
}

// Each icon is drawn in currentColor unless it names a part class, which
// style.css colours from the theme tokens.
const ICONS = {
  // The built-in logo: a rounded tile with a prompt.
  mark: () => [
    svg("rect", { x: 2, y: 2, width: 24, height: 24, rx: 7, class: "mark-tile" }),
    svg("path", {
      d: "M9 10l5 4-5 4M15 18h5",
      class: "mark-prompt",
      fill: "none",
      "stroke-width": 2.4,
      "stroke-linecap": "round",
      "stroke-linejoin": "round",
    }),
  ],
  flame: () => [svg("path", { d: "M8 1c1 3 4 4 4 8a4 4 0 1 1-8 0c0-2 1-3 2-4 0 2 1 3 2 3 0-3-1-5 0-7z", fill: "currentColor" })],
  check: () => [
    svg("path", { d: "M3.5 8.5l3 3 6-7", fill: "none", stroke: "currentColor", "stroke-width": 2, "stroke-linecap": "round", "stroke-linejoin": "round" }),
  ],
  star: () => [svg("path", { d: "M8 1.5l2 4.2 4.6.6-3.4 3.2.9 4.5L8 11.8 3.9 14l.9-4.5L1.4 6.3 6 5.7z", fill: "currentColor" })],
  arrow: () => [
    svg("path", { d: "M3 8h10M9 4l4 4-4 4", fill: "none", stroke: "currentColor", "stroke-width": 2, "stroke-linecap": "round", "stroke-linejoin": "round" }),
  ],
  close: () => [
    svg("path", { d: "M4 4l8 8M12 4l-8 8", fill: "none", stroke: "currentColor", "stroke-width": 2, "stroke-linecap": "round" }),
  ],
  // Quit the local app: a power symbol.
  power: () => [
    svg("path", { d: "M8 2v5.5M4.8 4.2a5 5 0 1 0 6.4 0", fill: "none", stroke: "currentColor", "stroke-width": 1.6, "stroke-linecap": "round", "stroke-linejoin": "round" }),
  ],
  // Sign out: an arrow leaving a door.
  "sign-out": () => [
    svg("path", { d: "M6 2.5H3.5v11H6M10 5l3 3-3 3M13 8H6.5", fill: "none", stroke: "currentColor", "stroke-width": 1.6, "stroke-linecap": "round", "stroke-linejoin": "round" }),
  ],
  // The ? help menu (Phase 18): a question mark.
  help: () => [
    svg("path", { d: "M5.8 6.1a2.3 2.3 0 0 1 4.5.6c0 1.5-2.3 1.9-2.3 3.4", fill: "none", stroke: "currentColor", "stroke-width": 1.6, "stroke-linecap": "round", "stroke-linejoin": "round" }),
    svg("circle", { cx: 8, cy: 12.6, r: 1, fill: "currentColor" }),
  ],
  // A guide in the help menu: an open book.
  book: () => [
    svg("path", { d: "M8 4.2C6.6 3 4.7 2.6 2 2.7v9.6c2.7-.1 4.6.3 6 1.5 1.4-1.2 3.3-1.6 6-1.5V2.7c-2.7-.1-4.6.3-6 1.5zM8 4.2v9.6", fill: "none", stroke: "currentColor", "stroke-width": 1.5, "stroke-linejoin": "round" }),
  ],
  // The account: a head and shoulders.
  user: () => [
    svg("circle", { cx: 8, cy: 5.5, r: 2.8, fill: "none", stroke: "currentColor", "stroke-width": 1.6 }),
    svg("path", { d: "M2.8 14c.6-2.9 2.7-4.4 5.2-4.4s4.6 1.5 5.2 4.4", fill: "none", stroke: "currentColor", "stroke-width": 1.6, "stroke-linecap": "round" }),
  ],
  // Safari's Share and Add to Home Screen, for the install guide (Plan 17).
  share: () => [
    svg("path", { d: "M8 9.5V1.3M5.2 4 8 1.2 10.8 4M5.5 6.2H3.8v8.5h8.4V6.2h-1.7", fill: "none", stroke: "currentColor", "stroke-width": 1.5, "stroke-linecap": "round", "stroke-linejoin": "round" }),
  ],
  "add-square": () => [
    svg("rect", { x: 1.5, y: 1.5, width: 13, height: 13, rx: 3, fill: "none", stroke: "currentColor", "stroke-width": 1.6 }),
    svg("path", { d: "M8 5v6M5 8h6", fill: "none", stroke: "currentColor", "stroke-width": 1.6, "stroke-linecap": "round" }),
  ],
  // A device: the phone app, or the local app on a laptop (Plan 17).
  phone: () => [
    svg("rect", { x: 4, y: 1, width: 8, height: 14, rx: 2, fill: "none", stroke: "currentColor", "stroke-width": 1.6 }),
    svg("path", { d: "M7 12.5h2", fill: "none", stroke: "currentColor", "stroke-width": 1.6, "stroke-linecap": "round" }),
  ],
  laptop: () => [
    svg("rect", { x: 3, y: 3, width: 10, height: 7.5, rx: 1.2, fill: "none", stroke: "currentColor", "stroke-width": 1.5 }),
    svg("path", { d: "M1 13h14", fill: "none", stroke: "currentColor", "stroke-width": 1.7, "stroke-linecap": "round" }),
  ],
  // The phone app (Plan 17 Task 10): a lesson locked on the phone, one
  // that needs signal, and Sync my courses.
  lock: () => [
    svg("rect", { x: 3.5, y: 7, width: 9, height: 7, rx: 1.5, fill: "none", stroke: "currentColor", "stroke-width": 1.5 }),
    svg("path", { d: "M5.5 7V5a2.5 2.5 0 0 1 5 0v2", fill: "none", stroke: "currentColor", "stroke-width": 1.5 }),
  ],
  cloud: () => [
    svg("path", { d: "M4.5 12.5h7a3 3 0 0 0 .4-6A4 4 0 0 0 4.3 7.6a2.5 2.5 0 0 0 .2 4.9z", fill: "none", stroke: "currentColor", "stroke-width": 1.5, "stroke-linejoin": "round" }),
  ],
  sync: () => [
    svg("path", { d: "M13 6.5A5 5 0 0 0 3.6 5M3 9.5A5 5 0 0 0 12.4 11M3.5 2.5V5.2h2.7M12.5 13.5v-2.7H9.8", fill: "none", stroke: "currentColor", "stroke-width": 1.5, "stroke-linecap": "round", "stroke-linejoin": "round" }),
  ],
  circle: () => [svg("circle", { cx: 8, cy: 8, r: 5.5, fill: "none", stroke: "currentColor", "stroke-width": 1.5 })],
  bulb: () => [
    svg("path", { d: "M8 2a4 4 0 0 0-2.5 7.1V11h5V9.1A4 4 0 0 0 8 2zM6 13.5h4", fill: "none", stroke: "currentColor", "stroke-width": 1.5, "stroke-linecap": "round" }),
  ],
  info: () => [
    svg("circle", { cx: 8, cy: 8, r: 6.5, fill: "none", stroke: "currentColor", "stroke-width": 1.6 }),
    svg("path", { d: "M8 5v3.5M8 11h.01", fill: "none", stroke: "currentColor", "stroke-width": 1.8, "stroke-linecap": "round" }),
  ],
  // Goal states (20-unit box): a filled disc with its mark cut in the ground colour.
  "goal-pass": () => [
    svg("circle", { cx: 10, cy: 10, r: 9, class: "goal-disc" }),
    svg("path", { d: "M6 10.5l2.6 2.5L14 7.5", class: "goal-mark", fill: "none", "stroke-width": 2, "stroke-linecap": "round", "stroke-linejoin": "round" }),
  ],
  "goal-fail": () => [
    svg("circle", { cx: 10, cy: 10, r: 9, class: "goal-disc" }),
    svg("path", { d: "M7 7l6 6M13 7l-6 6", class: "goal-mark", fill: "none", "stroke-width": 2, "stroke-linecap": "round" }),
  ],
  "goal-open": () => [svg("circle", { cx: 10, cy: 10, r: 8.2, fill: "none", stroke: "currentColor", "stroke-width": 1.6 })],
};

const BOXES = { mark: 28, "goal-pass": 20, "goal-fail": 20, "goal-open": 20 };

/** An inline SVG icon, hidden from assistive technology (labels go on the parent). */
export function icon(name, size = 16) {
  const box = BOXES[name] || 16;
  return svg(
    "svg",
    { class: `icon icon-${name}`, width: size, height: size, viewBox: `0 0 ${box} ${box}`, "aria-hidden": "true", focusable: "false" },
    ...ICONS[name](),
  );
}

export const enc = encodeURIComponent;
export const lessonHref = (id, key) => `#/l/${enc(id)}/${enc(key)}`;
export const moduleHref = (id) => `#/m/${enc(id)}`;

/** A bar from 0 to `total`. `label` names it for screen readers. */
export function progressBar(done, total, label) {
  const pct = total > 0 ? Math.min(100, Math.max(0, Math.round((done / total) * 100))) : 0;
  const fill = h("span");
  fill.style.width = `${pct}%`;
  return h(
    "div",
    { class: "bar", role: "progressbar", "aria-label": label, "aria-valuemin": 0, "aria-valuemax": total, "aria-valuenow": done },
    fill,
  );
}

export function errorBox(err) {
  return h("p", { class: "error", role: "alert" }, err.message || String(err));
}

/** Marks a chapter-ending project lesson (design §3.7); `xp` adds its reward. */
export function projectBadge(xp) {
  return h("span", { class: "badge project" }, icon("star", 12), xp ? `Project · +${xp} XP` : "Project");
}

/** A number in the viewer's own locale. Only tests pass `opts.locale`. */
export function formatNumber(n, opts = {}) {
  return new Intl.NumberFormat(opts.locale).format(n);
}

/** A time in ms through `Intl.DateTimeFormat` in the viewer's locale and zone. Only
 * tests pass `opts`; a site's own `timeZone` ("UTC", for a date-only value) wins. */
export function formatDate(ms, fields, opts = {}) {
  return new Intl.DateTimeFormat(opts.locale, { ...fields, timeZone: fields.timeZone ?? opts.timeZone }).format(ms);
}

export function streakChip(summary) {
  const n = summary.streak;
  const text = n > 0 ? `${n}-day streak` : "No streak yet";
  return h("span", { class: "chip streak-chip" }, icon("flame"), text);
}

/** The phone header's one chip: streak and XP together (the full chips hide there). */
export function compactChip(summary) {
  const n = summary.streak;
  const streak = h("span", { class: "compact-part", "aria-label": n > 0 ? `${n}-day streak` : "No streak yet" }, icon("flame", 16), String(n));
  const xp = h("span", { class: "compact-part", "aria-label": `Level ${summary.level}, ${formatNumber(summary.xp)} XP` }, formatNumber(summary.xp), h("span", { class: "xp-unit" }, " XP"));
  return h("span", { class: "chip compact-chip" }, streak, xp);
}

export function xpChip(summary) {
  const span = Math.max(1, summary.next_level_at - summary.level_floor);
  const into = Math.max(0, summary.xp - summary.level_floor);
  return h(
    "span",
    { class: "chip xp-chip" },
    h("span", { class: "level-badge", "aria-label": `Level ${summary.level}` }, `L${summary.level}`),
    h(
      "span",
      { class: "xp-stack" },
      h("span", { class: "xp-total" }, `${formatNumber(summary.xp)} XP`),
      progressBar(into, span, `Progress to level ${summary.level + 1}`),
    ),
  );
}

// Tile colours for modules that set no accent: theme tokens, picked by the
// module's place in the library so neighbours differ.
const TILE_TOKENS = ["def", "string", "accent", "xp", "number"];

/** Dark or light text for a module's own `#rrggbb` accent. */
function readsDark(hex) {
  const lin = (i) => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  const l = 0.2126 * lin(1) + 0.7152 * lin(3) + 0.0722 * lin(5);
  return (l + 0.05) / 0.05 >= 1.05 / (l + 0.05);
}

/**
 * The module's icon tile: its glyph (or first two letters) on its accent, or
 * on a theme colour chosen by `index`, its position in the library.
 */
export function moduleTile(m, index, size = "") {
  const fallback = [...(m.title || m.id).replace(/[^\p{L}\p{N}]/gu, "")].slice(0, 2).join("").toLowerCase();
  const tile = h("span", { class: `tile ${size}`, "aria-hidden": "true" }, m.glyph || fallback || "?");
  if (m.accent && /^#[0-9a-fA-F]{6}$/.test(m.accent)) {
    tile.style.background = m.accent;
    tile.classList.add(readsDark(m.accent) ? "ink-dark" : "ink-light");
  } else {
    tile.classList.add(`tile-${TILE_TOKENS[Math.max(0, index) % TILE_TOKENS.length]}`);
  }
  return tile;
}

/** The tag on a module some of whose lessons run only in the local app. */
export function bestOnComputer() {
  return h("span", { class: "tag tag-local" }, "Best on a computer");
}

/** How many of a module's lessons run here, the rest being local-only. */
export function lessonsHere(here, total) {
  return `${here} of ${total} lessons here; the rest in the local app`;
}

/** Complete / In progress / New, from lesson counts. */
export function moduleStatus(done, total) {
  if (total > 0 && done >= total) return { key: "complete", label: "Complete" };
  if (done > 0) return { key: "progress", label: "In progress" };
  return { key: "new", label: "New" };
}

let sheetSeq = 0;

/**
 * A confirm sheet (at the top on a phone, centred on a tablet), as the
 * facilitator console's: `body` is nodes or strings, set as text. Resolves
 * true for the confirm button, false for Cancel or Escape. Cancel has the
 * focus, so a second tap can't confirm.
 */
export function confirmSheet({ title, body = [], button, danger = false }) {
  const id = `confirm-sheet-${++sheetSeq}`;
  const dialog = h("dialog", { class: "sheet confirm-sheet", "aria-labelledby": id });
  return new Promise((resolve) => {
    let answer = false;
    const yes = h("button", { type: "button", class: `${danger ? "danger" : "primary"} confirm-yes`, onclick: () => ((answer = true), dialog.close()) }, button);
    const no = h("button", { type: "button", class: "confirm-no", onclick: () => dialog.close() }, "Cancel");
    dialog.addEventListener("close", () => {
      dialog.remove();
      resolve(answer);
    });
    dialog.append(h("h2", { id }, title), ...body.filter(Boolean).map((b) => (b instanceof Node ? b : h("p", {}, b))), h("div", { class: "confirm-actions" }, yes, no));
    document.body.append(dialog);
    dialog.showModal();
    no.focus();
  });
}

/** A row of section links; `items` are [key, label, href]. */
export function subNav(label, items, current) {
  return h(
    "nav",
    { class: "sub-nav", "aria-label": label },
    ...items.map(([key, text, href]) => h("a", { href, class: key === current ? "active" : null, "aria-current": key === current ? "page" : null }, text)),
  );
}

export const WHEN_FIELDS = { day: "numeric", month: "short", year: "numeric", hour: "numeric", minute: "2-digit" };

/** A Unix time in seconds as the viewer's local date and time. */
export function when(secs, opts = {}) {
  return secs == null ? "never" : formatDate(secs * 1000, WHEN_FIELDS, opts);
}

/**
 * The header's ? menu (Phase 18, spec section 2b): a button named Help and
 * a menu of links, `items` as [text, href]. It opens on a click, Enter or
 * Space, with focus on the first item. Escape or choosing an item closes it
 * and puts focus back on the button; a press anywhere outside closes it.
 */
export function helpMenu({ items = [["Authoring", "#/help/authoring"]] } = {}) {
  const button = h("button", { type: "button", title: "Help", "aria-label": "Help", "aria-haspopup": "menu", "aria-expanded": "false" }, icon("help", 20));
  const links = items.map(([text, href]) => h("a", { role: "menuitem", href, onclick: () => close(true) }, icon("book"), text));
  const list = h("ul", { class: "help-pop", role: "menu" }, ...links.map((a) => h("li", { role: "none" }, a)));
  list.hidden = true;
  const wrap = h("div", { class: "help-menu" }, button, list);
  const outside = (ev) => {
    if (!wrap.contains(ev.target)) close(false);
  };
  function open() {
    button.setAttribute("aria-expanded", "true");
    list.hidden = false;
    document.addEventListener("pointerdown", outside, true);
    if (links[0]) links[0].focus();
  }
  function close(refocus) {
    button.setAttribute("aria-expanded", "false");
    list.hidden = true;
    document.removeEventListener("pointerdown", outside, true);
    if (refocus) button.focus();
  }
  const isOpen = () => button.getAttribute("aria-expanded") === "true";
  button.addEventListener("click", () => (isOpen() ? close(false) : open()));
  button.addEventListener("keydown", (ev) => {
    if (ev.key !== "Enter" && ev.key !== " ") return;
    // Handled here, so the button's own click doesn't toggle it shut again.
    ev.preventDefault();
    open();
  });
  wrap.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape" && isOpen()) close(true);
  });
  return wrap;
}

/** The course management screens' section links (Plan 2e). */
export function manageNav(current) {
  return subNav(
    "Course management",
    [
      ["courses", "Courses", "#/manage"],
      ["updates", "Updates", "#/manage/updates"],
      ["sources", "Sources", "#/manage/sources"],
      ["groups", "Groups", "#/manage/groups"],
      ["authoring", "Authoring", "#/manage/authoring"],
      ["insights", "Insights", "#/manage/insights"],
    ],
    current,
  );
}

/**
 * One change in flight at a time, for buttons that send one (Update,
 * Update all, Activate). `run(buttons, fn)` disables `buttons` while `fn`
 * runs and puts each back as it was; a call while one is in flight does
 * nothing and resolves null, so a double tap sends once.
 */
export function flightLock() {
  let busy = false;
  return {
    get busy() {
      return busy;
    },
    async run(buttons, fn) {
      if (busy) return null;
      busy = true;
      const was = buttons.map((b) => b.disabled);
      for (const b of buttons) b.disabled = true;
      try {
        return await fn();
      } finally {
        busy = false;
        buttons.forEach((b, i) => (b.disabled = was[i]));
      }
    },
  };
}
