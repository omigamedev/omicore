#!/usr/bin/env python3
"""Writes plugin-tests/*.json from what the built plugin makes in a headless SolidCraft: each case's
bodies and volumes are measured here and become what `solidcraft-cli plugin test` expects. Run it
after ./build.sh --plugin omipower when a table, a rule or a default changes, and read the diff: a
volume that moved is a part that changed. This is OmiPower's list of cases; the workspace's
tools/plugin_tests.py runs them.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))  # the workspace's tools/
from plugin_tests import PluginTests  # noqa: E402

omipower = PluginTests("omipower")

# (file, entry, description, params, design, expected reply values, expected error, boxes)
cases = [
    # Battery holders.
    ("battery", "battery", "Defaults: two AA side by side in series, printed springs at their − ends, a bridge at +X, grid flanges", {}, None, None, None, True),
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
    # Motor mounts.
    ("motor-mount", "motor-mount", "Defaults: an RS-540's face plate, its screw holes and boss relief slotted 4 mm, the motor shown", {}, None, {"motor": "540 can (RS-540)"}, None, True),
    ("motor-mount-37d-plate", "motor-mount", "A Pololu 37D's plate: six M3 holes on Ø31 and the relief on its offset shaft", {"motor": "37d"}, None, None),
    ("motor-mount-540-bracket", "motor-mount", "An RS-540 on an L-bracket: teardrop slots in the standing face, gussets, grid holes in the base", {"style": "bracket", "slot": 3}, None, None),
    ("motor-mount-n20-bracket", "motor-mount", "An N20 gearmotor on an L-bracket", {"motor": "n20", "style": "bracket"}, None, None),
    ("motor-mount-280-clamp", "motor-mount", "A 280 can, whose face has no tapped holes, in a snap clamp with tie slots", {"motor": "280", "style": "clamp"}, None, None),
    ("motor-mount-tt", "motor-mount", "A TT gearmotor's cradle: two walls with its screws' teardrop holes", {"motor": "tt", "style": "clamp"}, None, None),
    ("motor-mount-2212-plate", "motor-mount", "A 22xx outrunner's plate: the 16 × 19 cross slotted, the rear shaft's relief", {"motor": "2212"}, None, None),
    ("motor-mount-775-alone", "motor-mount", "An RS-775's L-bracket without the motor shown", {"motor": "775", "style": "bracket", "reference": False, "thickness": 5}, None, None),
    ("motor-mount-screw-refused", "motor-mount", "An M3 × 10 through a 4 mm plate would reach 6 mm into an RS-540, which allows 5: refused", {"screw_length": 10}, None, None, "invalid_input"),
    # Servo mounts.
    ("servo-mount", "servo-mount", "Defaults: a standard servo on two posts, printed pins under its four ear holes, the servo shown", {}, None, None, None, True),
    ("servo-mount-micro-bracket-horn", "servo-mount", "A micro servo through an L-bracket with a leg of grid holes, and a printed 21T horn on its output", {"servo": "micro", "style": "bracket", "horn": "printed"}, None, None),
    ("servo-mount-screws-adaptor", "servo-mount", "A standard servo held by its own screws in pilot holes, and a grid plate for a bought horn", {"fixing": "screws", "horn": "adaptor", "reference": False}, None, None),
    ("servo-mount-arm-refused", "servo-mount", "A horn arm shorter than its hub is refused", {"horn": "printed", "arm": 4}, None, None, "invalid_input"),
    # Trays and boxes.
    ("tray", "tray", "Defaults: a tray for a 2S hard case, rails, two strap slots a side, a lead notch, grid holes in the floor", {}, None, {"pack": "2S LiPo, standard hard case"}, None, True),
    ("tray-shorty-box", "tray", "A box with a slide lid for a 2S shorty, its lead notch in the side", {"pack": "2s-shorty", "style": "box", "lead_notch": "side"}, None, None),
    ("tray-esc-box", "tray", "A box for an ESC, no straps", {"pack": "esc", "style": "box", "straps": 0}, None, None),
    ("tray-nimh-toy", "tray", "A NiMH stick's tray on the 8 mm toy grid, three straps", {"pack": "nimh", "grid": "toy", "straps": 3}, None, None),
    ("tray-rails-refused", "tray", "Rails higher than the pack are refused: the box suits it", {"rail_height": 30}, None, None, "invalid_input"),
]

omipower.write({}, cases, only=sys.argv[1:])
