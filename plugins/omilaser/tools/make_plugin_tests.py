#!/usr/bin/env python3
"""Writes plugin-tests/*.json, and the designs the cases start from, from what the built plugin makes
in a headless SolidCraft: each case's body count and volume are measured here and become what
`solidcraft-cli plugin test` expects. Run it after ./build.sh --plugin omilaser when a part or a
default changes, and read the diff: a volume that moved is a part that changed. This is OmiLaser's
list of cases; the workspace's tools/plugin_tests.py runs them.

Every case that builds expects its reply's print faces: each laser part lies on its bottom face, the
sheet's back, so a face SolidCraft refuses fails the case. A field shown only when another has a
value is given with that value: SolidCraft leaves out a field whose controlling field a script does
not give.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases, and the designs, when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))  # the workspace's tools/
from plugin_tests import PluginTests, cmd, options  # noqa: E402

laser = PluginTests("omilaser")


def pick(name):
    """A body picked in the form."""
    return [{"type": "body", "name": name}]


def face(body, index, point):
    """A face picked in the viewport, as the form sends it."""
    return [{"type": "face", "body": body, "index": index, "point": point}]


def faces(*bodies):
    """What a case's reply holds when each of these bodies was laid on a print face."""
    return {"print_faces": list(bodies)}


def panels(*keys, name="Box 80 x 50 x 30"):
    """A box's panels laid on their print faces: the reply's print faces, and its panels."""
    names = [f"{name} {k}" for k in keys]
    return {"panels": names, "print_faces": names}


def mount():
    """A printed motor mount: a plate 40 x 30 x 6 with four M3 holes drawn 3.4 across and a 12 mm
    bore. Its top face is the first SolidCraft lists."""
    steps = [cmd("solid.box", length=40, width=30, height=6, corner=[0, 0, 0], name="Mount", body_name="Mount")]
    for k, (x, y) in enumerate([(5, 5), (35, 5), (5, 25), (35, 25)]):
        steps.append(cmd("solid.cylinder", radius=1.7, height=8, base=[x, y, -1], operation="cut", targets=["Mount"], name=f"Mount hole {k + 1}"))
    steps.append(cmd("solid.cylinder", radius=6, height=8, base=[20, 15, -1], operation="cut", targets=["Mount"], name="Mount bore"))
    return steps


def shell():
    """A Lexan body's shape, facing +X as the Omi vehicles do: a tub 100 long, 50 wide and 25 tall,
    a cab on it 40 long and 15 tall."""
    return [
        cmd("solid.box", length=100, width=50, height=25, corner=[-50, -25, 0], name="Shell tub", body_name="Shell"),
        cmd("solid.box", length=40, width=40, height=15, corner=[-30, -20, 25], operation="join", targets=["Shell"], name="Shell cab"),
    ]


# The designs cases start from.
designs = {
    "mount.sc": mount(),
    "shell.sc": shell(),
    "deck.sc": [laser.entry("plate", {"kind": "deck"})],
    "paper.sc": [laser.entry("laser", {"material": "paper"})],
    "plywood-7.sc": [laser.entry("laser", {"sheet": 7})],
}

PIECES = ["Kerf comb", "Fit ladder slots", "Fit ladder tabs", "Hole gauge", "Finger joint A", "Finger joint B", "Engrave grid"]
TOP_FACE = face("Mount", 0, [6.104061, 1.703201, 6.0])

