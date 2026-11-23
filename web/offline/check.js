// The on-phone checker (PWA design section 3.2): a port of the server's
// `answer`, `answers`, `choice` and answer-only `criteria` checks
// (src/check/answer.rs, choice.rs, mod.rs), held equal to them by the parity
// fixture tests/js/fixtures/offline_parity.json. Change both together.

const WS = "\\p{White_Space}";
const TRIM = new RegExp(`^${WS}+|${WS}+$`, "gu");
const SPLIT_WS = new RegExp(`${WS}+`, "u");
const ALPHA = /^\p{Alphabetic}$/u;

/// Rust's `str::trim`: Unicode White_Space at both ends (not U+FEFF, which
/// JavaScript's own trim takes, and U+0085, which it leaves).
function trim(s) {
  return s.replace(TRIM, "");
}

function isAlphabetic(c) {
  return ALPHA.test(c);
}

const QUOTES = [
  ['"', '"'],
  ["'", "'"],
  ["`", "`"],
  ["“", "”"],
  ["‘", "’"],
];

/// `loosen` in answer.rs: trailing `.`, `!`, `?` and one pair of wrapping
/// quotes removed.
function loosen(a) {
  const strip = (s) => trim(s.replace(/[.!?]+$/u, ""));
  const s = strip(a);
  for (const [open, close] of QUOTES) {
    if (s.startsWith(open) && s.slice(open.length).endsWith(close)) {
      return strip(s.slice(open.length, s.length - close.length));
    }
  }
  return s;
}

// --- regex: Rust's `regex` crate in JavaScript, for the subset that
// `offline_regex_ok` allows (src/offline/tier.rs). Compiled with the `u`
// flag, and each Unicode-aware Rust class spelled out.

/// Rust's Unicode `\w`, as the inside of a bracket class.
const WORD = "\\p{Alphabetic}\\p{M}\\p{Nd}\\p{Pc}\\p{Join_Control}";
const AT_WORD = `[${WORD}]`;
const BOUNDARY = `(?:(?<=${AT_WORD})(?!${AT_WORD})|(?<!${AT_WORD})(?=${AT_WORD}))`;
const NOT_BOUNDARY = `(?:(?<=${AT_WORD})(?=${AT_WORD})|(?<!${AT_WORD})(?!${AT_WORD}))`;

/// A class escape's meaning inside a bracket class: `{pos}` to splice in,
/// or `{neg}` for a class it must not be (only `\W`, a union).
function classEscape(c) {
  switch (c) {
    case "d":
      return { pos: "\\p{Nd}" };
    case "D":
      return { pos: "\\P{Nd}" };
    case "w":
      return { pos: WORD };
    case "W":
      return { neg: WORD };
    case "s":
      return { pos: "\\p{White_Space}" };
    case "S":
      return { pos: "\\P{White_Space}" };
    default:
      return null;
  }
}

/// The bracket class starting at `cs[start]` (`[`) as JavaScript, and the
/// index of its `]`.
function translateClass(cs, start) {
  let i = start + 1;
  const negated = cs[i] === "^";
  if (negated) i++;
  let pos = "";
  const negs = [];
  for (; cs[i] !== "]"; i++) {
    if (i >= cs.length) throw new SyntaxError("unclosed class");
    if (cs[i] === "\\") {
      i++;
      const e = classEscape(cs[i]);
      if (e && e.neg) negs.push(e.neg);
      else pos += e ? e.pos : `\\${cs[i]}`;
    } else {
      // Escaped, so it can't be read as negation once parts are moved.
      pos += cs[i] === "^" ? "\\^" : cs[i];
    }
  }
  let js;
  if (negs.length === 0) {
    js = `[${negated ? "^" : ""}${pos}]`;
  } else if (!negated) {
    // Any of the listed parts, or outside any `\W`'s word class.
    const alts = negs.map((n) => `[^${n}]`);
    if (pos) alts.unshift(`[${pos}]`);
    js = `(?:${alts.join("|")})`;
  } else {
    // None of the listed parts, and inside every `\W`'s word class.
    js = `(?:${negs.map((n) => `(?=[${n}])`).join("")}[^${pos}])`;
  }
  return [js, i];
}

