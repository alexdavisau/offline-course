// report.html (design §7): a static page per run, no server needed. Problems
// first, then run-limit waits, the comparison, and inline SVG trend charts.
// Dates are UTC epoch ms; a small inline script shows them in the viewer's
// own locale and zone (no fixed locale or time zone anywhere).
import path from "node:path";
import { NEEDED } from "./compare.mjs";

const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const n1 = (x) => (x === null || x === undefined ? "" : String(Math.round(x * 10) / 10));
// A moment: ISO UTC text as the no-script fallback, replaced on load.
const when = (ms) => (ms ? `<time data-ms="${Number(ms)}">${esc(new Date(ms).toISOString())}</time>` : "");
const whenSvg = (ms) => `<tspan data-ms="${Number(ms)}">${esc(new Date(ms).toISOString())}</tspan>`;
const where = (x) => [x.course, x.lesson, x.step].filter(Boolean).map(esc).join(" / ");

function link(file, label, dir) {
  if (!file) return "";
  const rel = path.isAbsolute(file) ? (dir ? path.relative(dir, file) : path.basename(file)) : file;
  // A link is a URL path: / between parts on every OS, never Windows's \.
  return `<a href="${esc(encodeURI(rel.split(path.sep).join("/")))}">${label}</a>`;
}

function problemsSection(s, dir) {
  const ps = s.problems ?? [];
  if (!ps.length) return `<section id="problems"><h2>Problems</h2><p class="ok">None.</p></section>`;
  const rows = ps.map((p) => `<tr><td>${esc(p.pass)}</td><td>${esc(p.kind)}</td><td>${where(p)}</td><td class="detail">${esc(p.detail)}</td><td>${p.seed ?? ""}</td><td>${link(p.screenshot, "screenshot", dir)} ${link(p.trace, "trace", dir)}</td></tr>`).join("");
  return `<section id="problems"><h2>Problems (${ps.length})</h2><table><tr><th>Pass</th><th>Kind</th><th>Where</th><th>Detail</th><th>Seed</th><th>Files</th></tr>${rows}</table></section>`;
}

// Accepts {pass: {waits, seconds, byCourse}} or one bare {waits, seconds, byCourse}.
function throttleSection(s) {
  const t = s.throttle;
  if (!t) return "";
  const passes = typeof t.waits === "number" ? { all: t } : t;
  const lines = Object.entries(passes).filter(([, v]) => v && v.waits > 0).map(([pass, v]) => {
    const by = Object.entries(v.byCourse ?? {}).map(([c, x]) => `${esc(c)} ${n1(x.seconds)} s`).join(", ");
    return `<li>${pass === "all" ? "" : `<b>${esc(pass)}</b>: `}waited ${n1(v.seconds)} s for the run limit (${v.waits} ${v.waits === 1 ? "check" : "checks"} turned away)${by ? `<br><small>${by}</small>` : ""}</li>`;
  });
  if (!lines.length) return `<section id="throttle"><h2>Run limit</h2><p>No waits for the run limit.</p></section>`;
  return `<section id="throttle"><h2>Run limit</h2><p>These waits are not in the step times below.</p><ul>${lines.join("")}</ul></section>`;
}

function itemRows(items) {
  return items.map((i) => `<tr><td>${esc(i.level)}</td><td>${where(i)}</td><td>${n1(i.base)}</td><td>${n1(i.now)}</td><td>${i.pct === null || i.pct === undefined ? "" : `${i.pct > 0 ? "+" : ""}${i.pct} %`}</td></tr>`).join("");
}

function comparisonSection(s, c) {
  if (s.history_error) return `<section id="comparison"><h2>Comparison</h2><p class="bad">Not compared: ${esc(s.history_error)}. This run isn't in the history.</p></section>`;
  if (s.mode !== "full") return `<section id="comparison"><h2>Comparison</h2><p>A ${esc(s.mode)} run isn't compared or added to the history.</p></section>`;
  if (!c) return "";
  if (c.building) return `<section id="comparison"><h2>Comparison</h2><p>Baseline building (${c.baseline} of ${NEEDED}). No slower or faster claims until ${NEEDED} earlier full runs exist on this machine.</p></section>`;
  const table = (title, items, cols) => items.length
    ? `<h3>${title} (${items.length})</h3><table><tr><th>Level</th><th>Where</th>${cols}</tr>${itemRows(items)}</table>` : `<h3>${title}</h3><p>None.</p>`;
  const clicks = c.clickChanges.length
    ? `<h3>Click changes (${c.clickChanges.length})</h3><table><tr><th>Level</th><th>Where</th><th>Was</th><th>Now</th></tr>${c.clickChanges.map((i) => `<tr><td>${esc(i.level)}</td><td>${where(i)}</td><td>${n1(i.base)}</td><td>${n1(i.now)}</td></tr>`).join("")}</table>`
    : "<h3>Click changes</h3><p>None.</p>";
  const nc = c.notComparable?.length
    ? `<h3>Not comparable (${c.notComparable.length})</h3><p>These lessons or courses had a different set of steps from the baseline (a step failed or is new), so no faster or slower claim is made.</p><ul>${c.notComparable.map((i) => `<li>${i.level}: ${where(i)}</li>`).join("")}</ul>` : "";
  const cols = "<th>Median of last 5 (ms)</th><th>Now (ms)</th><th>Change</th>";
  return `<section id="comparison"><h2>Comparison</h2><p>Against the median of the last ${c.baseline} full runs on this machine. Slower or faster means over 20 % and at least 100 ms.</p>${table("Slower", c.regressions, cols)}${table("Faster", c.speedups, cols)}${clicks}${nc}</section>`;
}

