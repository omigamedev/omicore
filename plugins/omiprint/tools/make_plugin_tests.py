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
from plugin_tests import PluginTests, cmd, options  # noqa: E402

omiprint = PluginTests("omiprint")
run = omiprint.entry

# A box's faces, as SolidCraft lists them: their index.
TOP, BACK, LEFT, FRONT, RIGHT, BOTTOM = range(6)


def face(point, index, body="Plate"):
    """A face picked in the viewport, as the form sends it."""
    return {"type": "face", "body": body, "index": index, "point": point}


def body(name):
    """A body picked in the viewport, as the form sends it."""
    return [{"type": "body", "name": name}]


def faces(*bodies):
    """What a case's reply holds when each of these bodies was laid on a print face."""
    return {"print_faces": list(bodies)}


def outline(name, corners):
    """A sketch of the user's own on XY, in the active component: a closed run of lines that no
    feature uses, so it shows."""
    return [cmd("sketch.create", plane="XY", name=name), cmd("sketch.line", points=corners, closed=True), cmd("sketch.finish")]


PLATE = cmd("solid.box", length=90, width=60, height=16, corner=[0, 0, 0], name="Plate", body_name="Plate")
TOP_AT = lambda x, y: face([x, y, 16], TOP)  # noqa: E731
BED_AT = lambda x, y: face([x, y, 0], BOTTOM)  # noqa: E731
WALL_AT = lambda x, z: face([x, 0, z], FRONT)  # noqa: E731

# A component's placement turned a quarter about Z and moved (100, 50, 0), as occurrence.move takes
# it: the component's X runs along the world's +Y, its Y along -X. And the same 60 mm further along X.
TURNED = [0, -1, 0, 100, 1, 0, 0, 50, 0, 0, 1, 0]
TURNED_FAR = [0, -1, 0, 160, 1, 0, 0, 50, 0, 0, 1, 0]


def turned_twice(name, length, width, height):
    """A box drawn about its own origin in a component of its own, placed twice, turned: TURNED,
    then a copy at TURNED_FAR (its body `<name> (<name>:2)`)."""
    return [
        cmd("component.create", name=name, grounded=False),
        cmd("solid.box", length=length, width=width, height=height, corner=[0, 0, 0], name=f"{name} box", body_name=name),
        cmd("component.activate", component="root"),
        cmd("occurrence.move", occurrence=2, to_matrix=TURNED),
        cmd("occurrence.copy", component=1),
        cmd("occurrence.move", occurrence=4, to_matrix=TURNED_FAR),
    ]


# The test pieces' bodies, each marked to print on its bottom.
PIECES = ["Hole ladder 2-10 mm +0.2", "Press-fit ladder 5 mm -0.15 to +0.15", "Overhang fan 35-75 deg", "Bridge ladder 5-20 mm", "Gap card 0.15-0.5 mm card"] + [
    f"Gap card 0.15-0.5 mm coin {g}" for g in ("0.15", "0.2", "0.25", "0.3", "0.35", "0.4", "0.5")]
PIN = "pin Ø5 × 14.6"
# The support-free sampler, made alone.
SAMPLER = "Support-free sampler M3"
SAMPLER_ONLY = {"mode": "pieces", "ladder": False, "press": False, "fan": False, "bridge_ladder": False, "gap_card": False, "sampler": True}

