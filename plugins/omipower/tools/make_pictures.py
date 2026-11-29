#!/usr/bin/env python3
"""Draws the pictures OmiPower's forms show beside the options of a choice (pictures/*.png, named by
the options' `x-solidcraft-image`): technical diagrams on a light card, 512 x 384, in OmiGears'
palette, which reads on SolidCraft's light and dark dialogs. Each is written as SVG to
target/pictures/omipower/ and turned into PNG by Inkscape (on the PATH, or named by INKSCAPE).

The parts and the bought parts are drawn to scale from the tables the plugin uses (omicore's
battery.rs, motor.rs and servo.rs), the pictures of one choice at one scale, so that their
sizes compare: what the option is about in blue, what is around it in grey, sizes in orange. The 3-D
scenes are built with make_icons.py's bodies, in the icons' projection.
usage: python3 tools/make_pictures.py [name ...]"""
import math
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import make_icons as icons  # noqa: E402

OUT = HERE.parent / "pictures"
WORK = HERE.parents[2] / "target" / "pictures" / "omipower"
W, H = 512, 384
CARD, EDGE = "#f4f6f9", "#c3cdd9"
INK = icons.INK
GREY, BLUE = icons.PASSIVE, icons.ACTIVE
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


def label(words, size=30):
    """The option's size, along the card's top."""
    return text((W / 2, 46), words, size=size)


# ---- 3-D scenes, fitted together ------------------------------------------------------------------

class Scene:
    """make_icons bodies and marks at 3-D points, fitted with others to one box of the card."""

    def __init__(self):
        self.items = []

    def body(self):
        dw = icons.Drawing("")
        self.items.append(("body", dw))
        return dw

    def mark(self, points, paint):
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
            return ox + k * x, oy + k * y

        out = []
        for item in self.items:
            out += item[1].paths(at, k, LINE) if item[0] == "body" else item[1](at)
        return out


def fit(scenes, box):
    pts = [p for s in scenes for p in s.flat_points()]
    xs, ys = [x for x, _ in pts], [y for _, y in pts]
    x0, y0, x1, y1 = box
    k = min((x1 - x0) / (max(xs) - min(xs)), (y1 - y0) / (max(ys) - min(ys)))
    return k, (x0 + x1) / 2 - k * (max(xs) + min(xs)) / 2, (y0 + y1) / 2 - k * (max(ys) + min(ys)) / 2


def scenes(pictures, box=(40, 70, W - 40, H - 30)):
    """Pictures of one choice as 3-D scenes at one scale: {name: (scene, title, label)}."""
    view = fit([s for s, _, _ in pictures.values()], box)
    return {name: card(scene.svg(view) + ([label(words)] if words else []), title) for name, (scene, title, words) in pictures.items()}


# ---- cells ---------------------------------------------------------------------------------------

# The cells of omicore's battery.rs: (diameter, longest, shortest, button (Ø, height) or None).
CELLS = {
    "aa": ("AA", 14.5, 50.5, 49.5, (5.5, 1.0)),
    "aaa": ("AAA", 10.5, 44.5, 43.3, (3.8, 0.8)),
    "c": ("C", 26.2, 50.0, 48.5, (7.5, 1.5)),
    "d": ("D", 34.2, 61.5, 59.5, (8.2, 2.4)),
    "14500": ("14500", 14.5, 50.5, 49.0, None),
    "16340": ("16340 / CR123A", 17.0, 35.2, 34.0, (6.0, 1.0)),
    "18650-flat": ("18650 flat top", 18.4, 65.0, 64.7, None),
    "18650-button": ("18650 button top", 18.4, 67.5, 66.5, (5.0, 1.0)),
    "18650-protected": ("18650 protected", 18.6, 71.0, 69.0, (5.0, 1.0)),
    "18650-any": ("18650, any", 18.6, 71.0, 64.7, None),
    "21700": ("21700", 21.7, 70.2, 69.85, None),
    "custom": ("custom", 20.0, 55.0, 53.0, None),
}


