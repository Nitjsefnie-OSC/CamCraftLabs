// The Labs fox on the built site (CamCraftLabs#1494). Every page is read: it has the fox in the top bar and as its tab
// icon, and both names lead to a file. Then one page of each kind (its policy, its depth, its own look) is opened in
// headless Chrome: both pictures load under the page's policy, and the bar is no higher than without the fox. The home
// page: the big picture beside the introduction on a desktop, below it on a phone, the tools on the first screen of a
// desktop, no sideways scrolling. CI uploads the pictures, light and dark, at 390 and 1440 px.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/brand-test.mjs <site-dir> <picture-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, readdir, readFile, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { dirname, extname, join, normalize, resolve, sep } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".mjs": "text/javascript",
  ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".json": "application/json" };
const SIZES = [{ width: 390, height: 844 }, { width: 1440, height: 900 }];
const PICTURES = { "index.html": "home", "machinability/index.html": "tool", "docs/guide/de/index.html": "docs-de" };

function serve(dir) {
  const root = resolve(dir);
  const server = createServer(async (req, res) => {
    const path = decodeURIComponent(new URL(req.url, "http://x").pathname);
    let file = normalize(join(root, path));
    if (file !== root && !file.startsWith(root + sep)) return res.writeHead(403).end();
    if (path.endsWith("/")) file = join(file, "index.html");
    try {
      const body = await readFile(file);
      res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream" }).end(body);
    } catch {
      res.writeHead(404).end();
    }
  });
  return new Promise((ok) => server.listen(0, "127.0.0.1", () => ok(server)));
}

// Reads every page. Returns one page of each kind: kind -> its path.
async function readAll(dir) {
  const pages = (await readdir(dir, { recursive: true })).filter((f) => f.endsWith(".html")).map((f) => f.replaceAll("\\", "/")).sort();
  assert.ok(pages.length > 10, `${pages.length} pages in ${dir}`);
  const files = new Set();
  const kinds = new Map();
  for (const page of pages) {
    const html = await readFile(join(dir, page), "utf8");
    const logos = [...html.matchAll(/<img class="labs-logo" src="([^"?]+)\?v=[0-9a-f]{12}"[^>]* alt="">/g)];
    const icons = [...html.matchAll(/<link\b[^>]*\brel="(?:shortcut )?icon"[^>]*>/g)];
    assert.equal(logos.length, 1, `${page}: the fox in the bar`);
    assert.equal(icons.length, 1, `${page}: the tab icon`);
    const icon = icons[0][0].match(/href="([^"?]+)\?v=[0-9a-f]{12}"/)?.[1];
    assert.ok(icon, `${page}: the tab icon has no version`);
    for (const name of [logos[0][1], icon]) files.add(join(dir, dirname(page), name));
    if (/http-equiv="refresh"/.test(html)) continue; // an old address: the browser goes on at once, to a page read here
    const policy = html.match(/http-equiv="Content-Security-Policy" content="([^"]*)"/)?.[1] ?? "";
    const own = html.match(/<html\b[^>]*?( data-labs-\w+)?>/)?.[1] ?? "";
    const kind = [policy, own, page.split("/").length, own === " data-labs-tool" ? page : ""].join("|");
    if (!kinds.has(kind) || page in PICTURES) kinds.set(page in PICTURES ? page : kind, page);
  }
  for (const page of Object.keys(PICTURES)) assert.ok(pages.includes(page), `no page ${page}`);
  assert.equal(files.size, 2, `one file for each picture: ${[...files].join(", ")}`);
  for (const file of files) assert.ok((await stat(file)).size > 0, file);
  console.log(`brand: ${pages.length} pages have the fox and the tab icon`);
  return [...new Set(kinds.values())];
}