/// The author's pattern as a JavaScript source and flags.
function translate(pattern) {
  let flags = "u";
  let body = pattern;
  if (body.startsWith("(?i)")) {
    flags = "iu";
    body = body.slice(4);
  }
  const cs = Array.from(body);
  let out = "";
  for (let i = 0; i < cs.length; i++) {
    const c = cs[i];
    if (c === "\\") {
      i++;
      const e = cs[i];
      const ce = classEscape(e);
      if (ce && ce.neg) out += `[^${ce.neg}]`;
      else if (ce) out += ce.pos === WORD ? AT_WORD : ce.pos;
      else if (e === "b") out += BOUNDARY;
      else if (e === "B") out += NOT_BOUNDARY;
      else out += `\\${e}`;
    } else if (c === "[") {
      const [js, end] = translateClass(cs, i);
      out += js;
      i = end;
    } else if (c === ".") {
      out += "[^\\n]";
    } else {
      out += c;
    }
  }
  return { source: out, flags };
}

/// `answer_pattern` in answer.rs: the author's pattern, then any trailing
/// sentence punctuation, matched in full.
function answerRegex(expected) {
  const { source, flags } = translate(expected);
  return new RegExp(`^(?:${source})[.!?]*$`, flags);
}

// --- number answers: `number_answer` in answer.rs.

const HEDGES = ["about", "around", "roughly", "approximately", "exactly", "only", "just"];
const JOINERS = ["and", "or", "half", "quarter"];
const ONES = [
  "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
  "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen",
  "nineteen",
];
const TENS = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
const F64 = /^[+-]?(?:inf|infinity|nan|(?:[0-9]+\.?[0-9]*|\.[0-9]+)(?:e[+-]?[0-9]+)?)$/i;

/// Rust's `str::parse::<f64>`, or null.
function parseF64(s) {
  if (!F64.test(s)) return null;
  const neg = s.startsWith("-");
  const body = s.replace(/^[+-]/, "").toLowerCase();
  if (body === "nan") return NaN;
  if (body === "inf" || body === "infinity") return neg ? -Infinity : Infinity;
  return Number(s);
}

function finite(s) {
  const x = parseF64(s);
  return x !== null && Number.isFinite(x) ? x : null;
}

function numberAnswer(a) {
  let tokens = joinSymbols(
    a
      .split(SPLIT_WS)
      .filter((t) => t !== "")
      .map((t) => t.toLowerCase()),
  );
  if (tokens.length > 1 && HEDGES.includes(tokens[0])) tokens = tokens.slice(1);
  for (let k = tokens.length; k >= 1; k--) {
    const num = tokens.slice(0, k);
    if (!trailingOk(tokens.slice(k))) continue;
    if (k === 1) {
      const x = numeral(num[0]);
      if (x !== null) return x;
    }
    const w = numberWords(num);
    if (w !== null) return w;
  }
  return null;
}

function joinSymbols(tokens) {
  const out = [];
  let dollar = false;
  for (let t of tokens) {
    if (t === "%" && !dollar && out.length > 0) {
      out[out.length - 1] += "%";
      continue;
    }
    if (dollar) t = `$${t}`;
    dollar = t === "$";
    if (!dollar) out.push(t);
  }
  if (dollar) out.push("$");
  return out;
}

function withoutThousands(t) {
  const sign = t.startsWith("-") ? "-" : "";
  const body = sign ? t.slice(1) : t;
  const dot = body.indexOf(".");
  const whole = dot < 0 ? body : body.slice(0, dot);
  const frac = dot < 0 ? null : body.slice(dot + 1);
  const digits = (p) => /^[0-9]*$/.test(p);
  const groups = whole.split(",");
  const ok =
    groups.length > 1 &&
    groups[0].length >= 1 &&
    groups[0].length <= 3 &&
    groups.every(digits) &&
    groups.slice(1).every((g) => g.length === 3) &&
    (frac === null || (frac !== "" && digits(frac)));
  if (!ok) return null;
  return `${sign}${groups.join("")}${frac === null ? "" : `.${frac}`}`;
}

