# OmiChassis: a SolidCraft plugin

The corners and the frame of an RC model, to 3D print. OmiChassis makes ball joints, rod ends and
links, suspension arms with their pivot mounts, steering knuckles and hub carriers that take
OmiWheels' hex hubs, coil-over shocks with printed or bought springs, steering linkages solved for
the Ackermann you ask for, driven from a servo through a printed servo saver, and the grid's
blocks and brackets the rest is pinned to. Every part is a component that prints without supports
on its marked face, and the parts that move are joined, so SolidCraft's motion steers the wheels
and works the shocks. Its commands sit behind two buttons, **Corners** and **Frame**, in the
Plugins group on the Model tab, and in the Plugins menu:

| Entry | What it makes |
|---|---|
| `balljoint` | **Ball joint**: printed ball studs, rod ends with a snap or a screwed cup, links of a fixed length or on a bought threaded rod or turnbuckle, and cups for bought 4.8, 5.8 and 6.8 mm pivot balls |
| `arm` | **Suspension arm**: lower and upper A-arms and trailing arms, on a printed, steel or screw hinge pin, in a printed bore or flanged bearings, with their pivot mount on the grid |
| `knuckle` | **Steering knuckle**: front knuckles on ball studs or a kingpin in a C-hub, with caster, KPI and a steering arm, and rear hub carriers; a stub axle or bearing seats for OmiWheels' hex hubs |
| `shock` | **Shock absorber**: a coil-over with a printed body, cap and collar on a 90° thread, friction, oil, air or no damping, a printed or steel shaft, eye or ball-cup ends, and a printed diamond-wire spring or a bought one, its rate worked out |
| `steering` | **Steering linkage**: bellcranks and a drag link, or a rack and pinion, driven by a servo through a printed servo saver, the tie rods made as ball joint links, and the knuckles they steer |
| `block` | **Grid block** (Frame): beams straight or bent, corners, tees, plates and cube connectors on the Omi or the toy grid, and friction, snap and axle pins, cross and hex axles and spacers |
| `bracket` | **Bracket** (Frame): angle brackets with 45° gussets, U channels, gusset plates, tube clamps, body posts, shock towers, servo mounts, the steering's post and TPU bumpers, their holes on the grid |
| `edit` | **Edit part** (Corners): opens the form that made a part you pick, filled in, and changes the part where it is, its joints made again ([Editing a part](#editing-a-part)) |

![A front axle: two knuckles on their A-arms, the bellcranks, drag link and tie rods](images/omichassis-landscape.png)

Everything OmiChassis makes is ordinary SolidCraft modelling: sketches extruded, revolved and
coiled, named after the part ("Rod end 6 snap M3 seat", "Knuckle left axle hole"). A run is a single undo
step. The plugin needs no file, network or settings access. The pictures here are SolidCraft's own
renders of what OmiChassis made.

## Install

**Requires SolidCraft 0.51.0 or later.** OmiChassis' version follows the SolidCraft release it
targets: 0.51.0 is built for SolidCraft 0.51 and tested on 0.51.2.

Download `omichassis-0.51.0.zip` from the
[latest release](https://github.com/omigamedev/omichassis/releases/latest). In SolidCraft
(desktop), open **Preferences > Plugins > Install plugin…** and pick it. The review lists the
SolidCraft commands it may use (sketches, extrudes, revolves, coils, cylinders, components, joints
and their links, the design's parameters and print faces); it asks for no file or network access.

Sizes left at 0 come from the design's scale (`omi_scale`, 10 for 1/10 when there is none): a
1/10 car's ball is 6 mm, its arms 70 and 55 mm, its shocks 95 mm, its grid 10 mm, its wheelbase
260 and its kingpins 160 mm apart.

## Ball joints, rod ends and links

![A ball stud, rod ends with a snap and a screwed cup, a printed link and a turnbuckle link](images/ball-joints.png)

| Make | What it is |
|---|---|
| **Ball stud** | A printed ball on a 45° cone and a flange: it prints standing on the flange, so nothing overhangs. An M3 set screw holds it in its part, half in each |
| **Rod end** (default) | A cup that holds the ball, on a shank with a hole for an M3 (or M4) threaded rod, and its ball stud in it |
| **Link** | Two cups a fixed length apart, ball to ball: one printed part, or two rod ends on a bought threaded rod or turnbuckle |

**Ball**: printed (6 mm at 1/10, at least 4.8 so its screw fits; the stud takes the largest
thread its neck can hold), or a bought steel pivot ball of 4.8 or 5.8 mm on M3 or 6.8 mm on M4,
which the cup is sized for and which is shown as a reference body.

A rod end turns every way on a ball joint about its ball's centre; a link swings on its first
ball, its second ball swinging in the other cup.

### Cups and the fit of the ball

| Cup | How it holds the ball |
|---|---|
| **Snap lip** (default) | A lip 0.25 mm narrower than the ball (0.5 in TPU), split into 3 to 6 fingers that spring open as it snaps in. The lip's underside leans within the overhang limit, and the ball keeps 10° and more to swing |
| **Screwed ring** | The cup is open to the ball's equator; a ring held by two M2 screws, cutting their thread in the cup, holds the ball. It comes apart without force |

**Seat fit**: the seat is the ball, the printer's hole compensation and one of the profile's fits:
snug (the default, 0.15 mm on the P2S: it turns with little play), sliding (0.35: it turns
freely) or press (−0.05: a little friction holds it where it is put). Cups open upward as they
print; the seat's floor is a cone, the mouth flared.

The reply's **misalignment** is how far the ball swings every way before its neck meets the lip,
or its stud's flange (a bought ball's shoulder) meets the cup's top: 22° for a 6 mm ball in a snap
cup, 12° in a screwed one. A printed stud has two millimetres of neck under its cone for that, and
a rod end's shank, which rises past its cup round the rod, is cut back round the cup clear of the
flange.

### Links and turnbuckles

A **printed rod** makes the link one part, a bar between two cups: a fixed length, so print
another to change it. A **threaded rod** or a **turnbuckle** (left- and right-hand threaded, to
change the length in place) joins two rod ends; the reply gives the rod's length, what the shanks
leave of the link's length, and how deep it goes into each.

## Suspension arms

![A lower and an upper A-arm, a clevis arm on bearings and a trailing arm, with their mounts](images/arms.png)

| Arm | What it is |
|---|---|
| **Lower A-arm** (default) | A wishbone printed flat as it is used: a hinge boss along its inner edge, a ball cup or a pin clevis at its outer end, shock holes along it. 70 mm at 1/10 |
| **Upper A-arm** | Printed the other way up, its cup opening down onto the knuckle's upper ball. 55 mm at 1/10 |
| **Trailing arm** | Swings about a pin across the car, the wheel's axle in its far end: printed on its side, so both bores stand upright and round |

The arm swings on a revolute joint about its hinge pin, held to its mount, between −30° and 30°;
the mount holds the pin as high over its base as the arm's plate and boss come below it through
that swing.
**Pin yaw** turns the pin in plan view and **pin pitch** tilts it along the car (anti-squat and
kick-up); the reply gives the axis. The mount's ears stay square to the grid, so a turned or
tilted pin stands them further apart: the boss's ends, square to the pin, and the plate beside
them stay the print-in-place gap clear of the ears through the whole swing.

### Pivots, pins and bushings

**Hinge pin**: printed (lying on a flat, with a head: 3 mm at 1/10, at least 2.5), a bought steel
pin held by E-clips, or an M3 or M4 screw with a nylon-insert nut. A printed pin is held by a
piece of 1.75 mm filament through a hole across its far end, 3 mm past the ear, where that hole
leaves two printed lines either side (a pin of 5.4 mm and more on a 0.4 mm nozzle), else by a 1 mm
wire or an R-clip through a 1.3 mm hole (4.5 mm and more). A thinner pin, as the scale's is at
every scale, has a groove 0.3 mm deep round that end instead (a 2.4 mm core in a 3 mm pin, round
above its flat and coming down to the bed at 45°, 1.29 mm wide there, two printed lines or more)
and a **printed C-clip** beside it: a flat ring 1 mm thick, 0.7 mm past the pin, its mouth up to
0.4 mm narrower than the core and opening out along its radii, so it opens over the core once, in
its plane along its layers, and holds there. Each half of the ring bends as a curved beam as the
mouth opens; the mouth is made only as much narrower as keeps the strain at the ring's back within
what the material takes once (a snap fit's repeated design strain over 0.6: 1.7 % PLA, 2.7 %
PETG, 2.5 % ASA), 0.05 mm at a time: on a 3 mm pin 0.15 mm in PLA, 0.3 in PETG, 0.25 in ASA (2.5
mm: 0.1, 0.2, 0.15; 4 mm: 0.3, 0.4, 0.4). The reply's layer-lines line for the clip gives its
strain against that limit. Where even the core would print narrower than two lines (under 2.4 mm on a 0.4 mm
nozzle), only the pin's fit holds it, and the reply warns of it and names the steel pin. Each
pushes out to take the arm off, the clip off first; a printed kingpin is held the same way. **Arm turns in**: its own bore, a sliding fit on the pin, or a bought flanged
bearing at each end of each bore (a press fit). The mount's ears hold the pin snug.

### Shock holes and ball seats

Up to six holes along the arm, from 55 % of its length to clear of its outer end, take the shock's
lower ball stud or an M3 screw; where that puts them too close together on a short arm they start
as far in as 40 %, and an arm's length from the scale is long enough for them. A ball cup at the
outer end is the ball joint's: the same seat fit and lip. A **pin clevis** instead has two lugs and
a pin across them, for a C-hub's or a hub carrier's boss.

### Pivot mounts and the grid

**Build its pivot mount** makes the base that holds the hinge pin: two ears either side of the
arm's boss and a plate with the grid's holes (Omi's 10 mm grid, or the TOY grid), so it bolts to a
chassis plate. Leave it out to hold the pin in a part of your own. The ears stand across the
layers, so each **flares at its root**: beside the ear in front and behind, and out on its outer
face, as far up as each height needs, so that it is sized to match the plain ear printed along its
layers. The flares stay the print gap clear of the swinging arm, clear of the grid screws' heads
and of the pin's head, clip or nut on the outer face; where they reach past the base's rounded
end, a pad under them carries them to the bed. Each flare and pad reaches a printed line or more,
or none. At 1/10 the default mount's ears flare 0.9 mm behind and 2.9 mm out in PETG (1.8 mm out
in PLA; 5.5 mm in front, 0.9 behind and 1.5 out in ASA); in TPU they need none. So the mount no
longer fits its base's footprint along the pin: at 1/10 its pads stand 2.2 mm past each end of
the 40 mm base in PETG (44.4 mm in all; 1.1 in PLA, 0.8 in ASA), and 1 mm at 1/8, 3 at 1/12,
1.15 at 1/16 and 2.5 at 1/28 in PETG; the reply gives the length and the reach past each end.
Kept inside the footprint, with no out flare, the default ear would carry 0.77 times the plain ear
in PETG (0.93 PLA, 0.49 ASA). A front flare past the base's edge stands on the pad's ledge, which
is counted whole, as though it held the flare as firmly as the base does (the reply says how far
past the edge and how long the ledge is): in ASA at 1/10, 5.5 mm past it on a ledge 5.5 mm long.
Where the arm swings or the screws' heads stand too close for that, the reply says how far short
the ear is (see the limits below).

## Knuckles and hub carriers

![A ball-stud knuckle, a kingpin knuckle in its C-hub, a rear carrier and a knuckle on bearings](images/knuckles.png)

| Knuckle | Pivots |
|---|---|
| **Steering knuckle** (default) | **Ball studs** top and bottom, in the arms' cups: a true double wishbone, the steering axis through the balls. Or a **kingpin in a C-hub**: the knuckle turns on a pin through the C-hub, which carries the caster and goes on the lower arm's clevis and a camber link. With the tie rod behind, the arm's ball, its stud and the tie rod's cup swing in towards the C-hub as the knuckle steers, so the C-hub is **relieved** on the arm's side, from its bed up the top jaw, as far as keeps them the print gap clear through the lock, with the margin its points half a millimetre apart and its poses a degree apart leave, leaning no more than 45° and keeping three printed lines beside the kingpin's hole and round the camber stud's seat in the spine (from 1/16 down, where the arm's parts pass over the seat, the seat is moved across away from the arm as far as leaves them; where the spine is too narrow for three either side, to the middle of what the relief leaves, two lines or more either side: 1.68 mm on the default, which the reply gives as `camber_stud_seat_moved_mm`; where not even two would be left, the lock is limited, below), and its top jaw's leg is set over on the other side by as much, as far as that stays clear. The top jaw stands across its layers, so a wing on its side away from the steering arm is sized to match the plain jaw printed along its layers, standing on a foot that widens the spine under it and runs along the kingpin from the jaw at least as far as the wing reaches out, so that it is a ledge and not a tongue. It stays the print gap clear of the arm's ball, its stud, the tie rod's cup, the tie rod and the wheel through the whole lock, the wheel as OmiWheels makes it at its offset; the tire's inner side swings in over the wing towards the lock, and the relief bites the jaw's leg low down where the wing is already as far out as that leaves room for. So the leg is also thickened along the kingpin on its outer face, as far as stays clear and up to three printed lines under the kingpin's hole, and the spine is roofed between the jaws into the room the knuckle's flat inboard face leaves at the lock (2.5 mm at 1/10), so that the spine under the top jaw carries the jaw's bending (1.11 times the plain jaw at 1/10, which the reply rates). At 1/10 the top jaw carries 1.00 times the plain jaw in PLA, 1.04 in PETG, 0.78 in ASA. Where the relief for the lock asked would bite the top jaw and leave it less than half the plain jaw's, or come within two lines of the camber stud's seat, the knuckle is **planned again at a smaller whole lock** whose own relief does neither and whose arm's parts are clear (an arm from the scale lengthened for that lock). It is searched within a bound on the work: down a ladder five degrees a step from the lock asked to the first rung that keeps them, then up a degree at a time while the bound lasts. The reply says "lock limited to N° of the M° asked" and why; where the bound stopped it climbing, that a degree or two more may be possible, and where it stopped it going down (taking the ladder's bottom rung, 5° or less), that more may be: ask for it to try. The lock it gives is clear as built, asking for it gives exactly it, it is never held straight where a rung of the ladder steers, and over the tests' grid it is never more than 5° under the best lock found by asking each whole degree. At 1/10 with a 45° lock on 10° of caster, 41° in ASA (PLA and PETG turn the whole 45°); on 25° of caster 36° in PLA and PETG, 31° in ASA; on 30° of caster 27° for a lock asked from 30° to 40°, 26° for 45°. With the tie rod in front nothing is relieved; in ASA the wing reaches no further than its foot can run, to past the camber stud's seat, and the leg's thickening makes up the rest (1.11 at 1/10). In TPU, whose layers bond about as well as its lines, there is no wing, but the set-over and the thickening make up the relief's bite as far as they stay clear, as in the others (0.58 of the plain jaw's section at 1/10, which the reply calls weak: a section short of its load is short in TPU too). The bottom jaw has no room for one beside the clevis, and the jaws' sides beside the kingpin's hole take a pull towards the wheel across their layers: the reply says both are weak |
| **Rear hub carrier** | Ball studs, or a **hinge pin** through its foot (the lower arm's clevis) and a camber stud at the top. It does not steer; its arm takes a toe link |

A knuckle prints **flat on its inboard face**, the axle near upright: its studs' seats and its
kingpin lie flat, as round pilots and teardrops, and its steering arm stands on the bed under a
sloping top. The **steering arm** (15 mm at 1/10) points back and in with the tie rod behind the
axle, or forward and out in front of it, at the angle the steering solves for. An arm from the
scale is the scale's (9.5 mm at 1/16, 5.5 at 1/28), as the rack's from the scale, so that a
knuckle and the rack steering from the scale go together at every scale, and the bellcranks' down
to 1/12 (160 mm of kingpins at 1/10), reaching the whole 30° lock. From 1/16 down the bellcranks'
arms are longer (12 mm on a standard servo, below): their reply says so, and the knuckles must be
given the same **arm**. On a kingpin, the C-hub's relief keeps the arm's parts clear of it down to
1/12. From 1/16 down the arm's ball, the tie rod's cup and the tie rod (which do not shrink with
the scale) meet the C-hub even straight on with the scale's arm, so a kingpin knuckle's arm from the
scale is lengthened to 10.5 mm (10 at 1/16 with the tie rod in front): it then no longer matches the
rack's (the scale's, 9.5 mm at 1/16 down to 5.5 at 1/28, as a ball-stud knuckle's), and both replies
say so with the number. Give the rack the knuckle's **arm**, or use ball-stud knuckles. With more caster or lock than that relief clears, the
arm is made as long as keeps them clear, and no longer than keeps its ball and the tie rod's cup
the print gap clear of the wheel's rim (at 1/10: 17.5 mm with a 45° lock on 15° of caster, 19.5 on
20°, 20.5 with a 40° lock on 25°): the reply says so, and the steering's **arm** must be set the
same. A length is kept only where its relief also leaves the top jaw half the plain jaw's and the
camber stud's seat its wall; where none up to twice the scale's (or 25 mm) does, the lock is
limited, as above. An arm you give is kept: where its parts are not clear, the reply warns how far
in they come and how far the knuckle turns clear, and its joint turns no further. From 1/16 down the knuckle's
parts do not shrink with OmiWheels' wheel, and the default arm's tie-rod cup comes 1 mm or more
into its rim's barrel through the lock: the knuckle's and the steering's replies warn of it, so
check the wheel you fit. At 1/24 and 1/28 a kingpin knuckle's C-hub's jaws, which do not shrink
with the wheel either, come into the rim's edge beside the kingpin as it steers (1.17 mm and
2.28 mm with the tie rod behind, 0.1 and 0.26 in front): the reply warns of it with the number.
**Side**: a right
knuckle is the left one mirrored. A front knuckle steers on a revolute joint about its steering
axis, as far as its **lock** each way.

### Caster, KPI, scrub and trail

The steering axis leans back by the **caster** (10° by default) and in at the top by the **KPI**
(kingpin inclination, 0°). The knuckle is drawn flat and leans its axle instead, so it still prints
without supports. The reply gives what the corner does on the road:

- **Scrub radius**: where the steering axis meets the ground, from the tyre's middle: the wheel's
  offset from the axis, less r tan(KPI). Small and positive is usual.
- **Trail**: how far the axis meets the ground ahead of the tyre's contact, r tan(caster) less the
  axis' offset along the car. It makes the wheels come back straight.
- **Camber at lock**: how much the caster and KPI lean the inside and outside wheels as they steer.

### Axles and wheel hubs

The axle takes OmiWheels' hex hubs (7, 12, 14, 17 or 24 mm, from the scale by default: 12 on a
5 mm axle at 1/10):