# The designs the cases start from: (file, steps).
fixtures = {
    # A plate 90 x 60 x 16 on the bed.
    "plate.sc": [PLATE],
    # The same plate marked to print standing on its front face (-Y).
    "plate-on-its-side.sc": [PLATE, cmd("body.print_face", body="Plate", point=[45, 0, 8])],
    # A slab 90 x 60 x 16 extruded 90 mm along +X from a sketch on YZ, marked to print on its start
    # cap, its -X end: SolidCraft names that face `F2:cap:low:<key>` for its print face, and
    # `F2:start` among the slab's faces.
    "slab-on-its-end.sc": [
        cmd("sketch.create", plane="YZ", name="Slab profile"),
        cmd("sketch.line", points=[[0, 0], [60, 0], [60, 16], [0, 16]], closed=True),
        cmd("sketch.finish"),
        cmd("solid.extrude", sketch="Slab profile", distance=90, name="Slab", body_name="Slab"),
        cmd("body.print_face", body="Slab", point=[0, 30, 8]),
    ],
    # A slab 60 x 90 x 16 swept 90 mm along +Y from a sketch on XZ, marked to print on its +X side,
    # which a slot cut across it then splits in two: SolidCraft names that print face `F2:side:l2`,
    # as the side was, and lists each piece by the faces round it (`F2:side:l2#[...]`), as it does
    # OmiWheels' track link's.
    "slab-side-split.sc": [
        cmd("sketch.create", plane="XZ", name="Slab profile"),
        cmd("sketch.line", points=[[0, 0], [60, 0], [60, 16], [0, 16]], closed=True),
        cmd("sketch.finish"),
        cmd("solid.extrude", sketch="Slab profile", distance=90, name="Slab", body_name="Slab"),
        cmd("body.print_face", body="Slab", point=[60, 20, -8]),
        cmd("solid.box", length=15, width=10, height=30, corner=[50, 40, -20], name="Slot", operation="cut", targets=["Slab"]),
    ],
    # A sieve: a plate 200 x 200 x 6 with 625 holes 3 mm across, 7.9 mm apart. Its mesh at the
    # chord a body of its size is best checked at (0.14 mm) would be more than the 16384 triangles
    # SolidCraft hands a plugin, which refuses such a request and ends the run that made it.
    "sieve.sc": [
        cmd("solid.box", length=200, width=200, height=6, corner=[0, 0, 0], name="Sieve", body_name="Sieve"),
        cmd("solid.cylinder", diameter=3, height=10, base=[6, 6, -2], name="Hole", operation="cut", targets=["Sieve"]),
        cmd("solid.pattern.rectangular", features=["Hole"], dir1=[1, 0, 0], count1=25, spacing1=7.9, dir2=[0, 1, 0], count2=25, spacing2=7.9),
    ],
    # A bracket drawn about its own origin in a component placed 100 along X and 50 along Y.
    "bracket.sc": [
        cmd("component.create", name="Bracket", grounded=False),
        cmd("solid.box", length=40, width=20, height=10, corner=[0, 0, 0], name="Bracket box", body_name="Bracket"),
        cmd("component.activate", component="root"),
        cmd("occurrence.move", occurrence=2, to_matrix=[1, 0, 0, 100, 0, 1, 0, 50, 0, 0, 1, 0]),
    ],
    # The bracket 40 x 20 x 10 in a component turned a quarter about Z, placed twice: its bodies lie
    # from (80, 50, 0) to (100, 90, 10), and 60 mm further along X.
    "bracket-turned.sc": turned_twice("Bracket", 40, 20, 10),
    # A rail 400 x 30 x 20 in a component turned so, placed twice: its bodies run along Y from
    # (70, 50, 0) and from (130, 50, 0).
    "rail-turned.sc": turned_twice("Rail", 400, 30, 20),
    # The bracket with sketches of the user's own: an outline beside it in its component, and one
    # in the design.
    "bracket-sketched.sc": [
        cmd("component.create", name="Bracket", grounded=False),
        cmd("solid.box", length=40, width=20, height=10, corner=[0, 0, 0], name="Bracket box", body_name="Bracket"),
        *outline("Bracket outline", [[0, -15], [40, -15], [40, -5], [0, -5]]),
        cmd("component.activate", component="root"),
        cmd("occurrence.move", occurrence=2, to_matrix=[1, 0, 0, 100, 0, 1, 0, 50, 0, 0, 1, 0]),
        *outline("Design outline", [[0, 0], [30, 0], [30, 20], [0, 20]]),
    ],
    # A design whose profile's elephant's foot is 2 mm, the most it takes.
    "big-foot.sc": [cmd("parameters.add", name="print_elephant_foot", expression="2 mm", unit="mm")],
    # A design whose profile holds a 0.6 mm nozzle and a 5 mm layer.
    "bad-profile.sc": [
        cmd("parameters.add", name="print_nozzle", expression="0.6 mm", unit="mm"),
        cmd("parameters.add", name="print_layer", expression="5 mm", unit="mm"),
    ],
    # A wall 40 x 10 x 40 with a shelf 20 deep sticking out of it 30 mm above the bed.
    "shelf.sc": [
        cmd("solid.box", length=40, width=10, height=40, corner=[0, 0, 0], name="Shelf", body_name="Shelf"),
        cmd("solid.box", length=40, width=20, height=5, corner=[0, 10, 30], name="Shelf arm", operation="join", targets=["Shelf"]),
    ],
    # The plate with a round 8 mm hole lying along Y through its middle.
    "plate-bored.sc": [PLATE, cmd("solid.cylinder", diameter=8, height=70, base=[45, -5, 8], axis="Y", name="Bore", operation="cut", targets=["Plate"])],
    # The plate drilled by Fastener: a counterbore and a nut trap on the bed, an insert and a
    # countersink in the top, an M5 teardrop and a square nut in the front wall.
    "plate-drilled.sc": [
        PLATE,
        run("fastener", {"type": "counterbore", "faces": [BED_AT(20, 20)]}),
        run("fastener", {"type": "nut", "faces": [BED_AT(45, 30)]}),
        run("fastener", {"type": "insert", "faces": [TOP_AT(70, 40)]}),
        run("fastener", {"size": "M5", "faces": [WALL_AT(20, 8)]}),
        run("fastener", {"type": "nut", "size": "M4", "nut": "din562", "faces": [WALL_AT(60, 8)]}),
        run("fastener", {"type": "countersink", "faces": [TOP_AT(70, 15)]}),
    ],
    # The printer's test pieces.
    "test-pieces.sc": [run("printer", {"mode": "pieces"})],
    # The printer's support-free sampler alone: each shape of omicore's kit in one block.
    "sampler.sc": [run("printer", SAMPLER_ONLY)],
    # A beam 400 x 60 x 40, too long for the bed.
    "beam.sc": [cmd("solid.box", length=400, width=60, height=40, corner=[0, 0, 0], name="Beam", body_name="Beam")],
    # The beam, and a thin marker standing across it 120 mm along: its face is where to cut.
    "beam-marked.sc": [
        cmd("solid.box", length=400, width=60, height=40, corner=[0, 0, 0], name="Beam", body_name="Beam"),
        cmd("solid.box", length=1, width=80, height=60, corner=[120, -10, -10], name="Marker", body_name="Marker"),
    ],
    # The beam, and a sketch of the user's own on XY whose one line runs across it 150 mm along.
    "beam-sketched.sc": [
        cmd("solid.box", length=400, width=60, height=40, corner=[0, 0, 0], name="Beam", body_name="Beam"),
        cmd("sketch.create", plane="XY", name="Cut line"),
        cmd("sketch.line", points=[[150, -20], [150, 80]]),
        cmd("sketch.finish"),
    ],
    # The beam with a rib 1 mm thick and 30 tall along the middle of its top.
    "beam-ribbed.sc": [
        cmd("solid.box", length=400, width=60, height=40, corner=[0, 0, 0], name="Beam", body_name="Beam"),
        cmd("solid.box", length=400, width=1, height=30, corner=[0, 29.5, 40], name="Rib", operation="join", targets=["Beam"]),
    ],
    # A post 400 x 4 x 4.
    "post.sc": [cmd("solid.box", length=400, width=4, height=4, corner=[0, 0, 0], name="Post", body_name="Post")],
    # A 5 mm pin 40 mm tall standing on a block 30 x 30 x 5: a neck across the layers.
    "pin-post.sc": [
        cmd("solid.box", length=30, width=30, height=5, corner=[0, 0, 0], name="Pin post", body_name="Pin post"),
        cmd("solid.cylinder", diameter=5, height=40, base=[15, 15, 5], name="Pin", operation="join", targets=["Pin post"]),
    ],
    # A chassis plate 320 x 120 x 5 with a row of nine M4 mounting holes.
    "chassis.sc": [cmd("solid.box", length=320, width=120, height=5, corner=[0, 0, 0], name="Chassis", body_name="Chassis")] + [
        cmd("solid.cylinder", diameter=4.2, height=10, base=[20 + 35 * k, 60, -1], name=f"Mount {k + 1}", operation="cut", targets=["Chassis"]) for k in range(9)],
    # A slab 600 x 400 x 6.
    "slab.sc": [cmd("solid.box", length=600, width=400, height=6, corner=[0, 0, 0], name="Slab", body_name="Slab")],
    # A rail 400 x 30 x 20 drawn about its own origin in a component placed 100 along X and 50 along Y.
    "rail.sc": [
        cmd("component.create", name="Rail", grounded=False),
        cmd("solid.box", length=400, width=30, height=20, corner=[0, 0, 0], name="Rail box", body_name="Rail"),
        cmd("component.activate", component="root"),
        cmd("occurrence.move", occurrence=2, to_matrix=[1, 0, 0, 100, 0, 1, 0, 50, 0, 0, 1, 0]),
    ],
}

