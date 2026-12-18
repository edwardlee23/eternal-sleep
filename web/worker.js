// Keeps one version of the game in the browser, so that it starts without a connection.
// The page registers it once the game has started, and its address never changes, so a
// later version can always take its place.

// web/build.sh fills this in. It has the version in it.
const NAME = "{{NAME}}";
const FILES = [
  `${NAME}.js`,
  `${NAME}_bg.wasm`,
  "manifest.webmanifest",
  "icon.ico",
  "icon-192.png",
  "icon-512.png",
  "icon-full.png",
];
// With a bad connection the page that is kept is better than a long wait.
const PATIENCE_MS = 4000;

/**
 * The page as the server has it now. The browser's own cache may hold the one of an older
 * version, whose program is gone by now, and Chrome may look there whatever `cache` says;
 * it cannot for an address that is new each time.
 */
const ask = async () => {
  const page = await fetch(`./?${Date.now()}`, { cache: "no-store" });
  // Whole, so that a page that stalls halfway is not taken over the kept one; and without the
  // address it came from, so that the player does not see that.
  return new Response(await page.arrayBuffer(), { status: page.status, headers: page.headers });
};

const keep = async () => {
  const page = await ask();
  if (!page.ok || !(await page.clone().text()).includes(NAME)) {
    throw new Error("the page is not of this version");
  }
  const store = await caches.open(NAME);
  // The page has put the program there itself, so that it is downloaded only once.
  const there = await Promise.all(FILES.map((file) => store.match(file)));
  await store.addAll(FILES.filter((_, nth) => !there[nth]));
  await store.put("./", page);
};

const tidy = async () => {
  const old = (await caches.keys()).filter((name) => name.startsWith("eternal-sleep-") && name !== NAME);
  await Promise.all(old.map((name) => caches.delete(name)));
  await clients.claim();
};

/** The page comes from the server if it answers in time, and everything else from the store. */
const answer = async (request) => {
  const store = await caches.open(NAME);
  const kept = await store.match(request, { ignoreSearch: true });
  if (!kept) return fetch(request);
  // The only page that is kept is the game's.
  if (request.mode !== "navigate") return kept;
  const late = new Promise((done) => setTimeout(done, PATIENCE_MS, kept));
  const fresh = ask().then((page) => (page.ok ? page : kept));
  return Promise.race([fresh, late]).catch(() => kept);
};

// A page in use has loaded all it needs, so a new version need not wait for it to close.
addEventListener("install", (event) => event.waitUntil(keep().then(() => skipWaiting())));
addEventListener("activate", (event) => event.waitUntil(tidy()));
addEventListener("fetch", (event) => {
  const { method, url } = event.request;
  if (method === "GET" && url.startsWith(registration.scope)) event.respondWith(answer(event.request));
});
