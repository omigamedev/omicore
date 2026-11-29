#!/usr/bin/env python3
"""Draws the pictures OmiMold's forms show beside the options of a choice (pictures/*.png, named by
the options' `x-solidcraft-image`): sections through the moulds on a light card, 512 x 384, in
OmiGears' palette, which reads on SolidCraft's light and dark dialogs. Each is written as SVG to
target/pictures/omimold/ and turned into PNG by Inkscape (on the PATH, or named by INKSCAPE).

The mould's pieces are grey (each piece its own shade), the casting pale blue, what the option is
about strong blue, silicone pale green, and the parting, the pull and sizes orange. The pictures of
one choice are drawn at one scale, so that they compare.
usage: python3 tools/make_pictures.py [name ...]"""
import importlib.util
import math
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True


def load(name, path):
    """A module from its file, under a name of its own (OmiMold's tools have files of the same
    names as OmiGears')."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


icons = load("omigears_make_icons", HERE.parents[1] / "omigears" / "tools" / "make_icons.py")

OUT = HERE.parent / "pictures"
WORK = HERE.parents[2] / "target" / "pictures" / "omimold"
W, H = 512, 384
CARD, EDGE = "#f4f6f9", "#c3cdd9"
INK = icons.INK
GREY, BLUE = icons.PASSIVE, icons.ACTIVE
TOP, BOTTOM, THIRD = "#cfd7e0", "#b8c3cf", "#a3b0be"   # the pieces' shades
CAST = BLUE[0]                                        # the casting, or the master
SUBJECT = BLUE[1]                                     # what the option is about
SILICONE = "#cde8d6"
METAL = "#8e9faf"
DIM = "#c2410c"
FONT = "Segoe UI Semibold, Segoe UI, Arial, sans-serif"
LINE, THIN, ARROW = 4.0, 3.0, 16.0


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
    """A shape with holes: its outline and each hole's, filled even-odd."""
    d = " ".join("M" + " L".join(f"{num(x)} {num(y)}" for x, y in r) + "Z" for r in [outer, *holes])
    return f'<path d="{d}" fill="{fill}" fill-rule="evenodd" stroke="{stroke}" stroke-width="{num(width)}" stroke-linejoin="round"/>'


def rect(x0, y0, x1, y1, fill, stroke=INK, width=LINE, r=0, extra=""):
    x, y = min(x0, x1), min(y0, y1)
    s = f' stroke="{stroke}" stroke-width="{num(width)}" stroke-linejoin="round"' if stroke else ""
    return f'<rect x="{num(x)}" y="{num(y)}" width="{num(abs(x1 - x0))}" height="{num(abs(y1 - y0))}" rx="{num(r)}" fill="{fill}"{s}{extra}/>'


def circle(c, r, fill="none", stroke=INK, width=LINE, extra=""):
    s = f' stroke="{stroke}" stroke-width="{num(width)}"' if stroke else ""
    return f'<circle cx="{num(c[0])}" cy="{num(c[1])}" r="{num(r)}" fill="{fill}"{s}{extra}/>'


def text(at, words, size=30, fill=DIM, anchor="middle"):
    return (f'<text x="{num(at[0])}" y="{num(at[1])}" font-family="{FONT}" font-weight="600" font-size="{size}" '
            f'fill="{fill}" text-anchor="{anchor}" stroke="{CARD}" stroke-width="6" stroke-linejoin="round" '
            f'paint-order="stroke">{words}</text>')


def head(tip, towards, colour=DIM, size=ARROW):
    dx, dy = tip[0] - towards[0], tip[1] - towards[1]
    n = math.hypot(dx, dy)
    ux, uy = dx / n, dy / n
    back = (tip[0] - ux * size, tip[1] - uy * size)
    w = size * 0.42
    return poly([tip, (back[0] - uy * w, back[1] + ux * w), (back[0] + uy * w, back[1] - ux * w)], fill=colour, stroke=colour, width=1.5)


