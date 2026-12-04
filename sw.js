// Bump CACHE_VERSION on every release: it invalidates the old cache.
// (The browser only installs a new worker when this file changes byte by byte.)
const CACHE_VERSION = '1.0.0';
const CACHE = `rustmap-${CACHE_VERSION}`;

// Files with a fixed name. The wasm, js and css have a hash in their name that
// changes on every build, so they are discovered by reading index.html.
const STATIC_ASSETS = [
  './', 'index.html', 'manifest.webmanifest',
  'icons/icon-192.png', 'icons/icon-512.png', 'icons/maskable-512.png', 'icons/apple-touch-icon.png',
];

self.addEventListener('install', (e) => {
  e.waitUntil((async () => {
    const cache = await caches.open(CACHE);
    const html = await (await fetch('index.html', { cache: 'no-cache' })).text();
    // Every quoted "./name.js|css|wasm" in the page: hashed build output.
    const built = [...html.matchAll(/["'](\.\/[^"']+\.(?:js|css|wasm))["']/g)].map((m) => m[1]);
    await cache.addAll([...STATIC_ASSETS, ...new Set(built)]);
    await self.skipWaiting();
  })());
});

self.addEventListener('activate', (e) => {
  e.waitUntil((async () => {
    for (const k of await caches.keys()) if (k !== CACHE) await caches.delete(k);
    await self.clients.claim();
  })());
});

self.addEventListener('fetch', (e) => {
  const req = e.request;
  if (req.method !== 'GET' || new URL(req.url).origin !== location.origin) return;
  e.respondWith(req.mode === 'navigate' ? networkFirst(req) : cacheFirst(req));
});

// The page: try the network (so a new release shows up), fall back to the cache.
async function networkFirst(req) {
  const cache = await caches.open(CACHE);
  try {
    const res = await fetch(req);
    if (res.ok) cache.put('index.html', res.clone());
    return res;
  } catch {
    return (await cache.match('index.html')) || Response.error();
  }
}

// Everything else: the cache first. Hashed files never change under the same name.
async function cacheFirst(req) {
  const cache = await caches.open(CACHE);
  const hit = await cache.match(req, { ignoreSearch: true });
  if (hit) return hit;
  try {
    const res = await fetch(req);
    if (res.ok) cache.put(req, res.clone());
    return res;
  } catch {
    return Response.error();
  }
}
