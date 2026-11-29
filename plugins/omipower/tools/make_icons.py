#!/usr/bin/env python3
"""Draws OmiPower's icons (icons/*.svg) in SolidCraft's toolbar style, as OmiGears' do: one
isometric volume, the part the command makes in the blue roles and the bought part it holds in the
grey ones, faces shaded by the way they face (top, screen-left, screen-right), 2.55 ink outlines
with round joins, in the icon SVG subset (absolute M L A Z paths, palette colours only). Every
drawing is fitted to the same size and centred on (32, 32).
usage: python3 tools/make_icons.py"""
import math
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "icons"
INK = "#34465b"
ACTIVE = ("#b9ddf8", "#328bd3", "#236ead")   # top, screen-left (+y) and screen-right (+x) faces
PASSIVE = ("#e2e8ef", "#b8c3cf", "#8e9faf")
STROKE = 2.55
EXTENT = 52.0
C30 = math.sqrt(3) / 2
FRAMES = {"z": ((1, 0, 0), (0, 1, 0), (0, 0, 1)), "y": ((0, 0, 1), (1, 0, 0), (0, 1, 0)),
          "x": ((0, 1, 0), (0, 0, 1), (1, 0, 0))}


# ---- projection, faces and output ----------------------------------------------------------------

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
    nx, ny, nz = n
    if nz >= max(nx, ny):
        return roles[0]
    return roles[1] if ny >= nx else roles[2]


def depth(pts):
    return sum(x + y + z for x, y, z in pts) / len(pts)


def to3d(axis, origin, u, v, w):
    eu, ev, ew = FRAMES[axis]
    return tuple(origin[i] + u * eu[i] + v * ev[i] + w * ew[i] for i in range(3))


class Arc:
    """An arc of the circle of radius r round `centre` across `axis`, from angle a to b."""
    def __init__(self, axis, centre, r, a, b):
        self.axis, self.centre, self.r, self.a, self.b = axis, centre, r, a, b

    def point(self, phi):
        return to3d(self.axis, self.centre, self.r * math.cos(phi), self.r * math.sin(phi), 0)

    def samples(self):
        n = max(2, int(abs(self.b - self.a) / math.radians(10)) + 1)
        return [self.point(self.a + (self.b - self.a) * i / n) for i in range(n + 1)]

    def ellipse(self, k):
        eu, ev, _ = FRAMES[self.axis]
        (ax, ay), (bx, by) = (tuple(k * self.r * c for c in iso(e)) for e in (eu, ev))
        s11, s22, s12 = ax * ax + bx * bx, ay * ay + by * by, ax * ay + bx * by
        mean, diff = (s11 + s22) / 2, math.hypot((s11 - s22) / 2, s12)
        rotation = math.degrees(0.5 * math.atan2(2 * s12, s11 - s22))
        return math.sqrt(mean + diff), math.sqrt(max(mean - diff, 0.0)), rotation, ax * by - ay * bx > 0


def points_of(ring):
    for item in ring:
        yield from (item.samples() if isinstance(item, Arc) else [item])