function numeral(t) {
  let bare = t.startsWith("$") ? t.slice(1) : t;
  if (bare.endsWith("%")) bare = bare.slice(0, -1);
  let x = finite(bare);
  if (x !== null) return x;
  const n = withoutThousands(bare);
  if (n !== null) {
    x = finite(n);
    if (x !== null) return x;
  }
  const cs = Array.from(t);
  const split = cs.findIndex(isAlphabetic);
  if (split < 0) return null;
  const digits = cs.slice(0, split).join("");
  const unit = cs.slice(split);
  const unitOk = unit.every(isAlphabetic) && !isNumberPart(unit.join(""));
  return unitOk && /^[0-9-]/.test(digits) ? finite(digits) : null;
}

function isNumberPart(w) {
  return JOINERS.includes(w) || numberWords([w]) !== null;
}

function trailingOk(rest) {
  if (rest[0] === "of") {
    const after = rest[1] === "the" ? 2 : 1;
    const total = rest[after];
    if (total !== undefined && (numeral(total) !== null || numberWords([total]) !== null)) {
      rest = rest.slice(after + 1);
    }
  }
  return (
    rest.length <= 3 &&
    rest.every((w) =>
      w
        .split("-")
        .every((p) => p !== "" && Array.from(p).every(isAlphabetic) && !isNumberPart(p)),
    )
  );
}

function numberWords(tokens) {
  const words = [];
  for (const t of tokens) {
    for (const w of t.split("-")) {
      if (w === "") return null;
      words.push(w);
    }
  }
  let i = 0;
  const below100 = () => {
    if (i >= words.length) return null;
    const first = words[i];
    const small = ONES.indexOf(first);
    if (small >= 0) {
      i++;
      return small;
    }
    const tens = TENS.indexOf(first);
    if (tens < 0) return null;
    i++;
    const u = i < words.length ? ONES.indexOf(words[i]) : -1;
    if (u >= 1 && u <= 9) {
      i++;
      return 20 + 10 * tens + u;
    }
    return 20 + 10 * tens;
  };
  let v = below100();
  if (v === null) return null;
  if (words[i] === "hundred") {
    if (v === 0 || v > 9) return null;
    v *= 100;
    i++;
    const hadAnd = words[i] === "and";
    if (hadAnd) i++;
    if (i < words.length && words[i] !== "thousand") {
      const rest = below100();
      if (rest === null || rest === 0) return null;
      v += rest;
    } else if (hadAnd) {
      return null;
    }
  } else if (words[i] === "thousand") {
    if (v !== 1) return null;
    v = 1000;
    i++;
  }
  return i === words.length ? v : null;
}

// --- outcomes, shaped as the check route's body.

function fromFailures(failures) {
  return { passed: failures.length === 0, failures, criteria: null, unhinted: null };
}

function open() {
  return { passed: false, failures: [], criteria: null, unhinted: null };
}

/// A wrong answer's message, with the hint text kept apart as `unhinted`.
function wrong(msg, hint) {
  if (hint == null) return fromFailures([msg]);
  return { ...fromFailures([`${msg} — ${hint}`]), unhinted: [msg] };
}

/// `check_answer` in answer.rs.
function checkAnswer(expected, mode, hint, answer) {
  const a = trim(answer ?? "");
  if (a === "") return fromFailures(["type an answer first"]);
  let ok;
  switch (mode) {
    case "exact":
      ok = a === expected;
      break;
    case "case_insensitive":
      ok = loosen(a).toLowerCase() === loosen(trim(expected)).toLowerCase();
      break;
    case "regex": {
      let re;
      try {
        re = answerRegex(expected);
      } catch (e) {
        return fromFailures([`this lesson's check has an invalid pattern: ${e.message}`]);
      }
      ok = re.test(a) || re.test(loosen(a));
      break;
    }
    case "number": {
      const x = numberAnswer(loosen(a));
      const y = parseF64(trim(expected));
      ok = x !== null && y !== null && Math.abs(x - y) <= 1e-9;
      break;
    }
    default:
      return fromFailures([`this lesson's check has an unknown match mode: ${mode}`]);
  }
  if (ok) return fromFailures([]);
  return wrong(`you answered "${a}", which isn't right`, hint);
}

