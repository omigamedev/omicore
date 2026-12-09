#!/usr/bin/env python3
"""Draws the pictures OmiChassis' forms show beside the options of a choice (pictures/*.png, named by
the options' `x-solidcraft-image`), in the style of OmiGears' (plugins/omigears/tools/
make_pictures.py, whose card, lines and 3-D scenes it uses): technical drawings on a light card,
512 x 384, the option's subject in blue, what is around it in grey. The parts are 3-D scenes in the
icons' projection; the steering geometry is drawn in plan view, the car's front up.
Each picture is written as SVG to target/pictures/omichassis/ and turned into PNG by Inkscape (on
the PATH, or named by INKSCAPE).
usage: python3 tools/make_pictures.py [name ...]"""
import importlib.util
import math
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OUT = HERE.parent / "pictures"
WORK = ROOT / "target" / "pictures" / "omichassis"
sys.dont_write_bytecode = True


def load(name, path):
    """A module from its file, under a name of its own (OmiGears' tools have the same file names)."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


pics = load("omigears_make_pictures", ROOT / "plugins" / "omigears" / "tools" / "make_pictures.py")
kit = pics.icons
W, H = pics.W, pics.H
CARD, INK, DIM = pics.CARD, pics.INK, pics.DIM
GREY, BLUE = pics.GREY, pics.BLUE
LINE, THIN = pics.LINE, pics.THIN
poly, circle, text, card = pics.poly, pics.circle, pics.text, pics.card
TAU = 2 * math.pi
E1 = (1 / math.sqrt(2), -1 / math.sqrt(2), 0.0)
E2 = (1 / math.sqrt(6), 1 / math.sqrt(6), -2 / math.sqrt(6))


# ---- solids --------------------------------------------------------------------------------------

def ring_of(r, n=36, c=(0.0, 0.0), phase=0.0):
    return [kit.polar(r, phase + TAU * i / n, c) for i in range(n)]


def sphere(s, c, r, roles):
    """A ball: its outline in the middle shade and a lit spot up and to the left."""
    dw = s.body()
    dw.face([[tuple(c[i] + r * (math.cos(t) * E1[i] + math.sin(t) * E2[i]) for i in range(3)) for t in (TAU * k / 60 for k in range(60))]], roles[1])
    spot = tuple(c[i] - 0.38 * r * E1[i] - 0.42 * r * E2[i] for i in range(3))
    dw.face([[tuple(spot[i] + 0.34 * r * (math.cos(t) * E1[i] + math.sin(t) * E2[i]) for i in range(3)) for t in (TAU * k / 32 for k in range(32))]], roles[0], stroke=False)


def box(s, x0, y0, z0, x1, y1, z1, roles):
    rect = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    kit.prism(s.body(), [(z0, rect), (z1, rect)], roles)


def cyl(s, axis, origin, r, w0, w1, roles, hole=0.0):
    dw = s.body()
    kit.cylinder(dw, axis, origin, r, w0, w1, roles)
    if hole:
        dw.face([[kit.Arc(axis, kit.to3d(axis, origin, 0, 0, w1), hole, 0, TAU)]], roles[2])


def cone(s, c, r0, r1, h, roles):
    """A frustum standing on z = c[2]: r0 at its foot, r1 at its top."""
    kit.prism(s.body(), [(c[2], ring_of(r0, 36, c[:2])), (c[2] + h, ring_of(r1, 36, c[:2]))], roles)


def stadium(a, b, r, n=12):
    (ax, ay), (bx, by) = a, b
    phi = math.atan2(by - ay, bx - ax)
    return [kit.polar(r, phi - math.pi / 2 + math.pi * i / n, b) for i in range(n + 1)] + [kit.polar(r, phi + math.pi / 2 + math.pi * i / n, a) for i in range(n + 1)]


def slab(s, outline, z0, z1, roles, axis="z", origin=(0, 0, 0), bore=None):
    kit.prism(s.body(), [(z0, outline), (z1, outline)], roles, axis=axis, origin=origin, bore=bore)


def stud(s, at, roles, ball_roles=None, r=0.42):
    """A ball stud standing at `at`: its flange, its 45° cone and its ball."""
    x, y, z = at
    cyl(s, "z", (x, y, z), 0.62 * r / 0.42, 0, 0.16, roles)
    cone(s, (x, y, z + 0.16), 0.55 * r / 0.42, 0.22 * r / 0.42, 0.3 * r / 0.42, roles)
    sphere(s, (x, y, z + 0.16 + 0.3 * r / 0.42 + 0.8 * r), r, ball_roles or roles)


def cup(s, at, roles, r=0.62, h=0.6, ball=None, slots=0):
    """A cup standing at `at`, open on top, and the ball in it."""
    x, y, z = at
    dw = s.body()
    kit.cylinder(dw, "z", at, r, 0, h, roles)
    dw.face([[kit.Arc("z", (x, y, z + h), 0.7 * r, 0, TAU)]], roles[2])
    for k in range(slots):
        a = math.radians(-20) + k * TAU / slots
        if math.cos(a) + math.sin(a) > -0.2:
            dw.line([(x + r * math.cos(a), y + r * math.sin(a), z + h), (x + r * math.cos(a), y + r * math.sin(a), z + 0.45 * h)])
    if ball:
        sphere(s, (x, y, z + h + 0.05), 0.68 * r, ball)


def label(s, at, words, size=30, dy=0.0):
    s.mark([at], lambda to: [text((to(at)[0], to(at)[1] + dy), words, size=size)])


def scenes(pictures, box=(40, 34, W - 40, H - 34)):
    return pics.scenes(pictures, box)


# ---- ball joints ---------------------------------------------------------------------------------

def rod_end(s, at, roles, ball=None, back=True, screwed=False, slots=4, length=1.5):
    """A rod end: its shank along −x (+x with back False) from the cup at `at`."""
    x, y, z = at
    if back:
        box(s, x - length, y - 0.28, z, x - 0.4, y + 0.28, z + 0.46, roles)
    cup(s, at, roles, ball=None if screwed else ball, slots=0 if screwed else slots)
    if screwed:
        cyl(s, "z", (x, y, z + 0.6), 0.62, 0, 0.18, BLUE, hole=0.42)
        if ball:
            sphere(s, (x, y, z + 0.66), 0.42, ball)
    if not back:
        box(s, x + 0.4, y - 0.28, z, x + length, y + 0.28, z + 0.46, roles)


def kind_scene(kind):
    s = pics.Scene()
    if kind == "stud":
        stud(s, (0, 0, 0), BLUE)
    elif kind == "rod_end":
        rod_end(s, (0, 0, 0), BLUE, ball=GREY)
    else:
        box(s, -1.6, -0.25, 0, 1.6, 0.25, 0.42, BLUE)
        cup(s, (-1.9, 0, 0), BLUE, ball=GREY, slots=4)
        cup(s, (1.9, 0, 0), BLUE, ball=GREY, slots=4)
    return s


def ball_scene(bought):
    s = pics.Scene()
    if bought:
        # A steel pivot ball on its threaded shank, in a part.
        box(s, -1.0, -0.8, -0.5, 1.0, 0.8, 0.0, GREY)
        cyl(s, "z", (0, 0, 0), 0.2, 0, 0.55, GREY)
        cyl(s, "z", (0, 0, 0.0), 0.42, 0.0, 0.14, GREY)
        sphere(s, (0, 0, 0.75), 0.45, GREY)
        label(s, (0, 0, 1.45), "steel", dy=-6)
    else:
        box(s, -1.0, -0.8, -0.5, 1.0, 0.8, 0.0, GREY)
        stud(s, (0, 0, 0), BLUE)
        label(s, (0, 0, 1.55), "printed", dy=-6)
    return s


def cup_scene(screwed):
    s = pics.Scene()
    rod_end(s, (0, 0, 0), BLUE, ball=GREY, screwed=screwed)
    if screwed:
        for a in (0.6, 0.6 + math.pi):
            cyl(s, "z", (0.5 * math.cos(a), 0.5 * math.sin(a), 0.78), 0.08, 0, 0.12, GREY)
    return s


def rod_scene(rod):
    s = pics.Scene()
    if rod == "printed":
        box(s, -1.6, -0.25, 0, 1.6, 0.25, 0.42, BLUE)
        cup(s, (-1.9, 0, 0), BLUE, ball=GREY, slots=4)
        cup(s, (1.9, 0, 0), BLUE, ball=GREY, slots=4)
        return s
    rod_end(s, (-2.3, 0, 0), BLUE, ball=GREY, back=False, length=1.2)
    if rod == "threaded":
        cyl(s, "x", (-1.1, 0, 0.23), 0.13, 0, 2.2, GREY)
    else:
        cyl(s, "x", (-1.1, 0, 0.23), 0.13, 0, 0.35, GREY)
        hexagon = [kit.polar(0.27, math.pi / 6 + k * math.pi / 3) for k in range(6)]
        slab(s, [(v, u) for u, v in hexagon], -0.75, 0.75, GREY, axis="x", origin=(0, 0, 0.23))
        cyl(s, "x", (0.75, 0, 0.23), 0.13, 0, 0.35, GREY)
    rod_end_front(s, (2.3, 0, 0))
    return s


def rod_end_front(s, at):
    """The second rod end, its shank towards −x."""
    x, y, z = at
    box(s, x - 1.2, y - 0.28, z, x - 0.4, y + 0.28, z + 0.46, BLUE)
    cup(s, at, BLUE, ball=GREY, slots=4)


# ---- arms ----------------------------------------------------------------------------------------

def a_arm(s, roles, outer="cup", upper=False, bearings=False, pin=None):
    """A wishbone lying flat: its hinge boss along x at y = −1.1, its outer end at y = 1.3."""
    z = 0.0
    boss_r = 0.32
    cyl(s, "x", (-1.35, -1.1, boss_r), boss_r, 0, 2.7, roles, hole=0.14 if not pin else 0)
    if bearings:
        cyl(s, "x", (1.35, -1.1, boss_r), 0.3, 0, 0.12, GREY, hole=0.14)
    if pin:
        pin(s)
    plate = [(-1.15, -0.95), (1.15, -0.95), (0.42, 1.2), (-0.42, 1.2)]
    slab(s, plate, z, 0.28, roles, bore=(0.22, (0.0, -0.1)))
    if outer == "cup":
        if upper:
            # Turned over: its cup opens down onto the ball below it.
            cyl(s, "z", (0, 1.35, -0.3), 0.55, 0, 0.58, roles)
            sphere(s, (0, 1.35, -0.55), 0.38, GREY)
        else:
            cup(s, (0, 1.35, 0), roles, r=0.55, h=0.5, ball=GREY, slots=4)
    else:
        for x in (-0.42, 0.42):
            slab(s, [(x - 0.13, 1.0), (x + 0.13, 1.0), (x + 0.13, 1.6), (x - 0.13, 1.6)], 0, 0.6, roles)
        cyl(s, "x", (-0.75, 1.42, 0.38), 0.11, 0, 1.5, GREY)


def arm_scene(kind):
    s = pics.Scene()
    if kind == "trailing":
        # On its side: a bar from the pivot across the car to the axle's boss at the far end.
        bar = stadium((0.0, 0.0), (2.6, 0.0), 0.38)
        slab(s, [(v, u) for u, v in bar], -0.25, 0.25, BLUE, axis="y", origin=(0, 0, 0))
        cyl(s, "y", (0, 0, 0), 0.4, -0.45, 0.45, BLUE, hole=0.15)
        cyl(s, "y", (2.6, 0, 0), 0.5, -0.45, 0.45, BLUE, hole=0.2)
        cyl(s, "y", (2.6, 0, 0), 0.2, 0.45, 1.3, GREY)
        return s
    a_arm(s, BLUE, upper=kind == "upper")
    return s


def outer_scene(outer):
    s = pics.Scene()
    a_arm(s, BLUE, outer=outer)
    return s


def pin_scene(pin):
    def draw(s):
        if pin == "printed":
            cyl(s, "x", (-1.6, -1.1, 0.32), 0.12, 0, 3.2, BLUE)
            cyl(s, "x", (-1.6, -1.1, 0.32), 0.2, 0, 0.12, BLUE)
            # A thin pin's printed C-clip in its groove against the ear.
            cyl(s, "x", (1.37, -1.1, 0.32), 0.22, 0, 0.07, BLUE, hole=0.1)
        elif pin == "steel":
            cyl(s, "x", (-1.6, -1.1, 0.32), 0.12, 0, 3.2, GREY)
            for x in (-1.5, 1.45):
                cyl(s, "x", (x, -1.1, 0.32), 0.2, 0, 0.05, GREY)
        else:
            hexagon = [kit.polar(0.24, k * math.pi / 3) for k in range(6)]
            cyl(s, "x", (-1.75, -1.1, 0.32), 0.24, 0, 0.3, GREY, hole=0.1)
            cyl(s, "x", (-1.45, -1.1, 0.32), 0.12, 0, 3.0, GREY)
            slab(s, [(v, u) for u, v in hexagon], 1.4, 1.62, GREY, axis="x", origin=(0, -1.1, 0.32))

    s = pics.Scene()
    cyl(s, "x", (-1.35, -1.1, 0.32), 0.32, 0, 2.7, BLUE)
    draw(s)
    plate = [(-1.15, -0.95), (1.15, -0.95), (0.42, 1.2), (-0.42, 1.2)]
    slab(s, plate, 0, 0.28, BLUE, bore=(0.22, (0.0, -0.1)))
    return s


def bushing_scene(bearing):
    s = pics.Scene()
    cyl(s, "x", (-1.0, 0, 0), 0.55, 0, 2.0, BLUE, hole=0.32 if bearing else 0.2)
    if bearing:
        cyl(s, "x", (1.0, 0, 0), 0.5, 0, 0.1, GREY, hole=0.18)
        cyl(s, "x", (1.1, 0, 0), 0.4, 0, 0.18, GREY, hole=0.18)
    cyl(s, "x", (1.0, 0, 0), 0.12, 0.0, 1.2, GREY)
    label(s, (0, 0, 0.95), "flanged bearings" if bearing else "the arm's own bore", size=28)
    return s


# ---- knuckles ------------------------------------------------------------------------------------

def upright(s, roles, arm=True, front=True, axle="stub", pivots="balls"):
    """A knuckle standing as in the car, its outboard face towards +y: the upright along z, the
    axle along +y, the steering arm going back (−x)."""
    if pivots == "balls":
        stud(s, (0, 0.21, -1.6), GREY, r=0.34)
    body = stadium((-0.95, 0.0), (0.95, 0.0), 0.55)
    slab(s, body, -0.42, 0.42, roles, axis="y", origin=(0, 0, 0), bore=None)
    if arm:
        x = -1.55 if front else 1.55
        slab(s, [(x, -0.22), (0, -0.22), (0, 0.22), (x, 0.22)], 0.05, 0.4, roles)
        sphere(s, (x, 0, 0.62), 0.24, GREY)
    if axle == "stub":
        cyl(s, "y", (0, 0, 0), 0.26, 0.42, 1.6, BLUE)
    elif axle == "steel":
        cyl(s, "y", (0, 0, 0), 0.24, 0.42, 1.7, GREY)
    else:
        cyl(s, "y", (0, 0, 0), 0.46, 0.42, 0.52, GREY, hole=0.2)
        cyl(s, "y", (0, 0, 0), 0.2, 0.52, 1.7, GREY)
    if pivots == "balls":
        stud(s, (0, 0.0, 1.5), GREY, r=0.34)


def knuckle_scene(front):
    s = pics.Scene()
    upright(s, BLUE, arm=front)
    if not front:
        stud(s, (-1.0, 0.0, 0.42), GREY, r=0.26)
    return s


def pivot_scene(pivots):
    s = pics.Scene()
    if pivots == "kingpin":
        # The C-hub behind the knuckle: its spine and its jaws over the knuckle's ends, the pin down
        # through them.
        slab(s, [(-1.8, -0.3), (1.8, -0.3), (1.8, 0.3), (-1.8, 0.3)], -1.2, -0.75, GREY, axis="y")
        upright(s, BLUE, pivots="pin")
        for z in (1.25, -1.75):
            slab(s, [(-0.55, -1.15), (0.55, -1.15), (0.55, 0.45), (-0.55, 0.45)], z, z + 0.5, GREY)
        cyl(s, "z", (0, 0, -1.75), 0.12, 0, 3.6, GREY)
    elif pivots == "balls":
        upright(s, BLUE, pivots="balls")
    else:
        cyl(s, "x", (-1.2, -0.2, -1.25), 0.32, 0, 2.4, BLUE, hole=0.13)
        upright(s, BLUE, arm=False, pivots="pin")
        stud(s, (0, 0.0, 1.5), GREY, r=0.34)
    return s


def axle_scene(axle):
    s = pics.Scene()
    upright(s, BLUE, axle=axle, pivots="none")
    return s


# ---- plan views ----------------------------------------------------------------------------------

def plan(body, title):
    return card(body, title)


def wheel_plan(to, c, steer, w=0.5, d=1.5):
    """A wheel seen from above at `c`, steered by `steer` radians (left positive)."""
    cs, sn = math.cos(steer), math.sin(steer)
    pts = [(c[0] + x * cs - y * sn, c[1] + x * sn + y * cs) for x, y in [(-w / 2, -d / 2), (w / 2, -d / 2), (w / 2, d / 2), (-w / 2, d / 2)]]
    return poly(to(pts), fill=GREY[1])


def steer_picture(behind, title):
    """The left front corner from above, the car's front up: the wheel, its kingpin, the arm and
    the tie rod, behind or in front of the axle."""
    to = pics.plane_map((300, 192), 76)
    body = [poly(to([(-2.6, 0.0), (2.4, 0.0)]), stroke=GREY[2], width=THIN, closed=False, extra=' stroke-dasharray="10 8"')]
    body.append(wheel_plan(to, (1.75, 0.0), 0.0, 0.62, 2.3))
    k = (1.2, 0.0)
    y = -0.9 if behind else 0.9
    x = k[0] - 0.55 if behind else k[0] + 0.35
    body.append(poly(to([k, (x, y)]), stroke=BLUE[2], width=14, closed=False))
    body.append(circle(to([k])[0], 13, fill=BLUE[1]))
    body.append(circle(to([(x, y)])[0], 12, fill=GREY[1]))
    body.append(poly(to([(x, y), (-2.4, y)]), stroke=GREY[2], width=9, closed=False))
    body.append(text(to([(-1.4, y + 0.28)])[0], "tie rod", size=30, fill=INK))
    # The car's front, up.
    body += pics.arrow(to([(-2.75, -1.2), (-2.75, 1.5)]))
    body.append(text(to([(-2.75, 1.62)])[0], "front", size=28))
    return plan(body, title)


def linkage_picture(rack, title):
    """The front axle's linkage from above, the car's front up."""
    to = pics.plane_map((256, 200), 56)
    body = []
    for side in (-1, 1):
        body.append(wheel_plan(to, (side * 3.9, 0.6), 0.0, 0.55, 2.0))
        k = (side * 3.4, 0.6)
        arm = (side * 2.85, -0.45)
        body.append(poly(to([k, arm]), stroke=GREY[2], width=11, closed=False))
        body.append(circle(to([k])[0], 9, fill=GREY[1]))
        inner = (side * 1.35, -0.45)
        body.append(poly(to([arm, inner]), stroke=GREY[2], width=8, closed=False))
        body.append(circle(to([arm])[0], 8, fill=GREY[0]))
    if rack:
        body.append(poly(to([(-1.6, -0.75), (1.6, -0.75), (1.6, -0.15), (-1.6, -0.15)]), fill=BLUE[1]))
        for i in range(9):
            x = -1.1 + 0.275 * i
            body.append(poly(to([(x, -0.15), (x, 0.05)]), stroke=BLUE[2], width=5, closed=False))
        body.append(circle(to([(0, 0.85)])[0], 0.8 * 56, fill=BLUE[0]))
        body.append(circle(to([(0, 0.85)])[0], 8, fill=BLUE[2]))
        for side in (-1, 1):
            body.append(circle(to([(side * 1.35, -0.45)])[0], 8, fill=GREY[0]))
        body.append(text((256, 360), "rack and pinion", size=30))
    else:
        for side in (-1, 1):
            p = (side * 1.35, -1.5)
            body.append(poly(to([p, (side * 1.35, -0.45)]), stroke=BLUE[2], width=12, closed=False))
            body.append(poly(to([p, (side * 1.35, -2.55)]), stroke=BLUE[2], width=12, closed=False))
            body.append(circle(to([p])[0], 14 if side > 0 else 9, fill=BLUE[1]))
            body.append(circle(to([(side * 1.35, -0.45)])[0], 8, fill=GREY[0]))
            body.append(circle(to([(side * 1.35, -2.55)])[0], 8, fill=GREY[0]))
        body.append(poly(to([(-1.35, -2.55), (1.35, -2.55)]), stroke=GREY[2], width=8, closed=False))
        at = to([(1.35, -1.5)])[0]
        body.append(text((at[0] + 70, at[1] + 10), "saver", size=26))
        body.append(text((256, 52), "bellcranks and drag link", size=30))
    return plan(body, title)


# ---- shocks --------------------------------------------------------------------------------------

def down(c):
    """Points of a 2-D drawing in pixels, y down, centred on `c`."""
    return lambda pts: [(c[0] + x, c[1] + y) for x, y in pts]


def shock_section(damper, title):
    """A shock cut along its axis, standing: the body's walls and floor, the cap, the piston on its
    shaft, and what damps it."""
    to = down((256, 200))
    body = []
    bore, wall, top, bottom = 62, 16, -118, 104
    oil = "#cfe6f7"
    if damper == "oil":
        body.append(poly(to([(-bore, top + 30), (bore, top + 30), (bore, bottom - 14), (-bore, bottom - 14)]), fill=oil, stroke=None))
    # The walls, the floor round the shaft's hole, and the cap over the top.
    for x in (-bore - wall, bore):
        body.append(poly(to([(x, bottom), (x + wall, bottom), (x + wall, top + 18), (x, top + 18)]), fill=GREY[1]))
    for x0, x1 in ((-bore - wall, -12), (12, bore + wall)):
        body.append(poly(to([(x0, bottom), (x1, bottom), (x1, bottom - 16), (x0, bottom - 16)]), fill=GREY[1]))
    vent = damper != "air"
    cap = [(-bore - wall - 6, top + 18), (bore + wall + 6, top + 18), (bore + wall + 6, top), (-bore - wall - 6, top)]
    body.append(poly(to(cap), fill=BLUE[0]))
    if vent:
        body.append(poly(to([(30, top - 2), (38, top - 2), (38, top + 20), (30, top + 20)]), fill=CARD, stroke=None))
    # The shaft and the piston.
    body.append(poly(to([(-10, -6), (10, -6), (10, bottom + 46), (-10, bottom + 46)]), fill=GREY[0]))
    piston = [(-bore + 3, -24), (bore - 3, -24), (bore - 3, 0), (-bore + 3, 0)]
    body.append(poly(to(piston), fill=BLUE[1]))
    if damper == "oil":
        for x in (-34, 34):
            body.append(poly(to([(x - 5, -26), (x + 5, -26), (x + 5, 2), (x - 5, 2)]), fill=oil, stroke=None))
        # The bladder sagging under the cap, and the shaft's O-ring.
        body.append(poly(to([(-bore, top + 30), (-30, top + 46), (30, top + 46), (bore, top + 30)]), stroke=INK, width=LINE, closed=False, extra=' fill="none"'))
        body.append(text(to([(0, 74)])[0], "oil", size=34))
        body.append(text(to([(0, top + 76)])[0], "bladder", size=28))
    if damper in ("friction", "air"):
        for x in (-bore + 4, bore - 4):
            body.append(circle(to([(x, -12)])[0], 9, fill=GREY[2]))
        body.append(text(to([(bore + wall + 70, -2)])[0], "O-ring", size=30))
    if damper in ("oil", "air"):
        for x in (-14, 14):
            body.append(circle(to([(x, bottom - 8)])[0], 6, fill=GREY[2]))
        body.append(text(to([(bore + wall + 64, bottom - 2)])[0], "seal", size=30))
    if damper == "air":
        body.append(text(to([(0, top + 76)])[0], "air", size=34))
    if damper == "none":
        for x in (-36, 36):
            body.append(poly(to([(x - 10, -26), (x + 10, -26), (x + 10, 2), (x - 10, 2)]), fill=CARD, stroke=None))
        body.append(text(to([(0, 74)])[0], "no damping", size=30))
    if vent:
        body.append(text(to([(bore + wall + 62, top + 12)])[0], "vent", size=30))
    return card(body, title)


def end_scene(kind):
    """A shock's end: the cap's eye across it, or a cup with a ball in it."""
    s = pics.Scene()
    cyl(s, "z", (0, 0, -1.6), 0.62, 0, 1.4, GREY)
    if kind == "eye":
        cyl(s, "z", (0, 0, -0.2), 0.42, 0, 0.3, BLUE)
        cyl(s, "x", (-0.35, 0, 0.55), 0.48, 0, 0.7, BLUE, hole=0.22)
        cyl(s, "x", (-0.9, 0, 0.55), 0.16, 0, 1.8, GREY)
    else:
        cup(s, (0, 0, -0.2), BLUE, r=0.6, h=0.62, ball=GREY, slots=4)
    return s


def coil(body, to, x, w, n, pitch, y0, section):
    """A coil spring in half-section, its axis vertical at x: the wire's sections cut on the left,
    the near half of each coil drawn across on the right."""
    r = 70
    for k in range(n + 1):
        y = y0 - k * pitch
        a, b = (x - r, y), (x + r, y - pitch / 2)
        if k < n:
            body.append(poly(to([a, b]), stroke=BLUE[2], width=w * 0.8, closed=False))
        if section == "diamond":
            body.append(poly(to([(x - r - w, y), (x - r, y - w), (x - r + w, y), (x - r, y + w)]), fill=BLUE[1]))
            body.append(poly(to([(x + r - w, y - pitch / 2), (x + r, y - pitch / 2 - w), (x + r + w, y - pitch / 2), (x + r, y - pitch / 2 + w)]), fill=BLUE[1]))
        else:
            body.append(circle(to([(x - r, y)])[0], w * 0.8, fill=GREY[1]))
            body.append(circle(to([(x + r, y - pitch / 2)])[0], w * 0.8, fill=GREY[1]))


def spring_picture(kind, title):
    to = down((256, 196))
    body = [poly(to([(-150, 150), (150, 150)]), stroke=GREY[2], width=THIN, closed=False)]
    coil(body, to, 0, 16 if kind == "printed" else 9, 4, 52, 124, "diamond" if kind == "printed" else "round")
    body.append(text(to([(0, -150)])[0], "45° undersides" if kind == "printed" else "steel wire", size=32))
    return card(body, title)


def spring_print_picture(kind, title):
    """The spring and the body as they print: side by side, or the spring round the body."""
    to = down((256, 200))
    bed = 132
    body = [poly(to([(-230, bed), (230, bed)]), stroke=GREY[2], width=THIN, closed=False)]
    bx = 0 if kind == "in_place" else -130
    body.append(poly(to([(bx - 34, bed), (bx + 34, bed), (bx + 34, bed - 160), (bx - 34, bed - 160)]), fill=GREY[1]))
    sx = 0 if kind == "in_place" else 100
    small = []
    coil(small, to, sx, 12, 4, 44, bed - 14, "diamond")
    body += small
    if kind == "in_place":
        body.append(text(to([(-120, bed - 168)])[0], "gap", size=30))
        body += pics.arrow(to([(-110, bed - 160), (-38, bed - 120)]))
    return card(body, title)


def shaft_scene(kind):
    s = pics.Scene()
    if kind == "printed":
        d = [(0.3 * math.cos(t), 0.3 * math.sin(t)) for t in (math.radians(-44.4) + i * math.radians(268.8) / 24 for i in range(25))]
        slab(s, [(v + 0.21, u) for u, v in d], -1.8, 1.8, BLUE, axis="x", origin=(0, 0, 0))
    else:
        cyl(s, "x", (-1.8, 0, 0.3), 0.28, 0, 3.6, GREY)
    cyl(s, "x", (1.3, 0, 0.3), 0.85, 0, 0.32, BLUE, hole=0.3)
    return s


# ---- blocks --------------------------------------------------------------------------------------

def holes_on(s, centres, z, r=0.2, roles=BLUE):
    """Holes on a flat top at height z, as dark ellipses."""
    dw = s.body()
    for x, y in centres:
        dw.face([[kit.Arc("z", (x, y, z), r, 0, TAU)]], roles[2])


def flat_arm(s, a, b, t=0.36, w=0.42, roles=BLUE):
    """A flat arm of the grid between hole centres a and b, its holes every unit along it."""
    slab(s, stadium(a, b, w), 0, t, roles)
    n = round(math.dist(a, b))
    holes_on(s, [(a[0] + (b[0] - a[0]) * k / max(n, 1), a[1] + (b[1] - a[1]) * k / max(n, 1)) for k in range(n + 1)], t, roles=roles)


def block_scene(kind):
    s = pics.Scene()
    if kind == "beam":
        flat_arm(s, (-2.5, 0), (2.5, 0))
    elif kind == "bent":
        flat_arm(s, (-2.0, 0), (0, 0))
        a = math.radians(45)
        flat_arm(s, (0, 0), (3 * math.cos(a), 3 * math.sin(a)))
    elif kind == "corner":
        flat_arm(s, (0, 0), (3, 0))
        flat_arm(s, (0, 0), (0, 2))
    elif kind == "tee":
        flat_arm(s, (-2, 0), (2, 0))
        flat_arm(s, (0, 0), (0, -2))
    elif kind == "plate":
        slab(s, [(-2.4, -1.4), (2.4, -1.4), (2.4, 1.4), (-2.4, 1.4)], 0, 0.18, BLUE)
        holes_on(s, [(x, y) for x in (-2, -1, 0, 1, 2) for y in (-1, 0, 1)], 0.18)
    elif kind == "cube":
        box(s, -0.6, -0.6, 0, 0.6, 0.6, 1.2, BLUE)
        holes_on(s, [(0, 0)], 1.2, r=0.26)
        dw = s.body()
        dw.face([[kit.Arc("x", (0.6, 0, 0.6), 0.26, 0, TAU)]], BLUE[2])
        dw.face([[kit.Arc("y", (0, 0.6, 0.6), 0.26, 0, TAU)]], BLUE[2])
    elif kind == "pin":
        flat_arm(s, (-1.5, 0), (1.5, 0), roles=GREY)
        cyl(s, "z", (0, 0, 0.36), 0.2, 0, 0.9, BLUE)
    elif kind == "axle":
        flat_arm(s, (-1.5, 0), (1.5, 0), roles=GREY)
        cross = [kit.polar(0.24 if k % 3 in (1, 2) else 0.09, math.radians(45 + 90 * (k // 3)) + (math.radians(-20) if k % 3 == 1 else math.radians(20) if k % 3 == 2 else 0)) for k in range(12)]
        slab(s, cross, 0.36, 1.5, BLUE)
    else:
        flat_arm(s, (-1.5, 0), (1.5, 0), roles=GREY)
        cyl(s, "z", (0, 0, 0.36), 0.36, 0, 0.3, BLUE, hole=0.2)
    return s


def grid_pin_scene(kind):
    """A pin lying on its flat, as it prints: plain, with slotted beaded ends, or half an axle."""
    s = pics.Scene()
    d = [(0.26 * math.cos(t), 0.26 * math.sin(t)) for t in (math.radians(-44.4) + i * math.radians(268.8) / 24 for i in range(25))]
    lie = [(v + 0.18, u) for u, v in d]
    if kind == "axle_pin":
        slab(s, lie, -1.6, 0.0, BLUE, axis="x")
        cross = [(0.18 + 0.26 * math.sin(a), 0.26 * math.cos(a)) for a in (math.radians(45 + 90 * k) for k in range(4))]
        arms = []
        for k in range(4):
            a = math.radians(45 + 90 * k)
            for da, rr in ((-0.32, 0.1), (-0.12, 0.27), (0.12, 0.27), (0.32, 0.1)):
                arms.append((0.18 + rr * math.sin(a + da), rr * math.cos(a + da)))
        slab(s, arms, 0.0, 1.6, BLUE, axis="x")
        _ = cross
    else:
        slab(s, lie, -1.6, 1.6, BLUE, axis="x")
        if kind == "snap":
            bead = [(v + 0.18, u) for u, v in [(0.32 * math.cos(t), 0.32 * math.sin(t)) for t in (math.radians(-34) + i * math.radians(248) / 24 for i in range(25))]]
            for x0 in (-1.6, 1.42):
                slab(s, bead, x0, x0 + 0.18, BLUE, axis="x")
            # The slots splitting the ends, seen on top.
            dw = s.body()
            for x0, x1 in ((-1.6, -0.95), (0.95, 1.6)):
                dw.face([[(x0, -0.05, 0.445), (x1, -0.05, 0.445), (x1, 0.05, 0.445), (x0, 0.05, 0.445)]], GREY[2], stroke=False)
    return s


def section_scene(kind):
    s = pics.Scene()
    if kind == "hex":
        hexagon = [kit.polar(0.3, k * math.pi / 3) for k in range(6)]
        slab(s, [(v + 0.26, u) for u, v in hexagon], -1.6, 1.6, BLUE, axis="x")
    else:
        arms = []
        for k in range(4):
            a = math.radians(45 + 90 * k)
            for da, rr in ((-0.32, 0.1), (-0.12, 0.3), (0.12, 0.3), (0.32, 0.1)):
                arms.append((0.22 + rr * math.sin(a + da), rr * math.cos(a + da)))
        slab(s, arms, -1.6, 1.6, BLUE, axis="x")
    return s


# ---- brackets ------------------------------------------------------------------------------------

def rounded(corners, r, n=8):
    """A convex polygon's outline grown by r: its corners' arcs joined by its sides' offsets."""
    corners = kit.ccw(list(corners))
    out = []
    for i, c in enumerate(corners):
        a, b = corners[i - 1], corners[(i + 1) % len(corners)]
        t0 = math.atan2(c[1] - a[1], c[0] - a[0]) - math.pi / 2
        t1 = math.atan2(b[1] - c[1], b[0] - c[0]) - math.pi / 2
        while t1 < t0:
            t1 += TAU
        out += [kit.polar(r, t0 + (t1 - t0) * k / n, c) for k in range(n + 1)]
    return out


