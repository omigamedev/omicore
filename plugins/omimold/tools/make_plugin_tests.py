#!/usr/bin/env python3
"""Writes plugin-tests/*.json, and the designs the cases start from, from what the built plugin makes
in a headless SolidCraft: each case's body count and volume are measured here and become what
`solidcraft-cli plugin test` expects. Run it after ./build.sh --plugin omimold when a mould or a
default changes, and read the diff: a volume that moved is a mould that changed. This is OmiMold's
list of cases; the workspace's tools/plugin_tests.py runs them.

Every case that builds expects its reply's print faces: SolidCraft marked the face each printed
piece lies on, so a face it refuses fails the case. A field shown only when another has a value is
given with that value: SolidCraft leaves out a field whose controlling field a script does not give.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases, and the designs, when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))  # the workspace's tools/
from plugin_tests import PluginTests, cmd  # noqa: E402

mold = PluginTests("omimold")


def pick(name):
    """A body picked in the form."""
    return [{"type": "body", "name": name}]


def faces(*bodies):
    """What a case's reply holds when each of these bodies was laid on a print face."""
    return {"print_faces": list(bodies)}


ARM = "Steering arm"


def steering_arm():
    """An RC steering arm: a hub with a 5 mm bore, an arm, and a boss for a ball stud's M3 screw."""
    return [
        cmd("solid.cylinder", radius=7, height=10, base=[0, 0, 0], body_name=ARM, name=f"{ARM} hub"),
        cmd("solid.box", length=36, width=9, height=5, corner=[0, -4.5, 0], operation="join", targets=[ARM], name=f"{ARM} arm"),
        cmd("solid.cylinder", radius=4.5, height=5, base=[36, 0, 0], operation="join", targets=[ARM], name=f"{ARM} boss"),
        cmd("solid.cylinder", radius=1.6, height=7, base=[36, 0, -1], operation="cut", targets=[ARM], name=f"{ARM} stud hole"),
        cmd("solid.cylinder", radius=2.5, height=12, base=[0, 0, -1], operation="cut", targets=[ARM], name=f"{ARM} bore"),
    ]


def driver():
    """A master to pour silicone round: a driver figure's head on its shoulders."""
    return [
        cmd("solid.cylinder", radius=14, height=6, base=[0, 0, 0], body_name="Driver", name="Driver shoulders"),
        cmd("solid.cylinder", radius=5, height=7, base=[0, 0, 5], operation="join", targets=["Driver"], name="Driver neck"),
        cmd("solid.sphere", radius=10, center=[0, 0, 20], operation="join", targets=["Driver"], name="Driver head"),
    ]


def bridge():
    """A master standing on two feet: the sprue post goes to one, a vent pin to the other."""
    return [
        cmd("solid.box", length=40, width=10, height=6, corner=[0, 0, 6], body_name="Bridge", name="Bridge deck"),
        cmd("solid.box", length=6, width=10, height=6, corner=[0, 0, 0], operation="join", targets=["Bridge"], name="Bridge left leg"),
        cmd("solid.box", length=6, width=10, height=6, corner=[34, 0, 0], operation="join", targets=["Bridge"], name="Bridge right leg"),
    ]


def pawn():
    """A pawn: a ball on a neck on a base. Widest at the ball's equator, where the base's top would
    face up in a two-part box's parting block and lock it; it parts in the base instead."""
    return [
        cmd("solid.cylinder", radius=8, height=3, base=[0, 0, 0], body_name="Pawn", name="Pawn base"),
        cmd("solid.cylinder", radius=4, height=10, base=[0, 0, 2], operation="join", targets=["Pawn"], name="Pawn neck"),
        cmd("solid.sphere", radius=7, center=[0, 0, 17], operation="join", targets=["Pawn"], name="Pawn ball"),
    ]


def trophy():
    """A master on a thin base: a post on a disc 0.8 mm thick, whose top faces up under any
    parting a two-part box could take."""
    return [
        cmd("solid.cylinder", radius=15, height=0.8, base=[0, 0, 0], body_name="Trophy", name="Trophy base"),
        cmd("solid.cylinder", radius=5, height=20, base=[0, 0, 0.8], operation="join", targets=["Trophy"], name="Trophy post"),
    ]


