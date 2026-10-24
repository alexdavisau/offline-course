// Which links in lesson HTML stay clickable. Pure (no DOM), so it can be tested
// on its own: see tests/js/links.test.mjs.

/**
 * A location hash split into its decoded path segments and its query:
 * `#/manage/insights/c/de%2Fmo?x=1` gives parts `["manage", "insights",
 * "c", "de/mo"]`. The path is split on `/` before decoding, so an encoded
 * `/`, `#` or `?` stays inside its segment.
 */
export function splitHash(hash) {
  const raw = String(hash || "").replace(/^#/, "") || "/";
  const q = raw.indexOf("?");
  const path = q < 0 ? raw : raw.slice(0, q);
  const params = new URLSearchParams(q < 0 ? "" : raw.slice(q + 1));
  const parts = path.split("/").filter(Boolean).map(decodeURIComponent);
  return { parts, params };
}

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
