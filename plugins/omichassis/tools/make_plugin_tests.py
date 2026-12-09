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

# The designs cases start from: models at 1/8, 1/16 and 1/28, and a printer whose holes come out
# 0.35 mm small; and the two designs the heaviest arm mounts were found in, 1/8 in PLA and 1/12 in
# ASA.
designs = {
    "scale-8.sc": [cmd("parameters.add", name="omi_scale", expression="8")],
    "scale-16.sc": [cmd("parameters.add", name="omi_scale", expression="16")],
    "scale-28.sc": [cmd("parameters.add", name="omi_scale", expression="28")],
    "printer-profile.sc": [cmd("parameters.add", name="print_hole_comp", expression="0.35 mm", unit="mm")],
    "scale-8-pla.sc": [cmd("parameters.add", name="omi_scale", expression="8"), cmd("parameters.add", name="print_material", expression='"PLA"', unit="text")],
    "scale-12-asa.sc": [cmd("parameters.add", name="omi_scale", expression="12"), cmd("parameters.add", name="print_material", expression='"ASA"', unit="text")],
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
    ("balljoint-turnbuckle-scale-28", "balljoint", "Two rod ends on a turnbuckle for bought balls in a 1/28 design: 27 mm ball to ball, as long as their ends need, where the scale's is 18",
     {"kind": "link", "rod": "turnbuckle", "ball": "bought", "bought_ball": "auto"}, "scale-28.sc", {"length_mm": 27.0}),
    ("balljoint-printer-profile", "balljoint", "A printer whose holes come out 0.35 mm small: the seat is drawn 0.15 larger than on a P2S", {}, "printer-profile.sc", faces("Rod end 6 snap M3", "Ball stud 6"), None),
    ("balljoint-refused", "balljoint", "A printed ball under 4.8 mm is refused: its screw has no room", {"diameter": 4}, None, None, "invalid_input"),
    ("arm", "arm", "Defaults: a 70 mm lower A-arm with a ball cup, on a printed 3 mm pin held by a printed C-clip in its mount on the grid", {}, None, faces("Lower arm 70", "Arm mount 30", "Hinge pin 3 x 41.6", "Pin clip 3"), None, True),
    ("arm-upper", "arm", "A 55 mm upper A-arm, printed upside down, its cup opening down", {"type": "upper"}, None, faces("Upper arm 55", "Arm mount 30", "Hinge pin 3 x 41.6", "Pin clip 3"), None),
    ("arm-trailing", "arm", "An 80 mm trailing arm on its side, the axle's bushing in its far end", {"type": "trailing"}, None, faces("Trailing arm 80", "Arm mount 16", "Hinge pin 3 x 27.6", "Pin clip 3"), None),
    ("arm-clevis-bearings", "arm", "A pin clevis at the outer end, the arm turning in flanged bearings on a steel pin", {"outer": "pin", "bushing": "bearing", "pin": "steel"}, None, faces("Lower arm 70", "Arm mount 30"), None),
    ("arm-screw-swept", "arm", "An M3 screw as the pin, turned 8 degrees and tilted 4", {"pin": "screw", "yaw": 8, "pitch": 4}, None, faces("Lower arm 70", "Arm mount 30"), None),
    ("arm-steep-pin", "arm", "A pin turned 15 degrees and tilted 15 in a 40 mm mount, held as high as the arm swinging 30 degrees each way comes below it",
     {"yaw": -15, "pitch": 15, "spacing": 40}),
    ("arm-heavy-swung", "arm", "A pin turned 15 degrees and tilted 15 on a 120 mm spacing, in ASA at 1/12: its mount's flares searched within the run's fuel",
     {"yaw": 15, "pitch": 15, "spacing": 120}, "scale-12-asa.sc"),
    ("arm-heavy-steel-pin", "arm", "An 8 mm steel pin turned 15 degrees and tilted -15, in PLA at 1/8: the heaviest arm mount found, within the run's fuel and memory",
     {"pin": "steel", "pin_diameter": 8, "yaw": 15, "pitch": -15}, "scale-8-pla.sc"),
    ("arm-thick", "arm", "A 7.6 mm plate, the thickest whose ball cup, rising with it, lets the knuckle's stud swing 10 degrees", {"thickness": 7.6}),
    ("arm-thick-refused", "arm", "A 12 mm plate is refused: its ball cup's top would stand past the knuckle's ball stud's flange", {"thickness": 12}, None, None, "invalid_input"),
    ("arm-scale-16", "arm", "From the scale in a 1/16 design: a 44 mm arm on a 2.5 mm printed pin, where the scale's would be 2", {}, "scale-16.sc",
     {"length_mm": 44.0, "pivot": {"pin": {"kind": "printed", "diameter_mm": 2.5}}}),
    ("arm-scale-28", "arm", "From the scale in a 1/28 design: a 28 mm arm, the scale's 25 lengthened so its three shock holes fit, 4.5 mm apart from 40 % of it", {}, "scale-28.sc",
     {"length_mm": 28.0}),
    ("arm-refused", "arm", "An arm too short for its two ends is refused", {"length": 12}, None, None, "invalid_input"),
    ("knuckle", "knuckle", "Defaults: a left front knuckle on two ball studs, 10 degrees of caster, a printed stub for a 12 mm hex hub", {}, None, faces("Knuckle left", "Stub axle 5 x 20.2", "Ball stud 6"), None, True),
    ("knuckle-kingpin", "knuckle", "A knuckle on a printed kingpin in its C-hub, held by a printed C-clip", {"pivot": "kingpin"}, None, faces("Knuckle left", "C-hub left", "Kingpin 3 x 34.8", "Pin clip 3", "Stub axle 5 x 21", "Ball stud 6"), None),
    ("knuckle-kingpin-lock", "knuckle", "A kingpin knuckle steering 45 degrees each way on 30 degrees of caster and 15 of KPI: its C-hub's spine set back clear of it at both locks",
     {"pivot": "kingpin", "lock": 45, "caster": 30, "kpi": 15}),
    ("knuckle-kingpin-heavy", "knuckle", "A kingpin knuckle in PLA at 1/8 steering 40 degrees on 30 of caster and 8 of KPI, its arm at 25 degrees: the heaviest found, its arm lengthened to clear the C-hub within the run's fuel",
     {"pivot": "kingpin", "lock": 40, "caster": 30, "kpi": 8, "beta": 25}, "scale-8-pla.sc"),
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
    ("steering-horn-from-scale", "steering", "A saver screwed to a bought horn at 10.5 mm: arms from the scale 20.5 mm, their ball seats past its spokes, and kingpins 197 mm apart for them",
     {"horn": "bought"}, None, {"steering_arm": {"length_mm": 20.5}, "ackermann": {"kingpins_mm": 197.0}}),
    ("steering-scale-16", "steering", "From the scale in a 1/16 design: 12 mm arms, the scale's 9.5 raised so the bellcranks' balls stand past the 25T saver's spokes, and kingpins 120 mm apart for them",
     {}, "scale-16.sc", {"steering_arm": {"length_mm": 12.0}, "ackermann": {"kingpins_mm": 120.0}}),
    ("steering-rack-scale-28", "steering", "A rack from the scale in a 1/28 design: 12 mm arms, as the bellcranks take, so that a kingpin knuckle from the scale goes with either, and kingpins 120 mm apart for them",
     {"mechanism": "rack"}, "scale-28.sc", {"steering_arm": {"length_mm": 12.0}, "ackermann": {"kingpins_mm": 120.0}}),
    ("steering-wheel-alone", "steering", "The linkage alone for a 120 mm wheel: its balls 8 mm over the hub, 68 mm up", {"knuckles": False, "wheel": 120}, None, {"linkage": {"balls_height_mm": 68.0}}),
    ("steering-long-link-refused", "steering", "Kingpins 400 mm apart with 15 mm arms are refused: their drag link would be 295 mm, past a ball joint's 250", {"kingpins": 400}, None, None, "invalid_input"),
    ("steering-horn-refused", "steering", "A bought horn's saver with 15 mm arms is refused: their ball seats would fall between its spokes", {"horn": "bought", "arm": 15}, None, None, "invalid_input"),
    ("steering-micro-threaded", "steering", "A micro servo's 21T saver, 60 % Ackermann, the links rod ends on threaded rods and bought balls (to 0.2 %: SolidCraft 0.54 draws a modelled thread's end 0.04 mm lower than 0.51 did)",
     {"servo": "micro", "rod": "threaded", "ball": "bought", "bought_ball": "auto", "ackermann": 60},
     None, faces("Servo saver 21T", "Bellcrank", "Bellcrank post", "Drag link end 4.8 snap M3", "Tie rod end 4.8 snap M3", "Knuckle left", "Stub axle 5 x 17.4", "Knuckle right"), None, True, 0.002),
    ("steering-refused", "steering", "Kingpins too close for the steering arms are refused", {"kingpins": 90}, None, None, "invalid_input"),
    ("shock", "shock", "Defaults: a 95 mm coil-over damped by friction on a printed shaft, an eye at the top and a ball cup at the bottom, a printed diamond-wire spring sized for a 400 g corner (4 coils of 5.7 mm, sagging 9.27 mm) and its coils on the shock",
     {}, None, {"wheel": {"installation_ratio": 0.6, "wheel_rate_n_per_mm": 0.193, "corner_mass_g": 400.0, "ride_frequency_hz": 3.49, "load_at_shock_n": 6.538,
                          "static_sag_mm": {"shock": 9.27, "wheel": 15.45}, "sag_of_stroke": 0.314, "wheel_travel_mm": 49.17}}, None, True),
    ("shock-soft-spring", "shock", "Six coils of a 4 mm wire on a 400 g corner: 3.49 N at full stroke for the 6.54 it needs, so the corner sits on its bump stop and the reply warns",
     {"coils": 6, "wire": 4}, None, {"warnings": ["the spring cannot carry the corner: 400 g through a ratio of 0.6 needs 6.54 N at the shock, and the spring gives 3.49 N at full stroke, so the corner sits on its bump stop; "
                                                  "a stiffer spring: a thicker wire, fewer coils or a stiffer plastic, or a bought one",
                                                  # The layers' warnings (docs/audits/layer-lines.md, OmiChassis 9 and 5).
                                                  "Shock cap 95: the eye, at full droop: pulled across the layers: weak, about 0.46 of the strength along them in PETG",
                                                  "Shock end 95: the cup's fingers: flexed standing across the layers, which pulls them apart at each flex: weak, about 0.46 of the strength along them in PETG"]}),
    ("shock-oil-steel", "shock", "An oil shock on a steel rod, three holes through its piston, an O-ring sealing the rod", {"damper": "oil", "shaft": "steel"}),
    ("shock-air-cups", "shock", "An air shock with a ball cup at each end, on a steel rod", {"damper": "air", "shaft": "steel", "upper_end": "cup", "lower_end": "cup"}),
    ("shock-bought-spring", "shock", "A bought steel spring, shown as a reference, the collar set for its preload", {"spring": "bought"}),
    ("shock-in-place", "shock", "The spring printed round the body, in the same print", {"spring_print": "in_place"}),
    ("shock-scale-8", "shock", "From the scale in a 1/8 design", {}, "scale-8.sc"),
    ("shock-eyes-steel", "shock", "Eyes at both ends, on a 3 mm steel rod: the lower eye's square foot stands on a 45-degree cone out from the stem", {"lower_end": "eye", "shaft": "steel"}),
    ("shock-spring-only-small-bore", "shock", "A spring-only shock with a 6 mm bore round a 3 mm printed shaft: its piston's 1 mm ring has no room for vents walled by two lines, so it has none",
     {"damper": "none", "bore": 6, "shaft_diameter": 3}, None, {"piston": {"diameter_mm": 5.45, "thickness_mm": 2.4, "vents": {"count": 0}}}),
    ("shock-refused", "shock", "A shock shorter than 48 mm is refused", {"length": 40}, None, None, "invalid_input"),
    # A bought pipe for the body, scripted with only the choices that show its fields.
    ("shock-pipe", "shock", "An oil shock in a bought pipe to suit the scale: PVC conduit 16 (bore 13) cut to length, two printed caps each sealed by a 10.5 x 1.5 O-ring and held by two M2 screws, a 3 x 1 O-ring on the 3 mm steel rod, a sleeve for the collar, and a gauge for the bore",
     {"damper": "oil", "shaft": "steel", "body": "pipe"}, None,
     {"body": {"kind": "pipe", "pipe": "PVC conduit 16", "outside_mm": 16.0, "bore_mm": 13.0},
      "o_rings": {"glands": [{"ring": "10.5 × 1.5", "seal": "static, radial"}, {"ring": "3 × 1", "seal": "dynamic, on the shaft", "squeeze_pct": 15.0, "stretch_pct": 0.0}]},
      "gauge": {"steps_mm": [12.6, 12.8, 13.0, 13.2, 13.4]}}, None, True),
    ("shock-pipe-own-rings", "shock", "A pipe measured 16.2 x 13.6 with the user's O-rings, AS568's 10.82 x 1.78 on the caps and 3 x 1.5 on the shaft, a ball cup at the top and an eye at the bottom",
     {"damper": "oil", "shaft": "steel", "body": "pipe", "pipe_od": 16.2, "bore": 13.6, "ring": "1.78", "ring_id": 10.82, "seal": "1.5", "seal_id": 3, "upper_end": "cup", "lower_end": "eye"}, None,
     {"body": {"kind": "pipe", "pipe": "pipe 16.2 × 13.6 (outside × bore)"}, "o_rings": {"glands": [{"ring": "10.82 × 1.78"}, {"ring": "3 × 1.5"}]}}, None, True),
    ("shock-pipe-ring-refused", "shock", "A 9 x 1.5 O-ring cannot seal conduit 16's 13 mm bore: refused, naming the inside diameters that would",
     {"damper": "oil", "shaft": "steel", "body": "c16", "ring": "1.5", "ring_id": 9}, None, None, "invalid_input"),
    ("shock-pipe-c25", "shock", "The widest pipe, PVC conduit 25 (bore 21.4), in a 110 mm shock with ball cups at both ends: its caps' screw holes print-checked on the largest cylinders they cross",
     {"damper": "oil", "shaft": "steel", "body": "c25", "length": 110, "upper_end": "cup", "lower_end": "cup"}, None,
     {"body": {"kind": "pipe", "pipe": "PVC conduit 25", "outside_mm": 25.0, "bore_mm": 21.4}}, None, True),
    ("shock-pipe-air-refused", "shock", "A pipe asked of an air shock is refused: only oil takes one",
     {"damper": "air", "shaft": "steel", "body": "c16"}, None, None, "invalid_input"),
    ("block", "block", "Defaults: a beam of 9 holes on the Omi grid, 10 mm apart at 1/10", {}, None, None, None, True),
    ("block-corner-toy", "block", "A corner of 3 and 4 holes on the 8 mm toy grid", {"kind": "corner", "grid": "toy", "holes": 3, "holes_b": 4}),
    ("block-bent", "block", "A bent beam, its second arm turned 53.13 degrees for a 3-4-5 triangle", {"kind": "bent", "holes": 4, "holes_b": 5, "angle": 53.13}),
    ("block-plate", "block", "A plate of 5 by 3 holes", {"kind": "plate", "holes": 5, "holes_b": 3}),
    ("block-cube", "block", "A cube connector, a hole along each axis", {"kind": "cube"}),
    ("block-snap-pin", "block", "A snap pin through three beams, printed lying on its flat", {"kind": "pin", "pin": "snap", "span": 3}),
    ("block-snap-pin-scale-8", "block", "A snap pin through two beams in a 1/8 design: as long as two 8.8 mm beams, 8.75 raised to whole layers as they print, and its beads",
     {"kind": "pin", "pin": "snap", "span": 2}, "scale-8.sc", {"pin": {"kind": "snap", "diameter_mm": 5.65, "length_mm": 20.0, "hole_mm": 6.2, "fit": "sliding: it turns"}}),
    ("block-axle-pin", "block", "An axle-pin, half a friction pin and half a hex axle", {"kind": "pin", "pin": "axle_pin", "section": "hex"}),
    ("block-cross-axle", "block", "A cross axle 4 pitches long", {"kind": "axle", "holes": 4}),
    ("block-spacer-toy", "block", "A spacer on the toy grid", {"kind": "spacer", "grid": "toy"}),
    ("block-bought-pin", "block", "A bought pin: the steel rod that slides in the holes, as a reference", {"kind": "pin", "made": "bought"}),
    ("block-scale-8", "block", "From the scale in a 1/8 design: holes 12.5 mm apart", {}, "scale-8.sc"),
    ("block-refused", "block", "A tee whose bar has an even number of holes is refused", {"kind": "tee", "holes": 4}, None, None, "invalid_input"),
    ("block-snap-pin-one-beam-refused", "block", "A snap pin through one 7 mm beam is refused: its two slotted ends would meet and cut it in two", {"kind": "pin", "pin": "snap", "span": 1}, None, None, "invalid_input"),
    ("block-plate-bed-refused", "block", "A plate 5 holes wide and 31 rows deep, 309 mm, is refused: more than the bed takes", {"kind": "plate", "holes": 5, "holes_b": 31}, None, None, "invalid_input"),
    ("bracket", "bracket", "Defaults: an angle bracket of two legs of 3 grid holes, a fillet inside and 45-degree gussets", {}, None, None, None, True),
    ("bracket-screws-wide", "bracket", "An angle bracket two holes wide for M3 screws, 4.6 mm thick", {"fixing": "screw", "across": 2}),
    ("bracket-tower", "bracket", "A shock tower 50 mm tall, three rows of M3 pilots for the shocks' eyes, and two 13.2 mm standoffs that hold the 32 mm shock of 1/10 a millimetre clear of its plate",
     {"kind": "tower"}, None, {"tower_mm": {"width": 39.2, "height": 50.0, "shock_holes": 9, "shock_pilot": 2.821114, "foot": 14.7,
                                            "standoff": {"length": 13.2, "outside": 6.8, "bore": 3.6, "shock_axis_from_plate": 17.075, "clears_shock": 32.0}},
                               "hardware": ["M3 × 30 screws, one through each shock's eye, a washer and its printed standoff into a pilot"]}),
    ("bracket-tower-wide-shocks", "bracket", "A shock tower on the toy grid for shocks 40 mm across: its standoffs 17.2 mm long", {"kind": "tower", "grid": "toy", "shock_diameter": 40},
     None, {"tower_mm": {"width": 33.2, "height": 50.0, "shock_holes": 9, "shock_pilot": 2.821114, "foot": 13.7,
                         "standoff": {"length": 17.2, "outside": 6.8, "bore": 3.6, "shock_axis_from_plate": 21.075, "clears_shock": 40.0}}}),
    ("bracket-channel", "bracket", "A U channel holding a grid beam on edge", {"kind": "channel"}),
    ("bracket-channel-toy", "bracket", "A U channel on the toy grid: its walls 7.45 mm tall for their holes' edge, the holes 3.6 mm up, where a 7.2 mm beam's are", {"kind": "channel", "grid": "toy"}),
    ("bracket-gusset-toy", "bracket", "A gusset plate on the toy grid", {"kind": "gusset", "grid": "toy"}),
    ("bracket-clamp", "bracket", "A tube clamp for an 8 mm tube, split, an M3 screw and nut across", {"kind": "clamp"}),
    ("bracket-post", "bracket", "A 6 mm body post, 60 mm tall, holes for its clips", {"kind": "post"}),
    ("bracket-servo", "bracket", "A standard servo's mount, and the servo on it as a reference", {"kind": "servo"}),
    ("bracket-servo-micro", "bracket", "A micro servo's mount on pilot holes", {"kind": "servo", "servo": "micro", "fixing": "pilot"}),
    ("bracket-steering", "bracket", "The steering's bellcrank post", {"kind": "steering"}),
    ("bracket-bumper", "bracket", "A TPU bumper 5 pitches long", {"kind": "bumper", "holes": 5}),
    ("bracket-scale-8", "bracket", "From the scale in a 1/8 design", {}, "scale-8.sc"),
    ("bracket-refused", "bracket", "A gusset plate with a leg of one hole is refused", {"kind": "gusset", "holes": 1}, None, None, "invalid_input"),
    ("bracket-post-thick-refused", "bracket", "A body post 16 mm across is refused: it would stand over its base's holes 10 mm either side", {"kind": "post", "post_diameter": 16}, None, None, "invalid_input"),
    ("bracket-channel-narrow-refused", "bracket", "A U channel 3 mm inside is refused: its walls would stand over its base's 5 mm holes", {"kind": "channel", "inside": 3}, None, None, "invalid_input"),
]

