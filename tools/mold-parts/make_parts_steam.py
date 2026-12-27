"""Writes the mold test parts of CamCraftLabs#1406 (the steam in thin sand, CAST-STEAM) as STEP
and as reader JSON, with the Python standard library only (no CAD kernel, no network).

Our own script, built on tools/step-reader/make_parts_plain.py (the same STEP writer and reader
JSON). A part is the block with a narrow slot that the video's founder vented: the sand fin that
formed the slot stands between two metal faces of the part, and thin sand there traps steam. The
parts are test input for crates/mold/tests/cast_practice.rs, parts.rs and mcp.rs, and are not
cases of data/mold/expected.json.
Usage: make_parts_steam.py <out_dir>
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "step-reader"))
from make_parts_plain import Solid  # noqa: E402  (our own module)

UP, DOWN = [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]
PX, NX, PY, NY = [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]


def rect(x0, x1, y0, y1, z):
    return [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]


def wall_x(x, y0, y1, z0, z1):
    return [[x, y0, z0], [x, y1, z0], [x, y1, z1], [x, y0, z1]]


def wall_y(y, x0, x1, z0, z1):
    return [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]]


def block_slot(width, length, deep, height=20.0):
    """The block 60 x 40 x `height` mm with a slot `width` wide (along X), `length` long (along Y)
    and `deep` down from its top: the two long walls of the slot face each other across `width`
    mm of sand."""
    s = Solid()
    x0, x1, y0, y1 = -30.0, 30.0, -20.0, 20.0
    w, l = width / 2.0, length / 2.0
    zb = height - deep
    s.plane(DOWN, rect(x0, x1, y0, y1, 0.0))
    s.plane(UP, rect(x0, x1, y0, y1, height), [rect(-w, w, -l, l, height)])
    s.plane(PX, wall_x(x1, y0, y1, 0.0, height))
    s.plane(NX, wall_x(x0, y0, y1, 0.0, height))
    s.plane(PY, wall_y(y1, x0, x1, 0.0, height))
    s.plane(NY, wall_y(y0, x0, x1, 0.0, height))
    s.plane(PX, wall_x(-w, -l, l, zb, height))
    s.plane(NX, wall_x(w, -l, l, zb, height))
    s.plane(PY, wall_y(-l, -w, w, zb, height))
    s.plane(NY, wall_y(l, -w, w, zb, height))
    s.plane(UP, rect(-w, w, -l, l, zb))
    volume = 60.0 * 40.0 * height - width * length * deep
    return s, volume


PARTS = (("steam_slot", lambda: block_slot(4.0, 20.0, 12.0)),)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, build in PARTS:
        solid, volume = build()
        solid.check()
        got = solid.mesh_volume()
        if abs(got - volume) > 2e-3 * volume:
            print(f"{name}: mesh volume {got:.1f} differs from {volume:.1f}", file=sys.stderr)
            return 1
        with open(os.path.join(out, name + ".step"), "w") as f:
            f.write(solid.step(name).replace("machinability test part", "mold test part"))
        with open(os.path.join(out, name + ".brep.json"), "w") as f:
            json.dump(solid.brep_json(volume), f, separators=(",", ":"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
