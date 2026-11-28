// Run by tests/web_links.rs (`node --test`), or directly: node --test tests/js/
// The Admin page (Plan 18 Task 6, spec sections 3 and 7): its tab row per
// role, the moved views' links and the Site name tab.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { walk } from "./fake_dom.mjs";
import { adminNav } from "../../web/ui.js";
import { insightsRoute, insightsLessonView } from "../../web/views/manage_insights.js";
import { siteNameView } from "../../web/views/admin_site.js";

const admin = { role: "server", id: "u1", roles: ["admin"] };
const facilitator = { role: "server", id: "u2", roles: ["facilitator", "learner"] };

const links = (nav) => walk(nav).filter((n) => n.tag === "a");

test("admin_nav_per_role", () => {
  const a = adminNav("courses", admin);
  assert.equal(a.tag, "nav");
  assert.equal(a.getAttribute("aria-label"), "Admin");
  assert.deepEqual(
    links(a).map((l) => l.textContent),
    ["Site name", "Themes", "Users", "Courses", "Groups", "Updates", "Sources", "Insights"],
  );
  assert.deepEqual(
    links(a).filter((l) => l.getAttribute("aria-current") === "page").map((l) => l.getAttribute("href")),
    ["#/admin/courses"],
  );

  const f = adminNav("groups", facilitator);
  assert.equal(f.getAttribute("aria-label"), "Admin");
  assert.deepEqual(
    links(f).map((l) => l.textContent),
    ["Courses", "Groups", "Updates", "Sources", "Insights"],
  );
  assert.deepEqual(
    links(f).filter((l) => l.getAttribute("aria-current") === "page").map((l) => l.textContent),
    ["Groups"],
  );
  // A learner, signed out or the local app gets an empty row, never a tab
  // the server would refuse.
  for (const me of [{ role: "server", id: "u3", roles: ["learner"] }, { role: "server" }, { role: "local", roles: ["admin"] }, null]) {
    assert.deepEqual(links(adminNav("courses", me)), []);
  }
});

test("no_view_links_to_manage", () => {
  const dir = new URL("../../web/views/", import.meta.url);
  const files = fs
    .readdirSync(dir)
    .filter((f) => f.endsWith(".js"))
    .map((f) => [`web/views/${f}`, fs.readFileSync(new URL(f, dir), "utf8")]);
  files.push(["web/ui.js", fs.readFileSync(new URL("../../web/ui.js", import.meta.url), "utf8")]);
  for (const [path, src] of files) {
    assert.ok(!src.includes("#/manage"), `${path} still names #/manage`);
    // settings.js keeps one, the local app's `base` default, and
    // profiles.js the local app's Theme card (spec section 6).
    const local = { "web/views/settings.js": 'base = "#/settings/theme"', "web/views/profiles.js": 'href: "#/settings/theme"' }[path];
    const rest = local ? src.replace(local, "") : src;
    assert.ok(!rest.includes("#/settings/theme"), `${path} still names #/settings/theme`);
  }
});

test("insights_route_under_admin", () => {
  const r = insightsRoute(["admin", "insights", "c", "x", "l", "k"]);
  assert.equal(r.view, insightsLessonView);
  assert.deepEqual(r.params, { course: "x", key: "k" });
  assert.equal(insightsRoute(["manage", "insights", "c", "x", "l", "k"]), null);
});

test("site_name_tab_holds_the_name_card", () => {
  const page = siteNameView({ me: admin, theme: { app_name: "Trainersaurus" } });
  const all = walk(page);
  assert.equal(all.find((n) => n.tag === "h1").textContent, "Admin");
  const nav = all.find((n) => n.tag === "nav");
  assert.equal(nav.getAttribute("aria-label"), "Admin");
  assert.equal(links(nav).find((l) => l.getAttribute("aria-current") === "page").textContent, "Site name");
  const input = all.find((n) => n.getAttribute && n.getAttribute("id") === "app-name");
  assert.ok(input, "the app name field");
  assert.equal(input.value, "Trainersaurus");
  assert.ok(all.some((n) => n.tag === "button" && n.textContent === "Save name"));
});