| Axle | What goes in |
|---|---|
| **Printed stub axle** (default) | A stub printed lying on a flat, pressed in: OmiWheels' free-turning hub turns on it, held by a screw and washer |
| **Steel stub axle** | A bought steel axle pressed in, the hub held by an E-clip or a collar |
| **Bearing seats** | Two bought bearings (MR115 for a 5 mm axle) in press-fit seats, for a driven axle carrying OmiWheels' pinned hub; the bore between them passes the axle clear |

The **wheel's diameter** (85 at 1/10) places the knuckle's balls and the scrub radius.

## Shock absorbers

![Three shocks: an air shock with ball cups on a bought spring, an oil shock on a steel rod and a friction shock compressed, these two on printed springs, each with the spring to print beside it](images/shocks.png)

A coil-over shock: a printed **body** with a 90° thread on its top, a **cap** screwed onto it
carrying the upper end, a **collar** on the same thread that the spring bears against, a **piston**
on a printed or steel **shaft**, and the **lower end** with the perch the spring stands on. 95 mm
eye to eye at 1/10 (1/10 buggies run 85 to 105, crawlers 90 to 120), never under 48 mm.

The **stroke** is about 0.31 of the length, the share every real shock in the research has, and
0.2 to 0.4 of it: the ends, the cap and the bore's floor and piston set the most a length can
have, which the refusal names. The body is what the length leaves, holding the floor, the piston
and the stroke with a millimetre at each end.

