"""The pictures of Gear plate's and Engrave jig's choices, drawn with make_pictures.py's helpers and
palette (it calls `pictures(m)` with itself as `m`): gears in sheet, cut lines red, what the option
is about strong blue, sizes and arrows orange. The gears are true involutes, drawn here for the
picture only: the plugin's own come from omicore."""
import math


def inv(a):
    return math.tan(a) - a


def gear(z, m, s, centre, turn=0.0, alpha=20.0):
    """A spur gear's outline as a polygon on the card: `z` teeth of module `m`, `s` pixels a mm,
    about `centre`, turned `turn` radians (counter-clockwise as drawn)."""
    a = math.radians(alpha)
    rp = m * z / 2
    rb, ra, rf = rp * math.cos(a), rp + m, rp - 1.25 * m
    psi_p = math.pi / (2 * z)
    start = max(rf, rb)
    radii = [start + (ra - start) * (k / 7) ** 2 for k in range(8)]
    half = [psi_p + inv(a) - inv(math.acos(min(1.0, rb / r))) for r in radii]
    psi_root = psi_p + inv(a)
    pts = []
    step = 2 * math.pi / z
    for k in range(z):
        c = turn + k * step
        flank = [(r, c - h) for r, h in zip(radii, half)]
        if rf < rb:
            flank.insert(0, (rf, c - psi_root))
        pts += flank
        pts += [(ra, c + t * half[-1]) for t in (-0.5, 0.0, 0.5)]
        pts += [(r, c + (c - th)) for r, th in reversed(flank)]
        land0, land1 = c + psi_root, c + step - psi_root
        pts += [(rf, land0 + (land1 - land0) * t) for t in (0.25, 0.5, 0.75)]
    return [(centre[0] + s * r * math.cos(th), centre[1] - s * r * math.sin(th)) for r, th in pts]


def d_bore(m, c, r):
    """A D bore: a circle with a flat on top."""
    flat = 0.6 * r
    pts = []
    a0 = math.asin(flat / r)
    for k in range(25):
        th = math.pi - a0 + (math.pi + 2 * a0) * k / 24
        pts.append((c[0] + r * math.cos(th), c[1] - r * math.sin(th)))
    return m.poly(pts, m.CARD, m.CUT, 2.5)


def spur_card(m):
    c, s = (256, 206), 5.0
    out = [m.label("A spur gear on a bore")]
    out.append(m.poly(gear(24, 2, s, c), m.SHEET[0], m.INK, m.LINE))
    out.append(m.poly(gear(24, 2, s, c), "none", m.CUT, 2.0))
    out.append(d_bore(m, c, 2.5 * s))
    for t in (math.radians(45), math.radians(225)):
        out.append(m.circle((c[0] + 12 * s * math.cos(t), c[1] - 12 * s * math.sin(t)), 1.5 * s, m.CARD, m.CUT, 2.5))
    out.append(m.text((c[0] - 8.5 * s, c[1] - 6 * s), "1", 22, m.SCORE, halo=False))
    return out


def ring_card(m):
    c, s, z = (256, 214), 2.3, 48
    outer = 2 * z / 2 + 2.5 + 8
    out = [m.label("An internal ring: teeth in a rim")]
    inner = gear(z, 2, s, c, math.pi / z)
    # The ring's teeth are a gear's spaces: draw the toothed hole as a gear of the same size grown
    # by the clearance, inside the rim.
    rim = [(c[0] + outer * s * math.cos(t), c[1] - outer * s * math.sin(t)) for t in (2 * math.pi * k / 96 for k in range(96))]
    out.append(m.rings(rim, [inner], m.SUBJECT[0], m.INK, m.LINE))
    out.append(m.poly(inner, "none", m.CUT, 2.0))
    r_pin = (z + 2.5 + outer) / 2
    for k in range(3):
        t = 2 * math.pi * k / 3 + math.pi / 2
        out.append(m.circle((c[0] + r_pin * s * math.cos(t), c[1] - r_pin * s * math.sin(t)), 1.5 * s, m.CARD, m.CUT, 2.5))
    return out


def rack_card(m):
    s, x0, y_pitch = 3.6, 70, 196
    mm = 2.0
    p = math.pi * mm
    teeth = 10
    tan_a = math.tan(math.radians(20))
    pts = [(x0 + teeth * p * s, y_pitch + (1.25 * mm + 8) * s), (x0 + teeth * p * s, y_pitch + 1.25 * mm * s)]
    for i in reversed(range(teeth)):
        cx = (i + 0.5) * p
        sr, st = p / 4 + 1.25 * mm * tan_a, p / 4 - mm * tan_a
        pts += [(x0 + (cx + sr) * s, y_pitch + 1.25 * mm * s), (x0 + (cx + st) * s, y_pitch - mm * s), (x0 + (cx - st) * s, y_pitch - mm * s), (x0 + (cx - sr) * s, y_pitch + 1.25 * mm * s)]
    pts += [(x0, y_pitch + 1.25 * mm * s), (x0, y_pitch + (1.25 * mm + 8) * s)]
    out = [m.label("A rack: teeth along a bar")]
    out.append(m.poly(pts, m.SUBJECT[0], m.INK, m.LINE))
    out.append(m.poly(pts, "none", m.CUT, 2.0))
    for k in range(2):
        x = x0 + (k + 0.5) * teeth * p / 2 * s
        out.append(m.circle((x, y_pitch + (1.25 * mm + 4) * s), 1.5 * s, m.CARD, m.CUT, 2.5))
    out += m.arrow((150, 318), (362, 318))
    return out