function goal(name, optional, outcome) {
  return {
    name,
    passed: outcome.passed,
    failures: outcome.failures,
    optional,
    unhinted: outcome.unhinted,
  };
}

/// `goals_outcome` in check/mod.rs. Each goal's `unhinted` is folded into
/// the top-level one and left off the goal, as the server serialises it.
function goalsOutcome(results) {
  const required = results.filter((r) => !r.optional);
  const named = (r, fs) => fs.map((f) => `${r.name}: ${f}`);
  const unhinted = results.some((r) => r.unhinted !== null)
    ? required.flatMap((r) => named(r, r.unhinted ?? r.failures))
    : null;
  return {
    passed: results.every((r) => r.passed || r.optional),
    failures: required.flatMap((r) => named(r, r.failures)),
    criteria: results.map(({ unhinted: _, ...shown }) => shown),
    unhinted,
  };
}

function letter(i) {
  return i <= 7 ? String.fromCharCode(97 + i) : "?";
}

/// `parse_picks` in choice.rs: the picked options as a set of indexes, or
/// null when the string isn't picks.
function parsePicks(given, options) {
  const picks = new Set();
  if (trim(given) === "") return picks;
  for (const part of given.split(",")) {
    const cs = Array.from(trim(part));
    if (cs.length !== 1 || !/^[a-z]$/.test(cs[0])) return null;
    const i = cs[0].charCodeAt(0) - 97;
    if (i >= options || picks.has(i)) return null;
    picks.add(i);
  }
  return picks;
}

/// `check_item` in choice.rs: one question's goal.
function checkQuestion(item, given) {
  const result = (outcome) => goal(item.label, item.optional, outcome);
  const picks = parsePicks(given, item.options.length);
  if (picks === null) return result(fromFailures(["that isn't one of the options"]));
  if (picks.size === 0) {
    return result(item.optional ? open() : fromFailures(["pick an answer first"]));
  }
  const correct = item.options.flatMap((o, i) => (o.correct ? [i] : []));
  const same = correct.length === picks.size && correct.every((i) => picks.has(i));
  if (!same) return result(wrong("that isn't right", item.hint));
  const why = item.options.flatMap((o, i) => (o.why == null ? [] : [{ letter: letter(i), why: o.why }]));
  const passed = result(fromFailures([]));
  if (why.length > 0) passed.why = why;
  return passed;
}

/// Checks `given` against an offline lesson's `spec` (`offline_spec` in
/// src/offline/spec.rs): a string for `answer` and `criteria`, one string
/// per box or question for `answers` and `choice`. The result has the
/// check route's `passed`, `failures` and `criteria`, and `unhinted`: the
/// failures without any `hint` text, or null when none was added.
export function checkOffline(spec, given) {
  const nth = (n) => (Array.isArray(given) ? (given[n] ?? "") : "");
  switch (spec.type) {
    case "answer":
      return checkAnswer(spec.expected, spec.match, spec.hint, given);
    case "criteria":
      return goalsOutcome(
        spec.items.map((i) =>
          goal(i.name, i.optional, checkAnswer(i.check.expected, i.check.match, i.check.hint, given)),
        ),
      );
    case "answers":
      return goalsOutcome(
        spec.items.map((item, n) => {
          const g = nth(n);
          // An empty stretch box is open, not wrong: no message.
          const outcome =
            item.optional && trim(g) === "" ? open() : checkAnswer(item.expected, item.match, item.hint, g);
          return goal(item.label, item.optional, outcome);
        }),
      );
    case "choice":
      return goalsOutcome(spec.items.map((item, n) => checkQuestion(item, nth(n))));
    default:
      throw new Error(`not an offline check: ${spec.type}`);
  }
}
