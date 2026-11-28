// Admin, Site name (#/admin/site, admin, server role; Plan 18 spec
// section 3): the app name card, moved from the theme page unchanged.
// `#/admin` opens this tab for an admin.

import { h, adminNav } from "../ui.js";
import { appNameCard } from "./settings.js";

export function siteNameView(ctx) {
  return h("section", { class: "page manage-page" }, h("h1", {}, "Admin"), adminNav("site", ctx.me), appNameCard(ctx));
}
