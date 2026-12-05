#!/usr/bin/env python3
"""Draws the pictures OmiDrive's forms show beside the options of a choice (pictures/*.png, named by
the options' `x-solidcraft-image`), in the style of OmiGears' and OmiWheels' (whose card, lines and
3-D scenes it uses, from plugins/omigears/tools/make_pictures.py): drawings on a light card, 512 x
384, the option's subject in blue, what is around it in grey, TPU in green.

The shaft profiles are sections as they print, lying on their flat; everything else is a 3-D scene
in the icons' projection. Each picture is written as SVG to target/pictures/omidrive/ and turned
into PNG by Inkscape (on the PATH, or named by INKSCAPE). The bore pictures are omicore's.
usage: python3 tools/make_pictures.py [name ...]"""
import importlib.util
import math
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OUT = HERE.parent / "pictures"
WORK = ROOT / "target" / "pictures" / "omidrive"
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
INK, DIM = pics.INK, pics.DIM
GREY, BLUE = pics.GREY, pics.BLUE
TPU = ("#d6ead0", "#9cc48d", "#6f9e5f")
STEEL = ("#e9edf1", "#aeb8c2", "#7d8893")
LINE, THIN = pics.LINE, pics.THIN
poly, text, card, dimension = pics.poly, pics.text, pics.card, pics.dimension
TAU = 2 * math.pi


def circ(r, n=64, c=(0.0, 0.0), phase=0.0):
    return [kit.polar(r, phase + TAU * i / n, c) for i in range(n)]


def hexagon(af, turn=math.pi / 6):
    return [kit.polar(af / math.sqrt(3), turn + k * math.pi / 3) for k in range(6)]


def square(s):
    h = s / 2
    return [(h, -h), (h, h), (-h, h), (-h, -h)]


# ---- shaft profiles: sections lying on their flat -----------------------------------------------------

def profile_outline(key, r):
    """A profile's section about the origin, y up, lying on a flat where its round leans 45°."""
    bed = -r * math.sin(math.radians(45))
    def round_between(top=None):
        a0 = math.atan2(bed, math.sqrt(r * r - bed * bed))
        if top is None:
            return pics.arc_pts((0, 0), r, a0, math.pi - a0, 64)
        at = math.asin(min(top / r, 0.999))
        return pics.arc_pts((0, 0), r, a0, at, 24) + pics.arc_pts((0, 0), r, math.pi - at, math.pi - a0, 24)
    if key == "round":
        return round_between()
    if key == "d":
        return round_between(0.6 * r)
    if key == "double_d":
        a = math.asin(0.7)
        return pics.arc_pts((0, 0), r, -a, a, 24) + pics.arc_pts((0, 0), r, math.pi - a, math.pi + a, 24)
    if key == "hex":
        return [kit.polar(r / math.cos(math.pi / 6), k * math.pi / 3) for k in range(6)]
    if key == "square":
        return square(2 * r)
    if key == "keyed":
        half, t = r / 4, r / 6
        a0 = math.atan2(bed, math.sqrt(r * r - bed * bed))
        ak = math.acos(half / r)
        return pics.arc_pts((0, 0), r, a0, ak, 24) + [(half, r + t), (-half, r + t)] + pics.arc_pts((0, 0), r, math.pi - ak, math.pi - a0, 24)
    # A spline: seven teeth, a wide one on top, cut flat at 0.9 of its radius.
    pts = []
    for k in range(7):
        a = math.pi / 2 + TAU * k / 7
        w = 0.26 if k == 0 else 0.16
        pts += [kit.polar(0.78 * r, a - 0.45), kit.polar(r, a - w), kit.polar(r, a + w), kit.polar(0.78 * r, a + 0.45)]
    return [(x, max(y, -0.9 * r)) for x, y in sorted(pts, key=lambda p: math.atan2(p[1], p[0]))]


def profile_picture(key, title):
    c, r = (256, 196), 96
    to = pics.plane_map(c, 1.0)
    outline = profile_outline(key, r)
    low = min(y for _, y in outline)
    body = [poly(to([(-210, low), (210, low)]), stroke=GREY[2], width=THIN, closed=False)]
    body.append(poly(to(outline), fill=BLUE[1]))
    across = r if key not in ("hex", "square") else r
    body += dimension(to([(-across, 8)])[0], to([(across, 8)])[0])
    body.append(text(to([(0, 30)])[0], "size", size=36))
    body.append(text(to([(150, low - 34)])[0], "bed", size=30, fill=GREY[2]))
    return card(body, title)


# ---- 3-D helpers ---------------------------------------------------------------------------------

def rod(dw, axis, origin, r, w0, w1, roles):
    kit.cylinder(dw, axis, origin, r, w0, w1, roles)