# (file, entry, description, params, design, expected reply values, expected error, boxes)
cases = [
    ("laser", "laser", "Defaults: a 10 W blue diode cutting 3 mm birch plywood, kept in the design's laser_* parameters; nothing is built", {}, None, {"outlines_grow_mm": 0.05, "profile": {"watts": 10.0}}, None),
    ("laser-mdf-20w", "laser", "MDF on a 20 W diode with the kerf read off the comb, 0.12: the table's cutting speed doubled, its engraving power halved, the outlines grown 0.06", {"material": "mdf", "watts": 20, "kerf": 0.12}, None, {"outlines_grow_mm": 0.06}, None),
    ("laser-5w", "laser", "A 5 W diode on plywood: scoring and engraving at 100 %, slowed to the table's energy, 18.8 and 33.3 mm/s, where 160 and 180 % would be wanted", {"watts": 5}, None, {"profile": {"score": {"power_percent": 100.0, "speed_mm_s": 18.8}, "engrave": {"power_percent": 100.0, "speed_mm_s": 33.3}}}, None),
    ("laser-kerf-on-layer", "laser", "Acrylic, the kerf made up on LightBurn's layer: the outlines are drawn as the parts come out", {"material": "acrylic", "kerf_in": "layer"}, None, {"outlines_grow_mm": 0.0}, None),
    ("laser-pieces", "laser", "Every test piece, side by side: the kerf comb, the fit ladder's slots and tabs, the hole gauge, a finger-joint pair and the engraving grid, each scoring its own numbers", {"mode": "pieces"}, None, {"pieces": PIECES, **faces(*PIECES)}, None),
    ("laser-pieces-kerf", "laser", "The kerf comb alone, cut as drawn: its ten strips are bodies of their own", {"mode": "pieces", "piece": "kerf"}, None, {"pieces": ["Kerf comb"], **faces("Kerf comb")}, None, True),
    ("laser-pieces-joint", "laser", "The finger-joint pair at 0.1 mm of play", {"mode": "pieces", "piece": "joint", "play": 0.1}, None, {"pieces": ["Finger joint A", "Finger joint B"], **faces("Finger joint A", "Finger joint B")}, None, True),
    ("laser-refused-watts", "laser", "A laser of 500 W is refused before anything is changed", {"watts": 500}, None, None, "invalid_input"),
    ("laser-refused-kerf", "laser", "A kerf of 0.005 mm, under the 0.01 every laser part reads the profile from, is refused before it is saved", {"kerf": 0.005}, None, None, "invalid_input"),
    ("laser-pieces-paper", "laser", "The fit ladder for the table's 0.2 mm paper and the diode's 0.1 mm kerf: slots 0.16 to 0.24 in steps of 0.01, tabs 0.40 down to 0.34", {"mode": "pieces", "piece": "fits"}, "paper.sc", {"pieces": ["Fit ladder slots", "Fit ladder tabs"], **faces("Fit ladder slots", "Fit ladder tabs")}, None, True),
    ("laser-pieces-thick", "laser", "The fit ladder for 7 mm plywood: tabs up to 14 wide, their pitch and the slot bar's notch spaced so none runs into another", {"mode": "pieces", "piece": "fits"}, "plywood-7.sc", {"pieces": ["Fit ladder slots", "Fit ladder tabs"], **faces("Fit ladder slots", "Fit ladder tabs")}, None, True),
    ("plate", "plate", "Defaults: a grid plate 12 x 8 on the Omi grid, an M3 clearance hole in every pitch square, grown for the kerf, its name and size scored", {}, None, faces("Grid plate 12 x 8"), None, True),
    ("plate-toy-pins", "plate", "A plate 10 x 6 on the 8 mm toy grid, holes for printed pins: the grid's hole and the printer's snug fit", {"grid": "toy", "holes": "pins", "columns": 10, "rows": 6}, None, faces("Grid plate 10 x 6"), None),
    ("plate-deck", "plate", "A deck: a micro servo's cut-out and its ear holes, a pair of strap slots for the battery, grid holes clear of both", {"kind": "deck"}, None, faces("Deck 12 x 8"), None, True),
    ("plate-deck-standard", "plate", "A deck 14 x 10 for a standard servo turned along Y and two pairs of strap slots", {"kind": "deck", "servo": "standard", "servo_turn": True, "servo_x": -35, "straps": 2, "strap_pitch": 40, "columns": 14, "rows": 10}, None, faces("Deck 14 x 10"), None),
    ("plate-gasket", "plate", "A gasket on a printed motor mount's top face, 2 mm past its edge, its M3 holes drawn as the printed ones come out, laid on the face", {"kind": "gasket", "face": TOP_FACE}, "mount.sc", faces("Mount gasket"), None, True),
    ("plate-pad", "plate", "A pad under a bought part's face: no offset, its holes as drawn, in 2 mm cork", {"kind": "gasket", "face": TOP_FACE, "offset": 0, "printed": False, "sheet": 2}, "mount.sc", faces("Mount gasket"), None),
    ("plate-template", "plate", "A trim template of a Lexan body seen from the side, in 1 mm card, beside it: the shape to trace round", {"kind": "template", "source": pick("Shell"), "sheet": 1}, "shell.sc", faces("Shell trim template"), None, True),
    ("plate-template-window", "plate", "The body seen from above, a frame round it with its outline as the window, to trace inside", {"kind": "template", "source": pick("Shell"), "view": "top", "trace": "window", "margin": 10}, "shell.sc", faces("Shell trim template"), None),
    ("plate-refused-servo", "plate", "A servo off the deck is refused before anything is built", {"kind": "deck", "servo_x": 80}, None, None, "invalid_input"),
    ("plate-refused-no-face", "plate", "A gasket with no face picked is refused", {"kind": "gasket"}, None, None, "invalid_input"),
    ("plate-corner-round", "plate", "A grid plate 12 x 8 asked for 20 mm corners, which would leave its corner holes outside it: rounded to 10.5, a wall of 1 mm round each corner hole", {"corner": 20}, None, {"corner_mm": 10.5, **faces("Grid plate 12 x 8")}, None),
    ("box", "box", "Defaults: a finger-jointed box 80 x 50 x 30 inside in 3 mm plywood, open, 40 M3 holes on the Omi grid in its floor, each panel laid flat and placed again in the box", {}, None, panels("floor", "front", "back", "left", "right"), None, True),
    ("box-after-deck", "box", "Defaults again, in a design whose deck is already sheet metal: the labels without a closed letter are cut from their copies", {}, "deck.sc", panels("floor", "front", "back", "left", "right"), None),
    ("box-tab-lift", "box", "Tab and slot, the floor a sheet up from the bottom, a lift-off lid with a lip under it", {"style": "tab", "lid": "lift"}, None, panels("floor", "front", "back", "left", "right", "lid", "lip"), None),
    ("box-tslot-closed", "box", "T-slot, screwed together with captive M3 nuts, a closed top, no mounting holes: the reply lists the screws and nuts", {"style": "tslot", "lid": "closed", "grid": "none"}, None, {**panels("floor", "front", "back", "left", "right", "top"), "hardware": ["12 × M3 × 12 screws (ISO 4762 or ISO 7380)", "12 × M3 nuts (ISO 4032)"]}, None, True),
    ("box-slide", "box", "A sliding lid over a lowered front, in slots near the top of the sides", {"lid": "slide"}, None, panels("floor", "front", "back", "left", "right", "lid"), None),
    ("box-hinge", "box", "A living-hinge lid: the back carried on over rows of slits, shown open", {"lid": "hinge"}, None, panels("floor", "front", "back", "left", "right"), None),
    ("box-flat-toy", "box", "Laid flat only, a box 120 x 80 x 40 with holes for printed pins on the 8 mm toy grid", {"length": 120, "width": 80, "height": 40, "layout": "flat", "grid": "toy", "mount_holes": "pins"}, None, panels("floor", "front", "back", "left", "right", name="Box 120 x 80 x 40"), None),
    ("box-hinge-narrow", "box", "A living-hinge lid on a box 40.2 long, where every other row of the hinge's slits stopped 0.2 mm short of the back's edge: it runs out through the edge", {"lid": "hinge", "length": 40.2}, None, panels("floor", "front", "back", "left", "right", name="Box 40.2 x 50 x 30"), None),
    ("box-hinge-tall", "box", "A living-hinge lid on a box 60 high, its back labelled on its wall below the hinge, clear of the slits", {"lid": "hinge", "height": 60}, None, panels("floor", "front", "back", "left", "right", name="Box 80 x 50 x 60"), None),
    ("box-refused-tslot-low", "box", "A closed T-slot box 15 mm high inside is refused: the T-slots from its floor and from its top would cut the walls through, even an M3 x 10's", {"style": "tslot", "lid": "closed", "height": 15}, None, None, "invalid_input"),
    ("box-refused-tslot-long", "box", "A closed T-slot box's M3 x 20 screws are refused at the default height: their T-slots would meet in the walls; M3 x 16 is the longest that leaves them whole", {"style": "tslot", "lid": "closed", "screw_length": 20}, None, None, "invalid_input"),
    ("box-refused-hinge-sheet", "box", "A living hinge in 4 mm sheet is refused: it bends in 3 mm or less", {"lid": "hinge", "sheet": 4}, None, None, "invalid_input"),
    ("box-refused-screw", "box", "A T-slot box's 8 mm screws are refused: they can't reach the nut", {"style": "tslot", "screw_length": 8}, None, None, "invalid_input"),
]

# Gear plate's, Engrave jig's and Layout's cases, and the designs they start from.
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
import gear_jig_cases  # noqa: E402

designs.update(gear_jig_cases.designs(laser))
cases += gear_jig_cases.CASES

# Edit part's: a part of each kind edited where the user moved it, each checked against a new run
# of the edited inputs before it is written, and Edit part itself.
import edit_cases  # noqa: E402

edit_cases.Edits(laser, designs).add(cases, options(sys.argv[1:])[0])

laser.write(designs, cases, only=sys.argv[1:])
