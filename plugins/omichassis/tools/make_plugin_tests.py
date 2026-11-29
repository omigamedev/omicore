#!/usr/bin/env python3
"""Writes plugin-tests/*.json, and the designs some cases start from, from what the built plugin
makes in a headless SolidCraft: each case's body count and volume are measured here and become what
`solidcraft-cli plugin test` expects. Run it after ./build.sh --plugin omichassis when a part or a
default changes, and read the diff: a volume that moved is a part that changed. This is OmiChassis'
list of cases; the workspace's tools/plugin_tests.py runs them.

Every case that builds also expects its reply's print_faces: SolidCraft marked the face each
printed part lies on (a bought part, shown as a reference body, has none).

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


BELLCRANK = ("Servo saver 25T", "Bellcrank", "Bellcrank post", "Ball stud 6", "Drag link 6 x 55", "Tie rod 6 x 46.27")
KNUCKLES = ("Knuckle left", "Stub axle 5 x 20.2", "Knuckle right")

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
    ("arm-refused", "arm", "An arm too short for its two ends is refused", {"length": 12}, None, None, "invalid_input"),
    ("knuckle", "knuckle", "Defaults: a left front knuckle on two ball studs, 10 degrees of caster, a printed stub for a 12 mm hex hub", {}, None, faces("Knuckle left", "Stub axle 5 x 20.2", "Ball stud 6"), None, True),
    ("knuckle-kingpin", "knuckle", "A knuckle on a printed kingpin in its C-hub", {"pivot": "kingpin"}, None, faces("Knuckle left", "C-hub left", "Kingpin 3 x 34.8", "Stub axle 5 x 21", "Ball stud 6"), None),
    ("knuckle-rear-pin", "knuckle", "A rear hub carrier on the lower arm's hinge pin, a camber stud at its top", {"type": "rear", "pivot": "pin"}, None, faces("Hub carrier left", "Stub axle 5 x 14.8", "Ball stud 6"), None),
    ("knuckle-bearings-right", "knuckle", "A right knuckle with 8 degrees of KPI and bearing seats for a driven axle", {"axle": "bearings", "side": "right", "kpi": 8}, None, faces("Knuckle right", "Ball stud 6"), None),
    ("knuckle-steel-front-steer", "knuckle", "A steel stub axle, the tie rod in front of the axle, 6 degrees of caster", {"axle": "steel", "steer": "front", "caster": 6}, None, faces("Knuckle left", "Ball stud 6"), None),
    ("knuckle-scale-8", "knuckle", "From the scale in a 1/8 design: a 17 mm hex's axle", {}, "scale-8.sc", None, None),
    ("knuckle-refused", "knuckle", "A front knuckle on a hinge pin is refused: it could not steer", {"pivot": "pin"}, None, None, "invalid_input"),
    ("steering", "steering", "Defaults: bellcranks and a drag link from a standard servo's saver, solved for 100 % Ackermann, with both knuckles", {}, None, faces(*BELLCRANK, *KNUCKLES), None, True),
    ("steering-rack", "steering", "A rack and pinion, the pinion the servo saver's ring, the rack on a dovetail rail", {"mechanism": "rack"},
     None, faces("Servo saver pinion 25T", "Steering rack m1 x8", "Rack rail", "Ball stud 6", "Tie rod 6 x 46.42", "Knuckle left", "Stub axle 5 x 20", "Knuckle right"), None),
    ("steering-horn", "steering", "The linkage alone, its saver screwed to the servo's own horn", {"knuckles": False, "horn": "bought"},
     None, faces("Servo saver horn", "Bellcrank", "Bellcrank post", "Ball stud 6", "Drag link 6 x 55", "Tie rod 6 x 46.27"), None),
    ("steering-micro-threaded", "steering", "A micro servo's 21T saver, 60 % Ackermann, the links rod ends on threaded rods and bought balls",
     {"servo": "micro", "rod": "threaded", "ball": "bought", "bought_ball": "auto", "ackermann": 60},
     None, faces("Servo saver 21T", "Bellcrank", "Bellcrank post", "Drag link end 4.8 snap M3", "Tie rod end 4.8 snap M3", "Knuckle left", "Stub axle 5 x 17.8", "Knuckle right"), None),
    ("steering-refused", "steering", "Kingpins too close for the steering arms are refused", {"kingpins": 90}, None, None, "invalid_input"),
]

chassis.write(designs, cases, only=sys.argv[1:])