// One small line chart: points are {ended_ms, ms}, left to right oldest to newest.
function chart(title, points) {
  const W = 360, H = 110, L = 44, B = 18, T = 8, R = 8;
  const max = Math.max(...points.map((p) => p.ms), 1);
  const x = (i) => (points.length === 1 ? L + (W - L - R) / 2 : L + (i * (W - L - R)) / (points.length - 1));
  const y = (v) => T + (H - T - B) * (1 - v / max);
  const path_ = points.map((p, i) => `${i ? "L" : "M"}${x(i).toFixed(1)},${y(p.ms).toFixed(1)}`).join("");
  const dots = points.map((p, i) => `<circle cx="${x(i).toFixed(1)}" cy="${y(p.ms).toFixed(1)}" r="2.5"><title>${esc(p.run_id ?? "")}: ${n1(p.ms)} ms</title></circle>`).join("");
  return `<figure><figcaption>${title}</figcaption><svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${title}">
<line x1="${L}" y1="${T}" x2="${L}" y2="${H - B}" class="axis"/><line x1="${L}" y1="${H - B}" x2="${W - R}" y2="${H - B}" class="axis"/>
<text x="${L - 4}" y="${T + 8}" text-anchor="end">${n1(max)}</text><text x="${L - 4}" y="${H - B}" text-anchor="end">0</text>
<text x="${L}" y="${H - 4}">${whenSvg(points[0].ended_ms)}</text><text x="${W - R}" y="${H - 4}" text-anchor="end">${whenSvg(points[points.length - 1].ended_ms)}</text>
<path d="${path_}" class="line"/>${dots}</svg></figure>`;
}

function trendSection(t) {
  if (!t || (!t.courses?.length && !t.lessons?.length)) return `<section id="trends"><h2>Trends</h2><p>No history yet.</p></section>`;
  const cs = t.courses.map((c) => chart(`${esc(c.course)} (ms)`, c.points)).join("");
  const ls = t.lessons.map((l) => chart(`${esc(l.course)} / ${esc(l.lesson)} (ms)`, l.points)).join("");
  return `<section id="trends"><h2>Trends</h2><h3>Course totals</h3><div class="grid">${cs}</div><h3>Ten slowest lessons</h3><div class="grid">${ls}</div></section>`;
}

function coursesSection(s) {
  const cs = s.courses ?? [];
  if (!cs.length) return "";
  const rows = cs.map((c) => {
    const np = (c.not_played ?? []).map((n) => `${esc(n.lesson)}: ${esc(n.reason)}`).join("<br>");
    return `<tr><td>${esc(c.id)}</td><td>${c.played ?? ""}</td><td>${c.clicks ?? ""}</td><td>${n1(c.ms)}</td><td>${np}</td></tr>`;
  }).join("");
  return `<section id="courses"><h2>Courses</h2><table><tr><th>Course</th><th>Played</th><th>Clicks</th><th>Time (ms)</th><th>Not played</th></tr>${rows}</table></section>`;
}

const SCRIPT = `for (const t of document.querySelectorAll("[data-ms]")) { const d = new Date(Number(t.dataset.ms)); if (!isNaN(d)) t.textContent = d.toLocaleString(); }`;
const STYLE = `body{font:14px/1.45 system-ui,sans-serif;margin:1.5rem auto;max-width:1100px;padding:0 1rem;color:#1a1a1a;background:#fff}
table{border-collapse:collapse;width:100%;margin:.5rem 0}th,td{border:1px solid #ccc;padding:.25rem .5rem;text-align:left;vertical-align:top}th{background:#f2f2f2}
.detail{font-family:ui-monospace,monospace;font-size:12px;word-break:break-word}.ok{color:#0a6b2d}.bad{color:#a40000}
.grid{display:flex;flex-wrap:wrap;gap:.75rem}figure{margin:0}figcaption{font-size:12px}svg{width:360px;height:110px;font-size:9px}
.axis{stroke:#999}.line{fill:none;stroke:#1f5fbf;stroke-width:1.5}circle{fill:#1f5fbf}
@media (prefers-color-scheme:dark){body{color:#e8e8e8;background:#181818}th{background:#262626}th,td{border-color:#444}.ok{color:#5fd38a}.bad{color:#ff7b7b}.axis{stroke:#777}text{fill:#ccc}.line{stroke:#6ea8ff}circle{fill:#6ea8ff}}`;

/** The run's page. `opts.dir` is the run folder, so problem files link relative to it. */
export function renderReport(summary, comparison, trend, opts = {}) {
  const s = summary;
  const bad = s.status !== "ok";
  const secs = s.started_ms && s.ended_ms ? ` (${Math.round((s.ended_ms - s.started_ms) / 1000)} s)` : "";
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Course tester ${esc(s.run_id)}</title><style>${STYLE}</style></head><body>
<h1>Course tester</h1>
<p><b class="${bad ? "bad" : "ok"}">${esc(s.status)}</b> &middot; ${esc(s.mode)} run <code>${esc(s.run_id)}</code> on ${esc(s.machine)} at <code>${esc(s.commit)}</code>${s.seed !== undefined && s.seed !== null ? `, seed ${esc(s.seed)}` : ""}<br>Started ${when(s.started_ms)}, ended ${when(s.ended_ms)}${secs}</p>
${problemsSection(s, opts.dir)}
${throttleSection(s)}
${comparisonSection(s, comparison)}
${trendSection(trend)}
${coursesSection(s)}
<script>${SCRIPT}</script></body></html>
`;
}
