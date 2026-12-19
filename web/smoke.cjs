// Opens the built page in a browser without a window, and fails unless the game starts,
// saves, counts time away after a reload, leaves the save alone in a second tab, can be
// installed, and starts again without a connection, or in a browser without sound.
//   node web/smoke.cjs dist picture.png
// It needs the npm package playwright-core and an installed Chrome.
const fs = require("node:fs");
const http = require("node:http");
const path = require("node:path");
const { chromium } = require("playwright-core");

const [folder, picture] = process.argv.slice(2);
const TYPES = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".wasm": "application/wasm",
  ".png": "image/png",
  ".webmanifest": "application/manifest+json",
};
const KEY = "eternal-sleep/save.json";
// Without a graphics card a frame can take seconds.
const PATIENCE = { timeout: 180_000 };

// The version that was built, and one after it whose program breaks off halfway, or whose
// page stalls after its first bytes, or that comes whole but without a worker of its own.
const NAME = /const NAME = "(.*)"/.exec(fs.readFileSync(path.join(folder, "worker.js"), "utf8"))[1];
const LATER = "eternal-sleep-999-0-0";
let update = "none";

const server = http.createServer((request, answer) => {
  const asked = path.basename(new URL(request.url, "http://localhost").pathname) || "index.html";
  const name = asked.replace(LATER, NAME);
  fs.readFile(path.join(folder, name), (error, content) => {
    answer.writeHead(error ? 404 : 200, { "content-type": TYPES[path.extname(name)] ?? "text/plain" });
    if (error || update === "none" || ![".html", ".wasm"].includes(path.extname(name))) {
      answer.end(error ? "" : content);
    } else if (name === "index.html") {
      const later = Buffer.from(content.toString().replaceAll(NAME, LATER));
      if (update === "stalling") answer.write(later.subarray(0, 1200));
      else answer.end(later);
    } else if (update === "later") {
      answer.end(content);
    } else {
      answer.write(content.subarray(0, 1_000_000), () => answer.destroy());
    }
  });
});

const check = (holds, what) => {
  if (!holds) throw new Error(`not so: ${what}`);
  console.log(`ok: ${what}`);
};

const run = async (browser, address) => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 720 } });
  const open = async (where = context) => {
    const page = await where.newPage();
    page.on("pageerror", (error) => console.log(`page: ${error}`));
    page.on("console", (line) => line.type() === "error" && console.log(`page: ${line.text()}`));
    await page.goto(address);
    await page.waitForFunction(
      () => ["problem", "broken"].some((id) => !document.getElementById(id).hidden) || document.getElementById("loading").hidden,
      null,
      PATIENCE,
    );
    check(await page.evaluate(() => ["problem", "broken"].every((id) => document.getElementById(id).hidden)), "the game starts");
    return page;
  };
  const read = (page) => page.evaluate((key) => JSON.parse(localStorage.getItem(key)), KEY);
  const saved = (page, after) =>
    page.waitForFunction(
      ([key, time]) => JSON.parse(localStorage.getItem(key) ?? "{}").saved_at > time,
      [KEY, after],
      PATIENCE,
    );

  const first = await open();
  // A screen reader hears the page that opens first, and the name of a button it goes to.
  await first.waitForFunction(() => document.getElementById("news").textContent.trim(), null, PATIENCE);
  const heard = await first.evaluate(() => document.getElementById("news").textContent);
  check(heard.trim().length > 0 && !heard.includes("{"), `a screen reader hears the first page (${heard})`);
  await first.keyboard.press("Tab");
  await first.waitForFunction(() => document.getElementById("focused").textContent.trim(), null, PATIENCE);
  const focused = await first.evaluate(() => document.getElementById("focused").textContent);
  check(focused.trim().length > 0, `and the button it goes to (${focused})`);
  await saved(first, 0);
  await saved(first, (await read(first)).saved_at);
  console.log("ok: it saves, and goes on saving");
  await first.screenshot({ path: picture });

  const second = await open();
  check(await second.evaluate(() => window.eternalSleepAlone === false), "a second tab knows that it is one");
  await first.close();
  const before = await read(second);
  await second.waitForTimeout(10_000);
  check((await read(second)).saved_at === before.saved_at, "the second tab does not write");
  await second.evaluate(
    ([key, save]) => localStorage.setItem(key, JSON.stringify({ ...save, saved_at: save.saved_at - 3600 })),
    [KEY, before],
  );
  await second.close();

  const again = await open();
  await saved(again, before.saved_at);
  const gained = (await read(again)).game.slept - before.game.slept;
  check(gained >= 3599 && gained < 3900, `an hour away is played out (${gained.toFixed()} s)`);

  const devtools = await context.newCDPSession(again);
  const { installabilityErrors } = await devtools.send("Page.getInstallabilityErrors");
  // The test has no profile of its own, which Chrome takes for a private window.
  const missing = installabilityErrors.filter(({ errorId }) => errorId !== "in-incognito");
  check(missing.length === 0, `it can be installed ${JSON.stringify(missing)}`);
  await again.evaluate(() => navigator.serviceWorker.ready.then(() => undefined));
  await again.close();

  const silent = await browser.newContext();
  await silent.addInitScript(() => delete window.AudioContext);
  const quiet = await open(silent);
  check(await quiet.evaluate(() => !window.AudioContext), "and that without sound");
  await silent.close();

  // A browser that keeps no version is told what went wrong.
  update = "broken";
  const fresh = await browser.newContext();
  const lost = await fresh.newPage();
  await lost.goto(address);
  await lost.waitForFunction(() => !document.getElementById("broken").hidden, null, PATIENCE);
  check(await lost.evaluate(() => document.getElementById("problem").hidden), "a download that breaks off is said to");
  await fresh.close();
  update = "none";

  // The worker keeps this version now, and gives it while the next one cannot be had.
  for (const kind of ["broken", "stalling"]) {
    update = kind;
    const kept = await open();
    check(await kept.evaluate(() => document.getElementById("broken").hidden), `an update that is ${kind} leaves the kept version`);
    await kept.close();
  }

  // A later version that played, while the worker of this one was still in charge, wrote the
  // save. When its program then breaks off, it plays from what it kept, and never this one.
  update = "later";
  const newer = await open();
  check(await newer.evaluate((later) => window.eternalSleepVersion === later, LATER), "a later version plays");
  await newer.close();
  update = "broken";
  const own = await open();
  const version = await own.evaluate(() => window.eternalSleepVersion);
  check(version === LATER, `and plays again from what it kept (${version})`);
  await own.close();
  update = "none";

  server.close();
  server.closeAllConnections();
  const last = Date.now() / 1000;
  const offline = await open();
  // The page that the worker of this version keeps is this version's, but the later one wrote the save.
  const away = await offline.evaluate(() => window.eternalSleepVersion);
  check(away === LATER, `without a connection the later version plays (${away})`);
  check(await offline.evaluate(() => window.eternalSleepAlone), "without a connection it has the save to itself");
  await saved(offline, last);
  check((await read(offline)).game.slept > before.game.slept + 3599, "and goes on from it");
};

server.listen(0, "127.0.0.1", async () => {
  let browser;
  try {
    browser = await chromium.launch({
      channel: "chrome",
      args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
    });
    await run(browser, `http://127.0.0.1:${server.address().port}/`);
  } catch (error) {
    console.error(error);
    process.exitCode = 1;
  } finally {
    await browser?.close();
    server.close();
  }
});
