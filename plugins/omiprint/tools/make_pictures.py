#!/usr/bin/env python3
"""Draws the pictures OmiPrint's forms show beside the options of a choice (pictures/*.png, named by
the options' `x-solidcraft-image`): technical drawings on a light card, 512 x 384, in the palette of
OmiGears' pictures, which reads on SolidCraft's light and dark dialogs. Each is written as SVG to
target/pictures/omiprint/ and turned into PNG by Inkscape (on the PATH, or named by INKSCAPE).

The holes are drawn as sections through a printed plate, bed at the bottom, to scale for an M3
screw and the printer profile's defaults (0.2 mm of hole compensation, 0.2 mm layers), as the
fastener command makes them; hardware is blue. Patterns and slots are drawn from above. Labels are
short: a size, or the standard.
usage: python3 tools/make_pictures.py [name ...]"""
import math
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "pictures"
WORK = HERE.parents[2] / "target" / "pictures" / "omiprint"
W, H = 512, 384

# The palette: SolidCraft's icon roles (grey for the part, blue for the hardware and what the option
# is about), an orange for dimensions and marks, on a light card with a grey edge.
CARD, EDGE = "#f4f6f9", "#c3cdd9"
INK = "#34465b"
GREY = ("#e2e8ef", "#b8c3cf", "#8e9faf")
BLUE = ("#b9ddf8", "#328bd3", "#236ead")
DIM = "#c2410c"
FONT = "Segoe UI Semibold, Segoe UI, Arial, sans-serif"
LINE = 4.0      # outlines
THIN = 3.0      # dimension lines and marks
ARROW = 16.0    # an arrowhead's length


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


def circle(c, r, fill="none", stroke=INK, width=LINE, extra=""):
    s = f' stroke="{stroke}" stroke-width="{num(width)}"' if stroke else ""
    return f'<circle cx="{num(c[0])}" cy="{num(c[1])}" r="{num(r)}" fill="{fill}"{s}{extra}/>'


def text(at, words, size=30, fill=DIM, anchor="middle"):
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


def arc_pts(c, r, a0, a1, n=48):
    return [(c[0] + r * math.cos(a0 + (a1 - a0) * i / n), c[1] + r * math.sin(a0 + (a1 - a0) * i / n)) for i in range(n + 1)]


class View:
    """Millimetres to the card: x right, y up, about `c` (mm) at `at` (px), `s` pixels a millimetre."""

    def __init__(self, s, at=(256, 200), c=(0.0, 6.0)):
        self.s, self.at, self.c = s, at, c

    def p(self, x, y):
        return (self.at[0] + self.s * (x - self.c[0]), self.at[1] - self.s * (y - self.c[1]))

    def pts(self, mm):
        return [self.p(x, y) for x, y in mm]


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def mirrored(half):
    """A shape symmetric about x = 0 from its right half, given from the bottom of the axis up."""
    return [(-x, y) for x, y in reversed(half)] + half


# ---- sections ----------------------------------------------------------------------------------

T = 12.0          # the plate's thickness in the sections
HALF = 11.0       # its half width
R = 1.8           # an M3 clearance hole as drawn: (3.4 + 0.2) / 2


def section(v, voids, hardware=(), dark=(), bed=True, half=HALF, t=T):
    """A plate in section: grey, the voids cut out of it, the hardware in it, and the bed under it."""
    out = [poly(v.pts(rect(-half, 0, half, t)), fill=GREY[1])]
    out += [poly(v.pts(p), fill=CARD) for p in voids]
    out += [poly(v.pts(p), fill=BLUE[0]) for p in hardware]
    out += [poly(v.pts(p), fill=INK, stroke=None) for p in dark]
    if bed:
        y = v.p(0, 0)[1] + 2
        out.append(poly([(v.p(-half - 3, 0)[0], y), (v.p(half + 3, 0)[0], y)], stroke=GREY[2], width=THIN, closed=False, extra=' stroke-dasharray="10 7"'))
    return out