def lying_cell(s, d, length, button, roles=BLUE, x0=0.0, y=0.0, protected=False):
    """A cell lying along +x, its + end at +x: its body, its button, and a protection board's band."""
    r = d / 2
    body = length - (button[1] if button else 0.0)
    if protected:
        icons.cylinder(s.body(), "x", (x0, y, r), r, 0, 3.2, GREY)
        icons.cylinder(s.body(), "x", (x0, y, r), r, 3.2, body, roles)
    else:
        icons.cylinder(s.body(), "x", (x0, y, r), r, 0, body, roles)
    if button:
        icons.cylinder(s.body(), "x", (x0, y, r), button[0] / 2, body, length, roles)


def cell_scene(key):
    name, d, long, short, button = CELLS[key]
    s = Scene()
    if key == "18650-any":
        # The shortest, flat, and how much longer the longest is: what the spring must take up.
        lying_cell(s, d, short, None)
        icons.cylinder(s.body(), "x", (short, 0, d / 2), d / 2, 0, long - short, GREY)
        return s, f"{name}: {short} to {long} long"
    lying_cell(s, d, long, button, protected=key == "18650-protected")
    if key == "custom":
        return s, "your Ø and lengths"
    return s, f"Ø{num(d)} × {num(long)}"


def nine_volt_scene():
    s = Scene()
    # Lying on its wide face, its snaps at +x: the smaller, round one is +.
    icons.box(s.body(), 0, -13.25, 0, 48.5 - 2.0, 13.25, 17.5, BLUE)
    icons.cylinder(s.body(), "x", (46.5, -6.35, 8.75), 2.9, 0, 2.0, BLUE)
    icons.cylinder(s.body(), "x", (46.5, 6.35, 8.75), 4.0, 0, 2.0, BLUE)
    return s, "26.5 × 17.5 × 48.5"


def coin_scene():
    s = Scene()
    icons.cylinder(s.body(), "z", (12, 0, 0), 10.0, 0, 3.2, BLUE)
    icons.cylinder(s.body(), "z", (12, 0, 0), 8.0, 3.2, 3.4, BLUE)
    return s, "Ø20 × 3.2"


def cell_pictures():
    items = {}
    for key in CELLS:
        scene, words = cell_scene(key)
        items[f"cell-{key}"] = (scene, f"{CELLS[key][0]} cell", words)
    scene, words = nine_volt_scene()
    items["cell-9v"] = (scene, "9V block", words)
    scene, words = coin_scene()
    items["cell-cr2032"] = (scene, "CR2032 coin cell", words)
    return scenes(items)


# ---- layouts, contacts, covers and wire exits -------------------------------------------------------

def plus(c, size=11, colour=INK):
    return [poly([(c[0] - size, c[1]), (c[0] + size, c[1])], stroke=colour, width=4, closed=False), poly([(c[0], c[1] - size), (c[0], c[1] + size)], stroke=colour, width=4, closed=False)]


def minus(c, size=11, colour=INK):
    return [poly([(c[0] - size, c[1]), (c[0] + size, c[1])], stroke=colour, width=4, closed=False)]


def top_cell(x0, x1, yc, r, plus_right=True):
    """A cell seen from above, from x0 to x1, its button towards + and its signs."""
    out = []
    body_x0, body_x1 = (x0, x1 - 6) if plus_right else (x0 + 6, x1)
    out.append(rect(body_x0, yc - r, body_x1, yc + r, GREY[0], r=6))
    bx = (x1 - 6, x1) if plus_right else (x0, x0 + 6)
    out.append(rect(bx[0], yc - r * 0.38, bx[1], yc + r * 0.38, GREY[0]))
    cplus = (body_x1 - 28, yc) if plus_right else (body_x0 + 28, yc)
    cminus = (body_x0 + 28, yc) if plus_right else (body_x1 - 28, yc)
    return out + plus(cplus) + minus(cminus)


