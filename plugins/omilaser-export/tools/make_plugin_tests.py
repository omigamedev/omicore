#!/usr/bin/env python3
"""Writes plugin-tests/: the designs the cases export (laser parts named as OmiLaser names them,
built here with SolidCraft's own commands, and designs OmiLaser itself makes with its Engrave jig
and Layout), and the cases `solidcraft-cli plugin test` runs, from what the built exporter writes
in a headless SolidCraft. Each case expects the reply SolidCraft gave: the format, the plugin and
the file's size in bytes, which the exporter writes the same each time, so a size that moved is a
file that changed: read the diff of exports/. The files themselves are kept in
plugins/omilaser-export/exports/, for reading and for LightBurn. Before a case is written, what it
is about is checked in the file it exported (CHECKS): a case whose file fails is not written.

Run it after ./build.sh --plugin omilaser-export, and ./build.sh --plugin omilaser for the designs
OmiLaser makes (made again only when every case is written):

    python3 plugins/omilaser-export/tools/make_plugin_tests.py [case ...]   (all, when none is named)

Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import json
import math
import re
import shutil
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "tools"))  # the workspace's tools/
from plugin_tests import PluginTests, cmd, design_text, replace  # noqa: E402

PLUGIN = "omilaser-export"
EXPORTS = HERE.parent / "exports"
SHEET = 3.0  # mm


class Sketch:
    """A sketch as SolidCraft's design file keeps one (omicore::sketch's format): points by
    position, curves by their points' indices, every point fixed."""

    def __init__(self, name, z=0.0):
        self.name, self.z = name, z
        self.points = [[0.0, 0.0]]
        self.curves = []
        self.counters = {}

    def point(self, p):
        p = [round(p[0], 6) + 0.0, round(p[1], 6) + 0.0]
        if p in self.points:
            return self.points.index(p)
        self.points.append(p)
        return len(self.points) - 1

    def _id(self, kind):
        self.counters[kind] = self.counters.get(kind, 0) + 1
        return f"{kind}{self.counters[kind]}"

    def line(self, a, b):
        self.curves.append({"id": self._id("l"), "type": "line", "a": self.point(a), "b": self.point(b), "construction": False, "fixed": True})

    def polyline(self, pts, closed=False):
        pts = list(pts) + ([pts[0]] if closed else [])
        for a, b in zip(pts, pts[1:]):
            self.line(a, b)

    def arc(self, c, a, b):
        """Counter-clockwise about c from a to b."""
        self.curves.append({"id": self._id("a"), "type": "arc", "c": self.point(c), "a": self.point(a), "b": self.point(b), "construction": False, "fixed": True})

    def circle(self, c, r):
        self.curves.append({"id": self._id("c"), "type": "circle", "c": self.point(c), "r": r, "construction": False, "fixed": True})

    def spline(self, pts, closed=False):
        idx = [self.point(p) for p in pts] + ([self.point(pts[0])] if closed else [])
        curve = {"id": self._id("s"), "type": "spline", "pts": idx, "degree": 3, "construction": False, "fixed": True}
        if closed:
            curve["periodic"] = True
        self.curves.append(curve)

    def rounded_rect(self, x0, y0, w, h, r):
        x1, y1 = x0 + w, y0 + h
        self.line([x0 + r, y0], [x1 - r, y0])
        self.arc([x1 - r, y0 + r], [x1 - r, y0], [x1, y0 + r])
        self.line([x1, y0 + r], [x1, y1 - r])
        self.arc([x1 - r, y1 - r], [x1, y1 - r], [x1 - r, y1])
        self.line([x1 - r, y1], [x0 + r, y1])
        self.arc([x0 + r, y1 - r], [x0 + r, y1], [x0, y1 - r])
        self.line([x0, y1 - r], [x0, y0 + r])
        self.arc([x0 + r, y0 + r], [x0, y0 + r], [x0 + r, y0])

    def slot(self, a, b, r):
        """A stadium along X from a to b, r round."""
        self.line([a[0], a[1] - r], [b[0], b[1] - r])
        self.arc(b, [b[0], b[1] - r], [b[0], b[1] + r])
        self.line([b[0], b[1] + r], [a[0], a[1] + r])
        self.arc(a, [a[0], a[1] + r], [a[0], a[1] - r])

    def feature(self, component):
        plane = {"type": "origin", "name": "XY"} if self.z == 0 else {"type": "offset", "base": {"type": "origin", "name": "XY"}, "distance": f"{self.z} mm"}
        points = [{"id": "origin" if i == 0 else f"p{i}", "pos": p, "fixed": True} for i, p in enumerate(self.points)]
        counters = dict(self.counters, p=len(self.points) - 1)
        return {"type": "sketch", "name": self.name, "plane": plane, "component": component,
                "sketch": {"points": points, "curves": self.curves, "constraints": [], "counters": counters}}


