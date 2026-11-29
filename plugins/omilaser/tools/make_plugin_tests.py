#!/usr/bin/env python3
"""Writes plugin-tests/*.json, and the designs the cases start from, from what the built plugin makes
in a headless SolidCraft: each case's body count and volume are measured here and become what
`solidcraft-cli plugin test` expects. Run it after ./build.sh --plugin omilaser when a part or a
default changes, and read the diff: a volume that moved is a part that changed. The cases are listed
by entry in modules of their own (gear_jig_cases.py: Gear plate, Engrave jig and Layout); the
workspace's tools/plugin_tests.py runs them.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases, and the designs, when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "tools"))  # the workspace's tools/
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
from plugin_tests import PluginTests  # noqa: E402

import gear_jig_cases  # noqa: E402

laser = PluginTests("omilaser")
designs, cases = {}, []
for module in (gear_jig_cases,):
    designs.update(module.designs(laser))
    cases += module.CASES

laser.write(designs, cases, only=sys.argv[1:])