The reply gives the **travel**, the **installed lengths** (the shock's and the spring's, extended
and compressed), the spring's **rate** and its force at each end of the stroke, the gap the coils
keep at full stroke, and with an **installation ratio** the **wheel rate** (k × ratio²), the
**ride frequency** of the corner's mass on it, f = √(k/m) / 2π, and its **sag**: the corner's
weight at the shock (its mass × g / the ratio) over the rate, less the preload, at the shock and
at the wheel and as a share of the stroke. It warns when the corner sags more than two thirds of
the stroke, leaving it little bump travel, or when the spring cannot carry it at all and it sits
on its bump stop.

With **Joints**, the body turns about its upper mount, and the lower end, the shaft and the piston
slide on it through the stroke. A printed part cannot bend, so the spring fitted on the shock is a
reference made of its coils, each sliding its share of the travel on a motion link: drive the lower
end's slide and the spring closes up. The spring to print stands beside the shock.

![A shock compressing through its stroke, its spring closing up](images/shock-motion.gif)

### Dampers, shafts and seals

| Damper | How it works |
|---|---|
| **Friction** (default) | An O-ring in a groove round the piston drags on the bore; the cap is vented. Works on a printed shaft |
| **Oil** | Silicone oil through holes in the piston (3 of 1.4 mm in a 12 mm bore: more or larger holes damp less), an O-ring sealing the steel rod in the body's floor, and over the oil a bought **bladder** under a vented cap or an **air gap** bled through an M2 screw. Its body can be a bought pipe ([below](#a-pipe-for-the-body)) |
| **Air** | A sealed cap: the air over an O-ring piston springs and damps; the steel rod sealed by an O-ring |
| **Spring only** | No damping: the piston only guides the shaft, two vents letting the air by with two lines of wall round each; a piston too small for that has none, and the air passes round its loose fit |

