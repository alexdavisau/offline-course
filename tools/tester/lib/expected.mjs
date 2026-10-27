// The 4xx answers the app expects on a valid run (design §11): every other
// 4xx is a `client-error` problem. One list, extended as they are found;
// each entry says why it is expected.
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
    method: "GET", status: 401, path: /^\/api\/me$/,
    why: "no one signed in yet",
  },
  {
    // The per-learner run limit (src/sandbox/quota.rs): designed behaviour.
    // The tester waits for Retry-After and Checks again, and counts each wait
    // and its seconds on `recorder.throttle` for the summary.
    method: "POST", status: 429, path: new RegExp(`^${LESSON}/(check|run)$`),
    why: "the per-learner run limit",
  },
];

/** Whether a 4xx answer is one the app expects (an entry above). */
export function isExpectedClientError({ method, url, status }) {
  let p;
  try { p = new URL(url).pathname; } catch { return false; }
  return EXPECTED_CLIENT_ERRORS.some((e) => e.method === method && e.status === status && e.path.test(p));
}