def label_over(v, words, y=T, size=30):
    x, py = v.p(0, y)
    return text((x, py - 18), words, size=size)


def thread(x_major, x_minor, y0, y1, pitch):
    """One side of a thread's zigzag, x from the axis, from y0 up to y1."""
    pts, y, k = [], y0, 0
    while y < y1 - 1e-9:
        pts.append((x_minor if k % 2 else x_major, y))
        y += pitch / 2
        k += 1
    pts.append((x_minor if k % 2 else x_major, y1))
    return pts


def hole_type(kind):
    v = View(16.0, at=(256, 236))
    hole = mirrored([(R, 0), (R, T - 0.4), (R + 0.4, T)])
    if kind == "clearance":
        body = section(v, [hole], hardware=[rect(-1.5, -1.0, 1.5, T + 1.0)])
        body.append(label_over(v, "Ø3.6"))
    elif kind == "counterbore":
        cb = mirrored([(R, 0), (R, T - 3.5), (3.35, T - 3.5), (3.35, T - 0.4), (3.75, T)])
        screw = mirrored([(1.5, -1.0), (1.5, T - 3.5), (2.75, T - 3.5), (2.75, T - 0.5)])
        body = section(v, [cb], hardware=[screw], dark=[rect(-1.25, T - 1.9, 1.25, T - 0.5)])
        body.append(label_over(v, "Ø6.7 × 3.5"))
    elif kind == "countersink":
        cs = mirrored([(R, 0), (R, T - 1.6), (3.4, T)])
        screw = mirrored([(1.5, -1.0), (1.5, T - 1.75), (3.15, T - 0.15)])
        body = section(v, [cs], hardware=[screw], dark=[mirrored([(0.9, T - 1.05), (0.9, T - 0.15)])])
        body.append(label_over(v, "Ø6.8, 90°"))
    elif kind == "insert":
        pocket = mirrored([(2.1, T - 6.7), (2.1, T)])
        knurl = []
        y, k = T - 5.7, 0
        while y < T - 1e-9:
            knurl.append((2.35 if k % 2 else 2.1, y))
            y += 0.475
            k += 1
        knurl.append((2.1, T))
        insert = [(1.25, T - 5.7)] + knurl + [(1.25, T)]
        body = section(v, [pocket], hardware=[insert, [(-x, y) for x, y in insert]])
        body.append(label_over(v, "Ø4.2 × 6.7"))
    elif kind == "nut":
        pocket = mirrored([(R, 0), (R, T - 2.8), (2.95, T - 2.8), (2.95, T)])
        nut = [(1.5, T - 2.8), (2.75, T - 2.8), (2.75, T - 0.4), (1.5, T - 0.4)]
        body = section(v, [pocket], hardware=[nut, [(-x, y) for x, y in nut], rect(-1.5, -1.0, 1.5, T - 0.4)])
        body.append(label_over(v, "5.9 × 2.8"))
    elif kind == "pilot":
        pilot = mirrored([(1.225, T - 7.5), (1.225, T - 1.0), (1.675, T - 1.0), (1.675, T)])
        screw = [(0.0, T - 5.0)] + thread(1.5, 0.83, T - 4.6, T + 1.0, 1.34)
        body = section(v, [pilot], hardware=[mirrored(screw[1:]) + [(-0.83, T + 1.0)]])
        body.append(label_over(v, "Ø2.45", y=T + 1.0))
    elif kind == "tapped":
        side = [(4.0, 0.0)] + thread(4.0, 3.5, 0.0, T - 1.2, 1.25) + [(4.6, T)]
        body = section(v, [mirrored([(x, y) for x, y in side])])
        body.append(label_over(v, "M8"))
    else:  # slot, from above
        top = View(16.0, at=(256, 215), c=(0.0, 0.0))
        body = [poly(top.pts(rect(-HALF, -7.0, HALF, 7.0)), fill=GREY[1])]
        slot = arc_pts((3.0, 0.0), R, -math.pi / 2, math.pi / 2) + arc_pts((-3.0, 0.0), R, math.pi / 2, 3 * math.pi / 2)
        body.append(poly(top.pts(slot), fill=CARD))
        body.append(circle(top.p(-3.0, 0.0), 2.75 * top.s, fill=BLUE[0]))
        body.append(circle(top.p(-3.0, 0.0), 1.25 * top.s, fill=INK, stroke=None))
        body += dimension(top.p(-3.0, 4.4), top.p(3.0, 4.4))
        body.append(text((256, top.p(0, 7.0)[1] - 16), "6 mm"))
    return body