def profile(kerf_in="geometry"):
    """OmiLaser's laser profile as design parameters: a 10 W blue diode cutting 3 mm birch plywood
    (xTool's D1 10 W settings, as omicore::laser writes them)."""
    rows = [
        ("laser_machine", "diode", "text"), ("laser_watts", "10", ""), ("laser_kerf", "0.1 mm", "mm"), ("laser_kerf_in", kerf_in, "text"),
        ("laser_material", "plywood", "text"), ("laser_sheet", "3 mm", "mm"),
        ("laser_cut_power", "100", ""), ("laser_cut_speed", "3", ""), ("laser_cut_passes", "2", ""),
        ("laser_score_power", "80", ""), ("laser_score_speed", "30", ""), ("laser_score_passes", "1", ""),
        ("laser_engrave_power", "90", ""), ("laser_engrave_speed", "60", ""), ("laser_engrave_passes", "1", ""),
        ("laser_engrave_interval", "0.1 mm", "mm"),
        ("laser_layer_cut", "C02", "text"), ("laser_layer_score", "C01", "text"), ("laser_layer_engrave", "C00", "text"), ("laser_layer_note", "T1", "text"),
    ]
    return [cmd("parameters.add", name=n, expression=e, unit=u, comment=f"Laser: {n[6:].replace('_', ' ')}") for n, e, u in rows]


def deck():
    cut = Sketch("Deck laser cut")
    cut.rounded_rect(0, 0, 120, 70, 6)
    for x, y in [(8, 8), (112, 8), (8, 62), (112, 62)]:
        cut.circle([x, y], 1.6)  # M3 clearance
    cut.slot([45, 18], [75, 18], 3)  # a battery strap
    cut.polyline([[48, 40], [72, 40], [72, 52], [48, 52]], closed=True)  # a switch window
    score = Sketch("Deck laser score", SHEET)
    score.line([60, 4], [60, 14])  # the centre mark
    score.polyline([[10, 30], [14, 26], [18, 30], [14, 34]], closed=True)  # O
    score.polyline([[21, 26], [21, 34], [25, 30], [29, 34], [29, 26]])  # M
    score.line([32, 26], [32, 34])  # I
    engrave = Sketch("Deck laser engrave", SHEET)
    engrave.spline([[88, 30], [100, 28], [108, 36], [100, 46], [88, 42]], closed=True)  # a badge
    engrave.circle([20, 52], 6)  # a ring: the inner circle stays unburnt
    engrave.circle([20, 52], 3)
    note = Sketch("Deck laser note", SHEET)
    note.polyline([[95, 58], [110, 58], [107, 61]])  # the grain's direction
    return "Deck", [cut, score, engrave, note], (0, 0)


def wheel():
    cut = Sketch("Wheel laser cut")
    cut.circle([0, 0], 25)
    r = 6 / math.cos(math.pi / 6)  # a 12 mm hex across flats
    cut.polyline([[r * math.cos(k * math.pi / 3), r * math.sin(k * math.pi / 3)] for k in range(6)], closed=True)
    for k in range(5):
        a = 2 * math.pi * k / 5 + math.pi / 2
        cut.circle([14 * math.cos(a), 14 * math.sin(a)], 4)
    score = Sketch("Wheel laser score", SHEET)
    score.circle([0, 0], 21)
    return "Wheel", [cut, score], (160, 35)


