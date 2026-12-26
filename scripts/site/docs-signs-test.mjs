// The drawn order of signs, ranges, points, code words and units on every right-to-left page of the docs
// (CamCraftLabs#768): in Arabic a browser drew "-0.375" as "0.375-". This test does not read the marks that
// docs_signs.py puts in the source. It finds the texts with patterns of its own, asks headless Chrome where it drew each
// character, and wants them from left to right. As a control it takes the marks out of the same pages and measures again:
// each kind of text that a browser turns has to fail then, or the test measures nothing.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+. CI runs it after the site build.
//
// Usage: node scripts/site/docs-signs-test.mjs <site-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

// kind -> [pattern, the smallest number of such texts on all pages, whether a browser turns it with no mark]
const N = String.raw`\d+(?:[.,]\d+)*`;
const KINDS = {
  "minus or plus before a number": [String.raw`(?<![\w.,)\u0590-\u05ff\u200e-])(?:\+/-|[-+\u2212\u00b1])${N}`, 40, true],
  "sign before an axis": [String.raw`(?<![\w)\u0590-\u05ff\u200e-])[-+\u2212\u00b1][XYZABCUVW](?![\w-])`, 10, true],
  "sign after an axis": [String.raw`(?<![\w/])[XYZABCUVW][-+\u2212](?![\w\u0590-\u08ff-])`, 2, true],
  "plus after a number": [String.raw`(?<![\w.,/-])v?${N}\+(?![\w+])`, 2, true],
  range: [String.raw`(?<![\w.,/-])[-\u2212]?${N}(?:\.\.|[-\u2013])[-\u2212]?${N}(?![\w.-])`, 20, true],
  "range or pair of code words": [String.raw`(?<!\w)[GMTHPXYZ#]\d+(?: ?[-\u2013/] ?[GMTHPXYZ#]\d+)+(?!\w)`, 20, true],
  "fraction or values with a slash": [String.raw`(?<![\w.,/])${N}(?: ?/ ?${N})+(?![\w/])`, 40, true],
  "size with x": [String.raw`(?<![\w.,])${N}(?: ?[x\u00d7] ?${N})+(?!\w)`, 20, true],
  point: [String.raw`\([-\u2212]?${N}(?:, ?[-\u2212]?${N}){1,2}\)`, 4, true],
  "value with a unit": [String.raw`(?<![\w.,])${N} ?(?:mm|um|\u00b5m|in|inch|inches|deg|rpm|kW|W|MiB|GB|mm/min|in/min|deg/min|mm/s)(?![\w/])`, 40, true],
  "percent or degrees": [String.raw`(?<![\w.,])${N} ?[%\u00b0](?!\w)`, 5, false],
  "code words": [String.raw`(?<!\w)[GMTHDXYZABCFSRQPIJK][-+\u2212]?${N}(?: [GMTHDXYZABCFSRQPIJK][-+\u2212]?${N})*(?!\w)`, 200, false],
};

// Runs in the page. Each text block as one text, each match as the boxes of its characters.
function measure(kinds, unmark) {
  for (const d of document.querySelectorAll("details")) d.open = true;
  if (unmark) for (const b of document.querySelectorAll("bdi")) b.replaceWith(...b.childNodes);
  document.body.normalize();
  const inline = (e) => getComputedStyle(e).display.startsWith("inline") || getComputedStyle(e).display === "contents";
  const blocks = new Map();
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) {
    const node = walk.currentNode;
    let e = node.parentElement;
    if (e.closest("script, style, svg, pre")) continue; // <pre> is a block of code with a direction of its own
    while (e !== document.body && inline(e)) e = e.parentElement;
    if (!blocks.has(e)) blocks.set(e, []);
    blocks.get(e).push(node);
  }
  const seen = {};
  const wrong = [];
  let hidden = 0;
  const range = document.createRange();
  for (const nodes of blocks.values()) {
    const at = [];
    let text = "";
    for (const node of nodes) {
      for (let i = 0; i < node.data.length; i++) at.push([node, i]);
      text += node.data;
    }
    for (const [kind, pattern] of Object.entries(kinds)) {
      for (const m of text.matchAll(new RegExp(pattern, "gu"))) {
        const boxes = [];
        for (let i = m.index; i < m.index + m[0].length; i++) {
          if (/[\s\u200e\u200f]/.test(text[i])) continue;
          const [node, k] = at[i];
          range.setStart(node, k);
          range.setEnd(node, k + 1);
          const r = range.getBoundingClientRect();
          if (r.width > 0) boxes.push({ c: text[i], x: r.left + r.width / 2, y: r.top + r.height / 2, h: r.height });
        }
        if (boxes.length < 2) {
          hidden += 1;
          continue;
        }
        seen[kind] = (seen[kind] ?? 0) + 1;
        const good = boxes.every((b, i) => {
          if (!i) return true;
          const a = boxes[i - 1];
          return Math.abs(a.y - b.y) > a.h / 2 ? b.y > a.y : b.x > a.x; // a new line is lower down
        });
        if (good) continue;
        const drawn = [...boxes].sort((a, b) => (Math.abs(a.y - b.y) > a.h / 2 ? a.y - b.y : a.x - b.x)).map((b) => b.c).join("");
        const near = text.slice(Math.max(0, m.index - 25), m.index + m[0].length + 15).replace(/\s+/g, " ");
        wrong.push({ kind, text: m[0], drawn, near });
      }
    }
  }
  return { seen, wrong, hidden, dir: getComputedStyle(document.body).direction };
}