A **printed shaft** (4 mm at 1/10) prints lying on a flat; the D that flat makes keys it into the
piston and the lower end, held snug. A **steel rod** (3 mm at 1/10, or piano wire) is pressed and
glued in, and is what oil and air need: an O-ring seals only on a round, smooth rod. The O-ring
grooves' roofs lean 45° so they print without support; the reply names each O-ring's size.

### A pipe for the body

An oil shock can take a bought **pipe** for its body: a length of PVC pipe or acrylic tube, whose
extruded bore is smooth and has no layer lines for the oil to weep along. Only oil takes one: a
pipe asked of another damper is refused, as it holds nothing to seal. The pipe is cut to the
length the reply gives, its ends square and deburred, and two printed caps close it, each sealed
by an O-ring of yours.

| Pipe | Outside × bore (mm) |
|---|---|
| **To suit the scale** (default) | The metric pipe nearest the printed bore that builds: conduit 16 at 1/10, pressure pipe 16 at 1/8, tube 12 at 1/12. Smaller scales need a longer shock than their own: the refusal names the length, 76 mm for tube 12 |
| **Conduit 16, 20, 25** | Rigid PVC electrical conduit (EN 61386): 16 × 13, 20 × 16.9, 25 × 21.4 |
| **Pressure pipe 16, 20** | PVC-U PN16 (EN 1452): 16 × 13.6, 20 × 17 |
| **1/2" schedule 40** | 21.3 × 15.3 (ASTM D1785, the average bore) |
| **Tube 12** | Acrylic or PVC tube with a 1 mm wall: 12 × 10. A 10 × 8 tube's plug is too small for a screw to hold clear of the shaft |

A pipe is made to its outside diameter, and its bore depends on the maker, so give the bore you
measure in **Bore** and any other pipe's outside in **Pipe outside Ø**. The shock comes with a
**gauge**: five steps 0.2 mm apart round the bore. Print it first; the largest step that goes in
with a light push is the bore.

Each cap is a **plug** in the bore with an O-ring round it, which seals on the smooth bore with no
movement (a static seal), and a **skirt** over the pipe. Two M2 self-tapping screws hold each cap.
They go through the skirt and the pipe's wall into the plug, beside the O-ring away from the oil.
The skirt's holes guide the drill, so the holes in the pipe line up. Each screw is the longest
standard length its hole takes, so it never bottoms out, with 1.5 mm of its thread in the plug
at least and its tip two lines clear of the shaft's hole; the reply names it (M2 × 6 on conduit
16). The pan heads stand 1.6 mm proud of the skirt, which is too thin to sink them, so the spring
is made, or a bought one asked, half a millimetre clear of them. The lower cap's shaft hole
has the shaft's O-ring, which seals on the moving shaft (a dynamic seal). Its groove is in the same
layers as the pipe's O-ring groove, so no layer of the print leads from the oil past a seal. The
collar's thread is on a printed **sleeve** that slides on the pipe under the upper cap. The spring
pushes on the cap through the sleeve, not on the screws.

The glands follow Parker's O-ring handbook:

| Rule | Value |
|---|---|
| Squeeze on the cord | Static 15 to 30 % (aimed at 22 %), on the moving shaft 10 to 20 % (aimed at 15 %) |
| Stretch on the inside Ø | 5 % at most; a ring pressed smaller, 3 % at most |
| Groove fill | 85 % at most; the grooves come out about 57 % full, their 45° roofs adding room |
| Grooves | Widened by the hole's compensation, their roofs at 45° |
| Lead-ins | Chamfer the pipe's ends inside and round the shaft's end, so the rings slide on without a nick; the plugs' ends and the shaft's hole are chamfered |

