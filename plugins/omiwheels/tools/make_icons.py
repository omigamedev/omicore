#!/usr/bin/env python3
"""Draws OmiWheels' icons (icons/*.svg) in SolidCraft's toolbar style, with OmiGears' icon kit
(plugins/omigears/tools/make_icons.py), so the Omi plugins' icons look alike: one isometric volume,
the result in the blue roles and other parts in the grey ones, faces shaded by the way they face,
2.55 ink outlines, in the icon SVG subset (absolute paths, palette colours only, no text).
usage: python3 tools/make_icons.py"""
import importlib.util
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "icons"
sys.dont_write_bytecode = True


def load(name, path):
    """A module from its file, under a name of its own (OmiWheels' tools have files of the same
    names as OmiGears')."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load("omigears_make_icons", HERE.parents[1] / "omigears" / "tools" / "make_icons.py")
ACTIVE, PASSIVE = kit.ACTIVE, kit.PASSIVE


def hexagon(af, c=(0.0, 0.0)):
    corner = af / math.sqrt(3)
    return [kit.polar(corner, k * math.pi / 3, c) for k in range(6)]


def bar(phi, r0, r1, w):
    """A spoke: a bar from radius r0 to r1 along the angle phi, w wide."""
    d, n = (math.cos(phi), math.sin(phi)), (-math.sin(phi), math.cos(phi))
    return [(r0 * d[0] - w * n[0], r0 * d[1] - w * n[1]), (r1 * d[0] - w * n[0], r1 * d[1] - w * n[1]),
            (r1 * d[0] + w * n[0], r1 * d[1] + w * n[1]), (r0 * d[0] + w * n[0], r0 * d[1] + w * n[1])]


def spokes_inside(dw, roles, count=5, r0=0.2, r1=0.86, h=0.12, hub=0.24, hub_h=0.3, phase=0.3):
    """A face of spokes on the floor of a ring, and the hub standing on it, far ones first."""
    angles = sorted((phase + 2 * math.pi * k / count for k in range(count)), key=lambda a: math.cos(a) + math.sin(a))
    for a in angles:
        kit.prism(dw, [(0, bar(a, r0, r1, 0.09)), (h, bar(a, r0, r1, 0.09))], roles)
    kit.cylinder(dw, "z", (0, 0, 0), hub, 0, hub_h, roles)
    dw.face([[kit.Arc("z", (0, 0, hub_h), 0.1, 0, 2 * math.pi)]], roles[2])


def rim():
    """A rim lying on its face, as it prints: the barrel, its lip, and spokes to the hub inside."""
    dw = kit.Drawing("Wheel rim")
    kit.ring(dw, 1.0, 0.86, 0.42, ACTIVE, lambda: spokes_inside(dw, ACTIVE, hub_h=0.22))
    return dw


def tread(teeth=16, r=1.0, depth=0.1):
    return kit.gear(teeth, r, r - depth, tip=0.48, root=0.52)


def tire():
    """A tire lying on its side: its lugs round it, the hole for the rim in its middle."""
    dw = kit.Drawing("Tire")
    p = tread()
    kit.prism(dw, [(0, p), (0.62, p)], ACTIVE, bore=0.6)
    return dw


def hub():
    """A wheel hex with its bore, and the pin across its top in its slot."""
    dw = kit.Drawing("Wheel hub")
    h = hexagon(1.5)
    kit.prism(dw, [(0, h), (0.62, h)], ACTIVE, bore=0.26)
    kit.cylinder(dw, "x", (-0.82, 0, 0.62), 0.11, 0, 1.64, PASSIVE)
    return dw


def link_side(x, z, heading, length=0.38, h=0.2):
    """A track link seen from its side, in (x, z): a block with rounded-off ends from (x, z) along
    `heading`, its inner face towards the loop's middle."""
    c, s = math.cos(heading), math.sin(heading)
    pts = [(0.0, 0.03), (0.05, 0.0), (length - 0.05, 0.0), (length, 0.03), (length, h - 0.04), (length - 0.07, h), (0.07, h), (0.0, h - 0.04)]
    return [(x + c * u - s * v, z + s * u + c * v) for u, v in pts]


def track():
    """A run of track links with the drive sprocket over its end, its teeth between the links, as
    the rack icon has its pinion."""
    dw = kit.Drawing("Track system")
    pitch, run, h = 0.44, 4, 0.24
    # The links, far end first: blocks with rounded-off ends, a gap at each pin.
    for i in reversed(range(run)):
        side = link_side(-1.0 + i * pitch, 0.0, 0.0, length=pitch - 0.06, h=h)
        kit.prism(dw, [(0.0, [(z, x) for x, z in side]), (0.62, [(z, x) for x, z in side])], ACTIVE, axis="y")
    # The sprocket standing on the last links, its teeth reaching down between them.
    r = 0.52
    centre = (-1.0 + (run - 1) * pitch + 0.02, h + r - 0.08)
    p = kit.gear(10, r, r - 0.16, tip=0.3, root=0.42, phase=math.pi / 10, c=centre)
    kit.prism(dw, [(0.16, [(z, x) for x, z in p]), (0.48, [(z, x) for x, z in p])], PASSIVE, axis="y", bore=(0.12, (centre[1], centre[0])))
    return dw


def wheels():
    """The ribbon group's button: a wheel standing on its tread, its rim's face towards you."""
    dw = kit.Drawing("Wheels")
    kit.cylinder(dw, "y", (0, 0, 0), 1.0, 0, 0.75, ACTIVE)
    # The rim's face on the tire's near side, its hub at the middle.
    kit.cylinder(dw, "y", (0, 0, 0), 0.6, 0.75, 0.82, PASSIVE)
    kit.cylinder(dw, "y", (0, 0, 0), 0.2, 0.82, 0.95, PASSIVE)
    return dw


def edit():
    """Edit part: a rim already made, in grey, and SolidCraft's edit pencil over it, as OmiGears'
    Edit gear draws its gear."""
    dw = kit.Drawing("Edit part")
    kit.ring(dw, 1.0, 0.86, 0.42, PASSIVE, lambda: spokes_inside(dw, PASSIVE, hub_h=0.22))
    kit.pencil(dw, (-0.15, 1.0), 1.95, 0.5, 45)
    return dw


ICONS = {"rim": rim, "tire": tire, "hub": hub, "track": track, "wheels": wheels, "edit": edit}


def main() -> None:
    OUT.mkdir(exist_ok=True)
    for name, make in ICONS.items():
        (OUT / f"{name}.svg").write_text(make().svg(), encoding="utf-8")
    print(f"wrote {len(ICONS)} icons to {OUT}")


if __name__ == "__main__":
    main()
