#!/usr/bin/env python3
"""Draws OmiLaser's icons (icons/*.svg) in SolidCraft's toolbar style, with OmiGears' icon kit
(plugins/omigears/tools/make_icons.py), so the Omi plugins' icons look alike: one isometric volume,
what the command makes in the blue roles and what it is made on in the grey ones, faces shaded by
the way they face, 2.55 ink outlines, in the icon SVG subset (absolute paths, palette colours only,
no text).
usage: python3 tools/make_icons.py"""
import importlib.util
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "icons"
sys.dont_write_bytecode = True


def load(name, path):
    """A module from its file, under a name of its own (OmiLaser's tools have files of the same
    names as OmiGears')."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load("omigears_make_icons", HERE.parents[1] / "omigears" / "tools" / "make_icons.py")
ACTIVE, PASSIVE = kit.ACTIVE, kit.PASSIVE


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def block(dw, x0, y0, z0, x1, y1, z1, roles):
    kit.prism(dw, [(0, rect(x0, y0, x1, y1)), (z1 - z0, rect(x0, y0, x1, y1))], roles, origin=(0, 0, z0))


def hole(dw, x, y, z, r, roles):
    """A hole through a plate, seen as a dark ellipse on its top, as the kit draws a bore."""
    dw.face([[kit.Arc("z", (x, y, z), r, 0, 2 * math.pi)]], roles[2])


def laser_head(dw, x, y, z):
    """A diode module over (x, y), its lens `z` above the sheet's top: a block, its nozzle, and the
    beam down to the sheet."""
    kit.cylinder(dw, "z", (x, y, 0.0), 0.075, 0, z, ACTIVE, cap=False)
    kit.cylinder(dw, "z", (x, y, z), 0.17, 0, 0.2, ACTIVE)
    block(dw, x - 0.42, y - 0.42, z + 0.2, x + 0.42, y + 0.42, z + 1.0, ACTIVE)


SHEET = 0.16


def sheet(dw, x0=-1.0, y0=-1.0, x1=1.0, y1=1.0):
    """The sheet on the laser's bed, its top at z = 0."""
    block(dw, x0, y0, -SHEET, x1, y1, 0.0, PASSIVE)


def laser():
    """Laser profile and test pieces: the module over a sheet, scoring a row of test squares, each
    darker than the last."""
    dw = kit.Drawing("Laser profile and test pieces")
    sheet(dw)
    for i, shade in enumerate((PASSIVE[1], PASSIVE[2], ACTIVE[2])):
        x = -0.55 + 0.52 * i
        dw.face([[(x - 0.21, 0.2, 0.0), (x + 0.21, 0.2, 0.0), (x + 0.21, 0.68, 0.0), (x - 0.21, 0.68, 0.0)]], shade)
    laser_head(dw, 0.3, -0.42, 0.75)
    return dw


def laser_group():
    """The ribbon group's button: the module over a sheet, half way round a circle it is cutting."""
    dw = kit.Drawing("Laser")
    sheet(dw)
    c, r = (-0.05, 0.05), 0.62
    end = math.radians(200)
    dw.line([kit.Arc("z", (c[0], c[1], 0.0), r, math.radians(-70), end)])
    laser_head(dw, c[0] + r * math.cos(end), c[1] + r * math.sin(end), 0.75)
    return dw


def plate():
    """Plates: a grid plate, a hole in every pitch square."""
    dw = kit.Drawing("Plates")
    block(dw, -1.25, -0.95, 0.0, 1.25, 0.95, 0.16, ACTIVE)
    for i in range(4):
        for j in range(3):
            hole(dw, -0.9 + 0.6 * i, -0.6 + 0.6 * j, 0.16, 0.11, ACTIVE)
    return dw


def box():
    """Boxes: an open finger-jointed box, the fingers of its walls showing at three corners."""
    dw = kit.Drawing("Box")
    x0, x1, y0, y1, h, t = -1.0, 1.0, -0.8, 0.8, 1.05, 0.28
    # The walls as two L-shaped bodies, the far pair and the near pair, so that no line of the kit's
    # crosses a face where two walls lie flush: the joints are drawn below, as they are cut. The
    # floor sits between them, flush with their feet.
    far = [(x0, y0), (x1 - t, y0), (x1 - t, y0 + t), (x0 + t, y0 + t), (x0 + t, y1 - t), (x0, y1 - t)]
    near = [(x0, y1 - t), (x1 - t, y1 - t), (x1 - t, y0), (x1, y0), (x1, y1), (x0, y1)]
    kit.prism(dw, [(0, far), (h, far)], ACTIVE)
    block(dw, x0 + t, y0 + t, 0.0, x1 - t, y1 - t, t, ACTIVE)
    kit.prism(dw, [(0, near), (h, near)], ACTIVE)
    # Each corner is in three, held in turn by one wall and the other: where the other wall holds
    # it, its finger's end shows on this wall's face, ringed by the joint.
    a, b = h / 3, 2 * h / 3
    dw.line([(x1, y1, a), (x1, y1 - t, a), (x1, y1 - t, b), (x1, y1, b)])        # the near wall's finger, on the near side
    dw.line([(x1, y0, a), (x1, y0 + t, a), (x1, y0 + t, b), (x1, y0, b)])        # the back wall's, at the far corner
    dw.line([(x0, y1, a), (x0 + t, y1, a), (x0 + t, y1, b), (x0, y1, b)])        # the far side's, on the near wall
    dw.line([(x1 - t, y1, 0.0), (x1 - t, y1, a), (x1, y1, a)])                   # the near side's two fingers
    dw.line([(x1, y1, b), (x1 - t, y1, b), (x1 - t, y1, h), (x1 - t, y1 - t, h)])
    return dw


def edit():
    """Edit part: a grid plate already made, all of it in grey, and SolidCraft's edit pencil over
    it, as OmiGears' Edit gear draws its gear."""
    dw = kit.Drawing("Edit part")
    block(dw, -1.25, -0.95, 0.0, 1.25, 0.95, 0.16, PASSIVE)
    for i in range(4):
        for j in range(3):
            hole(dw, -0.9 + 0.6 * i, -0.6 + 0.6 * j, 0.16, 0.11, PASSIVE)
    kit.pencil(dw, (-0.15, 0.95), 1.95, 0.5, 45)
    return dw


ICONS = {"laser": laser, "plate": plate, "box": box, "laser-group": laser_group, "edit": edit}
# Gear plate's, Engrave jig's and Layout's, drawn with these helpers.
import gear_jig_icons  # noqa: E402
ICONS.update(gear_jig_icons.icons(sys.modules[__name__]))


def main() -> None:
    OUT.mkdir(exist_ok=True)
    for name, make in ICONS.items():
        (OUT / f"{name}.svg").write_text(make().svg(), encoding="utf-8")
    print(f"wrote {len(ICONS)} icons to {OUT}")


if __name__ == "__main__":
    main()