def tire_and_rim():
    """A plain 85 x 35 tire on a 56 mm seat, round Z, and a rim inside it as tall as the tire with
    a 12 mm bore."""
    return [
        cmd("solid.cylinder", radius=42.5, height=35, base=[0, 0, 0], body_name="Tire", name="Tire body"),
        cmd("solid.cylinder", radius=28, height=37, base=[0, 0, -1], operation="cut", targets=["Tire"], name="Tire inside"),
        cmd("solid.cylinder", radius=28, height=35, base=[0, 0, 0], body_name="Rim", name="Rim barrel"),
        cmd("solid.cylinder", radius=6, height=37, base=[0, 0, -1], operation="cut", targets=["Rim"], name="Rim bore"),
    ]


# The designs cases start from.
designs = {
    "steering-arm.sc": steering_arm(),
    "steering-arm-molded.sc": steering_arm() + [mold.entry("mold", {"part": pick(ARM)})],
    "driver.sc": driver(),
    "bridge.sc": bridge(),
    "pawn.sc": pawn(),
    "trophy.sc": trophy(),
    "tire.sc": tire_and_rim(),
}

TOP, BOTTOM = f"{ARM} mold top", f"{ARM} mold bottom"
TIRE = "Cast tire 85 x 35 ring mold"

# (file, entry, description, params, design, expected reply values, expected error, boxes)
cases = [
    ("mold", "mold", "Defaults round an RC steering arm: two halves pulled along Z, four cone keys, filled from the bottom through a runner, a vent at each high point, M3 screws with nut traps", {"part": pick(ARM)}, "steering-arm.sc", faces(TOP, BOTTOM), None, True),
    ("mold-open-hemispheres-m4", "mold", "Opened apart along the pull, hemisphere keys, M4 screws", {"part": pick(ARM), "key": "hemisphere", "clamp": "m4", "layout": "open"}, "steering-arm.sc", faces(TOP, BOTTOM), None),
    ("mold-three-pieces-print", "mold", "Three pieces, the bottom split across the arm, laid out to print, for Smooth-Cast 300: the cavity grown 1 %", {"part": pick(ARM), "pieces": "3", "material": "smoothcast300", "layout": "print"}, "steering-arm.sc", {"shrinkage": {"material": "0.01 in/in (1.00 %)", "cavity_scale": 1.010101}, **faces(TOP, f"{BOTTOM} left", f"{BOTTOM} right")}, None),
    ("mold-four-pieces", "mold", "Four pieces, both halves split, keyed across the splits", {"part": pick(ARM), "pieces": "4"}, "steering-arm.sc", faces(f"{TOP} left", f"{TOP} right", f"{BOTTOM} left", f"{BOTTOM} right"), None),
    ("mold-top-fill-rim", "mold", "Filled from the top, a rim round the cavity for a key, one vent at the highest point, held by spring clamps", {"part": pick(ARM), "fill": "top", "key": "rim", "vents": "highest", "clamp": "clamps"}, "steering-arm.sc", faces(TOP, BOTTOM), None),
    ("mold-rim-bottom-fill", "mold", "A rim round the driver's cavity for a key, filled from the bottom, held by spring clamps: the rim's ridge runs across the sprue's mouth, and the sprue is cut through it", {"part": pick("Driver"), "key": "rim", "clamp": "clamps"}, "driver.sc", faces("Driver mold top", "Driver mold bottom"), None, True),
    ("mold-top-fill-thin-wall", "mold", "Filled from the top with a 3 mm wall: the pour cup stops a millimetre over the cavity, 2 mm deep, not 5 through the roof", {"part": pick(ARM), "fill": "top", "wall": 3}, "steering-arm.sc", faces(TOP, BOTTOM), None, True),
    ("mold-four-pieces-top-fill", "mold", "Four pieces round the driver, pulled along X and filled from the top: the sprue drops onto its shoulders beside the split, and it, its cup and the vent on the head are cut in both top pieces", {"part": pick("Driver"), "pieces": "4", "fill": "top"}, "driver.sc", faces(*(f"Driver mold {half} {side}" for half in ("top", "bottom") for side in ("left", "right"))), None, True),
    ("mold-offset-parting", "mold", "The parting moved 1.5 mm up from the widest section, a 0.3 mm cavity clearance for a coat of XTC-3D", {"part": pick(ARM), "parting": "offset", "parting_offset": 1.5, "clearance": 0.3}, "steering-arm.sc", faces(TOP, BOTTOM), None),
    ("mold-pull-x", "mold", "Pulled along X: the halves part through the arm's length", {"part": pick(ARM), "pull": "x"}, "steering-arm.sc", faces(TOP, BOTTOM), None),
    ("mold-refused-rim-three", "mold", "A rim key with three pieces is refused before anything is built", {"part": pick(ARM), "key": "rim", "pieces": "3"}, "steering-arm.sc", None, "invalid_input"),
    ("mold-refused-no-part", "mold", "No part picked is refused", {}, None, None, "invalid_input"),
    ("mold-box", "mold-box", "Defaults round a printed master: one pour, cut open, the master on its sprue post, a printed frame in a printed floor, the silicone modelled", {"part": pick("Driver")}, "driver.sc", faces("Driver mold box floor", "Driver mold box walls"), None, True),
    ("mold-box-pins", "mold-box", "A master on two feet held on its sprue post under one and a vent pin under the other", {"part": pick("Bridge"), "hold": "pins"}, "bridge.sc", faces("Bridge mold box floor", "Bridge mold box walls"), None),
    ("mold-box-two", "mold-box", "Two-part: a printed parting block with key pits holds the master's lower half, its pocket the snug fit round it, pour rods up from its high points", {"part": pick("Driver"), "style": "two"}, "driver.sc", faces("Driver mold box floor", "Driver mold box walls", "Driver parting block", "Driver pour rods"), None),
    ("mold-box-two-pawn", "mold-box", "Two-part round a pawn: parted in its base, not at its ball's equator, where the base's top would face up in the printed parting block and lock it", {"part": pick("Pawn"), "style": "two"}, "pawn.sc", {"parting_mm": 2.0, **faces("Pawn mold box floor", "Pawn mold box walls", "Pawn parting block", "Pawn pour rods")}, None, True),
    ("mold-box-refused-two-locked", "mold-box", "Two-part round a master on a thin base, which faces up under any parting: the printed parting block would lock round it, so it is refused before anything is built", {"part": pick("Trophy"), "style": "two"}, "trophy.sc", None, "invalid_input"),
    ("mold-box-one-laser", "mold-box", "One-part, open faced, the walls five finger-jointed plates of 3 mm sheet laid flat for a laser", {"part": pick("Driver"), "style": "one", "walls": "laser", "wall_t": 3}, "driver.sc", None, None),
    ("mold-box-refused-thin-sheet", "mold-box", "Laser plates thinner than 2 mm are refused", {"part": pick("Driver"), "walls": "laser", "wall_t": 1.5}, "driver.sc", None, "invalid_input"),
    ("ring-mold", "ring-mold", "A tire drawn from its sizes, 85 x 35 on a 56 mm seat with three grooves: a core, a base and a lid meeting at the equator", {"source": "numbers"}, None, faces(f"{TIRE} core", f"{TIRE} base", f"{TIRE} lid"), None, True),
    ("ring-mold-sectors-open", "ring-mold", "The tread in three sectors between the base and the lid, opened", {"source": "numbers", "split": "3", "layout": "open"}, None, faces(f"{TIRE} core", f"{TIRE} base", f"{TIRE} sector 1", f"{TIRE} sector 2", f"{TIRE} sector 3", f"{TIRE} lid"), None),
    ("ring-mold-tire", "ring-mold", "Round a tire picked in the design, its core as wide as its beads", {"part": pick("Tire")}, "tire.sc", faces("Tire ring mold core", "Tire ring mold base", "Tire ring mold lid"), None),
    ("ring-mold-rim", "ring-mold", "The rim picked as the core: the tire cast straight onto it", {"part": pick("Tire"), "core": "rim", "rim": pick("Rim")}, "tire.sc", faces("Tire ring mold base", "Tire ring mold lid"), None),
    ("ring-mold-narrow", "ring-mold", "A slick tire 30 x 5 on a 16 mm seat: its core too short for a pin hole in each end, it takes one hole through, and each pin reaches 2 mm in, a millimetre short of the other", {"source": "numbers", "diameter": 30, "width": 5, "bore": 16, "shoulder": 1, "grooves": 0}, None, faces("Cast tire 30 x 5 ring mold core", "Cast tire 30 x 5 ring mold base", "Cast tire 30 x 5 ring mold lid"), None, True),
    ("ring-mold-refused-bore", "ring-mold", "An inside larger than the outside is refused", {"source": "numbers", "bore": 90}, None, None, "invalid_input"),
    ("ring-mold-refused-rigid-grooves", "ring-mold", "A grooved tire in rigid Smooth-Cast 300 split at the equator is refused before anything is built: its grooves catch the base and the lid, and sectors would free them", {"source": "numbers", "material": "smoothcast300"}, None, None, "invalid_input"),
    ("mold-check", "mold-check", "The steering arm checked for Smooth-Cast 300 in a printed mold: its square walls want draft, its tops vents; nothing built", {"part": pick(ARM), "material": "smoothcast300"}, "steering-arm.sc", {"mold": "rigid printed", "pull": [0.0, 0.0, 1.0], "least_draft_deg": 1.0, "verdict": "3 problem(s) to fix before casting"}, None),
    ("mold-check-pieces", "mold-check", "The steering arm and the mold made round it with the defaults: every high point vented, the walls whole, each piece printing without support", {"part": pick(ARM), "with_pieces": True, "pieces": pick(TOP) + pick(BOTTOM)}, "steering-arm-molded.sc", {"mold": "rigid printed", "verdict": "fills and opens: no problem found"}, None),
    ("mold-check-refused", "mold-check", "No part picked is refused", {}, None, None, "invalid_input"),
]

