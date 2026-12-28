// The notice "the English page has changed" in headless Chrome (CamCraftLabs#1491), a part of docs-phone-test.mjs: one page
// for each kind of notice that the site has today, at phone and wide size, light and dark.
// Original code. Contrast ratio and relative luminance as WCAG 2.2 defines them (1.4.3: 4.5:1).

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

const KINDS = { "docs-behind": '<p class="docs-behind" ', "docs-behind-safety": '<p class="docs-behind docs-behind-safety" ' };
const FOLDERS = ["docs/guide/de", "docs/guide/ar", "docs/solidcraft/de"];

// kind of notice -> the first page that has it; which pages have one changes with the English pages
async function find(dir) {
  const found = {};
  for (const folder of FOLDERS) {
    for (const name of (await readdir(join(dir, folder), { recursive: true })).sort()) {
      if (!name.endsWith("index.html")) continue;
      const html = await readFile(join(dir, folder, name), "utf8");
      for (const [kind, start] of Object.entries(KINDS)) {
        if (html.includes(start)) found[kind] ??= `${folder}/${name.slice(0, -"index.html".length)}`;
      }
    }
  }
  return found;
}

// Runs in the page.
function look() {
  const light = (c) => {
    const [r, g, b] = c.match(/[\d.]+/g).slice(0, 3).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const ground = light(getComputedStyle(document.body).backgroundColor);
  const notes = [...document.querySelectorAll(".docs-behind")];
  return {
    wide: document.documentElement.scrollWidth,
    notes: notes.map((e) => {
      const r = e.getBoundingClientRect();
      const texts = [e, ...e.querySelectorAll("a")].map((t) => light(getComputedStyle(t).color));
      const contrast = Math.min(...texts.map((t) => (Math.max(t, ground) + 0.05) / (Math.min(t, ground) + 0.05)));
      return { left: r.left, right: r.right, bottom: r.bottom, contrast, link: e.querySelector("a")?.href ?? "", above: e.previousElementSibling?.className };
    }),
  };
}

// The arguments are those of docs-start-look.mjs; DIR is the built site.
export async function behindPages({ dir, api, open, run, picture, size }) {
  const failed = [];
  const pages = await find(dir);
  for (const kind of Object.keys(KINDS)) if (!pages[kind]) console.log(`docs-behind: no page has the notice ${kind} today`);
  for (const [width, height, tone] of [[360, 740, "light"], [360, 740, "dark"], [1200, 900, "light"], [1200, 900, "dark"]]) {
    await size(width, height);
    await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: tone }] });
    for (const [kind, path] of Object.entries(pages)) {
      const what = `/${path} ${width} px ${tone}`;
      try {
        await open(path);
        const seen = await run(look);
        await picture(`${kind}-${width}-${tone}`, width, height);
        assert.ok(seen.wide <= width, `it scrolls sideways: ${seen.wide} px wide`);
        assert.equal(seen.notes.length, 1, "not one notice");
        const [note] = seen.notes;
        assert.equal(note.above, "docs-wip", "the notice is not right below the banner");
        assert.ok(note.left >= 0 && note.right <= width && note.bottom <= height, `it is not on the first screen: ${JSON.stringify(note)}`);
        assert.ok(note.contrast >= 4.5, `a contrast of ${note.contrast.toFixed(1)}`);
        assert.match(note.link, /^https:\/\//, "no link to the English page");
        console.log(`docs-behind: ${what} ok (contrast ${note.contrast.toFixed(1)})`);
      } catch (e) {
        failed.push(`${what}: ${e.message}`);
      }
    }
  }
  return failed;
}
