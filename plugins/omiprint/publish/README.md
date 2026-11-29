# OmiPrint: a SolidCraft plugin

3D-printing tools for SolidCraft. OmiPrint sets the printer profile every Omi plugin reads, makes
the test pieces that tune it, and puts screw holes, insert pockets and nut traps on any face of any
body, drawn so that they print without support. Its commands sit behind one button, **Print**, in
the Plugins group on the Model tab, and in the Plugins menu:

| Entry | What it does |
|---|---|
| `printer` | **Printer profile**: saves the printer profile into the design, or makes the calibration test pieces that tune it |
| `fastener` | **Fastener holes**: clearance holes, counterbores, countersinks, heat-set insert pockets, nut traps, self-tapping pilots, printed threads and slots, on faces you pick, singly or in grids and circles |

![A plate with every kind of fastener hole OmiPrint makes](images/omiprint-landscape.png)

Everything OmiPrint makes is ordinary SolidCraft modelling: holes (`solid.hole`), sketches and
extrudes, revolves and patterns, named after the hole ("M3 counterbore", "M3 counterbore bevel").
A run is a single undo step. The plugin needs no file, network or settings access.

The pictures here are SolidCraft's own renders of what OmiPrint made.

## Install

**Requires SolidCraft 0.51.0 or later.** OmiPrint's version follows the SolidCraft release it
targets: 0.51.0 is built for SolidCraft 0.51 and tested on 0.51.2.