def hex_rod(s, x0, x1, af, roles, axis="x"):
    kit.prism(s.body(), [(x0, hexagon(af)), (x1, hexagon(af))], roles, axis=axis)


def ears(s, x0, x1, r, gap, thick, roles, along="z"):
    """A yoke's two ears from x0 to x1 along x, either side of the cross, across `along`."""
    for sign in (-1, 1):
        lo, hi = sign * gap, sign * (gap + thick)
        a, b = min(lo, hi), max(lo, hi)
        plate = [(-0.62 * r, a), (0.62 * r, a), (0.62 * r, b), (-0.62 * r, b)]
        if along == "y":
            plate = [(v, u) for u, v in plate]
        kit.prism(s.body(), [(x0, plate), (x1, plate)], roles, axis="x")


def ujoint_scene(double=False, pin_roles=GREY):
    s = pics.Scene()
    rod(s.body(), "x", (0, 0, 0), 0.5, -1.9, -0.75, BLUE)
    ears(s, -0.75, 0.35, 0.5, 0.3, 0.24, BLUE, along="z")
    rod(s.body(), "z", (0, 0, 0), 0.13, -0.62, 0.62, pin_roles)
    rod(s.body(), "y", (0, 0, 0), 0.13, -0.62, 0.62, pin_roles)
    ears(s, -0.35, 0.75 + (0.9 if double else 0), 0.5, 0.3, 0.24, BLUE, along="y")
    if double:
        rod(s.body(), "z", (1.3, 0, 0), 0.13, -0.62, 0.62, pin_roles)
        rod(s.body(), "y", (1.3, 0, 0), 0.13, -0.62, 0.62, pin_roles)
        ears(s, 0.95, 2.05, 0.5, 0.3, 0.24, BLUE, along="z")
        rod(s.body(), "x", (0, 0, 0), 0.5, 2.05, 3.1, BLUE)
    else:
        rod(s.body(), "x", (0, 0, 0), 0.5, 0.75, 1.9, BLUE)
    return s


def pins_scene(kind):
    """An ear and the pin through it into the cross: printed, filament, steel."""
    s = pics.Scene()
    roles = {"in_place": BLUE, "filament": TPU, "steel": STEEL}[kind]
    kit.prism(s.body(), [(0.0, [(-0.7, -0.5), (0.7, -0.5), (0.7, 0.5), (-0.7, 0.5)]), (0.9, [(-0.7, -0.5), (0.7, -0.5), (0.7, 0.5), (-0.7, 0.5)])], GREY, axis="z")
    kit.prism(s.body(), [(1.1, [(-0.7, -0.5), (0.7, -0.5), (0.7, 0.5), (-0.7, 0.5)]), (1.4, [(-0.7, -0.5), (0.7, -0.5), (0.7, 0.5), (-0.7, 0.5)])], BLUE if kind == "in_place" else GREY, axis="z")
    rod(s.body(), "z", (0, 0, 0), 0.22 if kind != "filament" else 0.16, 0.3, 1.75, roles)
    return s


def hub_scene(fix):
    s = pics.Scene()
    rod(s.body(), "z", (0, 0, 0), 0.9, 0.0, 1.1, BLUE)
    top = s.body()
    top.face([[kit.Arc("z", (0, 0, 1.1), 0.36, 0, TAU)]], BLUE[2])
    rod(s.body(), "z", (0, 0, 0), 0.32, 1.1, 2.0, GREY)
    if fix == "set_screw":
        rod(s.body(), "y", (0, -0.6, 0.55), 0.14, -0.7, 0.0, STEEL)
    elif fix == "cross_pin":
        rod(s.body(), "x", (0, 0, 0.55), 0.1, -1.15, 1.15, STEEL)
    return s


def shaft_kind_scene(kind):
    s = pics.Scene()
    if kind == "plain":
        hex_rod(s, -2.0, 2.0, 0.8, BLUE)
    elif kind == "stepped":
        rod(s.body(), "x", (0, 0, 0), 0.3, -2.2, -1.2, BLUE)
        hex_rod(s, -1.2, 0.9, 0.8, BLUE)
        rod(s.body(), "x", (0, 0, 0), 0.38, 0.9, 1.7, BLUE)
        rod(s.body(), "x", (0, 0, 0), 0.26, 1.7, 2.4, BLUE)
    else:
        hex_rod(s, -2.2, 0.2, 1.1, GREY)
        hex_rod(s, 0.2, 2.4, 0.62, BLUE)
    return s