def layout_pictures():
    out = {}
    # Side by side: three in series, alternate, joined by bridges at alternate ends.
    body = [rect(60, 70, 452, 330, BLUE[0], r=14)]
    r, ys = 30, (110, 200, 290)
    for i, y in enumerate(ys):
        body += top_cell(100, 412, y, r, plus_right=i % 2 == 0)
    body.append(rect(412, ys[0] - 22, 422, ys[1] + 22, METAL))
    body.append(rect(90, ys[1] - 22, 100, ys[2] + 22, METAL))
    body.append(rect(90, ys[0] - 18, 100, ys[0] + 18, METAL))
    body.append(rect(412, ys[2] - 18, 422, ys[2] + 18, METAL))
    out["layout-side"] = card(body, "Cells side by side")
    # End to end: three in line, + to −, two rows in parallel.
    body = [rect(30, 110, 482, 290, BLUE[0], r=14)]
    for y in (155, 245):
        for k in range(3):
            body += top_cell(54 + k * 136, 54 + (k + 1) * 136 - 4, y, 34)
    body.append(rect(44, 115, 54, 285, METAL))
    body.append(rect(458, 115, 468, 285, METAL))
    out["layout-line"] = card(body, "Cells end to end")
    return out


def wall_and_cell(body, cell_x):
    """A holder's end wall at the left, seen from above, and a cell's − end from `cell_x`."""
    body.append(rect(20, 60, 70, 330, GREY[1]))
    body.append(rect(cell_x, 120, 530, 270, GREY[0], r=10))
    body += minus((cell_x + 50, 195))


def contact_pictures():
    out = {}
    # The printed flexure: two beams, their links and the pusher with its plate, printed with the
    # holder and pressed by the cell.
    body = []
    wall_and_cell(body, 250)
    beam, gap = 10, 22
    y0, y1 = 90, 300
    xs = [70 + gap, 70 + 2 * gap + beam]
    pts = [(62, y1), (xs[0] + beam, y1), (xs[0] + beam, y0 + 22), (xs[1], y0 + 22), (xs[1], y1), (xs[1] + beam, y1), (xs[1] + beam, 207),
           (xs[1] + beam + gap, 207), (xs[1] + beam + gap, y1), (xs[1] + beam + gap + 34, y1), (xs[1] + beam + gap + 34, y0),
           (xs[1] + beam + gap, y0), (xs[1] + beam + gap, 183), (xs[1] + beam, 183), (xs[1] + beam, y0), (xs[0], y0), (xs[0], y1 - 22), (62, y1 - 22)]
    body.append(poly(pts, fill=BLUE[1]))
    px = xs[1] + beam + gap + 34
    body.append(rect(px - 6, 110, px, 280, METAL, width=3))
    body += arrow([(300, 350), (200, 350)])
    body.append(text((360, 360), "2 mm", size=28))
    out["contact-flexure"] = card(body, "Printed spring")
    # A bought coil spring on its plate.
    body = []
    wall_and_cell(body, 250)
    body.append(rect(70, 110, 78, 280, METAL, width=3))
    coil = [(78, 195)]
    for i in range(9):
        coil.append((88 + i * 18, 140 if i % 2 == 0 else 250))
    coil.append((250, 195))
    body.append(poly(coil, stroke=BLUE[2], width=7, closed=False))
    body += dimension((78, 345), (250, 345))
    body.append(text((164, 330), "free − solid", size=26))
    out["contact-spring"] = card(body, "Coil spring")
    # A bought leaf contact: a strip bent out from its plate.
    body = []
    wall_and_cell(body, 250)
    body.append(rect(70, 110, 78, 280, METAL, width=3))
    body.append(poly([(78, 130), (150, 175), (250, 195), (150, 215), (78, 260)], stroke=BLUE[2], width=8, closed=False))
    body += dimension((78, 345), (250, 345))
    body.append(text((164, 330), "height", size=26))
    out["contact-leaf"] = card(body, "Leaf spring")
    return out


