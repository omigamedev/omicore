#!/usr/bin/env python3
"""Writes plugin-tests/*.json, and the design a case starts from, from what the built plugin makes
in a headless SolidCraft: each case's body count and volume are measured here and become what
`solidcraft-cli plugin test` expects. Run it after ./build.sh --plugin omidrive when a part or a
default changes, and read the diff: a volume that moved is a part that changed. This is OmiDrive's
list of cases; the workspace's tools/plugin_tests.py runs them.

A field shown only for some kinds is given with its kind: SolidCraft leaves out a field whose
controlling field a script does not give.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases, and the design, when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))  # the workspace's tools/
from plugin_tests import TOLERANCE, PluginTests, body, cmd, contains, options  # noqa: E402

drive = PluginTests("omidrive")

# The design a case starts from: a model at 1/24.
designs = {
    "scale-24.sc": [cmd("parameters.add", name="omi_scale", expression="24")],
    "scale-16.sc": [cmd("parameters.add", name="omi_scale", expression="16")],
    "scale-28.sc": [cmd("parameters.add", name="omi_scale", expression="28")],
}


def faces(*bodies, **reply):
    """What a case's reply holds when each of these bodies was laid on a print face."""
    return {"print_faces": list(bodies), **reply}


# (file, entry, description, params, design, expected reply values, expected error, boxes). Each
# entry's defaults case expects its parts' print faces: SolidCraft marked the face each lies on.
cases = [
    ("shaft", "shaft", "Defaults: a 6 mm hex shaft 60 long, lying on a face, its ends chamfered", {}, None, faces("Shaft hex 6 x 60"), None, True),
    ("shaft-d-cross-hole", "shaft", "An 8 mm D shaft lying on a flat, a cross hole for a pressed pin at its start", {"profile": "d", "size": 8, "end_a": "cross_hole"}, None, faces("Shaft d 8 x 60"), None),
    ("shaft-keyed", "shaft", "A 10 mm keyed shaft, its key on top", {"profile": "keyed", "size": 10}, None, faces("Shaft keyed 10 x 60"), None),
    ("shaft-spline", "shaft", "An 8 mm splined shaft: SolidCraft's Shaft Spline, its master tooth on top, on a flat at 0.9 of its radius", {"profile": "spline", "size": 8}, None, faces("Shaft spline 8 x 60"), None),
    ("shaft-stepped", "shaft", "A stepped shaft: a 10 mm hex, then round, D and square segments, all on the flat the smallest needs", {"kind": "stepped", "size": 10, "segments": "4", "profile_2": "round", "profile_3": "d", "size_3": 6, "profile_4": "square"}, None, None, None),
    ("shaft-telescoping", "shaft", "A telescoping pair: a double D slip shaft in a hex tube, 20 mm of travel", {"kind": "telescoping", "profile": "double_d", "size": 6, "length": 80}, None, faces("Slip tube hex 9.8 x 38.5", "Slip shaft double-d 6 x 70.5"), None, True),
    ("shaft-telescoping-spline", "shaft", "A splined telescoping pair, the tube's top teeth under a roof, a cross hole in its closed end", {"kind": "telescoping", "profile": "spline", "size": 8, "length": 90, "end_a": "cross_hole"}, None, None, None),
    ("shaft-telescoping-square", "shaft", "A square slip shaft, printed on a face, placed turned 45 degrees in its tube's diamond bore", {"kind": "telescoping", "profile": "square", "size": 6, "length": 80}, None, None, None, True),
    ("shaft-steel", "shaft", "A bought 5 mm steel rod with an E-clip groove: a reference body, its cut length in the reply", {"material": "steel", "profile": "round", "size": 5, "end_a": "groove"}, None, None, None),
    ("shaft-scale-24", "shaft", "From the scale in a 1/24 design: a 3 mm hex 25 long", {}, "scale-24.sc", {"length_mm": 25.0}, None),
    ("shaft-refused", "shaft", "A round slip shaft would turn in its tube: refused", {"kind": "telescoping", "profile": "round"}, None, None, "invalid_input"),
    ("shaft-inset-refused", "shaft", "A cross hole 0.2 mm from the end would cut through it: refused", {"end_a": "cross_hole", "inset": 0.2}, None, None, "invalid_input"),
    ("ujoint", "ujoint", "Defaults: a single joint for 6 mm hex shafts, printed in place lying on its side, set screws", {}, None, faces("U-joint yoke A 13", "U-joint cross 13", "U-joint yoke B 13"), None, True),
    ("ujoint-bent", "ujoint", "A single joint bent 30 degrees, its output on a revolute closing the loop", {"angle": 30}, None, None, None),
    ("ujoint-double", "ujoint", "A double joint bent 40 degrees, 20 at each cross, its centre yoke in phase", {"kind": "double", "angle": 40}, None, faces("U-joint yoke A 13", "U-joint cross 1 13", "U-joint centre yoke 13", "U-joint cross 2 13", "U-joint yoke B 13"), None),
    ("ujoint-steel-pins", "ujoint", "Holes for 2 mm steel pins, a press fit in the ring and a sliding one in the ears; shafts held by cross pins", {"pins": "steel", "pin": 2, "fix": "cross_pin"}, None, None, None),
    ("ujoint-filament", "ujoint", "Holes for 1.75 mm filament pins: the flat it lies on passes two lines of wall under the lower ears' holes", {"pins": "filament"}, None, None, None, True),
    ("ujoint-large-bore", "ujoint", "A joint for 16 mm shafts printed in place: the two yokes' 8 mm lower pins end short of each other in the ring's corner", {"bore_a": 16, "bore_b": 16}, None, None, None, True),
    ("ujoint-refused", "ujoint", "A bend past what the ears allow is refused", {"angle": 60}, None, None, "invalid_input"),
    ("coupling", "coupling", "Defaults: a rigid sleeve from a 5 mm D shaft to a 6 mm hex, a set screw on each", {}, None, faces("Coupling sleeve 15 x 17.5"), None, True),
    ("coupling-clamp", "coupling", "A clamp: split along one side, an M3 screw across each half into a nut pocket", {"kind": "clamp"}, None, None, None),
    ("coupling-jaw", "coupling", "A jaw coupling: three jaws a hub and a TPU spider between them", {"kind": "jaw"}, None, faces("Coupling jaw hub A 19", "Coupling jaw hub B 19", "Coupling spider 19"), None),
    ("coupling-oldham", "coupling", "An Oldham coupling: two hubs with tongues, a flat disc with a slot for each", {"kind": "oldham"}, None, None, None),
    ("coupling-dog", "coupling", "A drive dog: two hubs whose dogs interleave with a degree of play", {"kind": "dog"}, None, None, None),
    ("coupling-dogbone", "coupling", "A dogbone in two slotted cups, plunging 6 mm, its balls pinned, the cups' mouths flared for 25 degrees with the ball in by half the plunge", {"kind": "dogbone"}, None, faces("Dogbone cup A 17.5", "Dogbone bone 5 x 40", "Dogbone cup B 17.5"), None, True),
    ("coupling-cvd", "coupling", "A CVD: the wheel cup's holes round, the bone turning on its pin there as far as the cup lets it", {"kind": "cvd"}, None, None, None),
    ("coupling-angle-refused", "coupling", "A dogbone leaning 30 degrees over a 12 mm plunge would need its cups' mouths to open under the ball: refused", {"kind": "dogbone", "plunge": 12, "max_angle": 30}, None, None, "invalid_input"),
    ("coupling-refused", "coupling", "A cross pin too thick for its ball is refused", {"kind": "dogbone", "pin": 5}, None, None, "invalid_input"),
    ("bearing", "bearing", "Defaults: a 6 x 22 x 7 roller bearing printed in place, nine rollers held by a ridge in the races' grooves", {}, None, faces("Roller bearing 6x22x7", "Roller bearing inner race 6x22x7", "Roller 6x22x7"), None, True),
    ("bearing-ball", "bearing", "A ball bearing printed in place, the balls on their 45 degree flats in round grooves that hold them in above and below", {"kind": "ball"}, None, None, None, True),
    ("bearing-ball-flange", "bearing", "A printed ball bearing round a 10 mm shaft in a four-bolt flange", {"kind": "ball", "bore": 10, "housing": "flange"}, None, None, None),
    ("bearing-ball-refused", "bearing", "A 22 mm ball bearing round 6 mm: its races could not hold in balls large enough against the gap: refused", {"kind": "ball", "outside": 22}, None, None, "invalid_input"),
    ("bearing-small-bore", "bearing", "A 2 mm shaft in a 40 mm roller bearing: three rollers, as many as leave their span and the gap across the chord between neighbours", {"bore": 2, "outside": 40}, None, None, None),
    ("bearing-pillow", "bearing", "A printed roller bearing in a pillow block on the Omi grid, printed on its side", {"housing": "pillow"}, None, None, None),
    ("bearing-bushing", "bearing", "A plain bushing in a pillow block on the toy grid", {"kind": "bushing", "housing": "pillow", "grid": "toy"}, None, None, None),
    ("bearing-thrust", "bearing", "A thrust washer", {"kind": "thrust"}, None, None, None),
    ("bearing-seat-608", "bearing", "A 608 bearing's seat in a four-bolt flange on the Omi grid", {"kind": "seat", "bearing": "608", "housing": "flange"}, None, faces("Flange bearing 608"), None),
    ("bearing-flange-thick", "bearing", "A 60 mm roller bearing in a flange thicker than it: the plate is cut through over the races", {"housing": "flange", "outside": 60}, None, None, None),
    ("bearing-bushing-flange", "bearing", "A 2 mm bushing in a 3 mm flange: its bore runs through the plate", {"kind": "bushing", "width": 2, "housing": "flange"}, None, None, None),
    ("bearing-seat-mr105", "bearing", "An MR105's seat, shielded, in an insert", {"kind": "seat", "bearing": "MR105"}, None, None, None),
    ("bearing-refused", "bearing", "More rollers than fit are refused", {"rollers": 32}, None, None, "invalid_input"),
    ("adaptor", "adaptor", "Defaults: a 5 mm D motor shaft pressed into an 8 mm hex sleeve", {}, None, faces("Adaptor d 5 to hex 8"), None, True),
    ("adaptor-set-screw", "adaptor", "A hex sleeve with a hole across it for the gear's set screw", {"kind": "sleeve", "hold": "set_screw"}, None, None, None),
    ("adaptor-bearing", "adaptor", "A 608 bearing on a 5 mm D shaft, on a collar against its inner race", {"kind": "bearing", "bearing": "608"}, None, faces("Adaptor d 5 to 608"), None),
    ("adaptor-ball-stud", "adaptor", "An M3 ball-stud boss on a base with two Omi grid holes", {"kind": "ball_stud"}, None, None, None),
    ("adaptor-spring-perch", "adaptor", "A perch centring a 12 mm spring on a 5 mm D shaft", {"kind": "spring_perch"}, None, None, None),
    ("adaptor-refused", "adaptor", "A bearing whose bore leaves no wall round the shaft is refused", {"kind": "bearing", "bearing": "MR63"}, None, None, "invalid_input"),
    ("differential", "differential", "Defaults: an open differential, four spiders on a printed cross, a 40-tooth bevel ring at the side and its pinion, dogbone cups on the outdrives",
     {}, None, faces("Diff case A 39.27", "Diff case B 39.27", "Diff ring z40 m1", "Diff pinion z13 m1", "Diff side gear z16 m1.25", "Diff spider z10 m1.25", "Diff cross 4 x 3", "Diff outdrive A d 5 x 31.69", "Diff outdrive B d 5 x 22.4", "Diff cup 17.5", "Diff case pin 2.5 x 7.2"), None, True),
    ("differential-centre", "differential", "A spur ring at the centre between the case's halves, a spur pinion beside it",
     {"layout": "centre"}, None, faces("Diff case 39.27", "Diff spur ring z40 m1.05", "Diff pinion z13 m1.05", "Diff side gear z16 m1.25", "Diff spider z10 m1.25", "Diff cross 4 x 3", "Diff outdrive d 5 x 23.8", "Diff cup 17.5", "Diff case pin 2.5 x 13.6"), None),
    ("differential-spool", "differential", "A locked spool: both outdrives keyed into the case, no spiders",
     {"diff": "spool"}, None, faces("Diff spool A 39.27", "Diff spool B 39.27", "Diff ring z40 m1", "Diff pinion z13 m1", "Diff outdrive A d 5 x 28.59", "Diff outdrive B d 5 x 22.7", "Diff cup 17.5", "Diff case pin 2.5 x 7.2"), None),
    ("differential-three", "differential", "Three spiders on a printed Y, between 18-tooth side gears, hex outdrives", {"diff": "open", "spiders": "3", "side_teeth": 18, "outdrive": "hex"}, None, None, None),
    ("differential-steel", "differential", "Two spiders on a bought steel cross pin, steel dowels joining the case, D outdrives", {"diff": "open", "spiders": "2", "steel_pin": True, "outdrive": "d"}, None, None, None),
    ("differential-refused", "differential", "Three spiders between 16-tooth side gears do not go together: refused", {"diff": "open", "spiders": "3"}, None, None, "invalid_input"),
    ("gearbox", "gearbox", "Defaults: a 540 motor's 15-tooth pinion, a 60-tooth spur, one idler and an open differential in split halves pinned together: 10.4:1, the 540 in its recess, the pinion and spur clear of its boss",
     {}, None, faces("Gearbox half A", "Gearbox half B", "Gearbox pin 2.5 x 7.6", "Gearbox top shaft d 5 x 48.9", "Gearbox top gear z20 m1", "Gearbox idler z26 m1", "Gearbox spacer 5 x 11.2", "Gearbox diff case 39.27", "Gearbox diff spur ring z52 m1", "Gearbox diff side gear z16 m1.25", "Gearbox diff spider z10 m1.25", "Gearbox diff cross 4 x 3", "Gearbox diff outdrive d 5 x 24.8", "Gearbox diff cup 17.5", "Gearbox diff case pin 2.5 x 13.2", "Gearbox pinion z15 m1", "Gearbox spur z60 m1"), None, True),
    ("gearbox-slipper", "gearbox", "A dual-pad slipper clutch on the spur: TPU pads, a pressure plate and a printed diamond-wire spring, the top shaft ending where the squeezed spring does, a pilot in its end",
     {"slipper": "dual"}, None, faces("Gearbox half A", "Gearbox half B", "Gearbox pin 2.5 x 7.6", "Gearbox top shaft d 5 x 77.17", "Gearbox top gear z20 m1", "Gearbox idler z26 m1", "Gearbox spacer 5 x 11.2", "Gearbox diff case 39.27", "Gearbox diff spur ring z52 m1", "Gearbox diff side gear z16 m1.25", "Gearbox diff spider z10 m1.25", "Gearbox diff cross 4 x 3", "Gearbox diff outdrive d 5 x 24.8", "Gearbox diff cup 17.5", "Gearbox diff case pin 2.5 x 13.2", "Gearbox pinion z15 m1", "Gearbox spur z60 m1", "Gearbox slipper hub 47.6", "Gearbox slipper pad 46", "Gearbox slipper plate 47.6", "Gearbox slipper spring 10.24 x 25.97"), None),
    ("gearbox-frame", "gearbox", "An open frame on the Omi grid, two idlers, a single-pad slipper with a bought spring, a spool output with hex outdrives",
     {"housing": "frame", "idlers": 2, "slipper": "single", "bought_spring": True, "diff": "spool", "outdrive": "hex"}, None, None, None),
    ("gearbox-motor-37d", "gearbox", "A Pololu 37D in its recess, its shaft 7 mm off its face's centre on the pinion's axis, four of its six screws kept clear of the boss's slot, the halves screwed together",
     {"motor": "37d", "screws": True}, None, {"gearbox": {"hardware": ["4 × bearing MR105ZZ (5 × 10 × 4): the top shaft's two and the differential's two", "4 × M3 × 35 socket head screws joining the halves, through half B into half A's floor", "1 × M3 × 35 socket head screw through the idler's journal, from half B into half A's floor", "4 × M3 × 5 socket head screws for the motor (3 deep into its face at most); its other 2 holes lie by the boss, whose slot leaves their screws no seat"]}}, None, True),
    ("gearbox-screws-scale-16", "gearbox", "From the scale in a 1/16 design, the halves screwed together: the posts' screws reach half A's floor with their heads on half B's face, their holes through it; the idler's 4 mm journal too thin for a screw",
     {"screws": True}, "scale-16.sc", {"gearbox": {"hardware": ["4 × bearing MR63ZZ (3 × 6 × 2.5): the top shaft's two and the differential's two", "4 × M3 × 30 socket head screws joining the halves, through half B into half A's floor", "2 × M3 × 6 socket head screws for the motor (5 deep into its face at most)"]}}, None, True),
    ("gearbox-refused", "gearbox", "No idler puts the differential's outdrive cup inside the 60-tooth spur's reach: refused", {"idlers": 0}, None, None, "invalid_input"),
    ("axle", "axle", "Defaults: a live beam axle on a 190 mm track, the differential in a round pumpkin, half-shafts to 12 mm wheel hexes, a 4-link's mounts",
     {}, None, faces("Axle housing upper", "Axle housing lower", "Axle diff case A 39.27", "Axle diff case B 39.27", "Axle diff ring z40 m1", "Axle diff pinion z13 m1", "Axle diff side gear z16 m1.25", "Axle diff spider z10 m1.25", "Axle diff cross 4 x 3", "Axle diff case pin 2.5 x 7.2", "Half-shaft d 5 x 92.1", "Axle pinion shaft d 4 x 29.08"), None, True),
    ("axle-portal", "axle", "A portal axle: a box and cover at each end, the wheel's gear 18 mm below the half-shaft's, 2:1",
     {"kind": "portal"}, None, faces("Axle housing upper", "Axle housing lower", "Axle diff case A 39.27", "Axle diff case B 39.27", "Axle diff ring z40 m1", "Axle diff pinion z13 m1", "Axle diff side gear z16 m1.25", "Axle diff spider z10 m1.25", "Axle diff cross 4 x 3", "Axle diff case pin 2.5 x 7.2", "Half-shaft d 5 x 84.4", "Axle pinion shaft d 4 x 29.08", "Axle portal cover 18", "Axle portal box 18", "Axle portal gear z12 m1", "Axle portal gear z24 m1", "Axle wheel stub d 5 x 22.1"), None),
    ("axle-dead", "axle", "A dead beam with a 3-link's lugs, stubs pressed into its ends for free-turning hubs",
     {"kind": "dead", "links": "3link"}, None, faces("Axle housing upper", "Axle housing lower", "Axle stub d 5 x 15.4"), None),
    ("axle-stub", "axle", "A driven stub axle for OmiChassis' knuckle, the Coupling command's dogbone cup on its inner end",
     {"kind": "stub"}, None, faces("Stub axle d 5 x 23.9", "Stub axle cup 5"), None),
    ("axle-panhard-bushings", "axle", "A live beam with a panhard bar's lug, printed bushings and bought steel shafts", {"kind": "beam", "links": "panhard", "bushings": True, "steel_shafts": True}, None, None, None),
    ("axle-scale-24", "axle", "From the scale in a 1/24 design: a 7 mm hex's 4 mm half-shafts, the track grown until the differential fits; the joining screw the neck stood over moved beside the end housing on the other side", {}, "scale-24.sc", None, None),
    ("axle-portal-24", "axle", "A portal axle at 1/24, its tubes short: the pumpkin's end stands over the joining screws' holes, cut open again last, and the screw the neck stood over moves beside the end housing on the other side", {"kind": "portal"}, "scale-24.sc", None, None),
    ("axle-scale-28", "axle", "From the scale in a 1/28 design: the pumpkin's end over the joining screws' holes, cut open again last, and the screw the neck stood over moved beside the end housing on the other side", {}, "scale-28.sc", None, None),
    ("axle-refused", "axle", "An 8 mm tube leaves the half-shafts' bore no wall: refused", {"kind": "beam", "tube": 8}, None, None, "invalid_input"),
]

