#!/usr/bin/env python3
"""Draws the pictures OmiWheels' forms show beside the options of a choice (pictures/*.png, named by
the options' `x-solidcraft-image`), in the style of OmiGears' (plugins/omigears/tools/
make_pictures.py, whose card, lines and 3-D scenes it uses): technical drawings on a light card,
512 x 384, the option's subject in blue, what is around it in grey, TPU in green.

The rims, tires and treads are drawn from the plugin's own geometry: `cargo run -p omiwheels
--example sections` prints the sections and lugs the commands build for a 1/10 buggy wheel. The
hubs are 3-D scenes in the icons' projection. Each picture is written as SVG to target/pictures/
and turned into PNG by Inkscape (on the PATH, or named by INKSCAPE).
usage: python3 tools/make_pictures.py [name ...]"""
import importlib.util
import json
import math
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OUT = HERE.parent / "pictures"
WORK = ROOT / "target" / "pictures" / "omiwheels"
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
TPU = ("#d6ead0", "#9cc48d", "#6f9e5f")       # light, middle, dark: printed TPU
FOAM = "#f4d9a6"
LINE, THIN = pics.LINE, pics.THIN
poly, circle, text, card = pics.poly, pics.circle, pics.text, pics.card


def geometry():
    done = subprocess.run(["cargo", "run", "--quiet", "-p", "omiwheels", "--example", "sections"], cwd=ROOT, capture_output=True, text=True, check=True)
    return json.loads(done.stdout)


def view(box, bounds):
    """The map from mm (x right, y up) to the card that fits `bounds` (x0, y0, x1, y1) in `box`."""
    (bx0, by0, bx1, by1), (x0, y0, x1, y1) = box, bounds
    k = min((bx1 - bx0) / (x1 - x0), (by1 - by0) / (y1 - y0))
    cx, cy = (bx0 + bx1) / 2 - k * (x0 + x1) / 2, (by0 + by1) / 2 + k * (y0 + y1) / 2
    return (lambda pts: [(cx + k * x, cy - k * y) for x, y in pts]), k


def mirror(pts):
    return [(-x, y) for x, y in pts]


def circ(r, n=96, c=(0.0, 0.0)):
    return [(c[0] + r * math.cos(2 * math.pi * i / n), c[1] + r * math.sin(2 * math.pi * i / n)) for i in range(n)]


def hatched(to, pts, fill, stroke=INK, step=7.0, colour=None):
    """A section's cut face: filled, outlined and hatched at 45° as a drawing shows a cut."""
    pid = f"h{abs(hash((tuple(map(tuple, pts)), fill))) % 10**8}"
    d = "M" + " L".join(f"{pics.num(x)} {pics.num(y)}" for x, y in to(pts)) + "Z"
    hatch = colour or GREY[2]
    return [f'<clipPath id="{pid}"><path d="{d}"/></clipPath>',
            f'<path d="{d}" fill="{fill}"/>',
            f'<g clip-path="url(#{pid})" stroke="{hatch}" stroke-width="1.6">' + "".join(
                f'<line x1="{-400 + i * step}" y1="400" x2="{i * step}" y2="0"/>' for i in range(int(1000 / step))) + "</g>",
            f'<path d="{d}" fill="none" stroke="{stroke}" stroke-width="{THIN}" stroke-linejoin="round"/>']


# ---- rims: the face from outside, and the rim's half-section ---------------------------------------