def head_picture(kind):
    v = View(17.0, at=(256, 235), c=(0.0, 8.0))
    voids, hardware, dark = [], [], []
    if kind == "socket":
        voids.append(mirrored([(R, 0), (R, T - 3.5), (3.35, T - 3.5), (3.35, T)]))
        hardware.append(mirrored([(1.5, 1.0), (1.5, T - 3.5), (2.75, T - 3.5), (2.75, T - 0.5)]))
        dark.append(rect(-1.25, T - 2.0, 1.25, T - 0.5))
        words = "ISO 4762"
    elif kind == "button":
        voids.append(mirrored([(R, 0), (R, T - 2.15), (3.35, T - 2.15), (3.35, T)]))
        dome = [(2.85 * math.cos(a), T - 2.15 + 1.65 * math.sin(a)) for a in [math.pi / 2 * i / 12 for i in range(13)]]
        hardware.append(mirrored([(1.5, 1.0), (1.5, T - 2.15)] + dome))
        dark.append(rect(-1.0, T - 1.3, 1.0, T - 0.5))
        words = "ISO 7380"
    else:  # pan
        voids.append(mirrored([(R, 0), (R, T - 3.0), (3.6, T - 3.0), (3.6, T)]))
        top = T - 0.5
        corner = [(3.0 - 0.8 + 0.8 * math.cos(a), top - 0.8 + 0.8 * math.sin(a)) for a in [math.pi / 2 * i / 8 for i in range(9)]]
        hardware.append(mirrored([(1.5, 1.0), (1.5, T - 3.0), (3.0, T - 3.0)] + corner))
        dark.append(mirrored([(0.3, top - 1.0), (0.9, top)]))
        words = "ISO 7045 · DIN 7985"
    body = section(v, voids, hardware=hardware, dark=dark, half=8.0)
    body.append(label_over(v, words, size=28))
    return body


def countersunk_picture(kind):
    v = View(17.0, at=(256, 235), c=(0.0, 8.0))
    cs = mirrored([(R, 0), (R, T - 1.6), (3.4, T)])
    screw = mirrored([(1.5, 1.0), (1.5, T - 1.75), (3.15, T - 0.15)])
    if kind == "iso10642":
        dark = [rect(-1.0, T - 1.4, 1.0, T - 0.15)]
        words = "ISO 10642"
    else:
        dark = [mirrored([(0.2, T - 1.3), (1.0, T - 0.15)])]
        words = "ISO 7046"
    body = section(v, [cs], hardware=[screw], dark=dark, half=8.0)
    body.append(label_over(v, words, size=28))
    return body


# ---- nuts --------------------------------------------------------------------------------------

