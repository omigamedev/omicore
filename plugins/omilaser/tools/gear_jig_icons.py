"""The icons of Gear plate, Engrave jig and Layout, drawn with make_icons.py's helpers and OmiGears'
icon kit (make_icons.py calls `icons(m)` with itself as `m`): what the command makes in the blue
roles, what it is made on in the grey ones. Few, well apart: at toolbar size the kit's 2.55 outlines
run together."""
import math


def gear_plate(m):
    """Gears from sheet: three gear layers stacked a little apart, each turned a step from the one
    below, the top one blue with its bore."""
    kit = m.kit
    dw = kit.Drawing("Gears from sheet")
    outline = kit.gear(10, 1.0, 0.78)
    t, gap = 0.17, 0.13
    for k in range(3):
        p = kit.turned(outline, math.radians(-9 * k))
        roles = kit.ACTIVE if k == 2 else kit.PASSIVE
        kit.prism(dw, [(0, p), (t, p)], roles, origin=(0, 0, k * (t + gap)), bore=0.22 if k == 2 else None)
    return dw


def engrave_jig(m):
    """Engraving jig: a plate with two pockets, a printed part standing in one, a crosshair at its
    corner."""
    kit = m.kit
    dw = kit.Drawing("Engraving jig")
    m.block(dw, -1.25, -0.8, 0.0, 1.25, 0.8, 0.2, kit.PASSIVE)
    for x in (-0.6, 0.6):
        dw.face([[(x - 0.42, -0.45, 0.2), (x + 0.42, -0.45, 0.2), (x + 0.42, 0.45, 0.2), (x - 0.42, 0.45, 0.2)]], kit.PASSIVE[2])
    kit.cylinder(dw, "z", (0.6, 0.0, 0.0), 0.32, 0, 0.62, kit.ACTIVE)
    dw.line([(-1.08, 0.62, 0.2), (-0.84, 0.62, 0.2)])
    dw.line([(-0.96, 0.5, 0.2), (-0.96, 0.74, 0.2)])
    return dw


def layout(m):
    """Lay out on a sheet: three parts laid flat on a sheet, a gap apart."""
    kit = m.kit
    dw = kit.Drawing("Lay out on a sheet")
    m.block(dw, -1.3, -1.0, -0.12, 1.3, 1.0, 0.0, kit.PASSIVE)
    t = 0.16
    m.block(dw, -1.1, -0.8, 0.0, -0.12, 0.8, t, kit.ACTIVE)
    m.block(dw, 0.12, 0.12, 0.0, 1.1, 0.8, t, kit.ACTIVE)
    m.block(dw, 0.12, -0.8, 0.0, 1.1, -0.12, t, kit.ACTIVE)
    return dw


def icons(m):
    return {"gear-plate": lambda: gear_plate(m), "engrave-jig": lambda: engrave_jig(m), "layout": lambda: layout(m)}