def rim_face(g, key, title):
    r = g["rims"][key]
    tip, inside, hub, seat = r["tip"], r["inside"], r["hub"], r["seat"]
    to, k = view((22, 30, 300, 354), (-tip, -tip, tip, tip))
    body = [pics.rings([to(circ(tip)), to(circ(inside))], GREY[1])]
    face = [to(circ(inside))]
    if key == "spokes":
        face += [to(w) for w in r["windows"]]
    elif key == "holes":
        inner, outer = hub + 1.0, inside - 1.0
        mid, n = (inner + outer) / 2, r["spokes"]
        d = min(0.8 * (outer - inner), 0.6 * 2 * math.pi * mid / n)
        face += [to(circ(d / 2, 48, (mid * math.cos(2 * math.pi * (j + 0.5) / n), mid * math.sin(2 * math.pi * (j + 0.5) / n)))) for j in range(n)]
    face.append(to(circ(hub)))
    body.append(pics.rings(face, BLUE[0] if key != "dish" else BLUE[1]))
    if key == "dish":
        # The cone, set back: rings closing in on the hub.
        for f in (0.82, 0.64, 0.46):
            rr = hub + f * (inside - hub)
            body.append(circle(to([(0, 0)])[0], k * rr, stroke=BLUE[2], width=2.5))
    body.append(circle(to([(0, 0)])[0], k * hub, fill=GREY[1]))
    body.append(circle(to([(0, 0)])[0], k * 2.25, fill=CARD))
    # The half-section beside it, the outer face at the bottom as it prints.
    prof = r["profile"]
    sto, _ = view((330, 40, 492, 344), (0, -1, tip + 1, r["width"] + 1))
    body += hatched(sto, prof, GREY[1])
    body.append(text((411, 368), "section", size=26, fill=INK))
    return card(body, title)


def rim_drive(g, key, title):
    """The hub's middle in section: a bought hex in its pocket over the wheel nut, or an axle's pin
    in its slot."""
    r = g["rims"]["spokes" if key == "hex" else "pin"]
    hub, mount = r["hub"], r["mount"]
    # The hub's part of the section: the profile cut off past the hub, either side of the axis.
    cut = [(min(x, hub + 7.0), y) for x, y in r["profile"] if y <= mount + 1e-9]
    to, k = view((40, 26, 472, 330), (-hub - 9, -3, hub + 9, mount + 6))
    body = []
    for side in (cut, mirror(cut)):
        body += hatched(to, side, GREY[1])
    # The pocket (12.35 across, 4 deep) or the slot (2.35 wide, 2.2 deep), cut from the hub's face.
    gap = (6.175, 4.0) if key == "hex" else (1.175, 2.2)
    body.append(poly(to([(-gap[0], mount - gap[1]), (gap[0], mount - gap[1]), (gap[0], mount + 0.3), (-gap[0], mount + 0.3)]), fill=CARD, stroke=None))
    # The axle, up from below through the hub.
    if key == "hex":
        body.append(poly(to([(-2.5, -3), (2.5, -3), (2.5, mount + 5), (-2.5, mount + 5)]), fill=GREY[0], width=THIN))
        # The bought hex in its pocket, and the wheel nut in its recess under the face.
        body.append(poly(to([(-6.0, mount - 4.0), (6.0, mount - 4.0), (6.0, mount + 2.0), (-6.0, mount + 2.0)]), fill=BLUE[1], width=THIN))
        body.append(poly(to([(-4.0, 0.2), (4.0, 0.2), (4.0, 2.9), (-4.0, 2.9)]), fill=BLUE[0], width=THIN))
        body.append(text(to([(0, mount + 3.2)])[0], "hex", size=30, fill=INK))
        body.append(text(to([(hub + 4.5, 1.0)])[0], "nut", size=28, fill=INK, anchor="start"))
    else:
        body.append(poly(to([(-2.5, -3), (2.5, -3), (2.5, mount + 5), (-2.5, mount + 5)]), fill=GREY[0], width=THIN))
        body.append(circle(to([(0, mount - 1.1)])[0], k * 1.0, fill=BLUE[1], width=THIN))
        body.append(poly(to([(-5.0, mount - 2.1), (5.0, mount - 2.1), (5.0, mount - 0.1), (-5.0, mount - 0.1)]), fill=BLUE[1], width=THIN))
        body.append(text(to([(0, mount + 2.2)])[0], "pin", size=30, fill=INK))
    body.append(text(to([(-hub - 4.5, mount / 2)])[0], "axle", size=26, fill=INK))
    return card(body, title)