def num(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


class Drawing:
    def __init__(self, title):
        self.title, self.ops = title, []   # (fill, stroke width or 0, [rings of 3-D points], closed, evenodd)

    def face(self, rings, fill, stroke=True, evenodd=False):
        self.ops.append((fill, STROKE if stroke else 0, rings, True, evenodd))

    def line(self, pts):
        self.ops.append((None, STROKE, [pts], False, False))

    def underlay(self, rings):
        self.ops.append((None, STROKE, rings, True, False))

    def paths(self, at, k, line=STROKE):
        """The drawing's SVG paths, `at` projecting a 3-D point to the canvas at scale k."""
        out = []
        for fill, width, rings, closed, evenodd in self.ops:
            d = ""
            for ring in rings:
                cmds, prev = [], None
                for item in ring:
                    if isinstance(item, Arc):
                        x, y = at(item.point(item.a))
                        start = f"{num(x)} {num(y)}"
                        if start != prev:
                            cmds.append(("L" if cmds else "M") + start)
                        rx, ry, rot, positive = item.ellipse(k)
                        pieces = max(1, math.ceil(abs(item.b - item.a) / math.pi - 1e-9))
                        for i in range(1, pieces + 1):
                            x, y = at(item.point(item.a + (item.b - item.a) * i / pieces))
                            end = f"{num(x)} {num(y)}"
                            sweep = int((item.b > item.a) == positive)
                            cmds.append(f"A{num(rx)} {num(ry)} {num(rot)} 0 {sweep} {end}")
                            prev = end
                    else:
                        x, y = at(item)
                        p = f"{num(x)} {num(y)}"
                        if p != prev:
                            cmds.append(("L" if cmds else "M") + p)
                        prev = p
                d += "".join(cmds) + ("Z" if closed else "")
            attrs = f'd="{d}" fill="{fill or "none"}"'
            if width:
                attrs += f' stroke="{INK}" stroke-width="{num(line)}" stroke-linejoin="round" stroke-linecap="round"'
            if evenodd:
                attrs += ' fill-rule="evenodd"'
            out.append(f"<path {attrs}/>")
        return out

    def svg(self):
        flat = [iso(p) for _, _, rings, _, _ in self.ops for ring in rings for p in points_of(ring)]
        xs, ys = [x for x, _ in flat], [y for _, y in flat]
        k = EXTENT / max(max(xs) - min(xs), max(ys) - min(ys))
        ox, oy = 32 - k * (max(xs) + min(xs)) / 2, 32 - k * (max(ys) + min(ys)) / 2

        def at(p):
            x, y = iso(p)
            return ox + k * x, oy + k * y

        out = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">', f"  <title>{self.title}</title>"]
        out += ["  " + p for p in self.paths(at, k)]
        out.append("</svg>")
        return "\n".join(out) + "\n"


# ---- bodies --------------------------------------------------------------------------------------

def polar(r, a, c=(0.0, 0.0)):
    return (c[0] + r * math.cos(a), c[1] + r * math.sin(a))


def ccw(pts):
    area = sum(x1 * y2 - x2 * y1 for (x1, y1), (x2, y2) in zip(pts, pts[1:] + pts[:1]))
    return pts if area > 0 else pts[::-1]


def walls(levels, roles, axis="z", origin=(0, 0, 0)):
    """The visible side faces between consecutive (w, outline) levels, far ones first."""
    quads = []
    for (w0, p0), (w1, p1) in zip(levels, levels[1:]):
        for i in range(len(p0)):
            j = (i + 1) % len(p0)
            q = [to3d(axis, origin, *p0[i], w0), to3d(axis, origin, *p0[j], w0),
                 to3d(axis, origin, *p1[j], w1), to3d(axis, origin, *p1[i], w1)]
            n = newell(q)
            if visible(n):
                quads.append((depth(q), q, shade(n, roles), w0))
    return [(q, colour, w0) for _, q, colour, w0 in sorted(quads, key=lambda t: t[0])]


def cap_colour(axis, roles):
    return shade(to3d(axis, (0, 0, 0), 0, 0, 1), roles)


def prism(dw, levels, roles, axis="z", origin=(0, 0, 0), holes=()):
    """An extruded outline: (w, outline) levels from the far end to the cap. Holes (centre, r) are
    drawn on the cap as dark ellipses."""
    levels = [(w, ccw(p)) for w, p in levels]
    sides = walls(levels, roles, axis, origin)
    w_cap, outline = levels[-1]
    cap = [to3d(axis, origin, u, v, w_cap) for u, v in outline]
    dw.underlay([q for q, _, _ in sides] + [cap])
    for q, colour, w0 in sides:
        dw.face([q], colour, stroke=False)
        if w0 == levels[0][0]:
            dw.line([q[0], q[1]])
    dw.face([cap], cap_colour(axis, roles))
    for c, r in holes:
        dw.face([[Arc(axis, to3d(axis, origin, c[0], c[1], w_cap), r, 0, 2 * math.pi)]], roles[2])


def box(dw, x0, y0, z0, x1, y1, z1, roles, holes=()):
    rect = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    prism(dw, [(z0, rect), (z1, rect)], roles, holes=holes)


def cylinder(dw, axis, origin, r, w0, w1, roles, cap=True):
    """A smooth cylinder: its visible side in two shades, its outline, then its cap at the +w end."""
    lo, hi = math.radians(-45), math.radians(135)
    split = math.radians(24.5 if axis == "z" else 45)
    near, far = to3d(axis, origin, 0, 0, w1), to3d(axis, origin, 0, 0, w0)

    def band(a, b):
        return [Arc(axis, far, r, a, b), Arc(axis, near, r, b, a)]

    for a, b in ((lo, split), (split, hi)):
        m = (a + b) / 2
        dw.face([band(a, b)], shade(to3d(axis, (0, 0, 0), math.cos(m), math.sin(m), 0), roles), stroke=False)
    dw.face([band(lo, hi)], None)
    if cap:
        dw.face([[Arc(axis, near, r, 0, 2 * math.pi)]], cap_colour(axis, roles))


def cell(dw, origin, r, length, roles, button=True):
    """A cell lying along +x from `origin`, its button at the far (+x) end."""
    cylinder(dw, "x", origin, r, 0, length, roles)
    if button:
        cylinder(dw, "x", origin, r * 0.38, length, length + r * 0.18, roles)


# ---- the icons -----------------------------------------------------------------------------------

def battery():
    """A holder with two cells lying in it between its end walls."""
    dw = Drawing("Battery holder")
    box(dw, -1.65, -1.0, 0, 1.65, 1.0, 0.42, ACTIVE)
    box(dw, -1.65, -1.0, 0.42, -1.4, 1.0, 1.0, ACTIVE)
    for y in (-0.48, 0.48):
        cell(dw, (-1.4, y, 0.62), 0.42, 2.6, PASSIVE, button=False)
    box(dw, 1.2, -1.0, 0.42, 1.45, 1.0, 1.0, ACTIVE)
    return dw


def tray():
    """A tray with rails round a pack."""
    dw = Drawing("Battery tray")
    rails = 0.62
    box(dw, -1.6, -1.0, 0, 1.6, 1.0, 0.18, ACTIVE)
    box(dw, -1.6, -1.0, 0.18, 1.6, -0.72, rails, ACTIVE)
    box(dw, -1.6, -1.0, 0.18, -1.32, 1.0, rails, ACTIVE)
    box(dw, -1.28, -0.68, 0.18, 1.28, 0.68, 1.05, PASSIVE)
    box(dw, 1.32, -1.0, 0.18, 1.6, 1.0, rails, ACTIVE)
    box(dw, -1.6, 0.72, 0.18, 1.6, 1.0, rails, ACTIVE)
    return dw


def motor_mount():
    """An L-bracket with a motor bolted to its face."""
    dw = Drawing("Motor mount")
    box(dw, -1.5, -1.0, 0, 0.25, 1.0, 0.22, ACTIVE)
    cylinder(dw, "x", (-1.45, 0, 1.0), 0.72, 0, 1.45, PASSIVE)
    box(dw, 0, -1.0, 0.22, 0.25, 1.0, 1.95, ACTIVE)
    cylinder(dw, "x", (0.25, 0, 1.0), 0.09, 0, 0.55, PASSIVE)
    return dw


def servo_mount():
    """A base with two posts, a servo standing between them on its ears."""
    dw = Drawing("Servo mount")
    box(dw, -1.6, -0.75, 0, 1.6, 0.75, 0.2, ACTIVE)
    box(dw, -1.5, -0.45, 0.2, -1.0, 0.45, 1.05, ACTIVE)
    box(dw, -0.95, -0.45, 0.2, 0.95, 0.45, 1.75, PASSIVE)
    box(dw, 1.0, -0.45, 0.2, 1.5, 0.45, 1.05, ACTIVE)
    box(dw, -1.5, -0.45, 1.05, 1.5, 0.45, 1.25, PASSIVE)
    box(dw, -0.95, -0.45, 1.25, 0.95, 0.45, 1.75, PASSIVE)
    cylinder(dw, "z", (-0.45, 0, 1.75), 0.24, 0, 0.3, PASSIVE)
    return dw


def power():
    """The Power group: a cell standing, its button up."""
    dw = Drawing("Power")
    cylinder(dw, "z", (0, 0, 0), 0.62, 0, 1.55, ACTIVE)
    cylinder(dw, "z", (0, 0, 0), 0.25, 1.55, 1.75, ACTIVE)
    return dw


def mounts():
    """The Mounts group: a motor standing on a plate."""
    dw = Drawing("Mounts")
    box(dw, -1.15, -1.15, 0, 1.15, 1.15, 0.25, ACTIVE)
    cylinder(dw, "z", (0, 0, 0), 0.72, 0.25, 1.55, PASSIVE)
    cylinder(dw, "z", (0, 0, 0), 0.12, 1.55, 1.95, PASSIVE)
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
    """Edit part: a battery holder already made, all of it in grey, and SolidCraft's edit pencil
    over it."""
    dw = Drawing("Edit part")
    box(dw, -1.65, -1.0, 0, 1.65, 1.0, 0.42, PASSIVE)
    box(dw, -1.65, -1.0, 0.42, -1.4, 1.0, 1.0, PASSIVE)
    for y in (-0.48, 0.48):
        cell(dw, (-1.4, y, 0.62), 0.42, 2.6, PASSIVE, button=False)
    box(dw, 1.2, -1.0, 0.42, 1.45, 1.0, 1.0, PASSIVE)
    pencil(dw, (-0.05, 0.85), 3.0, 0.78, 45)
    return dw


ICONS = {"battery": battery, "tray": tray, "motor-mount": motor_mount, "servo-mount": servo_mount, "power": power, "mounts": mounts, "edit": edit}


def main() -> None:
    OUT.mkdir(exist_ok=True)
    for name, make in ICONS.items():
        (OUT / f"{name}.svg").write_text(make().svg(), encoding="utf-8")
    print(f"wrote {len(ICONS)} icons to {OUT}")


if __name__ == "__main__":
    main()
