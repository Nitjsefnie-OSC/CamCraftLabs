// The pictures at the top of the tool pages and the small pictures of the home page on a phone
// (CamCraftLabs#1490): every page shows its picture, does not scroll sideways, and the button that
// starts the tool stays in view without scrolling; in a dark setting the picture follows the dark
// palette. CI runs it after the site build and uploads the pictures.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/hero-phone-test.mjs <site-dir> <picture-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

const WIDTH = 360;
const HEIGHT = 740;
const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".svg": "image/svg+xml" };
// The page and the control that starts it: the first thing a visitor presses to use the tool.
const PAGES = {
  "nclint-web/": "#control",
  "postcheck-web/": "#control",
  "formulas-web/": "#calc",
  "machinability/": "#drop",
  "moldability/": "#drop",
};

// Runs in the page: what a visitor sees at the top, and the colours of the picture.
function look(start) {
  const box = (e) => {
    const r = e.getBoundingClientRect();
    return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height };
  };
  const name = (e) => `${e.tagName.toLowerCase()}${e.id ? "#" + e.id : ""}${e.className && typeof e.className === "string" ? "." + e.className.trim().split(/\s+/).join(".") : ""}`;
  const inner = window.innerWidth;
  const de = document.documentElement;
  const wide = de.scrollWidth;
  const all = [...document.querySelectorAll("body *")];
  // What reaches past the window: the elements whose right edge is beyond the viewport, so a
  // failure names the cause instead of only the width.
  const over = wide > inner
    ? all.filter((e) => e.getBoundingClientRect().right > inner + 0.5).slice(0, 8).map((e) => `${name(e)} right=${Math.round(e.getBoundingClientRect().right)}`)
    : [];
  // What overflows its own box: the element whose content (text, a pseudo element) is wider than
  // the element, whether or not the element itself fits the window.
  const inside = wide > inner
    ? all.filter((e) => e.clientWidth > 0 && e.scrollWidth > e.clientWidth + 1).slice(0, 8)
        .map((e) => `${name(e)} content ${Math.round(e.scrollWidth)} in ${Math.round(e.clientWidth)}`)
    : [];
  // The text that reaches past the window, word for word.
  const badText = [];
  if (wide > inner) {
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const range = document.createRange();
    let node;
    while ((node = walker.nextNode()) && badText.length < 6) {
      const text = node.textContent;
      if (!text.trim()) continue;
      range.selectNodeContents(node);
      for (const r of range.getClientRects()) {
        if (r.right > inner + 0.5) {
          badText.push(`${node.parentElement ? name(node.parentElement) : "?"} "${text.trim().slice(0, 40)}" right=${Math.round(r.right)}`);
          break;
        }
      }
    }
  }
  // The build commit of the banner: one long word in a monospace font, the usual place a page
  // grows past a phone.
  const code = document.querySelector(".labs-banner code");
  const banner = code
    ? {
        text: code.textContent.trim().slice(0, 46),
        font: getComputedStyle(code).fontFamily + " " + getComputedStyle(code).fontSize,
        rects: [...code.getClientRects()].map((r) => `${Math.round(r.left)}..${Math.round(r.right)}`),
        inBox: `${code.parentElement.scrollWidth} in ${code.parentElement.clientWidth}`,
      }
    : null;
  const hero = document.querySelector(".labs-hero");
  const btn = document.querySelector(start);
  return {
    wide,
    inner,
    client: de.clientWidth,
    bodyWide: document.body.scrollWidth,
    bodyRight: Math.round(box(document.body).right),
    elements: all.length,
    over,
    inside,
    badText,
    banner,
    hero: hero ? box(hero) : null,
    heroBg: hero ? getComputedStyle(hero).backgroundColor : "",
    start: btn ? box(btn) : null,
    thumbs: [...document.querySelectorAll(".labs-thumb")].map(box),
  };
}

// Runs in the page when the width is wrong: the width with the picture hidden, then with the top
// bar hidden, so the failure says which of the two made the page wide.
function probe() {
  const de = document.documentElement;
  const out = {};
  const hero = document.querySelector(".labs-hero");
  if (hero) {
    hero.style.display = "none";
    out.noHero = de.scrollWidth;
    hero.style.display = "";
  }
  const bar = document.getElementById("labs-bar");
  if (bar) {
    bar.style.display = "none";
    out.noBar = de.scrollWidth;
    bar.style.display = "";
  }
  out.again = de.scrollWidth;
  return out;
}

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

// The light and dark ground of --labs-card, as "r, g, b".
function darker(a, b) {
  const num = (s) => (s.match(/[\d.]+/g) ?? []).map(Number);
  const la = num(a), lb = num(b);
  const lum = (c) => 0.299 * (c[0] ?? 255) + 0.587 * (c[1] ?? 255) + 0.114 * (c[2] ?? 255);
  return lum(la) < 128 && lum(lb) < lum(la);
}

