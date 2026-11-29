#!/usr/bin/env python3
"""Draws OmiMold's icons (icons/*.svg) in SolidCraft's toolbar style, with OmiGears' icon kit
(plugins/omigears/tools/make_icons.py), so the Omi plugins' icons look alike: one isometric volume,
what the command makes in the blue roles and what it is made round in the grey ones, faces shaded
by the way they face, 2.55 ink outlines, in the icon SVG subset (absolute paths, palette colours
only, no text).
usage: python3 tools/make_icons.py"""
import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "icons"
sys.dont_write_bytecode = True


def load(name, path):
    """A module from its file, under a name of its own (OmiMold's tools have files of the same
    names as OmiGears')."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load("omigears_make_icons", HERE.parents[1] / "omigears" / "tools" / "make_icons.py")
ACTIVE, PASSIVE = kit.ACTIVE, kit.PASSIVE


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def block(dw, x0, y0, z0, x1, y1, z1, roles, bore=None):
    """A box from (x0, y0, z0) to (x1, y1, z1), with a dark hole on its top when `bore` is given."""
    kit.prism(dw, [(0, rect(x0, y0, x1, y1)), (z1 - z0, rect(x0, y0, x1, y1))], roles, origin=(0, 0, z0), bore=bore)


def key(dw, x, y, z, r, h, roles):
    """A key standing on a parting face: a short round post."""
    kit.cylinder(dw, "z", (x, y, z), r, 0, h, roles)


def mold():
    """A two-part mould opened: the bottom with its cavity and two keys, the top lifted over it with
    its sprue."""
    dw = kit.Drawing("Two-part mold")
    block(dw, -1.0, -0.72, 0.0, 1.0, 0.72, 0.4, PASSIVE, bore=(0.3, (0.25, 0.18)))
    key(dw, 0.78, -0.5, 0.4, 0.11, 0.12, ACTIVE)
    key(dw, -0.75, 0.52, 0.4, 0.11, 0.12, ACTIVE)
    block(dw, -1.0, -0.72, 1.2, 1.0, 0.72, 1.58, ACTIVE, bore=(0.13, (0.55, -0.1)))
    return dw


def mold_box():
    """A box poured round a master: the far walls, the master on the floor, the near walls lower."""
    dw = kit.Drawing("Mold box")
    block(dw, -1.0, -1.0, 0.0, 1.0, 1.0, 0.12, PASSIVE)
    block(dw, -1.0, -1.0, 0.12, -0.84, 1.0, 1.1, PASSIVE)
    block(dw, -0.84, -1.0, 0.12, 1.0, -0.84, 1.1, PASSIVE)
    kit.cylinder(dw, "z", (0.05, 0.05, 0.12), 0.42, 0, 0.62, ACTIVE)
    kit.cylinder(dw, "z", (0.05, 0.05, 0.74), 0.1, 0, 0.36, ACTIVE)
    block(dw, 0.84, -0.84, 0.12, 1.0, 1.0, 0.55, PASSIVE)
    block(dw, -0.84, 0.84, 0.12, 0.84, 1.0, 0.55, PASSIVE)
    return dw


def ring_mold():
    """A tire's ring mould: the outer ring with the tread's notches inside it, round its core."""
    dw = kit.Drawing("Tire ring mold")
    inner = kit.gear(18, 0.74, 0.84, tip=0.5, root=0.5)
    kit.ring(dw, 1.0, inner, 0.5, ACTIVE, lambda: kit.cylinder(dw, "z", (0, 0, 0), 0.46, 0, 0.72, PASSIVE))
    return dw


def arrow(length, shaft, head, head_len):
    """An arrow pointing up its first coordinate, its tail at 0, drawn in a plane."""
    return [(0, -shaft), (length - head_len, -shaft), (length - head_len, -head), (length, 0),
            (length - head_len, head), (length - head_len, shaft), (0, shaft)]


def mold_check():
    """A part and the way the mould pulls off it: a block with a dome, an arrow rising beside it."""
    dw = kit.Drawing("Mold check")
    block(dw, -1.0, -0.6, 0.0, 0.5, 0.6, 0.4, PASSIVE)
    kit.cylinder(dw, "z", (-0.25, 0.0, 0.4), 0.38, 0, 0.32, PASSIVE)
    # The arrow stands in the plane y = 0.9 (kit's "y" frame: u along z, v along x), from z = 0.
    kit.prism(dw, [(0, arrow(1.4, 0.1, 0.3, 0.5)), (0.22, arrow(1.4, 0.1, 0.3, 0.5))], ACTIVE, axis="y", origin=(0.85, 0.0, 0.0))
    return dw


def molds():
    """The ribbon group's button: a closed two-part mould, its sprue on top."""
    dw = kit.Drawing("Molds")
    block(dw, -1.0, -0.75, 0.0, 1.0, 0.75, 0.55, PASSIVE)
    block(dw, -1.0, -0.75, 0.55, 1.0, 0.75, 1.1, ACTIVE, bore=(0.16, (0.45, 0.0)))
    return dw


def edit():
    """Edit part: a two-part mould already made, closed, all of it in grey, and SolidCraft's edit
    pencil over it, as OmiGears' Edit gear draws its gear."""
    dw = kit.Drawing("Edit part")
    block(dw, -1.0, -0.75, 0.0, 1.0, 0.75, 0.55, PASSIVE)
    block(dw, -1.0, -0.75, 0.55, 1.0, 0.75, 1.1, PASSIVE, bore=(0.16, (0.45, 0.0)))
    kit.pencil(dw, (-0.15, 0.95), 1.95, 0.5, 45)
    return dw


ICONS = {"mold": mold, "mold-box": mold_box, "ring-mold": ring_mold, "mold-check": mold_check, "molds": molds, "edit": edit}


def main() -> None:
    OUT.mkdir(exist_ok=True)
    for name, make in ICONS.items():
        (OUT / f"{name}.svg").write_text(make().svg(), encoding="utf-8")
    print(f"wrote {len(ICONS)} icons to {OUT}")


if __name__ == "__main__":
    main()
