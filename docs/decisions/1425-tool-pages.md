---
issue: 1425
summary: "nc2sc and pdf2sc are served from the Labs site itself: each repository publishes its built page as a signed release file, Labs checks it and takes it in at every deploy, and a look every 15 minutes starts a deploy when a page is new; no secret of another repository"
---

## CamCraftLabs#1425 - The nc2sc and pdf2sc pages live on the Labs site

This replaces the short address of CamCraftLabs#1413: `/pdf2sc/` is now the tool, not a page that sends the browser on.

**Decided.**

- **The tool's repository builds and tests; Labs only takes the result.** On a push to `main`, `pages.yml` of [nc2sc](https://github.com/mkinney/nc2sc/pull/199) and [pdf2sc](https://github.com/mkinney/pdf2sc/pull/14) puts the tested page as `<id>-page-<commit>.tar.gz` on its release `page`, with GitHub's build attestation. The newest five stay there.
- **Labs trusts a file only when it is proved.** `scripts/site/tool_pages.py` takes the newest file whose commit is on the tool's `main`, whose bytes are those that GitHub lists, and whose attestation names that repository, its `pages.yml`, `main` and that commit, on a runner of GitHub. The folder must then pass its own checks: plain files within limits, a Content-Security-Policy that starts from `default-src 'none'` and lets no script and no request go to another host, no script in the page itself, no broken link, and the commit on each link to CSS, JS and WebAssembly.
- **A bad page takes nothing away.** Before a file is taken, a small site with it goes through the steps and checks of the finished site. So everything that would stop the build is found while there is still a choice: a wrong version on a link, bytes that are no text, a damaged archive, a page that the menu does not fit in. If the newest file is bad in any way, the one before it is taken, with a warning. If none is good, or GitHub does not answer, the build stops before the deploy, and the whole site stays as it is.
- **Nobody has to do anything after a merge.** `.github/workflows/tool-pages.yml` looks four times an hour. When a page is newer than the live one (`<id>/labs-source.json` names its commit), it starts `labs-site.yml` on `main`. A page that a deploy did not bring live is tried again after 6 hours, not at each look.
- **No secret crosses a repository.** The files and their attestations are public. The only right to write is `actions: write` of Labs' own job token, in the job that starts the deploy.
- **The two pages get the menu of the site** when they are taken in, from files of the site, so their policy stays as strict as it was. Their own copies on github.io have no menu.
- **A pull request here does not depend on the other repositories.** Its build uses `--stand-in`: a page that cannot be taken is a page that says so. A test makes sure that `labs-site.yml` never does that.

**Why.** CamCraftLabs#1425 asks for both tools under the address of the site, with that address kept in the browser, and for new pages there without work by hand. The pages use WebAssembly and workers with relative addresses, so they work in any folder.

**Dropped.**

- *The artifact of a workflow run alone.* It expires after at most 90 days, and then a deploy of the site would have no page to take.
- *The tool's repository starts the deploy here.* It needs a token of this repository there. The look costs up to 15 minutes and no secret.
- *Building the two pages here.* Every deploy would take longer, and a broken build of a tool would stop the site.
- *A Cloudflare project for each tool.* It needs the Cloudflare token in more places, and a path of `labs.craftydevs.org` cannot point to another project without a Worker.
- *Passing requests on to github.io.* The addresses there will lead here, so a request would go in a circle. For the same reason no page here ever sends the browser back there.
- *`schedule` in `labs-site.yml`.* A scheduled run can replace a push run that waits in the same group, and the rule that only a push or a run by hand gets the Cloudflare secrets would be weaker.
- *Keeping the live copy when no file is good.* It would copy bytes with no proof into a new deploy. Not deploying keeps the same page with less code.

**Limits.** GitHub starts scheduled runs late when it is busy, and a deploy that is under way comes first, so "within about an hour" is usual, not promised. GitHub turns off the schedule of a public repository after 60 days with no activity in it. Any push to `main` that deploys the site also takes the newest pages in.

**Cost to change.** Another tool is one file in `tools.d/` with `repo`, and the publish job in its repository. To take a tool out, `url` in place of `repo` makes it a link again.