def dimension(a, b, colour=DIM):
    n = math.hypot(b[0] - a[0], b[1] - a[1])
    ux, uy = (b[0] - a[0]) / n, (b[1] - a[1]) / n
    inner = ((a[0] + ux * ARROW * 0.9, a[1] + uy * ARROW * 0.9), (b[0] - ux * ARROW * 0.9, b[1] - uy * ARROW * 0.9))
    return [poly(list(inner), stroke=colour, width=THIN, closed=False), head(a, b, colour), head(b, a, colour)]


def arrow(pts, colour=DIM, width=THIN + 1):
    end, before = pts[-1], pts[-2]
    n = math.hypot(end[0] - before[0], end[1] - before[1])
    stop = (end[0] - (end[0] - before[0]) / n * ARROW * 0.9, end[1] - (end[1] - before[1]) / n * ARROW * 0.9)
    return [poly(pts[:-1] + [stop], stroke=colour, width=width, closed=False), head(end, before, colour, ARROW * 1.15)]


def dashed(a, b, colour=DIM, width=THIN):
    return poly([a, b], stroke=colour, width=width, closed=False, extra=' stroke-dasharray="10 7"')


def label(words, size=30):
    """The option's gist, along the card's top."""
    return text((W / 2, 46), words, size=size)


# ---- shapes --------------------------------------------------------------------------------------

