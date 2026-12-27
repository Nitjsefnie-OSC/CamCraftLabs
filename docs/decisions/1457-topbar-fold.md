---
issue: 1457
summary: "top bar: tools shown whenever two lines of them fit, folded into an \"All tools\" button only below 34rem, the open page's name beside the button"
---

## CamCraftLabs#1457 - top bar: show the tools whenever they fit, fold them up only on a phone

**Decided.** The tool links stay in the bar at every width where two lines of them fit, and fold into
the button only below `34rem` (544 px), where two lines are not enough. The folded button reads
"All tools" with a sign that turns when the list opens, and the name of the open page stands beside
it (written by `topbar.py` into the page itself, so the bar never moves after the first paint). The
same breakpoint replaces the
old `48rem` in `tool_pages.css`, so the pages of nc2sc and pdf2sc fold the same way. A new
`scripts/site/topbar-test.mjs` checks every kind of page at 375, 768, 980 and 1400 px, at 100 and
150 % zoom, light and dark, in CI.

**Why.** The bar folded at `48rem` (768 px), so a desktop window with larger text or a zoom showed
only "CamCraft Labs", a "Tools" button and GitHub, as if the page had no tools (the report of
CamCraftLabs#1457). Measured in headless Chrome, the whole list needs about 900–1000 px on one line,
so two lines of it fit from about 530 px of viewport up; below a phone width they do not. 34rem is
the round width above that fit and below every phone width the site is tested at (360, 375, 390).
The name beside the button keeps the open page findable when the list is folded, which the
`aria-current` mark alone did not, because the folded list is out of sight. The name is in the page,
not set by script afterwards: a script that filled it in moved the bar after the first paint, and the
layout-shift check of the docs pages (CamCraftLabs#1336) caught it.

**Dropped.** Folding by a script that measures the lines (exact, but a flash of the wrong layout and
a moving breakpoint with every font); a container query (the bar is the whole page width, so the
viewport query says the same with less machinery); putting the page name inside the button (the
issue asks for it beside the button, and the button keeps one meaning: it opens the list). The
two-column layout of the open list on a phone stays as it was.

**Cost to change.** Low. The breakpoint is one media query in `topbar.css` and the matching pair in
`tool_pages.css`; `topbar-test.mjs` states the expected fold width in one constant
(`FOLD_BELOW`). A different fold policy (measure the lines, or fold per group) changes the script
and the test, not the pages.
