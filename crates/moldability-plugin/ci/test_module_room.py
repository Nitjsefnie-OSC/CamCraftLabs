"""Tests of module_room.py (CamCraftLabs#1435). Original tests."""

import contextlib
import io
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import module_room  # noqa: E402

MIB = 1 << 20


class ModuleRoom(unittest.TestCase):
    def run_on(self, size):
        """Exit code and output for a file of `size` bytes."""
        with tempfile.NamedTemporaryFile() as f:
            f.truncate(size)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = module_room.main(["module_room.py", f.name])
        return code, out.getvalue()

    def test_the_room_is_printed(self):
        code, out = self.run_on(10 * MIB)
        self.assertEqual(code, 0)
        self.assertIn("10.00 MiB of 16 MiB, room 6.00 MiB", out)

    def test_half_a_mib_is_the_least(self):
        self.assertEqual(self.run_on(16 * MIB - MIB // 2)[0], 0)
        code, out = self.run_on(16 * MIB - MIB // 2 + 1)
        self.assertEqual(code, 1)
        self.assertTrue(out.startswith("::error::"), out)
        self.assertIn("SolidCraft refuses a plugin whose module is over 16 MiB", out)

    def test_over_the_limit(self):
        code, out = self.run_on(17 * MIB)
        self.assertEqual(code, 1)
        self.assertIn("room -1.00 MiB", out)


if __name__ == "__main__":
    unittest.main()