# Edit part. The designs edits start from, saved after a run: a splined shaft and an adaptor the
# user turned a quarter and lifted 100 mm (made without joints, which would hold them), a dogbone
# plunged 3 mm, a universal joint bent 30 degrees turned 40 on its input (the loop follows), a
# printed bearing's inner race turned 30 (its rollers follow through their couplings), and a
# differential, a gearbox and an axle turned on their pinions (the case, the train and the wheels
# follow, the rigid groups holding the cases' halves, rings and pins). Each edit gives `op`, the
# record's key, and the inputs it changes. Before a case is written, every body it makes is checked
# against a new run of the edited inputs moved or turned the same way: its name, volume and box.
T = [0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 100]  # a quarter turn about Z, then 100 up


def turn(joint, value, now=None):
    """The joint `joint` driven to `value` before the recorded design is saved, and the same joint
    of a new run of the edited inputs, by the name it has there (`now`, when that differs)."""
    return cmd("joint.drive", joint=joint, value=value), cmd("joint.drive", joint=now or joint, value=value)


MOVED = (cmd("occurrence.move", occurrence=2, to_matrix=T),) * 2
EDITS = {
    # case: (entry, the run recorded, the edit's inputs, what is moved or driven before it is saved
    # and in a new run of the edited inputs)
    "shaft-edit-moved": ("shaft", {"profile": "spline", "size": 8, "joints": False}, {"length": 80}, MOVED),
    "adaptor-edit-moved": ("adaptor", {}, {"length": 12, "outside_size": 10}, MOVED),
    "coupling-edit-plunged": ("coupling", {"kind": "dogbone"}, {"length": 50}, turn("Dogbone bone 5 x 40 plunge", 3, "Dogbone bone 5 x 50 plunge")),
    "ujoint-edit-turned": ("ujoint", {"angle": 30}, {"bore_a": 5}, turn("U-joint yoke A 13 axis", 40)),
    "bearing-edit-turned": ("bearing", {}, {"width": 8}, turn("Roller bearing inner race 6x22x7 axis", 30, "Roller bearing inner race 6x22x8 axis")),
    "differential-edit-turned": ("differential", {}, {"ring_teeth": 42}, turn("Diff pinion z13 m1 axis", 90)),
    "gearbox-edit-turned": ("gearbox", {}, {"spur_teeth": 70}, turn("Gearbox pinion z15 m1 axis", 60)),
    "axle-edit-turned": ("axle", {}, {"track": 220}, turn("Axle diff pinion z13 m1 axis", 90)),
}
WHAT = {
    "shaft-edit-moved": "The recorded splined shaft, which the user turned a quarter and lifted 100 mm, made 80 mm long: changed in place where the user put it, its Shaft Spline with it",
    "adaptor-edit-moved": "The recorded sleeve adaptor, which the user turned a quarter and lifted 100 mm, made 12 mm long round a 10 mm hex: changed in place where the user put it",
    "coupling-edit-plunged": "The recorded dogbone, plunged 3 mm in its cups, made 50 mm ball to ball: changed in place, joined again, plunged as far",
    "ujoint-edit-turned": "The recorded universal joint bent 30 degrees, turned 40 on its input, bored 5 mm at A: changed in place, its loop joined again and turned as far",
    "bearing-edit-turned": "The recorded roller bearing, its inner race turned 30 degrees, made 8 mm wide: changed in place, its rollers coupled to the race again and turned as far",
    "differential-edit-turned": "The recorded differential, turned 90 degrees on its pinion, given a 42-tooth ring: changed in place, its rigid group, gears and couplings made again and turned as far",
    "gearbox-edit-turned": "The recorded gearbox, turned 60 degrees on its pinion, given a 70-tooth spur: changed in place, its rigid groups and train made again and turned as far",
    "axle-edit-turned": "The recorded axle, turned 90 degrees on its pinion, on a 220 mm track: changed in place, its rigid groups, gears and couplings made again and turned as far",
}
for name, (entry, made, change, (after, _)) in EDITS.items():
    designs[f"recorded-{name}.sc"] = [drive.entry(entry, made), after]
