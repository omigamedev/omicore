#!/usr/bin/env python3
"""Draws OmiChassis' icons (icons/*.svg) in SolidCraft's toolbar style, with OmiGears' icon kit
(plugins/omigears/tools/make_icons.py), so the Omi plugins' icons look alike: one isometric volume,
the printed part the command makes in the blue roles and the balls and servo it goes with in the
grey ones, faces shaded by the way they face, 2.55 ink outlines, in the icon SVG subset (absolute
paths, palette colours only, no text).
usage: python3 tools/make_icons.py"""
import importlib.util
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "icons"
sys.dont_write_bytecode = True


def load(name, path):
    """A module from its file, under a name of its own (OmiChassis' tools have files of the same
    names as OmiGears')."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load("omigears_make_icons", HERE.parents[1] / "omigears" / "tools" / "make_icons.py")
ACTIVE, PASSIVE = kit.ACTIVE, kit.PASSIVE
# The way the projection looks: a sphere's outline is the circle square to it.
EYE = (1 / math.sqrt(3),) * 3
E1 = (1 / math.sqrt(2), -1 / math.sqrt(2), 0.0)
E2 = (1 / math.sqrt(6), 1 / math.sqrt(6), -2 / math.sqrt(6))


def sphere(dw, c, r, roles, shine=True):
    """A ball: its outline filled with the top's shade, a lit spot up and to the left."""
    ring = [tuple(c[i] + r * (math.cos(t) * E1[i] + math.sin(t) * E2[i]) for i in range(3)) for t in (2 * math.pi * k / 48 for k in range(48))]
    dw.face([ring], roles[1])
    if shine:
        # Up and to the left on the screen: against E2 and against E1.
        s = (-0.38 * r, -0.42 * r)
        centre = tuple(c[i] + s[0] * E1[i] + s[1] * E2[i] for i in range(3))
        spot = [tuple(centre[i] + 0.34 * r * (math.cos(t) * E1[i] + math.sin(t) * E2[i]) for i in range(3)) for t in (2 * math.pi * k / 32 for k in range(32))]
        dw.face([spot], roles[0], stroke=False)


def box(dw, x0, y0, z0, x1, y1, z1, roles):
    rect = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    kit.prism(dw, [(z0, rect), (z1, rect)], roles)


def stadium(a, b, r, n=12):
    """The outline round two points (u, v) at radius r."""
    (ax, ay), (bx, by) = a, b
    phi = math.atan2(by - ay, bx - ax)
    half = [kit.polar(r, phi - math.pi / 2 + math.pi * i / n, b) for i in range(n + 1)]
    return half + [kit.polar(r, phi + math.pi / 2 + math.pi * i / n, a) for i in range(n + 1)]


# ---- the icons -----------------------------------------------------------------------------------

def balljoint():
    """A rod end: its shank going back, its cup, and the ball sitting in it."""
    dw = kit.Drawing("Ball joint")
    box(dw, -1.75, -0.3, 0, -0.35, 0.3, 0.5, ACTIVE)
    kit.cylinder(dw, "z", (0, 0, 0), 0.72, 0, 0.62, ACTIVE)
    dw.face([[kit.Arc("z", (0, 0, 0.62), 0.5, 0, 2 * math.pi)]], ACTIVE[2])
    sphere(dw, (0, 0, 0.78), 0.52, PASSIVE)
    return dw


def arm():
    """A lower wishbone lying flat: its hinge boss along the inner edge, its cup at the outer end
    with the knuckle's ball in it."""
    dw = kit.Drawing("Suspension arm")
    kit.cylinder(dw, "x", (-1.25, -1.05, 0.3), 0.3, 0, 2.5, ACTIVE)
    plate = [(-1.1, -0.85), (1.1, -0.85), (0.4, 1.05), (-0.4, 1.05)]
    kit.prism(dw, [(0, plate), (0.26, plate)], ACTIVE, bore=(0.2, (0.0, 0.0)))
    kit.cylinder(dw, "z", (0, 1.15, 0), 0.5, 0, 0.46, ACTIVE)
    sphere(dw, (0, 1.15, 0.62), 0.36, PASSIVE)
    return dw