def kerf_comb():
    cut = Sketch("Kerf comb laser cut as drawn")
    widths = [2.8, 2.85, 2.9, 2.95, 3.0]
    pts, x = [[0, 0], [70, 0], [70, 20]], 70.0
    for w in reversed(widths):
        x -= 6
        pts += [[x, 20], [x, 8], [x - w, 8], [x - w, 20]]
        x -= w + 4
    pts += [[0, 20]]
    cut.polyline(pts, closed=True)
    score = Sketch("Kerf comb laser score", SHEET)
    x = 70.0
    for w in reversed(widths):
        x -= 6
        score.line([x - w / 2, 3], [x - w / 2, 6])
        x -= w + 4
    return "Kerf comb", [cut, score], (0, 90)


def hinge():
    cut = Sketch("Hinge laser cut")
    cut.rounded_rect(0, 0, 60, 40, 3)
    lines = Sketch("Hinge laser cut lines")
    for i in range(7):
        x = 22 + 2.5 * i
        if i % 2:
            lines.line([x, 4], [x, 18])
            lines.line([x, 22], [x, 36])
        else:
            lines.line([x, -0.0 + 9], [x, 31])
    return "Hinge", [cut, lines], (90, 90)


def engrave_grid():
    cut = Sketch("Engrave grid laser cut")
    cut.rounded_rect(0, 0, 50, 22, 2)
    sketches = [cut]
    for k, power in enumerate([20, 40, 60, 80]):
        s = Sketch(f"Engrave grid laser engrave {power}% 60 mm/s", SHEET)
        x = 4 + 11.5 * k
        s.polyline([[x, 8], [x + 8, 8], [x + 8, 16], [x, 16]], closed=True)
        sketches.append(s)
    score = Sketch("Engrave grid laser score", SHEET)
    for k in range(4):
        x = 4 + 11.5 * k
        score.line([x, 4], [x + 8, 4])
    sketches.append(score)
    return "Engrave grid", sketches, (160, 90)


def fin():
    """A part that stands on its edge in the design, as an assembled box's side does."""
    cut = Sketch("Fin laser cut")
    cut.polyline([[0, 0], [40, 0], [30, 25], [0, 25]], closed=True)
    return "Fin", [cut], None


def rover(kerf_in="geometry"):
    """An RC rover's laser parts, laid flat in the design except the fin, which stands up."""
    steps = profile(kerf_in)
    ids, moves, expected = 1, [], []
    for name, sketches, at in [deck(), wheel(), kerf_comb(), hinge(), engrave_grid(), fin()]:
        component, occurrence = ids, ids + 1
        steps.append(cmd("component.create", name=name, parent=0, grounded=False))
        expected.append((len(steps) - 1, component))
        ids += 2
        for s in sketches:
            steps.append(cmd("timeline.add", feature=s.feature(component)))
            ids += 1
        steps.append(cmd("solid.extrude", sketch=sketches[0].name, distance=SHEET, operation="new", name=name, body_name=name))
        ids += 1
        if at is None:
            moves.append(cmd("occurrence.move", occurrence=occurrence, axis=[1, 0, 0], angle="90 deg", translate=[0, 150, 0]))
        else:
            moves.append(cmd("occurrence.move", occurrence=occurrence, translate=[at[0], at[1], 0]))
    steps += moves
    steps.append(cmd("component.activate", component=0))
    return steps, expected


def no_laser_parts():
    """A plate with an outline sketch named as no laser part is."""
    plate = Sketch("Plate outline")
    plate.rounded_rect(0, 0, 50, 30, 4)
    return [cmd("component.create", name="Plate", parent=0, grounded=False), cmd("timeline.add", feature=plate.feature(1)),
            cmd("solid.extrude", sketch="Plate outline", distance=3, operation="new", name="Plate", body_name="Plate")], []


DESIGNS = {
    "rover.sc": rover(),
    "rover-kerf-on-layer.sc": rover("layer"),
    "no-laser-parts.sc": no_laser_parts(),
}
# omilaser-plates.sc is not written here: OmiLaser itself made it (its branch omilaser-1 at c0a2664,
# omilaser.laser, omilaser.plate and omilaser.plate with kind deck, all with their defaults), so the
# cases on it export laser parts exactly as OmiLaser builds and names them.

