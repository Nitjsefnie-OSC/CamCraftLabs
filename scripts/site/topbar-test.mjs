// The shared top bar on every page of the built site (CamCraftLabs#1457): at 375, 768, 980 and 1400 px
// wide, at 100 and 150 % zoom, light and dark, the tools show in the bar whenever two lines of them
// fit, they fold into the button only where two lines are not enough (a phone), the button says what
// it is and has a sign, the open page is marked in the list and its name stands beside the button when
// folded, nothing is cut off, and the bar does not push the page sideways. CI runs it after the site
// build and uploads the pictures.
// 150 % zoom is emulated as the layout it makes: browser zoom scales the CSS pixel, so the layout is
// that of a viewport of width/1.5 CSS px. Original code over headless Chrome's DevTools protocol;
// no npm packages: Node 22+.
//
// Usage: node scripts/site/topbar-test.mjs <site-dir> <picture-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".png": "image/png", ".svg": "image/svg+xml" };
const FOLD_BELOW = 544; // CSS px: 34rem, the width under which two lines of the tools are not enough (topbar.css)
// One page of every kind of the site: the index, a live tool, the page with its own theme, a page below
// its tool, the docs, the glossary, the plugins, the support page, and the pages of the two tools of
// another repository (stand-ins in a pull request build carry the bar all the same).
const PAGES = [
  ["", "index", ""],
  ["nclint-web/", "nclint-web", "nc-lint"],
  ["machinability/", "machinability", "machinability"],
  ["machinability/examples/", "example", "machinability"],
  ["docs/", "docs", "translations"],
  ["docs/glossary/", "glossary", "glossary"],
  ["plugins/", "plugins", "plugins"],
  ["support/", "support", "support"],
  ["nc2sc/", "nc2sc", "nc2sc"],
  ["pdf2sc/", "pdf2sc", "pdf2sc"],
];
const SIZES = [375, 768, 980, 1400].flatMap((width) => [[width, 1], [width, 1.5]]);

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

