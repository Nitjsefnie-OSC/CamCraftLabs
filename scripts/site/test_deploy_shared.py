"""deploy.sh sends every shared file of the top bar with the index (CamCraftLabs#427, #1425). No network.

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'
"""

import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import smoke  # noqa: E402
import test_topbar  # noqa: E402
from test_deploy import deploy  # noqa: E402


class SharedFiles(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.site, self.labs = Path(tmp.name) / "site", Path(tmp.name) / "www/camcraft/labs"
        self.site.mkdir()
        self.labs.mkdir(parents=True)
        test_topbar.build(self.site)

    @unittest.skipUnless(shutil.which("rsync"), "rsync not installed")
    def test_the_index_brings_every_shared_file_before_the_pages(self):
        shared = {p.name for p in self.site.iterdir() if p.is_file()} - {"index.html"}
        self.assertLessEqual({"labs-bar.css", "labs-bar.js", "labs-tool.css", "site.css"}, shared)
        r = deploy(str(self.labs), "index", str(self.site), env={"SITE_DEPLOY_PART": "assets"})
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual({p.name for p in self.labs.iterdir()}, shared)
        r = deploy(str(self.labs), "index", str(self.site), env={"SITE_DEPLOY_PART": "pages"})
        self.assertEqual(r.returncode, 0, r.stderr)
        for path in smoke.files_of(self.site, "index"):  # what the check after the upload asks for
            self.assertTrue((self.labs / path).exists(), path)

    @unittest.skipUnless(shutil.which("rsync"), "rsync not installed")
    def test_a_taken_page_finds_what_it_names(self):
        for item in ("index", "nc2sc"):
            r = deploy(str(self.labs), item, str(self.site))
            self.assertEqual(r.returncode, 0, r.stderr)
        html = (self.labs / "nc2sc/index.html").read_text()
        named = re.findall(r'(?:href|src)="(\.\./labs-[^"?]+)', html)
        self.assertEqual(len(named), 3)
        for link in named:
            self.assertTrue((self.labs / "nc2sc" / link).resolve().is_file(), link)


if __name__ == "__main__":
    unittest.main()