def beadlock(g, key, title):
    """The outer bead in section: on a lip, or clamped by a screwed ring."""
    r = g["rims"]["spokes" if key == "none" else "ring"]
    t = g["tires"]["printed" if key == "none" else "ring"]
    below = t["below"]
    tire = [(x, y - below) for x, y in t["outline"]]
    seat, tip = r["seat"], r["tip"]
    to, k = view((30, 24, 482, 356), (seat - 9, -4.5, tip + 7, 15))
    body = []
    body += hatched(to, r["profile"], GREY[1])
    body += hatched(to, tire, TPU[0], colour=TPU[1])
    ring = r.get("ring")
    if ring:
        rt = ring["thickness"]
        body.append(poly(to([(ring["inner"], -rt), (ring["outer"], -rt), (ring["outer"], 0), (ring["inner"], 0)]), fill=BLUE[1], width=THIN))
        c = ring["circle"]
        body.append(poly(to([(c - 1.0, -rt - 1.3), (c + 1.0, -rt - 1.3), (c + 1.0, ring["seat_t"] + 0.3), (c - 1.0, ring["seat_t"] + 0.3)]), fill=GREY[0], width=THIN))
        body.append(poly(to([(c - 1.9, -rt - 1.4), (c + 1.9, -rt - 1.4), (c + 1.9, -rt), (c - 1.9, -rt)]), fill=GREY[0], width=THIN))
        body.append(text(to([(ring["outer"] + 0.6, -rt - 0.4)])[0], "ring", size=30, anchor="start"))
    else:
        body.append(text(to([(tip + 0.8, 1.6)])[0], "lip", size=30, anchor="start"))
    body.append(text(to([(seat + 4.5, 11.5)])[0], "tire", size=30, fill=TPU[2]))
    return card(body, title)


# ---- treads: the tire seen from the front, rolling towards you --------------------------------------

def tread(g, key, title):
    """The tire seen from in front of its tread, its axis up the card: what rolls on the ground."""
    tr = g["treads"][key]
    band, outside, width = tr["band"], tr["outside"], tr["width"]
    fit, k = view((24, 70, 488, 314), (-outside, -width / 2, outside, width / 2))
    # Drawn as (across, round) and turned: the round direction along the card.
    to = lambda pts: fit([(y, x) for x, y in pts])  # noqa: E731
    body = []
    # The band, its shoulders chamfered as the section has them.
    ch = 0.08 * (band - 27.95)
    band_pts = [(-width / 2, -band + ch), (-width / 2 + ch, -band), (width / 2 - ch, -band), (width / 2, -band + ch), (width / 2, band - ch), (width / 2 - ch, band), (-width / 2 + ch, band), (-width / 2, band - ch)]
    body.append(poly(to(band_pts), fill=TPU[1] if key != "slick" else TPU[0]))
    if key == "ribs":
        prof = tr["outline"]
        # The ribs' tops: where the section stands out past the band, as stripes round the tire.
        tops = [p for p in prof if p[0] > band + 1e-6]
        for a, b in zip(tops[::2], tops[1::2]):
            z0, z1 = a[1] - width / 2, b[1] - width / 2
            body.append(poly(to([(z0, -band), (z1, -band), (z1, band), (z0, band)]), fill=TPU[0], width=THIN))
    if key == "slick":
        for f in (-0.75, -0.4, 0.4, 0.75):
            body.append(poly(to([(-width / 2 + 1, f * band), (width / 2 - 1, f * band)]), stroke=TPU[1], width=2, closed=False))
    lugs, pitch, count = tr["lugs"], tr["pitch"], tr["count"]
    shapes = []
    for j in range(count):
        for lug in lugs:
            pts = []
            front = True
            for u, z in lug:
                a = (u + j * pitch) / band
                a = (a + math.pi) % (2 * math.pi) - math.pi
                if abs(a) > math.pi / 2 - 0.05:
                    front = False
                pts.append((z - width / 2, outside * math.sin(a)))
            if front:
                depth = min(math.cos((u + j * pitch) / band) for u, _ in lug)
                shapes.append((depth, pts))
    for _, pts in sorted(shapes):
        body.append(poly(to(pts), fill=TPU[0], width=THIN))
    return card(body, title)


