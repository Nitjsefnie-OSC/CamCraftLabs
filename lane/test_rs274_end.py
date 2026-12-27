"""The rs274 output filter stops at the end-of-file message, which rs274 repeats for ever (CamCraftLabs#663)."""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

FILTER = Path(__file__).with_name("rs274-end.awk")
MESSAGE = "File ended with no percent sign or program end"


def run(command, text=None):
    return subprocess.run(["sh", "-c", command, "sh", str(FILTER)], input=text,
                          capture_output=True, text=True, timeout=20, check=True).stdout


class End(unittest.TestCase):
    def test_an_endless_message_is_cut_after_its_block(self):
        script = f"(echo canon; yes '{MESSAGE}\nG1 X20') 2>/dev/null | awk -f \"$1\""
        self.assertEqual(run(script), f"canon\n{MESSAGE}\nG1 X20\n")

    def test_the_message_as_the_last_line_is_kept(self):
        self.assertEqual(run('awk -f "$1"', f"a\n{MESSAGE}\n"), f"a\n{MESSAGE}\n")

    def test_other_output_is_not_changed(self):
        text = "  1 N..... USE_LENGTH_UNITS(CANON_UNITS_MM)\nBad G code used\nG187 P1\n\nexecuting\n"
        self.assertEqual(run('awk -f "$1"', text), text)


# Stands in for rs274: its message for ever, also when nobody reads it, or a short output for end.ngc.
STAND_IN = f"""#!{sys.executable}
import os, signal, sys
signal.signal(signal.SIGPIPE, signal.SIG_IGN)
os.write(1, ("canon of " + sys.argv[-1] + "\\n").encode())
while sys.argv[-1] != "end.ngc":
    try:
        os.write(1, b"{MESSAGE}\\nG1 X20\\n")
    except OSError:
        pass
"""


class Programs(unittest.TestCase):
    def test_a_program_that_never_stops_is_stopped_and_the_next_one_runs(self):
        with tempfile.TemporaryDirectory() as folder:
            work = Path(folder)
            shutil.copy(FILTER, work)
            stand_in = work / "bin" / "rs274"
            stand_in.parent.mkdir()
            stand_in.write_text(STAND_IN)
            stand_in.chmod(0o755)
            (work / "list.txt").write_text("cut a.ngc\nend.ngc\ncut b.ngc\n")
            path = f"{stand_in.parent}{os.pathsep}{os.environ['PATH']}"
            subprocess.run(["sh", str(FILTER.with_name("rs274-programs.sh"))], cwd=work, timeout=20,
                           check=True, env=dict(os.environ, PATH=path))
            for name in ("cut a.ngc", "cut b.ngc"):
                self.assertEqual((work / f"{name}.canon").read_text(),
                                 f"canon of {name}\n{MESSAGE}\nG1 X20\n")
            self.assertEqual((work / "end.ngc.canon").read_text(), "canon of end.ngc\n")


if __name__ == "__main__":
    unittest.main()