def arc(c, r, a0, a1, n=32, ry=None):
    """Points along an arc (an ellipse's when ry is given) from a0 to a1, degrees, y down."""
    ry = r if ry is None else ry
    return [(c[0] + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), c[1] - ry * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def clip_y(pts, y, above):
    """The part of a closed outline above (or below) the line at height y, closed along it."""
    out = []
    for i, p in enumerate(pts):
        q = pts[(i + 1) % len(pts)]
        keep_p = p[1] <= y if above else p[1] >= y
        keep_q = q[1] <= y if above else q[1] >= y
        if keep_p:
            out.append(p)
        if keep_p != keep_q:
            t = (y - p[1]) / (q[1] - p[1])
            out.append((p[0] + t * (q[0] - p[0]), y))
    return out


def clip_x(pts, x, left):
    """The part of a closed outline left (or right) of the line at x, closed along it."""
    out = []
    for i, p in enumerate(pts):
        q = pts[(i + 1) % len(pts)]
        keep_p = p[0] <= x if left else p[0] >= x
        keep_q = q[0] <= x if left else q[0] >= x
        if keep_p:
            out.append(p)
        if keep_p != keep_q:
            t = (x - p[0]) / (q[0] - p[0])
            out.append((x, p[1] + t * (q[1] - p[1])))
    return out


def shifted(pts, dx=0.0, dy=0.0):
    return [(x + dx, y + dy) for x, y in pts]


# The mould sections: a block 300 wide, parted at PY, round a casting.
BX0, BX1, BY0, BY1, PY = 106.0, 406.0, 84.0, 344.0, 214.0
CX = (BX0 + BX1) / 2


def lens(cx=CX, cy=PY, rx=96.0, ry=52.0):
    """The casting's section: widest at its middle."""
    return arc((cx, cy), rx, 0, 360, 72, ry)[:-1]


def humps(cx=CX, cy=PY):
    """A casting with two high points, the left one the higher."""
    pts = arc((cx, cy), 100, 180, 360, 36, 40)[:-1]                       # the underside, left to right
    pts += [(cx + 100, cy), (cx + 96, cy - 26)]
    pts += arc((cx + 52, cy - 30), 42, 0, 180, 18, 28)[1:]                # the right hump
    pts += [(cx + 6, cy - 34), (cx - 6, cy - 34)]
    pts += arc((cx - 52, cy - 40), 44, 0, 180, 18, 42)[1:]                # the left hump, higher
    pts += [(cx - 100, cy - 20)]
    return pts


def halves(cast, py=PY, gap=0.0, top=TOP, bottom=BOTTOM, x0=BX0, x1=BX1, y0=BY0, y1=BY1):
    """A two-piece mould round `cast`, the top lifted by `gap`: each piece a block less its half of
    the cavity, and the casting."""
    up = clip_y(cast, py, True)
    down = clip_y(cast, py, False)
    out = [rings([(x0, y0 - gap), (x1, y0 - gap), (x1, py - gap), (x0, py - gap)], [shifted(up, dy=-gap)], top),
           rings([(x0, py), (x1, py), (x1, y1), (x0, y1)], [down], bottom)]
    return out


def pull_arrows(x=BX1 + 40, y0=BY0 + 10, y1=BY1 - 10, py=PY):
    """Arrows beside the mould: the top pulls up, the bottom down."""
    return arrow([(x, py - 26), (x, y0)]) + arrow([(x, py + 26), (x, y1)])


# ---- parting -------------------------------------------------------------------------------------

def parting(kind):
    if kind == "face":
        # A casting with a flat back, lying on it: the parting runs in that face.
        cast = arc((CX, PY), 104, 0, 180, 40, 88)
        body = halves(cast)
        body.append(poly(cast, fill=CAST))
        body.append(dashed((BX0 - 20, PY), (BX1 + 20, PY)))
        body.append(text((CX, PY + 70), "its flat face", size=28))
        return body + [label("through a flat face")]
    cast = lens()
    py = PY - 30 if kind == "offset" else PY
    body = halves(cast, py)
    body.append(poly(cast, fill=CAST))
    if kind == "offset":
        body.append(poly([(CX - 96, PY), (CX + 96, PY)], stroke=INK, width=2, closed=False, extra=' stroke-dasharray="4 6"'))
        body += dimension((CX + 128, PY), (CX + 128, py))
    body.append(dashed((BX0 - 20, py), (BX1 + 20, py)))
    return body + [label("moved from the widest" if kind == "offset" else "where it is widest")]


# ---- pieces --------------------------------------------------------------------------------------

def pieces(n):
    """The mould's pieces drawn a little apart round their cavity, each pulled its way."""
    cast = lens()
    gap = 10.0
    up, down = clip_y(cast, PY, True), clip_y(cast, PY, False)
    body = []

    def piece(x0, x1, y0, y1, half, shade, dx, dy):
        hole = half
        if x0 > BX0:
            hole = clip_x(hole, x0, False)
        if x1 < BX1:
            hole = clip_x(hole, x1, True)
        body.append(rings(shifted([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], dx, dy), [shifted(hole, dx, dy)], shade))

    if n == 2:
        piece(BX0, BX1, BY0, PY, up, TOP, 0, -gap)
        piece(BX0, BX1, PY, BY1, down, BOTTOM, 0, gap)
    else:
        piece(BX0, CX, PY, BY1, down, BOTTOM, -gap, gap)
        piece(CX, BX1, PY, BY1, down, THIRD, gap, gap)
        if n == 3:
            piece(BX0, BX1, BY0, PY, up, TOP, 0, -gap)
        else:
            piece(BX0, CX, BY0, PY, up, TOP, -gap, -gap)
            piece(CX, BX1, BY0, PY, up, THIRD, gap, -gap)
    if n in (2, 3):
        body += arrow([(BX1 + 44, PY - 40), (BX1 + 44, BY0 + 6)])
    if n == 2:
        body += arrow([(BX1 + 44, PY + 40), (BX1 + 44, BY1 - 6)])
    else:
        body += arrow([(BX0 - 14, PY + 64), (BX0 - 50, PY + 64)]) + arrow([(BX1 + 14, PY + 64), (BX1 + 50, PY + 64)])
    if n == 4:
        body += arrow([(BX0 - 14, PY - 64), (BX0 - 50, PY - 64)]) + arrow([(BX1 + 14, PY - 64), (BX1 + 50, PY - 64)])
    return body + [label(f"{n} pieces")]


# ---- keys ----------------------------------------------------------------------------------------

def keys(kind):
    """The parting faces opened: the bottom with its keys, the top lifted with its sockets."""
    gap, y0, py = 52.0, 124.0, 246.0
    cast = lens(cy=py, rx=70, ry=40)
    up, down = clip_y(cast, py, True), clip_y(cast, py, False)
    sites = (CX - 92, CX + 92) if kind == "rim" else (BX0 + 44, BX1 - 44)

    def profile(x, grow):
        """The key's (or its socket's) outline over the face, left to right: (x, height)."""
        if kind == "cone":
            w, h = 20 + grow, 14 + grow
            return [(x - w, 0), (x - w + h, h), (x + w - h, h), (x + w, 0)]
        if kind == "hemisphere":
            r = 18 + grow
            return [(x + r * math.cos(math.pi * (1 - i / 20)), r * math.sin(math.pi * (1 - i / 20))) for i in range(21)]
        w, h, t = 12 + grow, 12 + grow, 5 + grow / 2
        return [(x - w, 0), (x - t, h), (x + t, h), (x + w, 0)]

    edge = []
    for x in sorted(sites, reverse=True):
        edge += [(px, py - gap - h) for px, h in reversed(profile(x, 2.5))]
    top = [(BX0, y0 - gap), (BX1, y0 - gap), (BX1, py - gap)] + edge + [(BX0, py - gap)]
    body = [rings(top, [shifted(up, dy=-gap)], TOP), rings([(BX0, py), (BX1, py), (BX1, BY1), (BX0, BY1)], [down], BOTTOM)]
    for x in sites:
        body.append(poly([(px, py - h) for px, h in profile(x, 0)], fill=SUBJECT))
    body.append(poly(down, fill=CAST))
    body.append(poly(shifted(up, dy=-gap), fill=CAST))
    return body + [label({"cone": "45° cones", "hemisphere": "hemispheres", "rim": "a rim round the cavity"}[kind])]


# ---- filling -------------------------------------------------------------------------------------

def cup(x, y_top, r_top, r_bottom, depth, fill=SUBJECT):
    """A pour cup's section: a cone from the mould's top down to the sprue."""
    return poly([(x - r_top, y_top), (x + r_top, y_top), (x + r_bottom, y_top + depth), (x - r_bottom, y_top + depth)], fill=fill)


def fill(kind):
    cast = lens(cx=CX + 30, rx=86, ry=44)
    body = halves(cast)
    if kind == "bottom":
        x = BX0 + 42
        low = PY + 44
        body.append(cup(x, BY0, 24, 9, 22))
        body.append(rect(x - 9, BY0 + 22, x + 9, low + 6, SUBJECT, width=THIN))
        body.append(poly([(x + 9, low - 6), (CX + 30, low - 6), (CX + 30, low + 6), (x + 9, low + 6)], fill=SUBJECT, width=THIN))
        body.append(poly(cast, fill=CAST))
        body += arrow([(x, BY0 + 30), (x, low), (CX - 6, low)])
        return body + [label("from the bottom")]
    x = CX + 30
    body.append(cup(x, BY0, 24, 9, 22))
    body.append(rect(x - 9, BY0 + 22, x + 9, PY - 40, SUBJECT, width=THIN))
    body.append(poly(cast, fill=CAST))
    body += arrow([(x, BY0 + 30), (x, PY - 20)])
    return body + [label("from the top")]


# ---- vents ---------------------------------------------------------------------------------------

def vents(kind):
    cast = humps()
    body = halves(cast)
    body.append(poly(cast, fill=CAST))
    tops = [(CX - 52, PY - 82), (CX + 52, PY - 58)]
    chosen = {"auto": tops, "highest": tops[:1], "none": []}[kind]
    for x, y in chosen:
        body.append(rect(x - 4, BY0, x + 4, y + 1, SUBJECT, width=2.5))
    if kind == "none":
        for x, y in tops:
            body.append(circle((x, y + 9), 6, fill=CARD, width=2.5))
    return body + [label({"auto": "at every high point", "highest": "at the highest point", "none": "none"}[kind])]


# ---- clamping ------------------------------------------------------------------------------------

def clamp(kind):
    cast = lens(rx=80, ry=44)
    body = halves(cast)
    body.append(poly(cast, fill=CAST))
    if kind == "screws":
        for x in (BX0 + 30, BX1 - 30):
            # A socket head in its counterbore at the top, a nut in its trap at the bottom.
            body.append(rect(x - 5, BY0 + 20, x + 5, BY1 - 18, METAL, width=2.5))
            body.append(rect(x - 12, BY0, x + 12, BY0 + 22, METAL, width=2.5))
            body.append(rect(x - 14, BY1 - 20, x + 14, BY1, SUBJECT, width=2.5))
        return body + [label("screws and nuts")]
    if kind == "clamps":
        # A spring clamp's jaws across the parting line.
        x = BX1 - 20
        body.append(poly([(x - 30, BY0 - 10), (x + 60, BY0 - 10), (x + 60, BY1 + 10), (x - 30, BY1 + 10)], stroke=SUBJECT, width=10, closed=False))
        body.append(rect(x - 40, BY0 - 18, x - 18, BY0 - 2, SUBJECT, width=2.5))
        body.append(rect(x - 40, BY1 + 2, x - 18, BY1 + 18, SUBJECT, width=2.5))
        return body + [label("spring clamps")]
    # Tape round the mould.
    for y in (PY - 40, PY + 30):
        body.append(rect(BX0 - 6, y, BX1 + 6, y + 14, "#f3e3b3", width=2.5))
    return body + [label("tape or bands")]


# ---- mould boxes ---------------------------------------------------------------------------------

FX0, FX1, FY0, FY1, T = 120.0, 392.0, 92.0, 340.0, 12.0   # the box: inside x, the fill line, the floor's top, the walls' thickness


def frame(fill_to=FY0):
    """The box: a floor and two walls, in section."""
    return [rect(FX0 - T - 8, FY1, FX1 + T + 8, FY1 + 16, BOTTOM), rect(FX0 - T, fill_to - 6, FX0, FY1, TOP), rect(FX1, fill_to - 6, FX1 + T, FY1, TOP)]


def master(cx=CX, cy=230.0):
    """The master's section: a figure's head on its shoulders."""
    pts = arc((cx, cy - 34), 46, -40, 220, 40)
    pts += [(cx - 64, cy + 34), (cx + 64, cy + 34)]
    return pts


def box(style):
    body = []
    if style == "one":
        m = shifted(master(), dy=FY1 - 264)
        body.append(rect(FX0, FY0 + 24, FX1, FY1, SILICONE))
        body += frame()
        body.append(poly(m, fill=CAST))
        return body + [label("one part, open face")]
    if style == "cut":
        m = master()
        body.append(rect(FX0, FY0, FX1, FY1, SILICONE))
        body += frame()
        body.append(rect(CX - 8, 264, CX + 8, FY1, SUBJECT, width=THIN))
        body.append(poly(m, fill=CAST))
        zig = [(FX0 + 10 + 18 * i, 150 + (10 if i % 2 else -10)) for i in range(15)]
        body.append(poly(zig, stroke=DIM, width=THIN, closed=False, extra=' stroke-dasharray="8 6"'))
        return body + [label("one pour, cut open")]
    # Two-part: the parting block holds the master's lower half for the first pour.
    m = master()
    py = 236.0
    body.append(rect(FX0, FY0 + 20, FX1, py, SILICONE))
    body += frame(FY0 + 20)
    block = clip_y(m, py, False)
    body.append(rings([(FX0, py), (FX1, py), (FX1, FY1), (FX0, FY1)], [block], THIRD))
    for x in (FX0 + 36, FX1 - 36):
        body.append(poly(arc((x, py), 14, 180, 360, 16), fill=SILICONE, width=THIN))
    body.append(rect(CX - 5, FY0 + 20, CX + 5, 152, SUBJECT, width=2.5))
    body.append(poly(m, fill=CAST))
    return body + [label("two parts, with keys")]


def hold(kind):
    m = master(cy=214.0)
    body = [rect(FX0, FY0, FX1, FY1, SILICONE)]
    body += frame()
    body.append(rect(CX - 9, 248, CX + 9, FY1, SUBJECT, width=THIN))
    if kind == "pins":
        for x in (CX - 56, CX + 56):
            body.append(rect(x - 3.5, 248, x + 3.5, FY1, SUBJECT, width=2.5))
    body.append(poly(m, fill=CAST))
    return body + [label("on its sprue" if kind == "sprue" else "on its sprue and pins")]


def walls(kind):
    if kind == "printed":
        # A corner of the box in section: the frame standing in the floor's groove.
        body = [rect(140, 120, 372, 300, SILICONE, stroke=None)]
        body.append(rings([(110, 300), (402, 300), (402, 340), (110, 340)], [[(122, 300), (146, 300), (146, 316), (122, 316)], [(366, 300), (390, 300), (390, 316), (366, 316)]], BOTTOM))
        body.append(rect(126, 110, 142, 314, SUBJECT))
        body.append(rect(370, 110, 386, 314, SUBJECT))
        return body + [label("a printed frame and floor")]
    # Five plates laid flat, their edges in fingers.
    body = []

    def plate(x0, y0, x1, y1, fingers_on):
        pts = []
        corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
        for i in range(4):
            a, b = corners[i], corners[(i + 1) % 4]
            pts.append(a)
            if fingers_on[i]:
                n = 5
                for k in range(1, n * 2):
                    t0, t1 = (k - 0.5) / (n * 2), (k + 0.5) / (n * 2)
                    if k % 2:
                        nx, ny = (b[1] - a[1]), -(b[0] - a[0])
                        ln = math.hypot(nx, ny)
                        nx, ny = nx / ln * 9, ny / ln * 9
                        p0 = (a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0)
                        p1 = (a[0] + (b[0] - a[0]) * t1, a[1] + (b[1] - a[1]) * t1)
                        pts += [p0, (p0[0] - nx, p0[1] - ny), (p1[0] - nx, p1[1] - ny), p1]
        body.append(poly(pts, fill=SUBJECT if fingers_on == [True] * 4 else BLUE[0], width=THIN))

    plate(196, 150, 316, 250, [True] * 4)
    plate(196, 76, 316, 136, [False, False, True, False])
    plate(196, 264, 316, 324, [True, False, False, False])
    plate(100, 150, 182, 250, [False, True, False, False])
    plate(330, 150, 412, 250, [False, False, False, True])
    return body + [text((W / 2, 46), "plates laid flat to cut", size=30)]


# ---- ring moulds ---------------------------------------------------------------------------------

AX = 120.0                                     # the tire's axis, in the half sections
TR0, TR1, TZ0, TZ1 = 210.0, 330.0, 136.0, 292.0   # the tire's inside and outside radius, its top and bottom


def tire_section(r0=TR0, r1=TR1, z0=TZ0, z1=TZ1, shoulder=26.0):
    """A tire's half section, right of the axis: its inside flat, its tread's shoulders round."""
    pts = [(r0, z1), (r0, z0)]
    pts += arc((r1 - shoulder, z0 + shoulder), shoulder, 90, 0, 10)
    pts += arc((r1 - shoulder, z1 - shoulder), shoulder, 0, -90, 10)
    return pts


def ring_half(core_r, core_fill=TOP, core_shape=None, split="equator", inner=None):
    """A ring mould's half section: the base and the lid meeting at the tire's equator (or a ring
    of sectors between them) from `inner` (the core's edge) outwards, the core in the middle, and
    the tire, its inside on the core."""
    tire = tire_section(r0=core_r)
    mid = (TZ0 + TZ1) / 2
    out_r = TR1 + 36
    x0 = core_r if inner is None else inner
    body = []
    if split == "equator":
        body.append(rings([(x0, 100), (out_r, 100), (out_r, mid), (x0, mid)], [clip_y(tire, mid, True)], TOP))
        body.append(rings([(x0, mid), (out_r, mid), (out_r, 330), (x0, 330)], [clip_y(tire, mid, False)], BOTTOM))
    else:
        body.append(rect(x0, 100, out_r, TZ0 - 6, TOP))
        body.append(rect(x0, TZ1 + 6, out_r, 330, BOTTOM))
        body.append(rings([(TR1 - 30, TZ0 - 6), (out_r, TZ0 - 6), (out_r, TZ1 + 6), (TR1 - 30, TZ1 + 6)], [tire], SUBJECT))
    body.append(core_shape if core_shape else rect(AX, 100, core_r, 330, core_fill))
    body.append(poly(tire, fill=CAST))
    body.append(poly([(AX, 72), (AX, 352)], stroke=INK, width=2, closed=False, extra=' stroke-dasharray="14 6 3 6"'))
    return body


def core(kind):
    if kind == "seat":
        return ring_half(TR0, SUBJECT) + [label("as wide as the beads")]
    if kind == "diameter":
        r = TR0 - 30
        return ring_half(r, SUBJECT) + dimension((AX, 356), (r, 356)) + [label("a diameter you give")]
    # The rim, picked, as the core: its barrel and its lips, the base and the lid round it.
    rim = [(AX, 118), (TR0 + 16, 118), (TR0 + 16, 130), (TR0, 130), (TR0, 298), (TR0 + 16, 298), (TR0 + 16, 310), (AX, 310)]
    return ring_half(TR0, core_shape=poly(rim, fill=SUBJECT), inner=AX) + [label("your rim, cast onto")]


def split(kind):
    if kind == "equator":
        body = ring_half(TR0)
        body.append(dashed((AX - 20, (TZ0 + TZ1) / 2), (TR1 + 56, (TZ0 + TZ1) / 2)))
        return body + [label("a base and a lid")]
    # Seen from above: the core, the tire, and the sectors drawn outwards round it.
    n = int(kind)
    c = (W / 2, 216.0)
    body = [circle(c, 78, fill=CAST), circle(c, 50, fill=TOP)]
    shades = [SUBJECT, BLUE[2]]
    for i in range(n):
        a0, a1 = 360 * i / n + 4 + 90, 360 * (i + 1) / n - 4 + 90
        mid = math.radians((a0 + a1) / 2)
        dx, dy = 12 * math.cos(mid), -12 * math.sin(mid)
        body.append(poly(shifted(arc(c, 118, a0, a1, 24) + arc(c, 78, a1, a0, 24), dx, dy), fill=shades[i % 2]))
        root = (c[0] + 136 * math.cos(mid), c[1] - 136 * math.sin(mid))
        tip = (c[0] + 164 * math.cos(mid), c[1] - 164 * math.sin(mid))
        body += arrow([root, tip])
    return body + [label(f"{n} sectors")]


# ---- the check -----------------------------------------------------------------------------------

def kind(which):
    if which == "rigid":
        cast = lens()
        body = halves(cast, gap=0.0)
        body.append(poly(cast, fill=CAST))
        return body + [label("printed pieces")]
    body = [rect(FX0, FY0, FX1, FY1, SILICONE)]
    body += frame()
    body.append(poly(lens(cy=216.0, rx=86, ry=48), fill=CAST))
    return body + [label("silicone in a box")]


# ---- all of them ---------------------------------------------------------------------------------

def pictures():
    out = {}
    for k, title in (("silhouette", "At the silhouette"), ("offset", "The silhouette, moved"), ("face", "Through a picked face")):
        out[f"parting-{k}"] = card(parting(k), title)
    for n in (2, 3, 4):
        out[f"pieces-{n}"] = card(pieces(n), f"{n} pieces")
    for k, title in (("cone", "Cones"), ("hemisphere", "Hemispheres"), ("rim", "A rim round the cavity")):
        out[f"key-{k}"] = card(keys(k), title)
    for k in ("bottom", "top"):
        out[f"fill-{k}"] = card(fill(k), f"From the {k}")
    for k, title in (("auto", "At every high point"), ("highest", "At the highest point"), ("none", "None")):
        out[f"vents-{k}"] = card(vents(k), title)
    for k, title in (("screws", "Screws"), ("clamps", "Spring clamps"), ("none", "None")):
        out[f"clamp-{k}"] = card(clamp(k), title)
    for k, title in (("one", "One-part, open face"), ("cut", "One pour, cut open"), ("two", "Two-part, with keys")):
        out[f"box-{k}"] = card(box(k), title)
    for k, title in (("sprue", "On its sprue"), ("pins", "On its sprue and vent pins")):
        out[f"hold-{k}"] = card(hold(k), title)
    for k, title in (("printed", "Printed"), ("laser", "Laser-cut sheet")):
        out[f"walls-{k}"] = card(walls(k), title)
    for k, title in (("seat", "The bead seat"), ("diameter", "A diameter"), ("rim", "A rim you pick")):
        out[f"core-{k}"] = card(core(k), title)
    for k, title in (("equator", "At the equator"), ("2", "Two sectors"), ("3", "Three sectors"), ("4", "Four sectors")):
        out[f"split-{k}"] = card(split(k), title)
    for k, title in (("rigid", "A printed rigid mould"), ("silicone", "A silicone mould")):
        out[f"kind-{k}"] = card(kind(k), title)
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