# Designs OmiLaser makes with its own entries, from its host tests' jig-parts.sc (a 30 x 20 x 8
# printed tag, a knob, a logo sketch), with its laser profile: a jig for the tag, and a design laid
# out on two 120 x 60 sheets (the jig on one, a gear and a grid plate on the other), each part
# still where it was made too. Made with OmiLaser's package, which ./build.sh --plugin omilaser
# makes.
TAG = [{"type": "body", "name": "Tag"}]
BY_OMILASER = {
    "omilaser-jig.sc": ("jig-parts.sc", [("laser", {}), ("engrave-jig", {"part": TAG})]),
    "omilaser-layout.sc": ("jig-parts.sc", [
        ("laser", {}), ("gear-plate", {"teeth": 12, "layers": 1}), ("plate", {"columns": 2, "rows": 2}),
        ("engrave-jig", {"part": TAG, "rows": 1, "columns": 2}), ("layout", {"width": 120, "height": 60}),
    ]),
    # A laminated gear's three layers, glued up one over the other where Gear plate made them.
    "omilaser-gear-stack.sc": ("jig-parts.sc", [("laser", {}), ("gear-plate", {"teeth": 12})]),
}
OMILASER_TESTS = HERE.parents[1] / "omilaser" / "plugin-tests"


def lbrn2_tree(text):
    """A LightBurn project's top-level groups, each with the groups it holds, its layers' cut
    settings by index ({index: {name: value}}) and its notes."""
    root = ET.fromstring(text)
    settings = {int(c.find("index").get("Value")): {e.tag: e.get("Value") for e in c} for c in root.findall("CutSetting")}
    groups = [s for s in root.findall("Shape") if s.get("Type") == "Group"]
    return root, groups, settings, root.find("Notes").get("Notes")


def shapes(group, layer=None):
    """Every shape a group holds, itself or in its groups, on `layer` (any, when None)."""
    out = []
    for s in group.find("Children"):
        if s.get("Type") == "Group":
            out += shapes(s, layer)
        elif layer is None or s.get("CutIndex") == str(layer):
            out.append(s)
    return out


def xs(shape):
    """A shape's x coordinates: a path's vertices, else its centre."""
    verts = shape.find("VertList")
    if verts is not None:
        return [float(x) for x in re.findall(r"V(-?[\d.]+) ", verts.text)]
    return [float(shape.find("XForm").text.split()[4])]


def artwork_layer(settings):
    """What a project must say of the jig's artwork's layer: C06, Jig artwork, its output off."""
    art = settings.get(6)
    if not art or art.get("name") != "Jig artwork" or art.get("doOutput") != "0":
        return [f"C06 is not the jig's artwork with its output off: {art}"]
    return []


def check_layout(text, by_design=False):
    """Two sheets, each a group of its parts' groups and nothing outside them; the jig's artwork in
    the jig's sheet; nothing where the parts were made (at the origin): side by side from there,
    or where Layout put the sheets, beside the printed parts at x 100 to 171."""
    root, groups, settings, notes = lbrn2_tree(text)
    problems = artwork_layer(settings)
    if len(groups) != 2 or root.findall("Shape[@Type='Path']"):
        problems.append(f"{len(groups)} top-level groups, not the two sheets'")
    for g in groups:
        held = [s for s in g.find("Children") if s.get("Type") == "Group"]
        if not held:
            problems.append("a sheet's group holds no part's group")
    jig_sheet = [g for g in groups if shapes(g, 6)]
    if len(jig_sheet) != 1 or not shapes(jig_sheet[0], 2):
        problems.append("the artwork is not on the jig's sheet")
    left = min(x for g in groups for s in shapes(g) for x in xs(s))
    if (by_design and left < 171) or (not by_design and abs(left) > 1e-6):
        problems.append(f"the leftmost shape is at x = {left}: parts where they were made, or a sheet out of place")
    if "on 2 layout sheets" not in notes:
        problems.append("the notes don't say the parts are on 2 layout sheets")
    return problems


def check_jig(text):
    """The jig and its artwork: the artwork on C06 with its output off, over the jig's pockets, the
    jig's crosshairs on the score layer."""
    root, groups, settings, notes = lbrn2_tree(text)
    problems = artwork_layer(settings)
    art = [s for g in groups for s in shapes(g, 6)]
    cut = [x for g in groups for s in shapes(g, 2) for x in xs(s)]
    if not art or not cut or not all(min(cut) < x < max(cut) for s in art for x in xs(s)):
        problems.append("the artwork is not over the jig")
    if not any(shapes(g, 1) for g in groups):
        problems.append("the jig's crosshairs are not on the score layer")
    if "C06 Jig artwork" not in notes:
        problems.append("the notes don't name the artwork's layer")
    return problems


