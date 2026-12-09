#!/usr/bin/env python3
"""Writes plugin-tests/*.json, and the designs the edit cases start from, from what the built plugin
makes in a headless SolidCraft: each case's body count and volume are measured here and become what
`solidcraft-cli plugin test` expects. Run it after ./build.sh when a profile or a default changes,
and read the diff: a volume that moved is a gear that changed. This is OmiGears' list of cases; the
workspace's tools/plugin_tests.py runs them.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases, and the designs, when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))  # the workspace's tools/
from plugin_tests import PluginTests, cmd  # noqa: E402

omigears = PluginTests("omigears")
gear = omigears.entry

# The designs edit cases start from: (file, steps). Older versions' designs are kept as they saved
# them, and no build here makes them again: OmiGears 0.50.3's recorded-spur.sc (its defaults),
# recorded-herringbone.sc, recorded-bevel.sc, recorded-pair-moved.sc (a spur and its 30-tooth mate,
# unjoined, turned a quarter and lifted 100 mm) and recorded-gearbox.sc (a planetary gearbox, its
# sun turned 100 degrees), and OmiGears 0.50.2's recorded-spur-0.50.2.sc; main 27ebb5f's
# recorded-worm-machined.sc (a machined worm with a 6 mm bore and its 30-tooth wheel, the worm a
# printed body then, on a print face).
fixtures = {
    # This build's: a spur with a custom fit and a D bore, and one sized by a diametral pitch.
    "recorded-spur-custom.sc": [gear("spur", {"fit": "custom", "backlash": 0.05, "clearance": 0.1, "bore": 5, "bore_shape": "d"})],
    "recorded-spur-48p.sc": [gear("spur", {"tooth_size": "48p"})],
    # This build's spur with a 5 mm bore: an edit of its teeth draws its sketch with other curves.
    "recorded-spur-bore.sc": [gear("spur", {"bore": 5})],
    # A printer profile whose holes come out 0.35 mm small, as OmiPrint's printer command writes it.
    "printer-profile.sc": [cmd("parameters.add", name="print_hole_comp", expression="0.35 mm", unit="mm", comment="Added to every printed hole's diameter")],
    # A slicer that compensates holes itself: no hole compensation in the profile.
    "slicer-compensates.sc": [cmd("parameters.add", name="print_hole_comp", expression="0 mm", unit="mm", comment="Added to every printed hole's diameter")],
}


def faces(*bodies):
    """What a case's reply holds when each of these bodies was laid on a print face."""
    return {"print_faces": list(bodies)}

