// A tiny TOML reader for the two shapes the tester needs: lesson front matter
// and `answers.toml`. Top-level `key = value` only; values are strings, string
// arrays (may span lines, comments allowed) or anything else (kept as raw text).
// Mirrors what the trainer accepts for these files, not the whole of TOML.

const ESC = { b: "\b", t: "\t", n: "\n", f: "\f", r: "\r", '"': '"', "\\": "\\" };

// Reads one string literal at `i`; returns [value, indexAfter].
function readString(s, i) {
  const q = s[i];
  const triple = s.startsWith(q.repeat(3), i);
  const open = triple ? 3 : 1;
  let j = i + open;
  if (triple && s[j] === "\r") j++;
  if (triple && s[j] === "\n") j++; // a newline right after the opener is dropped
  let out = "";
  while (j < s.length) {
    const c = s[j];
    if (s.startsWith(q.repeat(open), j)) {
      // a triple-quoted string may end with up to two extra quotes
      if (triple) while (s[j + 3] === q) { out += q; j++; }
      return [out, j + open];
    }
    if (!triple && c === "\n") break;
    if (q === '"' && c === "\\") {
      const n = s[j + 1];
      if (n in ESC) { out += ESC[n]; j += 2; continue; }
      if (n === "u" || n === "U") {
        const len = n === "u" ? 4 : 8;
        const hex = s.slice(j + 2, j + 2 + len);
        if (!new RegExp(`^[0-9a-fA-F]{${len}}$`).test(hex)) throw new Error("bad unicode escape");
        out += String.fromCodePoint(parseInt(hex, 16));
        j += 2 + len;
        continue;
      }
      if (triple && /\s/.test(n)) { // line-ending backslash trims the whitespace after it
        j++;
        while (/\s/.test(s[j] ?? "")) j++;
        continue;
      }
      throw new Error(`bad escape \\${n ?? ""}`);
    }
    out += c;
    j++;
  }
  throw new Error("unterminated string");
}

// Skips spaces, newlines and `#` comments.
function skipWs(s, i) {
  for (;;) {
    while (i < s.length && /\s/.test(s[i])) i++;
    if (s[i] !== "#") return i;
    while (i < s.length && s[i] !== "\n") i++;
  }
}

function readArray(s, i) {
  const list = [];
  i = skipWs(s, i + 1);
  while (s[i] !== "]") {
    if (s[i] !== '"' && s[i] !== "'") throw new Error("arrays hold strings only");
    const [v, next] = readString(s, i);
    list.push(v);
    i = skipWs(s, next);
    if (s[i] === ",") i = skipWs(s, i + 1);
    else if (s[i] !== "]") throw new Error("expected , or ] in the array");
  }
  return [list, i + 1];
}

// Top-level keys up to the first `[table]` header, as {key: string | string[] | raw}.
export function parseTopLevel(text) {
  const out = {};
  let i = 0;
  for (;;) {
    i = skipWs(text, i);
    if (i >= text.length || text[i] === "[") return out;
    const m = /^([A-Za-z0-9_-]+)[ \t]*=[ \t]*/.exec(text.slice(i));
    if (!m) throw new Error(`expected key = value near "${text.slice(i, i + 20).split("\n")[0]}"`);
    i += m[0].length;
    const c = text[i];
    if (c === '"' || c === "'") {
      [out[m[1]], i] = readString(text, i);
    } else if (c === "[") {
      [out[m[1]], i] = readArray(text, i);
    } else {
      const end = text.indexOf("\n", i);
      const stop = end < 0 ? text.length : end;
      out[m[1]] = text.slice(i, stop).replace(/\s+#.*$/, "").trim();
      i = stop;
    }
  }
}

// `answers = ["…", …]` -> string[]; throws Error("bad answers.toml: <why>").
export function parseAnswersToml(text) {
  let top;
  try {
    top = parseTopLevel(text);
  } catch (e) {
    throw new Error(`bad answers.toml: ${e.message}`);
  }
  const keys = Object.keys(top);
  if (!Array.isArray(top.answers)) throw new Error("bad answers.toml: write `answers = [\"…\", \"…\"]`, one string per box");
  if (keys.length > 1) throw new Error(`bad answers.toml: unknown key \`${keys.find((k) => k !== "answers")}\``);
  return top.answers;
}
