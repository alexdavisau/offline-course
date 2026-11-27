// The one role model (Phase 18 Task 4): which top links and Admin tabs each
// role case sees, and where each old link goes. Run by tests/web_links.rs
// (`node --test`), or directly: node --test tests/js/
import { test } from "node:test";
import assert from "node:assert/strict";
import { RANK, ADMIN_TABS, atLeast, topNav, adminTabs, firstAdminTab, oldRoute } from "../../web/nav.js";
import { splitHash } from "../../web/links.js";

const server = (roles) => ({ role: "server", id: "u1", roles });
const CASES = {
  "signed out": { role: "server" },
  learner: server(["learner"]),
  "facilitator only": server(["facilitator"]),
  "facilitator and learner": server(["learner", "facilitator"]),
  "admin only": server(["admin"]),
  "admin and learner": server(["learner", "admin"]),
  "admin and facilitator": server(["admin", "facilitator"]),
  local: { role: "local", roles: ["learner", "admin"] },
};
const FACILITATORS = ["facilitator only", "facilitator and learner"];
const ADMINS = ["admin only", "admin and learner", "admin and facilitator"];
const ALL_TABS = ["site", "themes", "users", "courses", "groups", "updates", "sources", "insights"];
const COURSE_TABS = ["courses", "groups", "updates", "sources", "insights"];

/** `oldRoute` for a typed hash, as `route()` calls it. */
const old = (hash, me) => {
  const { parts, params } = splitHash(hash);
  return oldRoute(parts, params, me);
};

test("the rank is learner < facilitator < admin", () => {
  assert.deepEqual(RANK, { learner: 0, facilitator: 1, admin: 2 });
});

test("top_nav_per_role", () => {
  assert.deepEqual(topNav(CASES.learner), { links: ["library", "progress", "get-app"], help: true });
  for (const who of [...FACILITATORS, ...ADMINS]) {
    assert.deepEqual(topNav(CASES[who]), { links: ["library", "progress", "events", "admin", "get-app"], help: true }, who);
  }
  assert.deepEqual(topNav(CASES.local), { links: ["library", "progress"], help: true });
  assert.deepEqual(topNav(CASES["signed out"]), { links: [], help: false });
});

test("admin_tabs_per_role", () => {
  const keys = (me) => adminTabs(me).map((t) => t.key);
  for (const who of ADMINS) assert.deepEqual(keys(CASES[who]), ALL_TABS, who);
  for (const who of FACILITATORS) assert.deepEqual(keys(CASES[who]), COURSE_TABS, who);
  for (const who of ["learner", "local", "signed out"]) assert.deepEqual(keys(CASES[who]), [], who);
  // Each tab carries its label and route, in the Global Constraints order.
  assert.deepEqual(adminTabs(CASES["admin only"])[0], { key: "site", label: "Site name", href: "#/admin/site" });
  assert.deepEqual(
    ADMIN_TABS.map((r) => r[1]),
    ["Site name", "Themes", "Users", "Courses", "Groups", "Updates", "Sources", "Insights"],
  );
});

test("first_admin_tab", () => {
  for (const who of ADMINS) assert.equal(firstAdminTab(CASES[who]), "site", who);
  for (const who of FACILITATORS) assert.equal(firstAdminTab(CASES[who]), "courses", who);
  for (const who of ["learner", "local", "signed out"]) assert.equal(firstAdminTab(CASES[who]), null, who);
});

test("admin_only_opens_events", () => {
  assert.equal(atLeast({ role: "server", id: "a", roles: ["admin"] }, "facilitator"), true);
  // The local app reports admin, but has no events or Admin.
  assert.equal(atLeast(CASES.local, "learner"), false);
  assert.equal(atLeast(CASES["signed out"], "learner"), false);
  assert.equal(atLeast(undefined, "learner"), false);
  assert.equal(atLeast(CASES.learner, "facilitator"), false);
  assert.equal(atLeast(CASES["facilitator only"], "admin"), false);
});

test("every_old_link_redirects", () => {
  const me = CASES["admin only"];
  const rows = [
    ["#/manage", "#/admin/courses"],
    ["#/manage/c/python", "#/admin/courses/c/python"],
    ["#/manage/updates", "#/admin/updates"],
    ["#/manage/sources", "#/admin/sources"],
    ["#/manage/groups", "#/admin/groups"],
    ["#/manage/insights", "#/admin/insights"],
    ["#/manage/insights/c/de%2Fmo/l/k", "#/admin/insights/c/de%2Fmo/l/k"],
    ["#/manage/insights/c/demo?group=g1", "#/admin/insights/c/demo?group=g1"],
    ["#/manage/authoring?s=14.2", "#/help/authoring?s=14.2"],
    ["#/manage/authoring", "#/help/authoring"],
    ["#/settings/theme?name=brand", "#/admin/themes?name=brand"],
    ["#/settings/theme", "#/admin/themes"],
  ];
  for (const [from, to] of rows) assert.equal(old(from, me), to, from);
  // New routes and other pages are not old links.
  for (const hash of ["#/", "#/admin/courses", "#/help/authoring", "#/progress", "#/manage/nope", "#/manage/c", "#/settings"]) {
    assert.equal(old(hash, me), null, hash);
  }
});

test("local_settings_theme_stays", () => {
  assert.equal(oldRoute(["settings", "theme"], new URLSearchParams("name=brand"), CASES.local), null);
});

test("old_link_beyond_role_lands_on_not_found", () => {
  const fac = CASES["facilitator only"];
  const tabs = (me) => adminTabs(me).map((t) => t.key);
  assert.equal(old("#/settings/theme", fac), "#/admin/themes");
  assert.ok(!tabs(fac).includes("themes"));
  const learner = CASES.learner;
  assert.equal(old("#/manage", learner), "#/admin/courses");
  assert.ok(!tabs(learner).includes("courses"));
});
