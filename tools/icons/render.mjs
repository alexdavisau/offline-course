// Renders the app's home-screen icons (PWA design section 3.1) from Terry's
// art, docs/brand/avatars/terry-terry.svg, into web/icons/:
//
//   icon-180.png           Apple touch icon (iOS rounds the corners itself)
//   icon-192.png           manifest icon, "any"
//   icon-512.png           manifest icon, "any"
//   icon-maskable-512.png  manifest icon, "maskable": Terry's tile inside the
//                          centre 80% safe zone, on the theme's ground colour
//
// Run: node tools/icons/render.mjs
//
// The brief asked for Playwright from tools/tester/node_modules, but no
// Playwright browser is installed on the build machine and installing one
// needs Alex's go. Terry's art is a handful of flat shapes (rects, circles,
// ellipses, straight and curved paths, round-capped strokes, one clip), so
// this draws them itself, 4x4 supersampled, and writes opaque RGB PNGs with
// node's own zlib: no browser, no package.
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const SOURCE = path.join(ROOT, "docs/brand/avatars/terry-terry.svg");
const OUT = path.join(ROOT, "web/icons");
const SS = 4; // subsamples per pixel side
// The maskable icon's ground: the studio theme's, as in the approved mockup.
// An icon is a fixed file, so it can't follow a theme chosen later.
const MASKABLE_GROUND = "#F6F5F1";
// Terry's tile side as a share of the maskable icon. Its rounded corners sit
// 0.643 of the side from the centre, so 0.6 keeps the whole tile inside the
// safe zone (a circle 80% of the icon across).
const MASKABLE_TILE = 0.6;

// ---------- reading the SVG ----------

const num = (s) => Number.parseFloat(s);

function attrsOf(text) {
  const out = {};
  for (const m of text.matchAll(/([\w:-]+)="([^"]*)"/g)) out[m[1]] = m[2];
  return out;
}

/** The drawable shapes in document order, each with `clipped` when it sits
 * inside a `<g clip-path>`, and the clip rectangle. */
function parse(svg) {
  const vb = attrsOf(svg.match(/<svg\b[^>]*>/)[0]).viewBox.split(/\s+/).map(num);
  const shapes = [];
  let clip = null;
  let inClipPath = false;
  const groups = []; // clip flag per open <g>
  const body = svg.replace(/<!--[\s\S]*?-->/g, "");
  for (const m of body.matchAll(/<(\/?)([\w]+)([^>]*?)(\/?)>/g)) {
    const [, close, tag, rest, selfClose] = m;
    if (tag === "clipPath") {
      inClipPath = !close && !selfClose;
      continue;
    }
    if (tag === "g") {
      if (close) groups.pop();
      else if (!selfClose) groups.push("clip-path" in attrsOf(rest));
      continue;
    }
    if (close || !["rect", "circle", "ellipse", "path"].includes(tag)) continue;
    const a = attrsOf(rest);
    if (inClipPath) {
      clip = { tag, a };
      continue;
    }
    shapes.push({ tag, a, clipped: groups.includes(true) });
  }
  return { vb, shapes, clip };
}

// ---------- geometry: every shape becomes closed polygons ----------

function arc(cx, cy, rx, ry, from, to, n, pts) {
  for (let i = 0; i <= n; i++) {
    const t = from + ((to - from) * i) / n;
    pts.push([cx + rx * Math.cos(t), cy + ry * Math.sin(t)]);
  }
}

function rectPolys(a, square) {
  const x = num(a.x || 0), y = num(a.y || 0), w = num(a.width), h = num(a.height);
  const r = square ? 0 : Math.min(num(a.rx || a.ry || 0), w / 2, h / 2);
  if (r <= 0) return [[[x, y], [x + w, y], [x + w, y + h], [x, y + h]]];
  const pts = [];
  const q = Math.PI / 2;
  arc(x + w - r, y + r, r, r, -q, 0, 12, pts);
  arc(x + w - r, y + h - r, r, r, 0, q, 12, pts);
  arc(x + r, y + h - r, r, r, q, 2 * q, 12, pts);
  arc(x + r, y + r, r, r, 2 * q, 3 * q, 12, pts);
  return [pts];
}

function ellipsePoly(cx, cy, rx, ry) {
  const pts = [];
  arc(cx, cy, rx, ry, 0, 2 * Math.PI, 160, pts);
  return pts;
}

