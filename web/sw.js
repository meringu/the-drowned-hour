// Plays offline: every same-origin file is fetched from the network when it can be and kept, and the kept
// copy is used when there is no network. The network fetch skips the browser's own cache ("no-cache": it asks the
// server whether its copy is current), so a page cached from before a deploy never loads an older game than the
// save was made with.
const CACHE = "the-drowned-hour";

// The game's own address. Its older one (meringu.github.io/the-drowned-hour/) redirects here once this is set as the site's domain. The save
// belongs to the older address, so a page load that is sent on takes it along, and index.html puts it in place.
const HOME = "https://the-drowned-hour.henare.dev/";
const moved = () =>
  new Response(
    `<!doctype html><meta charset="utf-8"><title>The Drowned Hour</title><script>
      const save = localStorage.getItem("the-drowned-hour/slot0");
      location.replace("${HOME}" + (save ? "#save=" + encodeURIComponent(save) : ""));
    </script>`,
    { headers: { "Content-Type": "text/html; charset=utf-8" } },
  );

self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET" || new URL(request.url).origin !== self.location.origin) {
    return;
  }
  event.respondWith(
    (async () => {
      const cache = await caches.open(CACHE);
      try {
        // (by URL: a page load's own request can't be given options)
        const page = request.mode === "navigate";
        const response = await fetch(request.url, { cache: "no-cache", redirect: page ? "manual" : "follow" });
        if (page && response.type === "opaqueredirect" && !HOME.startsWith(self.location.origin)) {
          return moved();
        }
        if (response.ok) {
          await cache.put(request, response.clone());
        }
        return response;
      } catch (error) {
        const kept = await cache.match(request, { ignoreSearch: true });
        if (kept) {
          return kept;
        }
        throw error;
      }
    })(),
  );
});