def end_scene(kind):
    s = pics.Scene()
    if kind == "chamfer":
        rod(s.body(), "x", (0, 0, 0), 0.5, -1.4, 0.7, BLUE)
        rod(s.body(), "x", (0, 0, 0), 0.4, 0.7, 0.8, BLUE)
    elif kind == "groove":
        # A steel shaft, the groove near its end, and the clip's edge standing out of it.
        rod(s.body(), "x", (0, 0, 0), 0.5, -1.4, 0.3, STEEL)
        rod(s.body(), "x", (0, 0, 0), 0.66, 0.3, 0.42, BLUE)
        rod(s.body(), "x", (0, 0, 0), 0.5, 0.42, 0.8, STEEL)
    else:
        rod(s.body(), "x", (0, 0, 0), 0.5, -1.4, 0.8, BLUE)
        if kind == "cross_hole":
            hole = s.body()
            hole.face([[kit.Arc("z", (0.45, 0, 0.5), 0.16, 0, TAU)]], INK)
            rod(s.body(), "z", (0.45, 0, 0), 0.14, 0.5, 1.2, STEEL)
    return s


# ---- couplings -----------------------------------------------------------------------------------

def sector(r0, r1, mid, width, n=10):
    a, b = mid - width / 2, mid + width / 2
    return [kit.polar(r1, a + (b - a) * i / n) for i in range(n + 1)] + [kit.polar(r0, b - (b - a) * i / n) for i in range(n + 1)]


def coupling_scene(kind):
    s = pics.Scene()
    if kind in ("rigid", "clamp"):
        rod(s.body(), "z", (0, 0, 0), 0.9, 0.0, 2.0, BLUE)
        top = s.body()
        top.face([[kit.Arc("z", (0, 0, 2.0), 0.36, 0, TAU)]], BLUE[2])
        if kind == "clamp":
            top.face([[(0.36, -0.05, 2.0), (0.9, -0.05, 2.0), (0.9, 0.05, 2.0), (0.36, 0.05, 2.0)]], INK)
            rod(s.body(), "y", (0.62, -0.95, 0.5), 0.16, 0.0, 0.2, STEEL)
            rod(s.body(), "y", (0.62, -0.95, 1.5), 0.16, 0.0, 0.2, STEEL)
        else:
            rod(s.body(), "y", (0, -0.95, 0.5), 0.12, 0.0, 0.2, STEEL)
            rod(s.body(), "y", (0, -0.95, 1.5), 0.12, 0.0, 0.2, STEEL)
        return s
    if kind in ("jaw", "dog"):
        rod(s.body(), "z", (0, 0, 0), 0.9, 0.0, 0.8, BLUE)
        jaw = 0.6 * math.pi / 3 if kind == "jaw" else math.pi / 3 - 0.06
        kit.prism(s.body(), [(0.8, sector(0.42, 0.9, 0, jaw)), (1.35, sector(0.42, 0.9, 0, jaw))], BLUE)
        kit.prism(s.body(), [(0.8, sector(0.42, 0.9, TAU / 3, jaw)), (1.35, sector(0.42, 0.9, TAU / 3, jaw))], BLUE)
        if kind == "jaw":
            arm = math.pi / 3 - jaw
            for k in range(6):
                kit.prism(s.body(), [(0.8, sector(0.42, 0.86, math.pi / 6 + k * math.pi / 3, arm)), (1.3, sector(0.42, 0.86, math.pi / 6 + k * math.pi / 3, arm))], TPU)
        kit.prism(s.body(), [(1.5, sector(0.42, 0.9, math.pi / 3, jaw)), (2.0, sector(0.42, 0.9, math.pi / 3, jaw))], GREY)
        rod(s.body(), "z", (0, 0, 0), 0.9, 2.0, 2.6, GREY)
        return s
    if kind == "oldham":
        rod(s.body(), "z", (0, 0, 0), 0.9, 0.0, 0.7, BLUE)
        kit.prism(s.body(), [(0.7, [(-0.85, -0.2), (0.85, -0.2), (0.85, 0.2), (-0.85, 0.2)]), (0.95, [(-0.85, -0.2), (0.85, -0.2), (0.85, 0.2), (-0.85, 0.2)])], BLUE)
        rod(s.body(), "z", (0, 0, 0), 0.9, 1.2, 1.65, GREY)
        rod(s.body(), "z", (0, 0, 0), 0.9, 1.9, 2.6, GREY)
        return s
    # A dogbone or a CVD: a cup, the bone and its ball's pin.
    rod(s.body(), "z", (0, 0, 0), 0.75, 0.0, 1.3, GREY)
    cup = s.body()
    cup.face([[kit.Arc("z", (0, 0, 1.3), 0.55, 0, TAU)]], GREY[2])
    if kind == "dogbone":
        cup.face([[(-0.08, -0.75, 1.3), (0.08, -0.75, 1.3), (0.08, -0.55, 1.3), (-0.08, -0.55, 1.3)]], INK)
    rod(s.body(), "z", (0, 0, 0), 0.22, 1.3, 3.2, BLUE)
    rod(s.body(), "y", (0, -0.7, 1.05), 0.1, 0.0, 1.4, STEEL)
    return s