/** A path's subpaths as point lists, curves flattened; `closed` per subpath. */
function pathPoints(d) {
  const toks = d.match(/[MmLlHhVvQqCcZz]|-?(?:\d+\.?\d*|\.\d+)(?:e-?\d+)?/g);
  const subs = [];
  let cur = null;
  let x = 0, y = 0, sx = 0, sy = 0;
  let i = 0;
  let cmd = null;
  const n = () => num(toks[i++]);
  const STEPS = 24;
  while (i < toks.length) {
    if (/[A-Za-z]/.test(toks[i])) cmd = toks[i++];
    const rel = cmd === cmd.toLowerCase();
    const ox = rel ? x : 0, oy = rel ? y : 0;
    switch (cmd.toUpperCase()) {
      case "M":
        x = ox + n(); y = oy + n();
        sx = x; sy = y;
        cur = { pts: [[x, y]], closed: false };
        subs.push(cur);
        cmd = rel ? "l" : "L"; // further pairs are line-tos
        break;
      case "L":
        x = ox + n(); y = oy + n();
        cur.pts.push([x, y]);
        break;
      case "H":
        x = ox + n();
        cur.pts.push([x, y]);
        break;
      case "V":
        y = oy + n();
        cur.pts.push([x, y]);
        break;
      case "Q": {
        const x1 = ox + n(), y1 = oy + n(), x2 = ox + n(), y2 = oy + n();
        for (let s = 1; s <= STEPS; s++) {
          const t = s / STEPS, u = 1 - t;
          cur.pts.push([u * u * x + 2 * u * t * x1 + t * t * x2, u * u * y + 2 * u * t * y1 + t * t * y2]);
        }
        x = x2; y = y2;
        break;
      }
      case "C": {
        const x1 = ox + n(), y1 = oy + n(), x2 = ox + n(), y2 = oy + n(), x3 = ox + n(), y3 = oy + n();
        for (let s = 1; s <= STEPS; s++) {
          const t = s / STEPS, u = 1 - t;
          cur.pts.push([
            u * u * u * x + 3 * u * u * t * x1 + 3 * u * t * t * x2 + t * t * t * x3,
            u * u * u * y + 3 * u * u * t * y1 + 3 * u * t * t * y2 + t * t * t * y3,
          ]);
        }
        x = x3; y = y3;
        break;
      }
      case "Z":
        cur.closed = true;
        x = sx; y = sy;
        // A new subpath starts here if more commands follow without an M.
        cur = { pts: [[x, y]], closed: false };
        subs.push(cur);
        break;
      default:
        throw new Error(`path command ${cmd} is not supported`);
    }
  }
  return subs.filter((s) => s.pts.length > 1);
}

/** A round-capped, round-joined stroke as pieces to union: a quad per
 * segment and a disc per point. */
function strokePolys(subs, width) {
  const r = width / 2;
  const out = [];
  for (const { pts, closed } of subs) {
    const p = closed ? [...pts, pts[0]] : pts;
    for (let k = 0; k + 1 < p.length; k++) {
      const [x0, y0] = p[k], [x1, y1] = p[k + 1];
      const len = Math.hypot(x1 - x0, y1 - y0) || 1;
      const nx = (-(y1 - y0) / len) * r, ny = ((x1 - x0) / len) * r;
      out.push([[x0 + nx, y0 + ny], [x1 + nx, y1 + ny], [x1 - nx, y1 - ny], [x0 - nx, y0 - ny]]);
    }
    for (const [px, py] of p) out.push(ellipsePoly(px, py, r, r));
  }
  return out;
}

/** The fill and stroke polygons of one shape (`square`: rects lose their
 * rounded corners, for the full-bleed icons). */
function geometry({ tag, a }, square) {
  let fill = [];
  let subs = null;
  if (tag === "rect") fill = rectPolys(a, square);
  else if (tag === "circle") fill = [ellipsePoly(num(a.cx), num(a.cy), num(a.r), num(a.r))];
  else if (tag === "ellipse") fill = [ellipsePoly(num(a.cx), num(a.cy), num(a.rx), num(a.ry))];
  else if (tag === "path") {
    subs = pathPoints(a.d);
    fill = subs.map((s) => s.pts);
  }
  const stroke = a.stroke && a.stroke !== "none" ? strokePolys(subs || fill.map((pts) => ({ pts, closed: true })), num(a["stroke-width"] || 1)) : [];
  return { fill: a.fill === "none" ? [] : fill, stroke };
}

// ---------- rasterising ----------

/** Fills `polys` (non-zero winding, each as its own shape when `union`)
 * into a subsample mask of side `n`, coordinates mapped by `map`. */