# A design an older OmiDrive recorded, kept as it was saved (this script does not make it): the
# gearbox of gearbox-edit-turned, turned 60 degrees on its pinion, from before its halves' idler
# journals were bored for screws. Its steps differ from what the run makes now, so the edit
# rebuilds it, and must still keep its parts, joints, placements and the pinion's turn: every body
# as a new run of the edited inputs makes it, turned as far.
# Three more, kept as OmiDrive 0.51.0 saved them before the print-defects pass (#82): the universal
# joint of ujoint-edit-turned, whose yokes' fixing holes now start on bridge layers; the axle of
# axle-edit-turned, whose chamber's roofs are now inside its round and whose neck is pushed, not
# revolved; and the splined shaft of shaft-edit-moved, whose teeth are now reshaped to print.
OLDER = {
    "gearbox-edit-older": ("gearbox-edit-turned", "recorded-gearbox-edit-older.sc", "The gearbox an older OmiDrive recorded, turned 60 degrees on its pinion, given a 70-tooth spur: its steps differ from the run's now, so it is rebuilt, keeping its parts, joints, placements and turn"),
    "ujoint-edit-older": ("ujoint-edit-turned", "recorded-ujoint-edit-older.sc", "The universal joint OmiDrive 0.51.0 recorded, bent 30 degrees and turned 40 on its input, bored 5 mm at A: its yokes' steps differ from the run's now, so it is rebuilt, keeping its parts, loop, placements and turn"),
    "axle-edit-older": ("axle-edit-turned", "recorded-axle-edit-older.sc", "The axle OmiDrive 0.51.0 recorded, turned 90 degrees on its pinion, on a 220 mm track: its housing's steps differ from the run's now, so it is rebuilt, keeping its parts, joints, placements and turn"),
    "shaft-edit-older": ("shaft-edit-moved", "recorded-shaft-edit-older.sc", "The splined shaft OmiDrive 0.51.0 recorded, which the user turned a quarter and lifted 100 mm, made 80 mm long: its spline's steps differ from the run's now, so it is rebuilt, keeping its place"),
}
chosen = options(sys.argv[1:])[0]
wanted = [n for n in EDITS if not chosen or n in chosen or any(n == of and o in chosen for o, (of, _, _) in OLDER.items())]


