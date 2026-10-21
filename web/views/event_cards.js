// Printable table cards (#/facilitator/e/<id>/cards, server role,
// facilitator): one A6 card per table with a QR code of its join link, and
// one A5 event card for the projector or the door. Links use the event's
// `card_origin` (the server's public address), not this browser's own
// origin, so cards made on the LAN still work from the tunnel (P14). A
// server with no public address set falls back to this page's own origin,
// and the page says so.
//
// The QR generator (web/vendor/qrcode/qrcode.js, A1) is a classic script
// that sets `window.qrcode`; it is loaded here once, on first use. The code
// is drawn as SVG elements from its module grid; no markup is inserted.

import * as api from "../api.js";
import { h } from "../ui.js";
import { eventHref, isTest, testBadge } from "./facilitator_events.js";

const SVG_NS = "http://www.w3.org/2000/svg";

/** The one place a card's link is made: the event's page, or a table's,
 * at `origin` (scheme, host and port only; any path, query or fragment it
 * carries is dropped). Nothing but the event and team ids goes in. */
export function cardUrl(origin, eventId, teamId) {
  const base = new URL(origin).origin;
  const event = `${base}/#/event/${encodeURIComponent(eventId)}`;
  return teamId === undefined || teamId === null ? event : `${event}/t/${encodeURIComponent(teamId)}`;
}

/** What a page tells the facilitator when the server has no public address. */
export const NO_PUBLIC_ORIGIN = "No public address is set; cards use this page's address.";

/** The origin cards carry: the server's public one, or, when it has none
 * (or it doesn't parse), `pageOrigin`, this page's own. `fallback` says
 * which. */
export function cardOrigin(serverOrigin, pageOrigin) {
  if (serverOrigin) {
    try {
      return { origin: new URL(serverOrigin).origin, fallback: false };
    } catch {
      // Not a URL: use the page's own, below.
    }
  }
  return { origin: new URL(pageOrigin).origin, fallback: true };
}

export const CARD_LINE = "Sign in as yourself. One person types the accusation";

let loading = null;

/** The vendored generator, loaded once. */
function loadQr() {
  if (window.qrcode) return Promise.resolve(window.qrcode);
  if (!loading) {
    loading = new Promise((resolve, reject) => {
      const s = document.createElement("script");
      s.src = "/vendor/qrcode/qrcode.js";
      s.onload = () => (window.qrcode ? resolve(window.qrcode) : reject(new Error("The QR code generator didn't load")));
      s.onerror = () => {
        loading = null;
        s.remove();
        reject(new Error("The QR code generator didn't load"));
      };
      document.head.append(s);
    });
  }
  return loading;
}

/** `text` as a QR code: an SVG with a four-module quiet zone. */
function qrSvg(qrcode, text, label) {
  const qr = qrcode(0, "M");
  qr.addData(text);
  qr.make();
  const n = qr.getModuleCount();
  let d = "";
  for (let r = 0; r < n; r++) for (let c = 0; c < n; c++) if (qr.isDark(r, c)) d += `M${c} ${r}h1v1h-1z`;
  const el = (tag, attrs) => {
    const e = document.createElementNS(SVG_NS, tag);
    for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
    return e;
  };
  const svg = el("svg", { class: "qr", viewBox: `-4 -4 ${n + 8} ${n + 8}`, role: "img", "aria-label": label, "shape-rendering": "crispEdges" });
  svg.append(el("rect", { x: -4, y: -4, width: n + 8, height: n + 8, class: "qr-ground" }), el("path", { d, class: "qr-ink" }));
  return svg;
}

export async function eventCardsView({ id }) {
  const event = await api.eventDetail(id);
  const qrcode = await loadQr();
  // Links are plain ASCII, but a name in a future link shouldn't be mangled.
  if (qrcode.stringToBytesFuncs && qrcode.stringToBytesFuncs["UTF-8"]) qrcode.stringToBytes = qrcode.stringToBytesFuncs["UTF-8"];
  const { origin, fallback } = cardOrigin(event.card_origin, window.location.origin);

  // A test event's cards say so, printed too (Plan 2d.1).
  const badge = () => (isTest(event) ? testBadge() : null);
  const tableCard = (t) => {
    const url = cardUrl(origin, event.id, t.id);
    return h(
      "article",
      { class: "print-card table-print-card" },
      badge(),
      h("p", { class: "card-event" }, event.title),
      h("h2", { class: "card-table" }, t.name),
      qrSvg(qrcode, url, `QR code for ${t.name}`),
      h("p", { class: "card-line" }, CARD_LINE),
      h("p", { class: "card-url" }, url),
    );
  };
  const eventUrl = cardUrl(origin, event.id);
  const eventCard = h(
    "article",
    { class: "print-card event-print-card" },
    badge(),
    h("h2", { class: "card-table" }, event.title),
    qrSvg(qrcode, eventUrl, `QR code for ${event.title}`),
    h("p", { class: "card-line" }, "Scan to join. Sign in as yourself."),
    h("p", { class: "card-url" }, eventUrl),
  );

  return h(
    "section",
    { class: "page facilitator-page cards-page" },
    h("p", { class: "crumbs no-print" }, h("a", { href: "#/facilitator" }, "Events"), " / ", h("a", { href: eventHref(id) }, event.title), " / Cards"),
    h(
      "div",
      { class: "page-head no-print" },
      h("h1", {}, "Table cards"),
      h("button", { type: "button", class: "primary", onclick: () => window.print() }, "Print"),
    ),
    h("p", { class: "meta no-print" }, `One card per table, four to an A4 page, then the event card on its own page. The links use ${origin}.`),
    fallback ? h("p", { class: "meta no-print", role: "note" }, NO_PUBLIC_ORIGIN) : null,
    h("div", { class: "card-sheet" }, ...event.teams.map(tableCard)),
    h("div", { class: "card-sheet event-sheet" }, eventCard),
  );
}
