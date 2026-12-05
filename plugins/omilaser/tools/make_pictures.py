#!/usr/bin/env python3
"""Draws the pictures OmiLaser's forms show beside the options of a choice (pictures/*.png, named by
the options' `x-solidcraft-image`): sheet parts on a light card, 512 x 384, in the Omi plugins'
palette, which reads on SolidCraft's light and dark dialogs. Each is written as SVG to
target/pictures/omilaser/ and turned into PNG by Inkscape (on the PATH, or named by INKSCAPE).

Sheet is a pale plywood tone, what the option is about strong blue, cut lines red and score lines
blue as a laser program shows them, sizes and arrows orange. Boxes are drawn in SolidCraft's icon
projection (x right and down, y left and down, z up).
usage: python3 tools/make_pictures.py [name ...]"""
import math
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
OUT = HERE.parent / "pictures"
WORK = HERE.parents[2] / "target" / "pictures" / "omilaser"
W, H = 512, 384
CARD, EDGE = "#f4f6f9", "#c3cdd9"
INK = "#34465b"
SHEET = ("#ecd9b4", "#d9bf8e", "#c4a56f")      # top, left-facing and right-facing faces
SUBJECT = ("#b9ddf8", "#328bd3", "#236ead")
GREY = ("#e2e8ef", "#b8c3cf", "#8e9faf")
CUT, SCORE, FILL = "#d1495b", "#3b6fd6", "#2b2f36"
METAL = "#8e9faf"
DIM = "#c2410c"
FONT = "Segoe UI Semibold, Segoe UI, Arial, sans-serif"
LINE, THIN = 3.0, 2.0
C30 = math.sqrt(3) / 2


# ---- SVG -----------------------------------------------------------------------------------------

