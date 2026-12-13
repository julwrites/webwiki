// Bump this version string whenever static assets change.
// All clients will evict the old cache and re-fetch everything on next load.
const CACHE_NAME = 'vimwiki-v11';

// Assets pre-cached on install (app shell only — no wasm, handled at runtime).
const ASSETS = [
  '/',
  '/index.html',
  '/manifest.json',
  '/icon.svg',
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => cache.addAll(ASSETS))
  );
  // Activate immediately without waiting for existing tabs to close.
  self.skipWaiting();
});

self.addEventListener('activate', (event) => {
  // Delete every cache that isn't the current version.
  event.waitUntil(
    caches.keys().then((cacheNames) =>
      Promise.all(
        cacheNames
          .filter((name) => name !== CACHE_NAME)
          .map((name) => caches.delete(name))
      )
    )
  );
  self.clients.claim();
});

self.addEventListener('fetch', (event) => {
  const url = new URL(event.request.url);

  // Bypass SW entirely for cross-origin requests, API calls, and non-GET requests.
  if (
    url.origin !== self.location.origin ||
    url.pathname.startsWith('/api/') ||
    event.request.method !== 'GET'
  ) {
    return;
  }

  // Network-first strategy: always try the network so updates land immediately.
  // Only fall back to cache when offline.
  event.respondWith(
    fetch(event.request)
      .then((networkResponse) => {
        // Cache a fresh copy if the response is valid and not an authenticated wiki page URL.
        if (
          networkResponse &&
          networkResponse.status === 200 &&
          networkResponse.type === 'basic' &&
          !url.pathname.startsWith('/wiki/')
        ) {
          const toCache = networkResponse.clone();
          caches.open(CACHE_NAME).then((cache) => cache.put(event.request, toCache));
        }
        return networkResponse;
      })
      .catch(async () => {
        // Offline fallback: serve from cache if available.
        const cached = await caches.match(event.request);
        if (cached) return cached;
        if (event.request.mode === 'navigate') {
          const shell = (await caches.match('/index.html')) || (await caches.match('/'));
          if (shell) return shell;
        }
        return Response.error();
      })
  );
});

