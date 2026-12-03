// Phase 17 Task 6 fix round 1: the account page's device list. A phone
// app sign-in never syncs (its last_seen never moves), so it is described
// as a phone app signed in on a date, never "not synced yet". Task 7: each
// line starts with the kind ("Phone app", "Local app").
import { test } from "node:test";
import assert from "node:assert/strict";
import "./fake_dom.mjs";
import { deviceSummary, deviceKindIcon, thisDeviceLabel } from "../../web/views/account.js";

const at = (s) => `T${s}`;

test("a desktop device shows when it was paired and its sync state", () => {
  const base = { id: "d", name: "Mac", kind: "desktop", created_at: 100, revoked: false };
  assert.equal(deviceSummary({ ...base, last_seen: 100 }, at), "Local app, paired T100 · not synced yet");
  assert.equal(deviceSummary({ ...base, last_seen: 160 }, at), "Local app, paired T100 · last synced T160");
});

test("a pairing from before kinds existed reads as a desktop device", () => {
  const d = { id: "d", name: "Mac", created_at: 100, last_seen: 100, revoked: false };
  assert.equal(deviceSummary(d, at), "Local app, paired T100 · not synced yet");
});

test("a phone app shows when it signed in, with no sync state", () => {
  const d = { id: "p", name: "iPhone", kind: "app", created_at: 100, last_seen: 100, revoked: false };
  const text = deviceSummary(d, at);
  assert.equal(text, "Phone app, signed in T100");
  assert.ok(!/synced/.test(text));
});

test("an installed app on a computer reads as an installed app, not a phone", () => {
  const d = { id: "c", name: "Computer", kind: "app", created_at: 100, last_seen: 100, revoked: false };
  assert.equal(deviceSummary(d, at), "Installed app, signed in T100");
  assert.equal(deviceKindIcon(d), "laptop");
  assert.equal(deviceKindIcon({ ...d, name: "iPhone" }), "phone");
  assert.equal(deviceKindIcon({ ...d, kind: "desktop", name: "Mac" }), "laptop");
});

// Backlog T6/T7: an app sign-in shows when it was last used (the server
// writes it at most once an hour), and the one asking is marked, so a dead
// "iPhone" can be told from the phone in hand.
test("an app device shows its last use once it has one", () => {
  const d = { id: "p", name: "iPhone", kind: "app", created_at: 100, last_seen: 100, revoked: false };
  assert.equal(deviceSummary(d, at), "Phone app, signed in T100");
  assert.equal(deviceSummary({ ...d, last_seen: 4000 }, at), "Phone app, signed in T100 · last used T4000");
});

test("this device is marked: This phone, or This computer for the installed app there", () => {
  const d = { id: "p", name: "iPhone", kind: "app", created_at: 100, last_seen: 100, revoked: false };
  assert.equal(thisDeviceLabel({ ...d, this_device: true }), "This phone");
  assert.equal(thisDeviceLabel({ ...d, name: "Computer", this_device: true }), "This computer");
  assert.equal(thisDeviceLabel(d), null);
  assert.equal(thisDeviceLabel({ ...d, this_device: false }), null);
});