def num(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def card(body, title):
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


def rings(outer, holes, fill, stroke=INK, width=LINE):
    d = " ".join("M" + " L".join(f"{num(x)} {num(y)}" for x, y in r) + "Z" for r in [outer, *holes])
    return f'<path d="{d}" fill="{fill}" fill-rule="evenodd" stroke="{stroke}" stroke-width="{num(width)}" stroke-linejoin="round"/>'


def rect(x0, y0, x1, y1, fill, stroke=INK, width=LINE, r=0, extra=""):
    x, y = min(x0, x1), min(y0, y1)
    s = f' stroke="{stroke}" stroke-width="{num(width)}" stroke-linejoin="round"' if stroke else ""
    return f'<rect x="{num(x)}" y="{num(y)}" width="{num(abs(x1 - x0))}" height="{num(abs(y1 - y0))}" rx="{num(r)}" fill="{fill}"{s}{extra}/>'


def circle(c, r, fill="none", stroke=INK, width=LINE, extra=""):
    s = f' stroke="{stroke}" stroke-width="{num(width)}"' if stroke else ""
    return f'<circle cx="{num(c[0])}" cy="{num(c[1])}" r="{num(r)}" fill="{fill}"{s}{extra}/>'


def text(at, words, size=26, fill=DIM, anchor="middle", halo=True):
    ring = f' stroke="{CARD}" stroke-width="6" stroke-linejoin="round" paint-order="stroke"' if halo else ""
    return (f'<text x="{num(at[0])}" y="{num(at[1])}" font-family="{FONT}" font-weight="600" font-size="{size}" '
            f'fill="{fill}" text-anchor="{anchor}"{ring}>{words}</text>')


def label(words, size=28):
    return text((W / 2, 44), words, size=size)


def line(a, b, colour=INK, width=THIN, extra=""):
    return poly([a, b], stroke=colour, width=width, closed=False, extra=extra)


def dashed_line(a, b, colour=DIM, width=1.6):
    return line(a, b, colour, width, ' stroke-dasharray="6 5"')


def shifted(pts, dx=0.0, dy=0.0):
    return [(x + dx, y + dy) for x, y in pts]


def head(tip, towards, colour=DIM, size=14.0):
    dx, dy = tip[0] - towards[0], tip[1] - towards[1]
    n = math.hypot(dx, dy)
    ux, uy = dx / n, dy / n
    back = (tip[0] - ux * size, tip[1] - uy * size)
    w = size * 0.42
    return poly([tip, (back[0] - uy * w, back[1] + ux * w), (back[0] + uy * w, back[1] - ux * w)], fill=colour, stroke=colour, width=1.5)


def arrow(a, b, colour=DIM, width=3.0):
    n = math.hypot(b[0] - a[0], b[1] - a[1])
    stop = (b[0] - (b[0] - a[0]) / n * 12, b[1] - (b[1] - a[1]) / n * 12)
    return [line(a, stop, colour, width), head(b, a, colour, 15)]


def fingers_edge(x0, x1, y, depth, n, start_out, horizontal=True):
    """A run of an outline along an edge from x0 to x1 at y: n segments, alternately out by depth
    (up for a negative depth) and in, starting out when `start_out`."""
    pts = []
    w = (x1 - x0) / n
    for k in range(n):
        out = (k % 2 == 0) == start_out
        yy = y + (depth if out else 0.0)
        a, b = x0 + k * w, x0 + (k + 1) * w
        pts += [(a, yy), (b, yy)] if horizontal else [(yy, a), (yy, b)]
    return pts


# ---- isometric boxes -----------------------------------------------------------------------------

class Iso:
    """SolidCraft's icon projection, scaled and placed on the card."""

    def __init__(self, k, at):
        self.k, self.at = k, at

    def p(self, x, y, z):
        return (self.at[0] + self.k * (x - y) * C30, self.at[1] + self.k * ((x + y) / 2 - z))

    def slab(self, lo, hi, roles=SHEET, stroke=INK, width=2.0):
        """A box from lo to hi: its three faces seen from +x +y +z."""
        (x0, y0, z0), (x1, y1, z1) = lo, hi
        top = [self.p(x0, y0, z1), self.p(x1, y0, z1), self.p(x1, y1, z1), self.p(x0, y1, z1)]
        left = [self.p(x0, y1, z0), self.p(x1, y1, z0), self.p(x1, y1, z1), self.p(x0, y1, z1)]
        right = [self.p(x1, y0, z0), self.p(x1, y1, z0), self.p(x1, y1, z1), self.p(x1, y0, z1)]
        return [poly(left, roles[1], stroke, width), poly(right, roles[2], stroke, width), poly(top, roles[0], stroke, width)]


def depth(lo, hi):
    return (lo[0] + hi[0]) / 2 + (lo[1] + hi[1]) / 2 + (lo[2] + hi[2]) / 2


def draw(iso, slabs):
    """Slabs (lo, hi, roles) painted far to near."""
    out = []
    for lo, hi, roles in sorted(slabs, key=lambda s: depth(s[0], s[1])):
        out += iso.slab(lo, hi, roles)
    return out


def box_slabs(x, y, z, t, top=False, front_to=None, sides_to=None, back_to=None, roles=SHEET):
    """A plain box's panels as slabs: floor, back, left, then right and front (near), each `t` thick."""
    front_to = z if front_to is None else front_to
    sides_to = z if sides_to is None else sides_to
    back_to = z if back_to is None else back_to
    s = [((0, 0, 0), (x, y, t), roles),
         ((0, 0, 0), (x, t, back_to), roles),          # the far wall, along x at y = 0
         ((0, 0, 0), (t, y, sides_to), roles),         # the far side, at x = 0
         ((x - t, 0, 0), (x, y, sides_to), roles),     # the near side, +x
         ((0, y - t, 0), (x, y, front_to), roles)]     # the near wall, +y
    if top:
        s.append(((0, 0, z - t), (x, y, z), roles))
    return s


# ---- the test pieces -----------------------------------------------------------------------------

def kerf_comb(x0=86, y0=100, s=4.6):
    """The comb: a frame, ten strips, its vernier."""
    out = [rect(x0, y0, x0 + 76 * s, y0 + 38 * s, SHEET[0], INK, LINE, 6)]
    wx0, wy0 = x0 + 8 * s, y0 + 12 * s
    out.append(rect(wx0, wy0, wx0 + 60 * s, wy0 + 20 * s, "#f7ecd6", CUT, 2.5))
    for k in range(1, 10):
        x = wx0 + 5 * k * s
        out.append(line((x, wy0), (x, wy0 + 20 * s), CUT, 2.5))
    zero = wx0 + 58.5 * s
    for i in range(14):
        x = zero - i * s
        out.append(line((x, wy0 - 2), (x, wy0 - (10 if i % 5 == 0 else 6)), SCORE, 1.8))
    for j in range(11):
        x = zero - 0.9 * j * s
        out.append(line((x, wy0 + 2), (x, wy0 + (10 if j % 5 == 0 else 6)), SCORE, 1.8))
    return out


def fit_ladder(x0=56, y0=110, s=3.3):
    out = []
    bar = [(x0, y0)]
    for i in range(9):
        cx = x0 + 8 * s + 12 * s * (i + 0.5)
        w = (3.0 + (i - 4) * 0.05 * 6) * s
        bar += [(cx - w / 2, y0), (cx - w / 2, y0 + 12 * s), (cx + w / 2, y0 + 12 * s), (cx + w / 2, y0)]
    bar += [(x0 + 124 * s, y0), (x0 + 124 * s, y0 + 28 * s), (x0, y0 + 28 * s)]
    out.append(poly(bar, SHEET[0], INK, LINE))
    out.append(text((x0 + 62 * s, y0 + 24 * s), "2.80 … 3.20", 20, SCORE))
    ty = y0 + 40 * s
    tabs = [(x0, ty + 24 * s), (x0, ty + 10 * s)]
    for j in range(7):
        cx = x0 + 8 * s + 12 * s * (j + 0.5)
        w = (6 - 0.25 * j) * s
        tabs += [(cx - w / 2, ty + 10 * s), (cx - w / 2, ty), (cx + w / 2, ty), (cx + w / 2, ty + 10 * s)]
    tabs += [(x0 + 100 * s, ty + 10 * s), (x0 + 100 * s, ty + 24 * s)]
    out.append(poly(tabs, SUBJECT[0], INK, LINE))
    return out


def hole_gauge(x0=126, y0=76, s=2.6):
    out = [rect(x0, y0, x0 + 104 * s, y0 + 90 * s, SHEET[0], INK, LINE, 6)]
    col = lambda k: x0 + (22 + 18 * k) * s
    for r, pin in enumerate([2, 3, 4]):
        y = y0 + (14 + 12 * r) * s
        for k, o in enumerate([-0.1, -0.05, 0, 0.05, 0.1]):
            out.append(circle((col(k), y), (pin + o * 4) / 2 * s, CARD, CUT, 2))
    y = y0 + 50 * s
    for k, d in enumerate([3.2, 3.4, 3.6]):
        out.append(circle((col(k), y), d / 2 * s, CARD, CUT, 2))
    y = y0 + 68 * s
    for k, d in enumerate([6, 7, 8, 10, 13]):
        out.append(circle((col(k), y), d / 2 * s, CARD, CUT, 2))
    return out


def meshing(left, right, y0, y1, depth, n, gap):
    """Two plates side by side, the left one's fingers along its right edge facing the right one's
    in between: the left from x `left` to its edge, the right from its edge to x `right`."""
    mid = (left + right) / 2
    ea, eb = mid - gap / 2 - depth, mid + gap / 2 + depth
    a = [(left, y0), (ea, y0)] + fingers_edge(y0, y1, ea, depth, n, True, horizontal=False) + [(ea, y1), (left, y1)]
    b = [(right, y0), (right, y1), (eb, y1)] + fingers_edge(y1, y0, eb, -depth, n, n % 2 == 0, horizontal=False) + [(eb, y0)]
    return a, b


def joint_pair():
    """Plate A's three fingers facing plate B's two, pushed together."""
    a, b = meshing(78, 434, 100, 290, 18, 5, 40)
    out = [poly(a, SHEET[0], INK, LINE), poly(b, SUBJECT[0], INK, LINE)]
    out += arrow((150, 326), (214, 326)) + arrow((362, 326), (298, 326))
    return out


def engrave_grid(x0=150, y0=84, s=3.4):
    out = [rect(x0, y0, x0 + 68 * s, y0 + 65 * s, SHEET[0], INK, LINE, 6)]
    for c in range(5):
        for r in range(5):
            x, y = x0 + (16 + 10 * c) * s, y0 + (9 + 10 * r) * s
            shade = 0.15 + 0.17 * c + 0.05 * (4 - r)
            g = int(255 * (1 - min(0.95, shade)))
            out.append(rect(x, y, x + 8 * s, y + 8 * s, f"#{g:02x}{int(g * 0.9):02x}{int(g * 0.75):02x}", INK, 1.5))
    return out


def piece(kind):
    if kind == "kerf":
        return [label("Ten strips cut as drawn: read ten kerfs")] + kerf_comb() + [text((W / 2, 330), "push left, read the vernier", 22)]
    if kind == "fits":
        return [label("Slots round the sheet, tabs less play")] + fit_ladder()
    if kind == "holes":
        return [label("Pins, M3 and bearing seats")] + hole_gauge()
    if kind == "joint":
        return [label("A finger-joint pair at your play")] + joint_pair()
    if kind == "engrave":
        return [label("Power across, speed down")] + engrave_grid() + [text((W / 2, 340), "20 %  …  100 %", 22)]
    # All of them, small.
    out = [label("Every test piece, one job")]
    out += kerf_comb(30, 86, 2.4) + hole_gauge(250, 70, 1.6) + engrave_grid(250, 230, 1.6)
    out += [rect(30, 212, 210, 240, SHEET[0], INK, 2.5, 3), rect(30, 256, 160, 276, SUBJECT[0], INK, 2.5, 3)]
    out += [rect(30, 292, 100, 340, SHEET[0], INK, 2.5, 3), rect(112, 292, 182, 340, SHEET[0], INK, 2.5, 3)]
    return out


# ---- plates --------------------------------------------------------------------------------------

def grid_plate(x0, y0, cols, rows, p, hole_r, fill=SHEET[0], skip=lambda c: False):
    out = [rect(x0, y0, x0 + cols * p, y0 + rows * p, fill, INK, LINE, 8)]
    for j in range(rows):
        for i in range(cols):
            c = (x0 + (i + 0.5) * p, y0 + (j + 0.5) * p)
            if not skip(c):
                out.append(circle(c, hole_r, CARD, CUT, 2))
    return out


def plate(kind):
    if kind == "grid":
        x0, y0, p = 106, 112, 30
        out = [label("Holes on the grid, a pitch apart")] + grid_plate(x0, y0, 10, 6, p, 6.5)
        a, b = x0 + p / 2, x0 + p * 1.5
        out += [dashed_line((a, y0 + p / 2 - 9), (a, 86)), dashed_line((b, y0 + p / 2 - 9), (b, 86))]
        out += [line((a - 30, 94), (b + 30, 94), DIM, 3), head((a, 94), (a - 30, 94)), head((b, 94), (b + 30, 94))]
        out.append(text((b + 38, 101), "pitch", 22, DIM, "start"))
        return out
    if kind == "deck":
        servo = (126, 170, 226, 220)
        slots = [(296, 124, 386, 136), (296, 254, 386, 266)]
        keep = [servo] + slots
        inside = lambda c: any(x0 - 10 < c[0] < x1 + 10 and y0 - 10 < c[1] < y1 + 10 for x0, y0, x1, y1 in keep)
        out = [label("A servo's cut-out and strap slots")] + grid_plate(86, 84, 12, 8, 28.3, 6, skip=inside)
        out.append(rect(*servo, CARD, CUT, 2.5, 3))
        out += [circle((112, 195), 5, CARD, CUT, 2), circle((240, 195), 5, CARD, CUT, 2)]
        for s in slots:
            out.append(rect(*s, CARD, CUT, 2.5, 3))
        out.append(rect(300, 150, 382, 240, "#5b6b7d", INK, 2, 6))
        out.append(text((341, 202), "LiPo", 20, CARD, halo=False))
        return out
    if kind == "gasket":
        out = [label("A face's outline, grown past its edge")]
        out.append(rings([(124, 82), (388, 82), (388, 306), (124, 306)], [], SHEET[0], INK, LINE))
        out += [circle(c, 9, CARD, CUT, 2.5) for c in ((182, 136), (330, 136), (182, 252), (330, 252))]
        out.append(circle((256, 194), 40, CARD, CUT, 2.5))
        out.append(rect(154, 112, 358, 276, "none", SUBJECT[2], 3, 4, ' stroke-dasharray="10 7"'))
        out += arrow((316, 330), (358, 330)) + arrow((430, 330), (388, 330))
        out += [dashed_line((358, 278), (358, 340)), dashed_line((388, 308), (388, 340))]
        out.append(text((438, 337), "offset", 20, DIM, "start"))
        out.append(text((256, 296), "the face", 18, SUBJECT[2], halo=False))
        return out
    # A Lexan body's side, and the card template that traces its trim line.
    out = [label("Traced on Lexan, never lasered")]
    body = [(92, 268), (110, 206), (170, 176), (240, 156), (350, 156), (420, 186), (458, 236), (464, 268)]
    out.append(poly(body, "#dde6ee", "#8e9faf", 3))
    for cx in (162, 400):
        out.append(circle((cx, 270), 34, CARD, "#8e9faf", 3))
    card_shape = shifted(body, -34, -36)
    out.append(poly(card_shape, SHEET[0], INK, LINE))
    out.append(poly(card_shape, "none", CUT, 2.5))
    out.append(text((236, 210), "card template", 20, SCORE, halo=False))
    return out


def template(kind):
    shape = [(140, 270), (150, 200), (190, 160), (260, 140), (330, 160), (370, 200), (380, 270)]
    arch = [(200, 270), (210, 236), (256, 220), (302, 236), (312, 270)]
    if kind == "window":
        out = [label("A frame: trace inside the window")]
        out.append(rings([(96, 100), (424, 100), (424, 320), (96, 320)], [shape + arch[::-1]], SHEET[0], INK, LINE))
        out.append(poly(shape + arch[::-1], "none", CUT, 2.5))
        return out
    out = [label("The shape: trace round it")]
    out.append(poly(shape + arch[::-1], SHEET[0], INK, LINE))
    out.append(poly(shape + arch[::-1], "none", CUT, 2.5))
    out.append(text((260, 230), "TEMPLATE", 20, SCORE))
    return out


# ---- boxes ---------------------------------------------------------------------------------------

def style(kind):
    """A box's corner, its two walls and its floor apart a little: how they join."""
    if kind == "tslot":
        out = [label("A captive nut in a T-slot, screwed")]
        out.append(rect(110, 90, 410, 220, SHEET[0], INK, LINE))
        slot = [(240, 220), (240, 172), (222, 172), (222, 146), (290, 146), (290, 172), (272, 172), (272, 220)]
        out.append(poly(slot, CARD, CUT, 2.5))
        out.append(rect(110, 220, 410, 248, SUBJECT[0], INK, LINE))
        out.append(rect(249, 142, 263, 248, "#a3adb8", INK, 2))
        out.append(rect(236, 248, 276, 260, "#a3adb8", INK, 2))
        out.append(rect(228, 151, 284, 167, METAL, INK, 2))
        out.append(text((256, 300), "a screw through the floor", 20))
        out.append(text((256, 326), "into a nut held in the wall", 20))
        return out
    if kind == "tab":
        # A wall seen from outside: fingers up its sides for the corners, the floor's tabs showing
        # through closed slots a sheet up from its bottom edge.
        out = [label("The floor's tabs through the walls")]
        wall = ([(118, 96), (394, 96)] + fingers_edge(96, 290, 394, 14, 7, True, horizontal=False)
                + [(394, 290), (118, 290)] + fingers_edge(290, 96, 118, -14, 7, True, horizontal=False))
        out.append(poly(wall, SHEET[0], INK, LINE))
        out.append(dashed_line((118, 254), (394, 254), INK))
        out.append(dashed_line((118, 272), (394, 272), INK))
        for k in range(4):
            x = 140 + 64 * k
            out.append(rect(x, 254, x + 40, 272, SUBJECT[1], INK, 2))
        out.append(text((256, 330), "the floor a sheet up from the bottom", 20))
        return out
    out = [label("Fingers at every joint")]
    a, b = meshing(70, 442, 92, 300, 22, 7, 44)
    out += [poly(a, SHEET[0], INK, LINE), poly(b, SUBJECT[0], INK, LINE)]
    out += arrow((150, 334), (220, 334)) + arrow((362, 334), (292, 334))
    return out


def lid(kind):
    iso = Iso(1.9, (256, 178))
    x, y, z, t = 80.0, 56.0, 40.0, 3.0
    if kind == "closed":
        return [label("A top joined like the floor")] + draw(iso, box_slabs(x, y, z, t, top=True))
    if kind == "lift":
        s = box_slabs(x, y, z - 4, t)
        s += [((0, 0, z + 12), (x, y, z + 12 + t), SUBJECT), ((t + 1, t + 1, z + 12 - t), (x - t - 1, y - t - 1, z + 12), SUBJECT)]
        return [label("Lifted off; a lip locates it")] + draw(iso, s)
    if kind == "slide":
        s = box_slabs(x, y, z, t, front_to=z - 8)
        s.append(((0, 30, z - 8), (x, y + 30, z - 8 + t), SUBJECT))
        return [label("Slides in over a lowered front")] + draw(iso, s) + arrow(iso.p(x / 2, y + 44, z), iso.p(x / 2, y + 10, z))
    if kind == "hinge":
        # The back wall carried on up, open: rows of slits where it bends over into the lid.
        iso = Iso(1.45, (262, 202))
        s = box_slabs(x, y, z, t, back_to=z + 50)
        out = [label("The back bends over into the lid")] + draw(iso, s)
        for k in range(6):
            zz = z + 3 + k * 2.6
            for x0 in ((3, 29, 55) if k % 2 == 0 else (0, 16, 42, 68)):
                out.append(line(iso.p(x0, t, zz), iso.p(min(x0 + 22, x), t, zz), CUT, 1.6))
        return out
    return [label("An open tray")] + draw(iso, box_slabs(x, y, z, t))


def pictures():
    out = {}
    for k, title in (("all", "All of them"), ("kerf", "Kerf comb"), ("fits", "Fit ladder"), ("holes", "Hole gauge"), ("joint", "Finger-joint pair"), ("engrave", "Engraving grid")):
        out[f"piece-{k}"] = card(piece(k), title)
    for k, title in (("grid", "Grid plate"), ("deck", "Deck"), ("gasket", "Gasket or pad"), ("template", "Trim template")):
        out[f"plate-{k}"] = card(plate(k), title)
    for k, title in (("outline", "The shape"), ("window", "A window")):
        out[f"template-{k}"] = card(template(k), title)
    for k, title in (("finger", "Finger joints"), ("tab", "Tab and slot"), ("tslot", "T-slot, screwed")):
        out[f"box-{k}"] = card(style(k), title)
    for k, title in (("open", "No lid"), ("closed", "Closed top"), ("lift", "Lift-off lid"), ("slide", "Sliding lid"), ("hinge", "Living-hinge lid")):
        out[f"lid-{k}"] = card(lid(k), title)
    # Gear plate's and Engrave jig's choices, drawn with these helpers.
    import gear_jig_pictures
    out.update(gear_jig_pictures.pictures(sys.modules[__name__]))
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
        subprocess.run([exe, str(src), "--export-type=png", f"--export-filename={OUT / f'{name}.png'}", f"--export-width={W}"], check=True, capture_output=True)
    print(f"wrote {len(made)} picture{'' if len(made) == 1 else 's'} to {OUT}")


if __name__ == "__main__":
    main(sys.argv[1:])
