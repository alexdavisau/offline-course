// Pure: which error answers are expected (design §11).
import { test } from "node:test";
import assert from "node:assert/strict";
import { isExpectedClientError, isExpectedError, EXPECTED_CLIENT_ERRORS } from "../lib/expected.mjs";

// A friendly refusal as an entry would catalogue one (none is found yet).
const FRIENDLY = { method: "POST", status: 413, path: /\/check$/, text: /^Your answer is too long/, example: "Your answer is too long (10 000 characters)", why: "test" };
const withFriendly = (fn) => () => {
  EXPECTED_CLIENT_ERRORS.push(FRIENDLY);
  try { fn(); } finally { EXPECTED_CLIENT_ERRORS.splice(EXPECTED_CLIENT_ERRORS.indexOf(FRIENDLY), 1); }
};

const U = "http://127.0.0.1:1";

test("the unconditional 4xx entries still hold", () => {
  assert.equal(isExpectedClientError({ method: "GET", url: `${U}/api/lessons/greet/hello/files/main.py`, status: 404 }), true);
  assert.equal(isExpectedClientError({ method: "POST", url: `${U}/api/lessons/greet/hello/check`, status: 429 }), true);
  assert.equal(isExpectedClientError({ method: "POST", url: `${U}/api/account/pairing-keys`, status: 429 }), true);
  assert.equal(isExpectedClientError({ method: "GET", url: `${U}/api/lessons/greet/hello`, status: 403 }), false);
});

test("a 401 from /api/me is expected only before sign-in completes", () => {
  const me = { method: "GET", url: `${U}/api/me`, status: 401 };
  assert.equal(isExpectedClientError(me), true);
  assert.equal(isExpectedClientError({ ...me, signedIn: false }), true);
  assert.equal(isExpectedClientError({ ...me, signedIn: true }), false);
});

test("every catalogued friendly text matches its own example", () => {
  for (const e of EXPECTED_CLIENT_ERRORS.filter((x) => x.text)) assert.ok(e.text.test(e.example), e.why);
});

test("a 4xx with friendly text after a deliberate mistake is expected; nothing else is", withFriendly(() => {
  const { status, example: friendly } = FRIENDLY;
  assert.equal(isExpectedError(status, friendly, "huge"), true);
  assert.equal(isExpectedError(status, friendly, null), false, "no mistake: a valid input");
  assert.equal(isExpectedError(500, friendly, "huge"), false, "5xx never");
  assert.equal(isExpectedError(status, "something we never catalogued", "huge"), false);
  assert.equal(isExpectedClientError({ method: "POST", url: `${U}/api/lessons/a/b/check`, status }), false, "text entries need a mistake");
}));

test("raw stack traces and panics are never expected", withFriendly(() => {
  const { status, example: friendly } = FRIENDLY;
  assert.equal(isExpectedError(status, `${friendly}\n    at handler (src/web/api.rs:12:5)`, "huge"), false);
  assert.equal(isExpectedError(status, `thread 'tokio' panicked at src/x.rs:1:1`, "huge"), false);
}));
