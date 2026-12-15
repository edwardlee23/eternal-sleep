// Opens the built page in a browser without a window, and fails unless the game starts,
// saves, counts time away after a reload, and leaves the save alone in a second tab.
//   node web/smoke.cjs dist picture.png
// It needs the npm package playwright-core and an installed Chrome.
const fs = require("node:fs");
const http = require("node:http");
const path = require("node:path");
const { chromium } = require("playwright-core");

const [folder, picture] = process.argv.slice(2);
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm" };
const KEY = "eternal-sleep/save.json";
// Without a graphics card a frame can take seconds.
const PATIENCE = { timeout: 180_000 };

const server = http.createServer((request, answer) => {
  const name = path.basename(new URL(request.url, "http://localhost").pathname) || "index.html";
  fs.readFile(path.join(folder, name), (error, content) => {
    answer.writeHead(error ? 404 : 200, { "content-type": TYPES[path.extname(name)] ?? "text/plain" });
    answer.end(error ? "" : content);
  });
});

const check = (holds, what) => {
  if (!holds) throw new Error(`not so: ${what}`);
  console.log(`ok: ${what}`);
};

const run = async (browser, address) => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 720 } });
  const open = async () => {
    const page = await context.newPage();
    page.on("pageerror", (error) => console.log(`page: ${error}`));
    page.on("console", (line) => line.type() === "error" && console.log(`page: ${line.text()}`));
    await page.goto(address);
    await page.waitForFunction(
      () => document.getElementById("loading").hidden || !document.getElementById("problem").hidden,
      null,
      PATIENCE,
    );
    check(await page.evaluate(() => document.getElementById("problem").hidden), "the game starts");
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
