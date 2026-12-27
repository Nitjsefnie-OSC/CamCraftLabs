// The shared top bar in headless Chrome (CamCraftLabs#1457), on each page that it links to, the home page and a page
// below a tool: at 375, 768, 980 and 1400 px, at 100 and 150 % zoom, light and dark. The tools are seen wherever they
// fit on two lines, and fold up only where they do not; the open tool is marked, also when folded; nothing is cut off,
// and the bar does not make the page wider. Then the same with larger text. CI uploads the pictures.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/topbar-test.mjs <site-dir> <picture-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".mjs": "text/javascript",
  ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".json": "application/json" };
const WIDTHS = [375, 768, 980, 1400];
const ZOOMS = [1, 1.5];
const PICTURES = ["", "nc2sc/", "pdf2sc/", "machinability/"];
const BELOW = "machinability/examples/"; // a page below a tool: the tool is marked there too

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

// Runs in the page: what is seen of the bar.
function look() {
  const bar = document.getElementById("labs-bar");
  const list = document.getElementById("labs-tools");
  const menu = document.getElementById("labs-menu");
  const here = bar.querySelector(".labs-here");
  const seen = (e) => !!e && e.getClientRects().length > 0 && getComputedStyle(e).visibility === "visible";
  const box = bar.getBoundingClientRect();
  const cut = [...bar.querySelectorAll("a, button, .labs-here, .labs-group-name")].filter(seen).filter((e) => {
    const r = e.getBoundingClientRect();
    return r.left < box.left - 0.5 || r.right > box.right + 0.5 || (getComputedStyle(e).display !== "inline" && e.scrollWidth > e.clientWidth + 1);
  }).map((e) => e.textContent.trim());
  const links = [...list.querySelectorAll("a")];
  const mark = list.querySelector("[aria-current]");
  const line = mark && getComputedStyle(mark);
  const s = {
    folded: list.classList.contains("labs-folded"), cut, links: links.filter(seen).length, all: links.length,
    inside: box.left >= 0 && box.right <= document.documentElement.clientWidth + 0.5,
    button: seen(menu) ? menu.textContent.trim() : null, sign: seen(menu.querySelector("svg")),
    expanded: menu.getAttribute("aria-expanded"), here: seen(here) ? here.textContent : null, current: mark?.textContent ?? null,
    marked: seen(mark) && parseFloat(line.borderBottomWidth) > 0 && line.borderBottomColor !== "rgba(0, 0, 0, 0)",
    beside: seen(here) && here.getBoundingClientRect().left >= menu.getBoundingClientRect().right
      && here.getBoundingClientRect().top < menu.getBoundingClientRect().bottom,
    wide: document.documentElement.scrollWidth,
  };
  bar.style.display = "none";
  s.without = document.documentElement.scrollWidth;
  bar.style.display = "";
  list.classList.remove("labs-folded");
  s.needs = new Set(links.map((a) => Math.round(a.getBoundingClientRect().top))).size;
  list.classList.toggle("labs-folded", s.folded);
  return s;
}

function check(s, at) {
  assert.deepEqual(s.cut, [], `${at}: cut off`);
  assert.ok(s.inside, `${at}: the bar is wider than the window`);
  assert.ok(s.wide <= s.without, `${at}: the bar pushes the page sideways: ${s.wide} px, without it ${s.without} px`);
  assert.equal(s.folded, s.needs > 2, `${at}: folded ${s.folded}, but the tools need ${s.needs} line(s)`);
  if (!s.folded) {
    assert.deepEqual([s.links, s.button, s.here], [s.all, null, null], `${at}: every tool is seen, with no button`);
    assert.ok(s.current === null || s.marked, `${at}: the open tool is not marked`);
  }
}

