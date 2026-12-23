// Plays offline: every same-origin file is fetched from the network when it can be and kept, and the kept
// copy is used when there is no network. The network fetch skips the browser's own cache ("no-cache": it asks the
// server whether its copy is current), so a page cached from before a deploy never loads an older game than the
// save was made with.
const CACHE = "the-drowned-hour";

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
        const response = await fetch(request.url, { cache: "no-cache" });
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