# ---- inserts: the tire's half-section on its rim ---------------------------------------------------

def insert(g, key, title):
    t = g["tires"][key]
    r = g["rims"]["spokes"]
    below = t["below"]
    tire = [(x, y - below) for x, y in t["outline"]]
    to, k = view((30, 20, 482, 360), (r["inside"] - 3, -below - 1, t["outside"] + 1, t["width"] - below + 1))
    body = hatched(to, r["profile"], GREY[1])
    if key == "webs":
        # The chambered tire: its walls cut, its chambers (air) drawn over them, and a spoke seen
        # beyond the cut, across the first chamber.
        body += hatched(to, tire, TPU[0], colour=TPU[1])
        for cell in t["cells"]:
            cell = [(x, y - below) for x, y in cell]
            body.append(poly(to(cell), fill=CARD, stroke=INK, width=THIN))
        cell = [(x, y - below) for x, y in t["cells"][0]]
        xs, ys = [p[0] for p in cell], [p[1] for p in cell]
        body.append(text(to([(sum(xs) / len(xs), sum(ys) / len(ys))])[0], "air", size=28, fill=DIM))
    elif key == "solid":
        body += hatched(to, tire, TPU[0], colour=TPU[1], step=11)
        body.append(text(to([(t["band"] - 7, t["width"] / 2 - below)])[0], "infill", size=30, fill=TPU[2]))
    else:
        body += hatched(to, tire, TPU[0], colour=TPU[1])
        if t["insert"]:
            ins = [(x, y - below) for x, y in t["insert"]]
            body.append(poly(to(ins), fill=BLUE[0], stroke=BLUE[2], width=THIN))
            body.append(text(to([(sum(p[0] for p in ins) / len(ins), sum(p[1] for p in ins) / len(ins))])[0], "insert", size=28, fill=BLUE[2]))
        else:
            # The hollow, where a bought foam ring goes, filled with foam's bubbles.
            hollow = [(x, y - below) for x, y in t["hollow"]]
            body.append(poly(to(hollow), fill=FOAM, stroke=DIM, width=THIN))
            xs, ys = [p[0] for p in hollow], [p[1] for p in hollow]
            pid = "foam"
            d = "M" + " L".join(f"{pics.num(x)} {pics.num(y)}" for x, y in to(hollow)) + "Z"
            dots = "".join(f'<circle cx="{pics.num(cx)}" cy="{pics.num(cy)}" r="3" fill="{DIM}" fill-opacity="0.45"/>'
                           for i in range(40) for j in range(40)
                           for cx, cy in to([(min(xs) + 0.9 * i + 0.45 * (j % 2), min(ys) + 0.8 * j)]))
            body.append(f'<clipPath id="{pid}"><path d="{d}"/></clipPath><g clip-path="url(#{pid})">{dots}</g>')
            body.append(text(to([(sum(xs) / len(xs), sum(ys) / len(ys))])[0], "foam", size=30, fill=DIM))
    return card(body, title)


# ---- hubs: 3-D scenes ------------------------------------------------------------------------------

def hexagon(af, c=(0.0, 0.0), turn=0.0):
    corner = af / math.sqrt(3)
    return [kit.polar(corner, turn + k * math.pi / 3, c) for k in range(6)]


