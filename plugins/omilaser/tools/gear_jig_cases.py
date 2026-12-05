"""Gear plate's, Engrave jig's and Layout's host cases, and the designs they start from, which
make_plugin_tests.py writes with OmiLaser's other cases. Every case that builds laser parts expects
its reply's print faces: each sheet body is laid on its bottom face, so it can be printed too, and a
face SolidCraft refuses fails the case. A field shown only when another has a value is given with
that value: SolidCraft leaves out a field whose controlling field a script does not give."""
from plugin_tests import cmd


def pick(name):
    """A body picked in the form."""
    return [{"type": "body", "name": name}]


def faces(*bodies):
    """What a case's reply holds when each of these bodies was laid on a print face."""
    return {"print_faces": list(bodies)}


def layers(stem, n):
    """A stack's layers, `<stem> layer 1` up to `n`; one alone is the stack's own name."""
    return [stem] if n == 1 else [f"{stem} layer {k}" for k in range(1, n + 1)]


TAG, KNOB = "Tag", "Knob"


def jig_parts():
    """Printed parts to engrave, each with its print face: a 30 x 20 x 8 tag lying on its bottom, a
    knob (a 22 mm round with a 4 mm boss on top) on its own; and a logo sketched for the artwork,
    a five-pointed star 14 mm across."""
    import math
    star = []
    for k in range(10):
        r = 7.0 if k % 2 == 0 else 3.0
        t = math.pi / 2 + k * math.pi / 5
        star.append([round(r * math.cos(t), 6), round(r * math.sin(t), 6)])
    points = [{"id": "origin", "pos": [0.0, 0.0], "fixed": True}] + [{"id": f"p{i + 1}", "pos": p, "fixed": True} for i, p in enumerate(star)]
    curves = [{"id": f"l{i + 1}", "type": "line", "a": i + 1, "b": (i + 1) % 10 + 1, "construction": False, "fixed": True} for i in range(10)]
    logo = {"type": "sketch", "name": "Logo", "plane": {"type": "offset", "base": {"type": "origin", "name": "XY"}, "distance": "40"},
            "sketch": {"points": points, "curves": curves, "constraints": [], "counters": {"p": 10, "l": 10}}}
    return [
        cmd("solid.box", length=30, width=20, height=8, corner=[100, 50, 0], body_name=TAG, name=TAG),
        cmd("body.print_face", body=TAG, point=[115, 60, 0]),
        cmd("solid.cylinder", radius=11, height=6, base=[160, 60, 0], body_name=KNOB, name=KNOB),
        cmd("solid.cylinder", radius=4, height=4, base=[160, 60, 6], operation="join", targets=[KNOB], name=f"{KNOB} boss"),
        cmd("body.print_face", body=KNOB, point=[165, 60, 0]),
        cmd("timeline.add", feature=logo),
    ]


def designs(tests):
    """The designs the cases start from: printed parts for the jigs, laser parts for the layouts
    (a gear stack and a grid plate made by OmiLaser, small: a design keeps its bodies' meshes, and
    a default gear stack and plate are 3 MB of them), and a laser profile that leaves the kerf to
    LightBurn's layer."""
    return {
        "jig-parts.sc": jig_parts(),
        "laser-parts.sc": [tests.entry("gear-plate", {"teeth": 12, "layers": 2}), tests.entry("plate", {"columns": 4, "rows": 3})],
        "kerf-in-layer.sc": [tests.entry("laser", {"kerf_in": "layer"})],
        "two-sheets.sc": [tests.entry("gear-plate", {"teeth": 12, "layers": 1}), tests.entry("gear-plate", {"teeth": 16, "layers": 1, "sheet": 6})],
        # A gear stack laid out on a 300 x 200 sheet, its left end only, then a gear made since.
        "laid-out.sc": [tests.entry("gear-plate", {"teeth": 12, "layers": 2}), tests.entry("layout", {}), tests.entry("gear-plate", {"teeth": 16, "layers": 1})],
    }


GEAR = "Gear z24 m2"
SMALL = "Gear z12 m2"