def teardrop_on(s, x, y, z, r, roles=BLUE):
    """A teardrop hole on a face square to Y at y, pointing up, as it prints."""
    pts = [(x + r * math.cos(t), y, z + r * math.sin(t)) for t in (math.radians(135) + i * math.radians(270) / 24 for i in range(25))]
    pts.append((x, y, z + math.sqrt(2) * r))
    s.body().face([pts], roles[2])


def holes_across(s, centres, x, r=0.16, roles=BLUE):
    """Round holes on a face square to X at x, at (y, z) centres."""
    dw = s.body()
    for y, z in centres:
        dw.face([[kit.Arc("x", (x, y, z), r, 0, TAU)]], roles[2])


def gusset_web(s, x0, x1, t, g, roles=BLUE):
    """A 45° web in an L's inside corner, from x0 to x1: its legs g along +y on the lying leg's top
    (z = t) and up the standing leg's face (y = 0)."""
    slab(s, [(0, t), (g, t), (0, t + g)], x0, x1, roles, axis="x")


def l_bracket(s, width, lying, standing, t, lying_holes, standing_holes, gussets=True, r=0.22):
    """An L lying on its leg along +y from the standing leg at y in [-t, 0]."""
    w = width / 2
    box(s, -w, -t, 0, w, 0, standing, BLUE)
    for x, z in standing_holes:
        teardrop_on(s, x, 0, z, r)
    box(s, -w, -t, 0, w, lying, t, BLUE)
    holes_on(s, lying_holes, t, r=r)
    if gussets:
        g = 0.8 * min(lying, standing - t)
        gusset_web(s, -w, -w + t, t, g)
        gusset_web(s, w - t, w, t, g)