# Edit part. The designs edits start from, saved after a run: a mold round the steering arm, a mold
# box round the driver and a ring mold drawn from its sizes. Each edit gives `op`, the record's key,
# and the inputs it changes; the part a mold was made round is kept from the record. The part itself
# is measured with the pieces: a mold cuts a copy of it and never changes it.
designs.update({
    "recorded-mold.sc": steering_arm() + [mold.entry("mold", {"part": pick(ARM)})],
    "recorded-mold-box.sc": driver() + [mold.entry("mold-box", {"part": pick("Driver")})],
    "recorded-ring-mold.sc": [mold.entry("ring-mold", {"source": "numbers"})],
})
cases += [
    ("mold-edit-wall", "mold", "The recorded mold round the steering arm given an 8 mm wall: its pieces changed in place round the same arm, which stays as it was", {"wall": 8, "op": "1"}, "recorded-mold.sc",
     {"edited": "in place", "record": "1", **faces(TOP, BOTTOM)}, None, True),
    ("mold-edit-keys", "mold", "The recorded mold given hemisphere keys: other steps, its pieces built again in their components", {"key": "hemisphere", "op": "1"}, "recorded-mold.sc",
     {"edited": "rebuilt", "record": "1", **faces(TOP, BOTTOM)}, None, True),
    ("mold-box-edit", "mold-box", "The recorded mold box round the driver given 15 mm of silicone over its top: changed round the same master", {"top": 15, "op": "1"}, "recorded-mold-box.sc",
     {"record": "1", **faces("Driver mold box floor", "Driver mold box walls")}, None, True),
    ("ring-mold-edit", "ring-mold", "The recorded ring mold made for a tire 30 wide: its core, base and lid changed", {"source": "numbers", "width": 30, "op": "1"}, "recorded-ring-mold.sc",
     {"record": "1", **faces("Cast tire 85 x 30 ring mold core", "Cast tire 85 x 30 ring mold base", "Cast tire 85 x 30 ring mold lid")}, None, True),
    ("edit-part", "edit", "Edit part finds the record of the picked mold piece and asks for the mold's form; outside the app SolidCraft answers that the form needs it", {"part": pick(TOP)}, "recorded-mold.sc",
     None, "interactive_required"),
]

mold.write(designs, cases, only=sys.argv[1:])
