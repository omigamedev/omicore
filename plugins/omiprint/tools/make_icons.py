#!/usr/bin/env python3
"""Draws OmiPrint's icons (icons/*.svg) in SolidCraft's toolbar style, as OmiGears' make_icons.py
draws its own and SolidCraft's icon style guide asks of a modelling feature: isometric volumes, the
result in the blue roles and what is there already in the grey ones, faces shaded by the way they
face (top, screen-left, screen-right), 2.55 ink outlines with round joins, in the icon SVG subset
(absolute M L A Z paths, palette colours only, no text). Every drawing is fitted to the same size
and centred on (32, 32).
usage: python3 tools/make_icons.py"""
import math
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "icons"
INK = "#34465b"
ACTIVE = ("#b9ddf8", "#328bd3", "#236ead")   # top, screen-left (+y) and screen-right (+x) faces
PASSIVE = ("#e2e8ef", "#b8c3cf", "#8e9faf")
STROKE = 2.55
EXTENT = 52.0      # the drawing's larger dimension; its outline adds 2.55, inside the guide's 58
C30 = math.sqrt(3) / 2


# ---- projection, faces and output (as OmiGears' make_icons.py) -----------------------------------

def iso(p):
    """SolidCraft's icon projection: x right and down, y left and down, z up, 30 degree diagonals."""
    x, y, z = p
    return ((x - y) * C30, (x + y) / 2 - z)


def newell(pts):
    nx = ny = nz = 0.0
    for (x1, y1, z1), (x2, y2, z2) in zip(pts, pts[1:] + pts[:1]):
        nx += (y1 - y2) * (z1 + z2)
        ny += (z1 - z2) * (x1 + x2)
        nz += (x1 - x2) * (y1 + y2)
    return nx, ny, nz


def visible(n):
    return n[0] + n[1] + n[2] > 1e-9


def shade(n, roles):
    """A face's colour by the way it faces: up, screen-left (+y) or screen-right (+x)."""
    nx, ny, nz = n
    if nz >= max(nx, ny):
        return roles[0]
    return roles[1] if ny >= nx else roles[2]


def depth(pts):
    return sum(x + y + z for x, y, z in pts) / len(pts)


class Arc:
    """An arc of the circle of radius r round `centre` across z, from angle a to b, written as SVG
    elliptical arcs."""
    def __init__(self, centre, r, a, b):
        self.centre, self.r, self.a, self.b = centre, r, a, b

    def point(self, phi):
        cx, cy, cz = self.centre
        return (cx + self.r * math.cos(phi), cy + self.r * math.sin(phi), cz)

    def samples(self):
        n = max(2, int(abs(self.b - self.a) / math.radians(10)) + 1)
        return [self.point(self.a + (self.b - self.a) * i / n) for i in range(n + 1)]

    def ellipse(self, k):
        (ax, ay), (bx, by) = (tuple(k * self.r * c for c in iso(e)) for e in ((1, 0, 0), (0, 1, 0)))
        s11, s22, s12 = ax * ax + bx * bx, ay * ay + by * by, ax * ay + bx * by
        mean, diff = (s11 + s22) / 2, math.hypot((s11 - s22) / 2, s12)
        rotation = math.degrees(0.5 * math.atan2(2 * s12, s11 - s22))
        return math.sqrt(mean + diff), math.sqrt(max(mean - diff, 0.0)), rotation, ax * by - ay * bx > 0


def points_of(ring):
    for item in ring:
        yield from (item.samples() if isinstance(item, Arc) else [item])


class Drawing:
    def __init__(self, title):
        self.title, self.ops = title, []   # (fill, stroke width or 0, [rings of 3-D points], closed)

    def face(self, rings, fill, stroke=True):
        self.ops.append((fill, STROKE if stroke else 0, rings, True))

    def line(self, pts):
        self.ops.append((None, STROKE, [pts], False))

    def underlay(self, rings):
        """The outer half of a body's silhouette line, drawn under its faces."""
        self.ops.append((None, STROKE, rings, True))

    def svg(self):
        flat = [iso(p) for _, _, rings, _ in self.ops for ring in rings for p in points_of(ring)]
        xs, ys = [x for x, _ in flat], [y for _, y in flat]
        k = EXTENT / max(max(xs) - min(xs), max(ys) - min(ys))
        ox, oy = 32 - k * (max(xs) + min(xs)) / 2, 32 - k * (max(ys) + min(ys)) / 2

        def num(v):
            s = f"{v:.2f}".rstrip("0").rstrip(".")
            return "0" if s in ("-0", "") else s

        def at(p):
            x, y = iso(p)
            return f"{num(ox + k * x)} {num(oy + k * y)}"

        out = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">', f"  <title>{self.title}</title>"]
        for fill, width, rings, closed in self.ops:
            d = ""
            for ring in rings:
                cmds, prev = [], None
                for item in ring:
                    if isinstance(item, Arc):
                        start = at(item.point(item.a))
                        if start != prev:
                            cmds.append(("L" if cmds else "M") + start)
                        rx, ry, rot, positive = item.ellipse(k)
                        pieces = max(1, math.ceil(abs(item.b - item.a) / math.pi - 1e-9))
                        for i in range(1, pieces + 1):
                            end = at(item.point(item.a + (item.b - item.a) * i / pieces))
                            sweep = int((item.b > item.a) == positive)
                            cmds.append(f"A{num(rx)} {num(ry)} {num(rot)} 0 {sweep} {end}")
                            prev = end
                    else:
                        p = at(item)
                        if p != prev:
                            cmds.append(("L" if cmds else "M") + p)
                        prev = p
                d += "".join(cmds) + ("Z" if closed else "")
            attrs = f'd="{d}" fill="{fill or "none"}"'
            if width:
                attrs += f' stroke="{INK}" stroke-width="{num(width)}" stroke-linejoin="round" stroke-linecap="round"'
            out.append(f"  <path {attrs}/>")
        out.append("</svg>")
        return "\n".join(out) + "\n"