# Edit part. The designs edits start from, saved after a run: an arm swung 12 degrees on its pin, a
# shock pushed 10 mm in (its coils follow the end through their couplings), the bellcrank steering
# and the rack steering with their servo savers turned 10 degrees (the loop and the rack follow), a
# beam the user turned a quarter and lifted 100 mm, a link, a knuckle steered 15 degrees and a
# bracket. Each edit gives `op`, the record's key, and the inputs it changes; the joints it makes
# again are named as a new run of its inputs names them.
T = [0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 100]  # a quarter turn about Z, then 100 up
EDITS = {
    # case: (entry, the run recorded, the edit's inputs, what is moved or driven before it is saved)
    "arm-edit-swung": ("arm", {}, {"length": 80}, cmd("joint.drive", joint="Lower arm 70 axis", value=12)),
    "shock-edit-pushed": ("shock", {}, {"stroke": 25}, cmd("joint.drive", joint="Shock end 95 slide", value=10)),
    "shock-pipe-edit": ("shock", {"damper": "oil", "shaft": "steel", "body": "pipe", "coils": 4}, {"damper": "oil", "shaft": "steel", "body": "pipe", "coils": 4, "stroke": 20},
                        cmd("joint.drive", joint="Shock end 95 slide", value=10)),
    "steering-edit-turned": ("steering", {}, {"ackermann": 80}, cmd("joint.drive", joint="Servo saver 25T axis", value=10)),
    "steering-rack-edit-turned": ("steering", {"mechanism": "rack"}, {"kingpins": 220}, cmd("joint.drive", joint="Servo saver pinion 25T axis", value=10)),
    "block-edit-moved": ("block", {}, {"holes": 11}, cmd("occurrence.move", occurrence=2, to_matrix=T)),
    "balljoint-edit-link": ("balljoint", {"kind": "link"}, {"kind": "link", "length": 60}, None),
    "knuckle-edit-steered": ("knuckle", {}, {"caster": 6}, cmd("joint.drive", joint="Knuckle left axis", value=15)),
    "bracket-edit": ("bracket", {}, {"holes": 4}, None),
}
WHAT = {
    "arm-edit-swung": "The recorded A-arm, swung 12 degrees on its pin, made 80 mm long: changed in place, joined again, swung as far",
    "shock-edit-pushed": "The recorded shock, its end pushed 10 mm in, given a 25 mm stroke: changed in place, its end on its slider and the coils linked to it again, pushed in as far",
    "shock-pipe-edit": "The recorded pipe shock (4 coils on its spring), its end pushed 10 mm in, given a 20 mm stroke: changed in place, its pipe cut longer and its parts where a new run puts them, pushed in as far",
    "steering-edit-turned": "The recorded bellcrank steering, its servo saver turned 10 degrees, solved for 80 % Ackermann: changed in place, the loop from the saver to the knuckles joined again and turned as far",
    "steering-rack-edit-turned": "The recorded rack steering, its pinion turned 10 degrees, its kingpins 220 mm apart: changed in place, the rack coupled to the pinion again and turned as far",
    "block-edit-moved": "The recorded beam, which the user turned a quarter and lifted 100 mm, made 11 holes long: changed in place where the user put it",
    "balljoint-edit-link": "The recorded printed link made 60 mm ball to ball: its studs joined in its cups again",
    "knuckle-edit-steered": "The recorded knuckle, steered 15 degrees, given 6 degrees of caster: changed, joined on its leaning axis again, steered as far",
    "bracket-edit": "The recorded angle bracket given legs of 4 holes",
}
for name, (entry, made, change, after) in EDITS.items():
    designs[f"recorded-{name}.sc"] = [chassis.entry(entry, made)] + ([after] if after else [])
