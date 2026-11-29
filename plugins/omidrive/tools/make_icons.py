#!/usr/bin/env python3
"""Draws OmiDrive's icons (icons/*.svg) in SolidCraft's toolbar style, with OmiGears' icon kit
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
    """A module from its file, under a name of its own (OmiDrive's tools have files of the same
    names as OmiGears')."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load("omigears_make_icons", HERE.parents[1] / "omigears" / "tools" / "make_icons.py")
ACTIVE, PASSIVE = kit.ACTIVE, kit.PASSIVE


def hexagon(af, c=(0.0, 0.0), turn=0.0):
    corner = af / math.sqrt(3)
    return [kit.polar(corner, turn + k * math.pi / 3, c) for k in range(6)]


def square(s, c=(0.0, 0.0)):
    h = s / 2
    return [(c[0] - h, c[1] - h), (c[0] + h, c[1] - h), (c[0] + h, c[1] + h), (c[0] - h, c[1] + h)]


def shaft():
    """A hex shaft lying along x, its near end chamfered and a round journal past it."""
    dw = kit.Drawing("Shaft")
    h = hexagon(0.62, turn=math.pi / 6)
    kit.prism(dw, [(-1.6, h), (1.0, h)], ACTIVE, axis="x")
    small = [kit.polar(0.42 * 0.98, 2 * math.pi * k / 24) for k in range(24)]
    kit.prism(dw, [(1.0, small), (1.75, small)], ACTIVE, axis="x")
    return dw


def yoke_ears(dw, x0, x1, r, s, roles, axis_pin="y"):
    """A yoke's two ears from x0 to x1 along x: plates at ±s across the pin's axis, r out."""
    for sign in (-1, 1):
        if axis_pin == "y":
            plate = [(-r * 0.62, s * sign), (r * 0.62, s * sign), (r * 0.62, (s + 0.24) * sign), (-r * 0.62, (s + 0.24) * sign)]
            # u, v of the x frame are (y, z): the ear stands at y = ±s.
            plate = [(v, u) for u, v in plate]
        else:
            plate = [(-r * 0.62, s * sign), (r * 0.62, s * sign), (r * 0.62, (s + 0.24) * sign), (-r * 0.62, (s + 0.24) * sign)]
        kit.prism(dw, [(x0, plate), (x1, plate)], roles, axis="x")


def ujoint():
    """A universal joint: two yokes along x, their ears crossing, and the cross between them."""
    dw = kit.Drawing("Universal joint")
    kit.cylinder(dw, "x", (0, 0, 0), 0.5, -1.7, -0.75, ACTIVE)
    yoke_ears(dw, -0.75, 0.35, 0.5, 0.3, ACTIVE, axis_pin="z")
    kit.cylinder(dw, "z", (0, 0, 0), 0.13, -0.62, 0.62, PASSIVE)
    kit.cylinder(dw, "y", (0, 0, 0), 0.13, -0.62, 0.62, PASSIVE)
    yoke_ears(dw, -0.35, 0.75, 0.5, 0.3, ACTIVE, axis_pin="y")
    kit.cylinder(dw, "x", (0, 0, 0), 0.5, 0.75, 1.7, ACTIVE)
    return dw


def coupling():
    """A jaw coupling standing up: two hubs and the spider between them."""
    dw = kit.Drawing("Coupling")
    kit.cylinder(dw, "z", (0, 0, 0), 0.85, 0.0, 0.55, ACTIVE)
    spider = kit.gear(6, 0.85, 0.45, tip=0.5, root=0.5)
    kit.prism(dw, [(0.55, spider), (0.8, spider)], PASSIVE)
    kit.cylinder(dw, "z", (0, 0, 0), 0.85, 0.8, 1.35, ACTIVE)
    dw.face([[kit.Arc("z", (0, 0, 1.35), 0.3, 0, 2 * math.pi)]], ACTIVE[2])
    return dw


def bearing():
    """A ball bearing lying on its face: the outer ring, balls round the inner ring."""
    dw = kit.Drawing("Bearing")

    def inside():
        for k in range(7):
            a = 2 * math.pi * k / 7 + 0.4
            kit.cylinder(dw, "z", (0.7 * math.cos(a), 0.7 * math.sin(a), 0.05), 0.14, 0, 0.3, PASSIVE)
        kit.cylinder(dw, "z", (0, 0, 0), 0.52, 0, 0.42, ACTIVE, cap=False)
        dw.face([[kit.Arc("z", (0, 0, 0.42), 0.52, 0, 2 * math.pi)], [kit.Arc("z", (0, 0, 0.42), 0.28, 0, 2 * math.pi)]], ACTIVE[0], evenodd=True)

    kit.ring(dw, 1.0, 0.86, 0.42, ACTIVE, inside)
    return dw


def adaptor():
    """A hex sleeve with a round bore: a motor shaft to a hex."""
    dw = kit.Drawing("Adaptor")
    h = hexagon(1.5)
    kit.prism(dw, [(0, h), (0.9, h)], ACTIVE, bore=0.36)
    return dw


def drive():
    """The ribbon group's button: a driveshaft along x with a universal joint in its middle."""
    dw = kit.Drawing("Drive")
    kit.cylinder(dw, "x", (0, 0, 0), 0.32, -1.9, -0.55, ACTIVE)
    yoke_ears(dw, -0.55, 0.25, 0.42, 0.24, ACTIVE, axis_pin="z")
    kit.cylinder(dw, "y", (0, 0, 0), 0.1, -0.5, 0.5, PASSIVE)
    yoke_ears(dw, -0.25, 0.55, 0.42, 0.24, ACTIVE, axis_pin="y")
    kit.cylinder(dw, "x", (0, 0, 0), 0.32, 0.55, 1.9, ACTIVE)
    return dw


def bevel(dw, axis, origin, r, w0, w1, teeth, roles, flip=False):
    """A bevel gear along `axis` from w0 to w1: its back face at w0 (w1 with `flip`), its teeth
    narrowing to 0.62 of it at the other end."""
    p = kit.gear(teeth, r, r * 0.86)
    small = kit.turned(p, 0, 0.62)
    back = w0 + 0.12 * (w1 - w0)
    levels = [(w0, small), (w1 - 0.12 * (w1 - w0), p), (w1, p)] if flip else [(w0, p), (back, p), (w1, small)]
    kit.prism(dw, levels, roles, axis=axis, origin=origin)


def differential():
    """A differential: its case along x, the bevel ring on its far end, the pinion meshing."""
    dw = kit.Drawing("Differential")
    kit.cylinder(dw, "x", (0, 0, 0), 0.18, -1.9, -1.2, PASSIVE)
    bevel(dw, "x", (0, 0, 0), 1.05, -1.2, -0.75, 20, ACTIVE)
    kit.cylinder(dw, "x", (0, 0, 0), 0.62, -0.75, 0.95, ACTIVE)
    kit.cylinder(dw, "x", (0, 0, 0), 0.18, 0.95, 1.8, PASSIVE)
    # The pinion in front of the ring's teeth, its axis along y.
    bevel(dw, "y", (-0.55, 0, 0), 0.4, 0.75, 1.25, 9, PASSIVE, flip=True)
    kit.cylinder(dw, "y", (-0.55, 0, 0), 0.14, 1.25, 1.9, PASSIVE)
    return dw


def gearbox():
    """A gearbox: its housing, the spur on top and the motor's pinion meshing with it."""
    dw = kit.Drawing("Gearbox")
    hull = [kit.polar(0.85, math.pi / 2 + math.pi * k / 16, (-0.75, 0)) for k in range(17)] + [kit.polar(0.85, -math.pi / 2 + math.pi * k / 16, (0.75, 0)) for k in range(17)]
    kit.prism(dw, [(0.0, hull), (0.85, hull)], ACTIVE)
    spur = kit.gear(22, 0.8, 0.7, c=(-0.75, 0))
    kit.prism(dw, [(0.85, spur), (1.12, spur)], PASSIVE)
    pinion = kit.gear(9, 0.34, 0.26, c=(0.37, 0))
    kit.prism(dw, [(0.85, pinion), (1.12, pinion)], PASSIVE)
    return dw


def axle():
    """A beam axle along x: its tubes, the round pumpkin with its neck forward, wheel hexes."""
    dw = kit.Drawing("Axle")
    kit.prism(dw, [(-2.1, hexagon(0.55)), (-1.85, hexagon(0.55))], PASSIVE, axis="x")
    kit.cylinder(dw, "x", (0, 0, 0), 0.26, -1.85, -0.5, ACTIVE)
    kit.cylinder(dw, "x", (0, 0, 0), 0.72, -0.5, 0.45, ACTIVE)
    kit.cylinder(dw, "x", (0, 0, 0), 0.26, 0.45, 1.85, ACTIVE)
    kit.prism(dw, [(1.85, hexagon(0.55)), (2.1, hexagon(0.55))], PASSIVE, axis="x")
    kit.cylinder(dw, "y", (0, 0, 0), 0.34, 0.5, 1.15, ACTIVE)
    return dw


def edit():
    """Edit part: a jaw coupling already made, standing up, all of it in grey, and SolidCraft's
    edit pencil over it, as OmiGears' Edit gear draws its gear."""
    dw = kit.Drawing("Edit part")
    kit.cylinder(dw, "z", (0, 0, 0), 0.85, 0.0, 0.55, PASSIVE)
    spider = kit.gear(6, 0.85, 0.45, tip=0.5, root=0.5)
    kit.prism(dw, [(0.55, spider), (0.8, spider)], PASSIVE)
    kit.cylinder(dw, "z", (0, 0, 0), 0.85, 0.8, 1.35, PASSIVE)
    dw.face([[kit.Arc("z", (0, 0, 1.35), 0.3, 0, 2 * math.pi)]], PASSIVE[2])
    kit.pencil(dw, (-0.15, 0.95), 1.95, 0.5, 45)
    return dw


ICONS = {"shaft": shaft, "ujoint": ujoint, "coupling": coupling, "bearing": bearing, "adaptor": adaptor, "differential": differential, "gearbox": gearbox, "axle": axle, "drive": drive, "edit": edit}


def main() -> None:
    OUT.mkdir(exist_ok=True)
    for name, make in ICONS.items():
        (OUT / f"{name}.svg").write_text(make().svg(), encoding="utf-8")
    print(f"wrote {len(ICONS)} icons to {OUT}")


if __name__ == "__main__":
    main()
