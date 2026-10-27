// The error answers the app is meant to give (design §11): every other 4xx
// is a `client-error` problem, and a 5xx, page error or raw stack trace is
// always one. One list, grown as answers are found; each entry says why.
//
// An entry without `text` is expected on any run (`beforeSignIn`: only
// until the learner has signed in). An entry with `text` is a deliberately
// bad input's refusal: expected only during a messy mistake, and only with
// the app's friendly message (`example` is one, for the tests). The first
// messy run over all ten courses (seed 20261027) met no 4xx at all, so no
// such entry is catalogued yet; add each one here as it is found.
const LESSON = String.raw`/api/lessons/[^/]+/[^/]+`;

export const EXPECTED_CLIENT_ERRORS = [
  {
    // An answer, or another device's `.conflict` copy, that isn't saved yet:
    // the page reads it on open and starts blank (lesson.js `open`, `waiting`).
    method: "GET", status: 404, path: new RegExp(`^${LESSON}/files/.+$`),
    why: "a lesson file not saved yet",
  },
  {
    // Nobody signed in yet: the app asks who is there before it draws a
    // page, the invite and sign-in pages included (web/app.js `loadMe`).
    // After sign-in the same answer is a lost session, so a problem.
    method: "GET", status: 401, path: /^\/api\/me$/, beforeSignIn: true,
    why: "no one signed in yet",
  },
  {
    // The per-learner run limit (src/sandbox/quota.rs): designed behaviour.
    // The tester waits for Retry-After and Checks again, and counts each wait
    // and its seconds on `recorder.throttle` for the summary.
    method: "POST", status: 429, path: new RegExp(`^${LESSON}/(check|run)$`),
    why: "the per-learner run limit",
  },
  {
    // Too many open pairing keys (DeviceError::TooManyKeys, src/web/sync.rs):
    // designed, and what a monkey pressing "Make a pairing key" meets.
    method: "POST", status: 429, path: /^\/api\/account\/pairing-keys$/,
    why: "too many open pairing keys",
  },
];

// A stack frame (`at f (file.js:1:2)`) or a Rust panic: never a friendly message.
const RAW = [/^\s*at .*:\d+:\d+/m, /panicked/];
export const isRawError = (text) => RAW.some((re) => re.test(String(text ?? "")));

const pathOf = (url) => { try { return new URL(url).pathname; } catch { return null; } };

/**
 * Whether a 4xx answer is expected whatever the input: an entry above
 * without `text`. `signedIn`: the learner has finished signing in.
 */
export function isExpectedClientError({ method, url, status, signedIn = false }) {
  const p = pathOf(url);
  if (p === null) return false;
  return EXPECTED_CLIENT_ERRORS.some((e) => !e.text && e.method === method && e.status === status && e.path.test(p) && !(e.beforeSignIn && signedIn));
}

/**
 * Whether an error answer (`text`, the message the app shows) is expected
 * after `mistake` (its name, or null for a valid input): a 4xx with a
 * catalogued friendly message, never a 5xx or a raw trace.
 */
export function isExpectedError(status, text, mistake) {
  if (!mistake || status < 400 || status >= 500 || isRawError(text)) return false;
  return EXPECTED_CLIENT_ERRORS.some((e) => e.text && e.status === status && e.text.test(String(text ?? "").trim()) && (!e.mistakes || e.mistakes.includes(mistake)));
}