wanted = [n for n in EDITS if not sys.argv[1:] or n in sys.argv[1:]]
# The joints an edit makes again: as a new run of the edited inputs makes them.
JOINTS = {n: chassis.measure(EDITS[n][0], {**EDITS[n][1], **EDITS[n][2]})["reply"].get("joints") for n in wanted}
for name, (entry, made, change, after) in EDITS.items():
    expect = {"edited": "in place", "record": "1"}
    if JOINTS.get(name):
        expect["joints"] = JOINTS[name]
    cases.append((name, entry, WHAT[name], {**change, "op": "1"}, f"recorded-{name}.sc", expect, None, True))
# The same edit of the arm as recorded on main before its mount's ears were flared (kept as it was
# saved, not made again): its steps are not the ones a run makes now, so the edit rebuilds the
# arm, its mount with flares and pads.
if not sys.argv[1:] or "arm-edit-swung-main" in sys.argv[1:]:
    joints = chassis.measure("arm", {"length": 80})["reply"].get("joints")
    cases.append(("arm-edit-swung-main", "arm", "The A-arm recorded before its mount's ears were flared, swung 12 degrees on its pin, made 80 mm long: "
                  "rebuilt, its mount with flared ears, joined again, swung as far",
                  {"length": 80, "op": "1"}, "main-arm-edit-swung.sc", {"edited": "rebuilt", "record": "1", "joints": joints}, None, True))
