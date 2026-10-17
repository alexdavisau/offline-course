// Which links in lesson HTML stay clickable. Pure (no DOM), so it can be tested
// on its own: see tests/js/links.test.mjs.

/**
 * What to do with one lesson link: "keep" (a web or mail link, opened with
 * rel=noopener) or "drop" (the href is removed and the text stays).
 *
 * Only links that name their scheme are kept, so relative links (`notes.html`,
 * `../x`, `//host/x`) are dropped too: they would point into the app itself.
 * `#…` links are dropped as well. The app routes on the hash (`#/l/…`), so
 * `href="#totals"` would open a "Page not found" route, and lesson HTML has no
 * element ids to scroll to (headings get none and raw HTML is shown as text).
 */
export function linkAction(href, base) {
  if (href.startsWith("#")) return "drop";
  if (!/^[a-z][a-z0-9+.-]*:/i.test(href.trim())) return "drop";
  let url;
  try {
    url = new URL(href, base);
  } catch {
    return "drop";
  }
  return ["http:", "https:", "mailto:"].includes(url.protocol) ? "keep" : "drop";
}
