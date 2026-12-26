"""The pages of tools that live in repositories of their own, on the Labs site (CamCraftLabs#1425).

Provenance: our own design; GitHub's public documentation of releases and artifact attestations.

    python3 -I scripts/site/tool_pages.py take OUT [--stand-in] [--local ID=FILE ...]
        Put the newest good page of each tool with a `repo` in the site registry into OUT/<id>/.
        --stand-in   a tool with no page that can be taken gets a page that says so. For a pull request
                     only: its checks must not depend on another repository. A deploy never uses it.
        --local      take this file instead, unproved, to try a page on your own machine.
    python3 -I scripts/site/tool_pages.py --check OUT    exit 1 when such a page is missing or not safe to serve
    python3 -I scripts/site/tool_pages.py due LABS_URL OUTPUT_FILE
        Write deploy=true to OUTPUT_FILE when a tool has a newer page than LABS_URL shows and no run of
        labs-site.yml has tried it yet.

A tool's repository builds and tests its page on `main` and puts it as <id>-page-<commit>.tar.gz on its release
`page` (its pages.yml). Here the files are tried from the newest commit back, and the first good one is taken. Good:
the commit is on the tool's `main`, the bytes are those that GitHub lists, GitHub's attestation says that the
tool's pages.yml made them from that commit on `main`, the folder passes problems_of(), and a small site with it
passes the steps and checks of the finished site (rehearse()). So a page that would stop the build is found here,
while the one before it can still be taken. When none is good, or GitHub does not answer, the build stops: nothing
is deployed, and the site stays as it is.
"""

import hashlib
import json
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.error
import urllib.request
import zlib
from collections.abc import Callable
from datetime import datetime, timezone
from html import escape
from pathlib import Path
from typing import NamedTuple

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import pages  # noqa: E402
import sitelib as sl  # noqa: E402
import tool_registry  # noqa: E402
import topbar  # noqa: E402
from versions import ASSETS, JS_REF, SCRIPTS, Versions  # noqa: E402

SOURCE = tool_registry.SOURCE
RELEASE = "page"
WORKFLOW = ".github/workflows/pages.yml"
MAX_FILE = 25 * 1024 * 1024  # of a file on Cloudflare Pages (pages.py)
MAX_ALL = 100 * 1024 * 1024
MAX_FILES = 300
NAME = re.compile(r"(?:[A-Za-z0-9_][A-Za-z0-9_.-]*/)*[A-Za-z0-9_][A-Za-z0-9_.-]*")
LINK = re.compile(r"""\b(?:href|src)\s*=\s*["']([^"'#?]+)[^"']*["']""", re.I)
SCRIPT = re.compile(r"<script\b([^>]*)>", re.I)
# What a page may allow its scripts: its own files, blob: (a worker that it made itself) and WebAssembly.
SCRIPT_FROM = {"'self'", "'none'", "blob:", "'wasm-unsafe-eval'"}
TRY_AGAIN = 6 * 3600  # seconds until a page that a deploy did not bring live is tried again


class ToolPageError(Exception):
    """GitHub did not answer, or an answer is not what it must be."""


class NoPage(ToolPageError):
    """No page of the tool can be taken."""


class Page(NamedTuple):
    file: Path
    commit: str
    sha256: str
    published: str  # when GitHub got the file


def gh(*args: str) -> str:
    r = subprocess.run(["gh", *args], capture_output=True, text=True, timeout=600)
    if r.returncode:
        raise ToolPageError(f"gh {' '.join(args[:3])}: {(r.stderr or r.stdout).strip()[:500]}")
    return r.stdout


Gh = Callable[..., str]


def warn(text: str) -> None:
    """One line, also when TEXT has words of a page in it."""
    print(f"::warning::{' '.join(text.split())[:1000]}", flush=True)


def published(tool: str, repo: str, ask: Gh) -> list[tuple[int, str, dict]]:
    """(commits behind main, commit, asset) of each page file on the release, the newest commit first."""
    try:
        release = json.loads(ask("api", f"repos/{repo}/releases/tags/{RELEASE}"))
    except ToolPageError as e:
        if "HTTP 404" in str(e):
            raise NoPage(f"{repo} has not published a page yet (release {RELEASE})") from e
        raise
    name = re.compile(re.escape(tool) + r"-page-([0-9a-f]{40})\.tar\.gz")
    found = []
    for asset in release["assets"]:
        m = name.fullmatch(asset["name"])
        if not m or asset["state"] != "uploaded" or asset["size"] > MAX_ALL:
            continue
        # From the page's commit to main: "ahead" when main holds that commit.
        try:
            way = json.loads(ask("api", f"repos/{repo}/compare/{m.group(1)}...main?per_page=1"))
        except ToolPageError as e:
            if "HTTP 404" not in str(e):
                raise
            way = {"status": "unknown"}  # the repository has no such commit
        if way["status"] in ("ahead", "identical"):
            found.append((way["ahead_by"], m.group(1), asset))
        else:
            warn(f"{asset['name']}: its commit is not on main of {repo}, so it is not taken")
    return sorted(found, key=lambda f: f[0])