def cover_pictures():
    """A two-cell holder seen end on: its cradles, their lips wrapping 20° over the cells, and what
    keeps the cells in."""
    out = {}
    r, axis = 52, 250
    a = math.radians(20)
    for key, title in (("none", "Snap lips"), ("lid", "Slide lid"), ("strap", "Strap")):
        body = []
        lid = axis - r - 16
        top = lid - 24 if key == "lid" else axis - 40
        base = axis + r + 14
        body.append(poly([(80, base), (432, base), (432, top), (80, top)], fill=GREY[1]))
        for cx in (172, 340):
            tip = (r * math.cos(a), r * math.sin(a))
            arc = [(cx + r * math.cos(t), axis - r * math.sin(t)) for t in (math.pi - a + i * (math.pi + 2 * a) / 40 for i in range(41))]
            opening = [(cx - tip[0], top - 1), (cx - tip[0], axis - tip[1])] + arc + [(cx + tip[0], top - 1)]
            body.append(poly(opening, fill=CARD, width=LINE))
            body.append(circle((cx, axis), r - 4, fill=GREY[0]))
        if key == "lid":
            body.append(poly([(80, top), (432, top), (432, lid), (80, lid)], fill=GREY[1], stroke=None))
            body.append(poly([(70, lid + 12), (442, lid + 12), (430, lid - 12), (82, lid - 12)], fill=BLUE[1]))
        if key == "strap":
            body.append(poly([(56, base), (56, axis - r - 22), (456, axis - r - 22), (456, base)], stroke=BLUE[1], width=12, closed=False))
            body.append(poly([(50, base + 10), (462, base + 10)], stroke=BLUE[1], width=12, closed=False))
        if key == "none":
            body.append(text((W / 2, 46), "walls wrap 20° over the cells", size=28))
        out[f"cover-{key}"] = card(body, title)
    return out


def exit_pictures():
    out = {}
    for key, title in (("end", "Wires through the ends"), ("side", "Wires through the sides"), ("bottom", "Wires through the floor")):
        body = [rect(40, 70, 472, 320, GREY[1], r=12), rect(70, 100, 442, 290, CARD, r=8)]
        body += top_cell(110, 400, 195, 52)
        body.append(rect(420, 130, 430, 260, METAL, width=3))
        if key == "end":
            body += arrow([(425, 195), (500, 195)], width=7)
        elif key == "side":
            body += arrow([(425, 260), (425, 345)], width=7)
        else:
            body.append(circle((425, 195), 16, fill=BLUE[1]))
            body.append(text((W / 2, 365), "down through the floor", size=26))
        out[f"exit-{key}"] = card(body, title)
    return out


# ---- packs and trays --------------------------------------------------------------------------------

PACKS = {
    "2s": ("2S LiPo, standard", (139.0, 47.0, 25.1)),
    "2s-shorty": ("2S LiPo, shorty", (97.0, 47.0, 25.1)),
    "2s-low": ("2S LiPo, low profile", (139.0, 47.0, 18.5)),
    "nimh": ("NiMH 6-cell stick", (140.0, 48.0, 25.0)),
    "esc": ("ESC", (36.5, 32.2, 18.0)),
    "receiver": ("Receiver", (37.6, 22.3, 13.0)),
    "custom": ("Custom pack", (120.0, 40.0, 30.0)),
}


def pack_scene(key):
    name, (l, w, h) = PACKS[key]
    s = Scene()
    if key == "nimh":
        # Six sub-C cells, three long and two wide.
        r = w / 4
        for y in (-r, r):
            for k in range(3):
                icons.cylinder(s.body(), "x", (-l / 2 + k * l / 3, y, r), r, 0, l / 3 - 0.5, BLUE)
    else:
        icons.box(s.body(), -l / 2, -w / 2, 0, l / 2, w / 2, h, BLUE)
    if key in ("esc", "receiver"):
        # Their leads at +x.
        for y in (-w / 4, 0, w / 4)[: 3 if key == "esc" else 1]:
            icons.cylinder(s.body(), "x", (l / 2, y, h / 2), 1.6, 0, 14, GREY)
    words = "your sizes" if key == "custom" else f"{num(l)} × {num(w)} × {num(h)}"
    return s, words


def pack_pictures():
    return scenes({f"pack-{k}": (pack_scene(k)[0], PACKS[k][0], pack_scene(k)[1]) for k in PACKS})


