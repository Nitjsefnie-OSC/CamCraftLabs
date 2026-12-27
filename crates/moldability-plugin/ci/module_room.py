"""The room that a plugin's module has left below SolidCraft's limit (CamCraftLabs#1435).

SolidCraft takes a command's component of at most 16 MiB. The texts of a new language or a new check
can fill the rest unseen until main goes red (CamCraftLabs#1433), so this prints the room at each run
and fails while there is still some left.

Usage: module_room.py <moldability.wasm>
Provenance: our own code.
"""

import os
import sys

MIB = 1 << 20
LIMIT = 16 * MIB
LEAST = MIB // 2


def report(size):
    """The line for the log, and whether the room is enough."""
    room = LIMIT - size
    line = f"module size: {size / MIB:.2f} MiB of 16 MiB, room {room / MIB:.2f} MiB"
    if room >= LEAST:
        return line, True
    why = (f"{line}. That is less than 0.5 MiB: SolidCraft refuses a plugin whose module is over "
           "16 MiB, so the next texts or checks would break it. Make room first: "
           "docs/decisions/1435-packed-texts.md says what fills the module.")
    return why, False


def main(argv):
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    line, enough = report(os.path.getsize(argv[1]))
    print(line if enough else f"::error::{line}")
    return 0 if enough else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