def nut_picture(kind):
    """A nut from above, left, and from the side, right, its height measured."""
    s = 22.0
    square = kind in ("din562", "din557")
    width = 8.0 if kind == "din557" else 5.5
    height = {"iso4032": 2.4, "iso4035": 1.8, "din985": 4.0, "din562": 1.8, "din557": 4.0}[kind]
    hole = 4.0 / 2 if kind == "din557" else 1.5
    top_c, side_c = (140, 192), (330, 192)
    body = []
    if square:
        h = width / 2 * s
        body.append(poly([(top_c[0] - h, top_c[1] - h), (top_c[0] + h, top_c[1] - h), (top_c[0] + h, top_c[1] + h), (top_c[0] - h, top_c[1] + h)], fill=BLUE[0]))
        across = width
    else:
        corner = width / math.sqrt(3) * s
        body.append(poly([(top_c[0] + corner * math.cos(k * math.pi / 3), top_c[1] + corner * math.sin(k * math.pi / 3)) for k in range(6)], fill=BLUE[0]))
        across = width / math.sqrt(3) * 2
    body.append(circle(top_c, hole * s, fill=CARD))
    if kind == "din985":
        body.append(circle(top_c, (hole + 0.6) * s, fill="none", stroke=BLUE[2], width=THIN))
    # The side: as wide as it shows across its corners (a hexagon) or its flats (a square).
    half, hh = across / 2 * s, height * s
    base = side_c[1] + 60
    if kind == "din985":
        metal = 2.6 * s
        body.append(poly([(side_c[0] - half, base), (side_c[0] + half, base), (side_c[0] + half, base - metal), (side_c[0] - half, base - metal)], fill=BLUE[0]))
        dome = [(side_c[0] + half * 0.8 * math.cos(a), base - metal - (hh - metal) * math.sin(a)) for a in [math.pi * i / 16 for i in range(17)]]
        body.append(poly(dome, fill=GREY[0]))
    else:
        body.append(poly([(side_c[0] - half, base), (side_c[0] + half, base), (side_c[0] + half, base - hh), (side_c[0] - half, base - hh)], fill=BLUE[0]))
        if not square:
            body.append(poly([(side_c[0], base), (side_c[0], base - hh)], stroke=INK, width=THIN, closed=False))
    x = side_c[0] + half + 26
    body += dimension((x, base), (x, base - hh))
    body.append(text((x + 12, base - hh / 2 + 10), f"{height:g}", size=30, anchor="start"))
    return body


# ---- how a nut goes in --------------------------------------------------------------------------

def entry_picture(kind):
    if kind == "face":
        v = View(15.0, at=(256, 240))
        pocket = mirrored([(R, 0), (R, T - 2.8), (2.95, T - 2.8), (2.95, T)])
        body = section(v, [pocket])
        nut = rect(-2.75, T + 2.2, 2.75, T + 4.6)
        body.append(poly(v.pts(nut), fill=BLUE[0]))
        body.append(poly(v.pts(rect(-1.5, T + 2.2, 1.5, T + 4.6)), fill=CARD))
        body += arrow([v.p(5.2, T + 4.6), v.p(5.2, T - 1.0)])
        return body
    # From above: the slot runs from the hole to the side; the nut slides in along it.
    top = View(14.0, at=(230, 200), c=(0.0, 0.0))
    body = [poly(top.pts(rect(-10.0, -8.0, 12.0, 8.0)), fill=GREY[1])]
    c = 5.8 / math.sqrt(3)
    void = [(13.0, -2.9), (13.0, 2.9), (-c / 2, 2.9), (-c, 0.0), (-c / 2, -2.9)]
    body.append(poly(top.pts(void), fill=CARD))
    body.append(circle(top.p(0, 0), R * top.s, fill="none", stroke=INK, width=THIN, extra=' stroke-dasharray="8 6"'))
    # The nut, 5.5 across its flats, which lie along the slot.
    cn = 5.5 / math.sqrt(3)
    nut = [(7.0 + cn, 0.0), (7.0 + cn / 2, 2.75), (7.0 - cn / 2, 2.75), (7.0 - cn, 0.0), (7.0 - cn / 2, -2.75), (7.0 + cn / 2, -2.75)]
    body.append(poly(top.pts(nut), fill=BLUE[0]))
    body.append(circle(top.p(7.0, 0.0), 1.5 * top.s, fill=CARD))
    body += arrow([top.p(10.5, -5.5), top.p(3.0, -5.5)])
    return body


# ---- patterns ----------------------------------------------------------------------------------

def pick_mark(at, size=16):
    x, y = at
    return [poly([(x - size, y), (x + size, y)], stroke=DIM, width=THIN, closed=False),
            poly([(x, y - size), (x, y + size)], stroke=DIM, width=THIN, closed=False),
            circle(at, size * 0.55, fill="none", stroke=DIM, width=THIN)]