// The whole story of a page that scrolls sideways, in one message.
function diagnose(seen, probeResult) {
  return `${seen.wide} px wide, window ${seen.inner} px, client ${seen.client} px, body ${seen.bodyWide} px `
    + `(${seen.elements} elements, body right ${seen.bodyRight}); past the window: ${seen.over.join("; ") || "nothing"}; `
    + `overflowing their own box: ${seen.inside.join("; ") || "nothing"}; text past the window: ${seen.badText.join("; ") || "nothing"}; `
    + `banner code ${seen.banner ? `"${seen.banner.text}" ${seen.banner.font} rects ${seen.banner.rects.join(",")} in ${seen.banner.inBox}` : "none"}; `
    + `hidden: ${JSON.stringify(probeResult)}`;
}

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir && out, "usage: node scripts/site/hero-phone-test.mjs <site-dir> <picture-dir> [--chrome <path>]");
  const given = argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH;
  await mkdir(out, { recursive: true });
  const server = await serve(dir);
  const browser = await launch(findChrome(given));
  const failed = [];
  try {
    const { ws, api } = await connect(browser);
    const loads = [];
    api.on((m) => m.method === "Page.loadEventFired" && loads.shift()?.());
    await api.send("Page.enable");
    await api.send("Emulation.setDeviceMetricsOverride",
      { width: WIDTH, height: HEIGHT, deviceScaleFactor: 2, mobile: true });
    const open = async (path) => {
      const loaded = new Promise((ok) => loads.push(ok));
      await api.send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/${path}` });
      await Promise.race([loaded, sleep(15_000)]);
    };
    const run = async (f, ...args) => {
      const expression = `(${f})(${args.map((a) => JSON.stringify(a)).join(", ")})`;
      const { result, exceptionDetails } = await api.send("Runtime.evaluate", {
        expression, returnByValue: true, awaitPromise: true,
      });
      assert.ok(!exceptionDetails, exceptionDetails?.exception?.description);
      return result.value;
    };
    const picture = async (name) => {
      const shot = await api.send("Page.captureScreenshot",
        { format: "png", captureBeyondViewport: false, clip: { x: 0, y: 0, width: WIDTH, height: HEIGHT, scale: 1 } });
      await writeFile(join(out, `${name}.png`), Buffer.from(shot.data, "base64"));
    };
    const dark = await api.send("Emulation.setEmulatedMedia",
      { features: [{ name: "prefers-color-scheme", value: "dark" }] });
    assert.ok(dark, "media emulation");
    for (const [path, start] of Object.entries(PAGES)) {
      const name = path.replace(/\/$/, "");
      try {
        await open(path);
        const seen = await run(look, start);
        assert.ok(Math.abs(seen.inner - WIDTH) <= 2,
          `${path}: the window is ${seen.inner} px wide, not the ${WIDTH} px asked for (client ${seen.client} px)`);
        if (seen.wide > seen.inner + 1) {
          const probeResult = await run(probe);
          assert.fail(`${path}: it scrolls sideways: ${diagnose(seen, probeResult)}`);
        }
        assert.ok(seen.hero, `${path}: no picture at the top`);
        assert.ok(seen.hero.width > 0 && seen.hero.left >= 0 && seen.hero.right <= WIDTH + 1,
          `${path}: the picture is not in view: ${JSON.stringify(seen.hero)}`);
        assert.ok(seen.hero.top < HEIGHT, `${path}: the picture starts below the fold: ${seen.hero.top}`);
        assert.ok(seen.start, `${path}: no start control ${start}`);
        assert.ok(seen.start.top < HEIGHT && seen.start.bottom > 0,
          `${path}: the start control needs a scroll: ${JSON.stringify(seen.start)}`);
        assert.ok(darker(seen.heroBg, "rgb(31, 31, 31)"),
          `${path}: the picture is not dark in a dark setting: ${seen.heroBg}`);
        await picture(`${name}-dark`);
      } catch (e) {
        failed.push(`${path}: ${e.message}`);
      }
    }
    // The home page: a small picture beside each tool, and nothing sideways.
    try {
      await open("");
      const seen = await run(look, "x");
      assert.ok(seen.wide <= seen.inner + 1, `index: it scrolls sideways: ${diagnose(seen, {})}`);
      assert.equal(seen.thumbs.length, 5, `index: ${seen.thumbs.length} small pictures, 5 wanted`);
      for (const b of seen.thumbs) {
        assert.ok(b.width > 0 && b.left >= 0 && b.right <= WIDTH + 1, `index: a small picture is not in view: ${JSON.stringify(b)}`);
      }
      await picture("home-dark");
    } catch (e) {
      failed.push(`index: ${e.message}`);
    }
    await api.send("Target.closeTarget", { targetId: ws }).catch(() => {});
  } finally {
    await close(browser);
    server.close();
  }
  if (failed.length) {
    for (const f of failed) console.error(`hero-phone: ${f}`);
    throw new Error(`${failed.length} failure(s)`);
  }
  console.log(`hero-phone: ok, pictures in ${out}`);
}

await main(process.argv.slice(2));
