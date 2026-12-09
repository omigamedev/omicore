# OmiDrive: a SolidCraft plugin

The driveline of a printed RC model or robot. OmiDrive makes shafts, universal joints, couplings,
bearings, adaptors, differentials, gearboxes and axles, each part a component that prints without
supports in the orientation it marks, joined so that SolidCraft's motion turns and slides it. Its commands sit behind one button,
**Drive**, in the Plugins group on the Model tab, and in the Plugins menu:

| Entry | What it makes |
|---|---|
| `shaft` | **Shaft**: plain, stepped and telescoping shafts in seven profiles, printed lying on a flat, or a bought steel rod with its cut length |
| `ujoint` | **Universal joint**: single and double Cardan joints printed in place, or on bought pins, placed bent and joined so the output ripples as the formula says |
| `coupling` | **Coupling**: rigid sleeves, clamps, jaw couplings with a TPU spider, Oldham couplings, drive dogs, dogbones with their cups, and CVDs |
| `bearing` | **Bearing**: roller and ball bearings printed in place, bushings, thrust washers and seats for bought bearings, in pillow blocks, flanges or inserts on the grid |
| `adaptor` | **Adaptor**: shaft and bearing sleeves, ball-stud bosses and spring perches, joining a bought part to a printed one |
| `differential` | **Differential**: open bevel differentials of 2, 3 or 4 spiders and locked spools, a bevel ring at the side or a spur ring at the centre, with outdrives for the driveline's dogbones and hexes |
| `gearbox` | **Gearbox**: a motor's pinion and spur, an optional slipper clutch, idlers and a differential output in a split or open housing, with the ratio, speed, torque and slip torque worked out |
| `axle` | **Axle**: live and portal beam axles with the differential inside, dead beams, and driven stub axles for OmiChassis' knuckles, ending in OmiWheels' hexes |
| `edit` | **Edit part**: opens the form that made a part you pick, filled in, and changes the part where it is, its joints made again ([Editing a part](#editing-a-part)) |

![A differential, a double universal joint, a telescoping shaft, a jaw coupling, a printed bearing, a pillow block and an adaptor, made by OmiDrive](images/omidrive-landscape.png)

Everything OmiDrive makes is ordinary SolidCraft modelling: sketches extruded and revolved, cut
and joined, named after the part ("Shaft hex 6 x 60 start chamfer", "U-joint yoke A 13 ear 1"). A
run is a single undo step. The plugin needs no file, network or settings access. The pictures here
are SolidCraft's own renders of what OmiDrive made.

## Install

**Requires SolidCraft 0.51.0 or later.** OmiDrive's version follows the SolidCraft release it
targets: 0.51.0 is built for SolidCraft 0.51 and tested on 0.51.2.

Download `omidrive-0.51.0.zip` from the
[latest release](https://github.com/omigamedev/omidrive/releases/latest). In SolidCraft (desktop),
open **Preferences > Plugins > Install plugin…** and pick it. The review lists the SolidCraft
commands it may use (sketches, extrudes, revolves, lofts, coils, Shaft Spline, components, joints
and their couplings, the design's parameters and print faces, and for **Edit part** the parts'
records in the design and the timeline's edits); it asks for no file or network access. OmiDrive's
plugin id is
`omidrive`, so its commands are `omidrive.shaft`, `omidrive.ujoint` and so on.

**Updates.** SolidCraft looks for newer versions itself, at each start and once a day, among the
releases of [omigamedev/omidrive](https://github.com/omigamedev/omidrive). A newer one shows
**Update to …** on the plugin's card in **Preferences > Plugins**.

## The scale and the printer

Every size left at 0 is the 1/10 size drawn at the design's scale, the `omi_scale` parameter every
Omi plugin reads (10 for 1/10; OmiPrint's **Printer profile** writes it): a 6 mm hex shaft 60 long
at 1/10, 3 mm and 25 long at 1/24. A size you type is used as it is. Fits, gaps, walls and the
overhang limit never scale: they come from the printer profile's parameters (a Bambu Lab P2S with
a 0.4 mm nozzle, PETG, when the design has none).

## Shafts

A **plain** shaft is one profile end to end. A **stepped** shaft has two to six segments, each
with its own profile, size and length: journals for bearings, seats for gears, a shoulder where
the size drops (a segment left at 0 is a millimetre less than the one before). A **telescoping**
pair is a slip shaft in a tube, the driveshaft of a car whose suspension moves.

Every printed shaft prints **lying along its axis**, so its layers run along it and carry the
torque: printed upright, a shaft snaps across its layers. It lies on a flat cut where its round
leans 45°, and a stepped shaft's segments all lie on the flat the smallest needs (a larger hex's
bottom face is cut there, and the reply says by how much). The print face is marked on that flat.

![Round, D, double D, hex, square, keyed and splined shafts, and a stepped one](images/shafts.png)

## Profiles

- **Round**: for bearings and bushings; a set screw, a pin or a press fit holds what goes on it.
- **D** and **double D**: a flat (two) a set screw bears on; a double D goes into its bore two
  ways only, so the parts at its ends stay in phase. Across the flat is 0.5 off a D's size and
  0.7 of a double D's unless you give it.
- **Hexagon** and **square**: sized across their flats, lying on a face.
- **Keyed**: round with a printed key on top, the parallel key DIN 6885 gives for the diameter.
- **Spline**: involute teeth cut by SolidCraft's own **Shaft Spline**, about 1 mm module at 1/10,
  with a wide master tooth on top so it goes into its hub one way only. It lies on a flat at 0.9
  of its radius, and what would lean past the printer's overhang is cut away, never added to, so
  it still goes into a hub cut with the Shaft Spline: each side tooth loses what is under a 45°
  face from its flank's root (all of it where less than two lines would be left), a gap's root low
  on the round takes a roof of two 45° faces, and a low tooth's top a 45° face across it. The teeth
  high on the round (their lower flanks no steeper than the printer prints) and the master tooth on
  top keep both flanks and carry in the hub; a tooth lower on a side keeps its upper flank, so it
  carries one way. Counted all round against the Shaft Spline's hub,
  each way, the worse way (the reply's `carrying_teeth` of `of_teeth`): 1 of 4 at 6 mm, 1 of 6 at
  8 (the master tooth: the side teeth go whole there, as at 10, less than two lines being left), 3
  of 8 at 10, 5 of 10 at 12, 5 of 14 at 12.5 (module 0.8), 6 of 14 at 16, 10 of 18 at 20, 14 of 28
  at 30. Those cuts take the lower flanks of the teeth within 30° of the layers, which alone carry
  along them, so few of those still carry (`carrying_in_layers`): none at 6, 8, 10 and 12.5 mm,
  one at 12 and 16, two at 20 and 30. A telescoping pair's slip shaft is filled out to its 45° faces
  instead.

## Ends

Each end is plain, **chamfered** 45° so it starts into its bore, **cross-drilled** for a steel pin
(at most 0.4 of the shaft across; 0.35 of it by default, a 12 mm wheel hex's 2 mm pin on a 6 mm
shaft), or, on a steel shaft only, **grooved** for a DIN 6799 E-clip: a 0.6 mm groove snaps a
printed shaft, which takes a stepped shaft's shoulder instead. The cross hole is upright as the
shaft prints, so it is round, and its pin is pressed in (the printer's press fit on top of its hole
compensation).

## Telescoping shafts

The slip shaft slides in a **hex tube** lying on a face: compact round its bore, balanced as it
turns, and printed without a roof over the bore but its own 45° one. The bore is the slip shaft's
profile with the sliding fit on top of the hole compensation; a splined bore's top teeth would
print in the air, so they go under a 45° roof with a bridge across no longer than the printer
bridges (from 12 mm splines the roof rises above the major radius for it, and the tube is that much
larger), and the master tooth's gap is under it, so the shaft still goes in one way. Its sides take
the slip shaft's reshaped 45° faces, the sliding fit out. The teeth are rated on those within 30°
of the layers whose flank keeps its mate the sliding fit away over half its height or more, each
way, over the overlap less the mouth's lead-in and the shaft's chamfer: at 1.5 times the size, 1.55
times the shaft's own torque at 8 mm (7 teeth, 2 carrying each way), 1.00 at 12, 1.13 at 16, 1.20
at 20 and 30. Where 1.5 times leaves them short the overlap grows, up to 4 times the size: at 10 mm
(one carrying each way) to 24 mm, the tube and the slip shaft 9 mm longer. A 6 mm spline's five
teeth keep none in the band, so its rating is 0, whatever the overlap. The teeth the band loses
lose a flank to the slip shaft's fill under it or to the 45° face the hub's tooth beside it is cut
back under; the bore's roof takes only the master tooth and the teeth under it, outside the band:
with no roof at all the band would keep as many at every size.

- **Travel**: the suspension's change of length and a fifth more; the slider joint has it as its
  limits, from pushed together to pulled out.
- **Overlap**: what stays in the tube at full travel, 1.5 to 2 times the slip shaft's size, which
  keeps it straight under torque. Left at 0, 1.5 times, or for a spline as long as its carrying
  teeth need; a length you give keeps what it has room for, down to 1.5 times, and the reply warns.
- A round slip shaft would turn in its tube and is refused; a hex or a square goes in several
  ways, and the reply says to mark the halves so the joints at its ends stay in phase.

## Bought steel shafts

**Bought steel rod** makes the shaft a reference body of a 2 to 8 mm round, D or hex rod (silver
steel, a ground shaft, hex stock), named `(reference)` so a print check over the design leaves it
out, about seven times as strong in torsion as a printed one. The reply gives its cut length, the
flat to file on a D, the holes to drill and the grooves to cut, and the catalogue bearings whose
bore takes it. A telescoping pair's slip shaft can be the steel one, in a printed tube.

## Strength

The reply gives the torque the thinnest section carries, τ = 16 T / (π d³) over the largest circle
inside it, against an allowable shear of 20 MPa printed (lying, PETG or nylon; a proposal, as no
test data was found) and 150 MPa steel. Give **Torque to check** and it gives the stress, and
warns past the allowable: a 1/10 car's half shaft sees about 0.5 N·m.

## Universal joints

A **single** Cardan joint is two yokes and a cross; a **double** one shares a centre yoke between
two crosses, its pins in phase, so that bent alike the second joint undoes the first's ripple.
Sizes follow DIN 808: outside Ø twice the larger bore (more where the cross and its pins need
it), a single joint 2.1 Ø long, a double joint's crosses 1.25 Ø apart.

The joint is **printed in place, lying on its side**: every part stands on one flat, the axis along
it, the two pin axes 45° either side of up, so every ear and every pin leans 45° and nothing hangs.
The cross is a square ring standing on a corner; its upper sides carry pins out into the upper
ears, and the lower ears carry pins in, through holes in its lower sides, so no pin starts in the
air. Print it straight (**Bend** 0), break the parts free by turning the yokes, and it turns.

The plan for these parts printed them as separate pieces with the yokes' pin axes vertical; a
yoke lying that way hangs its upper ear in the air, so OmiDrive lays the pin axes at 45° instead.

## Cross pins

- **Printed in place**: the pins are the ring's and the ears' own, the printer's print-in-place gap
  round them.
- **1.75 mm filament** and **steel pins**: the ring and every ear have holes instead, a press fit
  in the ring, a sliding one in the ears; four short pins per cross go in from outside once the
  joint is printed. The reply gives their length. M2 or M3 screw shanks do as steel pins.

Each shaft is held in its yoke by a **set screw** tapping its own thread from the top, a **cross
pin** through the hub and the shaft (the shaft's own cross hole), or its fit. Where the bore lying
in the yoke has a flat ceiling (a D's flat, a hex's), the screw's or the pin's hole starts on two
bridge layers square to the bore, so the ceiling is bridged either side of the hole, not left
hanging at the bore's mouth. A hex bore whose top flat is wider than the printer bridges (the larger
hexes) is roofed at 45° up to a short flat; its other five faces key the shaft. The set screw's
thread then runs from the hub's outside only down to the roof, which stands over the hex's flat
the screw bears on, and the bridge layers take a little more: 3.39 mm of thread in place of 4.73
in a 10 mm hex's yoke at 1/10, 4.75 in place of 7.72 in a 16 mm one, 5.55 in place of 9.74 in a
20 mm one. The least left in any yoke is 5.3 turns (a 6 mm hex's M3).

## Angles and speed

The ears are made long enough for the **Max angle**: the reply gives the angle the parts allow,
the bend before a corner of the ring, a pin or the other yoke's ears comes within the gap of a hub,
over the whole swing.

A single joint's output speeds up and slows down twice a turn when it is bent: ω₂ / ω₁ = cos β /
(1 − sin²β cos²γ), between cos β and 1 / cos β, a swing of sin²β / cos β (3.1 % at 10°, 12.4 % at
20°, 28.9 % at 30°). **Bend** places the joint bent that far, joined with revolute joints from
yoke to cross to yoke closing a loop with the output's bearing: drive the input yoke's joint and
the output follows the formula exactly. A double joint takes half the bend at each cross and runs
at constant speed. **Speed (rpm)** warns past Spicer's advisory, about 31.6 / ω, which heavy fast
shafts should keep under.

![A universal joint bent 30°, its input turning a whole turn](images/ujoint-turning.gif)

![A double joint bent 40°, 20° at each cross, beside a splined telescoping shaft](images/driveshaft.png)

## Couplings

- **Rigid sleeve**: bored for a shaft at each end, a set screw on each.
- **Clamp**: split along one side and squeezed onto each shaft by a screw across the slit into a
  nut pocket: holds round shafts with no flat. Each screw head's pocket opens out of the sleeve's
  side under a 45° roof, so no sliver of wall is left where it meets the round, and each screw sits
  far enough from the sleeve's ends for two lines under and over its pocket, the two pockets two
  lines apart. On small bores the sleeve grows between them for it, as little as that takes: 11 to
  13.12 mm on 2 and 3 mm bores, 13 to 16.52 on 4 mm ones (13.5 on 3 and 5), 16 to 16.52 on 5 mm
  ones; a length you give that is shorter is kept, and the reply warns.
- **Jaw with a TPU spider**: two hubs whose 2 to 4 jaws interleave with a spider filling the gaps;
  it takes a little misalignment and damps shocks. Print the spider flat in TPU.
- **Oldham**: two hubs with tongues and a disc with a slot for each, square to each other: shafts
  offset side to side. The disc prints flat, its lower slot a short bridge.
- **Drive dog**: two hubs whose dogs interleave with a degree of play, which come apart along the
  axis.
- **Dogbone and cups**: a bone with a ball at each end, a steel pin through each, plunging in two
  slotted cups as the suspension moves. The slots are as long as the **plunge**; the pin stays
  inside the mouth at full droop and short of the slot's end at full bump. Leaning β, the bone's
  edge is h tan β + (bone / 2) / cos β out at a height h over its ball's centre, and it leans least
  with the ball in by half the plunge: from where it meets the cup's round there at the **max
  angle**, the mouth flares at that angle to the rim. The round still reaches the ball's centre at
  mid plunge, so the cup centres the ball; an angle that would need more is refused. The reply
  gives the angle the cups allow. The bone prints lying, the cups mouth up.
- **CVD**: a dogbone whose wheel cup has round holes for the pin: the bone turns on it there, as
  far as the cup lets it lean, and does not plunge.

Hubs, jaws and cups print standing on their bore's end, so jaw and slot walls are perimeters. Their
jaws, dogs and prongs then stand across the layers: left to the scale, a jaw or dog hub and a
dogbone cup grow until they break no sooner than the printed shaft or bone they drive (a 1/8
dogbone's cups are 21.5 mm across, a 1/5's 33). Hub
A turns on a revolute joint, hub B with it through a gear link of 1; an Oldham disc slides on two
sliders; a dogbone plunges in cup A on a slider limited to the plunge.

![Rigid, clamp, jaw, Oldham, drive dog, dogbone and CVD couplings](images/couplings.png)

## Bores and fixings

Every bore takes any of omicore's shapes: round, D, double D, hexagon, square or a keyway. Its
size is the shaft's; the fit (snug for a hub on its shaft, press, sliding) and the printer's hole
compensation are added. A bore that ends inside a part facing the bed ends in a 90° cone, and holes
across a part standing up are teardrops.

Set screws tap their own thread (ISO 4029, cup point); clamp screws are socket head screws
(ISO 4762) into a hex nut (ISO 4032) whose pocket has a flat on top. The reply lists what to buy.

## Bearings

- **Roller bearing, printed in place**: races and rollers standing on the bed, each roller held in
  the races' grooves by a 45° ridge round its middle, the print-in-place gap square to every face.
- **Ball bearing, printed in place**: each ball on the flat where its round leans 45°, in round
  grooves the print-in-place gap off it, from the bed round to where it leans 45°, roofed at 45°
  up to lips over it; as wide as its balls need. A ball turns any way in its grooves and is
  narrowest across its flat, (1 + 1/√2) times its radius: under it the grooves meet the bed, and
  over it the lips stand, closer than that, so the races hold it in either way up. That takes
  balls large against the gap, 8.8 mm at a 0.4 mm gap, and a bearing larger round its shaft than
  a roller bearing: 30.5 mm round 6 mm at 0.4, 26.5 at 0.3.
- **Plain bushing** and **thrust washer**: a sliding fit; a shaft that is not round turns on its
  corners' circle.
- **Seat for a bought bearing**: a pocket of the catalogue bearing's outside Ø with the hole
  compensation and the printer's press fit, opening upwards onto a backing lip 1.25 in (2.5
  on larger bearings), with a 0.4 lead-in. The catalogue is omicore's: MR63 to 6802 and 6900,
  shielded widths kept.

The outer race stays put, the inner race turns on it, and every roller or ball goes round at the
cage's speed, geared to the inner race. Printed bearings suit pivots, wheels and slow shafts; at a
motor's speed a bought bearing's seat lasts.

![A printed roller bearing apart: its races and a roller with its ridge](images/bearing-apart.png)

## Housings

A bearing goes in a **pillow block** (on a base with two holes, holding a shaft parallel to a
plate; printed on its side face so the bearing's axis stands up, its holes teardrops), a
**flange** (a plate square to the shaft with 2 or 4 bolts, or 3 on a circle), an **insert** (a
plain ring to press into a case), or nothing. A printed bearing's outer race is the housing itself.

Mounting holes lie on the building-block grid: the **Omi grid** (4.8 mm holes 10 mm apart at 1/10,
following the scale) or the **toy grid** (4.8 mm holes 8 mm apart at every scale), so a housing
pins or screws to any Omi plate, beam or mount; or M3 holes with no grid.

![Pillow blocks for an MR105, a printed roller bearing and a bushing, and a 608's flange](images/pillow-blocks.png)

## Adaptors

- **Shaft sleeve**: a bought shaft inside (a motor's D shaft, a steel pin), a printed hex, round,
  D, double D or square outside for the outer part's bore: motor shaft to hex, shaft to shaft, a
  gear's bore to a shaft, a steel pin in a grid hole.
- **Bearing sleeve**: a catalogue bearing on a shaft of another size or profile, its outside a
  press in the bearing's bore (the printer's press fit, the other way round), on a collar against
  the inner race.
- **Ball-stud boss**: a tapped boss for an M2 to M4 ball stud, on a base with grid holes. The
  stud's thread reaches through the boss into the base, so steel carries the boss where it stands
  on the base; the reply gives the thread lengths that reach into the base and still fit the hole.
- **Spring perch**: a flange and a spigot that centres a bought spring on a shaft or a shock body.

The bought shaft is held by a press fit, a hole across for the outer part's set screw, a clamp
slit, or glue. Wheel hexes, set-screw, servo and flange hubs are OmiWheels' `hub`
([omigamedev/omiwheels](https://github.com/omigamedev/omiwheels)); servo horn plates are OmiPower's
`servo-mount`.

![A motor shaft's hex sleeve, a 608's bearing sleeve, a ball-stud boss and a spring perch](images/adaptors.png)

## Differentials

An **open** differential is a case turning on its outdrive shafts, two side gears keyed to them and
2, 3 or 4 spider gears on a cross between them: in a turn the outer wheel runs faster than the
inner, the case at their mean. A **locked** one (a spool) keys both outdrives into the case.

- **Spiders**: 2 always go together; 3 need side gears whose teeth, twice over, 3 divides (15 or
  18), 4 an even number. The spiders and side gears are straight bevels, their cones
  atan(spider / side) and atan(side / spider): 32° and 58° for 10 and 16 teeth.
- **Cross**: a printed cross of 2 or 4 arms (a Y of 3), lying on its flat, or bought steel rod: one
  rod through and two half pins for 4 spiders. Its grooves in both halves of the case hold it.
- **Case**: two halves standing on their outer ends, the cavity and the cross's grooves open
  upwards, the flange's underside a 45° cone; printed pins (or steel dowels) join them.
- **Ring and pinion**: a **bevel ring at the side**, pinned to case half A and printed on its back,
  driven by a bevel pinion at 90° (an axle's layout: 40 / 13 = 3.08 by default), or a **spur ring
  at the centre** between the halves, driven by a gear beside it (a gearbox's). Their module
  grows from 1 at 1/10 until the ring clears the case.

Every gear prints without supports: side gears and the ring on their back faces, the spiders and a
bevel pinion upside down on a flat cut across their toes (a side gear smaller than its spiders
too, without the hub the others reach towards the cross with). The case turns on a revolute joint, the
pinion drives it through a coupling, and each side gear and spider turns on the case: drive the
pinion's joint and both outdrives turn; drive side gear A on its case and the outdrives turn
opposite ways, the spiders spinning at (ω_A − ω_B) / 2 × side / spider. The case's other half, its
ring, cross and pins are held to half A in one rigid group.

![A differential cut open: its case, cross, spiders, side gears and ring](images/differential.png)

![The differential turning, its outdrives at different speeds](images/differential-turning.gif)

## Outdrives

The outdrives are D shafts lying on their flats, out through a bearing each beside the case:

- **Dogbone cup**: the Coupling command's cup, bored for the shaft, its dogbone plunging in it.
  The reply gives the angle its dogbone leans before it meets the cup, as the Coupling command
  reports it.
- **Hex**: a hex end for a hex bore (a coupling, a universal joint's yoke).
- **D shaft**: a plain D end for a set-screw hub.

## Gearboxes

A motor's **pinion** drives the **spur** on the top shaft outside the box; inside, the top gear
drives 0 to 3 **idlers** and the last of them the differential's spur ring. Each idler turns the
output the other way and none changes the ratio: 1 makes a 3-gear box, 2 a 4-gear one. The ratio
is spur / pinion × output / top (60 / 15 × 52 / 20 = 10.4 by default), and the reply gives the
output's speed and the car's top speed from the motor's kV, the battery and the tires, and the
torque multiplier less 5 % at each mesh.

The pinion and spur are sized by **module** or by RC cars' **diametral pitch** (32P, 48P, 64P).
Half A's floor is the **motor's plate**: the motor's body sits in a recess the can's size and a
clearance across, its shaft on the pinion's axis (a Pololu 37D's is 7 mm off its face's centre),
its screws and boss in slots along the mesh for pinions of five teeth more and up to five fewer
(fewer only as far as the motor stays clear of the box). A screw whose slot would run into the
boss's has nothing to bear on and is left out: a cross-drilled face bolts by the pair across the
slot. The pinion and spur stand half a millimetre clear of the motor's boss where it stands out of
the plate, and of its screws' heads where their teeth reach over them; a motor whose shaft cannot
reach that far is refused. The motors are omicore's table, which OmiPower's mounts share. A box
without idlers sets the differential so close to the top shaft that a large spur would reach its
outdrive; that is refused.

The **housing** is two **split halves**, a floor and walls round the gears each, joined by four
printed pins pressed into the posts at its corners, or by M3 screws through half B into pilots in
half A; or an **open frame**: two plates on four posts on the Omi grid, the plates reaching round
the posts wherever the grid puts them, the gears in the open. The shafts run in bought bearings
from omicore's table (or printed bushings), their seats in the floors; the idlers turn on posts.
Each part prints flat. The posts and the idlers' posts stand across the layers, so the screws reach
past their roots into half A's floor: each post's screw passes clear down the post and cuts its
thread in the last 6 mm, and an M3 screw runs from half B through each idler's post and journal,
free in the journal, and threads half A's shoulder and floor (at 1/12 and smaller a journal is too
thin for one). The journal bottoms in half B's socket before the screw can pinch the idler. Where no length sold reaches far enough, the
screws' heads sink in counterbores in half B's outer face, a sacrificial layer over each that the
screw breaks through.

![A gearbox with one half of its case opened out: its gears, the slipper clutch's spring and the outdrive cup](images/gearbox.png)

## Slipper clutches

A slipper clutch lets the spur slip on its shaft past a torque, so a landing or a stall does not
strip the gears. The spur turns free on the hub's boss between TPU **pads** (one, a thrust washer
on its other face, or two), squeezed by a **pressure plate** and a **spring** that a screw on the
shaft's end compresses. The top shaft ends where the spring, squeezed as far as you ask, ends: an
M3 screw and a washer in the pilot in its end, tightened home, squeeze it that far. The slip
torque is T = n μ F r: n friction faces, μ = 0.35 for TPU on steel washers, F the spring's force
(its rate times its squeeze), r the pads' mean radius.

The spring is **printed** (a coil of diamond wire, standing on its base ring, every face at 45°,
its rate k = G a⁴ / (5.586 D³ n) for its square wire) or **bought**, its rate from its maker's
sheet. The reply gives the spring's force and the slip torque at the spur, at the motor and at the
output.

## Axles

A **live beam** carries the differential in its middle: its bevel ring at the side, the pinion's
shaft forward in two bearings back to back in the neck, held there by the pinion's thrust (a
straight bevel's is always away from its apex) through a shim washer. The half-shafts run from the
side gears out through the tubes to two bearings at each end, where OmiWheels' **pinned hex** goes
on: its pin through the shaft's cross hole, an M3 screw and washer in its end.

The housing splits on the plane through the axle and the pinion into an upper and a lower half,
each printed on that face: its domes rise from the bed, and every hollow inside is roofed at 45°.
The differential's chamber fits inside the pumpkin's round, a wall under it: a teardrop round the
case, pointed, or up to a flat the printer bridges where the round has no room for the point, and
round the ring and the case's flange two bands turned about the axle, their roofs 45° or steeper
along it up to short flats (4.5 mm at the defaults), 1.5 mm clear of the ring and the flange. The
pumpkin, its link mounts and their bolts' holes are where they were; only a large ring or spider
grows the upper half's round, by what the warning says. The neck keeps
a wall over the pointed roofs of the pinion's chamber and its bearings' pocket, the chamber starting
at the pinion's toe. Four **M3 screws** join the halves through bosses beside the tubes, so the
housing opens to service the differential; each hole is cut last, through all the half has over
it. On short tubes (portals from 1/14, beams from 1/18) the neck stood over the boss on its side,
whose hole OmiDrive 0.51 left closed, so no screw could go there: that boss now moves, in both
halves, to the nearest place with two lines of wall round its hole and nothing over its screw's
head: beside the end housing on the neck's side where there is room, else on the other side.
Everywhere else the screws are where they were. The pinion shaft's bore through the neck's outer wall is
pointed on top, as the pocket inside it is.
With **printed bushings** the half-shafts slide in the housing beside the differential and at each
end, the bore between them clearing them.

- **Link mounts**: lugs under the tubes for the lower links, with one upper lug on the pumpkin for
  a 3-link, an upper **fin** for a 4-link, its M3 bolt (a threaded rod where it is long) through
  it and the two upper links' rod ends, or a lug for a panhard bar. A lug stands out of the split
  face, across the layers: its sides flare at 45° into the tube and the bosses beside it, and its
  plate is thickened until its root carries across the layers what a plain plate carried along
  them; its bolt's hole keeps three lines of wall each side.
- **Dead beam**: no differential: stubs pressed into its ends carry OmiWheels' free-turning hubs.
- **Stub axle**: a driven stub for an independent corner, through OmiChassis' **knuckle**'s two
  bearings (give the knuckle's thickness), the Coupling command's dogbone cup on its inner end.

The track grows from 190 mm at 1/10 until the differential and the ends fit; a track you type is
used as it is. The tubes, the end housings and the wheel hex follow the scale. Drive the pinion's
joint and both wheel ends turn; drive side gear A on its case and they turn opposite ways.

![A live beam axle with a 4-link's mounts](images/axle-beam.png)

## Portal axles

A **portal** axle ends in a gear box at each wheel: the half-shaft's gear drives the wheel's gear
below it, by m (z₁ + z₂) / 2 (18 mm for 12 and 24 teeth of module 1), raising the axle that much
off the ground and reducing the speed by z₂ / z₁ more: 2:1 by default, the axle's whole ratio the
ring and pinion's times it.

Each box is two parts: the **box** outboard, printed on its floor, the wheel's stub out through it,
and its **cover** inboard, printed on its face to the gears, screwed to the box by three M2 screws.
Each shaft runs in a bearing in each. The cover's **spigot**, pointed above and below as the
housing's hollows are, sits in the housing's end, so the box cannot turn about the axle.

The wheel's stub turns on its own joint, coupled to the half-shaft's: the half-shaft turns in the
housing as well as with its side gear, a loop through the case that SolidCraft moves as a whole,
so the stub follows the case's turn and the differential's together.

![A portal axle: the box and cover at each end, the wheel's stub below the half-shaft](images/axle-portal.png)

## Fits and printing

Every printed fit is the printer profile's hole compensation plus a fit class: press, snug,
sliding or loose. Parts printed together keep the print-in-place gap (`print_gap`, or the larger
of it and the layer gap above one another); 45° faces get √2 of it radially, so the gap square to
them is the gap.

Each part marks its **print face**, so a 3MF or STL export laid on print faces, or **Send to
Slicer**, lays it flat in the orientation it was designed for. Parts printed together (a universal
joint, a printed bearing) print where they are: send them as they lie, together, not laid one by one
on their print faces.

A form's live preview leaves out print faces and joints. Placement: **Plane** puts the part's axis
along Z (XY), Y (XZ) or X (YZ); on YZ a universal joint lies as it prints.

## Editing a part

Every shaft, universal joint, coupling, bearing, adaptor, differential, gearbox and axle keeps the
inputs it was made with in the design. **Edit part** (`omidrive.edit`, under **Drive**) asks you
to pick a part's body or one of its faces, and opens the form that made it, filled in: change any
input and **Apply**, and the parts change where they are. Picking any part of a set (a spider of
a differential, an idler of a gearbox, a portal gear of an axle) opens the set's form.

- **In place.** A part whose steps stay of the same kinds keeps its component, its sketches and
  its features (a shaft's Shaft Spline too), which take the new inputs, so features you added to
  it afterwards keep what they refer to. A sketch or feature the new inputs leave as it was is not
  touched, and a part that stays where it was is not moved. A part that now takes other steps
  (another end on a shaft, another kind of coupling) keeps its component and is built again in it.
  A part the inputs no longer make (a spool's spiders) goes with its component, and one they add is
  made; a part placed another number of times (a bearing's rollers, a case's pins) is made again.
  The reply says `"edited": "in place"` or `"rebuilt"`; `failing` lists any later feature of yours
  that no longer computes.
- **Joints.** The joints hold the parts still, so they go first, all in one call, and are made
  again: the revolutes and sliders, the gear couplings (a bearing's rollers, a differential's
  pinion and spiders, a gearbox's train, a portal's gears) and the rigid groups that hold a case's
  other half, its ring and its pins. Each joint you turned or slid is turned or slid as far again,
  and what is coupled to it follows; a universal joint's loop closes again from its input.
- **Where you put it.** The parts stay where you moved them, and each is laid on its print face
  again.
- **Your names stay.** Names follow the new inputs ("Shaft hex 6 x 80"), except names you gave.
- **Scripts** edit a part by running its command with `op`, the record's key that the Edit form
  fills in, and only the inputs that change: `omidrive.shaft {"op": "1", "length": 80}`. The rest
  come from the record. An input shown only for some choice needs that choice given with it (a
  segment's profile with the shaft's kind), as SolidCraft 0.54 drops it otherwise. An input the
  part as made would not read is refused, with the field to give with it.
- **One run's host calls.** An edit runs within the 256 host calls SolidCraft gives a command. The
  axle is the largest: changing one of its sizes at a time fits, its differential's module or gears
  the most (about 240 calls, as they touch most of its parts), but changing the differential's
  module or gears together with another of its sizes (the ring and pinion, the track) can run
  out, as can changing a gearbox's three modules (the spur's, the gears', the differential's) at
  once. SolidCraft then stops the edit and leaves the part as it was: change fewer at a time, or
  make it again.
- The records live in the design: they are there after it is saved and opened again, they follow
  **Undo**, and a design opened without OmiDrive keeps them as they are.

## The Omi plugins

OmiDrive is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

| Plugin | What it makes |
| --- | --- |
| [OmiGears](https://github.com/omigamedev/omigears) | Gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives |
| [OmiPrint](https://github.com/omigamedev/omiprint) | The printer profile and its test pieces, a print check, support-free screw holes, and Split |
| [OmiWheels](https://github.com/omigamedev/omiwheels) | Rims, tires, hex hubs and tracks |
| **OmiDrive** | Shafts, U-joints, couplings, bearings, differentials, gearboxes and axles |
| [OmiChassis](https://github.com/omigamedev/omichassis) | Ball joints, arms, knuckles, shocks, steering, grid blocks and brackets |
| [OmiPower](https://github.com/omigamedev/omipower) | Battery holders with contacts, motor and servo mounts, and trays |
| [OmiMold](https://github.com/omigamedev/omimold) | Molds for casting resin and rubber, silicone mold boxes and tire ring molds |
| [OmiLaser](https://github.com/omigamedev/omilaser) | Laser-cut plates, boxes, gears and engraving jigs, the kerf made up |
| [OmiLaser Export](https://github.com/omigamedev/omilaser-export) | LightBurn projects and laser SVGs of OmiLaser's parts |

## Building from source

OmiDrive is built from [omicore](https://github.com/omigamedev/omicore), the code all the Omi
plugins share, held here in `core/` and pinned to the commit each release is built from:
`plugins/omidrive/` there holds its commands, forms, icons, pictures and tests. Changes to the plugin
are made, and issues opened, in omicore.

```bash
git clone --recursive https://github.com/omigamedev/omidrive
cd omidrive
./build.sh          # builds omidrive-<version>.zip from core/
./build.sh --test   # and runs its host tests in SolidCraft
```

`./build.sh` needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools` and Python 3; with
`solidcraft-cli` on the `PATH` (or `SOLIDCRAFT_CLI` set to it) it also checks the package in
SolidCraft. A release is made by `./release.sh` with the GitHub CLI: see the
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#publishing-in-the-plugins-own-repository).

## License

[MIT](LICENSE).