def fresh(name):
    """A new run of an edit case's edited inputs, moved or driven as its recorded design was: its
    reply and every body's name, volume and box."""
    entry, made, change, (_, again) = EDITS[name]
    ran = drive.run([drive.entry(entry, {**made, **change}), again, cmd("inspect.measure")])
    return ran[0].get("result", ran[0]), [body(b) for b in ran[-1].get("bodies", [])]


def same_as_fresh(name, reply, saved=None, label=None):
    """Fails, naming the bodies, unless the edit of case `name` (in `saved`, a design: by default
    its recorded design, made now) makes every body a new run of its edited inputs makes, moved or
    turned the same way, of the same volume and box. Returns the edit's reply."""
    entry, _, change, _ = EDITS[name]
    if saved is None:
        saved, _ = drive.make_design(f"recorded-{name}.sc", designs[f"recorded-{name}.sc"])
    name = label or name
    edited = drive.measure(entry, {**change, "op": "1"}, saved)
    by_name = lambda bodies: {b["name"]: b for b in bodies}  # noqa: E731
    now, new = by_name(edited["bodies"]), by_name(reply[1])
    if sorted(now) != sorted(new):
        sys.exit(f"{name}: the edit made {sorted(now)}, a new run {sorted(new)}")
    differ = [n for n in new if not contains(now[n], new[n], TOLERANCE)]
    if differ:
        sys.exit(f"{name}: the edit's {', '.join(differ)} differ from a new run's: {[now[n] for n in differ]} against {[new[n] for n in differ]}")
    print(name, f"{len(now)} bodies as a new run makes them, moved or turned the same way")
    return edited["reply"]