# ---- bearings and housings ---------------------------------------------------------------------------

def bearing_scene(kind, housing="none"):
    s = pics.Scene()
    if housing == "pillow":
        kit.prism(s.body(), [(0.0, [(-1.9, -0.6), (1.9, -0.6), (1.9, 0.6), (-1.9, 0.6)]), (0.35, [(-1.9, -0.6), (1.9, -0.6), (1.9, 0.6), (-1.9, 0.6)])], BLUE)
        rod(s.body(), "y", (0, -0.6, 1.15), 0.95, 0.0, 1.2, BLUE)
        face = s.body()
        face.face([[kit.Arc("y", (0, 0.6, 1.15), 0.62, 0, TAU)]], GREY[1])
        face.face([[kit.Arc("y", (0, 0.6, 1.15), 0.28, 0, TAU)]], GREY[2])
        for x in (-1.45, 1.45):
            face.face([[kit.Arc("z", (x, 0, 0.35), 0.22, 0, TAU)]], INK)
        return s
    if housing == "flange":
        kit.cylinder(s.body(), "z", (0, 0, 0), 1.9, 0.0, 0.3, BLUE)
        kit.cylinder(s.body(), "z", (0, 0, 0), 1.05, 0.3, 0.9, BLUE)
        top = s.body()
        top.face([[kit.Arc("z", (0, 0, 0.9), 0.75, 0, TAU)]], GREY[1])
        top.face([[kit.Arc("z", (0, 0, 0.9), 0.32, 0, TAU)]], GREY[2])
        for k in range(4):
            x, y = kit.polar(1.45, math.pi / 4 + k * math.pi / 2)
            top.face([[kit.Arc("z", (x, y, 0.3), 0.18, 0, TAU)]], INK)
        return s
    if housing == "insert":
        dw = s.body()

        def bearing_in():
            kit.cylinder(dw, "z", (0, 0, 0.05), 0.95, 0.0, 0.62, STEEL, cap=False)

        kit.ring(dw, 1.25, 0.97, 0.7, BLUE, bearing_in)
        return s
    dw = s.body()
    if kind == "bushing":
        kit.ring(dw, 1.0, 0.55, 1.4, BLUE)
        return s
    if kind == "thrust":
        kit.ring(dw, 1.4, 0.6, 0.18, BLUE)
        return s
    if kind == "seat":
        def seat():
            kit.cylinder(dw, "z", (0, 0, 0.05), 0.95, 0.0, 0.55, STEEL, cap=False)
        kit.ring(dw, 1.4, 0.98, 0.6, BLUE, seat)
        return s

    def inside():
        for k in range(9):
            x, y = kit.polar(0.76, 0.3 + TAU * k / 9)
            if kind == "roller":
                kit.cylinder(dw, "z", (x, y, 0.0), 0.15, 0, 0.5, BLUE)
            else:
                kit.cylinder(dw, "z", (x, y, 0.0), 0.14, 0, 0.28, BLUE)
        kit.cylinder(dw, "z", (0, 0, 0), 0.56, 0, 0.5, BLUE, cap=False)
        dw.face([[kit.Arc("z", (0, 0, 0.5), 0.56, 0, TAU)], [kit.Arc("z", (0, 0, 0.5), 0.3, 0, TAU)]], BLUE[0], evenodd=True)

    kit.ring(dw, 1.0, 0.95, 0.5, BLUE, inside)
    return s


# ---- adaptors ------------------------------------------------------------------------------------

def adaptor_scene(kind):
    s = pics.Scene()
    if kind == "sleeve":
        kit.prism(s.body(), [(0.0, hexagon(1.6)), (1.4, hexagon(1.6))], BLUE, bore=0.42)
        rod(s.body(), "z", (0, 0, 0), 0.42, 1.4, 2.4, STEEL)
    elif kind == "bearing":
        kit.cylinder(s.body(), "z", (0, 0, 0), 0.8, 0.0, 0.18, BLUE)
        dw = s.body()
        kit.ring(dw, 1.3, 0.62, 0.6, STEEL, lambda: kit.cylinder(dw, "z", (0, 0, 0.18), 0.6, 0, 0.6, BLUE))
    elif kind == "ball_stud":
        kit.prism(s.body(), [(0.0, [(-1.7, -0.6), (1.7, -0.6), (1.7, 0.6), (-1.7, 0.6)]), (0.3, [(-1.7, -0.6), (1.7, -0.6), (1.7, 0.6), (-1.7, 0.6)])], BLUE)
        top = s.body()
        for x in (-1.25, 1.25):
            top.face([[kit.Arc("z", (x, 0, 0.3), 0.24, 0, TAU)]], INK)
        kit.cylinder(s.body(), "z", (0, 0, 0), 0.5, 0.3, 1.0, BLUE)
        kit.cylinder(s.body(), "z", (0, 0, 0), 0.14, 1.0, 1.4, STEEL)
        kit.cylinder(s.body(), "z", (0, 0, 0), 0.32, 1.4, 1.95, STEEL)
    else:
        kit.cylinder(s.body(), "z", (0, 0, 0), 1.3, 0.0, 0.2, BLUE)
        kit.cylinder(s.body(), "z", (0, 0, 0), 0.85, 0.2, 0.55, BLUE)
        helix = []
        for i in range(160):
            a = TAU * 3.2 * i / 160
            helix.append((1.0 * math.cos(a), -1.0 * math.sin(a), 0.25 + 1.3 * i / 160))
        s.mark(helix, lambda at: [poly([at(p) for p in helix], stroke=GREY[2], width=LINE + 2, closed=False)])
    return s


