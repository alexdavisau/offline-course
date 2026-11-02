// A course's completion certificate (Certificates_Design sections 4 and
// 5): "<name> has <phrase> <title>" with the date, the lessons passed,
// the issuer and the learner's avatar, laid out for A4 landscape. Download
// PDF opens the browser's print dialog, whose "Save as PDF" makes the
// file; the print CSS (style.css, "certificate") hides the app around it
// and keeps the sheet cream whatever the theme's mode. A course not yet
// complete says what is left. Everything comes from /api/certificate/{id}.

import * as api from "../api.js";
import { h, icon, moduleHref, progressBar, formatNumber } from "../ui.js";
import { avatarImg, DEFAULT_AVATAR } from "../avatars.js";

const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/** Where a course's certificate is. */
export function certificateHref(id) {
  return `#/certificate/${encodeURIComponent(id)}`;
}

/** "2026-11-03" as "3 November 2026"; anything else as it is. */
export function longDate(iso) {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso || "");
  if (!m) return iso || "";
  const month = MONTHS[Number(m[2]) - 1];
  return month ? `${Number(m[3])} ${month} ${m[1]}` : iso;
}

/** The day a certificate `c` was earned, as "3 November 2026": from its
 * `completed_at` (unix seconds) in this device's local time, so the
 * daylight saving of that date applies, not today's; from `completed_on`
 * when a server sends only that. */
export function certificateDate(c) {
  if (Number.isFinite(c.completed_at)) {
    const d = new Date(c.completed_at * 1000);
    return `${d.getDate()} ${MONTHS[d.getMonth()]} ${d.getFullYear()}`;
  }
  return longDate(c.completed_on);
}

const lessonsPassed = (n) => `${formatNumber(n)} ${n === 1 ? "lesson" : "lessons"} passed`;

/** The certificate itself: the sheet that prints. */
export function certificateSheet(c) {
  return h(
    "article",
    { class: "certificate-sheet", "aria-label": `Certificate: ${c.name} has ${c.phrase} ${c.title}` },
    h("div", { class: "cert-art" }, avatarImg(c.avatar || DEFAULT_AVATAR, { size: 240, cls: "cert-avatar" })),
    h(
      "div",
      { class: "cert-text" },
      h("p", { class: "cert-kicker" }, "Certificate"),
      h("p", { class: "cert-name" }, c.name),
      h("p", { class: "cert-phrase" }, `has ${c.phrase}`),
      h("p", { class: "cert-title" }, c.title),
      h("p", { class: "cert-meta" }, h("span", {}, certificateDate(c)), h("span", { "aria-hidden": "true" }, " · "), h("span", {}, lessonsPassed(c.lessons))),
      h("p", { class: "cert-issuer" }, `Issued by ${c.issuer}`),
    ),
  );
}

/** The page for `id` from the API's answer `c`, in either state.
 * `print` opens the print dialog (window.print in the browser). */
export function certificatePage(id, c, print = () => window.print()) {
  const crumbs = h("p", { class: "crumbs" }, h("a", { href: "#/" }, "Library"), " › ", h("a", { href: moduleHref(id) }, c.title || id), " › ", "Certificate");
  if (!c.complete) {
    const remaining = Array.isArray(c.remaining) ? c.remaining : [];
    return h(
      "section",
      { class: "page certificate-page" },
      crumbs,
      h("h1", {}, "Finish the course to get its certificate"),
      h(
        "div",
        { class: "card cert-progress" },
        h("p", {}, `You've done ${formatNumber(c.done)} of ${formatNumber(c.total)} lessons.`),
        progressBar(c.done, c.total, `${c.title || id}: ${c.done} of ${c.total} lessons done`),
        remaining.length ? h("h2", {}, "Still to pass") : null,
        remaining.length ? h("ul", { class: "cert-remaining" }, remaining.map((t) => h("li", {}, t))) : null,
      ),
      h("p", {}, h("a", { class: "button", href: moduleHref(id) }, "Back to the course")),
    );
  }
  return h(
    "section",
    { class: "page certificate-page" },
    crumbs,
    h(
      "div",
      { class: "cert-actions" },
      h("button", { type: "button", class: "primary cert-download", onclick: () => print() }, "Download PDF"),
      h("span", { class: "muted" }, "Choose ", h("b", {}, "Save as PDF"), " in the print window."),
    ),
    certificateSheet(c),
  );
}

/** The course page's banner on a course whose certificate is earned:
 * "You've completed this course" and a Certificate link. */
export function certificateBanner(id, cert) {
  if (!cert) return null;
  return h(
    "div",
    { class: "card cert-banner" },
    icon("star", 20),
    h("span", { class: "cert-banner-text" }, `You've ${cert.phrase} this course`),
    h("a", { class: "button", href: certificateHref(id) }, "Certificate"),
  );
}

export async function certificateView({ id }) {
  const c = await api.certificate(id, -new Date().getTimezoneOffset());
  return certificatePage(id, c);
}