def hub_scene(style):
    s = pics.Scene()
    hexa = hexagon(1.2, turn=math.pi / 6)
    t = 0.5
    if style == "free":
        # The axle, the hex turning on it, and a bearing in each face.
        kit.cylinder(s.body(), "z", (0, 0, -0.5), 0.17, 0, 1.6, GREY)
        kit.prism(s.body(), [(0, hexa), (t, hexa)], BLUE)
        top = s.body()
        top.face([[kit.Arc("z", (0, 0, t), 0.42, 0, 2 * math.pi)]], GREY[1])
        top.face([[kit.Arc("z", (0, 0, t), 0.24, 0, 2 * math.pi)]], GREY[2])
        kit.cylinder(s.body(), "z", (0, 0, t), 0.17, 0, 0.6, GREY)
        return s
    if style == "pinned":
        kit.cylinder(s.body(), "z", (0, 0, -0.6), 0.2, 0, 0.6, GREY)
        kit.prism(s.body(), [(0, hexa), (t, hexa)], BLUE, bore=0.2)
        slot = s.body()
        slot.face([[(-0.09, -0.72, t), (0.09, -0.72, t), (0.09, 0.72, t), (-0.09, 0.72, t)]], INK)
        kit.cylinder(s.body(), "y", (0, -0.55, t + 0.02), 0.09, 0, 1.1, GREY)
        return s
    collar = 0.72 if style != "adaptor" else 1.0
    kit.prism(s.body(), [(0, hexa), (t, hexa)], BLUE)
    kit.cylinder(s.body(), "z", (0, 0, t), 0.74, 0, collar, BLUE)
    top = s.body()
    top.face([[kit.Arc("z", (0, 0, t + collar), 0.24, 0, 2 * math.pi)]], BLUE[2])
    z = t + collar / 2
    if style == "clamp":
        # The slit, and the clamp screw across it.
        top.face([[(0.2, -0.04, t + collar), (0.74, -0.04, t + collar), (0.74, 0.04, t + collar), (0.2, 0.04, t + collar)]], INK)
        kit.cylinder(s.body(), "y", (0.48, 0.55, z), 0.16, 0, 0.35, GREY)
    else:
        # The set screw, square to the shaft, and the shaft coming in from above: an adaptor's from
        # its motor.
        kit.cylinder(s.body(), "x", (0.7, 0, z), 0.13, 0, 0.3, GREY)
        kit.cylinder(s.body(), "z", (0, 0, t + collar), 0.22, 0, 0.7 if style == "setscrew" else 0.4, GREY)
        if style == "adaptor":
            kit.cylinder(s.body(), "z", (0, 0, t + collar + 0.4), 0.95, 0, 0.9, GREY)
    return s


# ---- tracks: links from above and from the side, pins, sprockets ----------------------------------

def link_outline(t):
    """A link from above, (x along the track, y across): its centre knuckle round pin A at x = 0,
    its outer knuckles round pin B at x = pitch, the bands between; a snap link's arms cut free by
    the slots beside them and its centre knuckle's corners chamfered for the studs."""
    p, r, e, h, a, c = t["pitch"], t["r"], t["end"], t["width"] / 2, t["outer"], t["centre"]
    if t["hinge"] == "snap":
        m = t["stud"]["reach"] + 0.3
        root = r + e + t["attach"]
        return [(-r, -c + m), (-r, c - m), (-r + m, c), (r + e, c), (r + e, h), (p + r, h), (p + r, h - a), (root, h - a), (root, c),
                (p - r - e, c), (p - r - e, -c), (root, -c), (root, -(h - a)), (p + r, -(h - a)), (p + r, -h), (r + e, -h), (r + e, -c), (-r + m, -c)]
    return [(-r, -c), (-r, c), (r + e, c), (r + e, h), (p + r, h), (p + r, h - a), (p - r - e, h - a), (p - r - e, -(h - a)), (p + r, -(h - a)),
            (p + r, -h), (r + e, -h), (r + e, -c)]