def check_stack(text):
    """A stack's three layers where the design lays them: three parts' groups whose cuts lie side by
    side, none over another, the bottom one where it was made (about the origin), and the notes
    saying the other two moved."""
    root, groups, settings, notes = lbrn2_tree(text)
    spans = sorted((min(x), max(x)) for x in ([x for s in shapes(g, 2) for x in xs(s)] for g in groups) if x)
    problems = [] if len(spans) == 3 else [f"{len(spans)} parts with cuts, not the stack's 3 layers"]
    if any(a[1] >= b[0] for a, b in zip(spans, spans[1:])):
        problems.append(f"the layers' cuts overlap: {spans}")
    if spans and not spans[0][0] < 0 < spans[0][1]:
        problems.append(f"the bottom layer is not where it was made: {spans[0]}")
    if "lie over other parts in the design" not in notes and "lies over other parts in the design" not in notes:
        problems.append("the notes don't say which layers moved")
    return problems


def check_svg(text, sheets):
    """An SVG with the artwork in C06's cyan, and `sheets` layout sheets' groups."""
    problems = [] if 'stroke="#00E0E0"' in text else ["no stroke in C06's cyan"]
    found = len(re.findall(r'<g id="sheet-\d+">', text))
    if found != sheets:
        problems.append(f"{found} sheets' groups, not {sheets}")
    return problems


# What each case's file must show (a list of what it does not), beyond what its size tells.
CHECKS = {
    "lbrn2-omilaser-layout": check_layout,
    "lbrn2-omilaser-layout-as-placed": lambda t: check_layout(t, by_design=True),
    "svg-omilaser-layout": lambda t: check_svg(t, 2),
    "lbrn2-omilaser-jig": check_jig,
    "svg-omilaser-jig": lambda t: check_svg(t, 0),
    "lbrn2-omilaser-gear-stack-as-placed": check_stack,
}

# (case, slot, what it shows, options, design, error kind and message it expects instead)
CASES = [
    ("lbrn2", "lbrn2", "Defaults: the rover's parts in rows on a 400 × 400 mm sheet, each role on its LightBurn layer with the profile's settings, notes and the sheet on T1", {}, "rover.sc", None),
    ("lbrn2-as-placed", "lbrn2", "Where the design lays the parts flat: the fin stands up, so it is left out with a warning in the notes", {"placement": "design"}, "rover.sc", None),
    ("lbrn2-small-sheets", "lbrn2", "On 100 × 60 mm sheets 2 mm apart: several sheets, and the deck on one of its own", {"sheet_width": 100, "sheet_height": 60, "gap": 2}, "rover.sc", None),
    ("lbrn2-no-notes", "lbrn2", "Without the tool layer: no notes, no sheet outline", {"notes": False}, "rover.sc", None),
    ("lbrn2-kerf-on-layer", "lbrn2", "The profile makes up the kerf on the layer: the cut layer offsets by half the kerf, the comb and the hinge's slits go on a cut layer with none", {}, "rover-kerf-on-layer.sc", None),
    ("svg", "svg", "Defaults: red cuts, blue scores, black fills, in mm", {}, "rover.sc", None),
    ("svg-as-placed", "svg", "Where the design lays the parts flat", {"placement": "design"}, "rover.sc", None),
    ("svg-kerf-on-layer", "svg", "The kerf on the layer can't go in an SVG: the outlines as drawn, and a warning", {}, "rover-kerf-on-layer.sc", None),
    ("lbrn2-omilaser-plates", "lbrn2", "A grid plate and a deck made by OmiLaser itself, with its laser profile: 96 and 86 M3 holes, a servo window, strap slots, labels scored in its single-stroke font", {}, "omilaser-plates.sc", None),
    ("svg-omilaser-plates", "svg", "OmiLaser's grid plate and deck as an SVG", {}, "omilaser-plates.sc", None),
    ("lbrn2-omilaser-layout", "lbrn2", "A design OmiLaser laid out on two 120 x 60 sheets: each sheet a group of its parts' groups, side by side from the origin, the jig's artwork over the jig on its sheet, on C06 with its output off; nothing where the parts were made", {}, "omilaser-layout.sc", None),
    ("lbrn2-omilaser-layout-as-placed", "lbrn2", "The laid-out design where the design lays it: the sheets where Layout put them, beside the printed parts, and still nothing where the parts were made", {"placement": "design"}, "omilaser-layout.sc", None),
    ("svg-omilaser-layout", "svg", "The laid-out design as an SVG: a group for each sheet, the jig's artwork in C06's cyan", {}, "omilaser-layout.sc", None),
    ("lbrn2-omilaser-jig", "lbrn2", "OmiLaser's engraving jig round a printed tag, 2 x 3 pockets: its serial numbers over the pockets on C06 Jig artwork, its output off; the crosshairs scored on C01 and on T1", {}, "omilaser-jig.sc", None),
    ("svg-omilaser-jig", "svg", "The engraving jig as an SVG: the serial numbers in C06's cyan, which LightBurn puts on C06", {}, "omilaser-jig.sc", None),
    ("lbrn2-omilaser-gear-stack-as-placed", "lbrn2", "A laminated gear's three layers, glued up where Gear plate made them, where the design lays them: the bottom layer where it lies, each one above it 20 mm to the right of those below, so no cut runs over another", {"placement": "design"}, "omilaser-gear-stack.sc", None),
    ("lbrn2-refused-no-laser-parts", "lbrn2", "A design whose sketches name no laser part: refused, saying how OmiLaser names them", {}, "no-laser-parts.sc", ("unsupported", "the design has no laser parts")),
    ("svg-refused-empty-design", "svg", "An empty design: refused", {}, None, ("unsupported", "the design has no laser parts")),
]