def bracket_scene(kind):
    s = pics.Scene()
    if kind == "angle":
        l_bracket(s, 1.6, 3.1, 3.4, 0.3, [(0, 0.6 + k) for k in range(3)], [(0, 0.85 + k) for k in range(3)])
    elif kind == "tower":
        l_bracket(s, 3.6, 1.1, 5.0, 0.42, [(x, 0.55) for x in (-1, 0, 1)], [(x, 4.5 - k) for x in (-1, 0, 1) for k in range(3)], r=0.13)
    elif kind == "channel":
        box(s, -1.5, -0.7, 0, 1.5, -0.4, 1.2, BLUE)
        box(s, -1.5, -0.7, 0, 1.5, 0.7, 0.3, BLUE)
        holes_on(s, [(-1, 0), (0, 0), (1, 0)], 0.3)
        box(s, -1.5, 0.4, 0, 1.5, 0.7, 1.2, BLUE)
        for x in (-1, 0, 1):
            teardrop_on(s, x, 0.7, 0.75, 0.22)
    elif kind == "gusset":
        slab(s, rounded([(0, 0), (2, 0), (0, 2)], 0.5), 0, 0.3, BLUE)
        holes_on(s, [(0, 0), (1, 0), (2, 0), (0, 1), (0, 2), (1, 1)], 0.3, r=0.25)
    elif kind == "clamp":
        slab(s, stadium((-0.5, -1.25), (0.5, -1.25), 0.5), 0, 0.3, BLUE)
        holes_on(s, [(-0.5, -1.25), (0.5, -1.25)], 0.3, r=0.25)
        cyl(s, "z", (0, 0, 0), 0.68, 0, 1.0, BLUE, hole=0.42)
        box(s, -0.48, 0.2, 0, 0.48, 1.18, 1.0, BLUE)
        dw = s.body()
        dw.face([[(-0.08, 0.36, 1.0), (0.08, 0.36, 1.0), (0.08, 1.18, 1.0), (-0.08, 1.18, 1.0)]], BLUE[2], stroke=False)
        dw.face([[(0.08, 1.18, 0.0), (0.08, 1.18, 1.0), (-0.08, 1.18, 1.0), (-0.08, 1.18, 0.0)]], BLUE[2], stroke=False)
        hexagon = [(0.78 + 0.3 * math.cos(a), 0.5 + 0.3 * math.sin(a)) for a in (k * math.pi / 3 for k in range(6))]
        dw.face([[(0.48, y, z) for y, z in hexagon]], BLUE[2])
    elif kind == "post":
        slab(s, stadium((-1, 0), (1, 0), 0.5), 0, 0.3, BLUE)
        holes_on(s, [(-1, 0), (1, 0)], 0.3, r=0.25)
        cone(s, (0, 0, 0.3), 0.5, 0.3, 0.2, BLUE)
        cyl(s, "z", (0, 0, 0.5), 0.3, 0, 3.5, BLUE)
        dw = s.body()
        for z in (3.6, 3.1, 2.6, 2.1):
            dw.face([[kit.Arc("y", (0, 0.3, z), 0.11, 0, TAU)]], BLUE[2])
    elif kind == "servo":
        box(s, -2.75, -2.0, 0, 2.75, 2.0, 0.3, BLUE)
        holes_on(s, [(x, y) for x in (-2, -1, 0, 1, 2) for y in (-1.5, 1.5)], 0.3, r=0.25)
        box(s, -2.75, -1.0, 0.3, -2.05, 1.0, 2.95, BLUE)
        box(s, -2.0, -1.0, 0.3, 2.0, 1.0, 3.9, GREY)
        box(s, -2.72, -1.0, 2.95, 2.72, 1.0, 3.2, GREY)
        cyl(s, "z", (-0.98, 0, 3.9), 0.45, 0, 0.5, GREY)
        box(s, 2.05, -1.0, 0.3, 2.75, 1.0, 2.95, BLUE)
    elif kind == "steering":
        slab(s, stadium((-1, 0), (1, 0), 0.55), 0, 0.3, BLUE)
        holes_on(s, [(-1, 0), (1, 0)], 0.3, r=0.25)
        cyl(s, "z", (0, 0, 0.3), 0.45, 0, 0.8, BLUE, hole=0.13)
    else:
        slab(s, stadium((-1.5, 0), (1.5, 0), 1.0), 0, 0.6, BLUE)
        holes_on(s, [(-0.5, 0), (0.5, 0)], 0.6, r=0.25)
    return s


