// Headless-browser check of the advice for the pour on the moldability page (CamCraftLabs#1406, part
// B), run by smoke.mjs while a casting is shown: the section stands after the findings with the safety
// lines first, a click opens a step with its reason and its sources, one person's practice links the
// place in the video, and nothing is wider than a phone or cut off with large text. Original code on
// the DevTools protocol.

import assert from "node:assert/strict";

const WIDTHS = [[300, 1], [390, 1], [390, 2], [1200, 1]]; // [CSS pixels, text size]

const SHOWN = `(() => {
  const box = document.getElementById("pour");
  const steps = [...box.querySelectorAll("li > details")];
  const first = box.querySelector(".safety");
  for (const d of steps) d.querySelector("summary").click();
  return {
    after: !!(document.getElementById("workspace").compareDocumentPosition(box) & Node.DOCUMENT_POSITION_FOLLOWING),
    hidden: box.hidden, steps: steps.length, safety: first.querySelectorAll("details").length,
    safetyFirst: first.contains(steps[0]), start: box.querySelectorAll("ol")[1].start,
    open: steps.every((d) => d.open && d.querySelector("p").getBoundingClientRect().height > 0 && d.querySelector("ul li")),
    links: [...box.querySelectorAll("a")].map((a) => [a.href, a.rel]),
  };
})()`;

// How far anything of the section reaches over its right edge, with every step open.
const wide = (size) => `(() => {
  for (const e of [document.documentElement, document.body]) e.style.fontSize = "${16 * size}px";
  const box = document.getElementById("pour");
  const edge = Math.min(box.getBoundingClientRect().right, document.documentElement.clientWidth) + 1;
  const over = [...box.querySelectorAll("*")].filter((e) => e.getBoundingClientRect().right > edge);
  return over.map((e) => e.tagName + ": " + e.textContent.slice(0, 60));
})()`;

// Returns one line for the smoke test's report. `picture(name)`: saves a screenshot, when it is given.
export async function checkPour({ api, evaluate, picture = null }) {
  const r = await evaluate(SHOWN);
  assert.ok(r, "the section for the pour is there");
  assert.deepEqual([r.after, r.hidden, r.safety, r.safetyFirst, r.start], [true, false, 6, true, 7], JSON.stringify(r));
  assert.ok(r.steps > r.safety && r.open, "each step opens on a click");
  assert.ok(r.links.some(([url]) => /^https:\/\/youtu\.be\/[\w-]+\?t=\d+$/.test(url)), "a place in a video");
  for (const [url, rel] of r.links) assert.ok(/^https?:\/\//.test(url) && rel.includes("noopener"), url);
  for (const [width, size] of WIDTHS) {
    await api.send("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: false });
    assert.deepEqual(await evaluate(wide(size)), [], `${width} px, text x ${size}`);
    await picture?.(`${width}-x${size}`);
  }
  await evaluate(`document.documentElement.style.fontSize = document.body.style.fontSize = ""`);
  await api.send("Emulation.clearDeviceMetricsOverride");
  return `the pour: ${r.steps} steps, ${r.safety} of them on safety and first; they fit 300 px, 390 px and text of twice the size`;
}