# Designs another Omi plugin made, which the print check was once wrong about. They are kept in
# plugin-tests/ as they are: this script does not remake them, and each says how it was made.
# - worm-30.sc: OmiGears' worm at a 30° pressure angle (`pressure_angle` 30, the rest its
#   defaults), two halves lying on their cut, where each thread's flank closes in to the end
#   chamfer at a sharp inside corner.
# - worm-steep.sc: OmiGears' steepest printed worm, 3 starts on q = 5.2 at a 10° pressure angle
#   (`starts` 3, `diameter_factor` 5.2, `pressure_angle` 10), two halves lying on their cut, where
#   each end chamfer grazes a thread's flank in a knife edge, its sides 10° apart.
# - spur-64p.sc: OmiGears' spur gear of 40 teeth at 64 diametral pitch, 3 mm thick (`tooth_size`
#   64p, `teeth` 40, `thickness` 3), its teeth 0.6 mm thick at the pitch circle and 0.2 mm at their
#   tip lands.
# - rim.sc: OmiWheels' rim with its defaults: on its outer face, the face it prints on, the wheel
#   nut's recess 14.2 mm across, whose roof omicore's hanging hole bridges, its first layer's two
#   bridges spanning 13.5 mm.
# - gearbox-slipper.sc: OmiDrive's gearbox host case gearbox-slipper (`slipper` dual, the rest its
#   defaults), 36 bodies, among them the printed slipper spring, a diamond-section coil swept along
#   a helix, whose mesh SolidCraft 0.57 fills another way past a chord of 0.0332 mm: 4650
#   triangles there, 26480 at 0.0315.
# - shaft-spline.sc: OmiDrive's shaft host case shaft-spline (`kind` spline, the rest its defaults),
#   a splined shaft whose teeth and spaces are B-spline faces named for their own roles
#   (`F40:tooth3`, `F40:space2`), not an extrusion's sides: free-form to omicore's mesh planner.
# - tire-monster-ribs.sc: OmiWheels' tire host case tire-monster-ribs (`class` monster, `tread`
#   ribs, `tread_layer` 0.84), a chambered tire 165 x 70 whose arch, meshed at 0.3 mm, has facets reading 49.6° from vertical where the face is
#   within the 46.4° limit.

# The slipper's parts in gearbox-slipper.sc, and the spur they drive.
SLIPPER = ["Gearbox slipper hub 47.6", "Gearbox slipper pad 46", "Gearbox slipper plate 47.6", "Gearbox slipper spring 10.24 x 25.97", "Gearbox spur z60 m1", "Gearbox top shaft d 5 x 77.17"]

# The nut trap in the bracket whose component and design hold sketches of the user's own.
USER_SKETCH = ("fastener-user-sketch", "fastener", "The nut trap in a bracket whose component holds a sketch of the user's own, as does the design: the run hides no Sketches folder, so both stay shown, and its own sketches hide themselves behind their cuts (checked as the case is written)", {"type": "nut", "faces": [face([110, 60, 10], TOP, "Bracket")]}, "bracket-sketched.sc",
               None, None)