# ---- all of them ---------------------------------------------------------------------------------

def pictures():
    out = {}
    out.update(scenes({f"kind-{k.replace('_', '-')}": (kind_scene(k), t) for k, t in [("stud", "A ball stud"), ("rod_end", "A rod end and its ball"), ("link", "A link of two cups")]}))
    out.update(scenes({"ball-printed": (ball_scene(False), "A printed ball stud"), "ball-bought": (ball_scene(True), "A bought steel pivot ball")}))
    out.update(scenes({"cup-snap": (cup_scene(False), "A snap lip split into fingers"), "cup-screwed": (cup_scene(True), "A ring screwed over the ball")}))
    out.update(scenes({f"rod-{r}": (rod_scene(r), t) for r, t in [("printed", "A printed link"), ("threaded", "Rod ends on a threaded rod"), ("turnbuckle", "Rod ends on a turnbuckle")]}))
    out.update(scenes({f"arm-{k}": (arm_scene(k), t) for k, t in [("lower", "A lower A-arm"), ("upper", "An upper A-arm, its cup opening down"), ("trailing", "A trailing arm and its axle")]}))
    out.update(scenes({"outer-cup": (outer_scene("cup"), "A ball cup at the outer end"), "outer-pin": (outer_scene("pin"), "A pin clevis at the outer end")}))
    out.update(scenes({f"pin-{p}": (pin_scene(p), t) for p, t in [("printed", "A printed hinge pin"), ("steel", "A steel hinge pin and its clips"), ("screw", "A screw as the hinge pin")]}))
    out.update(scenes({"bushing-printed": (bushing_scene(False), "The arm turning in its own bore"), "bushing-bearing": (bushing_scene(True), "Flanged bearings in the bore")}))
    out.update(scenes({"knuckle-front": (knuckle_scene(True), "A steering knuckle"), "knuckle-rear": (knuckle_scene(False), "A rear hub carrier")}))
    out.update(scenes({f"pivot-{p}": (pivot_scene(p), t) for p, t in [("kingpin", "A kingpin in a C-hub"), ("balls", "Ball studs top and bottom"), ("pin", "A hinge pin and a camber stud")]}))
    out.update(scenes({f"axle-{a}": (axle_scene(a), t) for a, t in [("stub", "A printed stub axle"), ("steel", "A steel stub axle"), ("bearings", "Bearings for a driven axle")]}))
    out["steer-behind"] = steer_picture(True, "The tie rod behind the axle")
    out["steer-front"] = steer_picture(False, "The tie rod in front of the axle")
    out["link-bellcrank"] = linkage_picture(False, "Bellcranks and a drag link")
    out["link-rack"] = linkage_picture(True, "A rack and pinion")
    for damper, title in [("friction", "An O-ring's friction"), ("oil", "Oil through the piston"), ("air", "Sealed air"), ("none", "The spring only")]:
        out[f"damper-{damper}"] = shock_section(damper, title)
    out.update(scenes({"end-eye": (end_scene("eye"), "An eye for an M3 screw"), "end-cup": (end_scene("cup"), "A ball cup over a ball stud")}))
    out["spring-printed"] = spring_picture("printed", "A printed spring of diamond wire")
    out["spring-bought"] = spring_picture("bought", "A bought steel spring")
    out["spring-own"] = spring_print_picture("own", "The spring printed on its own")
    out["spring-in-place"] = spring_print_picture("in_place", "The spring printed round the body")
    out.update(scenes({"shaft-printed": (shaft_scene("printed"), "A printed shaft on its flat"), "shaft-steel": (shaft_scene("steel"), "A steel rod")}))
    kinds = [("beam", "A beam"), ("bent", "A bent beam"), ("corner", "A corner"), ("tee", "A tee"), ("plate", "A plate"), ("cube", "A cube connector"),
             ("pin", "A pin in a beam"), ("axle", "An axle in a beam"), ("spacer", "A spacer on a beam")]
    out.update(scenes({f"block-{k}": (block_scene(k), t) for k, t in kinds}))
    out.update(scenes({"pin-friction": (grid_pin_scene("friction"), "A friction pin"), "pin-snap": (grid_pin_scene("snap"), "A snap pin, its ends slotted"), "pin-axle": (grid_pin_scene("axle_pin"), "An axle-pin")}))
    out.update(scenes({"axle-cross": (section_scene("cross"), "A cross axle"), "axle-hex": (section_scene("hex"), "A hex axle")}))
    brackets = [("angle", "An angle bracket and its gussets"), ("channel", "A U channel"), ("gusset", "A gusset plate"), ("clamp", "A tube clamp, split and screwed"), ("post", "A body post"),
                ("tower", "A shock tower"), ("servo", "A servo mount and its servo"), ("steering", "The steering's bellcrank post"), ("bumper", "A TPU bumper")]
    # Each fitted to its card: the kinds differ too much in size to share a scale.
    for k, t in brackets:
        out.update(scenes({f"bracket-{k}": (bracket_scene(k), t)}))
    return out


def main(names) -> None:
    exe = pics.inkscape()
    if not exe:
        raise SystemExit("make_pictures.py needs Inkscape: put it on the PATH or name it with INKSCAPE")
    WORK.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(exist_ok=True)
    made = {k: v for k, v in pictures().items() if not names or k in names}
    for name, svg in made.items():
        src = WORK / f"{name}.svg"
        src.write_text(svg, encoding="utf-8")
        subprocess.run([exe, str(src), "--export-type=png", f"--export-filename={OUT / f'{name}.png'}", f"--export-width={W}"], check=True, capture_output=True)
    print(f"wrote {len(made)} picture{'' if len(made) == 1 else 's'} to {OUT}")


if __name__ == "__main__":
    main(sys.argv[1:])
