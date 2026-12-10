'use strict';
const prefix='gen-portal:'+self.registration.scope+':';
const cacheName=prefix+'__GEN_BUILD_VERSION__';
const assets=/*__GEN_SHELL_ASSETS__*/[];
const owned=new Set(assets.map(file=>new URL(file,self.registration.scope).href));

self.addEventListener('install',event=>{
  event.waitUntil((async()=>{
    const cache=await caches.open(cacheName);
    await cache.addAll(assets.map(file=>new Request(new URL(file,self.registration.scope),{cache:'reload'})));
    // Installed launchers can keep a client open for a long time. Publish only after
    // the whole new shell is cached; this worker never intercepts editor requests.
    await self.skipWaiting();
  })());
});
self.addEventListener('activate',event=>{
  event.waitUntil((async()=>{
    for(const key of await caches.keys()) if(key.startsWith(prefix) && key!==cacheName) await caches.delete(key);
    await self.clients.claim();
  })());
});
self.addEventListener('fetch',event=>{
  const request=event.request;
  if(request.method!=='GET') return;
  const url=new URL(request.url);
  // Shell only. Never intercept editor files, private requests, or other sites.
  const isExact=owned.has(url.origin+url.pathname);
  if(!isExact) return;
  event.respondWith((async()=>{
    const cache=await caches.open(cacheName);
    // Keep HTML, logic and catalog from one deployed version while this worker is active.
    const stored=await cache.match(url.origin+url.pathname);
    if(stored) return stored;
    return fetch(request);
  })());
});