def check_sketches(case, user, args):
    """Which sketches show after a run, which SolidCraft's plugin test does not look at: `case`
    runs once more as it is written, from the steps of its design, and the user's sketches named in
    `user` must show after it, while every sketch its entry drew stays hidden. `args` is the
    command line, read as write() reads it: with no case named (`--into` alone too), every check
    runs."""
    name, entry, _, params, design, *_ = case
    only, _ = options(args)
    if only and name not in only:
        return
    *_, inspected = omiprint.run(fixtures[design] + [run(entry, params), cmd("document.inspect", measure=False, timeline=False, bodies=False)])
    shown = {s["name"]: s["visible"] for s in inspected["sketches"]}
    hidden = [s for s in user if not shown.get(s)]
    drawn = [s for s, visible in shown.items() if visible and s not in user]
    if hidden or drawn:
        raise AssertionError(f"{name}: after the run the user's {hidden} are hidden, and the run's {drawn} show")
    print(name, "sketches:", shown)


check_sketches(USER_SKETCH, ["Bracket outline", "Design outline"], sys.argv[1:])

# The beam cut along the line of the user's sketch, picked as SolidCraft's form sends a sketch's
# curve (#60): the sketch by its feature id (the beam's box is 1, the sketch 2), the line by its id.
SKETCH_LINE = ("split-sketch-line", "split", "The beam cut along a straight line of a sketch of the user's own, across it 150 mm along: the plane through the line along the sketch's normal; joined by dowels, whose sketches hide themselves behind their holes while the user's sketch still shows (checked as the case is written)", {"body": body("Beam"), "mode": "planes", "cuts": [{"type": "external_sketch_curve", "sketch": 2, "id": "l1"}]}, "beam-sketched.sc",
               {"passed": True, **faces("Beam A1", "Beam A2", f"Beam {PIN}")}, None, True)
check_sketches(SKETCH_LINE, ["Cut line"], sys.argv[1:])