With the **Caps' O-rings** and the **Shaft's O-ring** left to suit, the shock picks the sizes. Give
the cord and the inside Ø of rings you have, metric or AS568 (1.78, 2.62). A ring that cannot keep
these rules is refused, and the refusal names the inside diameters that would fit, and a ring of
them at a half millimetre, as they are sold. The reply gives
each ring's squeeze, stretch and fill. On conduit 16 at 1/10 it is two 10.5 × 1.5 rings on the
caps (22 % squeeze, 1.7 % stretch) and a 3 × 1 on the 3 mm shaft (15 %). Use NBR or EPDM rings
with silicone shock oil. Silicone (VMQ) rings swell in it.

There is no bleed screw. Fill the pipe with the shaft fully out to the depth the reply gives, then
push the upper cap in. The air leaves through the screws' holes until the ring passes them. The
air left over the oil is twice the shaft's volume through the stroke, or what the cap squeezes,
whichever is more. The reply gives its pressure at rest and at full stroke: about 1 and 2.1 bar on
conduit 16 at 1/10.

Print the caps, the piston and the lower end at 100 % infill with 4 walls or more. A pipe shock
needs its spring printed on its own, not in place.

### Shock ends

| End | Fits |
|---|---|
| **Eye** | A ring across the shock, its hole along X for an M3 screw with the sliding fit: a tower's or a bracket's M3 holes. Printed upright, the hole is a teardrop; on the lower end the eye's square foot stands on a 45° cone out from the stem |
| **Ball cup** | A snap cup opening along the shock onto a ball stud, as the ball joint's: an arm's shock hole takes a printed stud or a bought pivot ball on M3 |

