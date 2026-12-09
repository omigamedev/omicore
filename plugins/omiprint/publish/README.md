# OmiPrint: a SolidCraft plugin

3D-printing tools for SolidCraft. OmiPrint sets the printer profile every Omi plugin reads, makes
the test pieces that tune it, checks whether a body prints without support, puts screw holes,
insert pockets and nut traps on any face of any body, drawn so that they print without support, and
splits a part too big for the bed into pieces that fit, joined again. Its commands sit behind one
button, **Print**, in the Plugins group on the Model tab, and in the Plugins menu:

| Entry | What it does |
|---|---|
| `printer` | **Printer profile**: saves the printer profile into the design, or makes the calibration test pieces that tune it |
| `print-check` | **Print check**: whether each body prints without support as it stands, what would not and where, and the fixes; it can find the best way up and mark it as the print face |
| `fastener` | **Fastener holes**: clearance holes, counterbores, countersinks, heat-set insert pockets, nut traps, self-tapping pilots, printed threads and slots, on faces you pick, singly or in grids and circles |
| `split` | **Split**: a part cut to fit the bed, along planes you place or in a grid, joined by dowels, pins, keys, a dovetail, jigsaw edges, a screwed lap, magnets or glue; each piece a component that stands on its cut face to print |
| `edit` | **Edit part**: opens the form that made test pieces, fastener holes or split pieces you pick, filled in, and changes them where they are ([Editing a part](#editing-a-part)) |

![A plate with every kind of fastener hole, a bracket before and after the print check, a plate split with a jigsaw edge, and the test pieces, made by OmiPrint](images/omiprint-landscape.png)

Everything OmiPrint makes is ordinary SolidCraft modelling: holes (`solid.hole`), sketches and
extrudes, revolves and patterns, splits and combines, named after what they make ("M3
counterbore", "Beam cut 1"). A run is a single undo step. The plugin needs no file, network or
settings access.

The pictures here are SolidCraft's own renders of what OmiPrint made.

## Install

**Requires SolidCraft 0.51.0 or later.** OmiPrint's version follows the SolidCraft release it
targets: 0.51.0 is built for SolidCraft 0.51 and tested on 0.51.2.

Download `omiprint-0.51.0.zip` from the
[latest release](https://github.com/omigamedev/omiprint/releases/latest). In SolidCraft
(desktop), open **Preferences > Plugins > Install plugin…** and pick it. The review lists the
SolidCraft commands it may use (sketches, solids, holes, patterns, splits, components, the design's
parameters, meshes, faces and print faces); it asks for no file or network access, and its fuel and
memory requests fit SolidCraft's default limits. OmiPrint's plugin id is `omiprint`, so its
commands are `omiprint.printer`, `omiprint.print-check`, `omiprint.fastener` and `omiprint.split`.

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
| Elephant's foot | 0.2 mm | How far the first layers spread. Bed edges get a chamfer twice this, 0.3 to 0.6 mm, and holes opening on the bed one and a half times it, 0.3 to 0.5 |
| Print-in-place gap | 0 (follows the nozzle: 0.3) | Between parts printed together that must move, side by side |
| Gap above | 0 (two layers: 0.4) | The same, one above the other |
| Material | PETG | Sizes the pilots for self-tapping screws and the iron's temperature for inserts |
| Model scale | 1 : 10 | The scale of the models the Omi parts are for; fits, gaps, walls and bridges never scale |

Run from a script, the command takes the same inputs, and an input you leave out keeps the design's
value: `{"hole_comp": 0.15}` changes the compensation and nothing else.

### Values worked out from the nozzle and the layer

Four values follow others unless you set them: the line width is 1.05 × the nozzle, the overhang
limit arctan(0.5 × line ÷ layer), kept between 35° and 75° (each layer rests on half the line under
it), the print-in-place gap 0.75 × the nozzle and at least 0.3 mm, and the gap above two layers.
Leave them at 0 in the form and they are written as rules (`1.05 * print_nozzle`), so they go on
following the nozzle and the layer when you change those in the Parameters list. Set one and it is
written as a number. The note under each field says what the rule gives with the numbers the form
holds.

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
| **Support-free sampler** M3 (off by default) | That the shapes drawn to print without support do | A block 92 × 16 × 12 mm with each of them, for M3 hardware: a pointed teardrop (an M3 clearance hole), a truncated one (an M5's) and an M3 nut's hexagon lying along Y; a counterbore, a nut pocket and an insert pocket opening on the bed, their ceilings on the layer grid and the screw hole hung over each on four bridge layers; a blind hole ended by a 90° cone; 45° chamfers on the bed. Print it once with no support: every shape should come out clean |

The fan and the ladder are meant to sag past what your printer does: that is what they show.
Nothing in them needs support to print.

## Print check

**Print check** tells you whether a body prints without support, the way it stands on the bed,
and if not, what would not print, where, by how much, and what would fix it. It works on any body:
a part an Omi plugin made, or your own. Pick the bodies to check, or none to check every visible
body but reference ones (a bought or machined part an Omi command shows, named "… (reference)",
which the reply lists as skipped; pick one to check it), and Apply. It changes nothing, unless you ask it to mark the print face the best way up, or to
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

SolidCraft names a print face as it marked it, which is not always the name it lists the body's
faces by: a face a later feature split into pieces is named whole, an extrude's end by the end it
closes, and an extrude's side by the sketch line it was swept from. The check finds such a face by
the face its pieces are pieces of, or by its geometry: the end facing against or along the
extrude's sketch, the side whose plane holds its line. A print face cut away since it was marked is
lost: the check says so, and stands the body as it lies, as an export lays it.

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
| **Overhang** | A face leans further from vertical than the overhang limit (46.4° for a 0.4 mm nozzle on 0.2 mm layers), off the bed | error; a warning for a strip reaching no more than two lines out, such as a printed thread's flank, which prints because it is small |
| **Bridge** | A flat ceiling held on two opposite sides spans more than the longest bridge (5 mm); where a ring round it leans far past the limit (within 11° of flat), its reach under the ceiling within a layer counts in the span (a 4.8 mm roof on an 80° ring spans 6.2) | warning up to twice the limit, error past it |
| **Bridge layers over a void** | The first of a hanging hole's bridge layers spans its pocket more than twice the longest bridge | warning |
| **Shelf** | A flat ceiling held on one side only: it starts in the air | error |
| **Island** | A flat ceiling held by nothing: it starts in mid-air | error |
| **Hole hanging over a void** | A hole goes on up over a pocket that opens downwards, with no bridge layers | error |
| **Hole lying down** | A round hole over 3 mm whose axis lies further from vertical than the limit, not a teardrop | warning up to the bridge limit across, error past it |
| **Downward fillet**, **boss lying down** | A rounded edge, or a round boss, whose underside faces down past the limit | warning when it overhangs for two layers or less, error past that |
| **Thin wall**, **thin floor** | A wall thinner than two lines (one line: error), a floor or roof thinner than two layers (one layer: error), between faces that look nearly opposite ways | warning or error |
| **Gap** | Faces closer than the print-in-place gap side by side (0.3 mm), or two layers one over the other: they fuse | error |
| **Mid-air** | The slice pass: material that starts in mid-air though no face leans too far, such as a cone's point or a ridge facing down, level or climbing too little to print (1° or 3°), however the body is turned. What its slice joins to material held below at one end only is held within ten layers (2 mm) of it, as the tip of a printed spring's 11° wire; further out it starts in mid-air. An edge facing down held at either end is a bridge, its span measured along the edge between them and judged as a flat bridge is: nothing within the longest bridge (5 mm), a warning past it up to twice it (a level edge 6 mm between two posts), an error further (12 mm). A flat or nearly flat ceiling is left to the bridge and shelf checks | error; an edge's bridge as **Bridge** |
| **Below the bed** | Part of the body reaches below the face it stands on | error; a warning when no deeper than twice the chord its curved faces were read at, which their mesh alone can put there, and never deeper than half a layer |

**Bridges and the hanging hole.** The longest bridge (5 mm, 10 on a tuned printer) is how far a
flat ceiling may span across air, held at both ends: past it, it wants a roof or ribs. A hole
that goes on up over a pocket or a seat that opens downwards (a counterbore, a nut trap, a wheel
nut's recess, a bearing's seat over its axle's hole) rests instead on bridge layers, omicore's
hanging hole, which Fastener and the Omi plugins draw: the first layer's two bridges span the
pocket from rim to rim, leaving a slot as wide as the hole; the next bridges across the slot, from
the first; then the hole goes on round. That is the plan's way over every such pocket, however
wide, so the check takes a hanging hole's bridge layers as printing without support, and does not
ask for a narrower pocket. The first layer still spans the whole pocket, though, and sags where
it is wider than your printer bridges: past twice the longest bridge, the check warns of it (a
wheel nut's 14 mm recess: 13.5 mm). Print the bridge ladder (Test pieces) and set the longest
bridge your printer makes, and the warning goes where your printer bridges it. A flat ceiling
with no layer bridging over the slot beside it is no bridge layer: past twice the limit it is a
long bridge, an error.

How it looks:

- **The mesh.** SolidCraft hands a plugin a body's mesh of 16384 triangles at most, and refuses a
  request for more, which ends the run. So the check asks only for meshes that fit: each body at a
  two-thousandth of its size (0.02 to 0.5 mm) where that fits, a body of flat faces at once, any
  other first at the finest chord its counts, area, volume and box say holds half that budget (the
  rule every Omi plugin reads meshes by), then finer as each mesh's count says the next fits with
  room to spare. A body
  checked on a coarser mesh than that says so in the reply's warnings, with the chord it was read at
  (`chord_mm`); one too detailed to mesh at all (more than 8192 corners) is not checked, and says
  so. To keep within a run's 256 host calls, a run of many bodies reads each in fewer steps, and the
  Messages panel gets a line for each body and the errors of the worst, 48 lines in all.
- **The face pass** reads the body's mesh, as SolidCraft tessellates it, and flags every triangle
  that faces down past the limit, off the bed. Flagged triangles that touch are one region.
- **Each region is classified.** A flat one is a bridge if chords across it end on edges held from
  below at both ends in some direction (every 15°, and along its own longest edges), and its span
  is the longest chord in the best direction. A free edge that runs straight, or in one gentle
  curve, from a held edge to a held edge is a bridge of its own: the line printed over it is held at
  both ends, so it carries the ceiling beside it, as across the slot of Fastener's bridge layers or
  a nut slot's mouth. One longer than twice the longest bridge does too where the next layer
  bridges across from it, a ceiling one layer up beside it: the edge of a hanging hole's first
  bridge layer (above). A sliver within a line of its held edges, and a hole whose edge is never
  further from them than a bridge layer's square leaves it, are carried too. The body's cylinders
  (`model.faces`) tell holes from bosses, and points on the top of each hole's circle, along its
  length, tell a round hole from a teardrop: a round hole's wall reaches the top somewhere, even where
  another hole crosses it. A curved region on a face SolidCraft names `blend` is a fillet.
- **Facets are read as the surface they cut.** A cone cut into small facets, such as a hole's 45°
  chamfer, has facets either side of its own lean: a region that leans past the limit is read with
  the facets round it on the same smooth surface, each counted once, so a stray facet of a 45°
  chamfer passes a 46.4° limit, while a steep strip, however narrow, is judged by its own lean.
- **Walls and gaps**: rays cast into the body from its surface find walls and floors thinner than
  their limit, and rays cast out of it find faces that come back closer than the gap. They start at
  every triangle's middle and, on the longest triangles, at three more points, up to 12000 a body
  (a run of many bodies shares its fuel out among them). Faces that look within 25° of opposite
  ways count, and so do a wall's sides that close in on each other, as a gear tooth's flanks do,
  where the wall ends in a face of its own short of where they would meet, a tooth's tip land:
  thinner than two lines there, the tooth's tip is thin. Where faces meet at a sharper angle in an
  edge, the part narrows to nothing, which prints layer by layer as it is. So does a knife edge, as
  where an end chamfer grazes a thread's flank: a ray from beside the edge meets the other side at
  no distance (under a hundredth of a millimetre), and finds no wall; a fin that tapers to an edge
  is still thin where it is thicker than that. A wall is thin both ways: a ray from the far side,
  back along its own normal, meets the near side again; one from a face across a corner of the
  body to a face beside it (a thread's flank by its root, to a worm's end face) runs on through the
  body, and finds no wall. A thin spot smaller than a line square is too small to print at all.
  Faces that close in to an inside corner, such as a thread's flank and the chamfer at the worm's
  end, meet there: a ray that meets the other face at no distance, or on a triangle touching its
  own, finds no gap, and a gap no bigger than a speck (0.01 mm²) leaves nothing to fuse. With
  **Gaps between the bodies**, it does the same between bodies printed together, in place.
- **The slice pass** slices the body at layer steps, each slice drawn on a grid of cells: material
  with nothing under it in the slice below, within the overhang's reach, and touching nothing that
  has, starts in mid-air. A slice that repeats the one below is skipped, so a tall part is checked in
  a moment.

Every hole Fastener makes, and every one of OmiPrint's test pieces, passes. The test pieces probe
past your limits on purpose: the overhang fan's steep wedges, the bridge ladder's long bridges and
the gap card's narrow gaps are reported as what they measure, not as problems.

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
pattern is checked to land on the picked face; a pattern that runs off it is refused. Each hole is
measured where it is, on the body's shape: how much part its axis passes through before it first
comes out, however narrow the gap it comes out into, and for a nut slid in from the side, where the
side is. A pattern's holes are copies of its first, so a side slot runs as far as the hole farthest
from the side needs, and a pattern whose holes would be cut differently (one over a pocket, the
rest not) is refused: pick those holes one by one.

A body in a component is drilled in its component, so the holes move with it and its other
placements get them too. The sketches a hole is cut from hide themselves, as SolidCraft hides a
sketch that a later extrude or revolve uses; Fastener hides nothing itself, so your own sketches in
the component stay as they were. The run says which way it took to be up for each body. (From a
plugin, SolidCraft 0.51.2's `solid.hole` can't drill a body whose component is placed away from the
design's origin: there OmiPrint turns those holes from sketches instead, which come out the same,
and refuses a printed thread.)

### Hole types

| Type | What is drawn (M3, the profile's defaults) | Made with |
|---|---|---|
| **Clearance hole** | ISO 273 close, normal or loose (3.2, 3.4, 3.6) + the compensation: Ø3.6 | `solid.hole` |
| **Counterbore** | For a socket (ISO 4762), button (ISO 7380) or pan head (the larger of ISO 7045 and DIN 7985): the head + 1 mm across and its height + 0.5 deep (6.7 × 3.5 for a socket head), the head's depth below the face yours to set | `solid.hole` |
| **Countersink** | For ISO 10642 or ISO 7046-1 heads: 90°, the head's theoretical diameter + 0.3 (Ø6.8), so the head sits about 0.15 below the face | `solid.hole` |
| **Heat-set insert** | The maker's hole + the compensation, a millimetre deeper than the insert (Ø4.2 × 6.7 for M3 × 5.7) | `solid.hole` |
| **Nut trap** | A hexagonal or square pocket 0.2 mm wider than the nut across its flats and 0.3 deeper, in whole layers (5.9 × 2.8), and the screw's clearance hole; pressed in from the face, or slid in from the side through a slot | `solid.hole`, sketches and extrudes |
| **Self-tapping pilot** | For a thread-forming screw (EJOT PT, DELTA PT 2.2 to 5.0): the material's factor × d + the compensation (PT 3.0 in PETG: Ø2.45), 2 d + 0.5 d deep, with a relief 1.05 d across at its mouth; or for a metric machine screw driven straight in, sized by how much of its thread it cuts (M3 at 0.7: Ø2.82) | `solid.hole` |
| **Printed thread** | M6 to M12, modelled in the wall, its core the standard tap drill (SolidCraft takes no wider drill for a modelled thread, so the compensation is not added: run a tap through if the screw binds), a 45° start chamfer | `solid.hole` |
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
  facing the bed ends in a 90° cone, not a flat roof, and the cone and a layer over its tip must
  stay inside the part: an insert's pocket from below needs its depth and its radius more (8.8 mm
  and a layer for M3 × 5.7), a depth you set that leaves less is refused, and a pilot at the
  screw's own depth goes through instead. Holes opening on the bed get the bed chamfer.
- **A wall** (a face whose hole lies more than the overhang limit from vertical): round holes become
  teardrops, their tops rising at 45° (pointed under 5 mm, truncated from 5 mm), a slot becomes a
  slot of teardrops, a hexagonal nut pocket gets a flat on top, and a square one stands on a corner.

![Pockets that open on the bed, carried on bridge layers](images/fastener-holes-from-below.png)

The printer's **support-free sampler** (see [Test pieces](#test-pieces)) holds each of these shapes
in one block: print it once to see that your printer takes them without support. Print check finds
nothing to support in it.

A countersink that opens downwards prints at 90° (45° flanks); with an overhang limit under 45° it
is cut narrower, so its cone reaches deeper, and the reply warns. The part must be thicker than the
cone at the angle it is cut, and a blind hole deeper than the cone and a layer. A side slot's ceiling is a bridge as wide as the slot: 6 mm
for M3 (5.8 before the hole compensation), over the 5 mm guideline, so the reply warns, but it
prints with full cooling.

Holes that can't print or don't fit are refused before anything changes, with the field to change:
a printed thread lying in a wall, a blind hole from a face that leans and looks down, an insert
longer than the part is thick, a blind end from below whose cone would come out on the far side, a
pattern that runs off the face.

### What the reply tells you

Besides the sizes as drawn, the reply lists the **hardware to buy** ("4 × M3 socket head screw
(ISO 4762)", "2 × heat-set insert M3 × 5.7"), for inserts the **iron's temperature**, the
**torque** the joint holds as far as it was measured, notes on printing, and warnings. Each pick
says the face it found, which way the face looks when printed, how far the hole's axis leans, and
how thick the part is there.

## Split

**Split** cuts a part too big for the bed into pieces that fit, joins them across each seam, and
makes each piece a component of its own, marked to print on its cut face. Pick the part (or a face
of it), choose where to cut and what joins the pieces, and Apply. It works on any body.

![A chassis plate cut to fit the bed, its pieces joined by a jigsaw edge](images/split-plate.png)

Before it changes anything, Split plans every cut and every connector, sizes the joint for the
printer profile, and refuses what can't be done, with the field to change: a section with no room
for two connectors, a piece too thin across one of its cuts for the joint (cuts you place 8 mm
apart leave no room for dowels from both), a plate joint on a part that is no plate, a part too
detailed for SolidCraft to hand over its mesh, and a split that would take more commands than one
run may send. SolidCraft ends a run past its 256 host calls, progress reports included, so Split
counts every call the split will take before it sends one (each cut, each connector's hole, each
lap screw's hole and nut trap, each jigsaw tab, each piece's check) and keeps 10 for Edit part. Past
that it names what to change: fewer connectors on each seam, larger lap screws (they stand further
apart), a longer tab pitch, or fewer cuts, columns or rows; a part that needs more pieces than that
is split in two runs, cut in two first along a plane you place. The calls left over go to reading
each piece's mesh finer for its check, up to eight requests each, as **Print check** does.

### Where to cut

| Where to cut | What it does |
|---|---|
| **Fit the bed** | Finds the fewest cuts that make every piece fit the printer profile's bed, its usable volume (250 × 250 × 253 mm on a P2S, the bed less its margins), standing on its cut face. A joint that reaches past the cut (keys, a tongue, jigsaw tabs, a lap) is allowed for: the pieces are planned on a bed short of twice its reach, since a piece between two seams reaches past both. A part that fits already is refused: nothing to split |
| **Along lines you draw** | Up to six cuts: flat faces you pick (their planes), or straight lines of a sketch (the plane through each, along the sketch's normal). Each cuts every piece it crosses |
| **A grid, for plates** | Cuts a plate (up to 25 mm thick) into even tiles square to its face, as few as fit the bed or the columns and rows you set |

**Fit the bed** re-implements the search of Chopper (Luo, Baran, Rusinkiewicz and Matusik,
SIGGRAPH Asia 2012), not its code:

1. **Candidate planes** square to the part's main axes, the world's and about 40 directions
   between, offset every 5 mm; for a plate joint, only planes square to the plate.
2. **Hard rejects:** a piece too thin across the cut for the joint; a face nearly parallel to the
   cut within 1.5 connector diameters of it (a sliver); a cut through a **no-cut zone** you pick
   (a bearing seat, a screw boss, a hinge line); a section with no room for two connectors clear
   of its edges.
3. **A score:** the pieces still needed (each piece's prints, the bed tiled), how much of the bed
   each uses, the connectors' room, the seam's length on faces that show (an underside costs less),
   the part's symmetry (a cut on a symmetry plane, or square to one, keeps it), holes cut through,
   and the overhang each piece is left with standing on its cut face.
4. **A beam search** of width 4, always cutting the largest piece that does not fit.
5. **Connectors placed last**, on the final seams.

### Joints

| Joint | What is made | Sizes (P2S profile, defaults) |
|---|---|---|
| **Printed dowels** (default) | A hole square to the cut in each piece, its end a 90° cone and its mouth chamfered 0.4 mm; separate pins, printed lying on one of two flats, their ends chamfered 0.5 mm, a component placed in their holes | Ø5 (3–12); the hole Ø5 + the snug fit + the hole compensation (5.35); 1.5 Ø into each piece, the hole 0.3 deeper; the pin 2 × 7.5 − 0.4 = 14.6 long |
| **Steel dowels** | The same holes, for bought dowel pins (ISO 8734 or 2338): pressed (the press fit, a 0.5 mm lead-in) or glued (snug) | Ø3, 4, 5 or 6; the shortest standard length that reaches 1.5 Ø into each piece (Ø4: 12, Ø5: 16) |
| **Filament pins** | The same holes, for pieces of 1.75 mm filament, glued: they line the pieces up and hold nothing | the hole 1.75 + snug + compensation (2.1), 4 mm or more into each piece |
| **Keys** | Square keys with 45° sides on one piece's cut face, joined to it, in pockets cut with clearance in the other | 6 mm wide, as tall as leaves a 1 mm top; (compensation + fit) / 2 clearance each side |
| **Sliding dovetail** | A tongue on one piece, wider at its end (1:6 flanks), in a groove in the other, sliding along the way the part prints, so both pieces print with the profile in their layers | 5 mm deep, 10 mm wide at its root; the sliding fit |
| **Jigsaw edge** | Dovetail tabs along the cut of a plate printed flat, alternately into either piece, kept clear of the plate's holes near the cut; each piece prints flat, its tabs' walls upright | a 15 mm pitch (10–30): necks 0.35 × the pitch (more than three lines), ends 0.55 ×, 0.4 × deep |
| **Screwed lap** | The plate halved in thickness over an overlap (three times its thickness at least), the halves screwed through: a clearance hole through both, and a nut trap with bridge layers in the lower half where that half holds the pocket and two layers over it (OmiPrint's fastener holes), else a washer and a nut | M3, M4 or M5; two screws at least, about ten diameters apart, each at least two diameters from the plate's edges and holes (6 mm for M3), of the standard length (ISO 4762) that passes both halves and the nut |
| **Magnets** | A pocket for a disc magnet in each cut face, its end a 90° cone | Ø5 × 2 to Ø12 × 3; the pocket snug, a tenth deeper, in whole layers |
| **Glue** | Nothing: a butt joint, its edges chamfered | |

**Placement:** at least two connectors on each part of each seam, so a round pin can't turn the
pieces about it; about ten diameters apart (or the number you set), spread, not in a line, when
the section allows; each hole's edge at least its diameter, and two perimeters and a millimetre,
from the section's outline, and as far from the next hole; clear of the other cuts (a plane that
cuts several pieces is one cut for this) and of the no-cut zones; and each hole keeps two
perimeters and a millimetre of wall round it all along its depth into each piece, its cone
included, so a piece that narrows away from the cut keeps its holes inside it. A seam without room
for two so placed is refused, however its cuts were made. A lap's screws stand about ten diameters apart, or
closer where the seam is short, never closer than their holes' and nut pockets' walls allow; each
keeps twice its diameter of plate all round it, to the plate's edges and its holes (more where its
nut pocket and a wall of two perimeters and a millimetre need it). A seam too short for two so
placed gets one, or none, and the reply warns: use smaller screws, or cut where the plate is wider.

The reply suggests a **glue** for the profile's material: CA, epoxy or an acetone weld for PLA; CA
or epoxy for PETG (no hobby solvent touches it); an acetone weld or CA for ABS and ASA. Near motors
and speed controllers, use heat-resistant CA or epoxy with keys: plain CA keeps about half its
strength at 80 °C. Seams belong where loads compress or where pins carry the shear, never at a
bending peak or in the middle of a span: a glued butt seam holds about 10 MPa at best.

![A block split in two with printed dowels, its pieces apart](images/split-dowels.png)

### Printing the pieces

Each piece is named by its seams, each seam by a letter: the piece on one side of seam A is
**A1**, on the other **A2**, so a part cut twice is **Part A1**, **Part A2 B1** and **Part B2**.
Each is a component of its own, its body named so; printed pins are a component placed in their
holes.

Each piece stands on its largest cut face that fits the bed, so its connectors' holes print upright
and round. Split checks it standing so, as **Print check** does; when it would need support, it
tries the piece's other cut faces, then the best ways the orientation search finds, and marks the
piece's print face on the first that prints without support. A way that fits the bed, as the piece
is made, keys, tongue or tabs and all, always comes before one that does not: a piece too big for
the bed can't be printed at all, one that needs support can. A plate joined by a jigsaw edge or a
lap prints flat (a lap's upper piece upside down, its step facing up), and a dovetail's pieces
upright. The reply gives each piece's size, way up, check and whether it fits, and lists in
`print_faces` the bodies it marked to print, the pins' too.

The cut faces' edges get a **0.5 × 45° chamfer**: it takes the elephant's foot of a piece standing
on its cut face, and leaves a groove at the seam to fill. An edge along which the cut face is
narrower than three chamfers (a thin wall cut across, a thin rib of a wider part: measured across
the largest circle in the face that touches the edge there) keeps sharp, where chamfers would meet,
and the reply says so; the face's wider parts keep theirs. **Pieces apart** moves the pieces away
from the part's middle, to see the seams. A part in a component placed away from the design's
origin is copied into the design and cut there, the original hidden: from a plugin, SolidCraft
0.51.2's features picked by points fail in such a component. The sketches the joints are cut and
added from hide themselves, as SolidCraft hides a sketch that a later extrude or revolve uses;
Split hides no sketch of yours.

## Editing a part

What OmiPrint makes keeps the inputs it was made with in the design. **Edit part**
(`omiprint.edit`, under **Print**) asks you to pick a body or a face, and opens the form that made
it, filled in: change any input and **Apply**. What Edit changes depends on what was made.

- **Test pieces.** Pick a piece: the printer's form opens on **Make test pieces**. The pieces
  change where they lie on the bed, drawn with the design's profile as it is now, so you can tune
  the profile and then edit the pieces to print them again. A piece you leave out goes; one you
  add is made. Saving the profile makes no part, so there is nothing of it to edit: open
  **Printer profile** again, which opens with the design's values.
- **Fastener holes in your own body.** The body is yours; only the holes are OmiPrint's. So pick a
  face OmiPrint cut, the wall of a hole or its counterbore (picking the body's own face finds
  nothing to edit, and says so). The form opens with the holes' settings and without the faces:
  leave **Faces** empty and the holes stay where they were cut, or pick new places. Apply changes
  the hole features themselves, where they are in your body's history: an M3 hole made M4, a
  deeper pocket, another pattern of the same kind are the same features with new inputs, so a
  feature of yours made afterwards keeps what it uses of them. A hole of another kind (a
  counterbore instead of a clearance hole) takes other steps: OmiPrint's old ones are deleted and
  the new ones cut at the same place in the history, and a later feature that used the old ones
  may need its faces picked again (the reply's `failing` lists any that no longer compute).
  Edit never changes a feature you made, and the holes keep cutting your body if you rename it.
- **Split pieces.** Pick a piece. The split is made again: Apply puts the part back together (the
  cuts, the joints and the pieces' and printed dowels' components go, and the part gets back its
  name, its visibility and its print face) and splits it with the new inputs, at the same place in
  its history. The pieces are new components, so a feature you added to a piece afterwards goes
  with it, and a piece you moved is where the split puts it again (**Pieces apart** included).
  Leave **Part** empty in the form to split the same part again.

The reply says `"edited": "in place"` or `"rebuilt"`. Names follow the new inputs, except names you
gave. Scripts edit by running the command with `op`, the record's key that the Edit form fills in,
and only the inputs that change: `omiprint.fastener {"op": "2", "size": "M4"}`. An input that the
part as made would not read (one shown only for another choice) is refused, with the field to give
with it. SolidCraft fills what a script leaves out before OmiPrint sees it and drops an input whose
choice that leaves hidden, so a script gives the choice that shows the inputs it changes, as one
that edits test pieces gives `"mode": "pieces"` with them:
`omiprint.printer {"op": "1", "mode": "pieces", "pin": 3}`. The records live in the design: they are there after
it is saved and opened again, they follow **Undo**, and a design opened without OmiPrint keeps
them as they are. Editing a split near the 256 host calls a run may make can run out of them,
since the edit puts the part back first.

## The Omi plugins

OmiPrint is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

| Plugin | What it makes |
| --- | --- |
| [OmiGears](https://github.com/omigamedev/omigears) | Gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives |
| **OmiPrint** | The printer profile and its test pieces, a print check, support-free screw holes, and Split |
| [OmiWheels](https://github.com/omigamedev/omiwheels) | Rims, tires, hex hubs and tracks |
| [OmiDrive](https://github.com/omigamedev/omidrive) | Shafts, U-joints, couplings, bearings, differentials, gearboxes and axles |
| [OmiChassis](https://github.com/omigamedev/omichassis) | Ball joints, arms, knuckles, shocks, steering, grid blocks and brackets |
| [OmiPower](https://github.com/omigamedev/omipower) | Battery holders with contacts, motor and servo mounts, and trays |
| [OmiMold](https://github.com/omigamedev/omimold) | Molds for casting resin and rubber, silicone mold boxes and tire ring molds |
| [OmiLaser](https://github.com/omigamedev/omilaser) | Laser-cut plates, boxes, gears and engraving jigs, the kerf made up |
| [OmiLaser Export](https://github.com/omigamedev/omilaser-export) | LightBurn projects and laser SVGs of OmiLaser's parts |

## Building from source

OmiPrint is built from [omicore](https://github.com/omigamedev/omicore), the code all the Omi
plugins share, held here in `core/` and pinned to the commit each release is built from:
`plugins/omiprint/` there holds its commands, forms, icons, pictures and tests. Changes to the plugin
are made, and issues opened, in omicore.

```bash
git clone --recursive https://github.com/omigamedev/omiprint
cd omiprint
./build.sh          # builds omiprint-<version>.zip from core/
./build.sh --test   # and runs its host tests in SolidCraft
```

`./build.sh` needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools` and Python 3; with
`solidcraft-cli` on the `PATH` (or `SOLIDCRAFT_CLI` set to it) it also checks the package in
SolidCraft. A release is made by `./release.sh` with the GitHub CLI: see the
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#publishing-in-the-plugins-own-repository).

## License

[MIT](LICENSE).