def tray_scene(boxed):
    s = Scene()
    l, w, h, wall, floor = 139.0, 47.0, 25.0, 2.0, 2.0
    x0, y0, x1, y1 = -l / 2 - wall, -w / 2 - wall, l / 2 + wall, w / 2 + wall
    top = floor + (h + 3 if boxed else 8)
    icons.box(s.body(), x0, y0, 0, x1, y1, floor, BLUE)
    icons.box(s.body(), x0, y0, floor, x1, y0 + wall, top, BLUE)
    icons.box(s.body(), x0, y0, floor, x0 + wall, y1, top, BLUE)
    icons.box(s.body(), -l / 2, -w / 2, floor, l / 2, w / 2, floor + h, GREY)
    icons.box(s.body(), x1 - wall, y0, floor, x1, y1, top, BLUE)
    icons.box(s.body(), x0, y1 - wall, floor, x1, y1, top, BLUE)
    if boxed:
        icons.box(s.body(), x0 + 1, y0 + 1, top, x1, y1 - 1, top + 2, BLUE)
    return s


def tray_pictures():
    return scenes({"tray-tray": (tray_scene(False), "Tray", "rails and straps"), "tray-box": (tray_scene(True), "Box with a lid", "walls and a slide lid")})


# ---- motors ----------------------------------------------------------------------------------------

# The motors of omicore's motor.rs, as their faces: (body Ø, flats, face: ("pair", s) / ("circle", n, d) /
# ("cross", a, b) / None, thread, boss Ø, shaft Ø, shaft offset, label).
MOTORS = {
    "n20": ("box", 12.0, 10.0, ("pair", 9.0), "M1.6", 4.0, 3.0, 0.0, "2 × M1.6, 9.0 apart"),
    "n20-clone": ("box", 12.0, 10.0, ("pair", 7.7), "M1.6", 4.0, 3.0, 0.0, "2 × M1.6, 7.7 apart"),
    "130": ("round", 20.1, 15.1, None, "", 6.15, 2.0, 0.0, "no face holes"),
    "180": ("round", 20.4, 15.4, ("pair", 12.4), "M2", 6.15, 2.0, 0.0, "2 × M2, 12.4"),
    "280": ("round", 24.2, 0.0, None, "", 6.35, 2.0, 0.0, "untapped face"),
    "380": ("round", 27.7, 0.0, ("pair", 16.0), "M2.6", 10.0, 2.3, 0.0, "2 × M2.6, 16"),
    "445": ("round", 32.1, 0.0, ("pair", 21.0), "M3", 9.9, 3.17, 0.0, "2 × M3, 21"),
    "540": ("round", 35.8, 0.0, ("pair", 25.0), "M3", 13.0, 3.17, 0.0, "2 × M3, 25"),
    "550": ("round", 38.5, 0.0, ("pair", 25.0), "M3", 13.0, 3.17, 0.0, "2 × M3, 25"),
    "775": ("round", 47.0, 0.0, ("pair", 29.0), "M4", 15.0, 5.0, 0.0, "2 × M4, 29"),
    "25d": ("round", 25.0, 0.0, ("pair", 17.0), "M3", 7.0, 4.0, 0.0, "2 × M3, 17"),
    "37d": ("round", 37.0, 0.0, ("circle", 6, 31.0), "M3", 12.0, 6.0, 7.0, "6 × M3 on Ø31"),
    "tt": ("tt", 70.0, 22.44, None, "M3", 0.0, 5.4, 0.0, "2 × Ø3, 17.6 apart"),
    "3650": ("round", 36.0, 0.0, ("pair", 25.0), "M3", 13.0, 3.175, 0.0, "2 × M3, 25"),
    "2845": ("round", 28.0, 0.0, ("cross", 16.0, 19.0), "M3", 10.0, 3.175, 0.0, "M3, 16 and 19"),
    "4274": ("round", 42.0, 0.0, ("cross", 25.4, 25.4), "M4", 15.0, 5.0, 0.0, "M4, 25.4"),
    "2212": ("round", 28.0, 0.0, ("cross", 16.0, 19.0), "M3", 8.0, 5.0, 0.0, "M3 cross 16 × 19"),
    "2830": ("round", 35.0, 0.0, ("cross", 19.0, 25.0), "M3", 10.0, 5.0, 0.0, "M3 cross 19 × 25"),
    "custom": ("round", 36.0, 0.0, ("pair", 25.0), "M3", 13.0, 3.175, 0.0, "your sizes"),
}
THREAD_D = {"M1.6": 1.6, "M2": 2.0, "M2.6": 2.6, "M3": 3.0, "M4": 4.0, "": 3.0}