def shifted(pts, dx=0.0, dy=0.0):
    return [(x + dx, y + dy) for x, y in pts]


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def links_from_above(t, pin_fill=None, pin_style=None):
    """Two links from above, joined at a pin, the track's width across the card: the first in blue,
    the next in grey, their windows open, their horns along the edges, and the pin (or a snap
    link's studs) in `pin_fill`."""
    p, r, e, h = t["pitch"], t["r"], t["end"], t["width"] / 2
    w = t["window"] / 2
    fit, k = view((40, 24, 472, 336), (-h - 1.0, -r - 1.5, h + 1.0, 2 * p + r + 1.5))
    # Drawn with the track running up the card: (x, y) -> (y, x).
    to = lambda pts: fit([(y, x) for x, y in pts])  # noqa: E731
    body = []
    horn = t.get("horn_profile")
    for dx, fills in ((p, GREY), (0.0, BLUE)):
        body.append(poly(to(shifted(link_outline(t), dx)), fill=fills[0], width=THIN))
        body.append(poly(to(shifted(rect(r, -w, p - r - e, w), dx)), fill=CARD, width=THIN))
        if horn:
            hw = t["horn"]["width"]
            x0, x1 = horn[0][0], horn[1][0]
            for y0 in (h - hw, -h):
                body.append(poly(to(shifted(rect(x0, y0, x1, y0 + hw), dx)), fill=fills[1], width=THIN))
    if t["hinge"] == "snap":
        s = t["stud"]
        a, g = t["outer"], t["gap"]
        stand = g + s["reach"]
        for y0, y1 in ((h - a - stand, h - a), (-(h - a), -(h - a) + stand)):
            body.append(poly(to(rect(p - s["diameter"] / 2, y0, p + s["diameter"] / 2, y1)), fill=pin_fill or BLUE[2], width=THIN))
    elif pin_fill:
        d = t["pin"]["diameter"]
        half = h - 0.5
        body.append(poly(to(rect(p - d / 2, -half, p + d / 2, half)), fill=pin_fill, width=THIN))
        if pin_style == "melted":
            for y in (-half, half):
                body.append(circle(to([(p, y)])[0], k * 0.8 * d, fill=pin_fill, width=THIN))
        elif pin_style == "flats":
            for f in (-0.25, 0.25):
                body.append(poly(to([(p + f * d, -half + 0.6), (p + f * d, half - 0.6)]), stroke=BLUE[2], width=2, closed=False))
    return body


def link_kind(g, key, title):
    t = g["tracks"][key]
    return card(links_from_above(t, pin_fill=GREY[2] if key == "pinned" else BLUE[2]), title)


def pin_kind(g, key, title):
    t = g["tracks"][{"filament": "pinned", "filament3": "filament3", "printed": "printed", "steel": "steel"}[key]]
    fill = {"filament": TPU[1], "filament3": TPU[1], "printed": BLUE[1], "steel": GREY[2]}[key]
    style = {"filament": "melted", "filament3": "melted", "printed": "flats", "steel": None}[key]
    body = []
    for item in links_from_above(t, pin_fill=fill, pin_style=style):
        body.append(item.replace(BLUE[0], GREY[0]).replace(BLUE[1], GREY[1]) if fill != BLUE[1] else item.replace(BLUE[0], GREY[0]))
    return card(body, title)


def side_view(t, count=3):
    """Links from the side, outer face down as they print and run: their sides hatched, the pins'
    holes, and the ground under them."""
    p, r = t["pitch"], t["r"]
    top = 2 * r + (t["horn"]["height"] if t.get("horn") else 0.0)
    fit, k = view((24, 40, 488, 330), (-r - 1.0, -1.5, (count - 1) * p + p + r + 1.0, top + 1.0))
    body = [poly(fit([(-r - 1.0, -0.15), ((count - 1) * p + p + r + 1.0, -0.15)]), stroke=DIM, width=3, closed=False)]
    for i in range(count):
        fills = BLUE if i % 2 == 0 else (BLUE[1], BLUE[0], BLUE[2])
        outline, *holes = t["side"]
        body += hatched(fit, shifted(outline, i * p), fills[0], colour=fills[2])
        for hole in holes:
            body.append(poly(fit(shifted(hole, i * p)), fill=CARD, width=THIN))
        if t.get("horn_profile"):
            body.append(poly(fit(shifted(t["horn_profile"], i * p)), fill=fills[1], width=THIN))
    return body, fit, k