def knuckle():
    """A steering knuckle standing as in the car: the upright with its ball studs above and below,
    the stub axle towards you and the steering arm going back."""
    dw = kit.Drawing("Steering knuckle")
    sphere(dw, (0, 0.2, -1.32), 0.36, PASSIVE)
    upright = stadium((-0.85, 0.0), (0.85, 0.0), 0.5)
    # Along y: the frame takes (u, v) = (z, x).
    kit.prism(dw, [(0, upright), (0.42, upright)], ACTIVE, axis="y")
    box(dw, -1.45, 0.0, -0.32, -0.2, 0.42, 0.0, ACTIVE)
    sphere(dw, (-1.25, 0.21, 0.24), 0.26, PASSIVE, shine=False)
    kit.cylinder(dw, "y", (0, 0, 0), 0.26, 0.42, 1.45, ACTIVE)
    sphere(dw, (0, 0.2, 1.32), 0.36, PASSIVE)
    return dw


def steering():
    """A servo, the servo saver on its output, and the bellcrank's arm across it with a ball at
    each end."""
    dw = kit.Drawing("Steering linkage")
    box(dw, -1.0, -0.5, 0, 1.0, 0.5, 1.0, PASSIVE)
    kit.cylinder(dw, "z", (-0.45, 0, 0), 0.5, 1.0, 1.22, ACTIVE)
    bar = stadium((-0.45, -1.45), (-0.45, 1.45), 0.22)
    kit.prism(dw, [(1.22, bar), (1.42, bar)], ACTIVE)
    for y in (-1.45, 1.45):
        sphere(dw, (-0.45, y, 1.62), 0.26, PASSIVE, shine=y > 0)
    dw.face([[kit.Arc("z", (-0.45, 0, 1.42), 0.12, 0, 2 * math.pi)]], ACTIVE[2])
    return dw


def corners():
    """The Corners group: a wheel, and the arm that holds it reaching in to its hub on a ball."""
    dw = kit.Drawing("Corners")
    kit.cylinder(dw, "y", (0, 0, 0), 1.05, -0.7, 0.0, PASSIVE)
    kit.cylinder(dw, "y", (0, 0, 0), 0.42, 0.0, 0.12, PASSIVE)
    plate = [(-0.75, 1.75), (0.75, 1.75), (0.3, 0.45), (-0.3, 0.45)]
    kit.prism(dw, [(-0.62, plate), (-0.4, plate)], ACTIVE)
    sphere(dw, (0, 0.42, -0.2), 0.3, ACTIVE)
    return dw


def holes(dw, centres, z, r, roles):
    """Holes on a top face at height z: dark ellipses, as the gear icons draw a bore."""
    for x, y in centres:
        dw.face([[kit.Arc("z", (x, y, z), r, 0, 2 * math.pi)]], roles[2])


def shock():
    """A coil-over standing up: the shaft and its lower eye, the spring's coils round the body, the
    collar over them and the cap's eye on top."""
    dw = kit.Drawing("Shock absorber")
    # Lying along y, its upper end far: the cap's eye, the body and its collar, then the shaft,
    # the spring's three coils round it and the lower end, coming towards you.
    kit.cylinder(dw, "z", (0, -2.2, -0.2), 0.3, 0, 0.4, ACTIVE)
    dw.face([[kit.Arc("z", (0, -2.2, 0.2), 0.12, 0, 2 * math.pi)]], ACTIVE[2])
    kit.cylinder(dw, "y", (0, 0, 0), 0.42, -1.9, 0.2, ACTIVE)
    kit.cylinder(dw, "y", (0, 0, 0), 0.66, -0.6, -0.42, ACTIVE)
    kit.cylinder(dw, "y", (0, 0, 0), 0.13, 0.2, 1.7, PASSIVE)
    for k in range(3):
        kit.cylinder(dw, "y", (0, 0, 0), 0.6, -0.1 + 0.55 * k, 0.05 + 0.55 * k, ACTIVE, cap=False)
    kit.cylinder(dw, "y", (0, 0, 0), 0.66, 1.55, 1.7, ACTIVE)
    kit.cylinder(dw, "y", (0, 0, 0), 0.3, 1.7, 2.2, ACTIVE)
    return dw


