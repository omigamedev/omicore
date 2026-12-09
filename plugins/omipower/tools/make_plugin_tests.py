#!/usr/bin/env python3
"""Writes plugin-tests/*.json from what the built plugin makes in a headless SolidCraft: each case's
bodies and volumes are measured here and become what `solidcraft-cli plugin test` expects. Run it
after ./build.sh --plugin omipower when a table, a rule or a default changes, and read the diff: a
volume that moved is a part that changed. This is OmiPower's list of cases; the workspace's
tools/plugin_tests.py runs them. Every case expects the printed parts SolidCraft laid on a print
face (the reply's print_faces): all its parts but the bought ones shown as references.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases, and the designs, when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))  # the workspace's tools/
from plugin_tests import PluginTests, cmd  # noqa: E402

omipower = PluginTests("omipower")

# The design some cases start from: a printer whose first layers spread 0.3 mm, so bed edges take
# 0.6 mm chamfers.
designs = {
    "elephant-foot-0.3.sc": [cmd("parameters.add", name="print_elephant_foot", expression="0.3 mm", unit="mm")],
}

# (file, entry, description, params, design, expected reply values, expected error, boxes, tolerance)
cases = [
    # Battery holders.
    # Wires out through the side walls (battery-side-exit) leave the holder's box as it was and
    # change its volume by 9 mm³, 0.07 %, its lips' stretches with it: it and the defaults expect
    # their models to 1e-5.
    ("battery", "battery", "Defaults: two AA side by side in series, printed springs at their − ends, a bridge at +X, grid flanges", {}, None, None, None, True, 1e-5),
    ("battery-aaa-line-strap", "battery", "Four AAA end to end in one cradle, a coil spring taking up their 4.8 mm of spread, strap slots", {"cell": "aaa", "series": 4, "layout": "line", "contact": "spring", "cover": "strap"}, None, {"cell": "AAA", "cells": 4}),
    ("battery-18650-spring-side", "battery", "Two 18650 flat tops in series on coil springs, the wires through the side walls", {"cell": "18650-flat", "contact": "spring", "wire_exit": "side"}, None, {"volts": 7.2}),
    ("battery-18650-any-spring", "battery", "A slot for any 18650, flat top to protected: a 12 mm coil spring takes up 6.3 mm of spread", {"cell": "18650-any", "series": 1, "contact": "spring"}, None, {"cell": "18650, any (flat to protected)"}),
    ("battery-18650-printed-refused", "battery", "A printed spring for Li-ion cells is refused before anything is built", {"cell": "18650-any"}, None, None, "invalid_input"),
    ("battery-2s2p-leaf-bottom", "battery", "AA in 2S2P on leaf contacts, the wires down through the floor, on the 8 mm toy grid", {"series": 2, "parallel": 2, "contact": "leaf", "wire_exit": "bottom", "grid": "toy"}, None, {"cells": 4}),
    ("battery-lid", "battery", "Four AA side by side under a printed slide lid that slides along X", {"series": 4, "cover": "lid"}, None, None, None, True),
    ("battery-c-spring", "battery", "Two C cells on coil springs, no grid", {"cell": "c", "contact": "spring", "grid": "none"}, None, None),
    ("battery-21700", "battery", "One 21700 on a coil spring, its plates 15 × 15", {"cell": "21700", "series": 1, "contact": "spring"}, None, None),
    ("battery-9v", "battery", "Two 9V blocks in pockets with room for their snap clips", {"cell": "9v"}, None, {"volts": 18.0}),
    ("battery-cr2032", "battery", "CR2032 coin cells, two stacks of two under spring strips", {"cell": "cr2032", "series": 2, "parallel": 2}, None, {"cells": 4}),
    ("battery-custom", "battery", "A custom cylindrical cell, Ø20 × 55 to 53 long, on a coil spring", {"cell": "custom", "cell_diameter": 20, "cell_length": 55, "cell_length_min": 53, "contact": "spring", "series": 1}, None, None),
    ("battery-9v-thin-walls", "battery", "Two 9V blocks in walls of 1.2 mm, no grid, on a printer whose first layers spread 0.3 mm: the print face on the base well inside the walls, clear of the 0.6 mm chamfer", {"cell": "9v", "wall": 1.2, "grid": "none"}, "elephant-foot-0.3.sc", None),
    ("battery-cr2032-thin-walls", "battery", "CR2032 stacks in walls of 0.84 mm, no grid, on the same printer: the print face clear of the chamfer and the push holes", {"cell": "cr2032", "wall": 0.84, "grid": "none"}, "elephant-foot-0.3.sc", None),
    ("battery-cr2032-narrow-strip", "battery", "CR2032 stacks under strips 3 mm wide, each held down at its ends by a 45° roof over its slot", {"cell": "cr2032", "plate_width": 3}, None, None),
    ("battery-side-exit", "battery", "Two AA on printed springs, the wires through the side walls: the − end's in front of its spring's pusher, clear of the spring", {"wire_exit": "side"}, None, None, None, True, 1e-5),
    ("battery-long-strap", "battery", "A custom cell 85 mm long on a coil spring under one 50 mm strap: two would overlap along its 94 mm", {"cell": "custom", "cell_length": 85, "cell_length_min": 84, "series": 1, "contact": "spring", "cover": "strap", "strap_width": 50}, None, {"cover": "strap"}),
    ("battery-16340-strap-refused", "battery", "A 50 mm strap round a single 16340's holder, 44 mm long, is refused", {"cell": "16340", "series": 1, "contact": "spring", "cover": "strap", "strap_width": 50}, None, None, "invalid_input"),
    ("battery-aaa-wide-plates-refused", "battery", "Plates 12 mm wide fit a single AAA's end walls but not its printed spring's pusher, 10.45 mm wide: refused", {"cell": "aaa", "series": 1, "plate_width": 12}, None, None, "invalid_input"),
    # Motor mounts.
    ("motor-mount", "motor-mount", "Defaults: an RS-540's face plate, its screw holes and boss relief slotted 4 mm, the motor shown", {}, None, {"motor": "540 can (RS-540)"}, None, True),
    ("motor-mount-37d-plate", "motor-mount", "A Pololu 37D's plate at the defaults: six M3 holes on Ø31 and the relief on its offset shaft, slotted the 2 mm its holes beside the relief allow", {"motor": "37d"}, None, {"slot": {"mm": 2.0, "longest_that_fits": True}}),
    ("motor-mount-2845-plate", "motor-mount", "A 2845's plate at the defaults: its cross slotted the 0.3 mm its screws on the slot's line allow", {"motor": "2845"}, None, {"slot": {"mm": 0.3, "longest_that_fits": True}}),
    ("motor-mount-540-bracket", "motor-mount", "An RS-540 on an L-bracket: teardrop slots rising up the standing face across its two screws, gussets, grid holes in the base", {"style": "bracket", "slot": 3}, None, None),
    ("motor-mount-540-bracket-defaults", "motor-mount", "An RS-540 on an L-bracket at the defaults: 4 mm slots rising across its M3 screws, 1.5 mm of wall from its vented relief, which they ran into lying along the face", {"style": "bracket"}, None, {"mesh_direction": "+Z: the motor slides up the face's slots, across its screws, towards its gear"}),
    ("motor-mount-380-bracket", "motor-mount", "An RS-380 on an L-bracket: its M2.6 screws 16 apart, each slot 1 mm of wall from the boss relief beside it", {"motor": "380", "style": "bracket"}, None, None),
    ("motor-mount-n20-bracket", "motor-mount", "An N20 gearmotor on an L-bracket: its M1.6 screws' slots rising either side of its bushing's relief", {"motor": "n20", "style": "bracket"}, None, None),
    ("motor-mount-280-clamp", "motor-mount", "A 280 can, whose face has no tapped holes, in a snap clamp with tie slots", {"motor": "280", "style": "clamp"}, None, None),
    ("motor-mount-n20-clamp", "motor-mount", "An N20 gearmotor in a snap clamp: its can in the cradle, its 12 × 10 gearbox past the clamp's end", {"motor": "n20", "style": "clamp"}, None, None),
    ("motor-mount-tt", "motor-mount", "A TT gearmotor's cradle: two walls with its screws' teardrop holes", {"motor": "tt", "style": "clamp"}, None, None),
    ("motor-mount-2212-plate", "motor-mount", "A 22xx outrunner's plate at the defaults: the 16 × 19 cross slotted the 1.3 mm its holes on the slot's line allow, the rear shaft's relief", {"motor": "2212"}, None, {"slot": {"mm": 1.3, "longest_that_fits": True}}),
    ("motor-mount-4274-bracket", "motor-mount", "A 4274 on an L-bracket at the defaults: its M4 cross slotted 1.2 mm, as far as the relief's top, cut flat within the bridge, leaves the screw above it a wall", {"motor": "4274", "style": "bracket"}, None, {"slot": {"mm": 1.2, "longest_that_fits": True}}),
    ("motor-mount-custom-no-boss", "motor-mount", "A custom motor whose boss is 0, a flat face: its relief 0.6 larger than its 5 mm shaft, and no boss on the reference", {"motor": "custom", "boss": 0, "shaft": 5}, None, {"relief_mm": 5.8}, None),
    ("motor-mount-775-alone", "motor-mount", "An RS-775's L-bracket without the motor shown", {"motor": "775", "style": "bracket", "reference": False, "thickness": 5}, None, None),
    ("motor-mount-screw-refused", "motor-mount", "An M3 × 10 through a 4 mm plate would reach 6 mm into an RS-540, which allows 5: refused", {"screw_length": 10}, None, None, "invalid_input"),
    ("motor-mount-2212-screw-refused", "motor-mount", "An M3 × 16 through a 4 mm plate would reach 12 mm into a 22xx outrunner, whose drawing gives no depth, so 4.5 at most: refused", {"motor": "2212", "thickness": 4, "screw_length": 16, "slot": 1}, None, None, "invalid_input"),
    ("motor-mount-2845-slot-refused", "motor-mount", "A 4 mm slot given for a 2845, whose screws on the slot's line would run into its boss relief, is refused, naming the 0.3 it takes", {"motor": "2845", "slot": 4}, None, None, "invalid_input"),
    # Servo mounts.
    ("servo-mount", "servo-mount", "Defaults: a standard servo on two posts, printed pins under its four ear holes, the servo shown", {}, None, None, None, True),
    ("servo-mount-micro-bracket-horn", "servo-mount", "A micro servo through an L-bracket with a leg of grid holes, and a printed 21T horn on its output", {"servo": "micro", "style": "bracket", "horn": "printed"}, None, None),
    ("servo-mount-screws-adaptor", "servo-mount", "A standard servo held by its own screws in pilot holes, and a grid plate for a bought horn", {"fixing": "screws", "horn": "adaptor", "reference": False}, None, None),
    ("servo-mount-arm-refused", "servo-mount", "A horn arm shorter than its hub is refused", {"horn": "printed", "arm": 4}, None, None, "invalid_input"),
    ("servo-mount-toy-horn-plate", "servo-mount", "A plate for a bought horn whose holes are 11 from its axis, on the toy grid: its print face between its holes, not on a grid hole's rim", {"horn": "adaptor", "horn_radius": 11, "grid": "toy", "reference": False}, None, None),
    # Trays and boxes.
    ("tray", "tray", "Defaults: a tray for a 2S hard case, rails, two strap slots a side, a lead notch, grid holes in the floor", {}, None, {"pack": "2S LiPo, standard hard case"}, None, True),
    ("tray-shorty-box", "tray", "A box with a slide lid for a 2S shorty, its lead notch in the side", {"pack": "2s-shorty", "style": "box", "lead_notch": "side"}, None, None),
    ("tray-esc-box", "tray", "A box for an ESC, no straps", {"pack": "esc", "style": "box", "straps": 0}, None, None),
    ("tray-nimh-toy", "tray", "A NiMH stick's tray on the 8 mm toy grid, three straps", {"pack": "nimh", "grid": "toy", "straps": 3}, None, None),
    ("tray-rails-refused", "tray", "Rails higher than the pack are refused: the box suits it", {"rail_height": 30}, None, None, "invalid_input"),
    ("tray-end-notch-refused", "tray", "The 16 mm end notch would take the whole end wall of a tray for a pack 12 mm wide, and its corners: refused", {"pack": "custom", "pack_length": 60, "pack_width": 12, "pack_height": 10, "straps": 0}, None, None, "invalid_input"),
    ("tray-thin-walls", "tray", "Walls of 0.84 mm on a printer whose first layers spread 0.3 mm: the print face on the floor well inside them, clear of the 0.6 mm chamfer", {"wall": 0.84}, "elephant-foot-0.3.sc", None),
]

# Edit part. The designs edits start from: a holder with its slide lid that the user turned a
# quarter, lifted 100 mm and slid 5 mm open; one the user dragged aside, its lid going with it on
# its slider, then slid 5 mm open; and a servo mount whose horn turned 45 degrees. The joints'
# names come from new runs of the same inputs, as do the ones an edit makes again.
T = [0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 100]  # a quarter turn about Z, then 100 up
EDITS = ("battery-edit-moved", "battery-edit-dragged", "servo-mount-edit", "edit-part")
if not sys.argv[1:] or any(c in sys.argv[1:] for c in EDITS):
    holder = omipower.measure("battery", {"cover": "lid"})["reply"]
    servo = omipower.measure("servo-mount", {"horn": "printed"})["reply"]
    holder_3 = omipower.measure("battery", {"cover": "lid", "series": 3})["reply"]
else:
    holder = servo = holder_3 = {"joints": [""], "components": [""]}
designs.update({
    "recorded-holder-moved.sc": [omipower.entry("battery", {"cover": "lid"}), cmd("occurrence.move", occurrence=2, to_matrix=T), cmd("joint.drive", joint=holder["joints"][0], value=5)],
    "recorded-holder-dragged.sc": [omipower.entry("battery", {"cover": "lid"}), cmd("occurrence.drag", occurrence=2, at=[0, 0, 0], point=[60, -40, 0]), cmd("joint.drive", joint=holder["joints"][0], value=5)],
    "recorded-servo-mount.sc": [omipower.entry("servo-mount", {"horn": "printed"}), cmd("joint.drive", joint=servo["joints"][0], value=45)],
})
cases += [
    ("battery-edit-moved", "battery", "The recorded holder with its slide lid, which the user turned a quarter, lifted 100 mm and slid 5 mm open, made for three cells: changed where it is (its bed chamfers changed at its origin), the lid back in its grooves on its slider", {"cover": "lid", "series": 3, "op": "1"}, "recorded-holder-moved.sc",
     {"record": "1", "joints": holder_3["joints"]}, None, True),
    ("battery-edit-dragged", "battery", "The recorded holder the user dragged 60 mm along X and 40 back, its lid going with it on its slider on the holder, then slid 5 mm open, made for three cells: changed where it is, the lid on its slider on the holder again, as far open", {"cover": "lid", "series": 3, "op": "1"}, "recorded-holder-dragged.sc",
     {"record": "1", "joints": holder_3["joints"]}, None, True),
    ("servo-mount-edit", "servo-mount", "The recorded servo mount and its printed horn, turned 45 degrees, made for a micro servo: the mount and the horn built again in their components, the horn on its joint", {"servo": "micro", "horn": "printed", "op": "1"}, "recorded-servo-mount.sc",
     {"record": "1"}, None, True),
    # recorded-clamp-0.51.sc: a 280's clamp in PLA, its lips left out, recorded by OmiPower 0.51.0
    # before the lips were left to the clamp (record format 5), when they were 20°.
    ("motor-mount-clamp-edit-0.51", "motor-mount", "A 280's clamp in PLA recorded before its lips were automatic, its lips left to the default then (20°), put on the toy grid: built again with its 20° lips, with a warning saying how to have the steepest its walls take", {"grid": "toy", "op": "1"}, "recorded-clamp-0.51.sc",
     {"record": "1", "cradle_mm": {"lips_deg": 20.0}}, None, True),
    ("edit-part", "edit", "Edit part finds the picked holder's record and asks for its form; outside the app SolidCraft answers that the form needs it", {"part": [{"type": "body", "name": holder["components"][0]}]}, "recorded-holder-moved.sc",
     None, "interactive_required"),
]

# The printed parts: every component but the bought parts shown beside them.
omipower.write(designs, cases, only=sys.argv[1:], faces=lambda reply: [c for c in reply.get("components", []) if not c.endswith("(reference)")])