// Runs in the page: the bar as the reader meets it.
function look() {
  const seen = (e) => e.getBoundingClientRect().height > 0;
  const box = (e) => {
    const r = e.getBoundingClientRect();
    return { left: r.left, right: r.right, width: r.width };
  };
  const tools = document.getElementById("labs-tools");
  const groups = [...tools.querySelectorAll(".labs-group")];
  return {
    wide: document.documentElement.scrollWidth,
    vw: window.innerWidth,
    folded: seen(document.querySelector(".labs-fold")),
    menu: seen(document.getElementById("labs-menu")),
    text: document.getElementById("labs-menu").textContent.trim(),
    open: document.getElementById("labs-menu").getAttribute("aria-expanded"),
    tools: seen(tools),
    links: [...tools.querySelectorAll("a")].filter(seen).map(box),
    rows: new Set(groups.filter(seen).map((g) => Math.round(g.getBoundingClientRect().top))).size,
    bar: [...document.querySelectorAll("#labs-bar a, #labs-bar button")].filter(seen).map(box),
    current: tools.querySelector("a[aria-current]")?.textContent ?? "",
    marks: tools.querySelectorAll("a[aria-current]").length,
    sign: !!document.querySelector("#labs-menu .labs-sign"),
    marked: (() => {
      const a = tools.querySelector("a[aria-current]");
      return a ? Number(getComputedStyle(a).fontWeight) : 0;
    })(),
    name: document.getElementById("labs-current").textContent,
    nameSeen: seen(document.getElementById("labs-current")),
  };
}

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir && out, "usage: node scripts/site/topbar-test.mjs <site-dir> <picture-dir> [--chrome <path>]");
  const given = argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH;
  await mkdir(out, { recursive: true });
  const server = await serve(dir);
  const browser = await launch(findChrome(given));
  try {
    const { ws, api } = await connect(browser);
    const loads = [];
    api.on((m) => m.method === "Page.loadEventFired" && loads.shift()?.());
    await api.send("Page.enable");
    const run = async (expression) => {
      const { result, exceptionDetails } = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      assert.ok(!exceptionDetails, exceptionDetails?.exception?.description);
      return result.value;
    };
    const open = async (url) => {
      const loaded = new Promise((ok) => loads.push(ok));
      await api.send("Page.navigate", { url });
      await Promise.race([loaded, sleep(20_000)]);
    };
    const picture = async (name, width) => {
      const clip = { x: 0, y: 0, width, height: 560, scale: 1 };
      const shot = await api.send("Page.captureScreenshot", { format: "png", clip });
      await writeFile(join(out, `${name}.png`), Buffer.from(shot.data, "base64"));
    };
    const check = (at, what, page, fold, current) => {
      const where = `${what} at ${at}`;
      assert.ok(page.wide <= page.vw, `${where}: the page scrolls sideways: ${page.wide} px wide`);
      assert.ok(page.bar.every((b) => b.left >= 0 && b.right <= page.vw), `${where}: the bar is cut off: ${JSON.stringify(page.bar)}`);
      assert.equal(page.folded, fold, `${where}: the tools ${fold ? "" : "not "}folded`);
      assert.equal(page.marks, current ? 1 : 0, `${where}: ${page.marks} marks of the open page in the list`);
      assert.equal(page.sign, true, `${where}: the button has no sign that it opens`);
      if (current) assert.ok(page.marked >= 600, `${where}: the open page is not marked in the list (weight ${page.marked})`);
      if (fold) {
        assert.ok(page.menu && page.text.startsWith("All tools"), `${where}: the button does not say what it is: ${JSON.stringify(page.text)}`);
        assert.equal(page.tools, false, `${where}: the list is open before the button is pressed`);
        assert.equal(page.nameSeen, !!current, `${where}: the name of the open page beside the button`);
        assert.equal(page.name, current, `${where}: the name beside the button is not the open page`);
      } else {
        assert.equal(page.menu, false, `${where}: the button shows while the tools do`);
        assert.ok(page.tools && page.links.length >= 11, `${where}: ${page.links.length} tool links in the bar`);
        assert.ok(page.links.every((l) => l.right <= page.vw), `${where}: a tool link is cut off`);
        assert.ok(page.rows <= 2, `${where}: the tools take ${page.rows} lines, more than the two they may`);
      }
    };
    for (const scheme of ["light", "dark"]) {
      await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      for (const [width, zoom] of SIZES) {
        const cssWidth = Math.round(width / zoom);
        await api.send("Emulation.setDeviceMetricsOverride", { width: cssWidth, height: 900, deviceScaleFactor: 1, mobile: cssWidth < 600 });
        for (const [path, name, current] of PAGES) {
          const at = `${name} ${width} px at ${zoom * 100} % ${scheme}`;
          await open(`http://127.0.0.1:${server.address().port}/${path}`);
          const page = await run(`(${look})()`);
          const fold = cssWidth < FOLD_BELOW;
          try {
            check(at, name, page, fold, current);
            if (fold) {
              await run("document.getElementById('labs-menu').click()");
              const opened = await run(`(${look})()`);
              assert.equal(opened.open, "true", `${at}: the button does not say it opened`);
              assert.ok(opened.tools && opened.links.length >= 11, `${at}: the list did not open`);
              assert.ok(opened.links.every((l) => l.left >= 0 && l.right <= opened.vw), `${at}: the open list is cut off`);
              assert.ok(opened.wide <= opened.vw, `${at}: the open list scrolls the page sideways`);
              await run("document.getElementById('labs-menu').click()");
            }
            if (name === "index" || name === "pdf2sc") await picture(`topbar-${name}-${cssWidth}-${scheme}`, cssWidth);
          } catch (e) {
            await picture(`FAILED-${name}-${cssWidth}-${scheme}`, cssWidth).catch(() => {});
            throw e;
          }
          console.log(`topbar: ${at} ok`);
        }
      }
    }
    ws.close();
  } finally {
    await close(browser);
    server.close();
  }
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`topbar: ${e.stack}`);
  process.exit(1);
});
