# OmiGears: a SolidCraft plugin

Based on [Gears](https://github.com/bbonsen/solidcraftGearsPlugin) by bbonsen.

Makes gears, gear pairs, gearboxes and the mechanisms that go with them in SolidCraft. Its
twenty commands sit behind two buttons in the Plugins group on the Model tab, **Gears** and
**Gear drives**, and in the Plugins menu. You fill in a form, and the plugin computes the
profiles, then builds them with ordinary SolidCraft commands:

| Entry | What it makes |
|---|---|
| `spur` | A spur gear, extruded; with **Mating gear's teeth**, its mate too, in mesh |
| `helical` | A helical gear, its profile swept along the axis with a twist; optionally its mate |
| `herringbone` | Two helical halves swept outwards from mid-width with opposite twists, joined; optionally its mate |
| `internal` | A ring with teeth on the inside; optionally the pinion that runs in it |
| `rack` | A straight rack and the spur pinion that runs on it |
| `bevel` | A straight bevel gear and its mate at 90°: teeth lofted to the cone apex, cut to a turned blank |
| `hypoid` | One member of a hypoid pair (an approximation, see below) |
| `worm` | A worm: the thread's section coiled round a core; optionally its wheel, in mesh |
| `worm-wheel` | A helical gear sized for a worm |
| `cycloidal` | A gear with cycloidal (clock) teeth and its mate |
| `planetary` | A sun, its planets and a ring, in mesh |
| `planetary-gearbox` | A whole planetary reducer of one to four stages: ring housing, sun, planets, carriers, output shaft |
| `gear-train` | A compound spur reducer of one to six stages on two shafts, between two plates |
| `cycloidal-drive` | A cycloidal drive's lobed disc and its pin housing |
| `cycloidal-reducer` | A whole cycloidal reducer: housing, disc, eccentric input and output plate |
| `pulley` | A timing-belt pulley: GT2, HTD, T, MXL or XL, with or without flanges |
| `sprocket` | A roller-chain sprocket: ISO 606 and ANSI chains, bicycle chains or your own |
| `ratchet` | A ratchet wheel and its pawl |
| `geneva` | A Geneva drive: the slotted wheel and its driver |
| `edit` | **Edit gear**: reopens the form of anything above to change it where it is |

**Every part is a component.** A gear, a pawl, a housing: each is its own component with one
body, drawn about its own origin, and placed in the design by its component's placement. Move,
copy, pattern or join it as any other component. Equal parts are placements of one component: a
planetary set's planets, a gear train's compound gears and its two plates. Parts that work
together are **joined**: each gear turns on a revolute joint and the joints are coupled with the
right ratio, so driving one (Assemble > Drive Joints) turns the rest. A housing is held still.

**Every part is made to be printed.** It marks the flat face it prints on, so **File > Send to
Slicer** lays it down the way it was drawn to print, and a printed part's holes are sized from the
design's printer profile, the one every [Omi plugin](https://github.com/omigamedev/omicore) reads
([What every form has](#what-every-form-has)).

The result is ordinary editable sketches, extrudes, sweeps, lofts, revolves and coils. The
timeline names each feature after its part ("Spur gear z20 m2", with its sketch "Spur gear z20 m2
profile"). A run is a single undo step. The design also keeps each run's inputs, so **Edit gear**
can reopen its form and change it ([Editing a gear](#editing-a-gear)). The plugin needs no file,
network or settings access.

![A planetary set, a herringbone pair, a worm and its wheel, a cycloidal drive, a rack and pinion and a bevel pair, made by OmiGears](images/omigears-landscape.png)

The pictures here are SolidCraft's own renders of what OmiGears made: omicore's `tools/shots.py`
builds each scene of `plugins/omigears/shots.json` with the plugin in a headless SolidCraft, and
pictures it there.

## Install

**Requires SolidCraft 0.51.0 or later.** OmiGears' version follows the SolidCraft release it
targets: 0.51.0 is built for SolidCraft 0.51 and tested on 0.51.2.

Download `omigears-0.51.0.zip` from the
[latest release](https://github.com/omigamedev/omigears/releases/latest). In SolidCraft
(desktop), open **Preferences > Plugins > Install plugin…** and pick it. The review lists the
SolidCraft commands it may use (sketches, solids, components, joints, the timeline, the design's
parameters, print faces, whether a run is a preview, and its own data in the design); it asks for
no file or network access, and its fuel and memory requests fit SolidCraft's default limits. You
can also install it from a script:

```json
[{"command":"plugin.install","params":{"path":"omigears-0.51.0.zip"}}]
```

OmiGears' plugin id is `omigears`, so its commands are `omigears.spur` and so on. A newer
OmiGears replaces an older one (by script, add `"replace": true`). Remove Gears 0.10.0 and
GearsCraft 0.50.0 (id `gears`) first, or you get two sets of buttons.

**Updates.** SolidCraft looks for newer versions itself, at each start and once a day, among the
releases of [omigamedev/omigears](https://github.com/omigamedev/omigears). A newer one shows
**Update to …** on the plugin's card in **Preferences > Plugins**: with OmiGears 0.50.3 installed
in SolidCraft 0.51, that is how 0.51.0 arrives.

## The two buttons

The Model tab's Plugins group shows **Gears** (single gears, pairs, and Edit gear) and **Gear
drives** (sets, gearboxes, pulleys, sprockets, the ratchet and the Geneva drive). Each opens a
menu of its commands by their titles; the Plugins menu lists them all. A command you pin to the
ribbon keeps its own button. The icons are drawn like SolidCraft's own, by
`plugins/omigears/tools/make_icons.py` in omicore.

## What every form has

**Made by** (the Fit section) says how the part will be made:

| Made by | Backlash | Bore clearance |
|---|---|---|
| 3D printing (FDM), the default | 0.1 mm off each tooth, 0.04 × module above module 2.5 | The printer profile's hole compensation and a fit class: 0.35 mm on a bore with the default profile (below) |
| Machining (exact size) | 0 | 0 |
| Custom | as given | as given |

A printed tooth comes out a little thick and a printed hole a little small, so a pair drawn exact
binds and a shaft does not go in. A printed part's holes take the printer profile's **hole
compensation** (`print_hole_comp`), which makes up for holes printing small, and on top of it the
**fit class** each hole needs. Both are added to the hole's diameter, or to its width across flats:

| Hole | Fit class | With the default profile |
|---|---|---|
| A bore that holds a part on its shaft, and what fits a bought part the same way: a pulley's grooves, a sprocket's seats, a Geneva drive's slots, a gear train's plates' holes for the shafts | snug | 0.2 + 0.15 = 0.35 mm |
| A hole a part turns on: a planet on its pin, a gear train's compound gear on its shaft, a cycloidal reducer's disc on its journal, a pawl on its pivot | sliding | 0.2 + 0.35 = 0.55 mm |
| A seat a bearing is pressed into: the cycloidal drive's disc bore | press | 0.2 − 0.05 = 0.15 mm |

The gearboxes' running gaps, between parts stacked on one axis, are the bore clearance (at least
0.1 mm) and 0.1 mm more: 0.45 mm with the default profile (the reply's `axial_gap_mm`). The
reply's `fit` gives the backlash and the clearances the part was drawn with, `bore_clearance_mm`
and `running_clearance_mm`. A printed gear's reply also says when the printer profile's nozzle
will not do its teeth justice: a module under 2.5 nozzles (1 mm on a 0.4 mm nozzle), or tips
thinner than one of its printed lines (0.42 mm on a 0.4 mm nozzle), which print rounded or not at
all. The warning gives the tips' width and the line's; a profile with a finer nozzle, or a
coarser pitch, prints them. A 64P ring and its pinion, or a GT2 2 mm pulley, are under a 0.4 mm
nozzle's line.

**The printer profile** is a set of design parameters, saved with the design, that every Omi
plugin reads: the hole compensation `print_hole_comp`, the fit classes `print_fit_press`,
`print_fit_snug`, `print_fit_sliding` and `print_fit_loose` (each added to a hole's diameter after
the compensation), the nozzle, the layer height and the rest. Set them with OmiPrint's **Printer
profile** command (`omiprint.printer`), which also makes the test pieces that measure them
([OmiPrint's printer profile](https://github.com/omigamedev/omiprint#the-printer-profile)), or
change them in SolidCraft's Parameters list. A design without them takes a Bambu Lab P2S with a
0.4 mm nozzle: hole compensation 0.2 mm, press fit −0.05, snug +0.15, sliding +0.35 and loose
+0.55. If your slicer compensates holes itself (X-Y hole compensation in Bambu Studio and Orca),
set `print_hole_comp` to 0, never both: each fit class still leaves its hole its room, 0.15 mm on a
bore. OmiGears reads the profile only for a part that is printed: **Machining** and **Custom**
don't look at it.

**Print face.** Every part is marked with the flat face it prints on (`body.print_face`): a gear,
a pulley or a sprocket on its base, the hub on top; a bevel gear on its back; a rack on its side;
each half of a printed worm on its cut; a gearbox's carrier on its
plate. SolidCraft tints the face; **File > Send to
Slicer**, and STL and 3MF exports with `lay_on_print_faces`, lay each part on it. The reply lists
the bodies marked as `print_faces`; a face SolidCraft refuses is one of its `warnings`, and the
part is made all the same.

**Bore** takes a shaft of any of six sections:

| Shape | Size | Notes |
|---|---|---|
| Round | diameter | |
| D (one flat) | diameter | **Across the flat** is from the flat to the far side; automatic is 0.5 mm off the diameter, as motor shafts have: 5 mm gives 4.5 (NEMA 17), 6.35 gives 5.85 (NEMA 23), 3 gives 2.5 (N20) |
| Double D (two flats) | diameter | **Across the flat** is between the flats; automatic is 0.7 of the diameter (a 28BYJ-48 is 5 mm and 3, a TT motor 5.4 and 3.7) |
| Hexagon | across flats | |
| Square | across flats | |
| Round with a keyway | diameter | The key's width and depth from DIN 6885 |

A **hub** is a boss on the top face round the bore, for more grip on the shaft. A mating gear's
bore is a size only: it takes the shape of the gear's own.

**Plane** lays the part on XY, XZ or YZ. **Joints**, where a run makes parts that move together,
makes the joints and couples them; clear it to place the parts only. Joints hold a part to the
design itself, so they are made only when the parts go into the design, not into a component
you are working in.

Fields that only matter for another field's value are hidden until they do, and a hidden field is
not read: a script that gives one is told nothing, it simply has no effect. A script that gives
such a field gives the one it hangs off too, `{"fit": "custom", "clearance": 0.3}`, unless the
field shows for that one's default: a mate's bore is kept when a script leaves out **Build the
mating gear too**, which is on by default.

**Names.** Every name a run gives gets a suffix when the design already has it: a second
identical spur is "Spur gear z20 m2 (2)".

**Previews.** Every gear's form previews it as you change the form, herringbone, worm, bevel and
hypoid gears too, and the run you keep builds the full part. A preview builds the slow gears
lighter, in the same kinds of steps: involute flanks through four points, a herringbone gear's
halves left side by side instead of joined, a bevel or hypoid gear's flanks straight, and no print
faces. SolidCraft 0.51 counts only the plugin's own computing against an entry's 30 s, not the
time SolidCraft takes to build the sweeps and lofts, so no entry has to run as a long job.

## Editing a gear

Each run is recorded in the design: the command, its inputs, the components it made and where it
put them, their sketches and features, and the joints. The record is saved with the design and
follows undo and redo.

**Edit gear** (in the Gears menu) changes a gear, a pair or a whole gearbox after the fact. Pick
any of its bodies, or one of its faces, and Run: its own form opens, filled in with the inputs it
was made with. Change them and **Apply**. The form opens with its Preview off: turn it on to see
the change first.

- **Most changes are made in place**: more teeth, another module, width, bore, fit. A part that
  takes the same kinds of sketches and features as before keeps them: each sketch takes its new
  outline and plane and keeps its id, and each feature is rebuilt with its new inputs. Features
  you added after the gear (a hole, a fillet) are rebuilt on the changed gear.
- **A part that takes other steps is rebuilt in its own component**: crowning or a hub turned on
  or off, another number of worm starts, a pulley's flanges. A later feature that referred to a
  face of the old part may need it picked again: the reply lists the features that fail
  (`failing`).
- **Parts come and go with the inputs**: a mate asked for is made as a new component, one left
  out is deleted, and a gearbox given another stage keeps its ring, sun and output.
- **The gear stays where you put it.** If you moved the gear, a pair or a set, the edit keeps
  it there: the placement its first part has now, against the one its run gave it, is applied to
  every part the edit places. A changed mate lands in mesh with the gear where the gear is.
- **Joints are made again**, since a joint holds its part still, and turned as far as they
  were.
- **Each part is laid on its print face again**, once it is where it ends.
- **The names OmiGears gave follow the new inputs**, as a new run's would.
- **If everything of the gear was deleted**, the edit makes it anew.

While it works, the edit rolls the history back to just before the gear, so later features are
rebuilt once, not after each change, and puts the history marker back where it was.

Limits:

- A gear made by OmiGears 0.50.2, which drew gears in the design itself, is rebuilt as a
  component by its first edit. Gears made before 0.50.2 have no record: make them again.
- Edit gear opens a form, so it needs the app. In a script, through MCP or in
  `solidcraft-cli plugin test`, call the gear's command with the inputs to change and `"op"` set
  to the gear's record, which every run's reply gives as `record`: `{"teeth": 24, "op": "1"}`
  changes gear 1 to 24 teeth and keeps its other inputs. An input shown only for some choice
  needs that choice given too, as in any script: a gear sized by a pitch takes a module with
  `"tooth_size": "module"`.
- A design whose OmiGears data a newer version saved is only read: this version makes gears in
  it, but does not record or edit them.

## Spur, helical and herringbone gears

| Field | Default | |
|---|---|---|
| Teeth | 20 | 6 to 150 |
| Tooth size | Module | The module typed below, a diametral pitch (32P, 48P, 64P) or Tamiya's module 0.6: see [Tooth size](#tooth-size) |
| Module (mm) | 2 | Shown while Tooth size is Module. The pitch diameter is module × teeth. Gears mesh only with the same module. For a helical gear this is the normal module |
| Pressure angle (°) | 20 | 25 carries more load and takes fewer teeth without undercut |
| Helix angle (°), Hand | 20, right | `helical` and `herringbone`. A mating gear has the same angle and the other hand |
| Face width (mm) | 10 (herringbone 20) | |
| Bore, Bore shape, Hub | none | See above |
| Mating gear's teeth | 0 (none) | Builds the mate as a component of its own, in mesh, and couples the two |
| Profile shift x | 0 | Moves the teeth out by x × module: a positive shift thickens the root and avoids undercut on few teeth. A shifted pair sits further apart, and both gears' tips are shortened to keep the root clearance |
| Root fillet (× module) | 0.3 | Rounds each tooth's foot. One too large for the tooth space is drawn as large as fits |
| Tip relief (mm), Relief length | 0 | Taken off each flank at the tip, so teeth enter the mesh without a knock |
| Crowning (mm) | 0 | `spur`: thins each flank towards both faces, so the teeth bear at mid-width |

The teeth are standard full depth: addendum 1 × module, dedendum 1.25 × module. Each flank is an
involute of the base circle drawn as one smooth curve through a few points, with true arcs for the
tip, the root and the fillets, so a flank is one face on the body: lighter models, faster
features and smooth printed teeth. Undercut is not modelled: below about 17 teeth at 20° the
reply warns, and says what profile shift avoids it.

A helical gear whose teeth lean across less than half a pitch of its face runs little smoother
than a spur gear; the reply says what face width gives a full pitch. A herringbone gear cancels
the axial thrust a helical pair makes and prints flat without support.

![A herringbone pair, 20 and 30 teeth, turning on its coupled joints](images/herringbone-turning.gif)

### Tooth size

RC cars' gears are sized by a diametral pitch P, teeth per inch of pitch diameter, and **Tooth
size** offers the three common ones beside Tamiya's module:

| Tooth size | Module (mm) | |
|---|---|---|
| Module | as typed | The **Module** field below it |
| 32P | 0.794 | Coarse RC car gears |
| 48P | 0.529 | Most RC cars' pinions and spurs |
| 64P | 0.397 | Fine RC car gears |
| Tamiya module 0.6 | 0.6 | Tamiya's pinions and spur gears |

The module is 25.4 / P, and gears in mesh have the same tooth size. On helical and herringbone
gears P is the **normal** diametral pitch, square to the slanted teeth, as their module is the
normal module: a 20-tooth 48P gear with a 20° helix is 11.26 mm across its pitch circle, where a
48P spur gear of 20 teeth is 10.58. Internal gears, racks, planetary sets, the planetary gearbox
and the gear train take the same choice. A part sized by a pitch is named by it ("Spur gear z24
48P"), and its reply gives `diametral_pitch`. These are small teeth for a 0.4 mm nozzle: see
[Printing gears](#printing-gears).

## Internal gears, racks and planetary sets

`internal` makes a ring of 12 to 300 teeth with a rim outside the tooth roots (automatic: 3 ×
module). **Pinion's teeth** also builds the spur pinion in mesh inside it; the ring's tips are
then kept clear of that pinion's flanks.

![An internal gear of 60 teeth and the 28-tooth pinion that runs in it](images/internal.png)

`rack` makes a rack along X with its pitch line on y = 0, and by default the 16-tooth pinion over
its middle tooth. The pinion turns and the rack slides, coupled as a rack and pinion. The rack
prints lying on its side, its teeth's profile on the bed as a gear's is.

![A rack and its 16-tooth pinion](images/rack.png)

`planetary` makes a sun, its planets and a ring: the ring has sun + 2 × planet teeth, and the
planets space evenly only when sun + ring teeth divide by their number, which the form checks.
The planets are placements of one component; printed, they turn on their pins (**Planets' bore**)
with the sliding fit.

![A 12/18/48 planetary set: the sun, three planets and the ring](images/planetary.png)

## Bevel and hypoid gears

`bevel` makes a straight bevel gear for shafts at 90°, and by default its mate, meeting at the
common cone apex. The teeth are spherical involutes of full depth at the heel, lofted to the apex
and cut to a turned blank: back cone, front cone and back face. **Face width** and **Back
thickness** are automatic at 0. A miter pair is 20:20. Each gear prints standing on its back face.
The back cone of a gear with fewer teeth than its mate would overhang it, leaning 90° less its
pitch angle (64° on a 15:30 pinion), so a printed one leans 45°: its teeth keep their face and run
on at the roots behind the heel, where the mate has no teeth.

![A miter pair of straight bevel gears, 20:20, at 90°](images/bevel.png)

`hypoid` makes one member of a hypoid pair, gear or pinion, as a spiral bevel with the shaft
offset: an approximation for models and prints, not a cutting specification.

## Worms and worm wheels

`worm` makes a worm of 1 to 6 starts; its pitch diameter is the diameter factor × module.
**Wheel's teeth** also builds the wheel in mesh, at the standard centre distance, and couples the
two. `worm-wheel` makes the wheel alone: a helical gear whose helix is the worm's lead. Lead
angles over 30° are refused: the wheel's teeth would foul the worm's root. Both ends of the worm
are chamfered at 45°, so the thread runs out to a firm edge.

A printed worm is two halves, split along its axis, each printed lying on its cut: standing on an
end, its thread would face down at 90° less the pressure angle, 70° at 20°. Its bore is a teardrop
either way up. Where its core has room, a pin hole either side of the bore takes a piece of
1.75 mm filament; the reply's `printed` section says how long to cut them. Push them into one
half, glue the cut faces and press the other half on. A machined worm (**Made by: Machining**)
is one piece, the shape to turn and mill: a `(reference)` body with no print face and no layer
lines, which a print check over the design leaves out, in its component of the worm's name. To
print a worm, choose 3D printing.

![A worm and its 30-tooth wheel, in mesh](images/worm.png)

## Cycloidal gears

`cycloidal` makes clock-style gears: epicycloid tips on hypocycloid flanks, drawn for one mate.
They run correctly only with that tooth count and exactly at the centre distance the reply gives.

![A 40-tooth cycloidal wheel and its 16-tooth pinion](images/cycloidal.png)

## Gearboxes

Every gearbox part prints flat. The pins that planets and output discs turn on are holes for
steel pins or screws, not printed studs. Printed planets turn on their pins, and compound gears on
their shafts, with the sliding fit, and parts stacked on one axis keep the running gap between
them.

### Planetary gearbox (`planetary-gearbox`)

A ring housing with the teeth inside it, an input sun with a bore for the motor, and one to four
stages. Each stage's planets turn on pins held by the carrier above them; a carrier bears the
next stage's sun, and the last carrier the output. The output is a steel shaft (D by default,
or round, hexagonal or square; the reply's `hardware` gives its length) in a hub on the carrier:
its bore runs from a floor of whole layers (1 mm, two layers at least) up through the plate and
the hub, so the shaft bears on the floor and at the hub's top and the layers are never its only
hold. A D, hexagonal or square shaft keys itself, and an M3 set screw (M2 under 4 mm, M4 over
10) through a nut dropped into a slot from the hub's top holds it on its flat; a round one is
pressed and glued, and the reply warns how strong the glue must be. The hub is as high as the
shaft is thick, and as the nut needs (standing on a corner, a layer clear of the hub's top and
of the plate) with two layers over the screw's hole: 6.8 mm for a 4 to 6.35 mm shaft. A D's one
flat, the screw's hole through its middle, bears a fifth of the torque the hub is sized for (0.18
times with the defaults) before the set screw's grip is all that holds, and the reply says so;
**Output shape: Hexagon** bears 2.2 times. The hub is twice the shaft
(or the shaft and 6 mm, or what the nut needs) and grows until it carries across its layers what
a printed shaft of that size carries along them, twisted and bent: a load at the shaft's end
bends the hub's root (L + d) h / (d L) times as hard as a printed shaft's (1.27 with the
defaults), short of the pins' holes. Each pin's hold in its carrier is sized too: the pin tilts
in its hole, and the hole's mouth must bear what the planets' teeth, or the output, push it with,
whichever is less; where it does not (small modules, an output of 12 mm or more) the reply says
how much it bears. **Output: Printed shaft** stands the shaft on the plate, as OmiGears 0.51 did:
its layers part under the torque. The
ratio is (1 + ring / sun teeth) to the power of the stages: 5:1, 25:1, 125:1 with the defaults.
The planets of every stage are placements of one part, and so are the carriers between stages.
The sun, the carriers and every planet are joined and coupled: turn the sun and the whole
gearbox turns, the output the same way and ratio times slower.

![A one-stage planetary gearbox: the ring housing with the sun and three planets in it, the output lifted off above](images/planetary-gearbox.png)

![The planetary gearbox turning, seen from below: the sun driven, the planets running round it](images/planetary-gearbox-turning.gif)

### Gear train (`gear-train`)

A compound spur reducer: an input pinion, compound gears (a gear with the next stage's pinion on
it) alternating between two shafts, and an output gear; ratio (gear / pinion teeth) to the power
of the stages. The compound gears turn freely on the shafts. **Build the two plates** adds a
plate under and over the gears with the shafts' holes and a hole at each corner for a spacer.

![A two-stage gear train, 12:36 twice: the input pinion, a compound gear and the output gear, the top plate and the output gear lifted to show them](images/gear-train.png)

### Cycloidal reducer (`cycloidal-reducer`)

A cycloidal drive made whole: the pin housing, the lobed disc, the eccentric input (a base with
the journal the disc turns on, off-centre by the eccentricity, and the motor's bore on the axis)
and the output plate, whose pins each run round a hole of the disc. The ratio is pins − 1, and the
output turns against the input. The disc is coupled to the eccentric and the output to both, so
driving the eccentric shows the motion. One disc is not balanced: keep the speed low. The input
bore is a 5 mm D unless given (a NEMA 17's shaft; none where the journal has no room): the motor's
shaft runs the journal's whole height and keys it, so steel takes the disc's push, not the
journal's root; a round bore warns that only a set screw or glue turns the eccentric. The output
plate takes a steel shaft in a hub, as the planetary gearbox's does, half its pins sharing the
torque.

`cycloidal-drive` makes the disc and the housing only, for your own eccentric and output.

![A cycloidal drive's lobed disc, with six output holes, in its pin housing](images/cycloidal-drive.png)

## Pulleys and sprockets

`pulley` makes a timing pulley for a belt of 11 kinds:

| Belt | Pitch (mm) | Groove |
|---|---|---|
| GT2 2 mm, 3 mm, 5 mm | 2, 3, 5 | The belt tooth's own arcs, from Gates' drawings |
| HTD 3M, 5M, 8M | 3, 5, 8 | A round bottom and straight flanks |
| T2.5, T5, T10 | 2.5, 5, 10 | Trapezoidal, the narrow gap of DIN 7721 |
| MXL, XL | 2.032, 5.08 | Trapezoidal, ISO 5294 |

The outside diameter is the pitch diameter less the belt's pitch-line allowance, so a GT2
20-tooth pulley is 12.22 mm. **Flanges** can be on both sides, below only, or left out (the face
is then wider). The upper flange rises at 45° from the pulley, so it prints without support. A
fine belt's grooves leave the pulley's teeth thin (GT2 2 mm and MXL, under one printed line of a
0.4 mm nozzle): the reply says so, with their width and the profile's line, and a profile with a
finer nozzle, or a belt of a coarser pitch, prints them. A
pulley has up to 150 teeth; above 72 its teeth's corners are drawn sharp, which keeps a large
pulley quick to build and is finer than a printer rounds them anyway.

`sprocket` makes a sprocket with the tooth form of ISO 606 (a seat for the roller, and flanks it
rolls out on) for 04B to 12B, ANSI 25 to 60 and the two bicycle chains, or a custom pitch, roller
and width. The thickness is automatic: 0.93 of the chain's inner width.

## Ratchet and Geneva drive

`ratchet` makes a ratchet wheel that turns freely one way, and its pawl: the pawl's tip fills
the tooth space, one side on a tooth's steep face and the other along the back of the tooth
behind, which lifts it as the wheel turns. Its pivot lies on the tangent at the tooth, so the
load passes through the pivot; a printed pawl turns on it with the sliding fit. The pawl needs a
spring, or its weight, to stay in the teeth. The more and smaller the teeth, the longer the arm
that clears them, and the thinner the tip's heel along the tooth behind: the reply gives it as
`pawl.tip_mm` and says when it is thinner than two printed lines; teeth that leave no room for
the pawl at all are refused.

`geneva` makes a Geneva drive of 3 to 24 slots: each turn of the driver moves the wheel one
step and holds it still for the rest of the turn. The driver's pin enters each slot square to it,
and its disc is cut away exactly where the wheel's rim must pass. The step is not a constant
ratio, so the two joints are not coupled. **Driver's pin: Automatic** (the default) makes the
pin a steel dowel where its hold beats the printed pin, and prints it where not. The dowel is pressed up through the
driver's base, flush underneath, and through a boss on it that holds it 1.5 times its diameter
deep; the wheel and the locking disc rise with the boss (the reply's `hardware` gives the
dowel's size and length, `pin_hold` the hold). The automatic pin is the dowel sold nearest under
a fifth of the crank radius, where its hold bears at the hole's mouth, and the boss's root
carries across its layers, at least what a printed pin of that fifth carries at its root;
where it does not, or no dowel sold fits (a drive under 15 mm across the crank), the pin is
printed, with a warning. **Driver's pin: Steel dowel** keeps the dowel there, with a warning. The
printed pin it is measured against is itself weak across its layers: the reply also gives the hold
against that pin's strength along them. A base under half the dowel warns. **Driver's pin: Printed** stands it
on the base, as OmiGears 0.51 did, where every slot knocks it across its layers.

## Printing gears

- Print each part on its print face: **File > Send to Slicer**, or an STL or 3MF export with
  `lay_on_print_faces`, lays it down as it was drawn to print. Gears lie flat, the axis upright:
  teeth are strongest along the layers. Each reply's `layer_lines` says how every printed body
  takes its loads against its layers; a load they carry weakly is also a warning. A bevel gear
  stands on its back, its teeth rising out of the layers with its pitch cone (45° on a mitre
  pair): no way up avoids it, so a bigger module or a 25° pressure angle helps more there.
- Module 1 or more for a 0.4 mm nozzle; 1.5 to 2 prints best. 32P, 48P, 64P and Tamiya's 0.6 are
  finer: the reply says so, and a 0.25 mm nozzle prints them better.
- Leave **Made by** on 3D printing and give the design your printer's profile (OmiPrint's
  **Printer profile**). If holes come out tight or loose, measure the hole compensation with
  OmiPrint's hole ladder and save it in the profile, or change the fit class of that kind of hole:
  snug for bores, sliding for the holes parts turn on, press for bearing seats. If a pair still
  binds, choose **Custom** and raise the backlash: Custom then takes its bore clearance from the
  form (0.2 mm to start), not from the profile.
- Five or more walls and 35 % infill or more make teeth that last.
- Herringbone gears print without support and stay in line by themselves.
- Every part prints without support, standing on its print face, as OmiPrint's **Print check**
  finds; `tools/print_audit.py` in [omicore](https://github.com/omigamedev/omicore) checks them all.
- Turn on your slicer's elephant-foot compensation (0.15 to 0.2 mm): a flared first layer makes a
  gear too wide at its bottom face.
- Grease printed gears, and keep PLA below about 55 °C.

## The Omi plugins

OmiGears is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

| Plugin | What it makes |
| --- | --- |
| **OmiGears** | Gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives |
| [OmiPrint](https://github.com/omigamedev/omiprint) | The printer profile and its test pieces, a print check, support-free screw holes, and Split |
| [OmiWheels](https://github.com/omigamedev/omiwheels) | Rims, tires, hex hubs and tracks |
| [OmiDrive](https://github.com/omigamedev/omidrive) | Shafts, U-joints, couplings, bearings, differentials, gearboxes and axles |
| [OmiChassis](https://github.com/omigamedev/omichassis) | Ball joints, arms, knuckles, shocks, steering, grid blocks and brackets |
| [OmiPower](https://github.com/omigamedev/omipower) | Battery holders with contacts, motor and servo mounts, and trays |
| [OmiMold](https://github.com/omigamedev/omimold) | Molds for casting resin and rubber, silicone mold boxes and tire ring molds |
| [OmiLaser](https://github.com/omigamedev/omilaser) | Laser-cut plates, boxes, gears and engraving jigs, the kerf made up |
| [OmiLaser Export](https://github.com/omigamedev/omilaser-export) | LightBurn projects and laser SVGs of OmiLaser's parts |

## Building from source

OmiGears is built from [omicore](https://github.com/omigamedev/omicore), the code all the Omi
plugins share, held here in `core/` and pinned to the commit each release is built from:
`plugins/omigears/` there holds its commands, forms, icons, pictures and tests. Changes to the plugin
are made, and issues opened, in omicore.

```bash
git clone --recursive https://github.com/omigamedev/omigears
cd omigears
./build.sh          # builds omigears-<version>.zip from core/
./build.sh --test   # and runs its host tests in SolidCraft
```

`./build.sh` needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools` and Python 3; with
`solidcraft-cli` on the `PATH` (or `SOLIDCRAFT_CLI` set to it) it also checks the package in
SolidCraft. A release is made by `./release.sh` with the GitHub CLI: see the
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#publishing-in-the-plugins-own-repository).

Releases up to 0.50.3 were made in the repository now archived as
[omigears-legacy](https://github.com/omigamedev/omigears-legacy). 0.50.3 is published here too,
the same package, so the Workshop and SolidCraft's update check find it here.

## Status

Every entry is run through SolidCraft, 0.51.2 to 0.55.0, with `solidcraft-cli plugin test` (the cases in
`plugin-tests/`): each entry with the print faces it marks; edits of spur gears and pairs, a
herringbone gear, a bevel pair and a gearbox; a printer profile, a slicer that compensates holes
and a diametral pitch.

With OmiGears 0.50, pairs and sets drawn exact showed no overlap in SolidCraft's interference
check beyond hairline contact (under 0.1 mm³), at rest and with their joints driven through
several angles: spur, helical, internal, rack, bevel, worm and cycloidal pairs, the planetary
gearbox of one to three stages, gear trains of one to four stages and the cycloidal reducer. The
Geneva drive was stepped through a whole index with no overlap, and every entry was edited
through its record. 0.51.0 draws the teeth as 0.50 did.

With default inputs a spur gear takes about a second, a spur pair 3 s, a planetary gearbox 4 s and
a gear train 7 s.

## License

[MIT](LICENSE): copyright 2026 bbonsen, who wrote Gears (up to 0.10.0), and omigamedev. The zip
also carries `THIRD-PARTY-LICENSES.txt`, the licences of the Rust crates compiled into the plugin,
and the plugin is built against SolidCraft's plugin interface (`wit/plugin.wit` in omicore),
licensed by its authors under MIT OR Apache-2.0.
