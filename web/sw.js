// The service worker (Plan 17 Task 7; PWA design sections 3.1 and 3.8).
// The server fills in BUILD_ID (a hash over every file of this front end)
// and SHELL_FILES (those files) when it serves /sw.js, so every deploy is a
// new worker with a new shell cache.
//
// - The app shell is cached as "shell-<build id>"; activating a new worker
//   deletes every other "shell-*" cache (only the current version is kept).
// - /api/* goes to the network first. The worker never stores API answers:
//   the phone's own copy of its courses and answers lives elsewhere (Task 8).
// - /module-assets/* (lesson images) come from the "offline-assets-<user>"
//   caches only when the network fails: any person's on this phone, since
//   the images are the same for everyone. Sync fills and prunes each
//   person's own cache (web/offline/sync.js); this worker only reads them.
// - The shell's files, and any page of the app, come from the network
//   first, each good answer refreshing the shell cache's copy; the cached
//   copy is served when the network fails, answers with a server error, or
//   hasn't answered within SHELL_WAIT_MS. So a server rolled back to a
//   release without this worker still serves its own pages to an installed
//   phone that has signal (final review I1). The theme (per person, and
//   changed by an admin) is network first, its last copy kept for when
//   there is no signal.
// The app registers this worker only in the installed app (standalone
// display mode); any other page unregisters it (web/offline/install.js).
const BUILD_ID = "__BUILD_ID__";
const SHELL_FILES = ["__SHELL_FILES__"];
const SHELL = `shell-${BUILD_ID}`;
const OFFLINE_ASSETS_PREFIX = "offline-assets-";
/** How long a page or shell file waits for the network before the cached copy. */
const SHELL_WAIT_MS = 3000;
const SHELL_PATHS = new Set(SHELL_FILES.map((f) => `/${f}`));

self.addEventListener("install", (event) => {
  // All or nothing: a shell missing a file never activates.
  event.waitUntil(
    caches
      .open(SHELL)
      .then((cache) => cache.addAll(SHELL_FILES.map((f) => `/${f}`)))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((names) => Promise.all(names.filter((n) => n.startsWith("shell-") && n !== SHELL).map((n) => caches.delete(n))))
      .then(() => self.clients.claim()),
  );
});

/** The network, else whatever `cacheName` holds for the request. */
async function networkFirst(request, cacheName) {
  try {
    return await fetch(request);
  } catch (e) {
    const hit = cacheName ? await (await caches.open(cacheName)).match(request, { ignoreSearch: true }) : undefined;
    if (hit) return hit;
    throw e;
  }
}

/** The network, else a lesson image from any person's offline cache. */
async function networkThenOfflineAssets(request) {
  try {
    return await fetch(request);
  } catch (e) {
    for (const name of await caches.keys()) {
      if (!name.startsWith(OFFLINE_ASSETS_PREFIX)) continue;
      const hit = await (await caches.open(name)).match(request, { ignoreSearch: true });
      if (hit) return hit;
    }
    throw e;
  }
}

/** The network, keeping the last good answer in the shell cache. */
async function networkKeepingCopy(request) {
  const cache = await caches.open(SHELL);
  try {
    const res = await fetch(request);
    if (res.ok) await cache.put(new URL(request.url).pathname, res.clone());
    return res;
  } catch (e) {
    const hit = await cache.match(request, { ignoreSearch: true });
    if (hit) return hit;
    throw e;
  }
}

const LATE = Symbol("the network is slow");

/**
 * The network first for a page or shell file, kept in the shell cache as
 * `key` when `keep` and the answer is good; the cached copy when the
 * network fails, answers 5xx, or takes over SHELL_WAIT_MS (a late good
 * answer still refreshes the cache, kept alive by `event.waitUntil`).
 * With nothing cached, whatever the network gives.
 */
async function networkFirstShell(event, key, keep) {
  const network = fetch(event.request).then(async (res) => {
    if (keep && res.ok && !res.redirected) {
      try {
        await (await caches.open(SHELL)).put(key, res.clone());
      } catch (e) {
        // Not kept (storage full): the answer itself is still good.
        console.error("The app couldn't keep a copy of", key, e);
      }
    }
    return res;
  });
  event.waitUntil(network.catch(() => {}));
  const cached = async () => (await caches.open(SHELL)).match(key, { ignoreSearch: true });
  let timer;
  const late = new Promise((resolve) => {
    timer = setTimeout(() => resolve(LATE), SHELL_WAIT_MS);
  });
  let first;
  try {
    first = await Promise.race([network, late]);
  } catch (e) {
    const hit = await cached();
    if (hit) return hit;
    throw e;
  } finally {
    clearTimeout(timer);
  }
  if (first !== LATE && first.status < 500) return first;
  return (await cached()) || network;
}

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;
  const path = url.pathname;
  if (path.startsWith("/api/")) {
    event.respondWith(networkFirst(request, null));
  } else if (path.startsWith("/module-assets/")) {
    event.respondWith(networkThenOfflineAssets(request));
  } else if (path.startsWith("/downloads/")) {
    // The desktop app's installers: straight to the network.
  } else if (path === "/theme.css" || path.startsWith("/theme-assets/")) {
    event.respondWith(networkKeepingCopy(request));
  } else if (request.mode === "navigate") {
    // Every page of the app is the one page (client-side routing).
    event.respondWith(networkFirstShell(event, "/index.html", true));
  } else {
    event.respondWith(networkFirstShell(event, path, SHELL_PATHS.has(path)));
  }
});