def motor_face(key, k):
    """A motor's face, seen end on, at k px a mm, about the card's middle."""
    kind, d, flats, face, thread, boss, shaft, offset, words = MOTORS[key]
    c = (W / 2, 205)
    to = lambda x, y: (c[0] + k * x, c[1] - k * y)  # noqa: E731
    body = []
    if kind == "box":
        body.append(rect(*to(-d / 2, flats / 2), *to(d / 2, -flats / 2), BLUE[0]))
    elif kind == "tt":
        # A TT seen from the side: its gearbox, the two holes at its motor end, its shaft.
        body.append(rect(*to(-35, 11.2), *to(35, -11.2), BLUE[0], r=6))
        for y in (8.8, -8.8):
            body.append(circle(to(-29, y), k * 1.5, fill=CARD))
        body.append(circle(to(23.75, 0), k * 2.7, fill=BLUE[1]))
        body.append(label(words))
        return body
    else:
        body.append(circle(c, k * d / 2, fill=BLUE[0]))
        if flats:
            body.append(rect(*to(-d / 2 - 1, flats / 2 + 6), *to(d / 2 + 1, flats / 2), CARD, stroke=None))
            body.append(rect(*to(-d / 2 - 1, -flats / 2), *to(d / 2 + 1, -flats / 2 - 6), CARD, stroke=None))
            body.append(poly([to(-d / 2, flats / 2), to(d / 2, flats / 2)], width=LINE, closed=False))
            body.append(poly([to(-d / 2, -flats / 2), to(d / 2, -flats / 2)], width=LINE, closed=False))
    if boss:
        body.append(circle(to(0, offset), k * boss / 2, fill=GREY[0]))
    body.append(circle(to(0, offset), k * shaft / 2, fill=GREY[2]))
    holes = []
    if face and face[0] == "pair":
        holes = [(0, -face[1] / 2), (0, face[1] / 2)]
    elif face and face[0] == "circle":
        holes = [(face[2] / 2 * math.cos(2 * math.pi * i / face[1]), face[2] / 2 * math.sin(2 * math.pi * i / face[1])) for i in range(face[1])]
    elif face and face[0] == "cross":
        holes = [(-face[1] / 2, 0), (face[1] / 2, 0), (0, -face[2] / 2), (0, face[2] / 2)]
    for h in holes:
        body.append(circle(to(*h), max(3.5, k * THREAD_D[thread] / 2), fill=CARD))
    if face and face[0] == "pair":
        x = d / 2 + 4
        body += dimension(to(x, -face[1] / 2), to(x, face[1] / 2))
    body.append(label(words))
    return body


def motor_pictures():
    k = 250 / 47.0   # the 775's 47 fills 250 px; the TT is drawn at the same scale, side on
    return {f"motor-{key}": card(motor_face(key, k), f"{key} motor's face") for key in MOTORS}


def mount_scene(style):
    s = Scene()
    r, length = 1.0, 2.6
    if style == "plate":
        icons.cylinder(s.body(), "z", (0, 0, -length), r, 0, length, GREY)
        icons.box(s.body(), -1.6, -1.6, 0, 1.6, 1.6, 0.18, BLUE)
        icons.cylinder(s.body(), "z", (0, 0, 0.18), 0.1, 0, 0.6, GREY)
    elif style == "bracket":
        icons.box(s.body(), -2.2, -1.5, 0, 0.2, 1.5, 0.18, BLUE)
        icons.cylinder(s.body(), "x", (-2.2, 0, 1.3), r, 0, 2.2, GREY)
        icons.box(s.body(), 0, -1.5, 0.18, 0.2, 1.5, 2.5, BLUE)
        icons.cylinder(s.body(), "x", (0.2, 0, 1.3), 0.1, 0, 0.6, GREY)
    else:
        icons.box(s.body(), -1.6, -1.6, 0, 1.6, 1.6, 0.18, BLUE)
        icons.box(s.body(), -0.6, -1.3, 0.18, 0.6, -1.0, 1.4, BLUE)
        icons.cylinder(s.body(), "x", (-1.4, 0, 1.18), r, 0, 2.8, GREY)
        icons.box(s.body(), -0.6, 1.0, 0.18, 0.6, 1.3, 1.4, BLUE)
    return s


