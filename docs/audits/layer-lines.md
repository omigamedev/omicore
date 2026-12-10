# Layer lines: the audit

The owner's rule: "In every piece make sure layer lines weakness are taken into consideration."

A printed part is a stack of welded layers. It is strong along a layer and weak across them. This
audit covers every printed body of every Omi plugin:
- how the body stands on the bed;
- its main loads, and which way each runs against its layers;
- a verdict: **strong**, **weak but mitigated** (and how), or **weak**;
- the fix proposed, and what it costs.

The rule itself is in the plan, [section 5.3](../vehicle-parts-plan.md#53-layer-lines). No
generator's geometry or print orientation changed in this work. The fixes below are proposals,
scheduled one by one. OmiDrive's, OmiWheels' and OmiGears' have since landed or been accepted:
see [OmiDrive's table](#omidrive-declared-in-code) and [its accepted list](#omidrive-its-accepted-list),
[OmiWheels'](#omiwheels-declared-in-code) and [OmiGears'](#omigears-declared-in-code).

## The design

Two checks run, one that knows the loads and one that does not.

**1. Declared grain (omicore `grain`, wired end to end in OmiChassis, OmiDrive, OmiWheels, OmiGears
and OmiPower).**

Each entry declares the main service loads of each printed body once its print face is marked:

```rust
run.layers(ctx.grain("standing on its base")
    .load(grain::bend("the ears", grain::Z))
    .load(grain::press("the pin's holes", grain::X)));
```

- **The load.** Each load has a kind, an axis in the body's own frame and a name. The kinds are
  pull, bend, snap, shear, twist, hoop, thread and press.
- **Mitigation.** A load may carry one, with its reason:
  - `.steel(..)`: steel through the layers;
  - `.clamped(..)`: a screw squeezes the layers together;
  - `.sized(..)`: the section is made for it.
- **Up.** The body's up is +Z, as every OmiChassis part is drawn. A part drawn otherwise gives
  `.up(..)`.
- **The judgement.** `grain::judge` is a pure function. It finds how far the load's axis rises out
  of the layers. Lying means within 30° of the layer plane, standing means within 30° of upright,
  and anything between is judged by its worse case. It then calls the load strong, mitigated or
  weak, with a reason. A weak line quotes the share of strength kept across the layers in the
  profile's material (`grain::across`), for example "about 0.46 of the strength along them in
  PETG".
- **The reply.** `Run::finish` writes `layer_lines` as `[{body, on, strong, mitigated, weak}]`. Each weak
  load that nothing mitigates is also a line in `warnings`, as `"<body>: <line>"`.
- **The sweep test.** `every_printed_body_declares_its_loads_and_none_is_weak_unless_accepted`
  runs every entry's defaults and every host case's inputs, at their scale and printer.
  - It fails on a printed body (one in `print_faces`) with no declaration.
  - It fails on a weak load not on `ACCEPTED_WEAK`. Each entry there is a body, the start of its
    line, and its reason: the number of its fix below.
  - It fails on an acceptance that no run needs any more, so each fix that lands takes its line
    off the list.

**2. The neck check (OmiPrint's print check, no declarations).**

- **What it does.** It slices each body as it stands, at most 120 slices, a layer apart or more.
  A run of many bodies shares them out as it shares the walls pass's points (at least 24 a body).
  A slice that meets only the same upright faces as the one below is skipped: it is the same
  section under less.
  Each slice is cut into islands: an outer loop with the holes inside it. For each island it
  measures:
  - the area;
  - the least second moment about an axis through the centre;
  - how far the edge is from that axis;
  - the thickness across that axis, √(12 I / A);
  - the height of what stands over it, its stack: the islands in the slice above that it goes on
    into (sharing at least half of the smaller's cells, on a 64 by 64 grid over the bed, a cell
    either way), then theirs, and so on, while nothing from outside merges in and the whole's
    centre moves no further than a 60° lean would move it.
    - A post leaning over carries its whole height: one leaning 0° to 45° warns.
    - A plate split round a hole or a window still carries the plate over it.
    - A coil's wire runs round far faster than it rises, so its stack stops within a turn.
    - A stack stops where its island merges with another. The webs beside a window near the bed
      carry only the window's height, and the block over them is judged as its own section.
- **What counts as a neck.** An island over which at least its own thickness stands. A stub
  shorter than it is thick shears rather than bends. The bottom of a body growing up from an edge
  or a corner on the bed (a lying cylinder, a U-joint cross on its corner) is no neck: nothing as
  thick is under it, and it is thicker over it.
- **The weakest neck.** The neck that takes the least push at the top of what stands over it,
  I / (c · H). Each body's line in the reply gives it as `neck`, with these fields:
  - its height above the bed;
  - its area and thickness;
  - the height it carries;
  - its slenderness;
  - whether it warns;
  - a rough breaking push and pull in the profile's material: `grain::along` (a rounded strength
    along the layers) × `grain::across` × the section's modulus or area. The reply says the force
    is rough.
- **The warning.** A neck is a warning (kind `neck`) when what stands over it is at least
  **8 times its thickness** and **12 mm or taller**. The warning shows the most slender such neck,
  with four fixes: turn it, put steel through it, thicken and fillet it, split it. The reply's
  `neck` is that one when it warns, the weakest otherwise. Test pieces (the printer's probes) are
  not judged, nor Split's pieces (its `necks` pass is off).
- **Cost.** It makes no host calls: it works on the mesh the check already reads. On a cone of
  8000 triangles whose every slice differs, the worst case, it takes 48 ms of the check's 275
  (native). The first version cost more than that, and ran OmiDrive's portal axle (17 bodies) out
  of its 10 billion fuel; the version on this branch shares its slices and does not.
- **Thresholds.** They were set so that ordinary parts stay quiet; [the fleet run](#the-neck-check-on-the-fleet)
  shows what they flag.
  - The **8 thicknesses** pass a 3 mm leg up to 24 mm tall, a 5 mm pin up to 35 mm, and every
    gear, hub, cup, tube and box wall (a closed ring is thick across every axis).
  - They flag what the declared audit calls weak by its shape: a standing shaft, a tall single
    plate, a post.
  - The **12 mm** keeps out pins and lugs a few millimetres tall, which are no lever.

## The rule, in short

| Load | Strong | Weak |
|---|---|---|
| Pull, bending, snap-fit flex, torsion, shear | the axis lying in the layers | the axis standing across them |
| Hoop (a bore pushed open), thread pull-out, a press fit bursting a boss | the axis standing (the ring in whole lines) | the axis lying (the ring cut by layers) |
| Compression | either | — |

### The derating factors

The share of strength kept across the layers:

| Material | Share | Source |
|---|---|---|
| PLA | 0.55 | CNC Kitchen's standing hooks |
| PETG | 0.46 | CNC Kitchen's standing hooks |
| ASA | 0.29 | CNC Kitchen's standing hooks, no enclosure |
| ABS | 0.29 | taken as ASA's |
| PA-CF | 0.51 | Bambu Lab PAHT-CF datasheet: bending 140 / 68 MPa (0.49), tensile 88 / 64 (0.73); specimens annealed |
| PA, PC | 0.5 | assumed |
| TPU | none | its layers bond well |

TPU makes no load weak by its layers, but a load declared short of what it carries (`short`) is
weak in TPU as in any material: before #93 the TPU rule came first and called it strong.

### Research behind them

The sources below were checked for this audit. Each is marked by how far it was read: opened in
full, the abstract only, or a search snippet only.

- **Duty et al., Additive Manufacturing 27 (2019), OSTI 1808415.** Opened.
  - Solid PLA: 38.9 MPa in X, 26.1 MPa in Z (0.67).
  - Its literature table: ABS Z/X 0.21–0.53, and PLA losing 33–57%. "A 50–75% drop is common."
  - Its z-pins are printed PLA in sparse infill, not steel. They gave 3.5× in Z at 35% infill.
- **Manufacturer datasheets** (opened) are best cases: fan off, 100% infill, annealed.
  - Bambu PLA Basic: tensile 0.90, bending 0.89, impact 0.52.
  - Bambu ABS: tensile 0.78, bending 0.66, impact 0.19.
  - Bambu TPU 95A: 0.78.
  - Polymaker PolyLite PETG: 0.84 with the fan off. An older sheet gave 0.42 (snippet only).
- **Prusament interlayer adhesion** (opened): PETG 18 against 47 MPa (0.38), PC Blend 21 against
  63 MPa (0.33). Prusa's "vertical xz" bars are printed on edge, not across layers.
- **Shear across layers, PLA** (Gonabadi 2020, snippet only): 36 against 18 MPa (0.5).
- **Process** (Kuznetsov 2018, opened):
  - Going from 0.06 to 0.4 mm layers cut strength across them by 74%.
  - A 0.8 mm line on 0.2 mm layers added 31%.
  - Below a nozzle-to-layer ratio of about 1.6, breaks move to the layer interface.
- **Temperature, ABS:** +38% from 220 to 240 °C (Aliheidari, abstract). An optimum at 231 °C
  (Foppiano, abstract).
- **Cooling, PLA:** changed strength up to 4× (Lee & Liu, snippet only).
- **Fatigue across layers is the shortest every time.**
  - ABS: 39 cycles upright against 290 flat and 1592 on edge (PMC11509694, opened).
  - Ultem: about half in Z.
  - PC: at least 50% longer in Y than in Z.
- **Inserts in PLA+** (Appl. Sci. 2024, opened): 301–1080 N by type and infill. Orientation was
  not tested.
- **Snap fits:** a cantilever built along Z is rated "poor" (Klahn et al., Procedia CIRP 2016,
  opened).
- **Torsion:** weakest with the layers square to the shaft (snippet only).

**Could not be found or opened:**
- pull-out by orientation, for inserts or for screws in pilots;
- burst or hoop data for printed rings;
- short-beam shear numbers;
- S-N data normalised per orientation;
- PMC and Springer full texts behind bot checks (except PMC11509694, read through EuropePMC);
- Polymaker's V5.4 PDFs, which returned 404.

## Weak parts, most likely to break first

Across the fleet. This ranks the weak loads that nothing mitigates, by load and by how often the
part takes it. A fix is a proposal, with its cost.

| # | Plugin | Part | Why | Proposed fix (cost) |
|---|---|---|---|---|
| 1 | OmiDrive | Axle link lugs (3 mm plates, the 4-link fin, the panhard plate) | Cantilevers standing out of the split face. Landing, traction and braking bend them across the layers, roughly 90 N to crack a lower lug. | **Done in OmiDrive**: the lug's sides flare at 45° into the tube and the bosses (stopping short of the upper half's screw heads), its plate thickened until its root carries across the layers what the plain plate carried along them (3 to 3.4 mm at 1/10 in PETG, under 0.5 g a lug), its hole three lines of wall each side; the 4-link fin through-bolted (an M3 rod and two nylock nuts) instead of screws in pilots |
| 2 | OmiWheels | Track guide horns | Fins standing up (4 mm, 1.7 mm on narrow tracks) pushed sideways in every skid-steer turn | **Done in OmiWheels**: each horn's inner root flares at 45° (the overhang limit when less), as little as lets its weakest section across the layers take what the plain horn's root took along them (3.2 mm at 1/10, 2.3 at 1/16 to 1/32; about 0.06 g a link), on the outer band and rising at most 0.7 of the horn; where the band or the wheels leave too little room the horn is made a little thicker (2 to 2.4 mm on a 20 mm track). The idler's and road wheels' rims are chamfered to match, so the fit is unchanged; no host call more (one fewer). A flare is a line wide or none; where a sprocket's hub stands past the horns, they are shorter, their tips 0.5 mm clear of it. Snap links' horns, on their arms, have no room: accepted |
| 3 | OmiChassis | Arm mount ears (OmiChassis 1) | Every suspension load bends them off the base, across the layers | **Sized to match the part printed along its layers, where there is room (OmiChassis)**: each ear flares at its root, beside it in front and behind and out on its outer face, as far up as each height needs, rated on the section built: the ear, its flares and the pin's slot, only where the base or a pad under the flares stands at the root (1.00 times at 1/10 in PETG: 0.9 mm behind and 2.9 mm out; PLA 1.8 out, 1.01; ASA 5.5 in front, 0.9 behind, 1.5 out, 1.03). Every flare and pad reaches a printed line or more, or none: each reach is rounded up to 0.1 mm, and one under a line is dropped and the rest sized again (the default's 0.012 mm front flare and its pad 0.012 mm past the base are gone; 1.026 with them, 1.00 without). A front flare past the base's edge stands on the pad's ledge, which is counted whole, as though it held the flare as firmly as the base: the reply says so with the distance past the edge and the ledge's length (ASA 1/10: 5.5 mm on a 5.5 mm ledge; PETG upper 1/16: 4 on 5.6; 1/28: 5.3 on 5.3). The flares stay the print gap clear of the arm swung ±30°, of the grid screws' heads and of the pin's head, clip or nut; a pad carries a flare past the base's rounded end, its ledge no longer than it is wide, and its slope over the ear ends in a top two lines wide, where it stands past the arch on its own (a 0.14 mm wall on the steep pin's mount otherwise). None in TPU. The default mount grows from 2.43 to 2.64 cm³ and from 40 to 44.4 mm along the pin, its pads 2.2 mm past each end of the base (1/8: 1; 1/12: 3; 1/16: 1.15; 1/28: 2.5, in PETG), which the reply now gives (`length_mm`, `base_length_mm`, `pads_past_base_mm` and a note); its holes and the grid's are where they were, and a mount recorded on main gets its pads on its next edit. Kept inside the base's footprint (no out flare) the default would carry 0.77 in PETG, 0.93 PLA, 0.49 ASA (0.51 PETG with no front ledge either), well short of 1, so the pads stay. The arm's run takes 57 host calls at its most (49 on main); its fuel at most 2.66e9 of the 1e10 allowed (an 8 mm steel pin turned 15° and tilted −15° at 1/8 in PLA, host case `arm-heavy-steel-pin`; the reviewer's `yaw 15, pitch 15, spacing 120` at 1/12 ASA takes 0.86e9, case `arm-heavy-swung`), found by timing about 700 inputs natively over scale, material, type, yaw, pitch, spacing, thickness, pin and grid and measuring the slowest in the host. Before the mount kept only the swung arm's points over it, that 8 mm pin ran out of the plugin's 64 MiB. Turning the mount was ruled out: its ears' holes would stand and the base would leave the bed. Short where the arm swings or the screw heads crowd the ear: a pin turned 5° to 15° at 1/12 and 1/16 (0.41 to 0.93), turned 15° at 1/8 (0.42 to 0.79) and in ASA at 1/24 and 1/28 (0.99, 0.92); the toy grid at 1/12 and 1/18 (0.46 to 0.88); an upper arm in ASA from 1/16 down (0.77 to 0.87) and at 1/18 in PLA (0.99); a pin turned 15° in a 60 mm mount stands its ear past the base, uncounted: accepted, each by its case |
| 4 | OmiGears | Planetary-gearbox and cycloidal-reducer printed output shafts | They stand on the carrier and take the full output torque and bending across the layers | **Done in OmiGears**: **Output: Steel shaft in a hub** is the default, a D shaft by default. The bore runs from a floor of whole layers (1 mm, two layers at least) up through the plate and a hub as tall as the shaft is thick, so the shaft bears on the floor and at the hub's top. A D, hex or square shaft keys itself and a set screw onto its flat, through an ISO 4032 nut dropped into a slot from the hub's top, holds it along its axis (where the nut has no room the screw taps the hub: accepted; where neither fits, a warning says to glue it or add a collar); a round one is pressed and glued, only the glue turning it: accepted, with a warning giving the share of the plastic's shear strength the glue must hold (0.32 for the defaults). The hub is twice the shaft (or the shaft and 6 mm, or what the nut needs) and grows until it carries across its layers what a printed shaft of its size carries along them, twisted, and bent at its root, which a load at the shaft's end bends (L + d) h / (d L) times as hard as a printed shaft's (1.27 for the defaults): 18.6 mm, 5.5 and 4.3 times for the default 8 mm D shaft in PETG, short of the pins' holes. A bought shaft (26 mm for the defaults), a set screw and a nut, and six host calls more. Where the hub is held smaller by the pins' holes (48P) it is accepted; where not even three lines round the bore fit (64P) the shaft is printed, with a warning: accepted. **Output: Printed shaft** keeps OmiGears 0.51's, written into older records with their round shape: accepted. The pins' holds (the plate's press depth against the pin's overhang) are sized against what the planets' teeth or the output push them with, whichever is less (1.5 times for the defaults); short of it (small modules, outputs of 12 mm and more, a long face): accepted |
| 5 | OmiChassis | Snap cups' fingers: rod ends, links, tie rods, drag links, arms, shock ends (OmiChassis 5) | Each finger flexes standing across the layers as the ball goes in, and holds it by its lip | The screwed ring (already an option) as the default on loaded joints, or a lip ring printed flat |
| 6 | OmiDrive | Dogbone cups: the default outdrive of the differential and gearbox, the axle stub's cup, the coupling | Two prongs about 2.25 mm thick stand along the axis; every power pulse bends them | **Done in OmiDrive**: the cup grows until the prongs, bent across the layers, break no sooner than the printed bone does along them (the default 1/10 cup is already there; 1/8 21 to 21.5 mm, 1/5 31.5 to 33 mm) |
| 7 | OmiChassis | C-hub jaws (OmiChassis 4) | They stand on the spine, and cornering pulls them off it | **Top jaw sized to match the part printed along its layers (OmiChassis)**: one wing, on the side across the kingpin away from the steering arm, as thick as the jaw, as far out and up as the plain jaw (3.6 by 8.76 mm) printed along its layers needs, pushed at the kingpin 14.77 mm over the spine, on a foot that widens the spine under it and runs along the kingpin from the jaw towards the camber stud's seat at least as far as the wing reaches past the spine, so that by the mount's ledge rule it is a ledge, not a tongue. No further out than that foot can run, to the spine's end past the stud's seat (11.6 to 12.6 mm): an ASA wing that needed 21.5 mm at 1/10 now stops at 11.9 and reads 0.68. Sized down in proportion where the arm's ball, its stud, the tie rod's cup, the tie rod or the wheel, swept through ± the lock, would come within the print gap; the other side where that leaves more. The wheel is OmiWheels' buggy wheel for the knuckle's diameter (at 1/10 a 55.9 mm bead seat, a 30 mm rim with 1.4 mm walls, a 35 mm tire with flat sidewalls, its hub's face at the offset): with the tie rod behind, the tire's inner side swings in over the wing towards the lock. Found by the same sweep (issue 97): with the tie rod behind, the plain top jaw came within the print gap of the tie rod's cup from 13° of steer, 2.45 mm into it at the 30° lock (1/10, the tie rod modelled level). **The C-hub is relieved on the arm's side**: at each height every 0.5 mm from its bed up the top jaw, the first line in from its side, sampled every 0.25 mm across and along the kingpin, that the arm's ball, its stud, the tie rod's cup and the tie rod, swept a degree at a time to either lock, pass the print gap clear; kept at the nearest of a height and its neighbours, no nearer than the kingpin's line in the spine nor half the jaw's width past it in the jaw, two printed lines beside the kingpin's hole from half the jaw's width under it, whole across by the kingpin's height, and leaning no more than 45° either way. The top jaw's leg is set over on the wing's side by as much as the relief bites, height by height, as far as stays clear of the wheel and the arm's parts, growing out no faster than 45°; where the bite low on the leg, which the set-over cannot reach on the spine's top, leaves the jaw short, the wing grows a quarter millimetre at a time (searched by halves) as far as its foot runs and it stays clear. Default (PETG, tie rod behind, 1/10): kept 1.13 mm from the kingpin's line, the leg set over 3.25 mm, the wing 8.3 mm out and 6.4 up; the top jaw rated 0.765 of the plain jaw (PLA 0.908, ASA 0.482), short with the relief's reason, by case (27 entries). **A kingpin knuckle's arm from the scale is the scale's** (15 mm at 1/10, the rack's and a ball-stud knuckle's), so that the knuckle and the rack from the scale go together through the whole 30° lock down to 1/12 (tested at every scale); it is lengthened only where caster or lock need more (13 mm at 20° of caster from 1/12 down; at 1/10, 15.5 mm at 20° with the tie rod behind), and never so far that its ball or cup comes within the gap of the wheel's rim where the scale's arm does not. From 1/16 down the arm's ball, cup and tie rod (which do not scale) meet the C-hub even straight on with the scale's arm (0.46 mm into it at 1/16, 3.26 at 1/28), so it is lengthened to 10.5 mm (10 at 1/16 with the tie rod in front): the knuckle's reply and the rack's give that arm, which the rack is then to be given (or ball-stud knuckles used); the bellcranks' 12 mm arm from 1/16 down is kept by a kingpin knuckle given it. Where the relief for the lock asked would leave the top jaw under half the plain jaw or the camber stud's seat under two lines of wall, or no arm from the scale up to twice its length (or 25 mm) clears with a relief that does neither, **the lock is limited**: searched down a ladder five degrees a step from the lock asked, then up a degree at a time, within a bound on the clearance work (80: a relief or a measure one, a wing eight), each lock's arm searched from where a smaller one's found its own; the lock it gives is checked again as built, and the reply says "lock limited to N° of the M° asked", why, and where the bound stopped it short that more may be possible (at 1/10: 41° of 45° in ASA on 10° of caster, 36° on 25° in PLA and PETG, 31° in ASA, 26° on 30°; with a 60° arm angle the bound stops it going down and it takes 5°). An arm given that is not clear is kept, the reply warns how far in it comes and how far it is clear, and the knuckle's revolute joint turns only that far. From 1/16 down the default arm's cup comes 1 to 8 mm into OmiWheels' rim barrel as modelled (the knuckle's parts do not scale with the wheel), and at 1/24 and 1/28 the C-hub's jaws come 1.17 and 2.28 mm into the rim's edge beside the kingpin (0.1 and 0.26 with the tie rod in front): both warned. Cost: the kingpin knuckle's run 93 to 95 host calls (68 on main); fuel 1.15e9 at the default, 6.1e9 to 6.5e9 at the heaviest limited locks found (1/10 at a 45° lock on 30° of caster and 15° of KPI, or 10° in ASA; 1/8 with a 60° arm angle; 1/28 in ASA), 4.5e9 at the heaviest that is not limited (1/8 PLA, a 45° lock on 30° of caster, 15° of KPI and a 25° arm angle). The rack's run plans a kingpin knuckle's arm for its note: 2.4e9 at 1/10, 2.7e9 at 1/16, 5.0e9 at 1/28. Turning the C-hub stands its kingpin's holes; a screw down a 3.6 mm jaw would leave no wall. Accepted: the top jaw where the relief bites (with the tie rod behind: PLA 0.84 to 0.97, PETG 0.7 to 0.98, ASA 0.44 to 0.62), where an ASA wing with the tie rod in front reaches as far as its foot can run (0.64 to 0.7), at a 45° lock with 30° caster (0.77) and, unwinged, with the steering arm swung 60° back at a 45° lock (the material's share), the bottom jaw (its wing would meet the lower arm's clevis lugs), and the jaws' sides beside the kingpin's hole pulled towards the wheel across their layers (the material's share, 0.46 in PETG). Its kingpin bore keeps three lines of wall (1.26 mm) where its thickness is automatic: 1.20 before at 1/16 and 1/18 |
| 8 | OmiChassis | Shock tower plate (OmiChassis 3) | A 50 mm plate standing on its foot; gussets only near the foot | **Done in OmiChassis**: the tower prints on its end, its L on the bed, so the plate and the foot bend along their layers (strong); its holes are teardrops pointing up (round under 3 mm), its gussets wedges growing 45° out of the bed, the full gusset at each end (legs 5.6 mm). Its shock pilots and foot holes lie in the layers, declared as hoops with their walls: three lines or more (2.5 mm round the foot's at 1/10), but a tower without gussets at 1/16 (0.89 mm): accepted. Outer size unchanged; 10.63 to 10.37 cm³; two host calls fewer; the audit's overhang errors none. On a printer too short for the tower's width it prints lying, as before: accepted |
| 9 | OmiChassis | Body post (OmiChassis 2) | 60 mm standing; the reply already says PETG or nylon with four walls | **Sized to match the part printed along its layers, where the base leaves room (OmiChassis)**: the post prints standing and flares to its root as wide as each height needs, the clips' holes through it counted, its outline the upper hull of those widths: 7.78 mm at the root narrowing to 6 mm 46 mm up at 1/10 in PETG, 1.00 times (9.07 mm in ASA). Every clip's hole stays; the lower ones are in the flare, and the reply says a body sitting there needs its hole opened (6.93 mm at the lowest). 2.33 to 2.90 cm³; no host call more. Printing it lying was tried on the numbers: the flat a round post needs on the bed, a 45° chord 2.12 mm off its axis at 1/10, would cut 0.38 mm into the base's 5 mm grid holes, and leaves under three lines below every grid's or screw's hole at every scale (0.85 mm at most, 1/8 on screws); only a post of 13 mm would keep them. A rod through it would meet the clips' holes. Short where the base's holes leave the flare too little room: 1/18 in ASA (0.63), 1/24 and 1/28 (0.33 to 0.73), the toy grid at 1/8 (0.50 to 0.95) and at 1/10 in ASA (0.97): accepted, each by its case |
| 10 | OmiPower | Battery holder snap lips | 1.6 mm walls flex across the layers at every cell change (fatigue): 1.17 to 1.33% in AA, about 0.74% allowed in PETG | **Done in OmiPower**: the part turned in place. Slits up through the floor beside each cradle free the side walls into beams along the holder, one stretch for each cell, held by the end walls and by a floor web at each joint between cells in line: each cell's walls are a beam of their own, so the strain and the hold are the same for 1 to 4 cells in line. The strain is taken on the span the slits free; the hold is the knock at which the lips let a cell go, friction 0.2 counted (about half of it). An outer wall, its foot freed by the slit and the lip about 5 mm above its shear centre, twists as well as bends: each lip's force P twists it P e a / (G J), G = E/2.7, and the two lips' give counts e² a / (2 G J) beside the bending's 2P stiffness; the bending strains it along its layers and the twist shears it across them, G t θ / a at the stretch's nearer end, rated against the share of 20 MPa its layers hold twisted (9.2 MPa in PETG, 11 in PLA, 5.8 in ABS and ASA). Each holder's lipped stretch is chosen to take the strain, the shear and the hold with a quarter to spare where one does, else a tenth, else the stretch that spares the most; a unit test pins the hold and the shear of an AA against the beam worked by hand. With coil springs in PETG: 2 AA side by side (printed springs) 0.73% of 1.6%, 38.6 g, 2.9 MPa; AA in line 0.53%, 26.4 g, 2 MPa; C 0.79%, 26 g, 6 MPa; 21700 0.9%, 27.1 g, 6.2 MPa. Side walls too thin for the lips to fit grow by tenths up to 2.4 mm, the clamp's wall (D in line: 2.3 mm in PETG, 0.87%, 26.1 g, 6.9 MPa), the end walls, the length and the base's holes where the walls given put them; the base is as wide as the grown walls. Past 2.4 mm the walls stay and the reply warns, naming the walls that would fit, and the load is short: three D side by side in PETG and ASA (2.5 or 2.6 mm), and in PLA rows side by side of C, D and 16340 and three 16340 under a lid in ASA, where thicker walls between rows strain more and no walls fit; steep lips, TPU; accepted below |
| 11 | OmiWheels, OmiDrive, OmiChassis | Screws threaded into pilots lying in the layers: OmiWheels hub clamp, set-screw and adaptor screws (tapped by default); OmiDrive's horizontal set screws in standing hubs and cups; OmiChassis knuckles' ball-stud pilots and the hub carrier's camber stud (OmiChassis 6); OmiChassis rod ends' threaded rod hole (OmiChassis 7) | A pull tears the layers above and below the thread; tightening splits the boss along a layer | A nut: the pockets exist in OmiWheels' hubs (**Screw holds in: Nut**; the default stays tapped in OmiWheels, as recorded designs and scripts keep their raw inputs: accepted); a captive nut or insert elsewhere; a nut trap across the rod end's shank |
| 12 | OmiDrive, OmiGears | Bevel ring gears with δ above 45° (the differential's 40:13 ring, the hypoid ring) | The teeth stand within about 18° of upright | 25° pressure angle, a bigger module, PA or PETG. No orientation fixes a crown-like gear. OmiGears declares every bevel's and the hypoid gear's teeth by their pitch angle (a mitre pair's slant at 45°): accepted |
| 13 | OmiGears | Geneva driver's printed crank pin | It stands, and takes a knock at every slot entry | **Done in OmiGears**: **Driver's pin: Steel dowel** is the default, pressed up through the base, flush underneath, and through a boss on it as wide as the base reaches round the pin, so it is held 1.5 diameters deep; the wheel and the locking disc rise with the boss. The hold is sized against the printed pin of the drive's size: the hole's mouth bears along the layers (edge pressure F / (d L) · (4 + 6 a / L)) and the boss's root is bent across them, 3.7 and 6.3 times for the default 4 mm dowel, 2.2 and 2.7 for the 4-slot's 5 mm, 1.9 and 2.0 for the 3-slot's 6 mm. Where it would hold less (a large 3-slot drive) or no dowel sold fits (a crank under 7.5 mm), the automatic pin is printed, with a warning; a steel dowel asked for there is accepted. A base under half the dowel warns. Two host calls more. **Driver's pin: Printed** keeps 0.51's, written into older records: accepted |
| 14 | OmiPower | Servo mount printed ear pins (Ø1.65 micro, Ø2.85 standard) | Bent at their root layer by the servo's stall torque, its horn 10 mm out | **Accepted in OmiPower** (#85): pins are the recorded default, and a default change would move recorded designs. The reply now says the pins only locate the ears and names the servo's screws, whose pilots stand along the layers |
| 15 | OmiChassis | Servo mount posts (OmiChassis 8) | Blocks the servo's width standing on the base, bent by the servo's torque | **Sized to match the part printed along its layers (OmiChassis)**: a gusset on each post's outer face, as wide as the post, its sloping face steeper than 45°, reaching (thickness)(1 / s − 1) out at the base and lever (1 − s) up: what the plain post printed along its layers needs, pushed along Y (k) or X (k²) at the ears, the ear screws' pilots counted (8.1 mm out and 14.4 up at 1/10 in PETG, 1.00 times). The base is as much longer each way, its holes unmoved: the standard mount 54.65 mm long plain (TPU), 66.2 in PLA, 70.85 in PETG, 88.54 in ASA (13.14 to 17.44 cm³ in PETG); the micro 32.45, 39.76, 42.65, 53.92. No leaner ASA mount was built: its base stays 88.54 mm; two host calls more |
| 16 | OmiDrive | Gearbox idler journals | Printed standing even with Steel shafts on (the help text says otherwise). Half B's socket only partly holds them. | **Done in OmiDrive**: an M3 screw from half B through each idler's post and journal, free in the journal, threaded in half A's shoulder and floor, its head sunk where a length sold falls short; half B's socket 0.05 mm deeper than the journal goes in, so the screw cannot pinch the idler. Where the idlers' shaft is 4 mm or less (1/12 and smaller) the journal is too thin round an M3: accepted |
| 17 | OmiGears | Gear-train compound gear | The pinion's torque crosses the layers at its root | **Sized in OmiGears**, against its own teeth: the root ring (bore to root circle) in shear across the layers, at half the strength and the material's share, against the torque the teeth carry bent along theirs (Lewis): 5.2 times for the defaults in PETG. Few pinion teeth on a long face, a small module or ASA fall short: accepted. Steel pins through gear and pinion remain the fix for those |
| 18 | OmiPower | TT motor cradle walls | Bare 3 mm walls standing, bent by the wheel's side loads | **Done in OmiPower**: the walls are rated on the wheel's knock: a 0.4 kg car (a bound: a small TT car with its pack) knocked sideways at 20 g on the gearmotor's wheel, at the gearbox's middle, 21 MPa at the root of 3 mm walls. They stay 3 mm in PLA, PA, PA-CF and PC (27.5, 25, 44.8 and 25 MPa held), grow outward to 3.1 mm in PETG (19.7 of 20.7) and 4.1 mm in ABS and ASA (11.3 of 11.6), the screws M3 × 35 there, the grid holes where 3 mm walls put them. A heavier car is not covered: the line names the bound |
| 19 | OmiWheels | Rim barrel and lips | A 1.4 mm barrel standing with a sharp inside corner at the face | **Done in OmiWheels**: a 45° chamfer ring inside the barrel's root, 1.5 times the wall, 1.2 to 3 mm (2 mm at 1/10, about 1.2 g), at least the wall on a small rim's face, less beside the vents; the windows stop at its foot. Beside a beadlock's nut pockets or inserts it stops short, under the wall: accepted (tapped: 1.8 mm). A dish meets the barrel at 45° already. The lips' hoop stands: strong |
| 20 | OmiWheels | Track centre knuckle's press fit | The hole lies in the layers, so its hoop splits along one | **Done in OmiWheels**: the default barrel keeps three lines round the pin's loose hole (rule 4), the default pitch long enough for it (8 mm from 1/16 down, was 7; 10 mm at 1/16 with a 0.6 mm nozzle, was 8.5). A pitch typed too short for three lines keeps the barrel it had (7 mm; 9 mm at 1/8 with printed pins on a 0.2 mm nozzle, where the sprocket's hub has no room between thicker barrels): accepted. The scale's centre grows to what a typed tooth count needs on the longer pitch |
| 21 | OmiDrive | End M3 pilots in lying shafts (half-shafts, stubs, the slipper's top shaft) | 1.25 mm of wall round a screw lying in the layers | The steel shaft option, or an E-clip or cross pin |
| 22 | OmiDrive | Jaw and dog coupling jaws; telescoping slip tube (1.6 mm wall); keyed shaft's key on top; in-place U-joint pins at 45° | Roots sheared across the layers; a hoop lying; a key standing | Jaw and dog hubs **done in OmiDrive**: they grow until the jaws break no sooner than the printed shaft. The Oldham tongue with bores of 8 mm and more, the slip tube's wall typed under three lines, the key and the in-place pins are accepted |
| 23 | OmiChassis | Shock eyes at full droop (OmiChassis 9); trailing arm's shock pilots (OmiChassis 10); U channel walls (OmiChassis 11); ball studs on M2 and M2.5 (OmiChassis 12); angle brackets without gussets (OmiChassis 13) | Only full droop pulls them; light duty; small scales; the user's choice | None now for 9 to 11: accepted with their reasons. A longer set screw (12). **Sized to match the part printed along its layers** (13): the gussets reach up the standing leg as far as the plain leg printed along its layers needs, measured on the leg less its holes and the webs' section; 45° where that is enough, as on every default (4.7 times at 1/10 in PETG, its holes counted), steeper otherwise (a 1-hole lying leg under 4 rows: 24.6 mm up, 1.00 times). No host call more. Without gussets: the user's choice, accepted. A standing leg ten holes tall on a 1-hole lying leg, four wide, is short (0.88 to 0.94 in PETG, 0.55 to 0.59 in ASA): accepted, by case |
| 24 | OmiWheels, OmiPower, OmiPrint, OmiMold | Pin-drive rim hub; box walls behind lid grooves; split plate tiles on edge and glue-only seams; mold-box vent pins | Low stress or consumable | The pin-drive rim hub is sized in OmiWheels (6.7 times a printed 5 mm axle at 1/10); the rest: see their rows below |
| 25 | OmiGears | A printed worm's thread at each half's crown; a worm drawn exact with no bore; a gearbox carrier's next sun; a reducer's eccentric with no input bore | A helix stands somewhere whichever way it lies; a standing core twisted; stage torque through the sun's root; the journal's root bent by the disc | **Done in OmiGears** where it can be: the reducer's input bore is 5 mm unless given (none where the journal has no room), and its shaft runs the journal's height; the carrier's sun is sized against its teeth as the compound gear is (1.6 times, two default stages in PETG). Accepted: the crown ridges, an exact worm without a bore, a sun pushed by many planets on a long face or in ASA, an eccentric asked for with no bore |

### OmiChassis, the order of its accepted list

The sweep test's `ACCEPTED_WEAK` cites these numbers.
Two lists: `ACCEPTED_WEAK`, by body and load, for loads weak in every run; `ACCEPTED_SHORT`, by
run, body, load and the number the line gives, for loads sized in general but short in some runs.
The sweep runs every changed entry at 1/8, 1/10, 1/12, 1/16, 1/18, 1/24 and 1/28 in PLA, PETG and
ASA, and the host cases.
1. **Arm mount ears.** Flared: short, by case, where a turned pin's arm swings through the flares'
   room, where the toy grid's screw heads crowd the ear (1/12, 1/18), and an upper arm in ASA from
   1/16 down (see the table row).
2. **Body post.** Flared: short, by case, where the base's holes leave the flare too little room.
3. **Shock tower plate.** On its end: accepted only on a printer too short for its width, where it
   prints lying; its foot's holes, by case, on a tower without gussets at 1/16.
4. **C-hub jaws.** The top jaw winged away from the steering arm: short, by case, where the
   relief that lets the steering arm's parts pass bites its leg (with the tie rod behind), where an
   ASA wing reaches as far as its foot can run, and at a 45° lock with 30° caster (0.77); the
   bottom jaw and the jaws' pull towards the wheel accepted in every run.
5. **Snap cups' fingers.**
6. **Knuckle ball studs' pilots, and the hub carrier's camber stud.**
7. **Rod end's threaded hole along the shank.**
8. **Servo mount posts.** Gusseted: none accepted.
   The knuckle's kingpin bore, under three lines of wall at 1/16 and 1/18 as on main, is accepted
   by case under 6.
9. **Shock eyes at full droop.**
10. **Trailing arm's shock pilots.**
11. **U channel walls.**
12. **Ball stud's neck on M2 and M2.5.** Their set screws (M2 × 5, M2.5 × 6), half in the stud,
    end inside its neck, which runs 1.6 to 3.6 mm up. Fix: a longer set screw, or the neck as
    thick as an M3 stud's.
13. **Angle bracket's standing leg without gussets**, the user's choice. With them, the gussets
    reach as far up the leg as it needs.

Item 1 also covers the arm mount's pin holes when a steep pin's slot leaves less than three lines
of wall at their sides.

### OmiDrive, its accepted list

OmiDrive's `ACCEPTED_WEAK` cites the ranked numbers above, under issue #85.
- **11, set screws lying**: the rigid sleeve's, the jaw, dog and Oldham hubs', every dogbone and CVD
  cup's (the coupling's, the differential's, the gearbox's, the stub axle's). The set screw only
  keeps the shaft from sliding out; the D or the hex carries the torque. Fix: a captive nut or an
  insert.
- **12, steep bevels**: the differential's ring (δ about 72°), its side gears (58°) and its spiders
  (their teeth slant about 32° from the layers), in the differential, the gearbox and the axle.
- **16, the idlers' journals where their shaft is 4 mm or less (1/12 and smaller)**: the journal
  leaves less than two lines round an M3.
- **21, end pilots in lying shafts**: the half-shafts', the dead axle's stubs', the portal's wheel
  stubs' and the stub axle's hex screws.
- **22**: the Oldham tongue with bores of 8 mm and more (its width is held to the printer's
  bridge); the in-place U-joint pins and the cross ring, at 45°; the keyed shaft's key, in a plain, stepped or slip shaft (and #82);
  a plain spline's teeth, the line giving the teeth that carry of all; the slip shaft's and the
  slip tube's spline teeth, which print lying and do not bear in the layers (#82); a slip tube's wall typed under
  three lines.
- **The gearbox's posts with printed pins** (#85): Screws on runs an M3 through each into half A's
  floor.

### OmiPower, its accepted list

OmiPower's sweep runs every run in PETG and again in PLA, ABS, ASA, PA, PA-CF, PC and TPU, the
materials the printer profile offers. Its `ACCEPTED_WEAK` names each body exactly, each load's
whole words and the materials it is weak in, under #85:
- **14, the printed ear pins** of the standard and the micro servo, on posts and on a bracket, in
  every material but TPU (the standard's hold in PA-CF). They are the recorded default. The reply
  says they bend off at stall and names the screws.
- **A clamp's lips asked steeper than its walls take**, keyed on the angle asked (the sweep's
  15° to 45°), every motor the clamp holds, in every material but TPU. Left to it (`lips` -1, the
  default), a clamp takes the steepest lips up to 20° whose walls, 1.6 mm or more, take the snap
  and the knock: 20° in PETG, PA and PA-CF, 17° or 18° in PLA, 16° to 18° in PC, 14° to 17° in
  ABS and ASA, and no default clamp is weak in any material. Records of format 5 or less whose
  lips were left out keep the 20° they had (OmiPower's `older`, omicore's format 6).
- **A battery holder's side walls**, flexed out by its lips or twisted as they flex: lips of 30°
  or 45°, asked for, keyed on the angle, by exact body and material; two 16340 side by side under
  a lid in PLA and PC, whose wall between the rows strains past 1% and strains more thicker; and
  every holder in TPU, too soft to hold its cells with no cover. A holder at the default lips that
  turns weak otherwise fails the sweep. The reply gives the strain, the hold and the twist's shear
  and warns, naming the walls that would fit where some up to 2 mm thicker do, fewer degrees of
  lip and a cover.
- **A printed 15T horn on a standard servo**, in every material but TPU, keyed on the spline: its
  hub grows only to 8.9 mm, short of the arm's innermost hole as main lays it, 15 MPa of shear at
  the 20 kg·cm stall. The standard's own 25T spline is sized.
- **The 9V holder's pockets with 1.2 mm walls**, asked for, in ABS and ASA. The 1.6 mm default
  carries the knock in every material.

### OmiWheels, its accepted list

OmiWheels' `ACCEPTED_WEAK` cites the ranked numbers above, under issue #85.
- **2, a snap link's guide horns**: they stand on its arms, which spread to let the next link in;
  a flare would bridge the gap beside them, and the arm is as wide as the horn. Pinned links, or
  snap links in nylon or TPU (TPU is not derated).
- **11, screws tapped across a collar**: the clamping hub's clamp screw, the set-screw hub's and
  the wheel adaptor's set screws. **Screw holds in: Nut** puts a nut in a pocket or slot, which
  only presses the layers; tapped stays the default, as designs and scripts recorded with it keep
  their raw inputs.
- **19, a beadlock rim's barrel root**: the nuts or inserts go into the seat from its top, beside
  the barrel's root, and the chamfer ring stops 0.4 mm short of them, under the wall (0.5 mm with
  nuts, 1 mm with inserts at 1/10). Tapped leaves it 1.8 mm.
- **20, a pitch typed too short for three lines**: a 7 mm pitch leaves the sprocket's teeth room
  for a 4.3 mm barrel; a 9 mm pitch at 1/8 with printed pins and a 0.2 mm nozzle leaves its
  sprocket's hub no room between barrels with three lines. Each keeps the barrel it had rather than
  be refused. The scale's own pitch is 8 from 1/16 down.

### OmiGears, its accepted list

OmiGears' `ACCEPTED_WEAK` cites the ranked numbers above, under issue #85.
- **4, printed output shafts**: **Output: Printed shaft**, kept for designs and scripts recorded
  with OmiGears 0.51 (written into their records, format 4 and older), and made where a steel
  shaft's hub has no room inside the pins' holes (the default 8 mm shaft at 64P), with a warning.
  A hub held smaller than it needs by the pins' holes (48P; a 16 mm shaft on the reducer in ASA):
  the steel still spans its root.
- **12, cone gears' teeth**: every bevel gear's (a mitre pair's slant at 45°) and the hypoid gear's.
- **4, the output's joints and pins**: a round steel shaft, pressed and glued (only the glue turns
  it; D is the default); a set screw tapping the hub where its nut has no room; the pins' holds
  short of what the teeth or the output push them with (small modules, outputs of 12 mm and
  more, a long face), each line giving how much they bear.
- **13, a printed Geneva pin**: **Driver's pin: Printed**, kept as 4 is, and printed where a steel
  dowel would hold less or none fits; a steel dowel asked for where its boss's root holds less
  than the printed pin (a 3-slot drive at an 80 mm centre distance).
- **17, a compound gear's pinion** that falls short of its teeth: few teeth on a long face, a small
  module, ASA.
- **25**: a printed worm's thread at each half's crown; an exact worm with no bore; a carrier's
  next sun pushed by many planets on a long face, or in ASA; a reducer's eccentric with no input
  bore.

## The tables

### OmiChassis (declared in code)

Read from the declarations the sweep test checks. "Flat" means the part's own Z is up.

| Entry | Body | On the bed | Main loads and their direction | Verdict | Proposed fix (cost) |
|---|---|---|---|---|---|
| balljoint | Ball stud (printed) | standing on its flange | the ball's neck bent sideways, across the layers; the set screw's pilot, standing | weak but mitigated on M3: the set screw runs half up the stud, past its neck; **weak** on M2 and M2.5 (12) | — |
| balljoint | Screwed cup's ring | flat | hoop round the ball, standing; pressed under its screws | strong | — |
| balljoint | Link (printed) | flat, its cups opening up | pulled along its length, in the layers; cups' seats hoop, standing | strong; snap cups' fingers **weak** (5) | the screwed ring |
| balljoint | Rod end | flat, its cup opening up | shank pulled along X; the rod's hole lying along the shank; the cup | **weak** at the rod's hole (7), snap fingers (5) | a nut trap across the shank |
| arm | Arm mount | standing on its base | the ears bent off the base; the pin's holes' hoop, lying | sized: root flares and pads, rated on the section built, 1.00 times the plain ear along its layers at the least; **short** by case where a turned pin's arm or the toy grid's screw heads leave no room, and an upper arm in ASA from 1/16 down and at 1/18 in PLA (1); a front ledge counted whole, as the line says; the holes mitigated by three lines of wall or more, weak on a steep pin (1) | — |
| arm | Pin (printed, and the printed kingpin) | lying on its flat | sheared and bent across its length, in the layers | strong | — |
| arm | A-arm (upper, lower) | flat (the upper upside down) | bent in the layers; the hinge bore's hoop, lying | weak but mitigated: three lines of wall or more round its teardrop; snap cup (5) | — |
| arm | Trailing arm | on its side | bent in the layers; the bores' hoop, standing; the shock stud's pilot, lying | strong; shock pilots **weak** at full droop only (10) | — |
| knuckle | Knuckle (ball joints) | flat on its inboard face | the steering arm bent in the layers; the axle's seat hoop, standing; the ball studs' pilots lying along the kingpin | **weak** at the pilots (6) | a nut or a heat-set insert |
| knuckle | Knuckle (kingpin) | as above | the kingpin's bore's hoop, lying | weak but mitigated: three lines of wall or more round its teardrop | — |
| knuckle | Hub carrier (pin) | as above | the hinge pin's bore's hoop, lying (mitigated: its boss three lines of wall round it); the camber stud's pilot lying | **weak** at the pilot (6) | as above |
| knuckle | Stub axle | lying on its flat | bent along its length, in the layers | strong | — |
| knuckle | C-hub | flat on its spine | the jaws bent off the spine by cornering, and pulled towards the wheel at the kingpin; the kingpin's holes and the pin boss's bore, hoops lying (mitigated: three lines of wall or more) | relieved on the steering arm's side so its parts pass, the top jaw's leg set over on the other; one wing away from the arm, on a foot along the kingpin as long as it reaches out, clear of the ball, the tie rod and the wheel to either lock: sized with the tie rod in front (PLA, PETG), **short** where the relief bites with it behind (1/10: 0.765 PETG, 0.908 PLA, 0.482 ASA), where the foot stops an ASA wing, and at a 45° lock with 30° caster (0.77); bottom jaw and the pull **weak** (4) | — |
| shock | Body | standing on its floor | the bore's hoop, standing; the cap's thread; the floor pressed | strong | — |
| shock | Cap | standing on its skirt | the skirt's thread; the eye or cup at the top | eye **weak** at full droop (9); snap cup (5) | — |
| shock | Collar, piston | flat | thread, hoop, pressed | strong | — |
| shock | Shaft (printed) | lying | bent and pulled along it, in the layers | strong | — |
| shock | Lower end | standing on its perch | the bore's hoop; the perch pressed; the eye or cup | as the cap | — |
| shock | Spring (printed) | standing on its end | the wire twisted along its length, lying in the layers, by the spring's force at the preload and the whole stroke: its shear, a square wire's twisted (Roark, τ = T / 0.208 a³) raised by Wahl's factor, against the 20 MPa allowed a printed part twisted in its layers | strong while within it, as by default; short past it, accepted in three host cases (21.32 to 22.37 MPa: a spring sized for its corner already has the most coils its solid length leaves room for, and a wider coil is set by the body it fits round) | — |
| steering | Servo saver | flat, upside down | spokes and arms bent in the layers; the hub round the spline, standing | strong | — |
| steering | Bellcrank | flat | arms bent in the layers | strong | — |
| steering | Bellcrank post | standing on its base | the boss bent sideways | weak but mitigated: the M3 pivot screw runs its whole length | — |
| steering (rack) | Rack | flat, its teeth upright | teeth bent in the layers; pulled along its length | strong | — |
| steering (rack) | Rail | flat | bent in the layers | strong | — |
| block | Beam, connector, plate | flat | bent in the layers; holes' hoop, standing | strong | — |
| block | Cube | on a face | the upright hole; the level holes' hoop, lying | weak but mitigated while the wall round each is three lines or more | — |
| block | Pin, axle | lying on its flat | sheared, bent and twisted in the layers; a snap pin's slotted ends flex in the layers | strong | — |
| block | Spacer | standing on its end | pressed; its bore's hoop, standing | strong | — |
| bracket | Angle bracket | on its lying leg | the standing leg bent across the layers | sized: fillet and two gussets as tall as the leg needs, 1.00 times the plain leg along its layers at the least, its holes counted; **weak** without (13) | — |
| bracket | Shock tower | on its end, its L on the bed | the plate and the foot bent along the layers; the shock pilots and the foot's holes, hoops lying | strong; holes mitigated by three lines of wall or more, **weak** at the foot without gussets at 1/16; lying on a printer too short for its width, **weak** (3) | — |
| bracket | U channel | on its base, opening up | the walls bent across the layers | **weak**, light duty (11) | — |
| bracket | Gusset plate, steering plate | flat | bent in the layers | strong | — |
| bracket | Tube clamp | standing on its base | the ring's hoop, standing; the ears pressed; the tab bent in the layers | strong | — |
| bracket | Body post | standing on its base | bent across the layers | sized: flared, 1.00 times the plain post along its layers, its clips' holes counted; **short** by case where the base's holes leave too little room: 1/18 ASA, 1/24, 1/28, the toy grid at 1/8 and at 1/10 in ASA (2) | — |
| bracket | Servo mount | standing on its base | the posts bent across the layers; the screws' pilots, standing | sized: a gusset on each post, 1.00 times the plain post along its layers | — |
| bracket | Bumper | flat, TPU | bent | strong (TPU) | — |
| bracket | Shock standoff | standing on its end | bent sideways; pressed | weak but mitigated: the shock's M3 screw runs through it | — |

### OmiGears (declared in code)

Read from the declarations the sweep test checks: every entry's defaults, at every tooth size
(module, 32P, 48P, 64P, Tamiya), made each way (printed, exact, custom), in PETG and ASA; every
host case's inputs; and the sizes a mitigation depends on: the gearboxes' outputs at every shape
and size from 3 to 16 mm, steel and printed; planets, stages and face widths; the reducer's
journals, bores and bearings; the gear train's pinions and faces; the Geneva drive's slots,
centres and pins; the worm made each way with and without a bore; bevels from 12:48 to 48:12.
Up is the part's own Z.

| Entry | Body | On the bed | Main loads and their direction | Verdict | Fix |
|---|---|---|---|---|---|
| spur, helical, herringbone, worm-wheel, cycloidal; every pinion, sun and planet | gear (and hub) | on its face | teeth bent in the layers; the bore's hoop standing; a hub twisted across | strong; a hub sized against a printed shaft of its bore (4.6 times for a 5 mm bore's automatic hub) | — |
| internal, planetary, planetary-gearbox | ring, housing | on its face | teeth and rim bent in the layers | strong | — |
| rack | bar | on its side | teeth and bar in the layers | strong | — |
| bevel; hypoid | gear, pinion | on its back | teeth rising out of the layers with the pitch cone: 45° on a mitre pair, 72° to 76° on a ring | **weak** (12), but a flat pinion's (under 30°) and the hypoid pinion's: strong | as 12 |
| worm, printed | two halves | lying on the cut | the core twisted about a lying axis; the thread beside the cut in the layers, at the crown across; the bore walled | strong; crown **weak** (25) | a larger module |
| worm, exact | worm | standing on an end | the core twisted across; the thread in the layers | steel with a keyed bore (the shaft drives it at every height); round or without one **weak** (25) | a keyed bore |
| cycloidal-drive, cycloidal-reducer | disc, pin housing | on its face | lobes and pins in the layers; the bore and the pins' holes standing | strong | — |
| planetary-gearbox, cycloidal-reducer | output, steel | on its plate | the hub twisted and bent across, the steel shaft bearing on the bore's floor and at the hub's top; the bore standing; the D's flat bearing the shaft's turn, in the layers; the set screw's nut pressed; the pins' holds tilted | sized (18.6 mm, 5.5 times twisted and 4.3 bent against a printed 8 mm shaft in PETG, at the hub's root, which the nut's slot and the screw's hole stand above: the hub as high as the nut needs, 6.8 mm from 4 to 6.35 mm shafts; the pins' holds 1.5 times); the D's flat bears 0.18 times, the screw's hole out of it: **weak**, warned, a hexagon's flats bear 2.2; held by the pins' holes, a round shaft's glue, a tapped set screw, holds short of the push **weak** (4) | Output shaft: D |
| planetary-gearbox, cycloidal-reducer | output, printed | on its plate | the shaft twisted and bent across | **weak** (4): older records, and no room for a hub | Output: Steel shaft in a hub |
| planetary-gearbox, stages > 1 | carrier with the next sun | on its plate | the sun's teeth in the layers; its root twisted across | sized against its teeth (1.6 times, two default stages in PETG); short of them **weak** (25) | fewer planets, a shorter face |
| cycloidal-reducer | eccentric | on its base | the journal bent off the base, across | steel: the 5 mm D input shaft runs its height and keys it (a round bore warns); with no bore **weak** (25) | an input bore |
| gear-train | compound gear | on its gear | teeth in the layers; the pinion's root twisted across | sized against its teeth (5.2 times for the defaults); short of them **weak** (17) | — |
| gear-train | plates | flat | the shafts' holes standing; bent in the layers | strong | — |
| pulley, sprocket, ratchet | pulley, sprocket, wheel (and hub), pawl | flat | teeth, flanges and pawl in the layers; holes standing | strong; a hub sized as a gear's | — |
| geneva | driver | on its base | a steel dowel tilting in its hole, its boss's root bent across; the locking disc bent off the base, across | sized (3.7 times a printed 4 mm pin at the mouth, 6.3 at the boss's root, the pin it replaces, itself weak across its layers: 1.7 times that pin along them; three slots 1.9, 0.89 along; the disc 18.4 times); a printed pin **weak** (13) | Driver's pin: Automatic (steel where it beats the printed pin) |
| geneva | wheel | flat | the slots and hollows in the layers | strong | — |

### OmiDrive (declared in code)

Read from the declarations the sweep test checks, at every scale from 1/5 to 1/32. "Lying" means
the part's axis in the layers; up is the part's own Z unless it says otherwise. Ranked numbers are
the accepted list's.

| Entry | Body | On the bed | Main loads and their direction | Verdict | Fix |
|---|---|---|---|---|---|
| shaft | shaft (hex, round, D, double D, square) | lying on a flat (+Y up) | twisted about a lying axis; a cross hole's pin, standing | strong | — |
| shaft | keyed shaft | as above | the key stands on top, bent across the layers | **weak** (22, #82) | the key drawn at 3 o'clock |
| shaft | spline shaft | as above | the teeth within 30° of the layers stand, sheared; reshaped to print (#82), a tooth counted where, turned about the axis, its flank meets its mate as soon as an involute's would (measured along the turn, at one radius) over half its height, each way, the worse way: in a telescoping pair the 45° faces stand farther off along the turn, so 0 of the 2 in that band bear at 6, 8 and 10 mm, 0 of 4 at 12, 12.5 (module 0.8 at 1/16) and 16, 0 of 6 at 20, 1 of 10 at 30; a plain shaft, cut only, 0 at 6, 8, 10 and 12.5, 1 at 12 and 16, 2 at 20 and 30 (all round against the Shaft Spline's hub 1 of 4 teeth at 6, 2 of 6 at 8, 4 of 8 at 10, 5 of 10 at 12, 5 of 14 at 12.5, 6 of 14 at 16, 10 of 18 at 20, 14 of 28 at 30) | **weak** at every size, the line giving the count: plain (22), and the slip shaft and its tube (#82: the teeth that print lying do not bear in the layers); the overlap is main's 1.5 times the size; main sized the pair on a third of all teeth | hex or square, or steel |
| shaft | slip tube | lying on a face | twisted, lying; the bore pushed open by the slip shaft, lying | sized: three lines of wall or more (the default 1.6 mm); **weak** with a wall typed thinner (22) | — |
| ujoint | yokes | lying on a flat | the hub twisted and the ears bent in the layers; the ears' pin holes and the bore pushed open, lying; the set screw standing | strong; holes sized by their wall: the ring and the ears give each pin hole three lines at every scale | — |
| ujoint | yokes and cross ring, pins in place | lying, printed together | the pins and the ring's sides at 45° | **weak** (22) | filament or steel pins |
| ujoint | cross ring, pressed pins | lying | the pins' holes pushed open, lying | sized by their wall (three lines above and below each) | — |
| coupling | rigid sleeve | standing on bore A's end | twisted across the layers; the bores' hoop standing | twist sized (6.7 times a printed shaft at 1/10); set screws **weak** (11) | a captive nut |
| coupling | clamp | as above | the jaws bent in the layers, pressed by the screws | strong | — |
| coupling | jaw and dog hubs | standing on their end | twisted across; jaws and dogs bent across their root | sized: the hub grows until they break no sooner than the smaller printed shaft (4 jaws on 8 mm bores: 23 to 25.5 mm); set screw **weak** (11) | — |
| coupling | Oldham hubs | as above | the tongue bent across its root | sized at the defaults; **weak** with 8 mm bores (22); set screw (11) | a jaw coupling |
| coupling | Oldham disc, TPU spider | flat | twisted in the layers; the spider pressed | strong | — |
| coupling, differential, gearbox, axle | dogbone cup | standing, mouth up | the prongs bent by the pin across their root; the bore's hoop standing | sized: the cup grows until the prongs break no sooner than the printed bone; set screw **weak** (11) | — |
| coupling | CVD cup | as above | the pin's holes pushed open, lying | sized by their wall; set screw **weak** (11) | — |
| coupling | bone | lying on a flat | twisted, lying; the pins' holes standing | strong | — |
| bearing | races, rollers, balls, pillow, flange, thrust housings | standing or on a face | pressed; seats' hoops standing; the pillow's boss pulled off its base (lying); the flange's boss twisted | strong; the flange's boss sized, grown round a seat's large pocket on a small shaft (1/5, 1/6) | — |
| adaptor | shaft and bearing sleeves | standing on an end | twisted across | sized | — |
| adaptor | ball-stud boss | flat on its base | the boss bent across its root | weak but mitigated: the stud's thread (the reply gives its length, from what reaches a millimetre into the base to what the tapped hole takes) runs through the boss into the base | — |
| adaptor | spring perch | standing on its flange | pressed; the bore standing | strong | — |
| differential | case halves | standing on their outer end | twisted across the layers to the cross's grooves | sized against both printed outdrive shafts together | — |
| differential | bevel ring, side gears, spiders | on their back (or their toe) | teeth bent: the ring's and side gears' stand, the spiders' slant | **weak** (12) | as the bevel |
| differential | pinion, spur ring | on its back, flat | teeth in the layers | strong | — |
| differential | cross, pins, stubs | flat, lying | sheared and bent in the layers | strong | — |
| gearbox | housing halves | on their outer face | the floor bent in the layers; the posts pulled across; the idlers' posts and journals bent across | posts: steel (each M3 runs clear down the post and threads its last 6 mm into the floor, past the root) with Screws on, **weak** with printed pins; idlers: steel, an M3 through each, free in the journal, threaded in the shoulder and floor; **weak** where their shaft is 4 mm or less, 1/12 and smaller (16) | Screws on |
| gearbox | gears, spacers, printed pins, top shaft | flat or lying | in the layers | strong | — |
| gearbox | top shaft's slipper pilot | lying | the slipper screw's thread pulled by the spring | sized: its thread's shear across the layers holds the spring's force | — |
| gearbox | slipper hub, plate; pads (TPU); printed spring | flat, standing | the hub's boss twisted across (sized); pressed; the coil's wire twisted along it, in the layers | strong or sized | — |
| axle | housing halves | on the split face (±Y up) | the tubes bent in the layers; the bosses pressed, their pilots standing; the seats pushed open, lying | strong; seats sized by their wall | — |
| axle | link lugs, panhard lug | standing out of the split face | bent across their root by the links; the bolt's hole pushed open, lying | sized: 45° flanks to 14 mm at the root and a 3.4 mm plate at 1/10 in PETG; holes three lines of wall each side | — |
| axle | 4-link fin | as above | bent across its root | sized: as long as the pumpkin, five times the plain plate's root; through-bolted | — |
| axle | half-shafts, stubs, pinion shaft, wheel stubs, stub axle | lying on their flat | twisted, lying | strong; end pilots **weak** (21) | the steel shaft option |
| axle | portal cover, box, gears | on a face | the spigot twisted across (sized); seats standing; teeth in the layers | strong or sized | — |

### OmiWheels (declared in code)

Read from the declarations the sweep test checks: every entry's defaults at every scale from 1/5
to 1/32, every hub style with a nut and with bearings, every rim face, drive, class and beadlock
fixing, the tire's inserts, the track's links, pins, drives and bearings, and a 0.6 mm nozzle.
Up is the part's own Z.

| Entry | Body | On the bed | Main loads and their direction | Verdict | Fix |
|---|---|---|---|---|---|
| hub, pinned | hex hub | hex end down, the axle upright | the torque from the pin's slot down to the flats, across; the slot's walls pressed | sized (6.1 times a printed 5 mm shaft at 1/10) | — |
| hub | printed pin | lying on a flat | sheared in the layers | strong | — |
| hub, clamp | collar | as the hex hub | the torque from the jaws down the slit collar, an open ring, then through the cone's neck, closed (the slit stops at the cone's top), across; the bore's hoop standing; the jaws bent in the layers | collar sized as an open ring (10.9 times a printed 5 mm shaft at 1/10, 11.3 a 4 mm one from 1/16 down); neck 5.7 and 1.8 times (slit through it, 1.5 and 0.28: weak); a tapped screw **weak** (11), a nut pressed: strong | Screw holds in: Nut |
| hub, set screw | collar | as the hex hub | the torque from the screw down through the cone's neck, across; the bore's hoop standing | sized (5.7 times at 1/10); a tapped screw **weak** (11), a nut pressed: strong | Screw holds in: Nut |
| hub, adaptor | collar | as the hex hub | the collar round the shaft and the neck over the wheel screw twisted across; the wheel screw's thread standing | sized (10.1 and 3.4 times a printed 6 mm shaft at 1/10); set screw tapped **weak** (11) | as above |
| hub, free | free hub | as the hex hub | the bore or the bearings' seats pushed open, standing; the lip pressed | strong (the lower seat's roof on the nearest layer boundary) | — |
| rim | rim | outer face down, the axis upright | spokes or face bent in the layers; the barrel bent off the face, across; the hub twisted from the pocket or slot to the face, across; the bead seats' hoop and the hex pocket standing; a beadlock seat's nut pockets pressed, inserts and tapped threads standing | barrel sized (a tube with its root chamfered at least the wall, or a 45° dish: 32 times a solid face at 1/10); beside a beadlock's nut pockets or inserts, the chamfer short: **weak** (19); hub sized (10.2 times a printed 5 mm axle on the hex, 6.7 on a pin); a dish's cone sized (5.2 times a flat face) | — |
| rim, beadlock | ring | flat | bent in the layers; pressed under the screws' heads | strong | — |
| tire | tire, insert | outer side down | TPU | strong | — |
| track | link | outer face down, pins lying | pulled from pin to pin in the layers; the knuckles' holes pushed open, lying; the horns bent sideways, across | knuckles sized by their wall (three lines); horns sized by their flare or thickness (pinned links), shorter where a sprocket's hub stands past them; a snap link's horns **weak** (2); a pitch typed too short for three lines **weak** at the knuckles (20) | pinned links; the scale's pitch |
| track | printed pin | lying on a flat | sheared in the layers | strong | — |
| track | sprocket | outer face down | teeth in the layers; a hub standing over them twisted across; the pocket standing | hub sized (11.4 times a printed 4 mm axle at 1/24) | — |
| track | idler, road wheels | face down | bore or seats standing; the rim and its sides pressed | strong | — |
| track | tensioner | flat | pulled in the layers; the hole standing; the slots pressed | strong | — |

### OmiPower (declared in code)

These rows are read from the declarations that the sweep test checks. The sweep builds:
- every entry's defaults, and each one's largest, at every scale from 1/5 to 1/32;
- every host case;
- every cell with every contact it takes, every cover and every wire exit, and lips of 0, 30
  and 45°;
- every motor with every mount it takes, brackets 2 and 10 mm thick, and clamp lips left to it and
  of 0, 15, 20, 23, 24, 25, 26, 28, 30 and 45°;
- every servo, mount, fixing, horn and spline;
- every pack, style and lead notch;
- each of those in PETG, then again in PLA, ABS, ASA, PA, PA-CF, PC and TPU.

Two more tests pin what the review asked: every cell, 1 to 4 in line and in rows, in PETG, PLA
and ASA, with and without a cover, has one stretch of slits for each cell in line, the same
strain and hold however many, and a warning exactly where the lips strain too far or hold too
weakly; every clamp and TT cradle, on every grid, at scales 1/5 to 1/32, in every material
and at lips left to it and of 0 to 45°, has main's grid holes and base; and every printed horn,
on every servo and spline, every arm and scale, in every material, has main's linkage holes.

The loads are PETG's numbers, the default material:
- a knock is 20 g: a hard landing or a tumble, not a crash into a kerb at speed. No safety factor
  is applied on top of the share of its strength a material keeps across its layers;
- a contact spring pushes 10 N;
- a servo stalls at 2.2 kg·cm (micro) or 20 kg·cm (standard), its horn 10 mm out;
- a motor weighs 4 g/cm³ over its body's cylinder.

"Sized" means the stress across the layers is under what PETG holds across them (20.7 MPa), or,
for a snap, the strain under what it takes.

| Entry | Body | On the bed | Main loads and their direction | Verdict | Fix |
|---|---|---|---|---|---|
| battery | holder | base down | the lips flex the side walls, beams along X between the end walls and the webs between cells, in the layers, and twist the outer ones across them; the floor under each cell between the slits, a channel pressed by its cell at the knock, in the layers (beside a printed spring a tongue, or tied by a web past its cavity); the end walls are pushed out by the springs, across; the plates pressed; a printed spring's beams flex in the layers; the strap bars bend in the layers; the wires bear on their exits | strong; the end walls are sized (8.4 MPa for 2 AA); the lips' twist sized against the share of 20 MPa (2.9 MPa of 9.2 for 2 AA); the lips short where they strain or shear too far or hold under the knock, accepted | the lips turned (ranked 10) |
| battery, tray | walls behind lid grooves | base down | the lid, pushed up by the contents knocked at 20 g, pries the walls off their necks, across | sized: 1.1 MPa for 2 AA, 4.5 for a 2S box | — |
| battery, 9V | holder | base down | a block knocked against its pocket's end wall, across | sized: 7.1 MPa | — |
| battery, coin | holder | base down | the strip's lips bend in the layers; the rim beside its slots is pulled up, across | rim sized: 1 MPa | — |
| battery, tray | slide lid | flat | bent in the layers | strong | — |
| tray | tray, box | floor down | the pack, knocked against a wall, bends it off the floor, across | sized, each wall on its own section: a wall that would not hold the knock is thickened outward (a 2S tray's +X end wall, beside the lead notch, 2.34 mm; a 2S box's −X 2.38 and +X 2.93; 20.6 MPa), the grid holes where they were | walls thickened where they need it |
| motor-mount, plate | plate | flat | pressed under the screws; the motor's knock and torque, and the pinion's pull on the slot webs, all in the layers | strong | — |
| motor-mount, bracket | bracket | base down | the face is bent off the base by the motor's knock, torque and pinion pull, across; the pinion pulls the motor up the slots, across | the face is sized at its root on the face and the gussets' feet, and over them: 16.1 MPa over gussets 21.8 mm up a 540's face (15 before); where the face over them would not carry it, they reach its top (ABS, ASA); the face between the slots, pulled up, 0.5 MPa | taller gussets (ranked 23's rule) |
| motor-mount, clamp | clamp | base down | the lips flex the walls once, across; a side knock bends the walls, across; the tie presses | the lips are sized by strain and the walls by the knock: the thickest walls from 2.4 mm down that take both (2 mm on a 540, 1.22% of 1.23% and 6.6 MPa; 1.7 mm on a 280); the default lips the steepest up to 20° with 1.6 mm walls or more that take both (20° in PETG); weak only where lips asked are steeper than the walls take, accepted; holes where 2.4 mm walls put them | walls thinned to the lips' strain; automatic lips |
| motor-mount, TT | cradle | base down | the walls are bent off the base by the wheel knocked sideways, across; squeezed by the screws; the screws carry the gearbox | sized for a 0.4 kg car knocked at 20 g on the wheel: 3.1 mm walls in PETG, 19.7 MPa at their root; 3 mm in PLA, PA, PC; 4.1 mm and M3 × 35 in ABS and ASA | walls thickened (ranked 18) |
| servo-mount, posts | mount | base down | the ears push the posts' tops, across; printed pins bent at the root, across; pilots for the servo's screws standing | posts sized on their section less the wire's tunnel (17.6 MPa standard in PETG; in ABS and ASA they grow outward along X to 9.45 mm, 11.5 MPa); pins weak, accepted; pilots strong | ranked 14: accepted |
| servo-mount, bracket | bracket | plate down | the plate in the layers; the leg is bent off the plate by the servo knocked and its horn pulled, across; pins and pilots as on posts | leg sized at its root on the leg and the gussets' feet: 13.4 MPa in PETG, the gussets to its top; 3.9 mm thick, inward, in ABS and ASA | taller gussets where the leg is taller |
| servo-mount | printed horn | arm down | the hub twisted from the spline down to the arm, across; teeth and arm in the layers; the horn's screw presses | sized by OmiDrive's rule (the share of 20 MPa of shear): 9 MPa for a standard's 25T on a 10.8 mm hub in PETG; 12.3 mm in ABS and ASA; the hub stops 1.5 mm short of the arm's innermost hole, so a 15T on a standard is short (8.9 mm, 15 MPa), accepted | — |
| servo-mount | horn plate | flat | bent in the layers; pressed under the screws | strong | — |

### OmiMold, OmiPrint (read from the code; declarations to follow)

OmiLaser cuts every part from sheet, so nothing of it is judged.

| Plugin | Entry | Body | On the bed | Main loads and their direction | Verdict | Proposed fix (cost) |
|---|---|---|---|---|---|---|
| OmiMold | mold, ring-mold, mold-box | pieces, base, lid, core, sectors, frame | as they lie | clamped by steel screws; resin pressure; stubby keys and pins | strong | — |
| OmiMold | mold-box, cut | sprue post, vent pins, pour rods | standing | pulled out of the silicone; Ø2 vents | weak (consumable) | steel wire vents, or rods printed lying |
| OmiPrint | fastener | holes in the user's body | its print face | inserts and pilots on side faces lie in the layers | n/a | warn when an insert or pilot lies in the layers |
| OmiPrint | split | pieces (dowel and others) | each on a cut face | across the seam, the layers beside it | weak but mitigated: dowels cross the seam; glue alone **weak** | a field to lie as the part printed |
| OmiPrint | split, dovetail, jigsaw, lap | pieces | slide up, or flat | in the layers | strong | — |
| OmiPrint | split, grid | plate tiles | on a cut edge (unsure) | bent across the seam | **weak** (unsure) | jigsaw by default in grid mode |
| OmiPrint | split | printed dowels | lying on a flat | sheared in the layers | strong | — |
| OmiPrint | printer | test pieces | flat | no service load | — | — |

## The neck check on the fleet

The fleet run covered OmiChassis, OmiDrive and OmiPower: 146 host cases. Each body was checked
standing on its marked print face, with the default profile (PETG, 0.2 mm layers). The run used
`target/omi/audit-0.57/fleet_audit.py` on this branch.

**Totals**
- 145 cases ran and 440 bodies were checked.
- 170 bodies have a neck, which means some section of them carries at least its own thickness.
- **5 bodies warn.** The first version of the check warned on 10; the review's fixes (stacks that
  follow a leaning island and stop at a merge, no neck at a body's growing bottom) changed which,
  as the last paragraph of this list says. Since then OmiChassis's shock tower prints on its end
  and no longer warns (two cases fewer below).
- Apart from the necks, every case's errors and warnings are the same as in the 0.57 audit.
- One case fails, as it did before this branch. It is OmiDrive's `gearbox-slipper`; see
  [below](#the-slipper-gearboxs-spring).

**The warnings**

| Plugin | Body (cases) | The neck | Agrees with the declared audit |
|---|---|---|---|
| OmiPower | Motor cradle TT | the 3 mm walls, 24.5 mm over the base, 8.2 thicknesses; roughly 18 N | yes: P14 |
| OmiChassis | Body post 6 × 60 | the post 4.5 mm up, over its foot, 6.72 mm thick under 58.5 mm, 8.7 thicknesses; roughly 16.2 N (7.6 N before it flared) | yes, and sized: OmiChassis 2 flares it to carry across its layers what the plain post carries along them; the check's rough force is against the bent post's breaking stress, not against the plain post |
| OmiDrive | Steel shaft round 5 × 60 | standing, 17 thicknesses | not a printed part: the `shaft-steel` case marks no print face, so the fleet checked its steel reference as well. Since OmiDrive's print-defects pass (#82) its body is `Steel shaft round 5 x 60 (reference)`, as OmiChassis's bought parts are, and the fleet leaves it out |

**Quiet by kind**
- **Gears, hubs, cups and races.** Their weakest neck is under 2 thicknesses. This holds for the
  dogbone, CVD, diff and stub cups, every gear, the Oldham disc and the bearings.
- **Tubes and boxes.** The shock bodies, the gearbox halves and the battery holders are thick across
  every axis of their closed ring. They peak at 4.5 thicknesses.
- **Ball studs, knuckles, arms and pins.** Short or lying: at most 2.5 thicknesses.
- **Close to the line, below it:**
  - the C-hub's jaws, at 6.5;
  - the motor brackets' face plates, at 5.2;
  - the gearbox halves, at 5.0.

  The declared audit calls the C-hub's jaws and the U-joint pins weak because of the way their load
  runs, which a shape alone cannot know. The two checks are meant to work together: the declared
  one catches those, and the neck check catches what nobody declared.
- **Springs, before and after.** The first version measured "what stands over" as anything over the
  island's box. It warned on 6 printed springs, each coil standing over the turn below, and its
  warnings were 20 in all. Counting only material that runs up unbroken fixed that.
- **Slivers.** A sliver thinner than a printed line is left to the walls pass, so a tooth's tip is
  no longer reported as a body's weakest neck.
- **What the review's fixes changed.** Against the first version's 10 warnings:
  - The motor brackets (380, 540 in two cases, 775, Brushless 42 mm) no longer warn. Their warned
    neck was the 1–2.5 mm web beside the motor's hole, which the plate ties together over the
    hole: it now carries only the hole's height, 5–7 mm. Their face plate as a whole stays under
    the line, at 5.2. Their gussets now rise to within four thicknesses of the face's top.
  - The body post's warned neck moved from the web beside its clip's hole to the whole post over
    its foot: 11.2 thicknesses under 58 mm.
  - The U-joint crosses on their corners would have warned at their bottom sliver, carrying the
    whole cross as it leans; the rule against a body's growing bottom keeps them quiet.

**Thresholds, and why**
- A neck must carry at least its own thickness. A stub shorter than it is thick shears; it does not
  bend.
- It warns at **8 thicknesses and 12 mm**. At 6 thicknesses the C-hub would warn too. At 10, the shock towers and the TT cradle, both weak
  by their loads, would not.

### The slipper gearbox's spring

The print check refused OmiDrive's slipper gearbox: "mesh exceeds the plugin transfer budget:
63064 triangles". omicore's mesh planner (`omicore::mesh::Fineness`, branch `mesh-fineness`) now
reads it.

- **The body.** The one refused was the printed spring, `Gearbox slipper spring 10.24 × 25.97`: a
  diamond-section coil swept along a helix, four "other" faces among ten curved.
- **The counts.** SolidCraft 0.57 meshes it at 460, 1234, 3590, 3816, 4342 and 4650 triangles at
  chords of 3.2, 0.2, 0.05, 0.04, 0.035 and 0.0332 mm, then at 26,480 at 0.0315: its swept faces
  filled another way, a step of 5.7 times for a chord 5% finer. Nothing in the counts before
  tells it coming. It was no growth as chord^-1.7, as this note first read it.
- **The cause.** The check refined by the last count alone, as if it grew as the chord shrank,
  and asked a chord past the step.
- **The fix.** A refused `model.mesh` ends the run in every SolidCraft from 0.51 to 0.57, and no
  command tells a count without the mesh, so no request may be refused. The planner is never more
  exposed to a refusal than main's check was. A body with no free-form face is read by main's
  rule: its first request at the finest chord whose estimate, 1.5 times over, is half the budget;
  then, while requests last, at the chord whose triangles, grown as fast as the chord shrinks,
  twice over, would fill it, when that is 0.8 of the last chord or finer. So no request follows
  a count over 6553 triangles, as on main, and a request is refused only if the count grows more
  than twice as fast as the chord shrinks, as on main.
- **Which bodies are held.** Of 291 bodies swept from 6.4 to 0.02 mm, 44 rose more than twice
  between neighbouring chords: planes, cylinders and cones, gears, and the spring. The worst is an
  Oldham hub, 9.6 times (572 to 5492 triangles); the closest to the budget an axle housing, 2.21
  times from 8454, which neither main nor this rule asks from. The spring is the only one with a
  free-form face. A free-form body is one with a face `model.faces` lists as `other`, or as
  `spline` unless its name follows its exact history and its role is a profile curve's side
  (`F150:side:s1`: a gear's extruded flank, but a loft's or a spline sweep's sides too, which
  follow main's rule as on main): the shock bodies', caps' and collars' threads, the shock
  springs, the worms, a crowned spur, the splined shafts, blends and imported bodies. It is held
  to its estimate, the curved faces' part four times over, its first request too, and refined
  one step of a ladder 2^(1/3) apart at a time, only from 6553 triangles or fewer, as main's
  check; its reply says it was read coarser for its free-form face, and what may be missed. The spring's step is 2.9 times that part, so it stops at 0.0707 mm. On SolidCraft 0.51
  and 0.52, whose `model.faces` gives no `surface_type`, every body `inspect.measure` lists a
  spline face on, every gear included, stays held: safe, but coarser than main.
- **The cost.** In the fleet audit against main at 29637b1 (325 cases), none of 913
  bodies is read finer, 848 the same and 65 coarser, all held: shock bodies from 0.024 to
  0.14–0.20 mm, shock springs from 0.04 to 0.12–0.21, worms from 0.023 to 0.06–0.08, the crowned
  spur from 0.033 to 0.10, splined shafts from 0.04 to 0.08–0.11. The 64P internal gear keeps its thin-wall error at 0.02 mm, and the monster tire, read at 0.303
  mm as on main, its eight overhang errors on the arch: facets, gone at 0.24 mm, which no rule as
  wary as main's reaches. The portal axle's and the gearbox's 17 printed bodies are checked in the
  same fuel as on main (7.79 and 6.00 billion against 7.80 and 6.03) and the same host calls.
- **What it reads.** Checked at 0.0707 mm, the spring had five places where the slice pass found
  its coil starting in mid-air, at every chord and on either end. They were the slice pass's: it
  samples each slice on 0.2 mm cells, and each slice of the wire ends in a tip thinner than a
  cell, its lower edge climbing 11° from the bed, so the grid caught a cell or two of the tip apart
  from the rest, at one height or another as the coil is turned. The slice's outline now joins
  them: the cells its segments cross count as material that joins (not as material that holds),
  and the slice's pieces are followed round from mesh edge to mesh edge. A group joined to held
  material at one end only is held within ten layers (2 mm) of it, as the tip of a coil's 11°
  wire, and starts in mid-air further out; joined at either end (held cells beside it in two
  clusters at least half its length apart), it is an edge facing down bridging between them, its
  span measured through the group's cells (sixteen ways, within 3%) and judged as a flat bridge
  is: a warning past the 5 mm bridge up to twice it, an error further. A group joined to nothing
  starts in mid-air. OmiPrint's tests turn each through eight angles, welded and not: a level bar
  4 or 5 mm between two posts reads nothing, 6 mm a bridge warning (5.9 to 6.1), 12 and 40 mm
  bridge errors (39.8 to 40.9 at 40); a bar 20 mm out of one post, or climbing 1° or 3°, hangs.
  OmiChassis' printed shock springs (245 errors in 30 cases) read none, and so does OmiDrive's
  U-joint cross. OmiDrive keeps 16 mid-air errors, every one an ear of a U-joint yoke whose 45°
  undersides meet in a level edge held only at the yoke's middle, and one bridge error from an edge
  facing down, the slipper spring's closed last turn (12.8 mm); the axle housings' webs over a
  channel beside their cavity (5.8 to 7.5 mm) and the large-bore cross's webs (6.7) are bridge
  warnings, as flat bridges that long are. `print-check-slipper-gearbox`
  pins each body's chord and its spring's one error, that bridge.
- **Below the bed.** A body reaching below its print face by no more than twice its mesh's chord,
  on a mesh that is not exact, is a warning, not an error: its facets, not the part (OmiDrive's
  keyed shaft, 0.053 mm below at a 0.03 chord); deeper, or on an exact mesh, an error.