def grousers(g, key, title):
    t = g["tracks"][{"bar": "pinned", "flat": "flat"}[key]]
    body, fit, k = side_view(t)
    return card(body, title)


def sprocket_kind(g, key, title):
    """The sprocket from its outer face: its pockets with barrels seated in three of them, and how
    the axle drives it."""
    t = g["tracks"]["pinned" if key == "hex" else "pin"]
    s = t["sprocket"]
    tip = s["tip"]
    fit, k = view((60, 20, 452, 364), (-tip - 1, -tip - 1, tip + 1, tip + 1))
    body = [poly(fit(s["outline"][0]), fill=BLUE[0], width=THIN)]
    d = s["drive"]
    if d["type"] == "hex":
        body.append(circle(fit([(0, 0)])[0], k * d["recess"] / 2, fill=BLUE[1], width=THIN))
        body.append(poly(fit(hexagon(d["pocket"], turn=math.pi / 6)), fill=BLUE[2], width=THIN))
        body.append(circle(fit([(0, 0)])[0], k * d["hole"] / 2, fill=CARD, width=THIN))
    else:
        long = (s["boss"] or s["root"]) + 1.0
        body.append(poly(fit(rect(-d["slot"] / 2, -long, d["slot"] / 2, long)), fill=BLUE[2], width=THIN))
        body.append(circle(fit([(0, 0)])[0], k * d["hole"] / 2, fill=CARD, width=THIN))
    # Barrels seated in the top pockets, a link between each two.
    step = 2 * math.pi / s["teeth"]
    for j in (-1, 0, 1):
        a = math.pi / 2 + j * step
        c = (s["radius"] * math.cos(a), s["radius"] * math.sin(a))
        body.append(circle(fit([c])[0], k * t["r"], fill=GREY[1], width=THIN))
        body.append(circle(fit([c])[0], k * 0.9, fill=GREY[2], width=THIN))
    return card(body, title)


# ---- all of them ---------------------------------------------------------------------------------

def pictures():
    g = geometry()
    out = {}
    for key, title in [("spokes", "A face of spokes"), ("holes", "A face with holes"), ("solid", "A solid face"), ("dish", "A dished face")]:
        out[f"face-{key}"] = rim_face(g, key, title)
    out["drive-hex"] = rim_drive(g, "hex", "A hex drive")
    out["drive-pin"] = rim_drive(g, "pin", "A pin drive")
    out["beadlock-none"] = beadlock(g, "none", "The bead held by the lip")
    out["beadlock-ring"] = beadlock(g, "ring", "The bead clamped by a screwed ring")
    for key, title in [("slick", "Slick"), ("ribs", "Ribs"), ("blocks", "Blocks"), ("chevrons", "Chevrons"), ("crawler", "Crawler lugs")]:
        out[f"tread-{key}"] = tread(g, key, title)
    for key, title in [("webs", "Chambers, no insert"), ("printed", "A printed insert"), ("foam", "A foam insert"), ("solid", "A solid tire")]:
        out[f"insert-{key}"] = insert(g, key, title)
    out.update(pics.scenes({f"hub-{s}": (hub_scene(s), t) for s, t in [("pinned", "Pinned hex"), ("clamp", "Clamping hex"), ("setscrew", "Set-screw hex"), ("adaptor", "Wheel adaptor"), ("free", "Free-turning hex")]}))
    out["link-pinned"] = link_kind(g, "pinned", "Pinned links")
    out["link-snap"] = link_kind(g, "snap", "Snap links")
    for key, title in [("filament", "1.75 mm filament"), ("filament3", "2.85 mm filament"), ("printed", "A printed pin"), ("steel", "A steel pin")]:
        out[f"pin-{key}"] = pin_kind(g, key, title)
    for key, title in [("bar", "A grouser bar over every pin"), ("flat", "A flat face")]:
        out[f"grousers-{key}"] = grousers(g, key, title)
    out["sprocket-hex"] = sprocket_kind(g, "hex", "A hex drive")
    out["sprocket-pin"] = sprocket_kind(g, "pin", "A pin drive")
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