CASES = [
    ("gear-plate", "gear-plate", "Defaults: a 24-tooth module 2 spur gear cut as three 3 mm birch layers on two 3 mm pins, a 5 mm D bore, each layer numbered, the flanks grown half the kerf", {}, None, faces(*layers(GEAR, 3)), None, True),
    ("gear-plate-helical-left", "gear-plate", "A stepped left-hand helical gear: four layers, each turned 20° of helix further than the one below", {"style": "helical", "helix": 20, "hand": "left", "layers": 4}, None, faces(*layers(GEAR, 4)), None),
    ("gear-plate-herringbone", "gear-plate", "A stepped herringbone of 30 teeth: five layers turned up to the middle and back", {"teeth": 30, "style": "herringbone", "helix": 15, "layers": 5}, None, faces(*layers("Gear z30 m2", 5)), None),
    ("gear-plate-compound", "gear-plate", "A compound gear: 40 teeth in two layers, 14 teeth in three on top, on two 2 mm pins and one bore", {"teeth": 40, "compound": True, "teeth2": 14, "layers": 2, "layers2": 3, "pin_d": 2}, None, faces(*layers("Gear z40-14 m2", 5)), None),
    ("gear-plate-ring", "gear-plate", "An internal ring of 60 teeth in two layers, three pins in its rim", {"kind": "ring", "teeth": 60, "layers": 2, "pins": 3}, None, faces(*layers("Ring z60 m2", 2)), None),
    ("gear-plate-rack", "gear-plate", "A stepped helical rack of 20 teeth in three layers, its teeth moved along the bar a step a layer", {"kind": "rack", "teeth": 20, "layers": 3, "style": "helical", "helix": 10}, None, faces(*layers("Rack z20 m2", 3)), None),
    ("gear-plate-hex-press", "gear-plate", "One layer of 30 teeth of module 1.5 on a 6 mm hex shaft, its bore and four 2 mm pins pressed in", {"teeth": 30, "module": 1.5, "layers": 1, "bore": 6, "bore_shape": "hex", "bore_fit": "press", "pins": 4, "pin_d": 2, "pin_fit": "press"}, None, faces("Gear z30 m1.5"), None),
    ("gear-plate-solid", "gear-plate", "One layer of 16 teeth with no bore and no pins: a part without holes, its number scored once it is sheet metal", {"teeth": 16, "layers": 1, "bore": 0, "pins": 0}, None, faces("Gear z16 m2"), None),
    ("gear-plate-kerf-in-layer", "gear-plate", "A profile that leaves the kerf to LightBurn's layer: the teeth and holes drawn as they come out", {}, "kerf-in-layer.sc", faces(*layers(GEAR, 3)), None),
    ("gear-plate-refused-bore", "gear-plate", "A bore too big for the gear is refused before anything is built", {"bore": 40}, None, None, "invalid_input"),
    ("gear-plate-refused-pins", "gear-plate", "Pins with no room between the bore and the teeth are refused", {"teeth": 8, "pin_d": 5}, None, None, "invalid_input"),
    ("engrave-jig", "engrave-jig", "Defaults round the tag: six pockets, 2 x 3, 0.2 mm clear, two crosshairs, serial numbers A1 to B3 at the tag's height", {"part": pick(TAG)}, "jig-parts.sc", {**faces("Engrave jig 2x3"), "artwork_mm": [10.0, 6.67]}, None, True),
    ("engrave-jig-face-text", "engrave-jig", "The tag stood on its end face, picked: two pockets, the same text on each", {"part": [{"type": "face", "body": TAG, "point": [130, 60, 4]}], "rows": 1, "columns": 2, "artwork": "text", "text": "OMI"}, "jig-parts.sc", {**faces("Engrave jig 1x2"), "artwork_mm": [5.78, 2.67]}, None),
    ("engrave-jig-camera", "engrave-jig", "Twelve knobs, 3 x 4, four camera marks engraved at the corners", {"part": pick(KNOB), "rows": 3, "columns": 4, "registration": "camera", "border": 10}, "jig-parts.sc", faces("Engrave jig 3x4"), None),
    ("engrave-jig-sketch", "engrave-jig", "A sketched star scored on every tag: the jig as the defaults make it, the artwork the star's size", {"part": pick(TAG), "artwork": "sketch", "artwork_sketch": [{"type": "profile", "sketch": "Logo", "index": 0}]}, "jig-parts.sc", {**faces("Engrave jig 2x3"), "artwork_mm": [13.31, 12.66]}, None),
    ("engrave-jig-bare", "engrave-jig", "Just the jig: no artwork, no marks, the pockets cut to the tag itself", {"part": pick(TAG), "artwork": "none", "registration": "none", "clearance": 0}, "jig-parts.sc", faces("Engrave jig 2x3"), None),
    ("engrave-jig-refused-no-part", "engrave-jig", "No part picked is refused", {}, None, None, "invalid_input"),
    ("layout", "layout", "Every laser part of the design, a gear stack's two layers and a grid plate, laid on one 300 x 200 sheet", {}, "laser-parts.sc", {"placed": 3}, None, True),
    ("layout-small-sheets", "layout", "Three of each on 80 x 60 sheets, at most two: what doesn't fit is listed", {"copies": 3, "width": 80, "height": 60, "sheets": 2}, "laser-parts.sc", {"placed": 4}, None),
    ("layout-picked", "layout", "One gear layer picked, laid out alone", {"parts": pick(f"{SMALL} layer 2")}, "laser-parts.sc", {"placed": 1}, None),
    ("layout-two-thicknesses", "layout", "A gear cut from 3 mm sheet and one from 6 mm: each on a sheet of its own, the thickness read from its body", {}, "two-sheets.sc", {"placed": 2, "sheets": [{"thickness_mm": 3.0, "parts": [SMALL]}, {"thickness_mm": 6.0, "parts": ["Gear z16 m2"]}]}, None),
    ("layout-second-run", "layout", "Run again after a gear was made: the gear alone, on a sheet of its own 40 mm past the first sheet's outline, which its two layers fill only at its left end", {}, "laid-out.sc", {"placed": 1, "sheets": [{"name": "Layout sheet 1 (2)", "parts": ["Gear z16 m2"]}]}, None, True),
    ("layout-refused-gap", "layout", "A gap narrower than the kerf is refused", {"gap": 0.05}, "laser-parts.sc", None, "invalid_input"),
]