// Every page in one colour scheme, in a browser of its own.
async function bars(chrome, base, out, scheme) {
  const browser = await launch(chrome);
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
    const frames = () => run("new Promise((ok) => { let n = 4; const next = () => (n-- ? requestAnimationFrame(next) : ok()); next(); })");
    // Zoom as a browser does it: fewer CSS px in the same window, each drawn larger.
    const size = async (width, zoom) => {
      await api.send("Emulation.setDeviceMetricsOverride",
        { width: Math.round(width / zoom), height: Math.round(900 / zoom), deviceScaleFactor: zoom, mobile: false });
      await frames();
    };
    const open = async (path) => {
      const loaded = new Promise((ok) => loads.push(ok));
      await api.send("Page.navigate", { url: base + path });
      await Promise.race([loaded, sleep(15_000)]);
      assert.ok(await run("!!document.getElementById('labs-bar')"), `/${path} has no top bar`);
      await frames();
    };
    const nameOf = (path) => path.replaceAll("/", "") || "home";
    const picture = async (name) => {
      const shot = await api.send("Page.captureScreenshot", { format: "png" });
      await writeFile(join(out, `${name}.png`), Buffer.from(shot.data, "base64"));
    };
    const press = async () => {
      await run("document.getElementById('labs-menu').click()");
      await frames();
    };
    await size(1400, 1);
    await open("");
    const links = await run(`[...document.querySelectorAll("#labs-tools a")].map((a) => a.href)`);
    const linked = links.filter((h) => h.startsWith(base)).map((h) => h.slice(base.length));
    assert.ok(linked.length >= 10, `${linked.length} pages in the bar`);
    await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    for (const path of ["", ...linked, BELOW]) {
      const folds = [];
      for (const width of WIDTHS) {
        for (const zoom of ZOOMS) {
          const at = `/${path} ${width} px ${zoom * 100} % ${scheme}`;
          const name = `${nameOf(path)}-${width}-${zoom * 100}-${scheme}`;
          await size(width, zoom);
          if (zoom === 1) await open(path); // then zoomed while it is open
          const s = await run(`(${look})()`);
          if (PICTURES.includes(path)) await picture(name);
          check(s, at);
          assert.equal(s.current === null, path === "", `${at}: the open tool in the list: ${s.current}`);
          if (width >= 768 && zoom === 1) assert.ok(!s.folded, `${at}: the tools are folded up`);
          if (!s.folded) continue;
          folds.push(`${width} px ${zoom * 100} %`);
          assert.deepEqual([s.links, s.button, s.sign, s.expanded], [0, "All tools", true, "false"], `${at}: the button`);
          assert.equal(s.here, s.current && `Open now: ${s.current}`, `${at}: the name of the open tool`);
          assert.ok(s.beside || !s.current, `${at}: the name does not stand beside the button`);
          await press();
          const o = await run(`(${look})()`);
          if (PICTURES.includes(path)) await picture(`${name}-open`);
          check(o, `${at}, open`);
          assert.deepEqual([o.links, o.expanded], [o.all, "true"], `${at}: the button opens the list`);
          await press();
        }
      }
      console.log(`topbar: /${path} ${scheme}: ok, folded at ${folds.join(", ") || "no width"}`);
    }
    // Larger text, as set in the browser: 24 px in place of 16. A width in rem would be half as much again.
    await api.send("Page.setFontSizes", { fontSizes: { standard: 24 } });
    for (const path of ["", "pdf2sc/"]) {
      for (const width of [980, 1150]) {
        const at = `/${path} ${width} px, larger text, ${scheme}`;
        await size(width, 1);
        await open(path);
        assert.equal(await run("getComputedStyle(document.documentElement).fontSize"), "24px");
        const s = await run(`(${look})()`);
        await picture(`${nameOf(path)}-${width}-larger-text-${scheme}`);
        check(s, at);
        assert.ok(!s.folded, `${at}: the tools are folded up`);
        console.log(`topbar: ${at}: ok`);
      }
    }
    ws.close();
  } finally {
    await close(browser);
  }
}

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir && out, "usage: node scripts/site/topbar-test.mjs <site-dir> <picture-dir> [--chrome <path>]");
  const given = argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH;
  await mkdir(out, { recursive: true });
  const server = await serve(dir);
  const base = `http://127.0.0.1:${server.address().port}/`;
  try {
    const chrome = findChrome(given);
    const done = await Promise.allSettled(["light", "dark"].map((scheme) => bars(chrome, base, out, scheme)));
    const failed = done.find((d) => d.status === "rejected");
    if (failed) throw failed.reason;
  } finally {
    server.close();
  }
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`topbar: ${e.message}`);
  process.exit(1);
});
