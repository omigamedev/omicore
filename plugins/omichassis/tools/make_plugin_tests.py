#!/usr/bin/env python3
"""Writes plugin-tests/*.json, and the designs some cases start from, from what the built plugin
makes in a headless SolidCraft: each case's body count and volume are measured here and become what
`solidcraft-cli plugin test` expects. Run it after ./build.sh --plugin omichassis when a part or a
default changes, and read the diff: a volume that moved is a part that changed. This is OmiChassis'
list of cases; the workspace's tools/plugin_tests.py runs them.

Every case that builds also expects its reply's print_faces: SolidCraft marked the face each
printed part lies on (a bought part, shown as a reference body, has none). The first cases name
them; the rest take them from the reply, and the run stops when SolidCraft laid any but the parts
the reply names that are not references.

A field shown only when another has a value (the pivot ball when the ball is bought) is given with
that value: SolidCraft leaves out a field whose controlling field a script does not give.
usage: python3 tools/make_plugin_tests.py [case ...]   (all cases, and the designs, when none is named)
Needs solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))  # the workspace's tools/
from plugin_tests import PluginTests, cmd  # noqa: E402

chassis = PluginTests("omichassis")

# The designs cases start from: a model at 1/8, and a printer whose holes come out 0.35 mm small.
designs = {
    "scale-8.sc": [cmd("parameters.add", name="omi_scale", expression="8")],
    "printer-profile.sc": [cmd("parameters.add", name="print_hole_comp", expression="0.35 mm", unit="mm")],
}


def faces(*bodies):
    """What a case's reply holds when each of these bodies was laid on a print face."""
    return {"print_faces": list(bodies)}


def printed(reply):
    """The bodies a run should have laid on print faces: every part it made but the bought ones it
    shows, whose names end in "(reference)"."""
    return [c for c in reply.get("components", []) if not c.endswith("(reference)")]


BELLCRANK = ("Servo saver 25T", "Bellcrank", "Bellcrank post", "Ball stud 6", "Drag link 6 x 55", "Tie rod 6 x 46.92")
KNUCKLES = ("Knuckle left", "Stub axle 5 x 19.4", "Knuckle right")