// Runs in the page.
async function look() {
  const loads = (src) => new Promise((ok) => {
    const i = new Image();
    i.onload = () => ok(i.naturalWidth > 0);
    i.onerror = () => ok(false);
    i.src = src;
  });
  const box = (e) => {
    if (!e) return null;
    const { left, right, top, bottom, width, height } = e.getBoundingClientRect();
    return { left, right, top, bottom, width, height };
  };
  const bar = document.getElementById("labs-bar");
  const logo = bar.querySelector(".labs-logo");
  const s = {
    logo: logo.complete && logo.naturalWidth > 0, icon: await loads(document.querySelector('link[rel="icon"]').href),
    size: box(logo), bar: box(bar).height, wide: document.documentElement.scrollWidth, blocked: window.blocked,
    big: box(document.querySelector(".home-top img")), bigLoaded: document.querySelector(".home-top img")?.naturalWidth > 0,
    lead: box(document.querySelector(".lead")), tools: box(document.querySelector("a.tool")),
  };
  logo.style.display = "none";
  s.without = box(bar).height;
  logo.style.display = "";
  return s;
}

function check(s, at, width, height) {
  assert.ok(s.logo, `${at}: the fox in the bar did not load`);
  assert.ok(s.icon, `${at}: the tab icon did not load`);
  assert.deepEqual(s.blocked.filter((b) => b.startsWith("img-src")), [], `${at}: blocked by the policy`);
  assert.ok(Math.abs(s.size.width - 28) < 0.5 && Math.abs(s.size.height - 28) < 0.5, `${at}: the fox is ${s.size.width} x ${s.size.height} px`);
  assert.ok(s.bar <= s.without + 0.5, `${at}: the fox makes the bar higher: ${s.bar} px, without it ${s.without} px`);
}

function checkHome(s, at, width, height) {
  assert.ok(s.bigLoaded, `${at}: the big picture did not load`);
  assert.ok(s.wide <= width, `${at}: the page scrolls sideways: ${s.wide} px`);
  if (width < 600) {
    assert.ok(Math.abs(s.big.width - 260) < 1 && s.big.top >= s.lead.bottom, `${at}: the big picture stands below the introduction, 260 px wide`);
  } else {
    assert.ok(s.big.left >= s.lead.right && s.big.top < s.lead.bottom, `${at}: the big picture stands beside the introduction`);
    assert.ok(s.tools.bottom < height, `${at}: the first tool is below the first screen (${s.tools.bottom} px)`);
  }
}

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir && out, "usage: node scripts/site/brand-test.mjs <site-dir> <picture-dir> [--chrome <path>]");
  const given = argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH;
  const kinds = await readAll(dir);
  await mkdir(out, { recursive: true });
  const server = await serve(dir);
  const browser = await launch(findChrome(given));
  try {
    const { ws, api } = await connect(browser);
    const loads = [];
    api.on((m) => m.method === "Page.loadEventFired" && loads.shift()?.());
    await api.send("Page.enable");
    await api.send("Page.addScriptToEvaluateOnNewDocument", {
      source: "window.blocked = []; document.addEventListener('securitypolicyviolation', (e) => window.blocked.push(e.effectiveDirective + ' ' + e.blockedURI));",
    });
    for (const page of kinds) {
      for (const { width, height } of SIZES) {
        for (const scheme of page in PICTURES ? ["light", "dark"] : ["light"]) {
          const at = `/${page} ${width} px ${scheme}`;
          await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
          await api.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: width < 600 });
          const loaded = new Promise((ok) => loads.push(ok));
          await api.send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/${page}` });
          await Promise.race([loaded, sleep(15_000)]);
          const { result, exceptionDetails } = await api.send("Runtime.evaluate", { expression: `(${look})()`, returnByValue: true, awaitPromise: true });
          assert.ok(!exceptionDetails, `${at}: ${exceptionDetails?.exception?.description}`);
          if (page in PICTURES) {
            const shot = await api.send("Page.captureScreenshot", { format: "png" });
            await writeFile(join(out, `${PICTURES[page]}-${width}-${scheme}.png`), Buffer.from(shot.data, "base64"));
          }
          check(result.value, at, width, height);
          if (page === "index.html") checkHome(result.value, at, width, height);
        }
      }
      console.log(`brand: /${page}: both pictures load`);
    }
    ws.close();
  } finally {
    await close(browser);
    server.close();
  }
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`brand: ${e.message}`);
  process.exit(1);
});