The **upper end** is the cap's (an eye by default), the **lower end** the shaft's (a ball cup by
default, for the arms' shock holes). A cup takes the ball joint's ball, seat fit and lip.

### Springs and their rate

A **printed spring** is a coil of diamond wire: both its undersides lean 45°, so it prints standing
on its end, both ends cut flat. Its **rate** is worked out from its plastic, its wire and its
coils: a coil spring deflects by twisting its wire, k = 4·G·J / (π·D³·n), with G the plastic's shear
modulus (PETG 650 N/mm², PLA 1100, ASA 700, nylon 460, TPU 95A 9), J = 0.1406·a⁴ for the
diamond's square of side a = wire / √2, D the mean diameter and n the active coils. The moduli are
typical of parts printed solid: print the spring at 100 % infill, load it and correct the
material if it differs. Unless you give them, the **coils** and the **wire** are sized for the
**corner mass** (400 g at 1/10, with the scale's cube) through the installation ratio, to carry it
a third of the way into the stroke: as many coils as can, 6 at most, on a wire that keeps half a
millimetre (or a tenth of the wire) between every coil at full stroke, and the thinnest wire that
does it: 4 coils of 5.7 mm at 1/10, 0.54 N/mm. Where no spring that fits can, it is the stiffest
that fits, and the reply warns if that is too soft. Without a ratio there is no corner to carry:
6 coils of a 4 mm wire at 1/10. **Print it** on its own, or **in place** round the body in the
same print, the print-in-place gap between them. The reply rates the wire's shear at full stroke
(the preload and the stroke, raised by Wahl's factor for the coil's curve) against the 20 N/mm²
allowed a printed part twisted in its layers, and calls the spring short past it.

A **bought spring** is given by its wire, outside diameter, free length and **rate** (from its
maker: 1 lb/in is 0.175 N/mm); its inside must clear the body's thread, and on a pipe the lower cap's screw heads. The **preload** (10 % of
the stroke) is how far the collar compresses the spring with the shock extended; the collar
screws down the thread for more. A spring that would go solid before the stroke ends is refused.

## Steering linkages

![The bellcrank linkage, its servo and saver, steering both knuckles](images/steering-bellcrank.png)

| Linkage | How the servo steers |
|---|---|
| **Bellcranks and drag link** (default) | Two bellcranks, the right one the servo saver on the servo's output, the left one on a post with the grid's holes, joined by a drag link: the tie rods run from their output arms |
| **Rack and pinion** | A rack sliding across the car on a dovetail rail, its pinion the servo saver's ring: the tie rods run from the rack's ends. The groove under the rack is closed at its right end and open at its left, where it slides onto the rail |

![The rack and pinion](images/steering-rack.png)

The tie rods and the drag link are the ball joint's links, printed or on threaded rods, and with
**Build the knuckles too** the linkage makes both front knuckles, mirrored, with the solved
steering arms. Every link swings on a ball at each end, so the loops close through the saver, the
bellcranks and the knuckles: drive the saver's joint and both wheels steer. KPI tilts the steering
arms' ball studs against the tie rods' cups, and caster turns them further as the knuckles steer:
the reply's `tie_rod_cups_deg` gives that tilt at full lock and how far the cups let the balls
swing, and a linkage whose cups would bind is refused.

![The saver driven: both knuckles steer, the inside one further](images/steering-motion.gif)

### Ackermann

In a turn the inside wheel runs on a smaller circle than the outside one, so it should steer
further: with **Ackermann's geometry** (100 %) every wheel turns about one centre on the rear
axle's line, cot δo − cot δi = w / L, from the **wheelbase** L and the **kingpin distance** w (the
track at the steering axes). 0 % steers both wheels alike; below 0 is anti-Ackermann, the outside
wheel turning more, for racing.

The steering arms' angle is solved, by least squares over the range up to the **lock**, for the
percentage asked: the textbook rule, arms pointing at the rear axle's middle, gives only about half
of it with a linkage of the usual size. It is solved for the knuckles as they are built: each turns
about its steering axis, which caster leans back and KPI in, and its arm's ball stands up the
knuckle on its stud, so the reply gives the arm's ball's own length and angle about the axis
beside the arm's. The reply's `ackermann` table gives, every 5° of the inside
wheel up to the lock, the outside wheel's angle, the ideal one for Ackermann, the percentage and the
error, and the turning radius at full lock.

### The servo saver

The saver is one printed part: a hub on the servo's output and a ring, joined by thin skewed spokes,
two lines thick square to their length all along, that bend when a wheel is hit and spare the
servo's gears. It holds the servo's output by a
**printed spline** (Futaba 25T, Hitec 24T, JR 23T, 21T micro, 15T feather; **Spline calibration**
adds to its diameter on top of the hole compensation: print one, try it, and raise it if it is too
tight) or by the servo's own **bought horn**, screwed to the hub at its holes' radius. It prints
upside down, its spline opening upward. The reply gives how far the servo turns each way to reach
the lock; more than 60° is refused (servos turn about 45°). With bellcranks the saver is the right
one, its arms' ball seats past its spokes: a horn's hub is larger than a spline's, so its arms
must be longer (17 mm for a horn's holes at 7.5 mm). The bellcranks' arms from the scale are that
long or more (12 mm on a 25T spline, so at 1/13 and smaller they stay 12, where the scale's are
shorter: the reply says so and gives the arm for the knuckles), and kingpins from the scale as far
apart as the linkage then needs (120 mm from 1/16 down); arms you give that would put the seats
between the spokes are refused. A rack's arms from the scale are the scale's, as the knuckles',
and its kingpins the scale's (100 mm at 1/16), or as far apart as its rail needs from 1/22.

## Blocks on the grid

![A frame on the grid: rails and cross beams on a plate, a tee, two cube connectors and two pins](images/grid-frame.png)

The **Frame** button makes the parts of the building-block grid, which every Omi mount, holder and
bracket shares, so anything pins or screws to anything and can be moved later:

| Block | What it is |
|---|---|
| **Beam** (default) | A straight beam of holes one pitch apart: 9 holes, 0.9 of the pitch wide and 0.7 thick |
| **Bent beam** | Two arms meeting at a hole they share, the second turned by the **bend** (45°, or 53.13° for a 3-4-5 triangle). Bent so far that the holes beside the shared one would come closer than two lines of wall (past 146° at 1/10), the longer arm's is left out; two arms of two holes bent that far are refused |
| **Corner** | An L of two arms at 90°, sharing the corner hole |
| **Tee** | A bar of an odd number of holes and a stem from its middle hole |
| **Plate** | Rows of holes in a flat plate, 0.3 of the pitch thick: 9 × 5 by default, up to the bed |
| **Cube connector** | A cube with a hole along each axis, so beams meet it from three directions |
| **Pin**, **axle** | See below |
| **Spacer** | A sleeve that slides on a pin or an axle, half a pitch long |

Beams, connectors and plates print flat, their holes upright and their mouths on the bed
chamfered; a cube stands on a face, its level holes teardrops; a spacer stands on its end. Every
hole is the grid's, with the printer's hole compensation.

### The Omi grid and the toy grid

Both grids are offered, as decided for all the Omi plugins:

- the **Omi grid**, the default: holes 4.8 mm across, 10 mm apart at 1/10, following the model's
  scale (12.5 at 1/8, 6.5 at 1/16, never under 5 apart or 2.5 across). A **pitch** or a **hole**
  you type is used as it is;
- the **toy grid**: holes 4.8 mm across, 8 mm apart at every scale, so building-block toys' pins
  and axles fit; beams are then 7.2 thick and plates 3.2, as theirs are.

### Pins and axles

| Pin | Fit |
|---|---|
| **Friction pin** (default) | The hole and the profile's press fit: it holds where it is put |
| **Snap pin** | The hole less the sliding fit, so it turns, with a bead at each end 0.3 mm proud of the hole and a slot splitting the end: it snaps past the far face and stays in |
| **Axle-pin** | A friction pin on one side and an axle on the other: a wheel or a gear on a beam |

A pin goes **through** one to three beams, a snap pin two or more: in one beam its two slotted ends
would meet and cut it in two, so that is refused unless the beams are thick enough for both and
solid pin between them. An **axle** is a **cross** (arms 0.375 of it wide, as the toys') or a
**hex**, the sliding fit under the hole across its corners, so it turns in the round holes and
drives a part of its shape; its length is in pitches. Pins and axles print
**lying on a flat**, so they bend along their layers: a cross lies turned 45°, every face at 45°,
on its lower arms' tips; a hex lies on a flat. Under 2.5 mm across a printed pin is refused: buy
one. **Bought** makes no print but a reference of the steel rod that slides in the holes (the
toy's own pin or axle on the toy grid), and the reply lists it.

## Brackets and mounts

![Brackets: an angle bracket, a shock tower, a servo mount, a channel, a gusset plate and a tube clamp](images/brackets.png)

The **Frame** button's **Bracket** makes what holds the rest together, its holes on the same grid
as the blocks:

| Bracket | What it is |
|---|---|
| **Angle bracket** (default) | An L of two legs, 3 holes along each and 1 across, a fillet inside at half its thickness (1 mm at least) and a gusset at each end: 45°, or, on a standing leg far taller than the lying one, steeper and further up it, as far as sizing it to match the plain leg printed along its layers needs (24.6 mm up for a 1-hole lying leg under 4 rows at 1/10) |
| **U channel** | A base and two walls, holes through all three: it holds a grid beam on edge between its walls (0.7 of the pitch and the sliding fit), the walls' holes where the beam's are, or an eye on a pin across |
| **Gusset plate** | A flat triangle with holes along two legs at 90° and on the grid between them |
| **Tube clamp** | A split ring holding an 8 mm tube upright (1/10), the snug fit in its bore, on a tab of two holes; an M3 screw across the split, its nut in a pocket |
| **Body post** | A 6 mm post 60 mm tall (1/10) on a base of two holes, a 45° foot, and holes across it every 5 mm for the body's clips. It prints standing. Its root flares, 7.8 mm across at 1/10 in PETG, narrowing to the post 46 mm up, its clips' holes counted, so it is sized to match the plain post printed along its layers. Every clip's hole stays; a body resting on the lower ones needs its hole opened to the flare there. Where the base's holes leave too little room for the flare (see the limits below) the reply says how far short it is and to print it in PETG or nylon with 4 walls. Printed lying, the flat a round post needs on the bed (a 45° chord, 2.12 mm off its axis at 1/10) would cut into the base's 5 mm holes |
| **Shock tower** | A plate 50 mm tall (1/10) on a foot of holes, 3 rows of M3 pilots along its top for the shocks' eyes or ball studs, a 45° gusset at each end, and two printed standoffs that hold the shocks clear of the plate. It grows to hold the rows you ask for |
| **Servo mount** | A base and two posts under a standard or micro servo's ears, the case between them with the loose fit, pilots for the servo's own screws; the base's holes in rows either side of the case. A gusset on each post's outer face, the base as much longer, sizes the post to match the plain post printed along its layers; the holes stay where they were. The standard mount's base is 66.2 mm long in PLA, 70.85 in PETG and 88.54 in ASA (54.65 plain, in TPU); the micro's 39.76, 42.65 and 53.92 (32.45) |
| **Steering post** | The steering's own bellcrank post: a boss 8 mm tall with an M3 pilot, on a base of the grid's holes, one pitch either side, or two where one would leave less than two lines of wall to the boss (1/14 and smaller on the Omi grid) |
| **Bumper** | A flat bar with round ends, two holes on its middle, 6 mm thick: print it in TPU |

The **holes** are the grid's (for its pins), clearance holes for an M2 to M4 **screw** and its nut,
**pilots** a screw cuts its own thread in (a ball stud screws in the same way), or **custom**, the
diameter you give. They are one pitch apart, and each centre lies at least half a pitch and its
radius and 1.35 mm from an edge. A bracket's plates are 3 mm thick at 1/10, 2 mm at least, and by
default 1.5 times a screw its holes take: 4.6 mm for M3, and for a tower's shock screws. Thinner
plates with screws are built, with a note that they are light duty.

An angle bracket prints on its **lying leg**, the standing leg's holes teardrops (round under
3 mm) and the gussets' sloping sides facing up. A tower prints **on its end**, its L on the bed, so
its plate and its foot bend along their layers; its holes are teardrops pointing up, and its
gussets wedges that grow 45° out of the bed. Its pilots and its foot's holes then lie in the
layers, with three printed lines of wall or more round them (a 1/16 tower without gussets, 19.5 mm
wide, leaves its foot's outer holes less, and the reply says so). On a printer too short for its
width it prints on its foot, as an angle bracket does, and the reply says its plate is weak across
its layers. A channel
prints on its base, opening upward; a gusset plate and a bumper flat; a clamp, a post and the mounts
standing on their bases.

A tower's pilots are the arms' shock holes. Bolted flat, a shock would lie against the plate, so
its **eye** takes an M3 screw through it, a washer and a printed **standoff** into the pilot: the
standoff holds the shock's axis half its widest diameter and a millimetre from the plate, 17 mm at
1/10 for the 32 mm shock the shock command makes there, or for the **Shocks' Ø** you give (a
shock's reply gives its `widest_mm`). The run makes two, on the top row's outer pilots, and the
reply names the screw, M3 × 30 at 1/10. A shock with a ball cup at its top needs its ball stud as
far out. The servo mount fits the same servos the steering drives, and **Show the bought parts**
places the servo on it.

### Where the layers still limit a part

Every part the reply calls weak says by how much, against the same part printed along its layers.
Across the scales the grids are drawn at (1/8 to 1/28) in PLA, PETG and ASA:

- **Arm mount.** Sized at every scale on a pin square to the grid and on one turned up to 15° at
  1/10, but: a pin turned 5° to 15° at 1/12 and 1/16 (0.83 to 0.93 in PLA, 0.65 to 0.78 in PETG,
  0.41 to 0.49 in ASA), turned 15° at 1/8 (0.79, 0.66, 0.42) and, in ASA, at 1/24 and 1/28 (0.99,
  0.92), where the arm swings through the flares' room; the toy grid at 1/12 and 1/18 (0.88 PLA,
  0.74 PETG, 0.46 ASA), whose screw heads crowd the ear; an upper arm's mount in ASA from 1/16 down
  (0.77 to 0.87), and at 1/18 in PLA (0.99), its flares rounded to whole tenths of a millimetre. A pin turned 15° in a mount 60 mm wide stands its ear past the base, which is not
  counted.
- **C-hub.** The top jaw is sized with the tie rod in front at every scale in PLA, PETG and ASA.
  With it behind, the relief that lets the steering's own arm pass bites its leg low down, where
  the wing and the leg's thickening are already as far out as the wheel's tire or the arm's parts
  leave room for. The defaults, tie rod behind, against the plain jaw printed along its layers:

  | Scale | Top jaw PLA | PETG | ASA | Spine under it PLA | PETG | ASA |
  |---|---|---|---|---|---|---|
  | 1/8 | sized | sized | 0.9 | sized | sized | sized |
  | 1/10 | sized | sized | 0.78 | sized | sized | sized |
  | 1/12 | sized | 0.94 | 0.59 | 0.92 | 0.92 | 0.92 |
  | 1/16 | 0.75 | 0.63 | 0.51 | 0.81 | 0.81 | 0.99 |
  | 1/18 | 0.73 | 0.63 | 0.52 | 0.85 | 0.85 | sized |
  | 1/24 | sized | 0.86 | 0.54 | 0.86 | 0.86 | 0.86 |
  | 1/28 | sized | sized | sized | 0.86 | 0.86 | 0.86 |

  From 1/16 down these are lower than with the bellcranks' 12 mm arm, as the kingpin knuckle's
  arm is now the scale's lengthened only as far as clears the C-hub (10.5 mm). At a 45° lock the
  relief would cut deeper; the lock is limited instead where it would leave the jaw under half
  (1/10 on 10° of caster: 0.74 PLA, 0.6 PETG, and ASA at 41°, 0.56; 1/16: 0.5 to 0.56; 1/28: 0.5,
  0.64, 0.57). The bottom jaw (the material's share: 0.55 PLA, 0.46 PETG, 0.29 ASA) and the jaws'
  pull towards the wheel (the same) stay weak. Each of these is accepted in the tests by its run,
  body, load and the exact number its line gives, so that any change to one shows.
- **Limited lock.** The lock a kingpin knuckle is limited to is found within a bound on the work
  (above), so it can be less than the most that keeps the jaw and the seat: the jaw's share is not
  ordered with the lock (a smaller lock's relief bites less, but the arm the lock takes and the
  wing it leaves room for change with it), and the bound stops the search. At 1/10 on 30° of caster
  a 45° lock asked gives 26° though 30° asked gives 27°; with the old exact search, on 25° of caster
  in ASA, 45° asked gave 30° though 31° asked gave 31° (it now gives 31°). Where every rung near the
  lock asked fails and costs a whole search of the arm, the bound stops it going down and it takes
  the ladder's bottom rung: at 1/8 and 1/10 with a 60° arm angle and a 45° lock, 5° (18° to 20°
  asked directly at 1/8). The reply says so each time: ask for a lock between to try.
- **Body post.** Sized at 1/10 to 1/16 on the Omi grid; short at 1/18 in ASA (0.63), at 1/24 and
  1/28 (0.63 and 0.73 PLA, 0.52 and 0.61 PETG, 0.33 and 0.38 ASA), and on the toy grid at 1/8
  (0.95, 0.79, 0.50) and 1/10 in ASA (0.97).
- **Angle bracket.** A standing leg ten holes tall on a lying leg one hole long, four wide: 0.88 to
  0.94 in PETG, 0.55 to 0.59 in ASA.
- **Shock tower.** Its foot's holes at 1/16 without gussets, as above.
- **Knuckle.** Its wall round the kingpin is three printed lines or more at every scale.

## Fits and printing

OmiChassis reads the printer profile from the design (`print_*` parameters, written by OmiPrint's
**Printer profile**; a design without them takes a Bambu Lab P2S with a 0.4 mm nozzle). Fits,
walls, gaps and the overhang limit don't scale.

| What | From the profile | P2S |
|---|---|---|
| Every hole and pocket | + hole compensation | + 0.2 mm |
| Ball seats | + the seat fit asked for | + 0.15 (snug) |
| Hinge pins in the mount's ears, kingpins in the C-hub | + the snug fit | + 0.15 |
| Arms and knuckles turning on their pins, a trailing arm's axle bushing | + the sliding fit | + 0.35 |
| Bearing seats, a pressed-in stub axle | + the press fit | − 0.05 |
| The axle passing between bearings | + the loose fit | + 0.55 |
| A tube in its clamp | + the snug fit | + 0.15 |
| A beam in a channel, a shock's eye on its screw | + the sliding fit | + 0.35 |
| A servo's case between its posts | + the loose fit | + 0.55 |
| Cup lips, cones, the rack's groove | the overhang limit | 46° |
| Bed edges and hole mouths on the bed | a 45° foot, twice the elephant's foot | 0.4 |

Every part marks its print face (`body.print_face`), so **File › Send to Slicer** lays it on the
bed the way it was drawn to print. Arms and knuckles want PETG or nylon, 4 walls and 40 to 50 %
infill. **Previews** leave out the print faces, the joints and the bought parts, so the form's
preview keeps up as you type. Clear **Joints** to place the parts only.

## Editing a part

Every ball joint, arm, knuckle, shock, steering linkage, block and bracket keeps the inputs it was
made with in the design. **Edit part** (`omichassis.edit`, under **Corners**) asks you to pick a
part's body or one of its faces, a ball stud, a coil or a reference body too, and opens the form
that made it, filled in: change any input and **Apply**, and the parts change where they are.
Picking a knuckle or a tie rod the steering made opens the steering's form.

- **In place.** A part whose steps stay of the same kinds keeps its component, its sketches and its
  features, which take the new inputs, so features you added to it afterwards keep what they refer
  to. A sketch or feature the new inputs leave as it was is not touched. A part that now takes
  other steps (another pin, an oil shock for a friction one) keeps its component and is built again
  in it. A part the inputs no longer make (the knuckles, a bought ball, a coil) goes with its
  component, and one they add is made. The reply says `"edited": "in place"` or `"rebuilt"`;
  `failing` lists any later feature of yours that no longer computes.
- **Joints.** The joints hold the parts still, so they go first and are made again, with their
  couplings: the shock's coils follow its end again, the rack its pinion, and the steering's loop
  closes from the servo saver through the drag link and the tie rods to the knuckles. Each joint
  you turned or slid is turned or slid as far again; the steering is turned at its servo saver (or
  its pinion) as far as it was, and the rest of its loop follows.
- **Where you put it.** The parts stay where you moved them, and each is laid on its print face
  again.
- **Your names stay.** Names follow the new inputs ("Lower arm 80"), except names you gave.
- **Older parts.** Editing an arm mount, a C-hub, a shock tower, a body post or a servo mount made
  by an older OmiChassis builds it as this one does: flared, winged, on its end or gusseted, a
  little larger, its holes and fits where they were. An arm mount made before gets its pads on its
  next edit, so it grows past its base's ends along the pin (44.4 mm long at 1/10 in PETG, where
  it was 40). A printed pin or kingpin thinner than 4.5 mm gets a groove in place of its filament
  hole, and its printed C-clip, on its next edit, as long as it was.
- **Scripts** edit a part by running its command with `op`, the record's key that the Edit form
  fills in, and only the inputs that change: `omichassis.arm {"op": "1", "length": 80}`. The rest
  come from the record. An input shown only for some choice needs that choice given with it, as
  SolidCraft 0.54 drops it otherwise: `omichassis.balljoint {"op": "1", "kind": "link", "length":
  60}`. An input the part as made would not read is refused, with the field to give with it.
- **One run's host calls.** An edit runs within the 256 host calls SolidCraft gives a command. The
  steering's linkage with its knuckles is the largest: changing one or two of its sizes at a time
  fits, but changing six or more at once can run out, and SolidCraft then stops the edit and leaves
  the steering as it was. Change fewer at a time, or make the steering again.
- The records live in the design: they are there after it is saved and opened again, they follow
  **Undo**, and a design opened without OmiChassis keeps them as they are.

## The Omi plugins

OmiChassis is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

| Plugin | What it makes |
| --- | --- |
| [OmiGears](https://github.com/omigamedev/omigears) | Gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives |
| [OmiPrint](https://github.com/omigamedev/omiprint) | The printer profile and its test pieces, a print check, support-free screw holes, and Split |
| [OmiWheels](https://github.com/omigamedev/omiwheels) | Rims, tires, hex hubs and tracks |
| [OmiDrive](https://github.com/omigamedev/omidrive) | Shafts, U-joints, couplings, bearings, differentials, gearboxes and axles |
| **OmiChassis** | Ball joints, arms, knuckles, shocks, steering, grid blocks and brackets |
| [OmiPower](https://github.com/omigamedev/omipower) | Battery holders with contacts, motor and servo mounts, and trays |
| [OmiMold](https://github.com/omigamedev/omimold) | Molds for casting resin and rubber, silicone mold boxes and tire ring molds |
| [OmiLaser](https://github.com/omigamedev/omilaser) | Laser-cut plates, boxes, gears and engraving jigs, the kerf made up |
| [OmiLaser Export](https://github.com/omigamedev/omilaser-export) | LightBurn projects and laser SVGs of OmiLaser's parts |

## Building from source

OmiChassis is built from [omicore](https://github.com/omigamedev/omicore), the code all the Omi
plugins share, held here in `core/` and pinned to the commit each release is built from:
`plugins/omichassis/` there holds its commands, forms, icons, pictures and tests. Changes to the plugin
are made, and issues opened, in omicore.

```bash
git clone --recursive https://github.com/omigamedev/omichassis
cd omichassis
./build.sh          # builds omichassis-<version>.zip from core/
./build.sh --test   # and runs its host tests in SolidCraft
```

`./build.sh` needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools` and Python 3; with
`solidcraft-cli` on the `PATH` (or `SOLIDCRAFT_CLI` set to it) it also checks the package in
SolidCraft. A release is made by `./release.sh` with the GitHub CLI: see the
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#publishing-in-the-plugins-own-repository).

## License

[MIT](LICENSE).