def proved(file: Path, repo: str, commit: str, ask: Gh, sleep=time.sleep) -> str:
    """Why GitHub's attestation does not prove where FILE comes from, or "". Asked three times, because gh does not
    say whether the proof is missing or only did not arrive."""
    why = ""
    for pause in (0, 10, 30):
        sleep(pause)
        try:
            ask("attestation", "verify", str(file), "--repo", repo, "--signer-workflow", f"{repo}/{WORKFLOW}",
                "--source-ref", "refs/heads/main", "--source-digest", commit, "--deny-self-hosted-runners")
            return ""
        except ToolPageError as e:
            why = str(e)
    return why


def newest(tool: str, repo: str, folder: Path, ask: Gh = gh, sleep=time.sleep) -> Page:
    """The newest good page of a tool, downloaded into the empty FOLDER."""
    for _, commit, asset in published(tool, repo, ask):
        file = folder / asset["name"]
        ask("release", "download", RELEASE, "-R", repo, "-p", asset["name"], "-D", str(folder))
        sha256 = hashlib.sha256(file.read_bytes()).hexdigest()
        if asset.get("digest") != f"sha256:{sha256}":
            bad = "its bytes are not those that GitHub lists"
        else:
            bad = proved(file, repo, commit, ask, sleep) or refused(file, tool, commit)
        if not bad:
            return Page(file, commit, sha256, asset["updated_at"])
        warn(f"{asset['name']} is not taken, the one before it is tried: {bad}")
    raise NoPage(f"{repo} has no page that can be taken")


def unpack(file: Path, dest: Path) -> None:
    """The files of a page into the new folder DEST. Only plain files with plain names, within the limits."""
    dest.mkdir(parents=True)
    count = total = 0
    try:
        with tarfile.open(file) as tar:
            for m in tar:
                name = m.name.removeprefix("./")
                if m.isdir():
                    continue
                count, total = count + 1, total + m.size
                if not m.isfile() or not NAME.fullmatch(name) or name == SOURCE or (dest / name).exists():
                    raise ToolPageError(f"{m.name!r} is no plain file of a page")
                if m.size > MAX_FILE or total > MAX_ALL or count > MAX_FILES:
                    raise ToolPageError(f"{name}: too large, or too many files")
                (dest / name).parent.mkdir(parents=True, exist_ok=True)
                (dest / name).write_bytes(tar.extractfile(m).read())
    except (tarfile.TarError, zlib.error, OSError, EOFError) as e:
        raise ToolPageError(f"{file.name} cannot be unpacked: {e}") from e


def policy_problems(html: str) -> list[str]:
    m = topbar.CSP.search(html)
    rules = {w[0].lower(): w[1:] for p in (m.group(2).split(";") if m else []) if (w := p.split())}
    bad = []
    if rules.get("default-src") != ["'none'"]:
        bad.append("no Content-Security-Policy that starts from default-src 'none'")
    if odd := set(rules.get("script-src", [])) - SCRIPT_FROM:
        bad.append(f"its policy allows scripts from {', '.join(sorted(odd))}")
    if odd := set(rules.get("connect-src", [])) - {"'self'", "'none'"}:
        bad.append(f"its policy allows requests to {', '.join(sorted(odd))}")
    return bad