# The other edits, of the designs as recorded on main (kept as they were saved): the shocks, the
# steerings and the knuckle, whose runs now make other steps, are rebuilt.
for name in ["shock-edit-pushed", "shock-pipe-edit", "steering-edit-turned", "steering-rack-edit-turned", "knuckle-edit-steered"]:
    if not sys.argv[1:] or f"{name}-main" in sys.argv[1:]:
        entry, made, change, _ = EDITS[name]
        joints = chassis.measure(entry, {**made, **change})["reply"].get("joints")
        expect = {"edited": "rebuilt", "record": "1"}
        if joints:
            expect["joints"] = joints
        what = WHAT[name].replace("The recorded", "As recorded on main, the", 1).replace("changed in place", "rebuilt").replace("changed,", "rebuilt,")
        cases.append((f"{name}-main", entry, what, {**change, "op": "1"}, f"main-{name}.sc", expect, None, True))
cases.append(("edit-part", "edit", "Edit part finds the record of the knuckle the steering made and asks for the steering's form; outside the app SolidCraft answers that the form needs it",
              {"part": [{"type": "body", "name": "Knuckle right"}]}, "recorded-steering-edit-turned.sc", None, "interactive_required"))

chassis.write(designs, cases, only=sys.argv[1:], faces=printed)
