#!/usr/bin/env python3
"""Writes plugin-tests/*.json, and the designs the fastener cases start from, from what the built
plugin makes in a headless SolidCraft: each case's body count and volume are measured here and become
what `solidcraft-cli plugin test` expects. Run it after ./build.sh --plugin omiprint when a size or a
default changes, and read the diff: a volume that moved is a hole that changed. This is OmiPrint's
list of cases; the workspace's tools/plugin_tests.py runs them.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases, and the designs, when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))  # the workspace's tools/
from plugin_tests import PluginTests, cmd  # noqa: E402

omiprint = PluginTests("omiprint")
run = omiprint.entry

# A box's faces, as SolidCraft lists them: their index.
TOP, BACK, LEFT, FRONT, RIGHT, BOTTOM = range(6)


def face(point, index, body="Plate"):
    """A face picked in the viewport, as the form sends it."""
    return {"type": "face", "body": body, "index": index, "point": point}


PLATE = cmd("solid.box", length=90, width=60, height=16, corner=[0, 0, 0], name="Plate", body_name="Plate")

# The designs the cases start from: (file, steps).
fixtures = {
    # A plate 90 x 60 x 16 on the bed.
    "plate.sc": [PLATE],
    # The same plate marked to print standing on its front face (-Y).
    "plate-on-its-side.sc": [PLATE, cmd("body.print_face", body="Plate", point=[45, 0, 8])],
    # A bracket drawn about its own origin in a component placed 100 along X and 50 along Y.
    "bracket.sc": [
        cmd("component.create", name="Bracket", grounded=False),
        cmd("solid.box", length=40, width=20, height=10, corner=[0, 0, 0], name="Bracket box", body_name="Bracket"),
        cmd("component.activate", component="root"),
        cmd("occurrence.move", occurrence=2, to_matrix=[1, 0, 0, 100, 0, 1, 0, 50, 0, 0, 1, 0]),
    ],
    # A design whose profile holds a 0.6 mm nozzle and a 5 mm layer.
    "bad-profile.sc": [
        cmd("parameters.add", name="print_nozzle", expression="0.6 mm", unit="mm"),
        cmd("parameters.add", name="print_layer", expression="5 mm", unit="mm"),
    ],
}

TOP_AT = lambda x, y: face([x, y, 16], TOP)  # noqa: E731
BED_AT = lambda x, y: face([x, y, 0], BOTTOM)  # noqa: E731
WALL_AT = lambda x, z: face([x, 0, z], FRONT)  # noqa: E731

# (file, entry, description, params, design, expected reply values, expected error, boxes)
cases = [
    ("printer", "printer", "Defaults: a Bambu Lab P2S with a 0.4 mm nozzle, written as 19 parameters; nothing is modelled", {}, None,
     {"thinnest_wall_mm": 0.84, "usable_bed_mm": [250.0, 250.0, 253.0]}, None),
    ("printer-repaired", "printer", "A design whose layer is 5 mm: saved with the 0.2 mm default, its 0.6 mm nozzle kept", {}, "bad-profile.sc",
     {"repaired": [{"parameter": "print_layer", "was": "is 5; it must be from 0.02 to 1.2"}], "thinnest_wall_mm": 1.26}, None),
    ("printer-refused", "printer", "A layer thicker than 0.8 x the nozzle is refused before anything is written", {"layer": 0.4}, None, None, "invalid_input"),
    ("printer-pieces", "printer", "The five test pieces as components, laid out on the bed, every body marked to print on its bottom", {"mode": "pieces"}, None,
     None, None, True),
    ("printer-press-fit", "printer", "The press-fit ladder alone, for a 3 mm pin", {"mode": "pieces", "ladder": False, "pin": 3, "fan": False, "bridge_ladder": False, "gap_card": False}, None,
     None, None, True),
    ("fastener", "fastener", "Defaults: an M3 clearance hole through the plate's top, its mouth bevelled and its foot chamfered on the bed", {"faces": [TOP_AT(20, 20)]}, "plate.sc",
     {"type": "clearance", "holes": 1}, None),
    ("fastener-grid", "fastener", "A grid of 3 x 2 M4 clearance holes, 12 by 10 mm, centred on the pick", {"size": "M4", "pattern": "grid", "columns": 3, "rows": 2, "pitch_x": 12, "pitch_y": 10, "faces": [TOP_AT(45, 30)]}, "plate.sc",
     {"holes": 6}, None),
    ("fastener-circle", "fastener", "Six M3 counterbores round a 15 mm circle on the bed face, each carried on bridge layers", {"type": "counterbore", "pattern": "circle", "count": 6, "radius": 15, "faces": [BED_AT(45, 30)]}, "plate.sc",
     {"holes": 6}, None),
    ("fastener-counterbore-bed", "fastener", "An M3 socket head counterbore opening on the bed: 3.6 mm deep, on the layer grid, and two bridge layers", {"type": "counterbore", "faces": [BED_AT(20, 20)]}, "plate.sc",
     None, None),
    ("fastener-counterbore-sacrificial", "fastener", "An M3 pan head counterbore on the bed with one solid layer to drill out", {"type": "counterbore", "head": "pan", "bridges": "sacrificial", "faces": [BED_AT(20, 20)]}, "plate.sc",
     None, None),
    ("fastener-countersink", "fastener", "An M4 countersink for an ISO 10642 head in the top", {"type": "countersink", "size": "M4", "csk": "iso10642", "faces": [TOP_AT(20, 20)]}, "plate.sc",
     None, None),
    ("fastener-inserts", "fastener", "Two M3 x 5.7 heat-set insert pockets: one in the top, one in the bed face with a 90 degree cone and a chamfer", {"type": "insert", "faces": [TOP_AT(20, 20), BED_AT(60, 20)]}, "plate.sc",
     {"holes": 2, "insert_iron": "245 °C for PETG"}, None),
    ("fastener-nut-bed", "fastener", "An M3 nut trap opening on the bed, the screw hole carried over it on four bridge layers", {"type": "nut", "faces": [BED_AT(20, 20)]}, "plate.sc",
     None, None),
    ("fastener-nut-slot", "fastener", "An M3 nut slid in from the nearest side, 3 mm under the top, bridge layers over its slot", {"type": "nut", "entry": "slot", "nut_depth": 3, "faces": [TOP_AT(25, 50)]}, "plate.sc",
     None, None),
    ("fastener-nut-wall", "fastener", "An M4 square nut in the front wall: a teardrop hole and a pocket turned 45 degrees", {"type": "nut", "size": "M4", "nut": "din562", "faces": [WALL_AT(30, 8)]}, "plate.sc",
     None, None),
    ("fastener-pilots", "fastener", "A PT 3.0 pilot in PETG, with its relief", {"type": "pilot", "faces": [TOP_AT(20, 20)]}, "plate.sc",
     None, None),
    ("fastener-pilot-machine-screw", "fastener", "A pilot for an M3 machine screw driven straight in, from the bed face: a cone at its mouth and its end", {"type": "pilot", "screw": "metric", "faces": [BED_AT(20, 20)]}, "plate.sc",
     None, None),
    ("fastener-thread", "fastener", "A printed M8 thread through the plate, with its start chamfer", {"type": "tapped", "thread": "M8", "faces": [TOP_AT(20, 20)]}, "plate.sc",
     None, None),
    ("fastener-slots", "fastener", "An M3 slot 8 mm long in the top, along X", {"type": "slot", "length": 8, "slot_axis": "x", "faces": [TOP_AT(20, 20)]}, "plate.sc",
     None, None),
    ("fastener-slot-wall", "fastener", "An M3 slot running up the front wall: round below, a teardrop above", {"type": "slot", "length": 4, "slot_axis": "z", "faces": [WALL_AT(45, 8)]}, "plate.sc",
     None, None),
    ("fastener-teardrop", "fastener", "An M5 clearance hole in the front wall: a truncated teardrop through the plate", {"size": "M5", "faces": [WALL_AT(20, 8)]}, "plate.sc",
     None, None),
    ("fastener-print-face", "fastener", "The plate marked to print on its front: a hole in its top lies in a wall then, and is a teardrop", {"faces": [TOP_AT(45, 30)]}, "plate-on-its-side.sc",
     None, None),
    ("fastener-component", "fastener", "An M3 nut trap in the top of a bracket placed in the design: built in the bracket's component", {"type": "nut", "faces": [face([110, 60, 10], TOP, "Bracket")]}, "bracket.sc",
     None, None),
    ("fastener-refused", "fastener", "A printed thread lying in a wall is refused before anything changes", {"type": "tapped", "faces": [WALL_AT(20, 8)]}, "plate.sc", None, "invalid_input"),
    ("fastener-off-the-face", "fastener", "A grid that runs off the picked face is refused", {"pattern": "grid", "columns": 6, "pitch_x": 20, "faces": [TOP_AT(45, 30)]}, "plate.sc", None, "invalid_input"),
]

omiprint.write(fixtures, cases, only=sys.argv[1:])