// The right-to-left pages of the site: by their own <html dir>, so a new language is in the test by itself.
async function pages(dir) {
  const found = [];
  for (const e of await readdir(dir, { recursive: true, withFileTypes: true })) {
    if (!e.isFile() || !e.name.endsWith(".html")) continue;
    const file = join(e.parentPath, e.name);
    const head = /<html[^>]*>/.exec((await readFile(file, "utf8")).slice(0, 600))?.[0] ?? "";
    if (/dir="?rtl/.test(head)) found.push({ file, lang: /lang="?([\w-]+)/.exec(head)?.[1] ?? "?" });
  }
  return found.sort((a, b) => a.file.localeCompare(b.file));
}

async function main(argv) {
  const [dir] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir, "usage: node scripts/site/docs-signs-test.mjs <site-dir> [--chrome <path>]");
  const root = resolve(dir);
  const todo = await pages(join(root, "docs"));
  for (const lang of ["ar", "he"]) assert.ok(todo.some((p) => p.lang === lang), `no page in ${lang}`);
  const kinds = Object.fromEntries(Object.entries(KINDS).map(([k, v]) => [k, v[0]]));
  const total = { seen: {}, wrong: [], control: {}, hidden: 0, pages: {} };
  const browser = await launch(findChrome(argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH));
  try {
    const { ws, api } = await connect(browser);
    const loads = [];
    api.on((m) => m.method === "Page.loadEventFired" && loads.shift()?.());
    await api.send("Page.enable");
    await api.send("Emulation.setDeviceMetricsOverride", { width: 1200, height: 900, deviceScaleFactor: 1, mobile: false });
    const run = async (...args) => {
      const expression = `(${measure})(${args.map((a) => JSON.stringify(a)).join(", ")})`;
      const { result, exceptionDetails } = await api.send("Runtime.evaluate", { expression, returnByValue: true });
      assert.ok(!exceptionDetails, exceptionDetails?.exception?.description);
      return result.value;
    };
    for (const { file, lang } of todo) {
      const loaded = new Promise((ok) => loads.push(() => ok(true)));
      await api.send("Page.navigate", { url: pathToFileURL(file).href });
      const name = relative(root, file);
      assert.ok(await Promise.race([loaded, sleep(20_000)]), `${name}: it did not load`);
      const real = await run(kinds, false);
      assert.equal(real.dir, "rtl", `${name}: it is not drawn from right to left`);
      total.pages[lang] = (total.pages[lang] ?? 0) + 1;
      total.hidden += real.hidden;
      for (const [k, n] of Object.entries(real.seen)) total.seen[k] = (total.seen[k] ?? 0) + n;
      total.wrong.push(...real.wrong.map((w) => `${name}: ${w.kind}: "${w.text}" is drawn "${w.drawn}" in: ${w.near}`));
      for (const w of (await run(kinds, true)).wrong) total.control[w.kind] = (total.control[w.kind] ?? 0) + 1;
    }
    ws.close();
  } finally {
    await close(browser);
  }
  console.log(`docs-signs: ${Object.entries(total.pages).map(([l, n]) => `${n} pages in ${l}`).join(", ")}; ${total.hidden} texts not drawn`);
  for (const [k, [, least, turns]] of Object.entries(KINDS)) {
    const [seen, control] = [total.seen[k] ?? 0, total.control[k] ?? 0];
    console.log(`docs-signs: ${k}: ${seen} measured, ${control} wrong with the marks taken out`);
    if (seen < least) total.wrong.push(`${k}: only ${seen} texts found, at least ${least} expected`);
    if (turns && !control) total.wrong.push(`${k}: the control has no fault, so the test measures nothing`);
  }
  assert.equal(total.wrong.length, 0, `${total.wrong.length} faults\n${total.wrong.slice(0, 60).join("\n")}`);
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`docs-signs: ${e.message}`);
  process.exit(1);
});