def make_by_omilaser():
    """Makes the designs OmiLaser makes (BY_OMILASER) with its own package, and keeps each in
    plugin-tests/ when it differs from the one there."""
    laser = PluginTests("omilaser")
    try:
        for name, (base, entries) in BY_OMILASER.items():
            saved = laser.work / name
            laser.run([laser.entry(entry, params) for entry, params in entries], design_in=OMILASER_TESTS / base, save=saved)
            kept = HERE.parent / "plugin-tests" / name
            changed = not (kept.exists() and design_text(kept) == design_text(saved))
            if changed:
                replace(kept, source=saved)
            print(f"{name}: {'saved' if changed else 'unchanged'}")
    finally:
        laser.close()


def main(only):
    if not only:
        make_by_omilaser()
    tests = PluginTests(PLUGIN)
    EXPORTS.mkdir(exist_ok=True)
    if not only:
        for name, (steps, expected) in DESIGNS.items():
            results = tests.run(steps, save=tests.work / name)
            for step, component in expected:
                got = results[step].get("component")
                if got != component:
                    sys.exit(f"{name}: step {step} made component {got}, not {component}: the sketches went into the wrong components")
            changed = tests.save_design(name, steps)
            print(f"{name}: {'saved' if changed else 'unchanged'}")
    for name, slot, description, params, design, error in CASES:
        if only and name not in only:
            continue
        case = {"entry": slot, "description": description, "params": params}
        if design:
            case["design"] = design
        if error:
            case["expect"] = {"error": error[0], "message": error[1]}
        else:
            out = tests.work / f"{name}.{slot}"
            reply = tests.run([cmd("file.export", path=str(out), format=f"{PLUGIN}.{slot}", options=params)], design_in=(tests.tests / design) if design else None)[0]
            problems = CHECKS[name](out.read_text(encoding="utf-8")) if name in CHECKS else []
            if problems:
                sys.exit(f"{name}: the file it exported is not what the case is about, so it was not written: {'; '.join(problems)}")
            case["expect"] = {"reply": {"format": f"{PLUGIN}.{slot}", "plugin": "OmiLaser Export", "bytes": reply["bytes"]}}
            shutil.copyfile(out, EXPORTS / f"{name}.{slot}")
            print(f"{name}: {reply['bytes']} bytes")
        tests.write_case(name, case)
    tests.close()


if __name__ == "__main__":
    main(sys.argv[1:])
