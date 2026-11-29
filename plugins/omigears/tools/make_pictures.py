#!/usr/bin/env python3
"""Draws the pictures OmiGears' forms show beside the options of a choice (pictures/*.png, named by
the options' `x-solidcraft-image`): technical diagrams on a light card, 512 x 384, in one palette
that reads on SolidCraft's light and dark dialogs. Each is written as SVG to target/pictures/ and
turned into PNG by Inkscape (on the PATH, or named by INKSCAPE).

The 3-D ones are built with make_icons.py's bodies, in the icons' projection, so they look like
the commands' icons; they are drawn as SolidCraft's Home view shows a model, Z up, X to the right
and towards you, Y to the right and away. The 2-D ones are sections, with dimension arrows where a
field's value is measured. Labels are short: what the field measures, or a size.
usage: python3 tools/make_pictures.py [name ...]"""
import math
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True      # no __pycache__ beside the tools
import make_icons as icons  # noqa: E402

OUT = HERE.parent / "pictures"
# The pictures of omicore's shared fields (bore shape, Made by) belong to omicore: build.sh copies
# them into every package whose forms show them.
CORE = HERE.parents[2] / "crates" / "omicore" / "pictures"
SHARED = ("bore-", "fit-")
WORK = HERE.parents[2] / "target" / "pictures"
W, H = 512, 384

# The palette: SolidCraft's icon roles (grey for what is there, blue for what the option is about),
# an orange for dimensions, on a light card with a grey edge.
CARD, EDGE = "#f4f6f9", "#c3cdd9"
INK = icons.INK
GREY, BLUE = icons.PASSIVE, icons.ACTIVE
DIM = "#c2410c"
FONT = "Segoe UI Semibold, Segoe UI, Arial, sans-serif"
LINE = 5.0      # outlines
THIN = 3.5      # dimension and leader lines
ARROW = 20.0    # an arrowhead's length


# ---- SVG ---------------------------------------------------------------------------------------