def problems_of(folder: Path, commit: str) -> list[str]:
    """Why the page in FOLDER is not safe to serve. The stamp: browsers keep CSS, JS and WebAssembly for a year
    (pages_headers), so each link to one must carry ?v=<the first 12 digits of the commit>."""
    index = folder / "index.html"
    if not index.is_file():
        return ["no index.html"]
    texts = {}
    for page in sorted(p for p in folder.rglob("*") if p.is_file() and p.suffix in {".html", *SCRIPTS}):
        try:
            texts[page] = page.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            return [f"{page.relative_to(folder).as_posix()}: not UTF-8 text"]
    bad = policy_problems(texts[index])
    kept = "|".join(re.escape(p.name) for p in folder.rglob("*") if p.is_file() and p.suffix in ASSETS) or "(?!)"
    named = re.compile(rf"""["'`](?:\./)?({kept})(\?[^"'`#]*)?["'`]""")
    for page, text in texts.items():
        rel = page.relative_to(folder).as_posix()
        bad += [f"{rel}: {name} {'with the wrong version ' + query if query else 'without its version'}"
                for name, query in sorted(set(named.findall(text))) if query != f"?v={commit[:12]}"]
        if page.suffix != ".html":
            bad += [f"{rel}: {why}" for m in JS_REF.finditer(text) if (why := astray(m.group(1), m.group(3), page, folder))]
            continue
        bad += [f"{rel}: a script in the page itself" for tag in SCRIPT.findall(text) if "src=" not in tag.lower()]
        for link in LINK.findall(text):
            if link.startswith("//") or (":" in link and not link.startswith("https://github.com/")):
                bad.append(f"{rel}: link to {link}")
            elif ":" not in link and not (page.parent / link).exists():
                bad.append(f"{rel}: no file {link}")
    if f'"app.js?v={commit[:12]}"' not in texts[index]:
        bad.append(f"index.html does not load app.js of commit {commit[:12]}")
    return bad


def astray(prefix: str, path: str, script: Path, folder: Path) -> str:
    """Why a name in a SCRIPT (a match of JS_REF) leads to no file of the page, or ""."""
    if not path.startswith(("./", "../")):
        return ""
    target = (script.parent / path).resolve()
    if not target.is_relative_to(folder.resolve()):
        return f"{path} is outside the page"
    return f"no file {path}" if prefix.lstrip().startswith(("from", "import")) and not target.is_file() else ""


def rehearse(folder: Path, tool: str, commit: str) -> list[str]:
    """What would stop the build of the site with the page in FOLDER: a small site with this one tool goes through the
    steps that change the page (build.sh) and the checks after them, up to the folder that is uploaded."""
    with tempfile.TemporaryDirectory() as t:
        site = Path(t) / "site"
        shutil.copytree(folder, site / tool)
        (site / tool / SOURCE).write_text(json.dumps({"commit": commit}), encoding="utf-8")
        (site / "index.html").write_text(sl.page("Labs", "", commit, depth=0), encoding="utf-8")
        for entry in topbar.web_tools():  # the menu leads to these folders
            if not entry.id.startswith("https://"):
                (site / entry.id).mkdir(parents=True, exist_ok=True)
        topbar.inject_site(site)
        Versions(site).apply()
        bad = problems_of(site / tool, commit) + topbar.problems(site) + Versions(site).problems()
        if not bad:
            pages.stage(site, Path(t) / "pages")
        return bad


def refused(file: Path, tool: str, commit: str) -> str:
    """Why the page in FILE cannot be served, or "". Whatever goes wrong while it is looked at is a fault of this
    file and never the end of the search, so every exception counts, also one that nobody thought of."""
    with tempfile.TemporaryDirectory() as t:
        folder = Path(t) / tool
        try:
            unpack(file, folder)
            return "; ".join(problems_of(folder, commit) or rehearse(folder, tool, commit))
        except Exception as e:  # noqa: BLE001
            return f"{type(e).__name__}: {e}"


def place(out: Path, tool: str, repo: str, page: Page) -> None:
    unpack(page.file, out / tool)
    if bad := problems_of(out / tool, page.commit):
        raise ToolPageError(f"{tool}: {'; '.join(bad)}")
    source = {"repository": repo, "commit": page.commit, "sha256": page.sha256}
    (out / tool / SOURCE).write_text(json.dumps(source) + "\n", encoding="utf-8")


def stand_in(out: Path, tool: str, why: str, commit: str) -> None:
    (out / tool).mkdir()
    body = f"<p>In this test build the page of {escape(tool)} is missing: {escape(why)}</p>"
    (out / tool / "index.html").write_text(sl.page(tool, body, commit), encoding="utf-8")
    (out / tool / SOURCE).write_text(json.dumps({"stand_in": why}) + "\n", encoding="utf-8")