def hold_scene(kind):
    s = pics.Scene()
    kit.cylinder(s.body(), "z", (0, 0, 0), 1.0, 0.0, 1.4, BLUE)
    top = s.body()
    top.face([[kit.Arc("z", (0, 0, 1.4), 0.4, 0, TAU)]], BLUE[2])
    if kind == "clamp":
        top.face([[(0.4, -0.05, 1.4), (1.0, -0.05, 1.4), (1.0, 0.05, 1.4), (0.4, 0.05, 1.4)]], INK)
    if kind == "set_screw":
        rod(s.body(), "y", (0, -1.05, 0.7), 0.16, 0.0, 0.3, STEEL)
    if kind == "glue":
        s.mark([(0, 0, 2.2)], lambda at: [pics.circle(at((0.0, 0.0, 2.25)), 12, fill="#f2c94c", stroke=INK, width=THIN)])
    rod(s.body(), "z", (0, 0, 0), 0.38, 1.4, 2.2, STEEL)
    return s


# ---- differentials, gearboxes and axles ------------------------------------------------------------

def bevel(dw, axis, origin, r, w0, w1, teeth, roles, flip=False, bore=None):
    """A bevel gear along `axis` from w0 to w1: its back face at w0 (at w1 with `flip`), its teeth
    narrowing to 0.62 of it at the other end."""
    p = kit.gear(teeth, r, r * 0.86)
    small = kit.turned(p, 0, 0.62)
    if flip:
        levels = [(w0, small), (w1 - 0.12 * (w1 - w0), p), (w1, p)]
    else:
        levels = [(w0, p), (w0 + 0.12 * (w1 - w0), p), (w1, small)]
    kit.prism(dw, levels, roles, axis=axis, origin=origin, bore=bore)


def spur(dw, axis, origin, r, w0, w1, teeth, roles, bore=None):
    p = kit.gear(teeth, r, r - 2.3 * r / teeth * 1.0)
    kit.prism(dw, [(w0, p), (w1, p)], roles, axis=axis, origin=origin, bore=bore)