# (file, entry, description, params, design, expected reply values, expected error). Each entry's
# defaults case also expects its parts' print faces: SolidCraft marked the face each lies on.
cases = [
    ("spur", "spur", "Defaults: 20 teeth, module 2, drawn for printing with the P2S's fits, laid on its bottom face", {}, None, {"fit": {"made_by": "print", "backlash_mm": 0.1, "bore_clearance_mm": 0.35, "running_clearance_mm": 0.55}, **faces("Spur gear z20 m2")}, None),
    ("spur-48p", "spur", "Sized by a diametral pitch: a 24-tooth 48P pinion and its 72-tooth spur, half an inch and an inch and a half across", {"tooth_size": "48p", "teeth": 24, "mate_teeth": 72}, None, {"diametral_pitch": 48, **faces("Spur gear z24 48P", "Spur gear z72 48P")}, None),
    ("spur-printer-profile", "spur", "In a design whose printer makes holes 0.35 mm small (print_hole_comp): the printed bore takes that and the snug fit, 0.5 mm larger, the backlash as before", {"bore": 5}, "printer-profile.sc", {"fit": {"made_by": "print", "backlash_mm": 0.1, "bore_clearance_mm": 0.5, "running_clearance_mm": 0.7}}, None),
    ("spur-slicer-compensates", "spur", "In a design whose slicer compensates holes (print_hole_comp 0): the printed bore still takes the snug fit, 0.15 mm", {"bore": 5}, "slicer-compensates.sc", {"fit": {"made_by": "print", "backlash_mm": 0.1, "bore_clearance_mm": 0.15, "running_clearance_mm": 0.35}}, None),
    ("spur-exact", "spur", "Drawn at its nominal size: no backlash, no bore clearance", {"fit": "exact"}, None, None, None),
    ("spur-pair", "spur", "A 20-tooth gear and its 30-tooth mate, in mesh, each a component, joined to turn together, with the P2S's fits", {"mate_teeth": 30}, None, {"fit": {"made_by": "print", "backlash_mm": 0.1, "bore_clearance_mm": 0.35, "running_clearance_mm": 0.55}}, None),
    ("spur-modified", "spur", "Profile shift, a larger root fillet and tip relief", {"teeth": 12, "profile_shift": 0.3, "root_fillet": 0.4, "tip_relief": 0.05}, None, None, None),
    ("spur-crowned", "spur", "Crowned teeth: lofted through seven sections", {"crowning": 0.2, "bore": 6}, None, None, None),
    ("spur-hex-hub", "spur", "A hexagonal bore with a hub round it", {"bore": 8, "bore_shape": "hex", "hub": 6}, None, None, None),
    ("spur-d-bore", "spur", "A 5 mm D bore, its flat 4.5 mm from the far side as a NEMA 17 shaft has it", {"bore": 5, "bore_shape": "d", "hub": 5}, None, None, None),
    ("spur-keyway", "spur", "A 12 mm bore with a DIN 6885 keyway", {"teeth": 40, "bore": 12, "bore_shape": "keyway"}, None, None, None),
    ("spur-again", "spur", "A design that already has a feature and a body named Spur gear z20 m2 (a 10 mm box)", {}, "taken-names.sc", None, None),
    ("spur-refused", "spur", "Too few teeth is refused before anything is built", {"teeth": 3}, None, None, "invalid_input"),
    ("spur-edit-in-place", "spur", "The recorded spur (record 1, z20) changed to 24 teeth: the same component, sketch and extrude", {"teeth": 24, "op": "1"}, "recorded-spur.sc", {"edited": "in place", "record": "1"}, None),
    ("spur-edit-teeth", "spur", "This build's spur with a 5 mm bore changed to 24 teeth: its sketch drawn with other curves, so its extrude is redefined to find its profile again, in place", {"teeth": 24, "op": "1"}, "recorded-spur-bore.sc", {"edited": "in place", "record": "1"}, None),
    ("spur-edit-rebuilt", "spur", "The recorded spur given a bore and a hub: other steps, built again in the same component, the bore 0.2 mm larger as 0.50.3 printed its bores", {"bore": 6, "hub": 5, "op": "1"}, "recorded-spur.sc", {"edited": "rebuilt", "record": "1"}, None),
    ("spur-edit-mate", "spur", "The recorded spur given a mating gear: a second component, in mesh and joined", {"mate_teeth": 30, "op": "1"}, "recorded-spur.sc", {"edited": "rebuilt", "record": "1"}, None),
    ("spur-edit-old-record", "spur", "A spur recorded by OmiGears 0.50.2, which drew gears in the design itself: rebuilt as a component", {"teeth": 24, "op": "1"}, "recorded-spur-0.50.2.sc", {"edited": "rebuilt", "record": "1"}, None),
    ("spur-edit-0.50.3-fit", "spur", "The spur OmiGears 0.50.3 printed, given a 5 mm bore: 0.2 mm larger, as 0.50.3 printed its bores, kept as a custom fit", {"bore": 5, "op": "1"}, "recorded-spur.sc", {"record": "1", "fit": {"made_by": "custom", "backlash_mm": 0.1, "bore_clearance_mm": 0.2, "running_clearance_mm": 0.3}}, None),
    ("spur-edit-backlash", "spur", "The recorded custom-fit spur given a new backlash with the fit that shows it (SolidCraft 0.54 drops an input a script gives without its choice): the rest of the fit kept", {"fit": "custom", "backlash": 0.3, "op": "1"}, "recorded-spur-custom.sc", {"edited": "in place", "record": "1", "fit": {"made_by": "custom", "backlash_mm": 0.3, "bore_clearance_mm": 0.1, "running_clearance_mm": 0.2}}, None),
    ("spur-edit-module-refused", "spur", "The recorded 48P spur given only a module, which its tooth size leaves unread: refused, naming the tooth size to give with it", {"module": 1, "op": "1"}, "recorded-spur-48p.sc", None, "invalid_input"),
    ("spur-edit-unknown-record", "spur", "An op that names no gear of the design is refused", {"op": "7"}, "recorded-spur.sc", None, "invalid_input"),
    ("pair-edit-moved", "spur", "A pair the user moved (a quarter turn and 100 mm up): the mate changes to 40 teeth and stays in mesh where the pair is", {"mate_teeth": 40, "op": "1"}, "recorded-pair-moved.sc", {"edited": "in place", "record": "1"}, None),
    ("edit-gear", "edit", "Edit gear finds the picked spur's record and asks for the spur's form; outside the app SolidCraft answers that the form needs it", {"gear": [{"type": "body", "name": "Spur gear z20 m2"}]}, "recorded-spur.sc", None, "interactive_required"),
    ("helical", "helical", "Defaults: 20 teeth, 20 degree helix, right hand", {}, None, faces("Helical gear z20 m2 RH20"), None),
    ("helical-pair", "helical", "A left-hand gear and its right-hand mate", {"hand": "left", "mate_teeth": 30, "helix_angle": 30, "thickness": 15}, None, None, None),
    ("herringbone", "herringbone", "Defaults: two half sweeps joined at mid-width", {}, None, faces("Herringbone gear z20 m2 20deg RH"), None),
    ("herringbone-edit", "herringbone", "The recorded herringbone changed to 16 teeth, in place", {"teeth": 16, "op": "1"}, "recorded-herringbone.sc", {"edited": "in place", "record": "1"}, None),
    ("herringbone-edit-thickness", "herringbone", "The recorded herringbone made 30 mm wide: its sketches move to the new mid-width", {"thickness": 30, "op": "1"}, "recorded-herringbone.sc", {"edited": "in place", "record": "1"}, None),
    ("internal", "internal", "Defaults: a 60-tooth ring", {}, None, faces("Internal gear z60 m2"), None),
    ("internal-pinion", "internal", "A ring with a 20-tooth pinion in mesh inside it", {"pinion_teeth": 20, "bore": 6}, None, None, None),
    ("internal-64p", "internal", "A 64P ring and its 20-tooth pinion, printed: the reply says what a 0.4 mm nozzle makes of their teeth, as a spur's does, the pinion's tips the narrower", {"tooth_size": "64p", "pinion_teeth": 20}, None, {"warnings": [
        "module 0.396875 is small for a 0.4 mm nozzle: 1 or more prints cleanly, 1.5 to 2 best (or use a printer profile with a finer nozzle)",
        "the teeth's tips are 0.17 mm wide, less than one printed line of the printer profile (0.42 mm, a 0.4 mm nozzle), so they print rounded or not at all: a printer profile with a finer nozzle, or a coarser pitch (a larger module), prints them",
    ]}, None),
    ("rack", "rack", "Defaults: a rack and its 16-tooth pinion", {}, None, faces("Rack m2 x20", "Pinion z16 m2"), None),
    ("rack-only", "rack", "A rack alone", {"pinion_teeth": 0, "teeth": 12}, None, None, None),
    ("bevel", "bevel", "Defaults: two 20-tooth mitre gears in mesh at 90 degrees, each laid on its back", {}, None, faces("Bevel gear z20:20 m2", "Bevel gear z20:20 m2 mate"), None),
    ("bevel-single", "bevel", "One bevel gear, for a 40-tooth mate that is not built", {"mate": False, "mate_teeth": 40}, None, None, None),
    ("bevel-flat", "bevel", "A 30-tooth gear and its 10-tooth pinion: full-depth teeth on a flat cone; the printed pinion's back cone turned to 45 degrees", {"teeth": 30, "mate_teeth": 10}, None, faces("Bevel gear z30:10 m2", "Bevel gear z10:30 m2"), None),
    ("bevel-edit", "bevel", "The recorded bevel pair changed to 30 and 15 teeth, in place", {"teeth": 30, "mate_teeth": 15, "op": "1"}, "recorded-bevel.sc", {"edited": "in place", "record": "1"}, None),
    ("bevel-edit-bore", "bevel", "The recorded bevel pair given a 6 mm bore: the bore is part of the blank, so the edit is in place, the bore 0.2 mm larger as 0.50.3 printed its bores", {"bore": 6, "op": "1"}, "recorded-bevel.sc", {"edited": "in place", "record": "1"}, None),
    ("hypoid-gear", "hypoid", "Defaults: the gear of a hypoid pair", {}, None, faces("Hypoid gear z37:11 m2 E8 RH"), None),
    ("hypoid-pinion", "hypoid", "The pinion of the same pair", {"member": "pinion"}, None, faces("Hypoid pinion z37:11 m2 E8 LH"), None),
    ("worm", "worm", "Defaults: a single-start worm, printed in two halves, each laid on its cut along the axis, its ends chamfered", {}, None, faces("Worm m2 x1 RH half 1", "Worm m2 x1 RH half 2"), None),
    ("worm-two-starts", "worm", "Two starts, left hand", {"starts": 2, "hand": "left"}, None, None, None),
    ("worm-with-wheel", "worm", "A worm and its 30-tooth wheel in mesh", {"wheel_teeth": 30}, None, None, None),
    ("worm-bore", "worm", "A printed worm's 5 mm bore, a teardrop either way up in its halves, and the filament pins beside it", {"bore": 5}, None, faces("Worm m2 x1 RH half 1", "Worm m2 x1 RH half 2"), None),
    ("worm-machined", "worm", "Machined: one piece, a reference body (the shape to turn and mill) with no print face and no layer lines, in its component of the worm's name", {"fit": "exact"}, None, {"bodies": ["Worm m2 x1 RH (reference)"], "components": ["Worm m2 x1 RH"], "machined": {"body": "Worm m2 x1 RH (reference)"}}, None),
    ("worm-edit-machined", "worm", "The machined worm and wheel main recorded, the worm a printed body on a print face then, made 40 mm long: the worm's body is the reference body, unmarked, its component, the wheel and the joints kept", {"length": 40, "op": "1"}, "recorded-worm-machined.sc", {"record": "1", "bodies": ["Worm m2 x1 RH (reference)", "Worm wheel z30 m2 RH"], "components": ["Worm m2 x1 RH", "Worm wheel z30 m2 RH"], "print_faces": ["Worm wheel z30 m2 RH"], "joints": ["Worm m2 x1 RH axis", "Worm wheel z30 m2 RH axis"]}, None),
    ("worm-wheel", "worm-wheel", "Defaults: a 30-tooth wheel for a single-start worm", {}, None, faces("Worm wheel z30 m2 RH"), None),
    ("cycloidal", "cycloidal", "Defaults: a 60-tooth wheel and its 10-leaf pinion", {}, None, faces("Cycloidal gear z60 m1", "Cycloidal gear z10 m1"), None),
    ("cycloidal-mate-bore", "cycloidal", "The mate's bore given without Build the mating gear, which is on unless turned off: kept", {"mate_bore": 5}, None, None, None),
    ("planetary", "planetary", "Defaults: sun 12, three planets of 18 (placements of one component), ring 48", {}, None, faces("Sun z12/18/48 m2", "Planet z12/18/48 m2", "Ring z12/18/48 m2"), None),
    ("planetary-exact", "planetary", "Machined, with 3 mm planet bores: drawn 3 mm, as 0.50.3 drew them", {"fit": "exact", "planet_bore": 3}, None, {"fit": {"made_by": "exact", "backlash_mm": 0.0, "bore_clearance_mm": 0.0, "running_clearance_mm": 0.0}}, None),
    ("planetary-gearbox", "planetary-gearbox", "Defaults: one stage, 5:1, ring housing, sun, three planets and the output carrier", {}, None, faces("Gearbox ring z12/18/48 m1.5", "Gearbox sun z12/18/48 m1.5", "Gearbox planet z12/18/48 m1.5", "Gearbox output z12/18/48 m1.5"), None),
    ("planetary-gearbox-two-stages", "planetary-gearbox", "Two stages in one ring, 25:1, a D bore for a motor and a hexagonal output shaft", {"stages": 2, "bore": 5, "bore_shape": "d", "output_shape": "hex"}, None, None, None),
    ("planetary-gearbox-edit", "planetary-gearbox", "The recorded gearbox, its sun turned 100 degrees, given a second stage: the output stays the same component, and the fits are those 0.50.3 printed", {"stages": 2, "op": "1"}, "recorded-gearbox.sc", {"edited": "rebuilt", "record": "1"}, None),
    ("gear-train", "gear-train", "Defaults: two stages of 12:36, 9:1, between two plates", {}, None, faces("Train pinion z12 m2", "Train output gear z36 m2", "Train compound gear z36/12 m2", "Train plate z12/36 m2"), None),
    ("gear-train-four-stages", "gear-train", "Four stages of 10:30, 81:1, without plates", {"stages": 4, "pinion_teeth": 10, "gear_teeth": 30, "module": 1.5, "frame": False}, None, None, None),
    ("gear-train-plates", "gear-train", "The plates' thickness given without Build the two plates, which is on unless turned off: kept", {"plate": 6}, None, None, None),
    ("cycloidal-drive", "cycloidal-drive", "Defaults: an 11-lobe disc in a 12-pin housing", {}, None, faces("Cycloid disc 12 pins", "Pin housing 12 pins"), None),
    ("cycloidal-reducer", "cycloidal-reducer", "Defaults: 11:1, housing, disc, eccentric and output plate", {}, None, faces("Reducer housing 12 pins", "Reducer disc 12 pins", "Reducer eccentric 12 pins", "Reducer output 12 pins"), None),
    ("cycloidal-reducer-bearing", "cycloidal-reducer", "A 608 bearing on an 8 mm journal, pressed into the disc: the disc's hole is the bearing's seat, 22.15 mm with the P2S's press fit", {"bearing": 22, "journal": 8}, None, {"bearing_mm": 22, "disc_bore_mm": 22.15}, None),
    ("cycloidal-reducer-refused", "cycloidal-reducer", "An input bore too large for the journal is refused", {"bore": 12}, None, None, "invalid_input"),
    ("pulley", "pulley", "Defaults: GT2 2 mm, 20 teeth, both flanges, the upper one sloped to print without support", {}, None, faces("Pulley GT2 2 mm z20"), None),
    ("pulley-htd", "pulley", "HTD 5M, 24 teeth, no flanges, an 8 mm bore", {"belt": "htd_5m", "teeth": 24, "belt_width": 15, "flanges": "none", "bore": 8}, None, None, None),
    ("pulley-t5", "pulley", "T5, 20 teeth, lower flange only, a hexagonal bore", {"belt": "t5", "belt_width": 10, "flanges": "bottom", "bore": 6, "bore_shape": "hex"}, None, None, None),
    ("sprocket", "sprocket", "Defaults: 18 teeth for an 08B (1/2 in) chain", {}, None, faces("Sprocket z18 p12.7"), None),
    ("sprocket-bicycle", "sprocket", "A 32-tooth chainring for a 3/32 in bicycle chain", {"chain": "bike_3_32", "teeth": 32}, None, None, None),
    ("ratchet", "ratchet", "Defaults: 16 teeth and a pawl on its pivot", {}, None, faces("Ratchet z16 d50", "Pawl z16 d50"), None),
    ("ratchet-pawl-pivot", "ratchet", "The pawl's pivot hole given without Build the pawl too, which is on unless turned off: kept", {"pawl_pivot": 5}, None, None, None),
    ("ratchet-clockwise", "ratchet", "Turning freely clockwise, 30 teeth, no pawl", {"teeth": 30, "direction": "cw", "pawl": False, "diameter": 80, "bore": 8}, None, None, None),
    ("ratchet-refused", "ratchet", "60 teeth round 50 mm leave a printed pawl, 0.55 mm off them, no room for its tip: refused before anything is built", {"teeth": 60}, None, None, "invalid_input"),
    ("ratchet-exact", "ratchet", "Machined: the pawl's 3 mm pivot hole drawn 0.05 mm larger, as 0.50.3 drew it", {"fit": "exact"}, None, {"fit": {"made_by": "exact", "backlash_mm": 0.0, "bore_clearance_mm": 0.0, "running_clearance_mm": 0.05}}, None),
    ("geneva", "geneva", "Defaults: six slots, 40 mm between the axes", {}, None, faces("Geneva driver 6 slots c40", "Geneva wheel 6 slots c40"), None),
    ("geneva-four-slots", "geneva", "Four slots, both parts bored", {"slots": 4, "centre_distance": 50, "bore": 5, "driver_bore": 4}, None, None, None),
]

omigears.write(fixtures, cases, only=sys.argv[1:])
