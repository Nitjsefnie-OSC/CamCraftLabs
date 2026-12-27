"""Tests of how redirect_apache.py gets its Apache image and reports a docker failure (CamCraftLabs#1489).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

No docker: a stand-in on the PATH writes down each call and fails as often as the test says.
"""

import contextlib
import io
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))

import redirect_apache as ra  # noqa: E402

STAND_IN = """#!/bin/sh
echo "$*" >> "$FAKE/calls"
case "$1" in
image) test -e "$FAKE/here" || { echo "No such image" >&2; exit 1; } ;;
pull)
  if test -s "$FAKE/fails"; then
    tail -n +2 "$FAKE/fails" > "$FAKE/rest"
    mv "$FAKE/rest" "$FAKE/fails"
    echo "toomanyrequests: the registry said no" >&2
    exit 1
  fi
  touch "$FAKE/here" ;;
run) echo "docker: port is taken" >&2; exit 125 ;;
esac
"""


class ImageTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.fake = Path(tmp.name)
        (self.fake / "docker").write_text(STAND_IN)
        (self.fake / "docker").chmod(0o755)
        env = mock.patch.dict(os.environ, {"FAKE": tmp.name, "PATH": f"{tmp.name}:/usr/bin:/bin"})
        env.start()
        self.addCleanup(env.stop)
        self.waits = []

    def fail_pulls(self, times):
        (self.fake / "fails").write_text("x\n" * times)

    def calls(self, name):
        return [c for c in (self.fake / "calls").read_text().splitlines() if c.split()[0] == name]

    def fetch(self):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            ra.fetch_image(sleep=self.waits.append)
        return err.getvalue()

    def test_an_image_that_is_here_is_not_downloaded(self):
        (self.fake / "here").touch()
        self.fetch()
        self.assertEqual((self.calls("pull"), self.waits), ([], []))

    def test_a_good_download_does_not_wait(self):
        self.assertEqual(self.fetch(), "")
        self.assertEqual((self.calls("pull"), self.waits), ([f"pull --quiet {ra.IMAGE}"], []))

    def test_a_failed_download_is_tried_again_and_says_why(self):
        self.fail_pulls(2)
        said = self.fetch()
        self.assertEqual(self.waits, list(ra.PULL_WAITS))
        self.assertEqual(len(self.calls("pull")), 3)
        self.assertEqual(said.count("toomanyrequests: the registry said no"), 2)

    def test_the_last_failed_download_is_an_error(self):
        self.fail_pulls(9)
        with self.assertRaisesRegex(ra.DockerError, "docker pull: exit 1: toomanyrequests"):
            self.fetch()
        self.assertEqual(self.waits, list(ra.PULL_WAITS))

    def test_a_failed_run_is_not_tried_again_and_prints_what_docker_said(self):
        (self.fake / "here").touch()
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            self.assertEqual(ra.main(), 1)
        self.assertEqual(len(self.calls("run")), 1)
        self.assertIn("--pull=never", self.calls("run")[0])
        self.assertIn("the redirect was not tested: docker run: exit 125: docker: port is taken", err.getvalue())

    def test_a_machine_without_docker_gets_a_message_at_once(self):
        err = io.StringIO()
        with mock.patch.dict(os.environ, {"PATH": str(self.fake / "none")}), contextlib.redirect_stderr(err):
            self.assertEqual(ra.main(), 1)
        self.assertIn("there is no docker on this machine", err.getvalue())

    def test_a_docker_that_hangs_is_ended(self):
        (self.fake / "docker").write_text("#!/bin/sh\nexec sleep 30\n")
        with self.assertRaisesRegex(ra.DockerError, "docker pull: no end after 0.2 s"):
            ra.docker("pull", ra.IMAGE, timeout=0.2)


if __name__ == "__main__":
    unittest.main()