# (file, entry, description, params, design, expected reply values, expected error, boxes)
cases = [
    ("printer", "printer", "Defaults: a Bambu Lab P2S with a 0.4 mm nozzle, written as 19 parameters; nothing is modelled", {}, None,
     {"thinnest_wall_mm": 0.84, "usable_bed_mm": [250.0, 250.0, 253.0]}, None),
    ("printer-repaired", "printer", "A design whose layer is 5 mm: saved with the 0.2 mm default, its 0.6 mm nozzle kept", {}, "bad-profile.sc",
     {"repaired": [{"parameter": "print_layer", "was": "is 5; it must be from 0.02 to 1.2"}], "thinnest_wall_mm": 1.26}, None),
    ("printer-refused", "printer", "A layer thicker than 0.8 x the nozzle is refused before anything is written", {"layer": 0.4}, None, None, "invalid_input"),
    ("printer-pieces", "printer", "The five test pieces as components, laid out on the bed, every body marked to print on its bottom", {"mode": "pieces"}, None,
     faces(*PIECES), None, True),
    ("printer-pieces-bracket", "printer", "The test pieces in a design whose bracket is placed 100 mm along X and 50 along Y: made in the design itself, their chamfers on their own bodies, every one marked to print", {"mode": "pieces"}, "bracket.sc",
     faces(*PIECES), None, True),
    ("printer-press-fit", "printer", "The press-fit ladder alone, for a 3 mm pin", {"mode": "pieces", "ladder": False, "pin": 3, "fan": False, "bridge_ladder": False, "gap_card": False}, None,
     faces("Press-fit ladder 3 mm -0.15 to +0.15"), None, True),
    ("printer-big-foot", "printer", "The two ladders for a profile whose elephant's foot is 2 mm: their feet chamfered 0.6 mm and their holes 0.5, no more, and each still laid on its bottom", {"mode": "pieces", "fan": False, "bridge_ladder": False, "gap_card": False}, "big-foot.sc",
     faces("Hole ladder 2-10 mm +0.2", "Press-fit ladder 5 mm -0.15 to +0.15"), None, True),
    ("printer-sampler", "printer", "The support-free sampler alone: a block with a pointed and a truncated teardrop and a hexagon lying down, a counterbore, a nut pocket and an insert pocket opening on the bed with the screw hole hung over each on four bridge layers, a blind hole ended by a 90 degree cone, and 45 degree chamfers on the bed; laid on its bottom", SAMPLER_ONLY, None,
     faces(SAMPLER), None, True),
    ("print-check", "print-check", "Defaults: a plate on the bed prints without support, and the check changes nothing", {}, "plate.sc",
     {"passed": True, "checked": 1}, None),
    ("print-check-shelf", "print-check", "A shelf held on one side 30 mm above the bed needs support", {}, "shelf.sc",
     {"passed": False, "checked": 1}, None),
    ("print-check-best", "print-check", "The shelf's best way up is on its side: it prints so, and that face is marked as its print face", {"up": "best", "set_face": True}, "shelf.sc",
     {"passed": True, **faces("Shelf")}, None),
    ("print-check-marks", "print-check", "The shelf's problem marked by a red sphere, in a component of its own", {"marks": True}, "shelf.sc",
     {"passed": False, "marks": {"component": "Print check marks", "count": 1}}, None),
    ("print-check-hole", "print-check", "A round 8 mm hole lying down needs a teardrop", {}, "plate-bored.sc",
     {"passed": False}, None),
    ("print-check-fasteners", "print-check", "Fastener's holes in one plate (a counterbore and a nut trap on the bed over bridge layers, an insert, a countersink, an M5 teardrop and a square nut in the wall) all print without support", {}, "plate-drilled.sc",
     {"passed": True, "checked": 1}, None),
    ("print-check-test-pieces", "print-check", "The printer's test pieces all print without support: what the fan, the ladder and the card measure is theirs to measure", {}, "test-pieces.sc",
     {"passed": True, "checked": 12}, None),
    ("print-check-extruded", "print-check", "An extruded slab marked to print on its start cap is checked standing on that end, +X up, 90 mm tall: its print face found by the cap's plane, as SolidCraft names it otherwise among the slab's faces", {}, "slab-on-its-end.sc",
     {"passed": True, "bodies": [{"body": "Slab", "up": [1.0, 0.0, 0.0], "standing": "its print face F2:start", "height_mm": 90.0}]}, None),
    ("print-check-split-side", "print-check", "A slab marked to print on its +X side, which a slot cut across it then split in two: checked standing on that side, -X up, 60 mm tall, its print face found by the side its pieces are pieces of, as SolidCraft names them otherwise", {}, "slab-side-split.sc",
     {"bodies": [{"body": "Slab", "up": [-1.0, 0.0, 0.0], "height_mm": 60.0}]}, None),
    ("print-check-sieve", "print-check", "A sieve plate of 625 holes, whose mesh at the chord a body of its size is best checked at would be more than SolidCraft hands a plugin: checked on the finest mesh that fits, which the reply says, instead of the run ending", {}, "sieve.sc",
     {"passed": True, "checked": 1}, None),
    ("print-check-thin-teeth", "print-check", "OmiGears' 64P spur of 40 teeth: towards their tips its teeth are thinner than a printed line, where their flanks close in on each other to a narrow land, which the check finds though the flanks are far from parallel", {}, "spur-64p.sc",
     {"passed": False, "checked": 1, "bodies": [{"body": "Spur gear z40 64P", "errors": 1}]}, None),
    ("print-check-hanging-hole", "print-check", "OmiWheels' default rim, the wheel nut's 14 mm recess on its print face roofed by omicore's hanging hole: the bridge layers print without support, the first, across the recess, with a warning that it sags past twice the 5 mm limit", {}, "rim.sc",
     {"passed": True, "checked": 1, "bodies": [{"body": "Rim 55.9 x 30", "errors": 0, "warnings": 2}]}, None),
    ("print-check-worm-corners", "print-check", "OmiGears' worm at a 30 degree pressure angle, its two halves lying on their cut: where a thread's flank closes in to the end chamfer the faces meet, which is no gap that fuses, and a ray from a flank by the root across the core's corner to the end face measures no wall, so both print without support, with no warning", {}, "worm-30.sc",
     {"passed": True, "checked": 2, "bodies": [{"body": "Worm m2 x1 RH half 1", "errors": 0, "warnings": 0}, {"body": "Worm m2 x1 RH half 2", "errors": 0, "warnings": 0}]}, None),
    ("print-check-slipper-gearbox", "print-check", "OmiDrive's gearbox with its dual slipper: its slipper's parts and the spur they drive, among them the printed spring, a diamond-section coil swept along a helix whose mesh SolidCraft fills another way past a chord of 0.0332 mm, 26480 triangles at 0.0315, past what it hands a plugin, which would end the run. A free-form body, one with a face model.faces lists as SolidCraft's `other` (a sweep), is held to its estimate, the curved faces' part four times over, so the spring is read at 0.071 mm and no finer; the spur's 120 flanks are extruded splines, so it is held to its counts alone and read at 0.044 mm, as main reads it: their chords are pinned, so a coarser read fails the case, and so is what the check finds. The slice pass finds one true fault on the spring's coil: its last turn is closed, the wire's lower edge level at 21.33 mm for 137 degrees round, held where it leaves the climbing wire and where the turn below rises to meet it, 2.6 mm under it where it starts: an edge facing down bridging about 12 mm between them, past the 5 mm limit (an error). Nothing starts in mid-air: elsewhere each slice of its wire ends in a tip thinner than the pass's cells, which the slice's outline joins to the wire held within ten layers below it (it found five such places, here and at 0.05, 0.04 and 0.0332 mm, before it followed the outline); and four small overhangs on its diamond's corners, each with a warning", {"bodies": [body(b)[0] for b in SLIPPER]}, "gearbox-slipper.sc",
     {"passed": False, "checked": 6, "bodies": [{"body": SLIPPER[0], "chord_mm": 0.034113, "errors": 0, "warnings": 0}, {"body": SLIPPER[1], "chord_mm": 0.032532, "errors": 0, "warnings": 0}, {"body": SLIPPER[2], "chord_mm": 0.033673, "errors": 0, "warnings": 0}, {"body": SLIPPER[3], "chord_mm": 0.070689, "errors": 1, "warnings": 6}, {"body": SLIPPER[4], "chord_mm": 0.043943, "errors": 0, "warnings": 0}, {"body": SLIPPER[5], "chord_mm": 0.038712, "errors": 0, "warnings": 1}]}, None),
    ("print-check-splined-shaft", "print-check", "OmiDrive's splined shaft, whose teeth and spaces are spline faces named for their own roles, not an extrusion's sides: free-form, it is held to its estimate, the curved faces' part four times over, and read one step of omicore's ladder at a time. Its chord is pinned, so a read that takes it for a gear's extruded flanks changes the case", {"bodies": [body("Shaft spline 8 x 60")[0]]}, "shaft-spline.sc",
     {"passed": False, "checked": 1, "bodies": [{"body": "Shaft spline 8 x 60", "chord_mm": 0.0824, "errors": 4, "warnings": 1}]}, None),
    ("print-check-monster-tire", "print-check", "OmiWheels' chambered monster tire with ribs, read at the chord main's check reads it at, 0.30 mm, where no finer chord is asked whose triangles, grown as the chord shrinks, twice over, would not fit. At that chord eight facets of its arch read 49.5 to 49.6 degrees, past the 46.4 degree overhang limit, beside a cone of exactly 45: they are errors, as on main, though at 0.24 mm none is; a chord that would read them so needs less room than any count of SolidCraft's steps leaves. Its 756 wall readings within twice the chord of the limit are one warning line. The chord and the counts are pinned, so a coarser read, or one finer that clears them, changes the case", {}, "tire-monster-ribs.sc",
     {"passed": False, "checked": 1, "bodies": [{"body": "Tire 165 x 70", "chord_mm": 0.302925, "errors": 8, "warnings": 756}]}, None),
    ("print-check-knife-edge", "print-check", "OmiGears' steepest worm, 3 starts on q = 5.2 at a 10 degree pressure angle, its two halves lying on their cut: where an end chamfer grazes a thread's flank the two meet in a knife edge, which is no wall, so both print without support, warned of their thread's thin tips", {}, "worm-steep.sc",
     {"passed": True, "checked": 2, "bodies": [{"body": "Worm m2 x3 RH half 1", "errors": 0}, {"body": "Worm m2 x3 RH half 2", "errors": 0}]}, None),
    ("print-check-turned", "print-check", "The bracket's second placement, in a component turned a quarter about Z: its mesh read in the component and placed in the world, it prints without support", {"bodies": body("Bracket (Bracket:2)")}, "bracket-turned.sc",
     {"passed": True, "checked": 1}, None),
    ("print-check-sampler", "print-check", "The support-free sampler, each shape of omicore's kit in one block, prints without support: the check finds no problem at all, not even a warning (#9)", {}, "sampler.sc",
     {"passed": True, "checked": 1, "bodies": [{"body": SAMPLER, "standing": "its print face F4:start", "status": "prints without support", "errors": 0, "warnings": 0, "problems": []}]}, None),
    ("print-check-neck", "print-check", "A 5 mm pin 40 mm tall standing on a block: slender across its layers, what stands over its section more than eight times its thickness, a warning that says roughly what push at its top breaks it in the profile's PETG", {}, "pin-post.sc",
     {"passed": True, "checked": 1, "bodies": [{"body": "Pin post", "errors": 0, "warnings": 1, "neck": {"warns": True, "material": "PETG"}}]}, None),
    ("print-check-neck-block", "print-check", "The plate on the bed, 16 mm tall on a 60 mm footprint: no section of it is slender across its layers, so no neck and no warning", {}, "plate.sc",
     {"passed": True, "checked": 1, "bodies": [{"body": "Plate", "errors": 0, "warnings": 0, "problems": []}]}, None),
    ("split", "split", "Defaults: a beam 400 mm long cut once to fit the bed, joined by two printed dowels; each piece stands on its cut face, the pins lie on a flat", {"body": body("Beam")}, "beam.sc",
     {"passed": True, "fit_bed": True, **faces("Beam A1", "Beam A2", f"Beam {PIN}")}, None, True),
    ("split-steel", "split", "The beam joined by two pressed 4 mm steel dowels", {"body": body("Beam"), "joint": "steel"}, "beam.sc",
     {"passed": True, "joint": "steel dowels", **faces("Beam A1", "Beam A2")}, None),
    ("split-keys", "split", "The beam joined by square keys on one cut face, in pockets in the other", {"body": body("Beam"), "joint": "key"}, "beam.sc",
     {"passed": True, **faces("Beam A1", "Beam A2")}, None),
    ("split-dovetail", "split", "The beam joined by a sliding dovetail, its tongue and groove upright as both pieces print", {"body": body("Beam"), "joint": "dovetail"}, "beam.sc",
     {"passed": True, **faces("Beam A1", "Beam A2")}, None),
    ("split-magnets", "split", "The beam held by 6 x 3 disc magnets in pockets in both cut faces", {"body": body("Beam"), "joint": "magnet"}, "beam.sc",
     {"passed": True, "joint": "magnets", **faces("Beam A1", "Beam A2")}, None),
    ("split-apart", "split", "The beam cut to glue, its pieces moved 20 mm apart", {"body": body("Beam"), "joint": "glue", "apart": 20}, "beam.sc",
     {"passed": True, **faces("Beam A1", "Beam A2")}, None, True),
    ("split-rib", "split", "The beam with a rib 1 mm thick along its top, cut to glue: the rib's cut edges keep sharp, as 0.5 mm chamfers along them would meet across it, which SolidCraft refuses, ending the run; the rest of each cut face is chamfered", {"body": body("Beam"), "joint": "glue"}, "beam-ribbed.sc",
     {"passed": True, **faces("Beam A1", "Beam A2")}, None, True),
    ("split-post", "split", "A post 4 x 4 cut to glue with 0.8 mm chamfers: 2.4 mm of each cut face is left flat between two across it, so all four edges take theirs", {"body": body("Post"), "joint": "glue", "chamfer": 0.8}, "post.sc",
     {"passed": True, **faces("Post A1", "Post A2")}, None, True),
    ("split-planes", "split", "The beam cut along a face picked on a marker standing across it, 120 mm along", {"body": body("Beam"), "mode": "planes", "joint": "glue", "cuts": [face([120, 30, 20], LEFT, "Marker")]}, "beam-marked.sc",
     {"passed": True, **faces("Beam A1", "Beam A2")}, None, True),
    SKETCH_LINE,
    ("split-jigsaw", "split", "A chassis plate 320 x 120 x 5 cut to fit the bed with a jigsaw edge, its tabs clear of the mounting holes; both pieces print flat", {"body": body("Chassis"), "joint": "jigsaw"}, "chassis.sc",
     {"passed": True, "fit_bed": True, **faces("Chassis A1", "Chassis A2")}, None, True),
    ("split-lap", "split", "The chassis plate halved over a lap and screwed through it with M3 screws", {"body": body("Chassis"), "joint": "lap"}, "chassis.sc",
     {"passed": True, **faces("Chassis A1", "Chassis A2")}, None),
    ("split-grid", "split", "A slab 600 x 400 x 6 in a grid of six tiles that each fit the bed, to glue", {"body": body("Slab"), "mode": "grid", "joint": "glue"}, "slab.sc",
     {"passed": True, "fit_bed": True}, None),
    ("split-component", "split", "A rail 400 mm long in a component placed away from the origin: cut from a copy in the design, the rail hidden", {"body": body("Rail")}, "rail.sc",
     {"passed": True, **faces("Rail A1", "Rail A2", f"Rail {PIN}")}, None),
    ("split-turned", "split", "The rail's second placement, in a component turned a quarter about Z: cut across from a copy in the design, the pieces named after the rail", {"body": body("Rail (Rail:2)")}, "rail-turned.sc",
     {"passed": True, **faces("Rail A1", "Rail A2", f"Rail {PIN}")}, None, True),
    ("split-fits", "split", "A plate that fits the bed is refused: nothing to split", {"body": body("Plate")}, "plate.sc", None, "invalid_input"),
    ("split-refused", "split", "A jigsaw edge on a beam, which is no plate, is refused before anything changes", {"body": body("Beam"), "joint": "jigsaw"}, "beam.sc", None, "invalid_input"),
    ("fastener", "fastener", "Defaults: an M3 clearance hole through the plate's top, its mouth bevelled and its foot chamfered on the bed", {"faces": [TOP_AT(20, 20)]}, "plate.sc",
     {"type": "clearance", "holes": 1, "picks": [{"facing": "up"}]}, None),
    ("fastener-grid", "fastener", "A grid of 3 x 2 M4 clearance holes, 12 by 10 mm, centred on the pick", {"size": "M4", "pattern": "grid", "columns": 3, "rows": 2, "pitch_x": 12, "pitch_y": 10, "faces": [TOP_AT(45, 30)]}, "plate.sc",
     {"holes": 6}, None),
    ("fastener-circle", "fastener", "Six M3 counterbores round a 15 mm circle on the bed face, each carried on bridge layers", {"type": "counterbore", "pattern": "circle", "count": 6, "radius": 15, "faces": [BED_AT(45, 30)]}, "plate.sc",
     {"holes": 6}, None),
    ("fastener-counterbore-bed", "fastener", "An M3 socket head counterbore opening on the bed: 3.6 mm deep, on the layer grid, and two bridge layers", {"type": "counterbore", "faces": [BED_AT(20, 20)]}, "plate.sc",
     {"type": "counterbore", "hole": {"counterbore_mm": {"depth": 3.6, "diameter": 6.7}},
      "print_notes": ["the counterbore opens downwards: two bridge layers 0.2 mm thick over it, a slot then a square, carry the screw hole"]}, None),
    ("fastener-counterbore-sacrificial", "fastener", "An M3 pan head counterbore on the bed with one solid layer to drill out", {"type": "counterbore", "head": "pan", "bridges": "sacrificial", "faces": [BED_AT(20, 20)]}, "plate.sc",
     {"type": "counterbore", "hole": {"counterbore_mm": {"depth": 3.2, "diameter": 7.2}},
      "print_notes": ["one solid layer 0.2 mm thick closes the counterbore: drill it through after printing"]}, None),
    ("fastener-countersink", "fastener", "An M4 countersink for an ISO 10642 head in the top", {"type": "countersink", "size": "M4", "csk": "iso10642", "faces": [TOP_AT(20, 20)]}, "plate.sc",
     {"type": "countersink"}, None),
    ("fastener-inserts", "fastener", "Two M3 x 5.7 heat-set insert pockets: one in the top, one in the bed face with a 90 degree cone and a chamfer", {"type": "insert", "faces": [TOP_AT(20, 20), BED_AT(60, 20)]}, "plate.sc",
     {"holes": 2, "insert_iron": "245 °C for PETG"}, None),
    ("fastener-nut-bed", "fastener", "An M3 nut trap opening on the bed, the screw hole carried over it on four bridge layers", {"type": "nut", "faces": [BED_AT(20, 20)]}, "plate.sc",
     {"type": "nut"}, None),
    ("fastener-nut-slot", "fastener", "An M3 nut slid in from the nearest side, 3 mm under the top, bridge layers over its slot", {"type": "nut", "entry": "slot", "nut_depth": 3, "faces": [TOP_AT(25, 50)]}, "plate.sc",
     {"type": "nut"}, None),
    ("fastener-nut-wall", "fastener", "An M4 square nut in the front wall: a teardrop hole and a pocket turned 45 degrees", {"type": "nut", "size": "M4", "nut": "din562", "faces": [WALL_AT(30, 8)]}, "plate.sc",
     None, None),
    ("fastener-pilots", "fastener", "A PT 3.0 pilot in PETG, with its relief", {"type": "pilot", "faces": [TOP_AT(20, 20)]}, "plate.sc",
     {"type": "pilot", "hole": {"screw": "PT 3"}}, None),
    ("fastener-pilot-machine-screw", "fastener", "A pilot for an M3 machine screw driven straight in, from the bed face: a cone at its mouth and its end", {"type": "pilot", "screw": "metric", "faces": [BED_AT(20, 20)]}, "plate.sc",
     {"type": "pilot", "hole": {"screw": "M3"}}, None),
    ("fastener-thread", "fastener", "A printed M8 thread through the plate, with its start chamfer", {"type": "tapped", "thread": "M8", "faces": [TOP_AT(20, 20)]}, "plate.sc",
     {"type": "tapped"}, None),
    ("fastener-slots", "fastener", "An M3 slot 8 mm long in the top, along X", {"type": "slot", "length": 8, "slot_axis": "x", "faces": [TOP_AT(20, 20)]}, "plate.sc",
     {"type": "slot"}, None),
    ("fastener-slot-wall", "fastener", "An M3 slot running up the front wall: round below, a teardrop above", {"type": "slot", "length": 4, "slot_axis": "z", "faces": [WALL_AT(45, 8)]}, "plate.sc",
     {"type": "slot"}, None),
    ("fastener-teardrop", "fastener", "An M5 clearance hole in the front wall: a truncated teardrop through the plate", {"size": "M5", "faces": [WALL_AT(20, 8)]}, "plate.sc",
     {"type": "clearance"}, None),
    ("fastener-print-face", "fastener", "The plate marked to print on its front: a hole in its top lies in a wall then, and is a teardrop", {"faces": [TOP_AT(45, 30)]}, "plate-on-its-side.sc",
     {"type": "clearance", "picks": [{"facing": "side"}]}, None),
    ("fastener-extruded", "fastener", "The extruded slab marked to print on its -X end: its top is a wall as it prints, so the hole in it is a teardrop, its tip towards +X", {"faces": [face([45, 30, 16], TOP, "Slab")]}, "slab-on-its-end.sc",
     {"picks": [{"facing": "side", "print_up": [1.0, 0.0, 0.0], "print_up_from": "its print face"}]}, None),
    ("fastener-component", "fastener", "An M3 nut trap in the top of a bracket placed in the design: built in the bracket's component", {"type": "nut", "faces": [face([110, 60, 10], TOP, "Bracket")]}, "bracket.sc",
     None, None),
    ("fastener-turned", "fastener", "A row of three M3 clearance holes 10 mm apart along the bracket turned a quarter about Z: drilled in its component, so both its placements get them", {"pattern": "grid", "columns": 1, "rows": 3, "pitch_y": 10, "faces": [face([90, 70, 10], TOP, "Bracket")]}, "bracket-turned.sc",
     {"holes": 3}, None, True),
    ("fastener-turned-circle", "fastener", "Four M3 x 5.7 insert pockets round a 6 mm circle on the turned bracket's second placement, in the world where it is", {"type": "insert", "pattern": "circle", "count": 4, "radius": 6, "faces": [face([150, 70, 10], TOP, "Bracket (Bracket:2)")]}, "bracket-turned.sc",
     {"holes": 4}, None, True),
    USER_SKETCH,
    ("fastener-refused", "fastener", "A printed thread lying in a wall is refused before anything changes", {"type": "tapped", "faces": [WALL_AT(20, 8)]}, "plate.sc", None, "invalid_input"),
    ("fastener-off-the-face", "fastener", "A grid that runs off the picked face is refused", {"pattern": "grid", "columns": 6, "pitch_x": 20, "faces": [TOP_AT(45, 30)]}, "plate.sc", None, "invalid_input"),
]