function fillMask(polys, n, map, mask = new Uint8Array(n * n), union = false) {
  const groups = union ? polys.map((p) => [p]) : [polys];
  for (const group of groups) {
    const edges = [];
    for (const poly of group) {
      const pts = poly.map(map);
      for (let k = 0; k < pts.length; k++) {
        const [x0, y0] = pts[k], [x1, y1] = pts[(k + 1) % pts.length];
        if (y0 !== y1) edges.push(y0 < y1 ? [x0, y0, x1, y1, 1] : [x1, y1, x0, y0, -1]);
      }
    }
    if (!edges.length) continue;
    const top = Math.max(0, Math.floor(Math.min(...edges.map((e) => e[1]))));
    const bottom = Math.min(n - 1, Math.ceil(Math.max(...edges.map((e) => e[3]))));
    for (let row = top; row <= bottom; row++) {
      const yc = row + 0.5;
      const xs = [];
      for (const [x0, y0, x1, y1, dir] of edges) {
        if (yc >= y0 && yc < y1) xs.push([x0 + ((yc - y0) * (x1 - x0)) / (y1 - y0), dir]);
      }
      xs.sort((p, q) => p[0] - q[0]);
      let wind = 0;
      for (let k = 0; k + 1 < xs.length; k++) {
        wind += xs[k][1];
        if (wind === 0) continue;
        const from = Math.max(0, Math.ceil(xs[k][0] - 0.5));
        const to = Math.min(n - 1, Math.floor(xs[k + 1][0] - 0.5));
        for (let c = from; c <= to; c++) mask[row * n + c] = 1;
      }
    }
  }
  return mask;
}

const rgb = (hex) => {
  let h = hex.replace("#", "");
  if (h.length === 3) h = [...h].map((c) => c + c).join("");
  return [0, 2, 4].map((k) => Number.parseInt(h.slice(k, k + 2), 16));
};

/** Draws `mask` (side size*SS) in `colour` at `alpha` over `px`. */
function paint(px, size, mask, colour, alpha) {
  const n = size * SS;
  const [r, g, b] = rgb(colour);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let cover = 0;
      for (let sy = 0; sy < SS; sy++) {
        const base = (y * SS + sy) * n + x * SS;
        for (let sx = 0; sx < SS; sx++) cover += mask[base + sx];
      }
      if (!cover) continue;
      const a = (cover / (SS * SS)) * alpha;
      const i = (y * size + x) * 3;
      px[i] += (r - px[i]) * a;
      px[i + 1] += (g - px[i + 1]) * a;
      px[i + 2] += (b - px[i + 2]) * a;
    }
  }
}

/** Terry on a `size` square. `tile` is the share of the side his tile takes
 * (1: full bleed, square corners); `ground` fills around it. */
function render(svg, size, { tile = 1, ground = null } = {}) {
  const { vb, shapes, clip } = parse(svg);
  const [vx, vy, vw] = vb;
  const n = size * SS;
  const side = n * tile;
  const off = (n - side) / 2;
  const scale = side / vw;
  const map = ([x, y]) => [off + (x - vx) * scale, off + (y - vy) * scale];
  const square = tile === 1;
  const px = new Float64Array(size * size * 3);
  if (ground) {
    const [r, g, b] = rgb(ground);
    for (let i = 0; i < size * size; i++) px.set([r, g, b], i * 3);
  }
  const clipMask = clip ? fillMask(geometry(clip, square).fill, n, map) : null;
  for (const s of shapes) {
    const { fill, stroke } = geometry(s, square);
    const alpha = num(s.a.opacity ?? 1);
    for (const [polys, colour, union] of [[fill, s.a.fill, false], [stroke, s.a.stroke, true]]) {
      if (!polys.length || !colour || colour === "none") continue;
      const mask = fillMask(polys, n, map, undefined, union);
      if (s.clipped && clipMask) for (let i = 0; i < mask.length; i++) mask[i] &= clipMask[i];
      paint(px, size, mask, colour, alpha);
    }
  }
  return px;
}

// ---------- PNG ----------

const CRC = new Uint32Array(256).map((_, k) => {
  let c = k;
  for (let j = 0; j < 8; j++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});
function crc32(buf) {
  let c = 0xffffffff;
  for (const b of buf) c = CRC[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(td));
  return Buffer.concat([len, td, crc]);
}
/** An opaque 8-bit RGB PNG of `px` (a `size` square). */
export function png(px, size) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr.set([8, 2, 0, 0, 0], 8);
  const raw = Buffer.alloc(size * (size * 3 + 1));
  for (let y = 0; y < size; y++) {
    raw[y * (size * 3 + 1)] = 0; // filter: none
    for (let x = 0; x < size * 3; x++) raw[y * (size * 3 + 1) + 1 + x] = Math.round(Math.min(255, Math.max(0, px[y * size * 3 + x])));
  }
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk("IHDR", ihdr), chunk("IDAT", zlib.deflateSync(raw, { level: 9 })), chunk("IEND", Buffer.alloc(0))]);
}

const ICONS = [
  ["icon-180.png", 180, {}],
  ["icon-192.png", 192, {}],
  ["icon-512.png", 512, {}],
  ["icon-maskable-512.png", 512, { tile: MASKABLE_TILE, ground: MASKABLE_GROUND }],
];

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const svg = fs.readFileSync(SOURCE, "utf8");
  fs.mkdirSync(OUT, { recursive: true });
  for (const [name, size, opts] of ICONS) {
    fs.writeFileSync(path.join(OUT, name), png(render(svg, size, opts), size));
    console.log(`wrote web/icons/${name} (${size}x${size})`);
  }
}