FRESH = {n: fresh(n) for n in wanted}
for n in wanted:
    same_as_fresh(n, FRESH[n])
for name, (entry, _, change, _) in EDITS.items():
    expect = {"edited": "in place", "record": "1"}
    reply = FRESH.get(name, ({}, []))[0]
    for key in ("joints", "print_faces"):
        if reply.get(key):
            expect[key] = reply[key]
    cases.append((name, entry, WHAT[name], {**change, "op": "1"}, f"recorded-{name}.sc", expect, None, True))
for name, (of, design, what) in OLDER.items():
    if not chosen or name in chosen:
        edited = same_as_fresh(of, FRESH[of], drive.tests / design, name)
        if edited.get("edited") != "rebuilt":
            sys.exit(f"{name}: the edit of the older design was {edited.get('edited')}, not rebuilt")
    entry, _, change, _ = EDITS[of]
    reply = FRESH.get(of, ({}, []))[0]
    expect = {"edited": "rebuilt", "record": "1", **{k: reply[k] for k in ("joints", "print_faces") if reply.get(k)}}
    cases.append((name, entry, what, {**change, "op": "1"}, design, expect, None, True))
cases.append(("edit-part", "edit", "Edit part finds the record of a spider the differential made and asks for the differential's form; outside the app SolidCraft answers that the form needs it",
              {"part": [{"type": "body", "name": "Diff spider z10 m1.25"}]}, "recorded-differential-edit-turned.sc", None, "interactive_required"))

drive.write(designs, cases, only=sys.argv[1:])
