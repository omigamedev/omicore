#!/usr/bin/env python3
"""Writes plugin-tests/*.json, and the designs some cases start from, from what the built plugin
makes in a headless SolidCraft: each case's body count and volume are measured here and become what
`solidcraft-cli plugin test` expects. Run it after ./build.sh --plugin omiwheels when a section or a
default changes, and read the diff: a volume that moved is a part that changed. This is OmiWheels'
list of cases; the workspace's tools/plugin_tests.py runs them.

A field shown only when another has a value other than its default (the tread when a rim builds
its tire) is given with that value: SolidCraft leaves out such a field when a script does not give
its controlling field. Fields shown at their controller's default are kept without it, and some
cases give them so. Every case expects the parts SolidCraft laid on a print face (the reply's
print_faces): all of them.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases, and the designs, when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))  # the workspace's tools/
from plugin_tests import PluginTests, cmd  # noqa: E402

wheels = PluginTests("omiwheels")

# The designs cases start from: a model at 1/24, one whose printer has no hole compensation, and
# one whose printer's first layers spread 0.3 mm, so bed edges take 0.6 mm chamfers.
designs = {
    "scale-24.sc": [cmd("parameters.add", name="omi_scale", expression="24")],
    "no-hole-compensation.sc": [cmd("parameters.add", name="print_hole_comp", expression="0 mm", unit="mm")],
    "elephant-foot-0.3.sc": [cmd("parameters.add", name="print_elephant_foot", expression="0.3 mm", unit="mm")],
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
    ("rim-hex-without-drive", "rim", "A 17 mm hex given without the drive, which is a hex unless set otherwise: kept, a 17 mm pocket", {"class": "truck", "hex": "17"}, None, None, None),
    ("rim-beadlock-elephant-foot", "rim", "A beadlock rim with 0.84 mm walls on a printer whose first layers spread 0.3 mm: the rim's and the ring's print faces clear of their 0.6 mm chamfers", {"beadlock": "ring", "wall": 0.84}, "elephant-foot-0.3.sc", None, None),
    ("rim-dish-elephant-foot", "rim", "A dish with a 0.84 mm barrel on the same printer: its print face on the barrel's foot, clear of the cone and the chamfer", {"face": "dish", "offset": 12, "wall": 0.84}, "elephant-foot-0.3.sc", None, None),
    ("tire", "tire", "Defaults: a 2.2 in buggy tire, staggered diamond blocks, hollow with a printed insert", {}, None, None, None, True),
    ("tire-slick-foam", "tire", "A slick tire, hollow for a bought foam insert", {"tread": "slick", "insert": "foam"}, None, None, None),
    ("tire-ribs-solid", "tire", "Ribs round a solid tire", {"tread": "ribs", "insert": "solid"}, None, None, None),
    ("tire-chevrons", "tire", "Chevrons, their arms leaning 35 degrees", {"tread": "chevrons"}, None, None, None),
    ("tire-crawler", "tire", "A 1.9 in crawler tire with crawler lugs", {"class": "crawler", "tread": "crawler"}, None, None, None),
    ("tire-beadlock", "tire", "A tire for a beadlock rim: flush with the rim's outer face", {"beadlock": "ring"}, None, None, None),
    ("tire-touring", "tire", "A 26 mm touring tire, slick and solid", {"class": "touring", "tread": "slick", "insert": "solid"}, None, None, None),
    ("tire-refused", "tire", "Too few lugs round the tire are refused", {"tread": "blocks", "lugs": 4}, None, None, "invalid_input"),
    ("tire-lugs-without-tread", "tire", "Lugs 3 mm tall given without the tread, which is blocks unless set otherwise: kept", {"lug_height": 3}, None, {"lug_height_mm": 3.0}, None),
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
    ("hub-free-bearings-9", "hub", "A free-turning 12 mm hex 9 thick on two MR105 bearings: its print face on the foot's flat ring, clear of the seat's chamfered mouth", {"style": "free", "bearing": "ball", "thickness": 9}, None, {"bearings": {"bearing": "MR105", "seat_mm": 10.15, "note": "press them in, one at each face"}}, None),
    ("hub-7-bore-4.5", "hub", "A 7 mm hex on a 4.5 mm axle: its print face on the flat ring between the foot's chamfer and the bore's mouth", {"hex": "7", "bore": 4.5}, None, None, None),
    ("hub-pin-without-style", "hub", "A 3 mm pin given without the style, which is pinned unless set otherwise: kept, a 3.35 mm slot", {"pin_diameter": 3}, None, {"pin_slot_mm": {"width": 3.35, "depth": 3.2}}, None),
    ("hub-refused-bore", "hub", "A bore whose chamfered mouth leaves a 7 mm hex's foot no flat ring to print on is refused", {"style": "free", "hex": "7", "bore": 5}, None, None, "invalid_input"),
]

# Edit part. The designs edits start from: a rim the user turned a quarter and lifted 100 mm, a
# wheel whose rim turned 90 degrees on its joint, a pinned hub with its printed pin, and a rim the
# user renamed. Each edit gives `op`, the record's key, and the inputs it changes, with any input
# that controls them.
T = [0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 100]  # a quarter turn about Z, then 100 up
designs.update({
    "recorded-rim-moved.sc": [wheels.entry("rim", {}), cmd("occurrence.move", occurrence=2, to_matrix=T)],
    "recorded-wheel.sc": [wheels.entry("rim", {"tire": True}), cmd("joint.drive", joint="Rim 55.9 x 30 axis", value=90)],
    "recorded-hub.sc": [wheels.entry("hub", {})],
    # The user renamed the rim's component and its body.
    "recorded-rim-renamed.sc": [wheels.entry("rim", {}), cmd("component.rename", component=1, name="Front wheel"), cmd("body.rename", body="Rim 55.9 x 30", name="Front rim")],
})
# The joints a wheel 35 wide has, which the edited one is made again with.
WHEEL_35 = wheels.measure("rim", {"tire": True, "width": 35})["reply"]["joints"] if not sys.argv[1:] or "rim-edit-wheel" in sys.argv[1:] else []
cases += [
    ("rim-edit-moved", "rim", "The recorded rim, which the user turned a quarter and lifted 100 mm, made 35 wide: its component, sketches and features changed in place, where the user put it", {"width": 35, "op": "1"}, "recorded-rim-moved.sc",
     {"edited": "in place", "record": "1", "components": ["Rim 55.9 x 35"]}, None, True),
    ("rim-edit-wheel", "rim", "The recorded wheel, its rim turned 90 degrees on its joint, made 35 wide: rim, tire and insert changed in place, joined again, the rim turned as it was", {"tire": True, "width": 35, "op": "1"}, "recorded-wheel.sc",
     {"edited": "in place", "record": "1", "joints": WHEEL_35}, None, True),
    ("hub-edit-style", "hub", "The recorded pinned hub made a clamping hex: built again in its component, its printed pin gone with its own", {"style": "clamp", "op": "1"}, "recorded-hub.sc",
     {"edited": "rebuilt", "record": "1"}, None, True),
    ("rim-edit-renamed", "rim", "The recorded rim, its component and body renamed by the user, made 35 wide: changed in place, keeping the user's names", {"width": 35, "op": "1"}, "recorded-rim-renamed.sc",
     {"edited": "in place", "record": "1", "bodies": ["Front rim"], "components": ["Front wheel"]}, None, True),
    ("edit-part", "edit", "Edit part finds the picked rim's record and asks for the rim's form; outside the app SolidCraft answers that the form needs it", {"part": [{"type": "body", "name": "Rim 55.9 x 30"}]}, "recorded-rim-moved.sc",
     None, "interactive_required"),
]

# Every part OmiWheels makes is printed: each body the reply lists lies on a print face.
wheels.write(designs, cases, only=sys.argv[1:], faces=lambda reply: reply.get("bodies", []))