# Edit part. The designs edits start from: two test pieces laid out on the bed, the plate with an
# M3 clearance hole through its top, and the beam split once, glued. Each edit gives `op`, the
# record's key, and the inputs it changes, with any input that controls them.
fixtures.update({
    "recorded-pieces.sc": [run("printer", {"mode": "pieces", "fan": False, "bridge_ladder": False, "gap_card": False})],
    "recorded-fastener.sc": [PLATE, run("fastener", {"faces": [TOP_AT(20, 20)]})],
    "recorded-split.sc": [fixtures["beam.sc"][0], run("split", {"body": body("Beam"), "joint": "glue"})],
})
cases += [
    ("printer-edit-pieces", "printer", "The recorded test pieces' press-fit ladder made for a 3 mm pin: both pieces changed in place where they lie, their chamfers changed at their origins", {"mode": "pieces", "press": True, "pin": 3, "op": "1"}, "recorded-pieces.sc",
     {"edited": "in place", "record": "1", **faces("Hole ladder 2-10 mm +0.2", "Press-fit ladder 3 mm -0.15 to +0.15")}, None, True),
    ("fastener-edit-size", "fastener", "The recorded M3 clearance hole made M4: the same features redefined where they are in the plate's history, at the same place", {"size": "M4", "op": "1"}, "recorded-fastener.sc",
     {"edited": "in place", "record": "1", "holes": 1}, None, True),
    ("fastener-edit-type", "fastener", "The recorded hole made a counterbore: other steps, cut again where the hole was in the plate's history", {"type": "counterbore", "op": "1"}, "recorded-fastener.sc",
     {"edited": "rebuilt", "record": "1", "type": "counterbore"}, None, True),
    ("split-edit-keys", "split", "The recorded beam, split once and glued, keyed instead: put back together, its name back, and split again", {"joint": "key", "op": "1"}, "recorded-split.sc",
     {"edited": "rebuilt", "record": "1", "joint": "keys", **faces("Beam A1", "Beam A2")}, None, True),
    ("edit-part", "edit", "Edit part finds the picked hole ladder's record and asks for the printer's form; outside the app SolidCraft answers that the form needs it", {"part": [{"type": "body", "name": "Hole ladder 2-10 mm +0.2"}]}, "recorded-pieces.sc",
     None, "interactive_required"),
]

omiprint.write(fixtures, cases, only=sys.argv[1:])
