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
    # 0.28 mm layers of 0.42 mm lines overhang at most 36.9°; a 0.6 mm nozzle's two lines are 1.26 mm.
    "layer-0.28.sc": [cmd("parameters.add", name="print_layer", expression="0.28 mm", unit="mm")],
    # A printer profile whose overhang limit is set to 35 degrees.
    "overhang-35.sc": [cmd("parameters.add", name="print_overhang", expression="35 deg", unit="deg")],
    "nozzle-0.6-scale-28.sc": [cmd("parameters.add", name="print_nozzle", expression="0.6 mm", unit="mm"), cmd("parameters.add", name="omi_scale", expression="28")],
    "nozzle-0.6-scale-16.sc": [cmd("parameters.add", name="print_nozzle", expression="0.6 mm", unit="mm"), cmd("parameters.add", name="omi_scale", expression="16")],
    "scale-16.sc": [cmd("parameters.add", name="omi_scale", expression="16")],
    "nozzle-0.2.sc": [cmd("parameters.add", name="print_nozzle", expression="0.2 mm", unit="mm")],
}

# (file, entry, description, params, design, expected reply values, expected error, boxes)
cases = [
    ("rim", "rim", "Defaults: a 1/10 buggy rim from the scale, six spokes, a 12 mm hex drive over the wheel nut's recess, four vents", {}, None, None, None, True),
    ("rim-holes-pin", "rim", "A face with five holes and a pin drive: a slot for the axle's pin, no recess", {"face": "holes", "spokes": 5, "drive": "pin"}, None, None, None),
    ("rim-solid", "rim", "A solid face", {"face": "solid"}, None, None, None),
    ("rim-dish", "rim", "A dished face, its cone leaning 45 degrees, the hub's face 12 mm inboard", {"face": "dish", "offset": 12}, None, None, None),
    ("rim-beadlock", "rim", "A beadlock ring screwed to the outer face, its M2 screws in nut pockets", {"beadlock": "ring"}, None, None, None, True),
    ("rim-beadlock-inserts", "rim", "A beadlock whose screws go into heat-set inserts", {"beadlock": "ring", "beadlock_fixing": "insert"}, None, None, None),
    ("rim-with-tire", "rim", "A rim and its chevron tire, closed and chambered, no insert: its spokes medium, placed and joined", {"tire": True, "tread": "chevrons"}, None, None, None, True),
    ("rim-crawler", "rim", "A 1.9 in crawler rim with a beadlock and its crawler tire, the hub 5 mm inboard", {"class": "crawler", "beadlock": "ring", "offset": 5, "tire": True, "tread": "crawler"}, None, None, None),
    ("rim-truck", "rim", "A 2.8 in truck rim, its beadlock's screws tapped into it, with a block tire", {"class": "truck", "beadlock": "ring", "beadlock_fixing": "tapped", "tire": True, "tread": "blocks"}, None, None, None),
    ("rim-buggy8", "rim", "A 1/8 buggy rim on a 17 mm hex, with a slick tire on foam", {"class": "buggy8", "tire": True, "tread": "slick", "insert": "foam"}, None, None, None),
    ("rim-micro", "rim", "A 1.0 in micro crawler rim on a 7 mm hex, with its tire, chambered", {"class": "micro", "tire": True, "tread": "crawler"}, None, None, None),
    ("rim-scale-24", "rim", "From the scale in a 1/24 design: a 23.3 mm rim on a 7 mm hex, with its tire", {"tire": True}, "scale-24.sc", {"bead_seat_mm": 23.3}, None),
    ("rim-micro-layer-0.28", "rim", "A micro crawler rim on 0.28 mm layers, whose 36.9 degree overhang limit steepens its slopes: made 13.5 mm wide, not refused, with its tire", {"class": "micro", "tire": True, "tread": "crawler"}, "layer-0.28.sc", {"width_mm": 13.5}, None),
    ("rim-scale-28-nozzle-0.6", "rim", "From the scale at 1/28 with a 0.6 mm nozzle, whose lips are two 0.63 mm lines, 1.26 thick: made 11 mm wide, not refused; its face solid, as windows 0.2 mm from inside to outside would fuse shut", {}, "nozzle-0.6-scale-28.sc", {"width_mm": 11.0, "lip_mm": {"height": 0.8, "thickness": 1.26}}, None),
    ("rim-no-compensation", "rim", "A printer that compensates its holes in the slicer: the hex pocket is 12.15 across", {}, "no-hole-compensation.sc", None, None),
    ("rim-refused", "rim", "A dished face with the hub centred is refused: the dish needs it inboard", {"face": "dish"}, None, None, "invalid_input"),
    ("rim-hex-without-drive", "rim", "A 17 mm hex given without the drive, which is a hex unless set otherwise: kept, a 17 mm pocket", {"class": "truck", "hex": "17"}, None, None, None),
    ("rim-beadlock-elephant-foot", "rim", "A beadlock rim with 0.84 mm walls on a printer whose first layers spread 0.3 mm: the rim's and the ring's print faces clear of their 0.6 mm chamfers", {"beadlock": "ring", "wall": 0.84}, "elephant-foot-0.3.sc", None, None),
    ("rim-dish-elephant-foot", "rim", "A dish with a 0.84 mm barrel on the same printer: its print face on the barrel's foot, clear of the cone and the chamfer", {"face": "dish", "offset": 12, "wall": 0.84}, "elephant-foot-0.3.sc", None, None),
    ("tire", "tire", "Defaults: a 2.2 in buggy tire, staggered diamond blocks, closed round its rim and chambered: pointed-arch chambers, 19 medium spokes, no insert, the blocks' tips chamfered so they grow out of the band", {}, None, {"insert": {"type": "chambers"}}, None, True),
    ("tire-printed-insert", "tire", "A buggy tire hollow for a printed insert, the default before chambers: still built, its insert a second part", {"insert": "printed"}, None, {"insert": {"type": "printed"}}, None),
    ("tire-soft", "tire", "A chambered buggy tire with soft spokes: fewer, as far apart as the chamber is tall", {"firmness": "soft"}, None, {"insert": {"spokes": {"stiffness": "soft"}}}, None),
    ("tire-firm", "tire", "A chambered buggy tire with firm spokes: three lines thick, closer", {"firmness": "firm"}, None, {"insert": {"spokes": {"stiffness": "firm"}}}, None),
    ("tire-no-spokes", "tire", "A chambered buggy tire without spokes: the arches and the air hold it up", {"firmness": "none"}, None, {"insert": {"spokes": {"stiffness": "none"}}}, None),
    ("tire-monster-firm", "tire", "A 3.8 in monster tire, chambered with firm spokes: the most a tire is built with", {"class": "monster", "tread": "blocks", "firmness": "firm"}, None, None, None, True),
    ("tire-overhang-35", "tire", "A buggy tire on a printer whose overhang limit is 35 degrees: the chamfer of its shoulder on the bed, its lugs and its chambers' roofs lean 35 degrees, as the rim's slopes do", {}, "overhang-35.sc", None, None),
    ("tire-slick-foam", "tire", "A slick tire, hollow for a bought foam insert", {"tread": "slick", "insert": "foam"}, None, None, None),
    ("tire-ribs-solid", "tire", "Ribs round a solid tire", {"tread": "ribs", "insert": "solid"}, None, None, None),
    ("tire-chevrons", "tire", "Chevrons, their arms leaning 35 degrees", {"tread": "chevrons"}, None, None, None),
    ("tire-monster-chevrons", "tire", "Monster chevrons, whose flat tops stood 1.5 mm past the tire's circle at their ends: turned round to its 165 mm", {"class": "monster", "tread": "chevrons"}, None, None, None, True),
    ("tire-crawler", "tire", "A 1.9 in crawler tire with crawler lugs", {"class": "crawler", "tread": "crawler"}, None, None, None),
    ("tire-beadlock", "tire", "A tire for a beadlock rim: flush with the rim's outer face", {"beadlock": "ring"}, None, None, None),
    ("tire-touring", "tire", "A 26 mm touring tire, slick and solid", {"class": "touring", "tread": "slick", "insert": "solid"}, None, None, None),
    ("tire-touring-dialog", "tire", "A touring tire from the dialog, which gives the insert as the form shows it, chambered: too small for chambers, printed solid with a warning, not refused", {"class": "touring", "insert": "webs"}, None, {"insert": {"type": "none"}}, None),
    ("tire-scale-16-dialog", "tire", "From the scale at 1/16, the insert given as the dialog does, chambered: a 53 mm tire too small for chambers, printed solid with a warning, not refused", {"insert": "webs"}, "scale-16.sc", {"insert": {"type": "none"}}, None),
    ("tire-nozzle-0.2", "tire", "A chambered buggy tire on a 0.2 mm nozzle: its walls two 0.21 mm lines, its spokes reaching into them less than half a wall, so the spokes either side of a ring stay apart", {}, "nozzle-0.2.sc", {"insert": {"type": "chambers"}}, None),
    ("tire-monster-slick", "tire", "A 3.8 in monster tire, slick and hollow for a printed insert: the hollow's corner is cut off a wall inside the tread's 2.74 mm shoulder, which it broke through", {"class": "monster", "tread": "slick", "insert": "printed"}, None, None, None),
    ("tire-monster-ribs", "tire", "A ribbed monster tire on a 0.84 mm tread layer, chambered: its chambers keep that wall inside the shoulder", {"class": "monster", "tread": "ribs", "tread_layer": 0.84}, None, None, None),
    ("tire-refused", "tire", "Too few lugs round the tire are refused", {"tread": "blocks", "lugs": 4}, None, None, "invalid_input"),
    ("tire-lugs-without-tread", "tire", "Lugs 3 mm tall given without the tread, which is blocks unless set otherwise: kept", {"lug_height": 3}, None, {"lug_height_mm": 3.0}, None),
    ("hub", "hub", "Defaults: a pinned 12 mm hex hub and its printed pin", {}, None, None, None, True),
    ("hub-steel-pin", "hub", "A pinned hex for a bought steel pin", {"style": "pinned", "pin": "steel"}, None, None, None),
    ("hub-clamp", "hub", "A clamping hex: a split collar, its M3 screw threading into the print, the slit stopping at the cone's top so the cone's neck is a closed ring", {"style": "clamp"}, None, None, None),
    ("hub-clamp-nut", "hub", "A clamping hex whose screw goes into a nut lying in a pocket", {"style": "clamp", "nut": "nut"}, None, None, None),
    ("hub-clamp-layer-0.28", "hub", "A clamping hex on 0.28 mm layers: its collar stands on a cone from the hex's flats leaning 36.9 degrees, the overhang limit, and its screw's teardrops lean 36.6, a quarter degree inside it", {"style": "clamp"}, "layer-0.28.sc", None, None, True),
    ("hub-clamp-square-layer-0.28", "hub", "A clamping hex with a square bore on 0.28 mm layers, as main built it: its screw's teardrops keep their plumb sides plumb where the arc meets them, so SolidCraft cuts them", {"style": "clamp", "bore_shape": "square"}, "layer-0.28.sc", None, None, True),
    ("hub-clamp-hex-bore", "hub", "A clamping hex with a hexagon bore, which main failed to build (SolidCraft found no face use at a common edge of the screw's hole): its teardrops' plumb sides plumb, it builds", {"style": "clamp", "bore_shape": "hex"}, None, None, None, True),
    ("hub-clamp-nut-layer-0.28", "hub", "A clamping 17 mm hex with its nut on 0.28 mm layers: the screw's clearance in the nut's jaw cut flat where its point would rise through the pocket's roof", {"style": "clamp", "hex": "17", "nut": "nut"}, "layer-0.28.sc", None, None, True, 2e-5),
    ("hub-adaptor-17-layer-0.28", "hub", "A 17 mm wheel adaptor on 0.28 mm layers: its wheel screw's hole ends in a cone leaning 36.9 degrees, the overhang limit, cut flat two layers under the shaft's bore", {"style": "adaptor", "hex": "17"}, "layer-0.28.sc", None, None, True, 2e-5),
    ("hub-free-layer-0.28", "hub", "A free-turning 12 mm hex on two ball bearings on 0.28 mm layers: the last of the seat's bridges takes in the 0.14 mm sliver of a layer it left under the upper seat", {"style": "free", "bearing": "ball"}, "layer-0.28.sc", None, None, True, 2e-5),
    ("hub-setscrew", "hub", "A set-screw hex on a 5 mm D shaft, the screw's nut in a slot, the collar wide enough to keep two lines of wall at the slot's corners", {"style": "setscrew", "bore_shape": "d", "nut": "nut"}, None, None, None),
    ("hub-setscrew-collar-10", "hub", "A set-screw hex with its nut, typed the 10 mm collar a design or script could have before the nut's slot kept two lines at its corners: raised to the 10.1 mm the wider collar's cone needs, and said so", {"style": "setscrew", "nut": "nut", "hex": "12", "collar": 10}, None, {"collar_mm": {"length": 10.1}}, None),
    ("hub-adaptor", "hub", "A wheel adaptor for a 6 mm D motor shaft, the wheel held by an M4 x 16 screw in its end, through its washer and the 1/10 buggy rim's 8 mm hub", {"style": "adaptor", "bore_shape": "d"}, None, {"wheel_screw": {"size": "M4", "length_mm": 16.0, "wheel_hub_mm": 8.0, "thread_depth_mm": 8.0}}, None),
    ("hub-adaptor-17", "hub", "A wheel adaptor for a 17 mm hex wheel: its M5 x 25 screw takes a 20 mm fender washer, which spans the wheel's 13 mm centre hole, the M12 axle's clearance, and reaches through the 1/8 buggy rim's 11.5 mm hub into a hole deepened to 12.6", {"style": "adaptor", "hex": "17"}, None, {"wheel_screw": {"size": "M5", "length_mm": 25.0, "wheel_hub_mm": 11.5, "thread_depth_mm": 12.6, "shaft_bore_depth_mm": 9.703109, "washer": {"inside_mm": 5.3, "outside_mm": 20.0, "kind": "fender washer", "spans_mm": 13.0}}}, None),
    ("hub-free", "hub", "A free-turning hex on two MR85 bearings: the lower seat's roof on the layer boundary nearest the bearing's width, bridged by a hanging hole, the axle's hole going on round from the bridges to the upper seat", {"style": "free", "bearing": "ball", "thickness": 7}, None, None, None),
    ("hub-17", "hub", "A pinned 17 mm hex", {"hex": "17"}, None, None, None),
    ("hub-scale-24", "hub", "From the scale in a 1/24 design: a 7 mm hex", {}, "scale-24.sc", {"hex_mm": 7.0}, None),
    ("hub-refused", "hub", "Bearings that don't fit a 4 mm thick hex are refused", {"style": "free", "bearing": "ball", "thickness": 4}, None, None, "invalid_input"),
    ("hub-free-bearings-9", "hub", "A free-turning 12 mm hex 9 thick on two MR105 bearings: its print face on the foot's flat ring, clear of the seat's chamfered mouth", {"style": "free", "bearing": "ball", "thickness": 9}, None, {"bearings": {"bearing": "MR105", "seat_mm": 10.15, "note": "press them in, one at each face"}}, None),
    ("hub-7-bore-4.5", "hub", "A 7 mm hex on a 4.5 mm axle: its print face on the flat ring between the foot's chamfer and the bore's mouth", {"hex": "7", "bore": 4.5}, None, None, None),
    ("hub-pin-without-style", "hub", "A 3 mm pin given without the style, which is pinned unless set otherwise: kept, a 3.35 mm slot", {"pin_diameter": 3}, None, {"pin_slot_mm": {"width": 3.35, "depth": 3.2}}, None),
    ("hub-refused-bore", "hub", "A bore whose chamfered mouth leaves a 7 mm hex's foot no flat ring to print on is refused", {"style": "free", "hex": "7", "bore": 5}, None, None, "invalid_input"),
    ("hub-adaptor-refused-bore", "hub", "An adaptor's 12 mm hex 12 thick on a 12 mm shaft is refused: the shaft's bore would come down into the hex, past the floor over its wheel screw, through its flats", {"style": "adaptor", "hex": "12", "thickness": 12, "bore": 12}, None, None, "invalid_input"),
    ("track", "track", "Defaults: a 1/10 track, 48 links of 11 mm on 1.75 mm filament pins round a 12-tooth sprocket on a 12 mm hex, an idler on its tensioner and five road wheels, geared to turn together", {}, None, {"links": 48, "centre_distance_mm": {"asked": 200.0, "built": 198.0}}, None),
    ("track-link", "track", "One link as it prints: its side, the knuckles' room and their bevels, the window and two guide horns", {"parts": "link"}, None, None, None, True),
    ("track-link-printed-pin", "track", "One link and its printed pin, lying beside it", {"parts": "link", "pin": "printed"}, None, None, None, True),
    ("track-snap", "track", "Flat snap links: studs on the arms, their hole a teardrop over the studs' sweep", {"link": "snap", "grousers": "flat"}, None, None, None),
    ("track-snap-link", "track", "One snap link: its arms cut free by slots, the centre knuckle's lead-ins, the studs", {"link": "snap", "parts": "link"}, None, None, None, True),
    ("track-pin-drive-bearings", "track", "Steel pins, a sprocket on a pin drive, and the idler and road wheels on two 624 bearings each", {"pin": "steel", "sprocket": "pin", "bearing": "ball"}, None, None, None),
    ("track-printed-pins", "track", "Printed pins at every hinge of a 120 mm track", {"pin": "printed", "centre": 120}, None, {"links": 34}, None),
    ("track-flat-no-horns", "track", "Flat links without horns, no tensioner, three 24 mm road wheels, on XY", {"grousers": "flat", "horns": False, "tensioner": False, "wheels": 3, "wheel": 24, "plane": "XY"}, None, None, None),
    ("track-17-hex", "track", "A 17 mm hex given without the drive, which is a hex unless set otherwise: kept, on a 20-tooth sprocket", {"hex": "17", "teeth": 20}, None, {"links": 56}, None),
    ("track-longest", "track", "The longest track one run builds: 759 mm between the axles, 150 links, in 253 host calls (commands and the run's last progress report), two of the 256 a run has kept spare; a pitch longer takes 255", {"centre": 759}, None, {"links": 150}, None),
    ("track-longest-printed-pins", "track", "The longest track with printed pins: 319 mm, 70 links and their pins, in 254 host calls, two of the 256 a run has kept spare", {"pin": "printed", "centre": 319}, None, {"links": 70}, None),
    ("track-scale-24", "track", "From the scale in a 1/24 design: an 8 mm pitch track on the 7 mm hex, its 4.9 mm barrels three lines round the pin's loose hole", {}, "scale-24.sc", None, None),
    ("track-scale-16-nozzle-0.6", "track", "From the scale at 1/16 with a 0.6 mm nozzle: barrels with three 0.63 mm lines round the pin's loose hole, 6.1 mm, on a 10 mm pitch that keeps the sprocket's teeth two lines between them, not refused", {}, "nozzle-0.6-scale-16.sc", {"link": {"pitch_mm": 10.0, "barrel_mm": 6.1}}, None),
    ("track-elephant-foot", "track", "On a printer whose first layers spread 0.3 mm: the links' bevels and the tensioner's foot 0.6 mm, every print face clear of them", {"pin": "printed", "centre": 120}, "elephant-foot-0.3.sc", None, None),
    ("track-refused-teeth", "track", "An odd number of teeth is refused: the track wraps half the sprocket", {"teeth": 13}, None, None, "invalid_input"),
    ("track-refused-long", "track", "A track too long for one run is refused before anything is built", {"centre": 1000}, None, None, "invalid_input"),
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
    ("rim-edit-wheel", "rim", "The recorded wheel, its rim turned 90 degrees on its joint, made 35 wide: rim and tire changed in place, joined again, the rim turned as it was", {"tire": True, "width": 35, "op": "1"}, "recorded-wheel.sc",
     {"edited": "in place", "record": "1", "joints": WHEEL_35}, None, True),
    ("rim-edit-wheel-0.51", "rim", "A wheel recorded by OmiWheels 0.51, before the chambered tire, its insert left to the default then (printed), made 35 wide: built again (its tire now has chamfers under the lugs' tips), the tire keeping its printed insert, with a warning", {"tire": True, "width": 35, "op": "1"}, "recorded-wheel-0.51.sc",
     {"edited": "rebuilt", "record": "1", "tire": {"insert": {"type": "printed"}}}, None, True),
    ("hub-edit-style", "hub", "The recorded pinned hub made a clamping hex: built again in its component, its printed pin gone with its own", {"style": "clamp", "op": "1"}, "recorded-hub.sc",
     {"edited": "rebuilt", "record": "1"}, None, True),
    ("rim-edit-renamed", "rim", "The recorded rim, its component and body renamed by the user, made 35 wide: changed in place, keeping the user's names", {"width": 35, "op": "1"}, "recorded-rim-renamed.sc",
     {"edited": "in place", "record": "1", "bodies": ["Front rim"], "components": ["Front wheel"]}, None, True),
    ("edit-part", "edit", "Edit part finds the picked rim's record and asks for the rim's form; outside the app SolidCraft answers that the form needs it", {"part": [{"type": "body", "name": "Rim 55.9 x 30"}]}, "recorded-rim-moved.sc",
     None, "interactive_required"),
]

# Every part OmiWheels makes is printed: each body the reply lists lies on a print face.
wheels.write(designs, cases, only=sys.argv[1:], faces=lambda reply: reply.get("bodies", []))
