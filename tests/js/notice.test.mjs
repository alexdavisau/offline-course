// Plan 2g Task 9 (ex20_registration_notice): learners are told that admins
// and facilitators can see their progress, on the invite setup form and on
// the account page. Real views against a stand-in DOM and a stubbed fetch
// (ruling B7); the reset form must not carry the notice.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import "./fake_dom.mjs";
import { walk } from "./fake_dom.mjs";
import { PROGRESS_NOTICE, PROGRESS_REMINDER } from "../../web/views/insights_format.js";
import { inviteView } from "../../web/views/invite.js";
import { accountView } from "../../web/views/account.js";

const json = (body, status = 200) => new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });

async function renderInvite(purpose) {
  globalThis.fetch = async (path) => {
    assert.equal(path, "/api/invite/lookup");
    return json({ username: "sam", purpose });
  };
  return inviteView({ secret: "s3cret" }, { onDone() {} });
}

test("the setup form shows the progress notice before the submit button", async () => {
  const page = await renderInvite("invite");
  const nodes = walk(page);
  const note = nodes.findIndex((n) => n.tag === "p" && n.textContent === PROGRESS_NOTICE);
  const submit = nodes.findIndex((n) => n.tag === "button" && n.attrs.type === "submit");
  assert.ok(note >= 0, "the notice is on the form");
  assert.ok(submit >= 0, "the submit button is on the form");
  assert.ok(note < submit, "the notice comes first");
  assert.match(nodes[note].className, /\bmeta\b/);
  assert.equal(PROGRESS_NOTICE, "Admins and facilitators can see your course progress: which lessons you've started and finished, and when.");
});

test("the reset form does not carry the notice", async () => {
  const page = await renderInvite("reset");
  assert.ok(!page.textContent.includes(PROGRESS_NOTICE));
  assert.ok(walk(page).some((n) => n.tag === "button" && n.textContent === "Set new password"));
});

test("the account page carries the short reminder", () => {
  globalThis.fetch = async () => json([]);
  const page = accountView({ me: { display_name: "Sam", username: "sam", roles: ["learner"] }, onSignOut() {}, prefs: {}, onPrefs() {} });
  assert.ok(walk(page).some((n) => n.tag === "p" && n.textContent === PROGRESS_REMINDER));
  assert.equal(PROGRESS_REMINDER, "Admins and facilitators can see your course progress.");
});

test("the notices are set as text, never as markup", () => {
  for (const f of ["invite.js", "account.js"]) {
    assert.ok(!/innerHTML|outerHTML|insertAdjacentHTML/.test(fs.readFileSync(new URL(`../../web/views/${f}`, import.meta.url), "utf8")));
  }
});