def take(out: Path, local: dict[str, Path], allow_stand_in: bool, ask: Gh = gh, sleep=time.sleep) -> None:
    for tool, repo in tool_registry.taken().items():
        with tempfile.TemporaryDirectory() as t:
            try:
                if tool in local:
                    text = local[tool].name
                    m = re.search(r"[0-9a-f]{40}", text)
                    if not m:
                        raise SystemExit(f"tool_pages: {text}: the name must hold the commit of the page")
                    page = Page(local[tool], m.group(0), hashlib.sha256(local[tool].read_bytes()).hexdigest(), "")
                    if bad := refused(page.file, tool, page.commit):
                        raise ToolPageError(f"{text}: {bad}")
                else:
                    page = newest(tool, repo, Path(t), ask, sleep)
                place(out, tool, repo, page)
                print(f"tool_pages: {tool}/ is {repo} at {page.commit}")
            except ToolPageError as e:
                if not allow_stand_in:
                    raise
                warn(f"{tool}: a stand-in page, for this test build only: {e}")
                stand_in(out, tool, str(e), "0000000")


def problems(out: Path) -> list[str]:
    """What is wrong with the taken pages of a finished site (the bar and the source file are there)."""
    bad = []
    for tool in tool_registry.taken():
        source = tool_registry.source(out, tool)
        if source is None:
            bad.append(f"{tool}/: not taken in (no {SOURCE})")
        elif "stand_in" not in source:
            bad += [f"{tool}/: {b}" for b in problems_of(out / tool, source["commit"])]
    return bad


def shown(base: str, tool: str) -> str:
    """The commit of the page that the site at BASE shows, "" when it shows none."""
    req = urllib.request.Request(f"{base.rstrip('/')}/{tool}/{SOURCE}", headers={"User-Agent": "labs-tool-pages"})
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            return str(json.loads(r.read(10_000)).get("commit", ""))
    except urllib.error.HTTPError as e:
        e.close()
        if e.code == 404:
            return ""
        raise ToolPageError(f"{req.full_url}: HTTP {e.code}") from e
    except (OSError, ValueError, AttributeError) as e:
        raise ToolPageError(f"{req.full_url}: {e}") from e


def tried(runs: list[dict], since: str, now: datetime) -> str:
    """Why no new deploy is started for a page that is there SINCE then, or "". RUNS: those of labs-site.yml."""
    if any(r["status"] != "completed" for r in runs):
        return "a deploy is under way; the next look decides"
    later = [r["created_at"] for r in runs if r["conclusion"] != "cancelled" and r["created_at"] > since]
    if later and (now - datetime.fromisoformat(max(later))).total_seconds() < TRY_AGAIN:
        return "a deploy has tried this page already; it is tried again after 6 hours"
    return ""


def due(base: str, labs_repo: str, ask: Gh = gh, look=shown, sleep=time.sleep) -> bool:
    waiting = []
    for tool, repo in tool_registry.taken().items():
        with tempfile.TemporaryDirectory() as t:
            try:
                page, live = newest(tool, repo, Path(t), ask, sleep), look(base, tool)
            except ToolPageError as e:
                warn(f"{tool}: {e}")
                continue
        print(f"tool_pages: {tool}: newest {page.commit}, live {live or 'none'}")
        if page.commit != live:
            waiting.append(page.published)
    if not waiting:
        return False
    runs = json.loads(ask("api", f"repos/{labs_repo}/actions/workflows/labs-site.yml/runs?branch=main&per_page=50"))
    why = tried(runs["workflow_runs"], max(waiting), datetime.now(timezone.utc))
    print(f"tool_pages: {why or 'a deploy is due'}")
    return not why


def main(argv: list[str]) -> int:
    try:
        if len(argv) == 2 and argv[0] == "--check":
            bad = problems(Path(argv[1]))
            for b in bad:
                print(f"tool_pages: {b}", file=sys.stderr)
            print(f"tool_pages: {'FAILED, ' + str(len(bad)) + ' problem(s)' if bad else 'ok'}")
            return 1 if bad else 0
        if len(argv) == 3 and argv[0] == "due":
            answer = due(argv[1], tool_registry.LABS_REPO)
            with open(argv[2], "a", encoding="utf-8") as f:
                f.write(f"deploy={'true' if answer else 'false'}\n")
            return 0
        if len(argv) >= 2 and argv[0] == "take":
            rest, local = argv[2:], {}
            allow = "--stand-in" in rest
            rest = [a for a in rest if a != "--stand-in"]
            while len(rest) >= 2 and rest[0] == "--local" and "=" in rest[1]:
                tool, _, file = rest[1].partition("=")
                local[tool] = Path(file)
                rest = rest[2:]
            if not rest and set(local) <= set(tool_registry.taken()):
                take(Path(argv[1]), local, allow)
                return 0
    except (ToolPageError, OSError, KeyError, ValueError) as e:
        print(f"tool_pages: {e}", file=sys.stderr)
        return 1
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
