import assert from "node:assert/strict";
import { once } from "node:events";
import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { extname, join } from "node:path";

const [web, sdk, option] = process.argv.slice(2);
const prefix = "/play/gizlet.io/idy/tidepost-rush/local/";
const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".wasm": "application/wasm" };
const host = `<!doctype html>
<meta charset="utf-8"><title>Tidepost Rush player check</title>
<style>body { margin: 0 } iframe { display: block; width: 100vw; height: 100vh; border: 0; pointer-events: none }</style>
<iframe title="Tidepost Rush" sandbox="allow-scripts allow-pointer-lock" tabindex="-1" allow="autoplay"></iframe>
<script type="module">
  import { connectFrame } from "/sdk/input/1.js";
  const game = document.querySelector("iframe");
  connectFrame(game, {
    config: { version: 1, keyboard: { a: ["Enter", "KeyM"] } },
    storage: {
      load: () => Object.fromEntries(Object.entries(localStorage)),
      save(key, value) {
        if (value === null) localStorage.removeItem(key);
        else localStorage.setItem(key, value);
      },
    },
  });
  game.src = "${prefix}index.html";
</script>`;

assert(existsSync(join(sdk, "index.js")), `Missing gizlet-input SDK in ${sdk}`);
const server = createServer((request, response) => {
  const url = new URL(request.url, origin);
  const path = url.pathname;
  response.setHeader("Cache-Control", "no-store");
  if (path === "/player") {
    response.writeHead(200, { "Content-Type": "text/html" }).end(host);
    return;
  }
  const hosted = path.startsWith(prefix);
  const input = path.startsWith("/sdk/input/");
  let file = path.slice(hosted ? prefix.length : input ? "/sdk/input/".length : 1) || "index.html";
  if (input && file === "1.js") file = "index.js";
  const source = join(input ? sdk : web, file);
  if (!/^[\w.-]+$/.test(file) || !statSync(source, { throwIfNoEntry: false })?.isFile()) {
    response.writeHead(404).end();
    return;
  }
  if (hosted) {
    response.setHeader("Content-Security-Policy", [
      "sandbox allow-scripts allow-pointer-lock",
      `default-src ${origin} data: blob:`,
      `script-src ${origin} blob: 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'`,
      `style-src ${origin} 'unsafe-inline'`,
      "base-uri 'none'", "form-action 'none'",
    ].join("; "));
  }
  response.writeHead(200, {
    "Access-Control-Allow-Origin": "*",
    "Content-Type": types[extname(file)] ?? "application/octet-stream",
    "Content-Length": statSync(source).size,
  });
  createReadStream(source).pipe(response);
});

async function check(browser, hosted) {
  const mode = hosted ? "hosted" : "standalone";
  const page = await browser.newPage({
    viewport: hosted ? { width: 640, height: 480 } : { width: 560, height: 700 },
    deviceScaleFactor: hosted ? 1 : 2,
    locale: hosted ? "en-US" : "zh-CN",
  });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => {
    if (message.type() === "error" || /panic|failed to load|failed to compile/i.test(message.text())) {
      errors.push(message.text());
    }
  });
  page.on("response", response => {
    if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
  });
  const snapshot = async label => {
    if (process.env.TIDE_WEB_SCREENSHOTS) {
      await page.screenshot({ path: join(process.env.TIDE_WEB_SCREENSHOTS, `${mode}-${label}.png`), scale: "css" });
    }
  };
  const frames = () => page.evaluate(() => new Promise(done =>
    requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(done)))));
  const press = async key => {
    await page.keyboard.press(key);
    await frames();
  };
  const saved = async (chinese, music) => {
    await page.waitForFunction(([language, enabled]) => {
      const value = localStorage.getItem("tidepost-rush");
      return value?.split(" ").slice(1, 3).join(" ") === `${language} ${enabled}`;
    }, [chinese, music], { timeout: 6000 });
  };
  const screen = async (width, height) => {
    const frame = hosted ? await page.locator("iframe").elementHandle().then(handle => handle.contentFrame())
                         : page.mainFrame();
    await frame.waitForFunction(([expectedWidth, expectedHeight]) => {
      const canvas = document.querySelector("canvas");
      return document.querySelector("#status")?.hidden && window.gizletInput?.active()
        && canvas.width === expectedWidth && canvas.height === expectedHeight
        && window.gizletViewport.pixelWidth === expectedWidth && window.gizletViewport.pixelHeight === expectedHeight;
    }, [width, height], { timeout: 20000 });
    assert.equal(await frame.evaluate(() => window.gizletInput.hosted), hosted);
    assert.equal(await frame.evaluate(() => document.querySelector("#keys").offsetWidth === 0), hosted);
    assert(await frame.evaluate(() => Boolean(document.querySelector("canvas").getContext("webgl2"))));
    if (hosted) assert.equal(await frame.evaluate(() => window.origin), "null");
    await frames();
  };
  try {
    await page.goto(origin + (hosted ? "/player" : "/"));
    await screen(...(hosted ? [640, 480] : [1024, 576]));
    await snapshot("title");
    if (hosted) {
      await page.setViewportSize({ width: 1024, height: 768 });
      await screen(1024, 768);
      await page.setViewportSize({ width: 960, height: 540 });
      await screen(960, 540);
    } else {
      await page.locator("#keys").click();
      assert.match(await page.locator('[data-button="a"] kbd').innerText(), /K/);
      await snapshot("keys");
      await page.locator("#keys").click();
    }
    await press("KeyO");
    await saved(hosted, true);
    await press("Enter");
    await page.keyboard.down("ArrowUp");
    await press("Enter");
    await press("KeyJ");
    await page.keyboard.up("ArrowUp");
    await snapshot("route");
    await press("KeyP");
    await snapshot("pause");
    await press("KeyP");
    await press("ArrowRight");
    await snapshot("resumed");
    await press("KeyP");
    await press("ArrowDown");
    if (hosted) await press("KeyM");
    else await page.locator('[data-button="a"]').click();
    await saved(hosted, false);
    await press("KeyP");
    await page.reload();
    await screen(...(hosted ? [960, 540] : [1024, 576]));
    await press("KeyO");
    await saved(!hosted, false);
    assert.deepEqual(errors, []);
    console.log(`${mode} passed — WebGL 2, controls, language, Enter, pause, resume, save and reload`);
  } catch (error) {
    console.error(`${mode} failed`, ...errors);
    await snapshot("failure");
    throw error;
  } finally {
    await page.close();
  }
}

server.listen(0, "127.0.0.1");
await once(server, "listening");
const origin = `http://127.0.0.1:${server.address().port}`;
if (option === "--serve") {
  console.log(`Standalone ${origin}/\nPlayer ${origin}/player`);
} else {
  let browser;
  try {
    const require = createRequire(import.meta.url);
    const { chromium } = require("playwright");
    browser = await chromium.launch({ args: ["--enable-unsafe-swiftshader"] });
    await check(browser, false);
    await check(browser, true);
  } finally {
    await browser?.close();
    server.close();
  }
}
