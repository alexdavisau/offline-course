// The schema reference (#/help/authoring, Plan 2e Task 9; in the ? menu
// for everyone since Phase 18, spec section 8): AUTHORING.md
// as the server renders it, with its contents as a collapsible list on a
// phone and a side column on a tablet, and a Download starter module
// button. The app routes on `#`, so the reference's own `#id` links are
// handled here: they scroll to the heading and never reach the router.
// `?s=` opens at a section, by its id or its number ("2", "14.2").

import * as api from "../api.js";
import { h } from "../ui.js";
import { atLeast } from "../nav.js";

/** The toc entry `s` names: a heading id, or a section number. */
export function findSection(toc, s) {
  if (!s) return null;
  return toc.find((t) => t.id === s) || toc.find((t) => t.title.startsWith(`${s}. `) || t.title.startsWith(`${s} `)) || null;
}

/** What a click on `href` inside the reference does: "scroll" to the
 * heading id it names, "open" outside the app, or "drop". */
export function referenceLink(href) {
  const v = String(href || "");
  if (v.startsWith("#")) return v.length > 1 ? "scroll" : "drop";
  return /^(https?:|mailto:)/i.test(v) ? "open" : "drop";
}

export async function authoringView({ section }, ctx) {
  const doc = await api.helpAuthoring();
  const body = h("article", { class: "lesson-body authoring-body" });
  // The reference is built into the server from docs/AUTHORING.md and
  // rendered as lessons are (raw HTML kept as text, safe link schemes
  // only), so it goes in as markup, as views/lesson.js does for lessons.
  body.innerHTML = doc.html;
  const go = (id) => {
    const el = id && document.getElementById(id);
    if (!el || !body.contains(el)) return;
    el.scrollIntoView({ block: "start" });
    el.setAttribute("tabindex", "-1");
    el.focus({ preventScroll: true });
  };
  body.addEventListener("click", (ev) => {
    const a = ev.target.closest && ev.target.closest("a");
    if (!a || !body.contains(a)) return;
    const href = a.getAttribute("href");
    const what = referenceLink(href);
    if (what === "open") {
      a.target = "_blank";
      a.rel = "noopener noreferrer";
      return;
    }
    ev.preventDefault();
    if (what === "scroll") go(decodeURIComponent(href.slice(1)));
  });

  // A side column on a tablet (always open), folded away on a phone.
  const media = window.matchMedia("(min-width: 700px)");
  let wide = media.matches;
  const toc = h(
    "details",
    { class: "authoring-toc", open: wide },
    h("summary", {}, "Contents"),
    h(
      "ol",
      {},
      ...doc.toc
        .filter((t) => t.level >= 2 && t.level <= 3)
        .map((t) => h("li", { class: `toc-${t.level}` }, h("a", { href: `#${t.id}`, onclick: (ev) => (ev.preventDefault(), go(t.id), !wide && (toc.open = false)) }, t.title))),
    ),
  );
  const onMedia = () => {
    wide = media.matches;
    toc.open = wide;
  };
  media.addEventListener("change", onMedia);
  ctx.onLeave(() => media.removeEventListener("change", onMedia));
  const start = findSection(doc.toc, section);
  // After the page is shown.
  if (start) setTimeout(() => ctx.live() && go(start.id), 0);
  return h(
    "section",
    { class: "page authoring-page" },
    h("div", { class: "page-head" }, h("h1", {}, "Writing a course"), h("a", { class: "button primary", href: api.helpStarterZipUrl, download: "example-course.zip" }, "Download starter module")),
    h("p", { class: "meta" }, ...introLine(ctx.me)),
    h("div", { class: "authoring-layout" }, toc, body),
  );
}

/** The line under the heading: staff import courses themselves; on the
 * server anyone else hands theirs to an admin (section 16). The local app
 * has no admin to hand one to. */
function introLine(me) {
  if (atLeast(me, "facilitator")) return ["The reference every imported course is checked against. Start from the starter module, then import it under Admin, Courses."];
  if (me && me.role === "local") return ["The reference every course is checked against. Start from the starter module."];
  return ["Start from the starter module. To add your course to the library, hand it to an admin: see ", h("a", { href: "#/help/authoring?s=16" }, "section 16"), "."];
}
