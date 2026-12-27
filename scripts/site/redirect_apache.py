"""The DreamHost redirect of CamCraftLabs#338 in a real Apache 2.4 (Docker image httpd:2.4), in CI.

Provenance: our own test over the official httpd image (its stock httpd.conf, with the labs folder
allowed to use .htaccess for FileInfo, as a shared host allows it).

    python3 -I scripts/site/redirect_apache.py

A labs folder served at /camcraft/labs/ holds scripts/site/htaccess-redirect as its .htaccess. Every
old address (the folder with and without its slash, a tool, a tool's examples, a page) must answer
301 to the same path under https://labs.craftydevs.org/, and an address outside the labs folder
must not be redirected. Needs docker; exit 1 on a failed check.

The image download is a step of its own (docker pull) that is tried again after a wait, and every
docker failure prints what docker said, so the log says why a run failed (CamCraftLabs#1489). A
wrong redirect is never retried: the checks below fail at once, as before.
"""

import re
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import redirect_check as rc  # noqa: E402

IMAGE = "httpd:2.4"
PULL_TRIES = 4  # the download is tried again after a wait; a host that never answers still fails
PULL_WAIT = 15  # seconds between tries
NEW = "https://labs.craftydevs.org/"
PATHS = [".", "machinability/", "machinability/examples/", "machinability/examples/sharp_corner.html",
         "machinability/style.css", "support/", "nclint-web/"]


def allow_fileinfo(conf: str) -> str:
    """The stock httpd.conf with AllowOverride FileInfo for the htdocs folder."""
    new, n = re.subn(
        r'(<Directory "/usr/local/apache2/htdocs">.*?)AllowOverride None', r"\1AllowOverride FileInfo", conf, count=1, flags=re.S
    )
    if n != 1:
        raise RuntimeError("the stock httpd.conf has no 'AllowOverride None' for htdocs")
    return new


def _report(args: tuple[str, ...], proc: subprocess.CompletedProcess) -> None:
    """Print what docker said when a docker command failed (CamCraftLabs#1489)."""
    print(f"docker {' '.join(args)}: exit {proc.returncode}", file=sys.stderr)
    for text in (proc.stdout, proc.stderr):
        text = (text or "").strip()
        if text:
            print(text, file=sys.stderr)


def docker(*args: str, runner=subprocess.run) -> str:
    proc = runner(["docker", *args], capture_output=True, text=True)
    if proc.returncode != 0:
        _report(args, proc)
        raise RuntimeError(f"docker {args[0]} failed with exit {proc.returncode} (what docker said is above)")
    return proc.stdout.strip()


def pull_image(tries: int = PULL_TRIES, wait: int = PULL_WAIT, runner=subprocess.run,
               sleep=time.sleep) -> None:
    """The download of the image, a step of its own, tried again after a wait (CamCraftLabs#1489).

    Only the download is retried: the docker daemon or the registry may be briefly unable to start
    or deliver the image. A pull that keeps failing ends with an error, so the redirect stays
    untested and the job is red, as before.
    """
    for attempt in range(1, tries + 1):
        proc = runner(["docker", "pull", IMAGE], capture_output=True, text=True)
        if proc.returncode == 0:
            return
        _report(("pull", IMAGE), proc)
        if attempt < tries:
            print(f"redirect_apache: docker pull {IMAGE} failed (exit {proc.returncode}); "
                  f"try {attempt + 1}/{tries} after {wait}s", file=sys.stderr)
            sleep(wait)
    raise RuntimeError(f"docker pull {IMAGE} failed {tries} times; the redirect stays untested")


def status_of(url: str) -> int:
    try:
        with urllib.request.urlopen(url, timeout=5) as r:
            return r.status
    except urllib.error.HTTPError as e:
        e.close()
        return e.code
    except (urllib.error.URLError, OSError):
        return 0


def main() -> int:
    pull_image()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        labs = root / "htdocs" / "camcraft" / "labs"
        (labs / "machinability" / "examples").mkdir(parents=True)
        (labs / "machinability" / "index.html").write_text("old page")
        (root / "htdocs" / "camcraft" / "status").mkdir(parents=True)
        (root / "htdocs" / "camcraft" / "status" / "index.html").write_text("status")
        shutil.copyfile(HERE / "htaccess-redirect", labs / ".htaccess")
        conf = root / "httpd.conf"
        conf.write_text(allow_fileinfo(docker("run", "--rm", IMAGE, "cat", "/usr/local/apache2/conf/httpd.conf")))
        cid = docker(
            "run", "-d", "--rm", "-p", "127.0.0.1::80",
            "-v", f"{conf}:/usr/local/apache2/conf/httpd.conf:ro",
            "-v", f"{root / 'htdocs'}:/usr/local/apache2/htdocs:ro",
            IMAGE,
        )
        try:
            port = docker("port", cid, "80/tcp").splitlines()[0].rsplit(":", 1)[1]
            host = f"http://127.0.0.1:{port}"
            for _ in range(60):
                if status_of(f"{host}/camcraft/status/"):
                    break
                time.sleep(0.5)
            bad = rc.moved(f"{host}/camcraft/labs/", NEW, PATHS)
            # Without the slash: the folder itself goes to the new root.
            s, loc = rc.answer(f"{host}/camcraft/labs", follow=False)
            if (s, loc) != (301, NEW):
                bad.append(f"/camcraft/labs: HTTP {s} to '{loc}', want 301 to {NEW}")
            print(f"{'ok  ' if (s, loc) == (301, NEW) else 'FAIL'} {s} {host}/camcraft/labs -> {loc or '-'}")
            outside = status_of(f"{host}/camcraft/status/")
            if outside != 200:
                bad.append(f"/camcraft/status/: HTTP {outside}, want 200 (outside the labs folder: no redirect)")
            print(f"{'ok  ' if outside == 200 else 'FAIL'} {outside} {host}/camcraft/status/ (not redirected)")
        finally:
            subprocess.run(["docker", "logs", cid], check=False)
            subprocess.run(["docker", "stop", cid], check=False, capture_output=True)
    for b in bad:
        print(f"redirect_apache: {b}", file=sys.stderr)
    print("redirect_apache: " + ("FAILED" if bad else "ok"))
    return 1 if bad else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except RuntimeError as e:
        print(f"redirect_apache: {e}", file=sys.stderr)
        sys.exit(1)
