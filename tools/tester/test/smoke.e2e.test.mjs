// Smoke: Playwright can drive the installed Chrome (no browser is downloaded).

import { test } from "node:test";
import assert from "node:assert/strict";
import { chromium } from "playwright";

test("headless Chrome opens a page and reads its text", async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage();
    await page.goto("data:text/html,<p>ok</p>");
    assert.equal(await page.textContent("p"), "ok");
  } finally {
    await browser.close();
  }
});