def pattern_picture(kind):
    top = View(11.0, at=(256, 192), c=(0.0, 0.0))
    body = [poly(top.pts(rect(-18.0, -12.5, 18.0, 12.5)), fill=GREY[1])]
    if kind == "single":
        centres = [(0.0, 0.0)]
    elif kind == "grid":
        centres = [(x, y) for y in (-4.0, 4.0) for x in (-10.0, 0.0, 10.0)]
    else:
        centres = [(9.0 * math.cos(a), 9.0 * math.sin(a)) for a in [math.pi / 2 + k * math.pi / 3 for k in range(6)]]
        body.append(circle(top.p(0, 0), 9.0 * top.s, fill="none", stroke=GREY[2], width=THIN, extra=' stroke-dasharray="10 7"'))
    for c in centres:
        body.append(circle(top.p(*c), R * top.s, fill=CARD))
    if kind == "grid":
        body += dimension(top.p(-10.0, 8.6), top.p(0.0, 8.6))
    elif kind == "circle":
        body += dimension(top.p(0, 0), top.p(9.0 * math.cos(-math.pi / 6), 9.0 * math.sin(-math.pi / 6)))
    body += pick_mark(top.p(0, 0))
    return body


# ---- what carries a hole over a pocket that opens downwards --------------------------------------

def octagon(r):
    corner = r / math.cos(math.pi / 8)
    return [(corner * math.cos(math.pi / 8 + k * math.pi / 4), corner * math.sin(math.pi / 8 + k * math.pi / 4)) for k in range(8)]


def bridges_picture(kind):
    v = View(13.0, at=(256, 178), c=(0.0, 6.0))
    cb_top = 3.6
    if kind == "layers":
        # Close in, the four layers drawn 0.5 mm thick each (they are one layer, 0.2 mm, each) so
        # they show; under it, the first three seen from below: a slot, a square, an octagon.
        z = View(19.0, at=(256, 168), c=(0.0, 3.6))
        layer = 0.5
        top_of = cb_top + 4 * layer
        void = mirrored([(3.35, 0), (3.35, cb_top), (R, cb_top), (R, 7.2)])
        body = section(z, [void], half=9.0, t=7.2)
        for k in range(4):
            y0, y1 = cb_top + layer * k, cb_top + layer * (k + 1)
            inset = [3.35, 2.6, 2.2, 1.95][k]
            body.append(poly(z.pts(rect(-inset, y0, -R, y1)), fill=BLUE[0], width=1.6))
            body.append(poly(z.pts(rect(R, y0, inset, y1)), fill=BLUE[0], width=1.6))
        body.append(text((z.p(6.6, top_of)[0], z.p(6.6, top_of)[1] + 10), "4 layers", size=26))
        s, y = 8.0, 330
        for i, name in enumerate(["slot", "square", "octagon"]):
            cx = 140 + i * 116
            body.append(poly([(cx - 4.2 * s, y - 4.2 * s), (cx + 4.2 * s, y - 4.2 * s), (cx + 4.2 * s, y + 4.2 * s), (cx - 4.2 * s, y + 4.2 * s)], fill=GREY[1], width=2.5))
            body.append(circle((cx, y), 3.35 * s, fill=BLUE[0], width=2.5))
            turn = math.radians(45)
            spin = lambda pts: [(x * math.cos(turn) - yy * math.sin(turn), x * math.sin(turn) + yy * math.cos(turn)) for x, yy in pts]  # noqa: E731
            if name == "slot":
                chord = math.sqrt(3.35 ** 2 - R ** 2)
                strip = [(-chord, -R), (chord, -R)] + [(3.35 * math.cos(a), 3.35 * math.sin(a)) for a in [math.asin(-R / 3.35) + (2 * math.asin(R / 3.35)) * i / 12 for i in range(13)]]
                strip += [(-chord, R)] + [(-3.35 * math.cos(a), -3.35 * math.sin(a)) for a in [math.asin(-R / 3.35) + (2 * math.asin(R / 3.35)) * i / 12 for i in range(13)]]
                body.append(poly([(cx + x * s, y - yy * s) for x, yy in spin(strip)], fill=CARD, width=2.5))
            elif name == "square":
                body.append(poly([(cx + x * s, y - yy * s) for x, yy in spin([(-R, -R), (R, -R), (R, R), (-R, R)])], fill=CARD, width=2.5))
            else:
                body.append(poly([(cx + x * s, y - yy * s) for x, yy in octagon(R)], fill=CARD, width=2.5))
        return body
    if kind == "sacrificial":
        void = [mirrored([(3.35, 0), (3.35, cb_top)]), mirrored([(R, cb_top + 0.4), (R, T)])]
        body = section(v, void, half=11.0)
        body.append(poly(v.pts(rect(-3.35, cb_top, 3.35, cb_top + 0.4)), fill=BLUE[0], width=2.5))
        body += arrow([v.p(6.5, cb_top + 5.5), v.p(0.8, cb_top + 0.6)])
        body.append(text((v.p(0, 0)[0], 360), "drill out", size=30))
        return body
    # None: the hole hangs over the pocket: its edges sag.
    void = mirrored([(3.35, 0), (3.35, cb_top), (R, cb_top), (R, T)])
    body = section(v, [void], half=11.0)
    for sx in (-1, 1):
        sag = [v.p(sx * (R + 0.05 + 1.5 * i / 8), cb_top - 0.9 * math.sin(math.pi * i / 8)) for i in range(9)]
        body.append(poly(sag, stroke=DIM, width=THIN + 1, closed=False))
    body.append(text((v.p(0, 0)[0], 360), "needs support", size=30))
    return body