def stack_card(m, kind):
    """Three layers seen from above, each drawn a little higher: straight, turned one way, or there
    and back."""
    titles = {"straight": "Every layer the same", "helical": "Each layer turned a step", "herringbone": "Turned up, then back"}
    out = [m.label(titles[kind])]
    turns = {"straight": [0, 0, 0], "helical": [0, 1, 2], "herringbone": [0, 1, 0]}[kind]
    step = math.radians(5)
    c0, s = (256, 236), 4.6
    shades = [m.SHEET[2], m.SHEET[1], m.SHEET[0]]
    for i, k in enumerate(turns):
        c = (c0[0], c0[1] - 22 * i)
        fill = m.SUBJECT[0] if (kind != "straight" and i == 2) else shades[i]
        pts = gear(18, 2, s, c, k * step)
        out.append(m.poly(pts, fill, m.INK, 2.2))
    top = (c0[0], c0[1] - 44)
    for x in (-9, 9):
        out.append(m.circle((top[0] + x * s, top[1]), 1.5 * s, m.CARD, m.CUT, 2.2))
    out.append(m.circle(top, 2.5 * s, m.CARD, m.CUT, 2.2))
    if kind == "helical":
        out.append(m.text((256, 352), "t · tan β / r a layer", 22))
    elif kind == "herringbone":
        out.append(m.text((256, 352), "no end thrust", 22))
    else:
        out.append(m.text((256, 352), "3 layers, 9 mm face", 22))
    return out


# ---- the jig -------------------------------------------------------------------------------------

def jig(m, art=None, marks=None, rows=2, cols=3):
    """A jig plate of pockets, each holding a round part (blue), seen from above: the plate's
    corners at (60, 92) and (452, 318)."""
    x0, y0, x1, y1 = 60, 92, 452, 318
    out = [m.rect(x0, y0, x1, y1, m.SHEET[0], m.INK, m.LINE, 8)]
    pw, ph, gap = 92, 72, 18
    left = x0 + (x1 - x0 - cols * pw - (cols - 1) * gap) / 2
    top = y0 + (y1 - y0 - rows * ph - (rows - 1) * gap) / 2
    for r in range(rows):
        for c in range(cols):
            px, py = left + c * (pw + gap), top + r * (ph + gap)
            out.append(m.rect(px, py, px + pw, py + ph, m.CARD, m.CUT, 2.5, 12))
            cx, cy = px + pw / 2, py + ph / 2
            out.append(m.rect(px + 6, py + 6, px + pw - 6, py + ph - 6, m.GREY[1], m.INK, 2, 9))
            if art == "serial":
                out.append(m.text((cx, cy + 9), f"{'AB'[r]}{c + 1}", 26, m.SUBJECT[2], halo=False))
            elif art == "text":
                out.append(m.text((cx, cy + 9), "OMI", 24, m.SUBJECT[2], halo=False))
            elif art == "sketch":
                star = []
                for k in range(10):
                    rr = 22 if k % 2 == 0 else 9
                    t = math.pi / 2 + k * math.pi / 5
                    star.append((cx + rr * math.cos(t), cy - rr * math.sin(t)))
                out.append(m.poly(star, "none", m.SUBJECT[2], 2.5))
    if marks == "crosshairs":
        for (x, y) in ((x0 + 14, y1 - 14), (x1 - 14, y0 + 14)):
            out += [m.line((x - 10, y), (x + 10, y), m.SUBJECT[1], 3), m.line((x, y - 10), (x, y + 10), m.SUBJECT[1], 3)]
    elif marks == "camera":
        for (x, y) in ((x0 + 14, y0 + 14), (x1 - 14, y0 + 14), (x0 + 14, y1 - 14), (x1 - 14, y1 - 14)):
            out.append(m.circle((x, y), 8, m.SUBJECT[1], m.INK, 1.5))
    return out


def jig_card(m, kind):
    if kind == "serial":
        return [m.label("A1, A2… each part its own")] + jig(m, "serial", "crosshairs")
    if kind == "text":
        return [m.label("The same text on every part")] + jig(m, "text", "crosshairs")
    if kind == "sketch":
        return [m.label("A sketch's curves on every part")] + jig(m, "sketch", "crosshairs")
    if kind == "none":
        return [m.label("The jig only: pockets and marks")] + jig(m, None, "crosshairs")
    if kind == "crosshairs":
        return [m.label("Two crosshairs: Print and Cut")] + jig(m, "serial", "crosshairs")
    if kind == "camera":
        return [m.label("Four dots for the head camera")] + jig(m, "serial", "camera")
    # No marks: the jig in the bed's origin corner.
    out = [m.label("No marks: the bed's origin corner")] + jig(m, "serial", None)
    out += [m.line((40, 330), (40, 70), m.DIM, 3), m.line((40, 330), (480, 330), m.DIM, 3), m.circle((40, 330), 6, m.DIM, m.DIM, 1)]
    return out


def pictures(m):
    out = {}
    for k, title, draw in (("spur", "Spur gear", spur_card), ("ring", "Internal ring", ring_card), ("rack", "Rack", rack_card)):
        out[f"gear-{k}"] = m.card(draw(m), title)
    for k, title in (("straight", "Straight"), ("helical", "Stepped helical"), ("herringbone", "Stepped herringbone")):
        out[f"stack-{k}"] = m.card(stack_card(m, k), title)
    for k, title in (("serial", "Serial numbers"), ("text", "Text"), ("sketch", "A sketch"), ("none", "None"), ("crosshairs", "Two crosshairs"), ("camera", "Four camera marks"), ("unmarked", "None")):
        out[f"jig-{k}"] = m.card(jig_card(m, k), title)
    return out