# (file, entry, description, params, design, expected reply values, expected error, boxes)
cases = [
    ("balljoint", "balljoint", "Defaults: a rod end with a snap cup for a 6 mm printed ball, on an M3 shank, and its ball stud in it", {}, None, faces("Rod end 6 snap M3", "Ball stud 6"), None, True),
    ("balljoint-stud", "balljoint", "A printed ball stud, standing on its flange", {"kind": "stud"}, None, faces("Ball stud 6"), None),
    ("balljoint-screwed", "balljoint", "A rod end whose ball a screwed ring holds", {"cup": "screwed"}, None, faces("Rod end 6 screwed M3", "Cup ring 6", "Ball stud 6"), None),
    ("balljoint-sliding", "balljoint", "A sliding seat and a snap lip of six fingers", {"seat": "sliding", "fingers": 6}, None, faces("Rod end 6 snap M3", "Ball stud 6"), None),
    ("balljoint-link", "balljoint", "A printed link, 50 mm ball to ball, and its two studs", {"kind": "link"}, None, faces("Link 6 x 50", "Ball stud 6"), None),
    ("balljoint-turnbuckle", "balljoint", "Two rod ends on a turnbuckle for bought 4.8 mm pivot balls, shown as references", {"kind": "link", "rod": "turnbuckle", "ball": "bought", "bought_ball": "4.8"}, None, faces("Rod end 4.8 snap M3"), None),
    ("balljoint-printer-profile", "balljoint", "A printer whose holes come out 0.35 mm small: the seat is drawn 0.15 larger than on a P2S", {}, "printer-profile.sc", faces("Rod end 6 snap M3", "Ball stud 6"), None),
    ("balljoint-refused", "balljoint", "A printed ball under 4.8 mm is refused: its screw has no room", {"diameter": 4}, None, None, "invalid_input"),
    ("arm", "arm", "Defaults: a 70 mm lower A-arm with a ball cup, on a printed 3 mm pin in its mount on the grid", {}, None, faces("Lower arm 70", "Arm mount 30", "Hinge pin 3 x 41.6"), None, True),
    ("arm-upper", "arm", "A 55 mm upper A-arm, printed upside down, its cup opening down", {"type": "upper"}, None, faces("Upper arm 55", "Arm mount 30", "Hinge pin 3 x 41.6"), None),
    ("arm-trailing", "arm", "An 80 mm trailing arm on its side, the axle's bushing in its far end", {"type": "trailing"}, None, faces("Trailing arm 80", "Arm mount 16", "Hinge pin 3 x 27.6"), None),
    ("arm-clevis-bearings", "arm", "A pin clevis at the outer end, the arm turning in flanged bearings on a steel pin", {"outer": "pin", "bushing": "bearing", "pin": "steel"}, None, faces("Lower arm 70", "Arm mount 30"), None),
    ("arm-screw-swept", "arm", "An M3 screw as the pin, turned 8 degrees and tilted 4", {"pin": "screw", "yaw": 8, "pitch": 4}, None, faces("Lower arm 70", "Arm mount 30"), None),
    ("arm-steep-pin", "arm", "A pin turned 15 degrees and tilted 15 in a 40 mm mount, held as high as the arm swinging 30 degrees each way comes below it",
     {"yaw": -15, "pitch": 15, "spacing": 40}),
    ("arm-thick", "arm", "A 7.6 mm plate, the thickest whose ball cup, rising with it, lets the knuckle's stud swing 10 degrees", {"thickness": 7.6}),
    ("arm-thick-refused", "arm", "A 12 mm plate is refused: its ball cup's top would stand past the knuckle's ball stud's flange", {"thickness": 12}, None, None, "invalid_input"),
    ("arm-refused", "arm", "An arm too short for its two ends is refused", {"length": 12}, None, None, "invalid_input"),
    ("knuckle", "knuckle", "Defaults: a left front knuckle on two ball studs, 10 degrees of caster, a printed stub for a 12 mm hex hub", {}, None, faces("Knuckle left", "Stub axle 5 x 20.2", "Ball stud 6"), None, True),
    ("knuckle-kingpin", "knuckle", "A knuckle on a printed kingpin in its C-hub", {"pivot": "kingpin"}, None, faces("Knuckle left", "C-hub left", "Kingpin 3 x 34.8", "Stub axle 5 x 21", "Ball stud 6"), None),
    ("knuckle-kingpin-lock", "knuckle", "A kingpin knuckle steering 45 degrees each way on 30 degrees of caster and 15 of KPI: its C-hub's spine set back clear of it at both locks",
     {"pivot": "kingpin", "lock": 45, "caster": 30, "kpi": 15}),
    ("knuckle-rear-pin", "knuckle", "A rear hub carrier on the lower arm's hinge pin, a camber stud at its top", {"type": "rear", "pivot": "pin"}, None, faces("Hub carrier left", "Stub axle 5 x 14.8", "Ball stud 6"), None),
    ("knuckle-bearings-right", "knuckle", "A right knuckle with 8 degrees of KPI and bearing seats for a driven axle", {"axle": "bearings", "side": "right", "kpi": 8}, None, faces("Knuckle right", "Ball stud 6"), None),
    ("knuckle-bearings-17-kpi", "knuckle", "A 17 mm hex's knuckle on bearings with 15 degrees of KPI: its print face between its seat's leaning mouth and its top end's flat",
     {"hex": "17", "axle": "bearings", "kpi": 15}),
    ("knuckle-steel-front-steer", "knuckle", "A steel stub axle, the tie rod in front of the axle, 6 degrees of caster", {"axle": "steel", "steer": "front", "caster": 6}, None, faces("Knuckle left", "Ball stud 6"), None),
    ("knuckle-scale-8", "knuckle", "From the scale in a 1/8 design: a 17 mm hex's axle", {}, "scale-8.sc", None, None),
    ("knuckle-refused", "knuckle", "A front knuckle on a hinge pin is refused: it could not steer", {"pivot": "pin"}, None, None, "invalid_input"),
    ("steering", "steering", "Defaults: bellcranks and a drag link from a standard servo's saver, solved for 100 % Ackermann, with both knuckles", {}, None, faces(*BELLCRANK, *KNUCKLES), None, True),
    ("steering-rack", "steering", "A rack and pinion, the pinion the servo saver's ring, the rack on a dovetail rail", {"mechanism": "rack"},
     None, faces("Servo saver pinion 25T", "Steering rack m1 x8", "Rack rail", "Ball stud 6", "Tie rod 6 x 47.03", "Knuckle left", "Stub axle 5 x 19.4", "Knuckle right"), None),
    ("steering-caster-kpi", "steering", "Knuckles on 20 degrees of caster and 10 of KPI: the arms solved for their balls turning about the leaning axes, up the knuckles", {"caster": 20, "kpi": 10}),
    ("steering-horn", "steering", "The linkage alone, its saver screwed to the servo's own horn at 7.5 mm, its 18 mm arms' ball seats past the saver's spokes",
     {"knuckles": False, "horn": "bought", "horn_radius": 7.5, "arm": 18, "kingpins": 220}),
    ("steering-wheel-alone", "steering", "The linkage alone for a 120 mm wheel: its balls 8 mm over the hub, 68 mm up", {"knuckles": False, "wheel": 120}, None, None, None, True),
    ("steering-long-link-refused", "steering", "Kingpins 400 mm apart with 15 mm arms are refused: their drag link would be 295 mm, past a ball joint's 250", {"kingpins": 400}, None, None, "invalid_input"),
    ("steering-horn-refused", "steering", "A bought horn's saver with 15 mm arms is refused: their ball seats would fall between its spokes", {"horn": "bought"}, None, None, "invalid_input"),
    ("steering-micro-threaded", "steering", "A micro servo's 21T saver, 60 % Ackermann, the links rod ends on threaded rods and bought balls",
     {"servo": "micro", "rod": "threaded", "ball": "bought", "bought_ball": "auto", "ackermann": 60},
     None, faces("Servo saver 21T", "Bellcrank", "Bellcrank post", "Drag link end 4.8 snap M3", "Tie rod end 4.8 snap M3", "Knuckle left", "Stub axle 5 x 17.4", "Knuckle right"), None),
    ("steering-refused", "steering", "Kingpins too close for the steering arms are refused", {"kingpins": 90}, None, None, "invalid_input"),
    ("shock", "shock", "Defaults: a 95 mm coil-over damped by friction on a printed shaft, eyes at both ends, a printed diamond-wire spring and its coils on the shock", {}, None, None, None, True),
    ("shock-oil-steel", "shock", "An oil shock on a steel rod, three holes through its piston, an O-ring sealing the rod", {"damper": "oil", "shaft": "steel"}),
    ("shock-air-cups", "shock", "An air shock with a ball cup at each end, on a steel rod", {"damper": "air", "shaft": "steel", "upper_end": "cup", "lower_end": "cup"}),
    ("shock-bought-spring", "shock", "A bought steel spring, shown as a reference, the collar set for its preload", {"spring": "bought"}),
    ("shock-in-place", "shock", "The spring printed round the body, in the same print", {"spring_print": "in_place"}),
    ("shock-scale-8", "shock", "From the scale in a 1/8 design", {}, "scale-8.sc"),
    ("shock-refused", "shock", "A shock shorter than 48 mm is refused", {"length": 40}, None, None, "invalid_input"),
    ("block", "block", "Defaults: a beam of 9 holes on the Omi grid, 10 mm apart at 1/10", {}, None, None, None, True),
    ("block-corner-toy", "block", "A corner of 3 and 4 holes on the 8 mm toy grid", {"kind": "corner", "grid": "toy", "holes": 3, "holes_b": 4}),
    ("block-bent", "block", "A bent beam, its second arm turned 53.13 degrees for a 3-4-5 triangle", {"kind": "bent", "holes": 4, "holes_b": 5, "angle": 53.13}),
    ("block-plate", "block", "A plate of 5 by 3 holes", {"kind": "plate", "holes": 5, "holes_b": 3}),
    ("block-cube", "block", "A cube connector, a hole along each axis", {"kind": "cube"}),
    ("block-snap-pin", "block", "A snap pin through three beams, printed lying on its flat", {"kind": "pin", "pin": "snap", "span": 3}),
    ("block-axle-pin", "block", "An axle-pin, half a friction pin and half a hex axle", {"kind": "pin", "pin": "axle_pin", "section": "hex"}),
    ("block-cross-axle", "block", "A cross axle 4 pitches long", {"kind": "axle", "holes": 4}),
    ("block-spacer-toy", "block", "A spacer on the toy grid", {"kind": "spacer", "grid": "toy"}),
    ("block-bought-pin", "block", "A bought pin: the steel rod that slides in the holes, as a reference", {"kind": "pin", "made": "bought"}),
    ("block-scale-8", "block", "From the scale in a 1/8 design: holes 12.5 mm apart", {}, "scale-8.sc"),
    ("block-refused", "block", "A tee whose bar has an even number of holes is refused", {"kind": "tee", "holes": 4}, None, None, "invalid_input"),
    ("bracket", "bracket", "Defaults: an angle bracket of two legs of 3 grid holes, a fillet inside and 45-degree gussets", {}, None, None, None, True),
    ("bracket-screws-wide", "bracket", "An angle bracket two holes wide for M3 screws, 4.6 mm thick", {"fixing": "screw", "across": 2}),
    ("bracket-tower", "bracket", "A shock tower 50 mm tall, three rows of M3 pilots for the shocks' eyes", {"kind": "tower"}),
    ("bracket-channel", "bracket", "A U channel holding a grid beam on edge", {"kind": "channel"}),
    ("bracket-gusset-toy", "bracket", "A gusset plate on the toy grid", {"kind": "gusset", "grid": "toy"}),
    ("bracket-clamp", "bracket", "A tube clamp for an 8 mm tube, split, an M3 screw and nut across", {"kind": "clamp"}),
    ("bracket-post", "bracket", "A 6 mm body post, 60 mm tall, holes for its clips", {"kind": "post"}),
    ("bracket-servo", "bracket", "A standard servo's mount, and the servo on it as a reference", {"kind": "servo"}),
    ("bracket-servo-micro", "bracket", "A micro servo's mount on pilot holes", {"kind": "servo", "servo": "micro", "fixing": "pilot"}),
    ("bracket-steering", "bracket", "The steering's bellcrank post", {"kind": "steering"}),
    ("bracket-bumper", "bracket", "A TPU bumper 5 pitches long", {"kind": "bumper", "holes": 5}),
    ("bracket-scale-8", "bracket", "From the scale in a 1/8 design", {}, "scale-8.sc"),
    ("bracket-refused", "bracket", "A gusset plate with a leg of one hole is refused", {"kind": "gusset", "holes": 1}, None, None, "invalid_input"),
]

chassis.write(designs, cases, only=sys.argv[1:], faces=printed)
