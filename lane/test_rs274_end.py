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
    result = subprocess.run(["sh", "-c", command, "sh", str(FILTER)], input=text,
                            capture_output=True, text=True, timeout=20, check=False)
    return result.returncode, result.stdout


class End(unittest.TestCase):
    def test_an_endless_message_is_cut_after_its_block(self):
        script = f"(echo canon; yes '{MESSAGE}\nG1 X20') 2>/dev/null | awk -f \"$1\""
        self.assertEqual(run(script), (3, f"canon\n{MESSAGE}\nG1 X20\n"))

    def test_the_message_as_the_last_line_is_kept(self):
        self.assertEqual(run('awk -f "$1"', f"a\n{MESSAGE}\n"), (3, f"a\n{MESSAGE}\n"))

    def test_other_output_is_not_changed(self):
        text = "  1 N..... USE_LENGTH_UNITS(CANON_UNITS_MM)\nBad G code used\nG187 P1\n\nexecuting\n"
        self.assertEqual(run('awk -f "$1"', text), (0, text))


# Stands in for rs274: its message for ever, also when nobody reads it, or a short output for end.ngc.
STAND_IN = f"""#!{sys.executable}
import os, signal, sys, time
signal.signal(signal.SIGPIPE, signal.SIG_IGN)
if sys.argv[-1] == "slow.ngc":
    time.sleep(60)
os.write(1, ("canon of " + sys.argv[-1] + "\\n").encode())
while sys.argv[-1] != "end.ngc":
    try:
        os.write(1, b"{MESSAGE}\\nG1 X20\\n")
    except OSError:
        pass
"""


class Programs(unittest.TestCase):
    def programs(self, names, limit):
        """Runs the programs with the stand-in: the result, and the output of each program."""
        with tempfile.TemporaryDirectory() as folder:
            work = Path(folder)
            shutil.copy(FILTER, work)
            stand_in = work / "bin" / "rs274"
            stand_in.parent.mkdir()
            stand_in.write_text(STAND_IN)
            stand_in.chmod(0o755)
            (work / "list.txt").write_text("".join(f"{name}\n" for name in names))
            path = f"{stand_in.parent}{os.pathsep}{os.environ['PATH']}"
            result = subprocess.run(["sh", str(FILTER.with_name("rs274-programs.sh"))], cwd=work,
                                    timeout=30, capture_output=True, text=True, check=False,
                                    env=dict(os.environ, PATH=path, RS274_LIMIT=limit))
            return result, [(work / f"{name}.canon").read_text() for name in names]

    def test_a_program_that_never_stops_is_stopped_and_the_next_one_runs(self):
        result, canon = self.programs(["cut a.ngc", "end.ngc", "cut b.ngc"], "10")
        self.assertEqual((result.returncode, result.stderr), (0, ""))
        self.assertEqual(canon, [f"canon of cut a.ngc\n{MESSAGE}\nG1 X20\n", "canon of end.ngc\n",
                                 f"canon of cut b.ngc\n{MESSAGE}\nG1 X20\n"])

    def test_a_program_that_reaches_the_time_limit_fails_the_run(self):
        result, canon = self.programs(["slow.ngc", "end.ngc"], "1")
        self.assertEqual(result.returncode, 1)
        self.assertIn("slow.ngc reached the time limit", result.stderr)
        self.assertEqual(canon, ["", "canon of end.ngc\n"])


if __name__ == "__main__":
    unittest.main()