Download `omiprint-0.51.0.zip` from the
[latest release](https://github.com/omigamedev/omiprint/releases/latest). In SolidCraft
(desktop), open **Preferences > Plugins > Install plugin…** and pick it. The review lists the
SolidCraft commands it may use (sketches, solids, holes, patterns, components, the design's
parameters, faces and print faces); it asks for no file or network access, and its fuel and memory
requests fit SolidCraft's default limits. OmiPrint's plugin id is `omiprint`, so its commands are
`omiprint.printer` and `omiprint.fastener`.

**Updates.** SolidCraft looks for newer versions itself, at each start and once a day, among the
releases of [omigamedev/omiprint](https://github.com/omigamedev/omiprint). A newer one shows
**Update to …** on the plugin's card in **Preferences > Plugins**.

## The printer profile

Every Omi plugin sizes its holes, fits, walls and bridges for the printer you print on. They read
it from the design: the profile is a set of design parameters, `print_nozzle`, `print_layer`,
`print_hole_comp` and the others, beside the model scale, `omi_scale`. You see them and can change
them in SolidCraft's Parameters list, and they are saved with the design. A design without them
takes the defaults: a **Bambu Lab P2S with its 0.4 mm nozzle**.

**Printer profile**, in **Save the profile** mode, writes them. Its form opens filled with the
design's profile (the defaults when it has none), so you change only what differs, and Apply writes
it back: the parameters the design lacks are added, the others changed in one step. A parameter
whose value is unusable, such as a layer thicker than the nozzle allows or a word where a number
should be, is shown at its default with a note under the field, and saving repairs it. The reply
lists what it repaired.

| Field | P2S default | What it does |
|---|---|---|
| Nozzle | 0.4 mm | The nozzle's diameter |
| Layer height | 0.2 mm | At most 0.8 × the nozzle. Thin floors and bridge layers are drawn in whole layers |
| Line width | 0 (follows the nozzle: 0.42) | 0.8 to 2 × the nozzle. Walls are drawn at least two lines thick, features one line |
| Build volume | 256 × 256 × 256 mm | |
| Margin | 3 mm | Kept clear at each side: a part must fit the bed less twice this, 250 × 250 |
| Hole compensation | 0.2 mm | Added to every hole's diameter: printed holes come out small. 0 when your slicer compensates |
| Press, snug, sliding and loose fits | −0.05, +0.15, +0.35, +0.55 mm | Added to a hole's diameter, after the compensation, for a part pressed in, a part that goes in by hand without play, one that slides or turns, and clearance only |
| Overhang limit | 0 (worked out: 46.4°) | The steepest overhang that prints without support, from vertical |
| Longest bridge | 5 mm | The longest flat span across air |
| Elephant's foot | 0.2 mm | How far the first layers spread. Bed edges get a chamfer twice this, holes opening on the bed one and a half times it |
| Print-in-place gap | 0.3 mm | Between parts printed together that must move, side by side |
| Gap above | 0 (two layers: 0.4) | The same, one above the other |
| Material | PETG | Sizes the pilots for self-tapping screws and the iron's temperature for inserts |
| Model scale | 1 : 10 | The scale of the models the Omi parts are for; fits, gaps, walls and bridges never scale |

Run from a script, the command takes the same inputs, and an input you leave out keeps the design's
value: `{"hole_comp": 0.15}` changes the compensation and nothing else.

### Values worked out from the nozzle and the layer

Three values follow others unless you set them: the line width is 1.05 × the nozzle, the overhang
limit arctan(0.5 × line ÷ layer), kept between 35° and 75° (each layer rests on half the line under
it), and the gap above two layers. Leave them at 0 in the form and they are written as rules
(`1.05 * print_nozzle`), so they go on following the nozzle and the layer when you change those in
the Parameters list. Set one and it is written as a number. The note under each field says what the
rule gives with the numbers the form holds.

### Holes and fits

A hole drawn at its nominal size prints 0.1 to 0.3 mm small, so every hole an Omi plugin draws
for printing gets the hole compensation on its diameter. The fit classes go on top of that: a
press fit for a bearing or a steel pin, snug for a hex pocket, sliding for a shaft that turns,
loose for clearance. Set the compensation to 0 if your slicer already compensates (Bambu Studio and
Orca call it X-Y hole compensation): never both.

### Test pieces

In **Make test pieces** mode the command lays out calibration pieces on the bed, drawn with the
design's profile, each a component whose name carries its values, every body marked to print on its
bottom face. Print them in the material you print your parts in, read off what printed well, and
save it in the profile.

![The test pieces on the bed](images/test-pieces.png)

| Piece | What it measures | What to do |
|---|---|---|
| **Hole ladder** 2–10 mm | The hole compensation | Holes of 2, 2.5, 3, 4, 5, 6, 8 and 10 mm, each drawn its size plus the compensation. A drill bit or pin of each size should slide in: tight, raise the compensation; loose, lower it |
| **Press-fit ladder** | The press fit | Seven holes for one pin (5 mm by default), from 0.15 mm tight to 0.15 mm loose in steps of 0.05, each with a 0.5 mm lead-in. The tightest the pin still goes into by hand and holds is your press fit |
| **Overhang fan** 35–75° | The overhang limit | Wedges whose undersides lean 35° to 75° from vertical in steps of 5°. The steepest that prints clean is your limit |
| **Bridge ladder** 5–20 mm | The longest bridge | Flat bridges of 5 to 20 mm in steps of 2.5 between pillars. The longest that does not sag is your longest bridge |
| **Gap card** 0.15–0.5 mm | The print-in-place gap | Seven coins printed in place in a card, each held by a 45° rim, with gaps of 0.15 to 0.5 mm square to the rim. The smallest whose coin turns free is your gap |

The fan and the ladder are meant to sag past what your printer does: that is what they show.
Nothing in them needs support to print.

## Print check

**Print check** tells you whether a body prints without support, the way it stands on the bed,
and if not, what would not print, where, by how much, and what would fix it. It works on any body:
a part an Omi plugin made, or your own. Pick the bodies to check, or none to check every visible
body, and Apply. It changes nothing, unless you ask it to mark the print face the best way up, or to
mark the problems.

![A bracket with its problems marked, and the same bracket fixed](images/print-check.png)

The report is the run's reply, and one line for each body in SolidCraft's **Messages** panel: the
body prints without support, prints with warnings, or needs support, with each problem in turn.
Each problem gives:

- **what** it is: "a face leans 62° from vertical, past the 46.4° limit";
- **where**: a point on it, and the box round it;
- **its value against the limit**, and its **area** in mm²;
- **its fixes**, best first: turning the part (with how much better it prints so), chamfering an
  edge at 45°, making a hole a teardrop, adding bridge layers, splitting the part at a height.

Turn on **Mark the problems** and each error gets a red sphere and each warning a yellow one, in a
component of their own, **Print check marks**: the form's preview shows them as you change the
fields, and Apply keeps them until you delete the component.

### Which way up

| Way up | How each body stands |
|---|---|
| **As marked** | On its print face, as an STL or 3MF export lays it: the face you marked with **Mark the print face**, or the one an Omi command marked. A body with no print face lies as it is, +Z up |
| **As it lies, +Z up** | As it lies in the design, on its lowest point |
| **Find the best** | The best of the ways it could stand: down on each of its ten largest flat faces, and along its main axes and the world's. **Mark the best as the print face** marks it, so an export lays the body so |

The search re-implements the idea of Tweaker-3 (Christoph Schranz's published auto-rotation for
FDM printing), not its code: each way up is scored by the area facing down past the limit, weighted
by how far past it leans, over the area on the bed and its outline, so that a broad base pays for a
little overhang. **Keep long parts lying down** adds what Tweaker-3 lacks: a long part stood on end
breaks between its layers, so the search counts that against it and an arm or a beam stays lying
down. The reply ranks the three best ways, each as a turn ("turn 90° about X") with its score; a
body that needs support as it stands is given them too.

### What the check looks for

Angles are measured **from vertical**, as the printer profile's overhang limit is: a wall leans 0°,
a ceiling 90°. Cura's support overhang angle is the same number; PrusaSlicer's, OrcaSlicer's and
Bambu Studio's support threshold is measured from horizontal, 90° less it. The reply gives both.
The limits come from the printer profile, and the form can override each one.

| Problem | When | Severity |
|---|---|---|
| **Overhang** | A face leans further from vertical than the overhang limit (46.4° for a 0.4 mm nozzle on 0.2 mm layers), off the bed | error |
| **Bridge** | A flat ceiling held on two opposite sides spans more than the longest bridge (5 mm) | warning up to twice the limit, error past it |
| **Shelf** | A flat ceiling held on one side only: it starts in the air | error |
| **Island** | A flat ceiling held by nothing: it starts in mid-air | error |
| **Hole hanging over a void** | A hole goes on up over a pocket that opens downwards, with no bridge layers | error |
| **Hole lying down** | A round hole over 3 mm whose axis lies further from vertical than the limit, not a teardrop | warning up to the bridge limit across, error past it |
| **Downward fillet**, **boss lying down** | A rounded edge, or a round boss, whose underside faces down past the limit | warning when it overhangs for two layers or less, error past that |
| **Thin wall**, **thin floor** | A wall thinner than two lines (one line: error), a floor or roof thinner than two layers (one layer: error) | warning or error |
| **Gap** | Faces closer than the print-in-place gap side by side (0.3 mm), or two layers one over the other: they fuse | error |
| **Mid-air** | The slice pass: material that starts in mid-air though no face leans too far, such as a cone's point or a ridge facing down | error |
| **Below the bed** | Part of the body reaches below the face it stands on | error |

How it looks:

- **The face pass** reads the body's mesh, as SolidCraft tessellates it, and flags every triangle
  that faces down past the limit, off the bed. Flagged triangles that touch are one region.
- **Each region is classified.** A flat one is a bridge if chords across it end on edges held from
  below at both ends in some direction, and its span is the longest chord in the best direction.
  The body's cylinders (`model.faces`) tell holes from bosses, and a point on the top of each hole's
  circle tells a round hole from a teardrop. A curved region on a face SolidCraft names `blend` is a
  fillet.
- **Walls and gaps**: rays cast into the body from its surface find walls and floors thinner than
  their limit, and rays cast out of it find faces that come back closer than the gap. With **Gaps
  between the bodies**, it does the same between bodies printed together, in place.
- **The slice pass** slices the body at layer steps, each slice drawn on a grid of cells: material
  with nothing under it in the slice below, within the overhang's reach, and touching nothing that
  has, starts in mid-air.

OmiPrint's own test pieces probe past your limits on purpose: the overhang fan's steep wedges, the
bridge ladder's long bridges and the gap card's narrow gaps are reported as what they measure, not
as problems, so the pieces pass.

## Fastener holes

**Fastener holes** puts screw holes on any face of any body: a part an Omi plugin made, or your
own. Pick the face where each hole goes, choose what it is for, and Apply. Each hole's size comes
from the hardware's standard and the printer profile's hole compensation, and each is drawn for the
way the body prints, so that it prints without support.

### Picking faces and patterns

Click where each hole goes: it is drilled square to the face at the point you click. Up to eight
picks make up to eight holes in one run, on one body or several, and each can be the middle of a
pattern:

- **One hole at each pick**.
- **Grid**: columns and rows centred on the pick, along X and Y on a level face, level and up on a
  wall.
- **Circle**: holes evenly round a circle centred on the pick; the first hole's angle is measured
  from X on a level face (counter-clockwise from above), from level on a wall.

A pattern is SolidCraft's own (`solid.pattern.rectangular`, `solid.pattern.circular`), so you can
change its count and spacing afterwards in the timeline. Before anything is cut, every hole of a
pattern is checked to land on the picked face; a pattern that runs off it is refused.

A body in a component is drilled in its component, so the holes move with it and its other
placements get them too. The run says which way it took to be up for each body. (From a plugin,
SolidCraft 0.51.2's `solid.hole` can't drill a body whose component is placed away from the design's
origin: there OmiPrint turns those holes from sketches instead, which come out the same, and
refuses a printed thread.)

### Hole types

| Type | What is drawn (M3, the profile's defaults) | Made with |
|---|---|---|
| **Clearance hole** | ISO 273 close, normal or loose (3.2, 3.4, 3.6) + the compensation: Ø3.6 | `solid.hole` |
| **Counterbore** | For a socket (ISO 4762), button (ISO 7380) or pan head (the larger of ISO 7045 and DIN 7985): the head + 1 mm across and its height + 0.5 deep (6.7 × 3.5 for a socket head), the head's depth below the face yours to set | `solid.hole` |
| **Countersink** | For ISO 10642 or ISO 7046-1 heads: 90°, the head's theoretical diameter + 0.3 (Ø6.8), so the head sits about 0.15 below the face | `solid.hole` |
| **Heat-set insert** | The maker's hole + the compensation, a millimetre deeper than the insert (Ø4.2 × 6.7 for M3 × 5.7) | `solid.hole` |
| **Nut trap** | A hexagonal or square pocket 0.2 mm wider than the nut across its flats and 0.3 deeper, in whole layers (5.9 × 2.8), and the screw's clearance hole; pressed in from the face, or slid in from the side through a slot | `solid.hole`, sketches and extrudes |
| **Self-tapping pilot** | For a thread-forming screw (EJOT PT, DELTA PT 2.2 to 5.0): the material's factor × d + the compensation (PT 3.0 in PETG: Ø2.45), 2 d + 0.5 d deep, with a relief 1.05 d across at its mouth; or for a metric machine screw driven straight in, sized by how much of its thread it cuts (M3 at 0.7: Ø2.82) | `solid.hole` |
| **Printed thread** | M6 to M12, modelled in the wall, its core the tap drill + the compensation, a 45° start chamfer | `solid.hole` |
| **Slot** | A clearance hole stretched along X, Y or Z laid onto the face, for a screw to slide in | a sketch and an extrude |

**Depth** is through the part by default. A blind depth stops the hole short; one that reaches the
far side goes through, and the reply says so. Insert pockets and pilots go as deep as they need
unless you give a depth.

**Entry bevel** (0.4 mm by default) is a 45° chamfer round the hole's mouth that leads the screw in.
**Chamfer on the bed** (0.3 mm) is the chamfer where a hole opens on the bed or comes out on it, so
the first layers' spread does not close it.

### Heat-set inserts

The inserts are CNC Kitchen's and Ruthex's: M2 × 3, M2.5 × 4, M3 × 5.7, M3 × 3, M3 × 5 × 4 (Voron),
M4 × 8.1, M4 × 4, M5 × 9.5, M5 × 5.8 and M6 × 12.7, or one of your own from its datasheet. The
pocket is the hole the maker gives plus the compensation, as CNC Kitchen found best (4.2 mm for
M3), and one millimetre deeper than the insert; no chamfer, as CNC Kitchen advises, except where
the pocket opens on the bed. The reply gives the iron's temperature for the profile's material (PLA
225–240 °C, PETG 245 °C, ABS 265 °C) and the wall to leave round the insert. An M3 insert holds
3–4 N·m: the screw's head shears before it lets go. Inserts don't hold in TPU: use a nut trap.
Upright, opening upwards, is the best way to print one.

### Nut traps

Hex nuts (ISO 4032), thin hex nuts (ISO 4035), nylon-insert lock nuts (DIN 985), thin square nuts
(DIN 562) and square nuts (DIN 557, M5 and M6). A nut **from the face** is pressed into a pocket on
the picked face. A nut **slid in from the side** goes into a slot 0.3 mm wider than the nut, plus the
compensation (6.0 for M3), running from the screw to the side of the part, the nearest side or the one you choose, as deep
below the face as you set. Its flats lie along the slot; its far end is the hexagon's own point, so
the nut centres on the screw.

### Self-tapping screws

A thread-forming screw's pilot follows EJOT's design table for its material: 0.80 d for PLA and
ABS, 0.78 d for ASA, 0.75 d for PETG and nylon, 0.80 d for filled nylon. A machine screw driven
straight into a print takes a hole of d − e × 1.0825 P, where e is how much of its thread depth it
cuts (0.7 by default). An M3 screw driven into PLA holds about 1 N·m, so a joint taken apart often
wants a nut or an insert. The profile's material must be one EJOT's table covers: the command says
so when it is not.

### Printed threads

M6 and up, with the axis upright only: a 0.4 mm nozzle can't print a finer thread, and a thread
lying down prints oval. Print it at 0.12–0.16 mm layers with 3–4 walls. A metric thread's 60°
flanks overhang 60° from vertical; they print because they are small. For a pair printed on both
sides, a buttress or 90° thread prints better.

### Printing without supports

Each hole is drawn for the way its body prints: with Z up, or lying on the face it is marked to
print on (`body.print_face`). OmiPrint looks at the picked face and the overhang limit:

- **A face that looks up**: the hole goes down into the part, and every floor in it faces up.
  Nothing more is needed.
- **A face that looks down**, such as the bottom on the bed: a pocket's top is a ceiling. Its top is
  moved up to a whole layer, and the screw hole goes on over it through bridge layers, NopSCADlib's
  hanging hole: two bridges that close the pocket to a slot as wide as the hole, a layer of bridges
  across them that close it to a square, then an octagon and a 16-gon, the bridges at ±45° to follow
  the infill. Over a counterbore, `solid.hole`'s own two bridge layers, a slot and a square, do the
  same. You can choose one solid layer to drill out after printing instead, or none. A blind end
  facing the bed ends in a 90° cone, not a flat roof, and holes opening on the bed get the bed
  chamfer.
- **A wall** (a face whose hole lies more than the overhang limit from vertical): round holes become
  teardrops, their tops rising at 45° (pointed under 5 mm, truncated from 5 mm), a slot becomes a
  slot of teardrops, a hexagonal nut pocket gets a flat on top, and a square one stands on a corner.

![Pockets that open on the bed, carried on bridge layers](images/fastener-holes-from-below.png)

A countersink that opens downwards prints at 90° (45° flanks); with an overhang limit under 45° it
is cut narrower, and the reply warns. A side slot's ceiling is a bridge as wide as the slot: 6 mm
for M3 (5.8 before the hole compensation), over the 5 mm guideline, so the reply warns, but it
prints with full cooling.

Holes that can't print or don't fit are refused before anything changes, with the field to change:
a printed thread lying in a wall, a blind hole from a face that leans and looks down, an insert
longer than the part is thick, a pattern that runs off the face.

### What the reply tells you

Besides the sizes as drawn, the reply lists the **hardware to buy** ("4 × M3 socket head screw
(ISO 4762)", "2 × heat-set insert M3 × 5.7"), for inserts the **iron's temperature**, the
**torque** the joint holds as far as it was measured, notes on printing, and warnings. Each pick
says the face it found, which way the face looks when printed, how far the hole's axis leans, and
how thick the part is there.

## Building from source

OmiPrint's code is in [omicore](https://github.com/omigamedev/omicore), the library every Omi plugin
is built from. This repository holds it in `core/`, pinned to the commit each release is built from.

```bash
git clone --recursive https://github.com/omigamedev/omiprint
cd omiprint
./build.sh          # builds omiprint-<version>.zip from core/
```

Changes to the plugin are made, and issues opened, in omicore.

## License

[MIT](LICENSE).