def diff_scene(layout="side", kind="open", outdrive=None):
    """A differential along x: the outdrives, the case (or the gears inside it, opened), the ring
    and its pinion or gear. The option's subject is blue."""
    s = pics.Scene()
    ring_roles = BLUE if outdrive is None and kind == "open" and layout is not None else GREY
    case_roles = BLUE if kind == "spool" else GREY
    rod(s.body(), "x", (0, 0, 0), 0.2, -2.3, -1.0, GREY)
    if layout == "centre":
        rod(s.body(), "x", (0, 0, 0), 0.7, -1.0, -0.12, case_roles)
        spur(s.body(), "x", (0, 0, 0), 1.45, -0.12, 0.12, 30, BLUE if outdrive is None else GREY)
        rod(s.body(), "x", (0, 0, 0), 0.7, 0.12, 1.0, case_roles)
        spur(s.body(), "x", (0, 0, 2.05), 0.6, -0.12, 0.12, 13, GREY)
    elif kind == "open" and outdrive is None and layout is None:
        # Opened: the side gears facing each other, the spiders between them on the cross.
        bevel(s.body(), "x", (0, 0, 0), 0.8, -0.95, -0.35, 16, GREY)
        rod(s.body(), "z", (0, 0, 0), 0.1, -1.0, 1.0, STEEL)
        bevel(s.body(), "z", (0, 0, 0), 0.5, 0.3, 0.75, 10, BLUE, flip=True)
        bevel(s.body(), "y", (0, 0, 0), 0.5, 0.3, 0.75, 10, BLUE, flip=True)
        bevel(s.body(), "x", (0, 0, 0), 0.8, 0.35, 0.95, 16, GREY, flip=True)
    else:
        bevel(s.body(), "x", (0, 0, 0), 1.35, -1.45, -1.0, 30, ring_roles if layout == "side" else GREY)
        rod(s.body(), "x", (0, 0, 0), 0.72, -1.0, 0.9, case_roles)
        bevel(s.body(), "y", (-0.75, 0, 0), 0.5, 0.95, 1.45, 11, ring_roles if layout == "side" else GREY, flip=True)
        rod(s.body(), "y", (-0.75, 0, 0), 0.16, 1.45, 2.3, GREY)
    end = 1.0 if layout != "side" else 0.9
    if outdrive == "cup":
        rod(s.body(), "x", (0, 0, 0), 0.2, end, 1.5, GREY)
        rod(s.body(), "x", (0, 0, 0), 0.55, 1.5, 2.6, BLUE)
        cup = s.body()
        cup.face([[kit.Arc("x", (2.6, 0, 0), 0.4, 0, TAU)]], BLUE[2])
    elif outdrive == "hex":
        rod(s.body(), "x", (0, 0, 0), 0.2, end, 1.6, GREY)
        hex_rod(s, 1.6, 2.5, 0.5, BLUE)
    elif outdrive == "d":
        d = [kit.polar(0.24, a) for a in [i * TAU / 40 for i in range(40)] if math.sin(a) < 0.6] + [(-0.19, 0.144), (0.19, 0.144)]
        rod(s.body(), "x", (0, 0, 0), 0.2, end, 1.4, GREY)
        kit.prism(s.body(), [(1.4, [(v, u) for u, v in kit.ccw(d)]), (2.5, [(v, u) for u, v in kit.ccw(d)])], BLUE, axis="x")
    else:
        rod(s.body(), "x", (0, 0, 0), 0.2, end, 2.3, GREY)
    return s


def slipper_scene(kind):
    """A spur on its shaft, standing: with one or two TPU pads, the plate and the spring over it."""
    s = pics.Scene()
    rod(s.body(), "z", (0, 0, 0), 0.22, -0.9, 0.0, STEEL)
    if kind == "none":
        spur(s.body(), "z", (0, 0, 0), 1.6, 0.0, 0.35, 40, BLUE, bore=0.22)
        rod(s.body(), "z", (0, 0, 0), 0.22, 0.35, 1.6, STEEL)
        return s
    # Drawn apart up the shaft, so every pad shows: the hub's disc, the pads either side of the
    # spur, the pressure plate, the spring.
    rod(s.body(), "z", (0, 0, 0), 1.1, -0.25, 0.0, GREY)
    z = 0.0
    if kind == "dual":
        kit.ring(s.body(), 1.1, 0.45, 0.12, TPU)
        z = 0.12
    spur(s.body(), "z", (0, 0, z + 0.5), 1.6, 0.0, 0.35, 40, BLUE, bore=0.45)
    z += 0.5 + 0.35 + 0.22
    kit.cylinder(s.body(), "z", (0, 0, z), 1.1, 0.0, 0.12, TPU)
    z += 0.12 + 0.22
    rod(s.body(), "z", (0, 0, z), 0.8, 0.0, 0.18, GREY)
    z += 0.18
    helix = []
    for i in range(200):
        a = TAU * 3.0 * i / 200
        helix.append((0.55 * math.cos(a), -0.55 * math.sin(a), z + 0.05 + 0.9 * i / 200))
    s.mark(helix, lambda at: [poly([at(p) for p in helix], stroke=STEEL[2], width=LINE + 4, closed=False)])
    rod(s.body(), "z", (0, 0, 0), 0.22, z, z + 1.2, STEEL)
    return s


def stadium(r, half, c=(0.0, 0.0), n=16):
    """Two half circles of radius r, their centres `half` either side of c along u."""
    pts = [kit.polar(r, math.pi / 2 + math.pi * k / n, (c[0] - half, c[1])) for k in range(n + 1)]
    pts += [kit.polar(r, -math.pi / 2 + math.pi * k / n, (c[0] + half, c[1])) for k in range(n + 1)]
    return pts