def block():
    """A grid beam lying flat with its holes, and a pin standing in one of them."""
    dw = kit.Drawing("Grid block")
    beam = stadium((-1.6, 0.0), (1.6, 0.0), 0.42)
    kit.prism(dw, [(0, beam), (0.5, beam)], ACTIVE)
    holes(dw, [(-1.6, 0.0), (-0.8, 0.0), (0.0, 0.0), (0.8, 0.0)], 0.5, 0.2, ACTIVE)
    kit.cylinder(dw, "z", (1.6, 0.0, 0.5), 0.2, 0, 0.7, PASSIVE)
    return dw


def bracket():
    """An L bracket: a leg on the bed and a leg standing, each with a row of holes, and a 45°
    gusset between them."""
    dw = kit.Drawing("Bracket")
    leg = [(-1.5, -1.2), (1.5, -1.2), (1.5, 0.0), (-1.5, 0.0)]
    kit.prism(dw, [(0, leg), (0.3, leg)], ACTIVE)
    holes(dw, [(-0.9, -0.6), (0.0, -0.6), (0.9, -0.6)], 0.3, 0.18, ACTIVE)
    box(dw, -1.5, 0.0, 0.0, 1.5, 0.3, 1.5, ACTIVE)
    for x in (-0.9, 0.0, 0.9):
        dw.face([[kit.Arc("y", (x, 0.3, 0.95), 0.18, 0, 2 * math.pi)]], ACTIVE[2])
    # The gusset in the corner, on the lying leg and against the standing one.
    web = [(0.0, 0.3), (0.0, 1.25), (-0.95, 0.3)]
    kit.prism(dw, [(1.35, web), (1.5, web)], ACTIVE, axis="x")
    return dw


def frame():
    """The Frame group: a plate of the grid's holes and a beam across it."""
    dw = kit.Drawing("Frame")
    plate = [(-1.7, -1.2), (1.7, -1.2), (1.7, 1.2), (-1.7, 1.2)]
    kit.prism(dw, [(0, plate), (0.22, plate)], PASSIVE)
    holes(dw, [(x, y) for x in (-1.2, -0.4, 0.4, 1.2) for y in (-0.7, 0.7)], 0.22, 0.17, PASSIVE)
    beam = stadium((0.0, -1.5), (0.0, 1.5), 0.36)
    kit.prism(dw, [(0.22, beam), (0.62, beam)], ACTIVE)
    holes(dw, [(0.0, -1.5), (0.0, -0.75), (0.0, 0.0), (0.0, 0.75), (0.0, 1.5)], 0.62, 0.17, ACTIVE)
    return dw


def edit():
    """Edit part: a suspension arm already made, all of it in grey, and SolidCraft's edit pencil
    over it, as OmiGears' Edit gear draws its gear."""
    dw = kit.Drawing("Edit part")
    kit.cylinder(dw, "x", (-1.25, -1.05, 0.3), 0.3, 0, 2.5, PASSIVE)
    plate = [(-1.1, -0.85), (1.1, -0.85), (0.4, 1.05), (-0.4, 1.05)]
    kit.prism(dw, [(0, plate), (0.26, plate)], PASSIVE, bore=(0.2, (0.0, 0.0)))
    kit.cylinder(dw, "z", (0, 1.15, 0), 0.5, 0, 0.46, PASSIVE)
    sphere(dw, (0, 1.15, 0.62), 0.36, PASSIVE)
    kit.pencil(dw, (-0.15, 0.95), 1.95, 0.5, 45)
    return dw


ICONS = {"balljoint": balljoint, "arm": arm, "knuckle": knuckle, "shock": shock, "steering": steering, "block": block, "bracket": bracket, "corners": corners, "frame": frame, "edit": edit}


def main() -> None:
    OUT.mkdir(exist_ok=True)
    for name, make in ICONS.items():
        (OUT / f"{name}.svg").write_text(make().svg(), encoding="utf-8")
    print(f"wrote {len(ICONS)} icons to {OUT}")


if __name__ == "__main__":
    main()
