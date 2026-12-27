"""The rs274 output filter stops at the end-of-file message, which rs274 repeats for ever (CamCraftLabs#663)."""

import subprocess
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


if __name__ == "__main__":
    unittest.main()