def gearbox_scene(housing):
    s = pics.Scene()
    if housing == "halves":
        kit.prism(s.body(), [(0.0, stadium(0.95, 0.9)), (0.62, stadium(0.95, 0.9))], BLUE)
        kit.prism(s.body(), [(0.72, stadium(0.95, 0.9)), (1.34, stadium(0.95, 0.9))], BLUE)
        top = s.body()
        for x, y in [(-1.55, -0.6), (1.55, -0.6), (1.55, 0.6), (-1.55, 0.6)]:
            top.face([[kit.Arc("z", (x, y, 1.34), 0.1, 0, TAU)]], INK)
        spur(s.body(), "z", (-0.9, 0, 1.34), 0.9, 0.0, 0.22, 30, GREY)
    else:
        kit.prism(s.body(), [(0.0, stadium(0.95, 0.9)), (0.16, stadium(0.95, 0.9))], BLUE)
        for x, y in [(-1.55, -0.6), (1.55, -0.6)]:
            rod(s.body(), "z", (x, y, 0), 0.13, 0.16, 1.2, BLUE)
        spur(s.body(), "z", (-0.9, 0, 0.45), 0.8, 0.0, 0.3, 26, GREY)
        spur(s.body(), "z", (0.5, 0, 0.45), 0.62, 0.0, 0.3, 20, GREY)
        for x, y in [(-1.55, 0.6), (1.55, 0.6)]:
            rod(s.body(), "z", (x, y, 0), 0.13, 0.16, 1.2, BLUE)
        kit.prism(s.body(), [(1.2, stadium(0.95, 0.9)), (1.36, stadium(0.95, 0.9))], BLUE)
    return s


def axle_scene(kind="beam", links=None):
    """An axle along x, its pinion forward along y: the option's subject blue, far parts first."""
    s = pics.Scene()
    body = GREY if links is not None else BLUE
    if kind == "stub":
        # The cup, the stub out of it, the knuckle round it, the stub on to the hex.
        knuckle = [(v, u) for u, v in stadium(0.5, 0.3, n=10)]
        rod(s.body(), "x", (0, 0, 0), 0.55, -2.3, -1.5, GREY)
        rod(s.body(), "x", (0, 0, 0), 0.22, -1.5, -0.4, BLUE)
        kit.prism(s.body(), [(-0.4, knuckle), (0.25, knuckle)], GREY, axis="x")
        rod(s.body(), "x", (0, 0, 0), 0.22, 0.25, 1.95, BLUE)
        kit.prism(s.body(), [(1.15, hexagon(0.75)), (1.6, hexagon(0.75))], GREY, axis="x")
        return s
    lower = [(-0.16, -0.2), (0.16, -0.2), (0.16, -0.78), (-0.16, -0.78)]
    box = [(v, u) for u, v in stadium(0.42, 0.4, c=(-0.4, 0))]

    def end(x0, x1, side):
        hx = (x0 - 0.4, x0) if side < 0 else (x1, x1 + 0.4)
        if kind == "portal":
            if side < 0:
                kit.prism(s.body(), [(hx[0], hexagon(0.6)), (hx[1], hexagon(0.6))], GREY, axis="x", origin=(0, 0, -0.8))
                kit.prism(s.body(), [(x0, box), (x1, box)], BLUE, axis="x")
            else:
                kit.prism(s.body(), [(x0, box), (x1, box)], BLUE, axis="x")
                kit.prism(s.body(), [(hx[0], hexagon(0.6)), (hx[1], hexagon(0.6))], GREY, axis="x", origin=(0, 0, -0.8))
        elif side < 0:
            kit.prism(s.body(), [(hx[0], hexagon(0.6)), (hx[1], hexagon(0.6))], GREY, axis="x")
            rod(s.body(), "x", (0, 0, 0), 0.42, x0, x1, body)
        else:
            rod(s.body(), "x", (0, 0, 0), 0.42, x0, x1, body)
            kit.prism(s.body(), [(hx[0], hexagon(0.6)), (hx[1], hexagon(0.6))], GREY, axis="x")

    tube = 0.32 if kind != "dead" else 0.28
    end(-2.5, -2.15, -1)
    if links in ("3link", "4link", "panhard"):
        kit.prism(s.body(), [(-1.31, lower), (-1.19, lower)], BLUE, axis="x")
    if kind == "dead":
        rod(s.body(), "x", (0, 0, 0), tube, -2.15, 2.15, body)
    else:
        rod(s.body(), "x", (0, 0, 0), tube, -2.15, -0.55, body)
        rod(s.body(), "x", (0, 0, 0), 0.8, -0.55, 0.45, body)
        rod(s.body(), "y", (0, 0, 0), 0.36, 0.6, 1.35, body)
        if links in ("3link", "4link"):
            half = 0.4 if links == "4link" else 0.08
            fin = [(0.72, -half), (0.72, half), (1.22, half), (1.22, -half)]
            kit.prism(s.body(), [(-0.07, fin), (0.07, fin)], BLUE, axis="y", origin=(-0.05, 0, 0))
    if links in ("3link", "4link", "panhard"):
        kit.prism(s.body(), [(1.19, lower), (1.31, lower)], BLUE, axis="x")
    if kind != "dead":
        rod(s.body(), "x", (0, 0, 0), tube, 0.45, 2.15, body)
    if links == "panhard":
        plate = [(0.2, 1.6), (0.2, 2.05), (0.78, 2.05), (0.78, 1.6)]
        kit.prism(s.body(), [(-0.06, plate), (0.06, plate)], BLUE, axis="y")
    end(2.15, 2.5, 1)
    return s


