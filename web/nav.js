// Who sees what (Phase 18, spec sections 2a, 3 and 7): the top links, the
// Admin tabs and where each old link goes, decided from `/api/me` alone.
// Pure: no DOM, no requests. The server enforces every rule; this only
// keeps the app from offering a page the server would refuse.

/** Roles are additive: each has everything the one below it has. */
export const RANK = { learner: 0, facilitator: 1, admin: 2 };

/**
 * Whether `me` is a signed-in server user holding some role that ranks at
 * least `role`. Always false in the local app: it reports admin, but has no
 * events, users, groups or courses admin.
 */
export function atLeast(me, role) {
  if (!me || me.role !== "server" || !me.id || !Array.isArray(me.roles)) return false;
  const want = RANK[role];
  return me.roles.some((r) => Object.hasOwn(RANK, r) && RANK[r] >= want);
}

/** The top links that apply to `me`, in order, and whether the ? menu shows. */
export function topNav(me) {
  const server = !!me && me.role === "server";
  const local = !!me && me.role === "local";
  const signedIn = server && !!me.id;
  const links = [];
  if (signedIn || local) links.push("library", "progress");
  if (atLeast(me, "facilitator")) links.push("events", "admin");
  if (signedIn) links.push("get-app");
  return { links, help: signedIn || local };
}

// The Admin tabs, in order (spec section 3, Courses ahead of Groups):
// [key, label, href, role, method, probe]. The probe is one request the tab
// makes, which tests/roles.rs `admin_tab_probes_match_roles` sends as every
// role case: keep one row per line.
export const ADMIN_TABS = [
  ["site", "Site name", "#/admin/site", "admin", "PUT", "/api/site"],
  ["themes", "Themes", "#/admin/themes", "admin", "GET", "/api/themes/{name}/export"],
  ["users", "Users", "#/admin/users", "admin", "GET", "/api/admin/users"],
  ["courses", "Courses", "#/admin/courses", "facilitator", "GET", "/api/manage/courses"],
  ["groups", "Groups", "#/admin/groups", "facilitator", "GET", "/api/manage/groups"],
  ["updates", "Updates", "#/admin/updates", "facilitator", "GET", "/api/manage/updates"],
  ["sources", "Sources", "#/admin/sources", "facilitator", "GET", "/api/manage/sources"],
  ["insights", "Insights", "#/admin/insights", "facilitator", "GET", "/api/manage/insights/courses"],
];

/** The Admin tabs `me` may open, in order. */
export function adminTabs(me) {
  return ADMIN_TABS.filter(([, , , role]) => atLeast(me, role)).map(([key, label, href]) => ({ key, label, href }));
}

/** The tab `#/admin` opens: "site" for an admin, "courses" for a facilitator, else null. */
export function firstAdminTab(me) {
  const tabs = adminTabs(me);
  return tabs.length ? tabs[0].key : null;
}

/**
 * The new hash for an old link (spec section 7), keeping its query, or null
 * when `parts` is not one. `#/settings/theme` moves only on the server: it
 * stays a live route in the local app. Where it lands is not a promise the
 * person may open it; the router shows "Page not found" past their role.
 */
export function oldRoute(parts, params, me) {
  const q = params && String(params) ? `?${params}` : "";
  const to = (...segs) => "#/" + segs.map(encodeURIComponent).join("/") + q;
  const [first, sub, ...rest] = parts;
  if (first === "manage") {
    if (parts.length === 1) return to("admin", "courses");
    if (sub === "c" && parts.length === 3) return to("admin", "courses", "c", rest[0]);
    if (["updates", "sources", "groups"].includes(sub) && parts.length === 2) return to("admin", sub);
    if (sub === "insights") return to("admin", "insights", ...rest);
    if (sub === "authoring" && parts.length === 2) return to("help", "authoring");
    return null;
  }
  if (first === "settings" && sub === "theme" && parts.length === 2 && me && me.role === "server") return to("admin", "themes");
  return null;
}