# ---- bodies ----------------------------------------------------------------------------------------

def ccw(pts):
    area = sum(x1 * y2 - x2 * y1 for (x1, y1), (x2, y2) in zip(pts, pts[1:] + pts[:1]))
    return pts if area > 0 else pts[::-1]


def prism(dw, levels, roles):
    """A body along z: (z, outline) levels from the bottom to the cap, with as many points each; a
    scaled level makes a frustum. Its visible walls far ones first, then the cap."""
    levels = [(z, ccw(p)) for z, p in levels]
    quads = []
    for (z0, p0), (z1, p1) in zip(levels, levels[1:]):
        for i in range(len(p0)):
            j = (i + 1) % len(p0)
            q = [(*p0[i], z0), (*p0[j], z0), (*p1[j], z1), (*p1[i], z1)]
            n = newell(q)
            if visible(n):
                quads.append((depth(q), q, shade(n, roles), z0))
    sides = [(q, c, z0) for _, q, c, z0 in sorted(quads, key=lambda t: t[0])]
    z_cap, outline = levels[-1]
    cap = [(x, y, z_cap) for x, y in outline]
    dw.underlay([q for q, _, _ in sides] + [cap])
    for q, colour, z0 in sides:
        dw.face([q], colour, stroke=False)
        if z0 == levels[0][0]:
            dw.line([q[0], q[1]])
    dw.face([cap], roles[0])


def cylinder(dw, c, r, z0, z1, roles, cap=True):
    """A smooth cylinder along z about (c[0], c[1]): its visible side in two shades, its outline,
    then its cap."""
    lo, hi, split = math.radians(-45), math.radians(135), math.radians(24.5)
    near, far = (c[0], c[1], z1), (c[0], c[1], z0)

    def band(a, b):
        return [Arc(far, r, a, b), Arc(near, r, b, a)]

    for a, b in ((lo, split), (split, hi)):
        m = (a + b) / 2
        dw.face([band(a, b)], shade((math.cos(m), math.sin(m), 0), roles), stroke=False)
    dw.face([band(lo, hi)], None)
    if cap:
        dw.face([[Arc(near, r, 0, 2 * math.pi)]], roles[0])


def square(h, c=(0.0, 0.0)):
    return [(c[0] - h, c[1] - h), (c[0] + h, c[1] - h), (c[0] + h, c[1] + h), (c[0] - h, c[1] + h)]


def circle_pts(r, n=48, c=(0.0, 0.0)):
    return [(c[0] + r * math.cos(2 * math.pi * i / n), c[1] + r * math.sin(2 * math.pi * i / n)) for i in range(n)]


def hexagon(r, c=(0.0, 0.0), phase=0.0):
    return [(c[0] + r * math.cos(phase + k * math.pi / 3), c[1] + r * math.sin(phase + k * math.pi / 3)) for k in range(6)]


def nozzle(dw, c, z, roles=PASSIVE):
    """A printer's hot end with its tip at height z over (c): a heater block and a cone."""
    prism(dw, [(z, circle_pts(0.07, 24, c)), (z + 0.38, circle_pts(0.27, 24, c))], roles)
    prism(dw, [(z + 0.38, square(0.36, c)), (z + 0.74, square(0.36, c))], roles)


# ---- the icons -------------------------------------------------------------------------------------

def printer():
    """The printer profile: a part on the bed, the nozzle over it."""
    dw = Drawing("Printer profile")
    prism(dw, [(0.0, square(1.0)), (0.14, square(1.0))], PASSIVE)
    part = square(0.45, (0.1, 0.1))
    prism(dw, [(0.14, part), (0.6, part)], ACTIVE)
    nozzle(dw, (0.1, 0.1), 0.7)
    return dw


