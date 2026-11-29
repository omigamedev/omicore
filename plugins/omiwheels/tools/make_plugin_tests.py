#!/usr/bin/env python3
"""Writes plugin-tests/*.json, and the designs some cases start from, from what the built plugin
makes in a headless SolidCraft: each case's body count and volume are measured here and become what
`solidcraft-cli plugin test` expects. Run it after ./build.sh --plugin omiwheels when a section or a
default changes, and read the diff: a volume that moved is a part that changed. This is OmiWheels'
list of cases; the workspace's tools/plugin_tests.py runs them.

A field shown only when another has a value (the tread when a rim builds its tire) is given with
that value: SolidCraft leaves out a field whose controlling field a script does not give.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases, and the designs, when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))  # the workspace's tools/
from plugin_tests import PluginTests, cmd  # noqa: E402

wheels = PluginTests("omiwheels")

# The designs cases start from: a model at 1/24, and one whose printer has no hole compensation.
designs = {
    "scale-24.sc": [cmd("parameters.add", name="omi_scale", expression="24")],
    "no-hole-compensation.sc": [cmd("parameters.add", name="print_hole_comp", expression="0 mm", unit="mm")],
}

# (file, entry, description, params, design, expected reply values, expected error, boxes)
cases = [
    ("rim", "rim", "Defaults: a 1/10 buggy rim from the scale, six spokes, a 12 mm hex drive over the wheel nut's recess, four vents", {}, None, None, None, True),
    ("rim-holes-pin", "rim", "A face with five holes and a pin drive: a slot for the axle's pin, no recess", {"face": "holes", "spokes": 5, "drive": "pin"}, None, None, None),
    ("rim-solid", "rim", "A solid face", {"face": "solid"}, None, None, None),
    ("rim-dish", "rim", "A dished face, its cone leaning 45 degrees, the hub's face 12 mm inboard", {"face": "dish", "offset": 12}, None, None, None),
    ("rim-beadlock", "rim", "A beadlock ring screwed to the outer face, its M2 screws in nut pockets", {"beadlock": "ring"}, None, None, None, True),
    ("rim-beadlock-inserts", "rim", "A beadlock whose screws go into heat-set inserts", {"beadlock": "ring", "beadlock_fixing": "insert"}, None, None, None),
    ("rim-with-tire", "rim", "A rim and its chevron tire with a printed insert, placed and joined", {"tire": True, "tread": "chevrons"}, None, None, None, True),
    ("rim-crawler", "rim", "A 1.9 in crawler rim with a beadlock and its crawler tire, the hub 5 mm inboard", {"class": "crawler", "beadlock": "ring", "offset": 5, "tire": True, "tread": "crawler"}, None, None, None),
    ("rim-truck", "rim", "A 2.8 in truck rim, its beadlock's screws tapped into it, with a block tire", {"class": "truck", "beadlock": "ring", "beadlock_fixing": "tapped", "tire": True, "tread": "blocks"}, None, None, None),
    ("rim-buggy8", "rim", "A 1/8 buggy rim on a 17 mm hex, with a slick tire on foam", {"class": "buggy8", "tire": True, "tread": "slick", "insert": "foam"}, None, None, None),
    ("rim-micro", "rim", "A 1.0 in micro crawler rim on a 7 mm hex, with its tire, printed solid", {"class": "micro", "tire": True, "tread": "crawler"}, None, None, None),
    ("rim-scale-24", "rim", "From the scale in a 1/24 design: a 23.3 mm rim on a 7 mm hex, with its tire", {"tire": True}, "scale-24.sc", {"bead_seat_mm": 23.3}, None),
    ("rim-no-compensation", "rim", "A printer that compensates its holes in the slicer: the hex pocket is 12.15 across", {}, "no-hole-compensation.sc", None, None),
    ("rim-refused", "rim", "A dished face with the hub centred is refused: the dish needs it inboard", {"face": "dish"}, None, None, "invalid_input"),
    ("tire", "tire", "Defaults: a 2.2 in buggy tire, staggered diamond blocks, hollow with a printed insert", {}, None, None, None, True),
    ("tire-slick-foam", "tire", "A slick tire, hollow for a bought foam insert", {"tread": "slick", "insert": "foam"}, None, None, None),
    ("tire-ribs-solid", "tire", "Ribs round a solid tire", {"tread": "ribs", "insert": "solid"}, None, None, None),
    ("tire-chevrons", "tire", "Chevrons, their arms leaning 35 degrees", {"tread": "chevrons"}, None, None, None),
    ("tire-crawler", "tire", "A 1.9 in crawler tire with crawler lugs", {"class": "crawler", "tread": "crawler"}, None, None, None),
    ("tire-beadlock", "tire", "A tire for a beadlock rim: flush with the rim's outer face", {"beadlock": "ring"}, None, None, None),
    ("tire-touring", "tire", "A 26 mm touring tire, slick and solid", {"class": "touring", "tread": "slick", "insert": "solid"}, None, None, None),
    ("tire-refused", "tire", "Too few lugs round the tire are refused", {"tread": "blocks", "lugs": 4}, None, None, "invalid_input"),
    ("hub", "hub", "Defaults: a pinned 12 mm hex hub and its printed pin", {}, None, None, None, True),
    ("hub-steel-pin", "hub", "A pinned hex for a bought steel pin", {"style": "pinned", "pin": "steel"}, None, None, None),
    ("hub-clamp", "hub", "A clamping hex: a split collar, its M3 screw threading into the print", {"style": "clamp"}, None, None, None),
    ("hub-clamp-nut", "hub", "A clamping hex whose screw goes into a nut lying in a pocket", {"style": "clamp", "nut": "nut"}, None, None, None),
    ("hub-setscrew", "hub", "A set-screw hex on a 5 mm D shaft, the screw's nut in a slot", {"style": "setscrew", "bore_shape": "d", "nut": "nut"}, None, None, None),
    ("hub-adaptor", "hub", "A wheel adaptor for a 6 mm D motor shaft, the wheel held by an M4 screw in its end", {"style": "adaptor", "bore_shape": "d"}, None, None, None),
    ("hub-free", "hub", "A free-turning hex on two MR85 bearings", {"style": "free", "bearing": "ball", "thickness": 7}, None, None, None),
    ("hub-17", "hub", "A pinned 17 mm hex", {"hex": "17"}, None, None, None),
    ("hub-scale-24", "hub", "From the scale in a 1/24 design: a 7 mm hex", {}, "scale-24.sc", {"hex_mm": 7.0}, None),
    ("hub-refused", "hub", "Bearings that don't fit a 4 mm thick hex are refused", {"style": "free", "bearing": "ball", "thickness": 4}, None, None, "invalid_input"),
]

wheels.write(designs, cases, only=sys.argv[1:])