def num(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def card(body, title):
    """The picture: a rounded light card, its contents clipped to it."""
    return "\n".join([
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
        f"<title>{title}</title>",
        f'<defs><clipPath id="card"><rect x="3" y="3" width="{W - 6}" height="{H - 6}" rx="26"/></clipPath></defs>',
        f'<rect x="3" y="3" width="{W - 6}" height="{H - 6}" rx="26" fill="{CARD}"/>',
        '<g clip-path="url(#card)">', *body, "</g>",
        f'<rect x="3" y="3" width="{W - 6}" height="{H - 6}" rx="26" fill="none" stroke="{EDGE}" stroke-width="3"/>',
        "</svg>", ""])


def poly(pts, fill="none", stroke=INK, width=LINE, closed=True, extra=""):
    d = "M" + " L".join(f"{num(x)} {num(y)}" for x, y in pts) + ("Z" if closed else "")
    s = f' stroke="{stroke}" stroke-width="{num(width)}" stroke-linejoin="round" stroke-linecap="round"' if stroke else ""
    return f'<path d="{d}" fill="{fill}"{s}{extra}/>'


def rings(paths, fill, stroke=INK, width=LINE):
    """Closed outlines as one shape: the first the outside, the others holes in it."""
    d = "".join("M" + " L".join(f"{num(x)} {num(y)}" for x, y in pts) + "Z" for pts in paths)
    return (f'<path d="{d}" fill="{fill}" fill-rule="evenodd" stroke="{stroke}" stroke-width="{num(width)}" '
            f'stroke-linejoin="round"/>')


def circle(c, r, fill="none", stroke=INK, width=LINE, extra=""):
    s = f' stroke="{stroke}" stroke-width="{num(width)}"' if stroke else ""
    return f'<circle cx="{num(c[0])}" cy="{num(c[1])}" r="{num(r)}" fill="{fill}"{s}{extra}/>'


def text(at, words, size=34, fill=DIM, anchor="middle"):
    """A short label, its baseline at `at`, with a halo of the card's colour so lines under it give way."""
    return (f'<text x="{num(at[0])}" y="{num(at[1])}" font-family="{FONT}" font-weight="600" font-size="{size}" '
            f'fill="{fill}" text-anchor="{anchor}" stroke="{CARD}" stroke-width="7" stroke-linejoin="round" '
            f'paint-order="stroke">{words}</text>')


def head(tip, towards, colour=DIM, size=ARROW):
    """An arrowhead at `tip`, pointing away from `towards`."""
    dx, dy = tip[0] - towards[0], tip[1] - towards[1]
    n = math.hypot(dx, dy)
    ux, uy = dx / n, dy / n
    back = (tip[0] - ux * size, tip[1] - uy * size)
    w = size * 0.42
    return poly([tip, (back[0] - uy * w, back[1] + ux * w), (back[0] + uy * w, back[1] - ux * w)], fill=colour, stroke=colour, width=1.5)


def dimension(a, b, colour=DIM):
    """A dimension line from `a` to `b`, an arrowhead at each end touching what it measures."""
    n = math.hypot(b[0] - a[0], b[1] - a[1])
    ux, uy = (b[0] - a[0]) / n, (b[1] - a[1]) / n
    inner = ((a[0] + ux * ARROW * 0.9, a[1] + uy * ARROW * 0.9), (b[0] - ux * ARROW * 0.9, b[1] - uy * ARROW * 0.9))
    return [poly(list(inner), stroke=colour, width=THIN, closed=False), head(a, b, colour), head(b, a, colour)]


def arrow(pts, colour=DIM, width=THIN + 1):
    """A line along `pts` with an arrowhead at its end."""
    end, before = pts[-1], pts[-2]
    n = math.hypot(end[0] - before[0], end[1] - before[1])
    stop = (end[0] - (end[0] - before[0]) / n * ARROW * 0.9, end[1] - (end[1] - before[1]) / n * ARROW * 0.9)
    return [poly(pts[:-1] + [stop], stroke=colour, width=width, closed=False), head(end, before, colour, ARROW * 1.15)]


def plane_map(c, s):
    """Points of a drawing in millimetres, y up, to the card: centred on `c`, `s` pixels a unit."""
    return lambda pts: [(c[0] + s * x, c[1] - s * y) for x, y in pts]


def arc_pts(c, r, a0, a1, n=48):
    return [(c[0] + r * math.cos(a0 + (a1 - a0) * i / n), c[1] + r * math.sin(a0 + (a1 - a0) * i / n)) for i in range(n + 1)]


# ---- 3-D scenes ----------------------------------------------------------------------------------

def phys(x, y, z):
    """A point of the model to make_icons' frame. Its projection draws a mirror image (x and y both
    turn down from the eye); taking y the other way round shows the model as SolidCraft's Home view
    does: X to the right and towards you, Y to the right and away, Z up."""
    return (x, -y, z)


def flip(outline):
    """An outline drawn on the model's XY plane, for a body along make_icons' z."""
    return [(x, -y) for x, y in outline]


class Scene:
    """Bodies drawn by make_icons and marks placed at 3-D points, fitted to a box of the card
    together. Items are painted in the order they are added."""

    def __init__(self):
        self.items = []

    def body(self):
        dw = icons.Drawing("")
        self.items.append(("body", dw))
        return dw

    def mark(self, points, paint):
        """`paint(at)` returns SVG for points projected by `at`; `points` (3-D) take part in the fit."""
        self.items.append(("mark", paint, points))

    def flat_points(self):
        for item in self.items:
            if item[0] == "body":
                for _, _, rs, _, _ in item[1].ops:
                    for ring in rs:
                        yield from (icons.iso(p) for p in icons.points_of(ring))
            else:
                yield from (icons.iso(p) for p in item[2])

    def svg(self, view):
        k, ox, oy = view

        def at(p):
            x, y = icons.iso(p)
            return (ox + k * x, oy + k * y)

        out = []
        for item in self.items:
            if item[0] == "body":
                out += render(item[1], at, k)
            else:
                out += item[1](at)
        return out


def fit(scenes, box):
    """One view for several scenes: the scale and offset that fit all of them in `box` (x0, y0, x1,
    y1), so that the pictures of one choice show their parts at the same size and place."""
    pts = [p for s in scenes for p in s.flat_points()]
    xs, ys = [x for x, _ in pts], [y for _, y in pts]
    x0, y0, x1, y1 = box
    k = min((x1 - x0) / (max(xs) - min(xs)), (y1 - y0) / (max(ys) - min(ys)))
    return k, (x0 + x1) / 2 - k * (max(xs) + min(xs)) / 2, (y0 + y1) / 2 - k * (max(ys) + min(ys)) / 2


def render(dw, at, k):
    """A make_icons drawing's faces and lines on the card, with this picture's line width."""
    def pt(p):
        x, y = at(p)
        return f"{num(x)} {num(y)}"

    out = []
    for fill, width, rs, closed, evenodd in dw.ops:
        d = ""
        for ring in rs:
            cmds, prev = [], None
            for item in ring:
                if isinstance(item, icons.Arc):
                    start = pt(item.point(item.a))
                    if start != prev:
                        cmds.append(("L" if cmds else "M") + start)
                    rx, ry, rot, positive = item.ellipse(k)
                    pieces = max(1, math.ceil(abs(item.b - item.a) / math.pi - 1e-9))
                    for i in range(1, pieces + 1):
                        end = pt(item.point(item.a + (item.b - item.a) * i / pieces))
                        sweep = int((item.b > item.a) == positive)
                        cmds.append(f"A{num(rx)} {num(ry)} {num(rot)} 0 {sweep} {end}")
                        prev = end
                else:
                    p = pt(item)
                    if p != prev:
                        cmds.append(("L" if cmds else "M") + p)
                    prev = p
            d += "".join(cmds) + ("Z" if closed else "")
        attrs = f'd="{d}" fill="{fill or "none"}"'
        if width:
            attrs += f' stroke="{INK}" stroke-width="{num(LINE)}" stroke-linejoin="round" stroke-linecap="round"'
        if evenodd:
            attrs += ' fill-rule="evenodd"'
        out.append(f"<path {attrs}/>")
    return out


def circle_pts(r, n=72, c=(0.0, 0.0), phase=0.0):
    return [icons.polar(r, phase + 2 * math.pi * i / n, c) for i in range(n)]


# ---- bores ---------------------------------------------------------------------------------------

def bore_outline(shape, r):
    """A bore of size 2r (its diameter, or across its flats) about the origin, y up: as omicore's
    bore.rs draws it, a flat and a keyway facing +y; a hexagon and a square with flats left and
    right, so that their size reads across, like a round bore's. Also the flat's height for D and
    double D, which the second dimension measures."""
    if shape == "round":
        return circle_pts(r, 96), None
    if shape == "d":
        y = 0.6 * r      # across the flat: 0.8 of the diameter, its flat a little deeper than a motor's
        a = math.asin(y / r)
        return arc_pts((0, 0), r, math.pi - a, 2 * math.pi + a, 80), y
    if shape == "double_d":
        y = 0.7 * r      # omicore's automatic: 0.7 of the diameter between the flats
        a = math.asin(y / r)
        return arc_pts((0, 0), r, -a, a, 24) + arc_pts((0, 0), r, math.pi - a, math.pi + a, 24), y
    if shape == "hex":
        corner = r / math.cos(math.pi / 6)
        return [icons.polar(corner, math.pi / 2 + k * math.pi / 3) for k in range(6)], None
    if shape == "square":
        return [(r, r), (-r, r), (-r, -r), (r, -r)], None
    # A keyway for a parallel key, DIN 6885's proportions on a small shaft: d / 4 wide, d / 8 deep.
    half, top = r / 4, r + r / 4
    a = math.acos(half / r)
    return arc_pts((0, 0), r, math.pi - a, 2 * math.pi + a, 80) + [(half, top), (-half, top)], None


def bore_picture(shape, title):
    c, r = (256, 200), 92
    to = plane_map(c, 1.0)
    teeth = icons.gear(26, 172, 150, tip=0.36, root=0.5)
    hole, flat = bore_outline(shape, r)
    body = [rings([to(teeth), to(hole)], GREY[1])]
    # The bore's size: across, at the centre.
    body += dimension(to([(-r, 0)])[0], to([(r, 0)])[0])
    if flat is None:
        body.append(text(to([(0, 18)])[0], "bore", size=38))
        return card(body, title)
    # Across the flat: from the flat to the far side (D), or between the flats (double D), measured
    # at the side so that it stays clear of the bore's own dimension.
    x = 0.44 * r
    far = -r if shape == "d" else -flat
    if shape == "d":
        # The far side's tangent, carried out to the dimension line.
        body.append(poly(to([(-0.12 * r, -r), (x + 0.16 * r, -r)]), stroke=DIM, width=THIN - 1, closed=False))
    body += dimension(to([(x, flat)])[0], to([(x, far)])[0])
    body.append(text(to([(-0.42 * r, 18)])[0], "bore", size=38))
    body.append(text(to([(-0.06 * r, (flat + far) / 2 - 38)])[0], "flat", size=38, anchor="end"))
    return card(body, title)


# ---- output shafts ---------------------------------------------------------------------------------

def shaft_section(shape, r):
    """An output shaft's section about the origin on the model's XY plane, sized 2r across: its
    flats square to the view's right, so that the size reads across the picture; a D's flat faces
    you."""
    turn = math.radians(45)      # the screen's right is the model's (1, 1, 0)
    if shape == "round":
        return circle_pts(r, 72)
    if shape == "hex":
        corner = r / math.cos(math.pi / 6)
        return [icons.polar(corner, turn + math.pi / 2 + k * math.pi / 3) for k in range(6)]
    if shape == "square":
        return [icons.polar(r * math.sqrt(2), turn + math.pi / 4 + k * math.pi / 2) for k in range(4)]
    # D: a flat towards the eye, (1, -1) on the model's XY plane, a fifth of the diameter deep.
    y = 0.6 * r
    a = math.asin(y / r)
    face = math.radians(-45)
    return icons.turned(arc_pts((0, 0), r, math.pi - a, 2 * math.pi + a, 64)[::-1], face - math.pi / 2)


def shaft_scene(shape):
    s = Scene()
    r = 0.34
    # The gearbox: its housing and the output carrier on it, and the shaft standing out of it.
    dw = s.body()
    icons.cylinder(dw, "z", (0, 0, 0), 1.0, 0.0, 0.42, GREY)
    icons.cylinder(dw, "z", (0, 0, 0), 0.66, 0.42, 0.56, GREY)
    top = 1.5
    section = shaft_section(shape, r)
    icons.prism(s.body(), [(0.56, flip(section)), (top, flip(section))], BLUE)
    # The size across the top, along the screen's right.
    u = (1 / math.sqrt(2), 1 / math.sqrt(2))
    a, b = phys(-r * u[0], -r * u[1], top), phys(r * u[0], r * u[1], top)
    lift = phys(0, 0, top + 0.62)
    s.mark([a, b, lift], lambda at: dimension(at(a), at(b)) + [text((at(lift)[0], at(lift)[1] + 10), "size", size=38)])
    return s


# ---- planes --------------------------------------------------------------------------------------

def plane_scene(plane):
    """The plane a part lies on, the part's axis square to it, and the axes."""
    s = Scene()
    size, t = 2.6, 0.3
    corners = {"XY": [(0, 0, 0), (size, 0, 0), (size, size, 0), (0, size, 0)],
               "XZ": [(0, 0, 0), (size, 0, 0), (size, 0, size), (0, 0, size)],
               "YZ": [(0, 0, 0), (0, size, 0), (0, size, size), (0, 0, size)]}[plane]
    quad = [phys(*p) for p in corners]
    # The axes, from the plane's corner, each painted at its depth: the one square to the plane
    # behind it when it points away from the eye (Y, of XZ), else in front of everything; the two
    # along the plane's edges over the plane and under the part.
    reach = size + 0.55
    ends = {"X": (reach, 0, 0), "Y": (0, reach, 0), "Z": (0, 0, reach)}
    square = {"XY": "Z", "XZ": "Y", "YZ": "X"}[plane]

    def axes(names):
        def paint(at):
            out = []
            o = at(phys(0, 0, 0))
            for name in names:
                tip_ = at(phys(*ends[name]))
                out += arrow([o, tip_], colour=INK, width=THIN)
                dx, dy = tip_[0] - o[0], tip_[1] - o[1]
                n = math.hypot(dx, dy)
                out.append(text((tip_[0] + dx / n * 30, tip_[1] + dy / n * 30 + 12), name, size=34, fill=INK))
            return out
        # The labels lie past the axes' ends: room for them in the fit.
        return [phys(*(v * (reach + 0.35) / reach for v in ends[name])) for name in names], paint

    if square == "Y":
        s.mark(*axes(["Y"]))
    s.mark(quad, lambda at: [poly([at(p) for p in quad], fill=BLUE[0], stroke=BLUE[1], width=LINE, extra=' fill-opacity="0.75"')])
    s.mark(*axes([a for a in "XYZ" if a != square]))
    # The part: a gear on the plane's middle, on the side towards the eye, and its axis.
    m = size / 2
    gear = icons.gear(14, 0.95, 0.78, tip=0.36, root=0.5)
    centre, normal, axis = {"XY": ((m, m, 0), (0, 0, 1), "z"), "XZ": ((m, 0, m), (0, -1, 0), "y"), "YZ": ((0, m, m), (1, 0, 0), "x")}[plane]
    origin = phys(*centre)
    icons.prism(s.body(), [(0, gear), (t, gear)], GREY, axis=axis, origin=origin, bore=0.16)
    tip = phys(*(centre[i] + normal[i] * (t + 0.9) for i in range(3)))
    start = phys(*(centre[i] + normal[i] * t for i in range(3)))
    s.mark([tip], lambda at: [poly([at(start), at(tip)], stroke=INK, width=THIN, closed=False, extra=' stroke-dasharray="10 8"')])
    if square != "Y":
        s.mark(*axes([square]))
    return s


# ---- helices -------------------------------------------------------------------------------------

def helical_scene(right, herringbone):
    """A gear standing on its face, its teeth winding right- or left-handed: on the side towards
    you a right-hand tooth rises to the right, as a screw thread's does (make_icons.RH)."""
    s = Scene()
    p = icons.gear(16, 1.0, 0.82, tip=0.34, root=0.56)
    sign = icons.RH if right else -icons.RH
    h = 1.1
    if herringbone:
        # The upper half has the hand; the lower half the other, making the V.
        levels = [(0, p), (h / 2, icons.turned(p, -sign * math.radians(16))), (h, p)]
    else:
        levels = [(0, p), (h, icons.turned(p, sign * math.radians(30)))]
    icons.prism(s.body(), levels, BLUE, bore=0.22)
    return s


# ---- pulleys and their flanges -------------------------------------------------------------------

def pulley_scene(flanges):
    s = Scene()
    teeth = icons.gear(22, 0.78, 0.68, tip=0.5, root=0.4)
    rim, rise, flange = 0.1, 0.2, 1.0
    face = 0.62 if flanges != "none" else 0.82
    z = 0.0
    dw = s.body()
    if flanges in ("both", "bottom"):
        icons.cylinder(dw, "z", (0, 0, 0), flange, 0, rim, BLUE)
        z = rim
    icons.prism(s.body(), [(z, teeth), (z + face, teeth)], BLUE)
    z += face
    if flanges == "both":
        # The upper flange: a 45 degree slope up from the teeth, then its rim.
        cone = s.body()
        n = 72
        icons.prism(cone, [(z, circle_pts(0.78, n)), (z + rise, circle_pts(flange, n))], BLUE)
        icons.cylinder(s.body(), "z", (0, 0, 0), flange, z + rise, z + rise + rim, BLUE)
        z += rise + rim
    hole = s.body()
    hole.face([[icons.Arc("z", (0, 0, z), 0.22, 0, 2 * math.pi)]], BLUE[2])
    return s


# ---- ratchet -------------------------------------------------------------------------------------

def ratchet_scene(ccw):
    """A ratchet seen from above, turning freely the way its arrow goes, and its pawl, which stops
    it turning back. make_icons.saw's teeth, read on the model's XY plane, let the wheel turn
    counter-clockwise: each rises steeply at its start and falls slowly to the next."""
    s = Scene()
    t = 0.26
    # Clockwise is its mirror image across the model's Y axis: the pawl stays behind the wheel.
    mirror = (lambda pts: pts) if ccw else (lambda pts: [(-x, y) for x, y in pts])
    wheel = mirror(icons.saw(12, 1.0, 0.74, phase=math.radians(90)))
    # The pawl lies along the tangent at the top of the wheel, towards the side the steep faces
    # look, its tip in the tooth space at the top and its pivot outside the wheel.
    pivot = (0.78, 1.2)
    pawl = [icons.polar(0.17, math.radians(a), pivot) for a in range(-90, 91, 30)]
    pawl += [(0.02, 0.98), (-0.03, 0.86), (0.18, 0.84)]
    pawl = mirror(pawl)
    pivot = mirror([pivot])[0]
    icons.prism(s.body(), [(0, flip(pawl)), (t, flip(pawl))], GREY, bore=None)
    pin = s.body()
    pin.face([[icons.Arc("z", phys(pivot[0], pivot[1], t), 0.07, 0, 2 * math.pi)]], GREY[2])
    icons.prism(s.body(), [(0, flip(wheel)), (t, flip(wheel))], BLUE, bore=0.2)
    # The free turn: an arc on the wheel's top face, round the bore.
    r, z = 0.5, t
    a0, a1 = (math.radians(-60), math.radians(200)) if ccw else (math.radians(240), math.radians(-20))
    pts = [phys(r * math.cos(a0 + (a1 - a0) * i / 40), r * math.sin(a0 + (a1 - a0) * i / 40), z) for i in range(41)]
    s.mark(pts, lambda at: arrow([at(p) for p in pts], width=THIN + 2))
    return s


# ---- hypoid pair ---------------------------------------------------------------------------------

def hypoid_scene(member):
    """A hypoid pair: the ring gear lying flat, and the pinion on its rim with its axis across the
    ring's and offset from it. The member the option builds is blue; the other grey."""
    s = Scene()
    gear_roles, pinion_roles = (BLUE, GREY) if member == "gear" else (GREY, BLUE)
    p = icons.gear(24, 1.0, 0.86, tip=0.34, root=0.56)
    # The ring gear: its back face down, its teeth on a cone that rises inwards, spiralling.
    icons.prism(s.body(), [(0, p), (0.12, p), (0.34, icons.turned(p, icons.RH * math.radians(14), 0.72))], gear_roles, bore=0.3)
    # The pinion: smaller, its axis along X over the ring's teeth on the side towards you, its
    # small end towards the ring's axis; then its shaft.
    q = icons.gear(9, 0.34, 0.26, tip=0.34, root=0.56)
    axis_y, axis_z = -0.42, 0.62
    start = 0.48
    body = s.body()
    icons.prism(body, [(0, icons.turned(q, 0, 0.6)), (0.36, icons.turned(q, -icons.RH * math.radians(30))), (0.46, icons.turned(q, -icons.RH * math.radians(30)))],
                pinion_roles, axis="x", origin=phys(start, axis_y, axis_z))
    icons.cylinder(s.body(), "x", phys(start, axis_y, axis_z), 0.13, 0.46, 1.25, pinion_roles)
    return s


# ---- belts ---------------------------------------------------------------------------------------

# The belts of omicore's mech.rs (BELTS): pitch, the pitch line's height over the pulley (half the
# drop) and the groove, which the belt's tooth fills.
BELTS = {
    "gt2-2": (2.0, 0.508, ("round", 0.75, 0.555, 1.0, 0.4, 0.15)),
    "gt2-3": (3.0, 0.762, ("round", 1.14, 0.85, 1.52, 0.61, 0.25)),
    "gt2-5": (5.0, 1.143, ("round", 1.93, 1.37, 2.54, 1.03, 0.51)),
    "htd-3m": (3.0, 0.762, ("curved", 1.28, 0.91, 1.9, 0.3)),
    "htd-5m": (5.0, 1.143, ("curved", 2.16, 1.56, 3.25, 0.5)),
    "htd-8m": (8.0, 1.372, ("curved", 3.54, 2.57, 5.35, 0.8)),
    "t2-5": (2.5, 0.5, ("straight", 1.204, 0.75, 20.0, 0.2, 0.3)),
    "t5": (5.0, 0.85, ("straight", 2.05, 1.25, 20.0, 0.4, 0.6)),
    "t10": (10.0, 1.85, ("straight", 4.127, 2.6, 20.0, 0.6, 0.8)),
    "mxl": (2.032, 0.508, ("straight", 0.84, 0.69, 20.0, 0.2, 0.13)),
    "xl": (5.08, 0.508, ("straight", 1.32, 1.65, 25.0, 0.35, 0.64)),
}
LABELS = {"gt2-2": "2 mm", "gt2-3": "3 mm", "gt2-5": "5 mm", "htd-3m": "3 mm", "htd-5m": "5 mm", "htd-8m": "8 mm",
          "t2-5": "2.5 mm", "t5": "5 mm", "t10": "10 mm", "mxl": "2.032 mm", "xl": "5.08 mm"}


def fillet(c, r, a, b, n=10):
    """The arc about `c` from the direction of `a` to that of `b`, the short way."""
    a0, a1 = math.atan2(a[1] - c[1], a[0] - c[0]), math.atan2(b[1] - c[1], b[0] - c[0])
    while a1 - a0 > math.pi:
        a1 -= 2 * math.pi
    while a0 - a1 > math.pi:
        a1 += 2 * math.pi
    return arc_pts(c, r, a0, a1, n)


def groove_side(groove):
    """One side of a pulley's groove, unrolled flat: x along the belt from the groove's middle, y
    up from the pulley's outside, which is y = 0. From the bottom of the groove (x = 0) up its +x
    side to where it reaches the outside, as omicore's mech.rs shapes it (no clearance)."""
    kind = groove[0]
    if kind == "round":
        _, depth, tip, flank, offset, round_ = groove
        bottom = (0.0, -(depth - tip))
        far = (-offset, 0.0)                    # the +x side is an arc about a centre at -x
        d = math.hypot(bottom[0] - far[0], bottom[1] - far[1])
        rt = flank - d
        joint = (far[0] + (bottom[0] - far[0]) / d * flank, far[1] + (bottom[1] - far[1]) / d * flank)
        pts = fillet(bottom, rt, (0.0, bottom[1] - rt), joint, 12)
        # The rounding between the flank and the outside: about a centre round_ below the outside,
        # flank + round_ from the flank's centre.
        cy = -round_
        cx = far[0] + math.sqrt((flank + round_) ** 2 - cy ** 2)
        on_flank = (far[0] + (cx - far[0]) / (flank + round_) * flank, cy / (flank + round_) * flank)
        pts += fillet(far, flank, joint, on_flank, 16)[1:]
        pts += fillet((cx, cy), round_, on_flank, (cx, 0.0), 8)[1:]
        return pts
    if kind == "curved":
        _, depth, radius, width, round_ = groove
        centre = (0.0, -(depth - radius))
        mouth = (width / 2, 0.0)
        # The flank: the tangent from the mouth to the bottom circle, on the +x side.
        dx, dy = mouth[0] - centre[0], mouth[1] - centre[1]
        d = math.hypot(dx, dy)
        base = math.atan2(dy, dx)
        off = math.acos(radius / d)
        joint = icons.polar(radius, base - off, centre)
        pts = fillet(centre, radius, (0.0, centre[1] - radius), joint, 14)
        ux, uy = (mouth[0] - joint[0]), (mouth[1] - joint[1])
        n = math.hypot(ux, uy)
        ux, uy = ux / n, uy / n
        # Round the corner where the straight flank meets the outside: the tooth's angle there is
        # 180 degrees less the flank's slope, and the rounding touches each side r / tan(half of it)
        # from the corner.
        back = round_ * math.tan(math.atan2(uy, ux) / 2)
        on_flank = (mouth[0] - ux * back, mouth[1] - uy * back)
        centre2 = (mouth[0] + back, -round_)
        pts.append(on_flank)
        pts += fillet(centre2, round_, on_flank, (centre2[0], 0.0), 8)[1:]
        return pts
    _, bottom, depth, half_angle, root, round_ = groove
    a = math.radians(half_angle)
    foot = (bottom / 2, -depth)
    top = (bottom / 2 + depth * math.tan(a), 0.0)
    pts = [(0.0, -depth)]
    # The foot's rounding, between the floor and the side: the groove's angle there, and the
    # tooth's at the outside, are both 90 degrees and the side's lean.
    turn = (math.pi / 2 + a) / 2
    back = root / math.tan(turn)
    pts.append((foot[0] - back, foot[1]))
    corner_c = (foot[0] - back, foot[1] + root)
    side = (math.sin(a), math.cos(a))
    on_side = (foot[0] + side[0] * back, foot[1] + side[1] * back)
    pts += fillet(corner_c, root, (corner_c[0], foot[1]), on_side, 6)[1:]
    # The tooth's corner at the outside.
    back2 = round_ / math.tan(turn)
    on_side2 = (top[0] - side[0] * back2, top[1] - side[1] * back2)
    centre2 = (top[0] + back2, -round_)
    pts.append(on_side2)
    pts += fillet(centre2, round_, on_side2, (centre2[0], 0.0), 8)[1:]
    return pts


def belt_picture(key, title):
    """A belt on its pulley, unrolled: three of the pulley's grooves, the belt's teeth in them, the
    pitch line its cords run on, and the pitch from one tooth to the next."""
    pitch, drop, groove = BELTS[key]
    side = groove_side(groove)
    one = [(-x, y) for x, y in reversed(side)] + side[1:]       # a whole groove, -x side first
    depth = -min(y for _, y in one)
    s = 420 / (3 * pitch)                                       # three pitches across
    back = 0.8 * depth                                          # the belt's back over the outside
    # The label, the dimension and the belt over the pulley, the whole of it in the card's middle.
    block = 34 + 22 + 34 + s * (back + depth) + 30
    base_y = (H - block) / 2 + 34 + 22 + 34 + s * back + 8      # the pulley's outside on the card
    to = lambda pts: [(256 + s * x, base_y - s * y) for x, y in pts]  # noqa: E731
    profile = []
    for k in range(-3, 4):
        profile += [(x + (k + 0.5) * pitch, y) for x, y in one]
    span = 3.4 * pitch
    profile = [p for p in profile if -span <= p[0] <= span]
    belt = to([(-span, back)] + profile + [(span, back)])
    pulley = [(-20, H + 20)] + to(profile) + [(W + 20, H + 20)]
    body = [poly(pulley, fill=GREY[1]), poly(belt, fill=BLUE[0])]
    # The pitch line, where the belt's cords run.
    y_line = base_y - s * drop / 2
    body.append(poly([(0, y_line), (W, y_line)], stroke=BLUE[2], width=THIN, closed=False, extra=' stroke-dasharray="14 9"'))
    # The pitch: from one tooth's middle to the next, over the belt.
    top_y = base_y - s * back - 30
    xa, xb = 256 - s * pitch / 2, 256 + s * pitch / 2
    for x in (xa, xb):
        body.append(poly([(x, y_line - 6), (x, top_y - 14)], stroke=DIM, width=THIN - 1, closed=False))
    body += dimension((xa, top_y), (xb, top_y))
    body.append(text((256, top_y - 18), LABELS[key], size=38))
    return card(body, title)


# ---- tooth sizes ---------------------------------------------------------------------------------

# The modules the Tooth size choice's options give (entries/mod.rs, TOOTH_SIZES): diametral pitches
# P (module 25.4 / P) and Tamiya's module 0.6. The Module option's teeth are drawn larger, as any
# module's, and measured in modules.
TOOTH_SIZES = {"32p": 25.4 / 32, "48p": 25.4 / 48, "64p": 25.4 / 64, "tamiya": 0.6}
TOOTH_SCALE = 44.0          # pixels a millimetre: one scale for every sized option
GENERIC_MODULE = 1.05       # the Module option's teeth, in that scale


def tooth_size_picture(key, title):
    """A rack's teeth at the size an option gives them, every sized option at one scale, with a
    millimetre beside them; the circular pitch, π × module, from one tooth to the next."""
    m = TOOTH_SIZES.get(key, GENERIC_MODULE)
    s = TOOTH_SCALE
    p = math.pi * m
    tan_a = math.tan(math.radians(20))
    tip, root = p / 4 - m * tan_a, p / 4 + 1.25 * m * tan_a    # half a tooth at its tip and its root
    base = 236.0                                                # the pitch line on the card
    to = lambda pts: [(256 + s * x, base - s * y) for x, y in pts]  # noqa: E731
    span = 256 / s + p
    profile = []
    k = -math.ceil(span / p)
    while k * p - root < span:
        c = k * p
        profile += [(c - root, -1.25 * m), (c - tip, m), (c + tip, m), (c + root, -1.25 * m)]
        k += 1
    rack = [(-30, H + 30)] + to(profile) + [(W + 30, H + 30)]
    body = [poly(rack, fill=BLUE[0])]
    # The pitch line, where a gear's pitch circle rolls.
    body.append(poly([(0, base), (W, base)], stroke=BLUE[2], width=THIN, closed=False, extra=' stroke-dasharray="14 9"'))
    # The circular pitch: from one tooth's middle to the next, over the teeth.
    top = base - s * m - 46
    xa, xb = 256.0, 256 + s * p
    for x in (xa, xb):
        body.append(poly([(x, base - s * m + 6), (x, top - 14)], stroke=DIM, width=THIN - 1, closed=False))
    body += dimension((xa, top), (xb, top))
    label = "π × m" if key not in TOOTH_SIZES else f"{p:.2f} mm"
    body.append(text(((xa + xb) / 2, top - 18), label, size=38))
    if key in TOOTH_SIZES:
        # Two millimetres at the same scale, on the rack.
        y = H - 52
        body += dimension((40, y), (40 + 2 * s, y), colour=INK)
        body.append(text((40 + 2 * s + 14, y + 12), "2 mm", size=30, fill=INK, anchor="start"))
    return card(body, title)


# ---- fits ----------------------------------------------------------------------------------------

def nozzle(c):
    """A printer's hot end laying a bead on the layers it has printed."""
    x, y = c
    out = [poly([(x - 8, y - 150), (x - 8, y - 112), (x + 8, y - 112), (x + 8, y - 150)], fill=GREY[0], closed=False)]
    out.append(poly([(x - 58, y - 112), (x + 58, y - 112), (x + 58, y - 52), (x - 58, y - 52)], fill=GREY[1]))
    out.append(poly([(x - 30, y - 52), (x + 30, y - 52), (x + 9, y - 14), (x - 9, y - 14)], fill=GREY[0]))
    for i, w in enumerate((150, 150, 150, 120)):
        top = y + 2 + 24 * (3 - i)
        left = x - 120 + (150 - w)
        out.append(poly([(left, top), (left + w + 48, top), (left + w + 48, top + 20), (left, top + 20)], fill=BLUE[0], width=4))
    out.append(poly([(x - 34, y - 6), (x + 6, y - 6), (x + 6, y + 0), (x - 34, y + 0)], fill=BLUE[1], width=3))
    return out


def end_mill(c):
    """A milling cutter cutting a step in a block."""
    x, y = c
    out = [poly([(x - 120, y + 2), (x - 6, y + 2), (x - 6, y + 60), (x + 110, y + 60), (x + 110, y + 106), (x - 120, y + 106)], fill=GREY[0])]
    out.append(poly([(x + 6, y - 150), (x + 50, y - 150), (x + 50, y - 64), (x + 6, y - 64)], fill=GREY[1]))
    out.append(poly([(x + 6, y - 64), (x + 50, y - 64), (x + 50, y + 54), (x + 6, y + 54)], fill=BLUE[0]))
    for k in range(5):
        y0 = y - 58 + 24 * k
        out.append(poly([(x + 8, y0), (x + 48, y0 + 22)], stroke=INK, width=4, closed=False))
    return out


def sliders(c):
    """Two sliders: numbers you set."""
    x, y = c
    out = []
    for i, f in enumerate((0.3, 0.7)):
        yy = y - 70 + 90 * i
        out.append(poly([(x - 110, yy), (x + 110, yy)], stroke=INK, width=8, closed=False))
        out.append(poly([(x - 110, yy), (x - 110 + 220 * f, yy)], stroke=BLUE[1], width=8, closed=False))
        out.append(circle((x - 110 + 220 * f, yy), 19, fill=BLUE[0], width=LINE))
    return out


def fit_picture(made_by, title):
    tool = {"print": nozzle, "exact": end_mill, "custom": sliders}[made_by]((150, 210))
    c, bore, part = (382, 190), 66, 100
    shaft = bore if made_by == "exact" else bore - 13
    body = tool
    body.append(poly([(c[0] - part, c[1] - part), (c[0] + part, c[1] - part), (c[0] + part, c[1] + part), (c[0] - part, c[1] + part)], fill=GREY[1]))
    body.append(circle(c, bore, fill=CARD))
    body.append(circle(c, shaft, fill=BLUE[0], stroke=INK))
    if made_by != "exact":
        # The clearance: the gap at the top, an arrow from each side pointing at its edges.
        x, above, below = c[0], c[1] - bore, c[1] - shaft
        body.append(poly([(x, above - 36), (x, below + 32)], stroke=DIM, width=THIN, closed=False))
        body.append(head((x, above + 1), (x, above - 36)))
        body.append(head((x, below - 1), (x, below + 32)))
    # What a bore gets over its shaft's size: a printed one the P2S's hole compensation (0.2) and
    # snug fit (0.15).
    body.append(text((c[0], c[1] - part - 16), {"print": "+0.35 mm", "exact": "0 mm", "custom": "+ ? mm"}[made_by]))
    return card(body, title)


# ---- all of them ---------------------------------------------------------------------------------

def scenes(pictures, box=(36, 30, W - 36, H - 30)):
    """Pictures of one choice drawn as 3-D scenes, fitted together."""
    view = fit([scene for scene, _ in pictures.values()], box)
    return {name: card(scene.svg(view), title) for name, (scene, title) in pictures.items()}


def pictures():
    out = {}
    for shape, name, title in [("round", "bore-round", "Round bore"), ("d", "bore-d", "D bore"), ("double_d", "bore-double-d", "Double D bore"),
                               ("hex", "bore-hex", "Hexagonal bore"), ("square", "bore-square", "Square bore"), ("keyway", "bore-keyway", "Bore with a keyway")]:
        out[name] = bore_picture(shape, title)
    out.update(scenes({f"shaft-{s}": (shaft_scene(s), f"{t} output shaft") for s, t in [("round", "Round"), ("d", "D"), ("hex", "Hexagonal"), ("square", "Square")]}))
    out.update(scenes({f"plane-{p.lower()}": (plane_scene(p), f"On the {p} plane") for p in ("XY", "XZ", "YZ")}, box=(30, 22, W - 30, H - 22)))
    out.update(scenes({"hand-right": (helical_scene(True, False), "Right-hand helical gear"), "hand-left": (helical_scene(False, False), "Left-hand helical gear")}))
    out.update(scenes({"herringbone-right": (helical_scene(True, True), "Herringbone gear, upper half right-hand"),
                       "herringbone-left": (helical_scene(False, True), "Herringbone gear, upper half left-hand")}))
    out.update(scenes({f"flanges-{f}": (pulley_scene(f), t) for f, t in [("both", "Flanges on both sides"), ("bottom", "A flange at the bottom"), ("none", "No flanges")]}))
    out.update(scenes({"ratchet-ccw": (ratchet_scene(True), "Turns freely counter-clockwise"), "ratchet-cw": (ratchet_scene(False), "Turns freely clockwise")}))
    out.update(scenes({"hypoid-gear": (hypoid_scene("gear"), "The ring gear of a hypoid pair"), "hypoid-pinion": (hypoid_scene("pinion"), "The pinion of a hypoid pair")}))
    for key in BELTS:
        out[f"belt-{key}"] = belt_picture(key, f"{key.upper()} belt on its pulley")
    for key, title in [("module", "Teeth sized by their module"), ("32p", "32P teeth"), ("48p", "48P teeth"), ("64p", "64P teeth"), ("tamiya", "Tamiya module 0.6 teeth")]:
        out[f"tooth-{key}"] = tooth_size_picture(key, title)
    for made_by, title in [("print", "Made by 3D printing"), ("exact", "Made by machining"), ("custom", "Custom fit")]:
        out[f"fit-{made_by}"] = fit_picture(made_by, title)
    return out


def inkscape():
    found = os.environ.get("INKSCAPE") or shutil.which("inkscape")
    default = Path(r"C:\Program Files\Inkscape\bin\inkscape.exe")
    return found or (str(default) if default.exists() else None)


def main(names) -> None:
    exe = inkscape()
    if not exe:
        raise SystemExit("make_pictures.py needs Inkscape: put it on the PATH or name it with INKSCAPE")
    WORK.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(exist_ok=True)
    CORE.mkdir(exist_ok=True)
    made = {k: v for k, v in pictures().items() if not names or k in names}
    for name, svg in made.items():
        src = WORK / f"{name}.svg"
        src.write_text(svg, encoding="utf-8")
        subprocess.run([exe, str(src), "--export-type=png", f"--export-filename={(CORE if name.startswith(SHARED) else OUT) / f'{name}.png'}", f"--export-width={W}"],
                       check=True, capture_output=True)
    print(f"wrote {len(made)} picture{'' if len(made) == 1 else 's'} to {OUT}")


if __name__ == "__main__":
    main(sys.argv[1:])