def fastener():
    """Fastener holes: a socket head screw over its counterbore in a plate."""
    dw = Drawing("Fastener holes")
    prism(dw, [(0.0, square(1.0)), (0.42, square(1.0))], PASSIVE)
    dw.face([[Arc((0.0, 0.0, 0.42), 0.5, 0, 2 * math.pi)]], PASSIVE[2])
    dw.face([[Arc((0.0, 0.0, 0.42), 0.24, 0, 2 * math.pi)]], INK, stroke=False)
    cylinder(dw, (0.0, 0.0), 0.2, 0.42, 0.78, ACTIVE, cap=False)
    cylinder(dw, (0.0, 0.0), 0.42, 0.78, 1.12, ACTIVE)
    dw.face([[(x, y, 1.12) for x, y in hexagon(0.17)]], ACTIVE[2])
    return dw


def print_group():
    """The ribbon button: a part printed in layers, the nozzle laying the next."""
    dw = Drawing("Print")
    prism(dw, [(0.0, square(0.8)), (0.3, square(0.8))], PASSIVE)
    nozzle(dw, (-0.42, -0.42), 0.36)
    top = square(0.44, (0.28, 0.28))
    prism(dw, [(0.3, top), (0.6, top)], ACTIVE)
    return dw


def tick(dw, at, size):
    """A check mark standing upright, facing the viewer, its corner at `at`."""
    u = (1 / math.sqrt(2), -1 / math.sqrt(2), 0.0)
    pts = [(0.0, 0.5), (0.13, 0.63), (0.35, 0.41), (0.87, 0.93), (1.0, 0.8), (0.35, 0.15)]
    ring = [(at[0] + size * s * u[0], at[1] + size * s * u[1], at[2] + size * (z - 0.4)) for s, z in pts]
    dw.face([ring], ACTIVE[1])


def print_check():
    """The print check: a part on the bed whose shelf overhangs, found (the blue roles), and a tick."""
    dw = Drawing("Print check")
    prism(dw, [(0.0, square(1.0)), (0.12, square(1.0))], PASSIVE)
    wall = [(-0.8, -0.5), (-0.35, -0.5), (-0.35, 0.5), (-0.8, 0.5)]
    prism(dw, [(0.12, wall), (1.0, wall)], PASSIVE)
    shelf = [(-0.35, -0.5), (0.4, -0.5), (0.4, 0.5), (-0.35, 0.5)]
    prism(dw, [(0.6, shelf), (0.82, shelf)], ACTIVE)
    tick(dw, (0.35, -0.75, 1.25), 1.0)
    return dw


def split():
    """Split: a part cut across, its top half lifted off, the dowels that join the halves between."""
    dw = Drawing("Split")
    prism(dw, [(0.0, square(0.9)), (0.42, square(0.9))], PASSIVE)
    for c in ((-0.5, 0.5), (0.5, -0.5)):
        cylinder(dw, c, 0.2, 0.42, 0.95, ACTIVE)
    prism(dw, [(1.15, square(0.9)), (1.57, square(0.9))], PASSIVE)
    return dw


def pencil(dw, tip, length, width, angle_deg):
    """SolidCraft's edit pencil, drawn on the screen as OmiGears' Edit gear draws it: its kit's own
    pencil (plugins/omigears/tools/make_icons.py), on this kit's drawing."""
    import importlib.util
    path = Path(__file__).resolve().parents[2] / "omigears" / "tools" / "make_icons.py"
    spec = importlib.util.spec_from_file_location("omigears_make_icons", path)
    gears = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(gears)
    gears.pencil(dw, tip, length, width, angle_deg)


def edit():
    """Edit part: a plate with a counterbored hole already cut, in grey, and SolidCraft's edit
    pencil over it."""
    dw = Drawing("Edit part")
    prism(dw, [(0.0, square(1.0)), (0.42, square(1.0))], PASSIVE)
    dw.face([[Arc((0.0, 0.0, 0.42), 0.5, 0, 2 * math.pi)]], PASSIVE[2])
    dw.face([[Arc((0.0, 0.0, 0.42), 0.24, 0, 2 * math.pi)]], INK, stroke=False)
    pencil(dw, (-0.1, 0.65), 1.95, 0.5, 45)
    return dw


ICONS = {"printer": printer, "print-check": print_check, "fastener": fastener, "split": split, "print": print_group, "edit": edit}


def main() -> None:
    OUT.mkdir(exist_ok=True)
    for name, make in ICONS.items():
        (OUT / f"{name}.svg").write_text(make().svg(), encoding="utf-8")
    print(f"wrote {len(ICONS)} icons to {OUT}")


if __name__ == "__main__":
    main()