# ---- all of them -----------------------------------------------------------------------------------

def pictures():
    out = {}
    for key, title in [("round", "Round, on a flat"), ("d", "D, on a flat"), ("double_d", "Double D"), ("hex", "Hexagon on a face"), ("square", "Square on a face"), ("keyed", "Keyed"), ("spline", "Spline")]:
        out[f"profile-{key.replace('_', '-')}"] = profile_picture(key, title)
    out.update(pics.scenes({f"kind-{k}": (shaft_kind_scene(k), t) for k, t in [("plain", "A plain shaft"), ("stepped", "A stepped shaft"), ("telescoping", "A telescoping pair")]}))
    out.update(pics.scenes({f"end-{k.replace('_', '-')}": (end_scene(k), t) for k, t in [("plain", "A plain end"), ("chamfer", "A chamfered end"), ("cross_hole", "A cross hole and its pin"), ("groove", "An E-clip groove")]}))
    out.update(pics.scenes({"ujoint-single": (ujoint_scene(False), "A single joint"), "ujoint-double": (ujoint_scene(True), "A double joint")}))
    out.update(pics.scenes({f"pins-{k.replace('_', '-')}": (pins_scene(k), t) for k, t in [("in_place", "Pins printed in place"), ("filament", "1.75 mm filament pins"), ("steel", "Steel pins")]}))
    out.update(pics.scenes({f"fix-{k.replace('_', '-')}": (hub_scene(k), t) for k, t in [("set_screw", "A set screw"), ("cross_pin", "A cross pin"), ("none", "Held by its fit")]}))
    out.update(pics.scenes({f"coupling-{k}": (coupling_scene(k), t) for k, t in [("rigid", "A rigid sleeve"), ("clamp", "A clamp"), ("jaw", "A jaw coupling"), ("oldham", "An Oldham coupling"), ("dog", "A drive dog"), ("dogbone", "A dogbone in its cup"), ("cvd", "A CVD's pinned end")]}))
    out.update(pics.scenes({f"bearing-{k}": (bearing_scene(k), t) for k, t in [("roller", "Rollers printed in place"), ("ball", "Balls printed in place"), ("bushing", "A bushing"), ("thrust", "A thrust washer"), ("seat", "A bought bearing's seat")]}))
    out.update(pics.scenes({f"housing-{k}": (bearing_scene("seat", k), t) for k, t in [("none", "No housing"), ("pillow", "A pillow block"), ("flange", "A flange"), ("insert", "An insert")]}))
    out.update(pics.scenes({f"adaptor-{k.replace('_', '-')}": (adaptor_scene(k), t) for k, t in [("sleeve", "A shaft sleeve"), ("bearing", "A bearing sleeve"), ("ball_stud", "A ball-stud boss"), ("spring_perch", "A spring perch")]}))
    out.update(pics.scenes({f"hold-{k.replace('_', '-')}": (hold_scene(k), t) for k, t in [("press", "A press fit"), ("set_screw", "A set screw through it"), ("clamp", "A clamp slit"), ("glue", "Glued")]}))
    out.update(pics.scenes({"diff-side": (diff_scene("side"), "A bevel ring at the side"), "diff-centre": (diff_scene("centre"), "A spur ring at the centre")}))
    out.update(pics.scenes({"diff-open": (diff_scene(None, "open"), "Spiders between side gears"), "diff-spool": (diff_scene("side", "spool"), "A locked spool")}))
    out.update(pics.scenes({f"outdrive-{k}": (diff_scene("side", "open", k), t) for k, t in [("cup", "A dogbone cup"), ("hex", "A hex end"), ("d", "A D end")]}))
    out.update(pics.scenes({f"slipper-{k}": (slipper_scene(k), t) for k, t in [("none", "The spur keyed"), ("single", "One TPU pad"), ("dual", "Two TPU pads")]}))
    out.update(pics.scenes({f"gearbox-{k}": (gearbox_scene(k), t) for k, t in [("halves", "Split halves"), ("frame", "An open frame")]}))
    out.update(pics.scenes({f"axle-{k}": (axle_scene(k), t) for k, t in [("beam", "A live beam"), ("portal", "A portal beam"), ("dead", "A dead beam"), ("stub", "A driven stub axle")]}))
    out.update(pics.scenes({f"links-{k}": (axle_scene("beam", k), t) for k, t in [("none", "No link mounts"), ("3link", "A 3-link's lugs"), ("4link", "A 4-link's lugs and fin"), ("panhard", "A panhard bar's lug")]}))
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