def mount_pictures():
    return scenes({"mount-plate": (mount_scene("plate"), "Face plate", "face plate"), "mount-bracket": (mount_scene("bracket"), "L-bracket", "L-bracket"),
                   "mount-clamp": (mount_scene("clamp"), "Clamp", "clamp")})


# ---- servos ----------------------------------------------------------------------------------------

SERVOS = {
    "micro": ("Micro servo", (23.1, 11.9), 26.0, 15.8, 2.5, 32.2, 27.9, 6.0, 31.0),
    "standard": ("Standard servo", (40.2, 20.2), 36.1, 26.5, 2.5, 54.5, 49.5, -9.75, 42.0),
}


def servo_side(key, k):
    name, (l, w), height, ear_h, ear_t, span, holes, out_x, top = SERVOS[key]
    c = (W / 2, 330)
    to = lambda x, y: (c[0] + k * x, c[1] - k * y)  # noqa: E731
    body = [rect(*to(-l / 2, height), *to(l / 2, 0), BLUE[0], r=4),
            rect(*to(-span / 2, ear_h + ear_t), *to(span / 2, ear_h), BLUE[1])]
    for x in (-holes / 2, holes / 2):
        body.append(poly([to(x, ear_h + ear_t + 2), to(x, ear_h - 2)], stroke=DIM, width=2.5, closed=False, extra=' stroke-dasharray="6 5"'))
    body.append(rect(*to(out_x - 3, top), *to(out_x + 3, height), GREY[1]))
    body += dimension(to(-holes / 2, ear_h + ear_t + 7), to(holes / 2, ear_h + ear_t + 7))
    body.append(text((W / 2, 46), f"ears {num(holes)} apart, {num(ear_h)} up", size=28))
    return body


def servo_pictures():
    k = 300 / 54.5
    return {f"servo-{key}": card(servo_side(key, k), SERVOS[key][0]) for key in SERVOS}


def servo_mount_scene(style):
    s = Scene()
    if style == "posts":
        icons.box(s.body(), -3.0, -1.4, 0, 3.0, 1.4, 0.3, BLUE)
        icons.box(s.body(), -2.8, -1.0, 0.3, -2.1, 1.0, 2.6, BLUE)
        icons.box(s.body(), -2.0, -1.0, 0.3, 2.0, 1.0, 3.6, GREY)
        icons.box(s.body(), 2.1, -1.0, 0.3, 2.8, 1.0, 2.6, BLUE)
        icons.box(s.body(), -2.8, -1.0, 2.6, 2.8, 1.0, 2.85, GREY)
        icons.box(s.body(), -2.0, -1.0, 2.85, 2.0, 1.0, 3.6, GREY)
    else:
        icons.box(s.body(), -2.0, -1.0, -2.6, 2.0, 1.0, 0.0, GREY)
        icons.box(s.body(), -3.2, -1.9, 0, 3.2, -1.5, 2.6, BLUE)
        icons.box(s.body(), -3.2, -1.9, 0, 3.2, 1.6, 0.3, BLUE)
        icons.box(s.body(), -2.8, -1.0, 0.3, 2.8, 1.0, 0.55, GREY)
        icons.box(s.body(), -2.0, -1.0, 0.55, 2.0, 1.0, 1.1, GREY)
    return s


def servo_mount_pictures():
    return scenes({"servo-posts": (servo_mount_scene("posts"), "Ear mount", "ear mount"), "servo-bracket": (servo_mount_scene("bracket"), "L-bracket", "L-bracket")})


# ---- all of them ---------------------------------------------------------------------------------

def pictures():
    out = {}
    for make in (cell_pictures, layout_pictures, contact_pictures, cover_pictures, exit_pictures, pack_pictures, tray_pictures,
                 motor_pictures, mount_pictures, servo_pictures, servo_mount_pictures):
        out.update(make())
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
