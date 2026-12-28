---
issue: 1491
summary: "A translated page says when its English page has changed, counted by text against what readers see: CamCraft's website at its last release, its user guide and the SolidCraft book at main; a changed safety warning is found by its words"
---

## CamCraftLabs#1491 - Say when the English page of a translation has changed

**Decided.**
- The site build compares each translated page with its English page by text. It reads the English pages from the two public
  repositories with git and writes nothing there.
- What it compares with is what readers see. CamCraft publishes its website from a release tag `vN.N.0` (its `release.yml`),
  so `site/content` is compared with the newest one. The user guide (`docs/user-guide`) is not on that website: the website and
  the README link the files on `main`, so it is compared with `main`. SolidCraft publishes its book from each push to `main`.
- A translation made from a commit that already has the release in it is newer than what readers see. It is not behind.
- The projects do not mark their safety warnings, so words decide which sentences are one (`behind.py`). When such a sentence
  is new, gone or changed, the page has the stronger line. The rule can miss a warning; that page still has the plain line.
- The build waits for GitHub at most a minute. Then it takes the count in `tools/docs-i18n/behind.last.json`, and the site
  shows the date of that count. A translation that this count does not know is shown as not counted yet, never as up to date.

**Why.** The issue asks for a count by text and a stronger line for safety. Against `main`, the website pages would be called
behind for text that no reader of CamCraft's website has. On 2026-12-27 all translations are newer than v0.33.0, so no
website page is behind; 12 to 23 will be when the next release has today's `main`. The nightly report has both numbers.

**Dropped.**
- `main` for the website too: it warns of changes that are not published.
- The word "warning" alone as the mark of a safety warning: on these pages it is most often a message of the program.
- The deployments that GitHub lists for the website: exact also for a fix between two releases, but it needs the API.

**Cost to change.** What each part is compared with is one field in `PARTS` of `behind.py`; the words of a safety warning are
three patterns there.