# ---- all of them -------------------------------------------------------------------------------

def pictures():
    out = {}
    for kind, title in [("clearance", "Clearance hole"), ("counterbore", "Counterbore"), ("countersink", "Countersink"), ("insert", "Heat-set insert pocket"),
                        ("nut", "Nut trap"), ("pilot", "Pilot for a self-tapping screw"), ("tapped", "Printed thread"), ("slot", "Slot")]:
        out[f"type-{kind}"] = card(hole_type(kind), title)
    for kind, title in [("socket", "Socket head"), ("button", "Button head"), ("pan", "Pan head")]:
        out[f"head-{kind}"] = card(head_picture(kind), title)
    for kind, title in [("iso10642", "Countersunk socket head"), ("iso7046", "Countersunk cross-recess head")]:
        out[f"head-{kind}"] = card(countersunk_picture(kind), title)
    for kind, title in [("iso4032", "Hex nut"), ("iso4035", "Thin hex nut"), ("din985", "Nylon-insert lock nut"), ("din562", "Thin square nut"), ("din557", "Square nut")]:
        out[f"nut-{kind}"] = card(nut_picture(kind), title)
    for kind, title in [("face", "A nut pressed in from the face"), ("slot", "A nut slid in from the side")]:
        out[f"entry-{kind}"] = card(entry_picture(kind), title)
    for kind, title in [("single", "One hole at each pick"), ("grid", "A grid round the pick"), ("circle", "A circle round the pick")]:
        out[f"pattern-{kind}"] = card(pattern_picture(kind), title)
    for kind, title in [("layers", "Bridge layers over the pocket"), ("sacrificial", "One layer to drill out"), ("none", "No bridges")]:
        out[f"bridges-{kind}"] = card(bridges_picture(kind), title)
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
    made = {k: v for k, v in pictures().items() if not names or k in names}
    for name, svg in made.items():
        src = WORK / f"{name}.svg"
        src.write_text(svg, encoding="utf-8")
        subprocess.run([exe, str(src), "--export-type=png", f"--export-filename={OUT / f'{name}.png'}", f"--export-width={W}"],
                       check=True, capture_output=True)
    print(f"wrote {len(made)} picture{'' if len(made) == 1 else 's'} to {OUT}")


if __name__ == "__main__":
    main(sys.argv[1:])
