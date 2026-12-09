# OmiGears: the support-free audit

Issue [#5](https://github.com/omigamedev/omicore/issues/5): every part every OmiGears entry makes
should print without supports, lying on its marked print face. OmiPrint's **Print check**
(`print-check`) was the auditor. This is what it found, what changed, and what is left.

Run on SolidCraft 0.51.2 (headless `solidcraft-cli`), OmiGears and OmiPrint 0.51.0 from this
repository, on branch `omigears-audit` (from `batch-2`); run again on `printcheck-accuracy`, with
the print check's false positives fixed (see [below](#the-print-checks-false-positives-for-omiprint)).

## Summary

- **84 cases** over the 19 entries that make parts: each entry's defaults, and the inputs that
  strain its printing most (small and large modules, bores of every shape, hubs, mates, the
  extreme helix, pressure, lead and pitch angles, fine and coarse belts and chains, parts laid on
  XZ and YZ). Every body each case made was checked standing on the print face OmiGears marked,
  with the default printer profile
  (a design without `print_*` parameters: a 0.4 mm nozzle on 0.2 mm layers): overhangs past
  **46.4°** from vertical, flat bridges over **5 mm**, walls under two **0.42 mm** lines, floors
  under two layers, gaps under 0.3 mm (0.4 mm one above the other), islands, holes lying flat that
  are not teardrops, downward fillets, and material starting in mid-air.
- **Before**, three kinds of part needed support or would not print:
  1. **every worm**, standing on an end: its thread's lower flanks face down at 69.7–71.5° from
     vertical (1765 mm² on the default worm), and where the thread runs out at each end it leaves
     a sliver 0.03–0.09 mm thick;
  2. **every cone gear with fewer teeth than its mate** (a bevel pinion, the hypoid pinion),
     standing on its back face: its back cone leans 64–79° from vertical;
  3. **GT2 2 mm and MXL pulleys**: their teeth (the lands between the belt's grooves) are 0.4 mm
     and 0.29 mm wide, under one printed line.

  The audit also ran into two OmiGears bugs that are not print problems: a ratchet with many small
  teeth failed outright (its pawl's outline crossed itself), and every printed bevel and hypoid gear
  without a bore had a 0.35 mm hole along its axis.
- **After**, every case prints without support. The errors left are the fine pulleys' thin teeth,
  which the belt sets, and the thin tip of a pawl in many small teeth (the replies now warn of
  both), and the tips of 64P gears' teeth, which the print check missed until it was fixed (see
  [its false positives](#the-print-checks-false-positives-for-omiprint)); its one false positive
  here is fixed. The machined worm (Made by: Machining) stays one piece on an end, as it is not
  printed.

`python tools/print_audit.py` repeats the audit (see [Repeating it](#repeating-it)).

## Entry by entry

| Entry | Cases | Print check found | Changed | Left, and why |
|---|---|---|---|---|
| Spur gear | 11: defaults, module 0.5, 64P, module 5, bores round, D, hex and keyway with hubs, crowned, a shifted pair, machined | Nothing; walls of 0.77 mm (warnings) on module 0.5 teeth | — | The thin teeth of a module under 1: the reply already says a module that small suits a finer nozzle |
| Helical gear | 4: defaults, 45° helix, module 0.8 at 30°, a pair with hubs | Nothing | — | — |
| Herringbone gear | 3: defaults, 45° helix, a pair with hubs | Nothing | — | — |
| Internal gear | 3: defaults, with a pinion, 64P with a pinion | Nothing; the 64P pinion's walls 0.59 mm (warnings) | — | As the spur's small teeth |
| Rack and pinion | 3: defaults, a module 1 rack alone, module 4 with a bored pinion | Nothing | — | — |
| Bevel gear | 5: defaults (mitre), bored, 30:15, 12:40, 60:12 | The gear with fewer teeth: its back cone leans 64.2° (15 of 30), 73.7° (12 of 40), 79.1° (12 of 60) | A printed cone gear's back cone leans 45° at most ([fix 1](#fixes)); no pinhole without a bore ([fix 2](#fixes)) | — |
| Hypoid gear | 3: the ring gear, the pinion with a bore, a 9-tooth spiral bevel pinion | The pinions' back cones: 74.4° and 74.5° | As the bevel | — |
| Worm | 10: defaults, with its wheel and bores, module 1 with 2 starts, module 0.5, 30° pressure angle, 3 starts on q = 5.2 at 10°, hex and keyway bores, machined, with its wheel on XZ | Every worm: flanks at 69.7–71.5°, slivers at both ends. The 30° worm could not be checked: its mesh was over SolidCraft's 16384 triangles for a plugin | A printed worm is two halves, each lying on its cut along the axis, its ends chamfered at 45° ([fix 3](#fixes)) | A worm too short for both chamfers (under four times the thread's depth) keeps flat ends and their slivers; one whose core has no room for pins (module 1 and under, at q = 10) is glued without them |
| Worm wheel | 3: defaults, a bore and hub for 2 starts, 3 starts on q = 6 | Nothing | — | It has no throat to check: OmiGears' wheel is a helical gear (its reply says so), its teeth leaning at the lead angle |
| Cycloidal gear | 2: defaults, bored pair | Nothing | — | — |
| Planetary gear set | 2: defaults, bores and 4 planets | Nothing | — | — |
| Planetary gearbox | 3: defaults, 2 stages with a D input and hex output, 4 stages of module 1 | Nothing | — | The output shaft prints standing on its carrier, without support. The plan's steel insert for it (6.1) is about torsion, not supports, and needs a new input: left to the gearbox work |
| Gear train | 3: defaults with plates, 4 stages bored, 1 stage without plates | Nothing | — | — |
| Cycloidal drive | 2: defaults, a 22 mm bearing bore with 6 output holes on 20 pins | Nothing | — | — |
| Cycloidal reducer | 3: defaults, a bore and a D output, 16 pins with a hex output | Nothing | — | — |
| Timing pulley | 11: GT2 2 mm with both flanges, the lower one with a hub, none at 40 teeth, on XZ with a hub; GT2 3 mm with a hub; HTD 3M and 5M; T2.5, T5, XL; MXL at 12 teeth | GT2 2 mm: walls 0.4 mm (errors) between the grooves; MXL: 0.29 mm (error); GT2 3 mm 0.73 and HTD 3M 0.6 (warnings). The sloped upper flange prints | The reply warns when the teeth are thinner than two lines ([fix 4](#fixes)) | The thin teeth: the belt's grooves set them, and a printed groove needs its room. A finer nozzle prints them solid |
| Chain sprocket | 4: defaults, a bicycle chainring with a hub, 04B at 9 teeth, 06B at 6 | Nothing | — | — |
| Ratchet and pawl | 4: defaults, clockwise with a hub, 28 and 35 teeth | 200 teeth round 120 mm, and 45 round 50: the run failed, before the check. Once that was refused, 39 teeth round 50 mm left the pawl's tip 0.15 mm thick at its heel (error) | A pawl whose arm would cross itself is refused before anything is built, and a printed one says when its tip is thinner than two lines ([fix 5](#fixes)) | The thin tip of a pawl in many small teeth (under one line from 29 teeth round 50 mm): the teeth set it; the reply warns |
| Geneva drive | 5: defaults, 3, 12 and 4 slots, bored, on YZ | Nothing | — | — |

## Tooth flanks

Gear teeth were expected to overhang within the limit; each kind was judged by its geometry, then
measured by the check on every triangle of every flank, at the extreme inputs the forms take:

- **Straight teeth** (spur, internal, rack, cycloidal, planetary, gearbox and train gears, sprockets,
  pulleys, ratchets, Geneva wheels) are extruded square to the face they print on: their flanks,
  fillets and lands are vertical, 0°. A crowned spur's flanks lean by the crowning's slope, under
  5° at the largest crowning the form takes (0.1 × module).
- **Helical, herringbone and worm-wheel teeth** are involute helicoids, whose normal makes the
  base helix angle with the face, everywhere on the flank: tan β_b = tan β · cos α_t. At the form's
  largest helix, 45°, with a 20° pressure angle, that is 41.6° from vertical, under 46.4°; a
  larger pressure angle leans them less (35.4° at 35°). A herringbone's halves lean the same,
  each the other way. A worm wheel's helix is the worm's lead angle, at most 30°.
- **Bevel and hypoid teeth** stand on the back face with the cone's apex above; their flanks run
  up towards the apex and lean well within the limit at every pitch angle checked (12:40 to 60:12,
  and the hypoid's spiral teeth). What overhung on the pinions was the back cone, not the teeth.
- **The worm's thread** was the one flank that overhung: in its axial section the lower flank
  slopes at the pressure angle from the radius, so standing on an end it faces down at 90° less
  that, 70° at 20° and still 60° at the form's largest, 30. A larger pressure angle cannot fix it.
  Lying on a cut through the axis, a flank leans furthest beside the cut: atan(tan γ_r · cos α)
  from vertical, γ_r the lead angle at the radius r, largest at the root. That is 7° on the
  default worm; at the form's extreme (3 starts on q = 5.2, which the 30° limit on the lead
  angle allows, and a 10° pressure angle) the check measured 46.5–46.7° on strips 0.05–0.15 mm
  wide by the root, which it rates as small overhangs that print (warnings).

The check found no flank past the limit on any case but the worm's, before and after.

## Fixes

Each is a commit on `omigears-audit`, with unit tests (`cargo test`), and the host cases it
changes rewritten (`plugins/omigears/tools/make_plugin_tests.py`).

1. **A printed cone gear's back cone leans 45° at most.** The back cone is square to the pitch
   cone, so it leans 90° less the pitch angle: past 45° on every gear with fewer teeth than its
   mate. `omicore::gear::Blank::printable` turns it to 45° about the blank's corner beyond the
   heel's tips: the teeth keep their whole face and run on at the roots behind the heel, where the
   mate has no teeth, down to a larger back face. SolidCraft finds no interference between the
   two gears of a 30:15 or a 12:40 pair, as built and turned through a tooth. Only for printed
   parts (`Fit::made_by_printing`: 3D printing or Custom); a machined gear keeps the standard back
   cone.
2. **No pinhole along a cone gear without a bore.** The blank was turned from the bore's reach,
   which counts the fit's clearance even when there is no bore: every printed bevel and hypoid
   gear without one had a 0.35 mm hole through it.
3. **A printed worm is two halves, lying on their cut.** The worm's component holds two bodies,
   `… half 1` and `… half 2`, each the whole worm (core, thread) turned to its length over half a
   turn about its axis, its print face the cut. Its bore lies flat too, so it is
   `omicore::bore::Bore::lying_outline`: a teardrop either way up (pointed under 5 mm, flat-topped
   from 5 mm, round at 3 mm or less), a D's and a double D's flats kept as flat roofs, a keyway's
   slot kept with 45° shoulders, a hexagon with a flat on top, a square turned 45°. Two pieces of
   1.75 mm filament in holes square to the cut, a quarter of the length in from each end and either
   side of the bore (so the halves go together one way only), their ends 90° cones, line the
   halves up where the core has room; the reply's `printed` section says how long to cut them, and
   to glue the halves. Both ends of every worm, printed or not, are chamfered at 45° from just
   inside the root out past the tips, so the thread runs out to a firm edge instead of a sliver
   thinner than a layer. A bore that fits the core round but not as a teardrop is refused for a
   printed worm. A printed worm's reply notes a small module and narrow thread tips, as a gear's
   does. A machined worm stays one piece, standing on an end. Edit gear changes a printed worm in
   place, both halves (checked against the fake host: a new module); an edit that adds or loses
   its pins, or changes how it is made, rebuilds it.
4. **A printed pulley says when its teeth are thinner than two printed lines**
   (`omicore::mech::Pulley::tooth_width`, a land measured a quarter of the grooves' depth under
   the outside). GT2 2 mm and MXL pulleys have them under one line; GT2 3 mm and HTD 3M under two.
5. **A ratchet whose teeth leave the pawl no room is refused** (`Ratchet::pawl`), naming the
   teeth, before anything is built. Teeth not much higher than the pawl stands off them put its
   tip's corner past where its sides end, and an arm long enough to clear many small teeth crosses
   itself at the tip; SolidCraft made either into a body it could not lay on a print face, and the
   run failed (a printed ratchet of 45 teeth round 50 mm, a machined one of 200 round 120). Round
   50 mm, a printed pawl (0.55 mm off the teeth) now fits up to 39 teeth, a machined one (0.05 mm
   off them) up to 89. Short of crossing, such
   an arm leaves the tip nearly along the back of the tooth behind, and the tip's heel a finger
   between the two: `Pawl::neck` gives its thickness (1.7 mm on the default, 16 teeth round
   50 mm; under two printed lines from 22 teeth, under one from 29), the reply gives it as the
   pawl's `tip_mm`, and a printed ratchet warns under two lines, as a pulley does.

## The print check's false positives, for OmiPrint

None of these changed OmiGears. Branch `printcheck-accuracy` (from `batch-2`) fixes each in
OmiPrint's print check, each fix a commit with unit tests that fail without it, and host cases on
real parts in `plugins/omiprint/plugin-tests`.

1. **"+Z: it has no print face", on bodies that have one.** On a body made of several features
   (joined extrudes, a plate with a shaft, a stack of solids), `body.print_faces` names the face
   SolidCraft marked `F<n>:cap:low:<hash>` where `model.faces` names it `F<n>:start`
   (`Pulley GT2 2 mm z20`: `F4:cap:low:7413f5…` and `F4:start`). `entries/check.rs` matched the
   names exactly, found none, and stood the body as it lies, +Z up. That is right only by chance,
   for a part drawn on its own XY plane and left unturned. A Geneva drive laid on YZ was checked on
   its sides: "a round boss Ø27.3 lies 90° from upright", round holes Ø28 "lying", faces at 60°,
   none of them there with the parts on their print faces. Bodies: every pulley, the ratchet and
   its pawl, the Geneva driver and wheel, the gearbox's output and carriers, the reducer's
   eccentric and output, a rack, a 6-tooth sprocket. **Fixed:** `d33c24a` (on `batch-2`) finds a
   cap by its plane, which covers every body above; `50770da` also finds a face by the face its
   pieces are pieces of, by its index (`face:<k>`), and a side face by the plane that holds its
   sketch line (OmiWheels' track link, `F4:side:l4`), and says when a print face is lost. In the
   last run the check stood all 151 bodies on their print faces itself. `tools/print_audit.py`
   still lays a body on its print face (its joints deleted first, or they hold it where it was)
   should the check not find it.
2. **A zero-width gap at an inside corner** (`worm-pa30`, `Worm m2 x1 RH half 1`): "a gap of 0 mm,
   narrower than the print-in-place gap", 0.02 mm² where a thread's flank meets the end chamfer.
   The rays of the walls-and-gaps pass leave one face and meet the other across the corner at no
   distance; a corner is not a gap that fuses. **Fixed** (`591afc3`): faces under 0.01 mm apart
   meet, a space that closes to an inside corner is no gap, and a gap of a speck's area (0.01 mm²)
   is none.
3. **A body too detailed to check fails the whole check** (before fix 3, the 30° worm whole): "mesh
   exceeds the plugin transfer budget: 19810 triangles, at most 16384". SolidCraft answers
   `model.mesh` over its budget with an invalid-parameters error that ends the plugin's run (as
   it does `body.print_face` with no face at its point), so `read_mesh`'s coarser retries never
   ran. **Fixed** (`2d7271e`): the check reads each body's counts first (`inspect.measure`) and
   asks only for meshes that fit, coarse first, then finer while the last mesh's count says the
   next fits; a body read coarser than its finest says so, with the chord, and one too detailed to
   mesh at all is listed as not checked while the others are checked.
4. **Thin teeth it missed** (false negatives, not false positives): a 64P spur of 40 teeth
   (`Spur gear z40 64P`), its teeth about 0.6 mm thick at the pitch circle and 0.2 mm at the tips,
   showed no thin wall at all, and the module 0.5 spur's thinnest was 0.77 mm, its tips 0.26 mm
   wide. The walls pass cast from at most the 6000 largest triangles, each from its middle only,
   which on a tooth's flank lies well below the tip, and took a wall to be between faces within
   25° of opposite, which a tooth's flanks are not (130–160° apart). **Fixed** (`8e1ba48`): a wall
   whose sides close in, as a tooth's flanks do, is thin where it ends in a land narrower than the
   limit, and every triangle is cast from, the longest from three more points. The 64P spur's teeth
   are now 0.32 mm thick towards their tips and the internal gear's 64P pinion's 0.31 mm (errors),
   the module 0.5 spur's 0.44 mm (a warning). Casting from so much more of the surface found two
   false positives of its own, both fixed: a knife edge where an end chamfer grazes the steepest
   worm's thread, "a wall 0 mm thick" (`bb77b48`: faces under 0.01 mm apart meet), and rays from a
   worm's thread flank by its root, through the core's corner, to its end face, 0.26–0.53 mm on
   the module 0.5, module 1 and 30° worms (`397891e`: a wall is thin both ways).

## What is left

- **Outside OmiGears, the same check on OmiWheels' hubs** ([#103](https://github.com/omigamedev/omicore/issues/103)):
  the 24 mm clamping hub with a double-D bore has a 90° ledge on the bed. It has 2 errors on
  0.2 mm layers and 1 on 0.28 mm or at a 35° limit, the same as main. The hole's round mouth
  lies far outside the D's flats, and SolidCraft's tapered extrude takes no corner where an arc
  meets a line, so the mouth cannot follow the D the way a hexagon or square bore's now does.
- **Fine pulleys' teeth** (GT2 2 mm, MXL; GT2 3 mm and HTD 3M as warnings): set by the belt, and
  thinned by the room a printed groove needs. The reply says so; a 0.25 mm nozzle prints them.
- **A pawl's thin tip in many small teeth** (under one line from 29 teeth round 50 mm, under two
  from 22): its heel follows the back of the tooth behind, and the arm that clears the teeth runs
  along it. The reply says so; fewer, higher teeth or a larger wheel thicken it. The finger is the
  ramp that lifts the pawl, not the face that holds the load.
- **Short worms** (under four times the thread's depth, about 3 leads) keep flat ends, so their
  thread's run-out slivers stay; **worms with little core** (module 1 and under, at q = 10) have no
  room for pins and are glued along a rod through the bore, or by eye.
- **Small teeth** (module under 1, 64P, a module 0.5 worm) print, with walls under two lines, and
  64P teeth under one towards their tips (errors, now that the print check finds them): the spur's
  and the worm's replies say a module that small suits a finer nozzle, and how wide the tips are.
  The internal gear's reply, which said nothing of its 64P pinion's small teeth, now says the same
  of its ring and pinion, the narrower tips the ones it gives.
- **The gearbox's output shaft**: it prints standing on its carrier without support; making a steel
  insert its default (the plan, 6.1) is about strength in torsion and adds an input, so it is left
  to the gearbox work.
- **The worm wheel's throat and crowned spurs**, which the issue asked to check: the wheel has no
  throat (it is a helical gear), and the most a crowned spur's flanks lean is under 5°.
- **For omicore:** SolidCraft 0.51.2 ends a plugin's run when `body.print_face` finds no face at its
  point (an invalid-parameters error), so `Run::print_face`'s path that warns and makes the part
  all the same never runs for it: the ratchets above failed rather than warned. A print face's
  point off its part fails the whole run, so the unit tests that check each point against what the
  part drew are what keeps that from happening.

## Repeating it

```bash
./build.sh --plugin omigears
./build.sh --plugin omiprint
python tools/print_audit.py            # every case; or name some: python tools/print_audit.py 'worm*'
```

SolidCraft's `plugin test` runs one plugin's entry a case, so the check of one plugin's output by
another is this script, not host cases. It installs both built zips into a scratch plugins folder of
its own (never SolidCraft's), runs each case's entry in a new headless design, then the print check
on the bodies the reply lists, standing on their marked print faces. It checks that every body was
marked, and that the check stood it on the face OmiGears marked (each part drawn on its own XY,
its print face on the bottom; a printed worm's halves on their cut); a body the check could not find
the face of would be laid on it and checked again. Its `ACCEPTED` list holds the errors above that
it lets pass, each with its reason. It exits 1 on any other error, or a case that fails to run;
`--json` writes every reply and finding.

The run before the print check was fixed, on `omigears-audit` with `batch-2` merged: 84 of 84 cases
printed without support. Its errors were the GT2 2 mm pulleys' lands (0.4 mm, three cases) and the
MXL pulley's (0.29 mm), the 35-tooth ratchet's pawl tip (0.26 mm), the zero-width gap on the 30°
worm, and the machined worm, which is not printed; three bodies the check could not find the print
face of (a pulley on XZ and a Geneva drive on YZ) were laid on it by the script.

The last run, on `printcheck-accuracy` with the print check fixed: 84 of 84 cases print without
support, and the check stood all 151 bodies on their print faces itself. Its errors are those
`ACCEPTED` lists: the GT2 2 mm pulleys' lands (0.37 mm, three cases) and the MXL pulley's
(0.27 mm), the 64P spur's teeth (0.32 mm) and the internal gear's 64P pinion's (0.31 mm), the
35-tooth ratchet's pawl tip (0.19–0.22 mm), and the machined worm. No gap is left. Cast from every
triangle, thin parts read a little thinner than before, and more tooth tips under two lines are
found. Its warnings: the teeth of module 0.5 and 0.8 gears (0.44 and 0.81 mm), of the 64P internal
gear (0.47 mm), of the 60:12 bevel pair (0.68–0.75 mm) and of the hypoid pinion (0.71 mm); a module
0.5 worm's thread (0.47 mm) and the steepest worm's (0.59–0.73 mm), with three small overhangs at
one end of it (48.5–75.1°, reaching under 0.01 mm out, as the print check before its fixes reads
the same mesh); the GT2 2 mm (40 teeth), GT2 3 mm, HTD 3M and T2.5 pulleys' lands (0.46–0.77 mm);
the 9-tooth 04B sprocket's teeth (0.68 mm); and the pawl tips of the 28-tooth and the 30-tooth
ratchets (0.49–0.73 mm).
