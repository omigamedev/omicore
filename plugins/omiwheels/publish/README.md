# OmiWheels: a SolidCraft plugin

RC wheels and tracks to 3D print. OmiWheels makes rims, the TPU tires that fit them, the hex hubs
that drive them and whole track systems, each part a component that prints without supports. Its
commands sit behind one button, **Wheels**, in the Plugins group on the Model tab, and in the
Plugins menu:

| Entry | What it makes |
|---|---|
| `rim` | **Wheel rim**: rims by class from 1/28 to 1/8, with spokes, holes, a solid or a dished face, a hex or pin drive, vents and a beadlock ring; with its tire too, placed and joined |
| `tire` | **Tire**: a TPU tire that fits a rim's bead seats, with slick, rib, block, chevron or crawler tread, closed and chambered inside with no insert, hollow for a printed or foam insert, or solid |
| `hub` | **Wheel hub**: wheel hexes of 7 to 24 mm, pinned, clamping or set-screw, wheel adaptors for motor shafts, and free-turning hexes on a bushing or bearings |
| `track` | **Track system**: printed links on filament, printed or steel pins, or snap links, placed round the loop; a drive sprocket on the car's wheel hex, an idler on a slotted tensioner and road wheels, geared to turn together |
| `edit` | **Edit part**: opens the form that made a rim, tire or hub you pick, filled in, and changes the part where it is ([Editing a part](#editing-a-part)) |

![A track system, wheels of three classes and two hubs, all made by OmiWheels](images/omiwheels-landscape.png)

Everything OmiWheels makes is ordinary SolidCraft modelling: a revolved section for each rim, tire
and insert, then sketches cut or joined to it and patterns round it, named after the part ("Rim
55.9 x 30 hex pocket", "Tire 85 x 35 lugs 1"). A run is a single undo step. The plugin needs no
file, network or settings access. The pictures here are SolidCraft's own renders of what OmiWheels
made.

## Install

**Requires SolidCraft 0.51.0 or later.** OmiWheels' version follows the SolidCraft release it
targets: 0.51.0 is built for SolidCraft 0.51 and tested on 0.51.2.

Download `omiwheels-0.51.0.zip` from the
[latest release](https://github.com/omigamedev/omiwheels/releases/latest). In SolidCraft
(desktop), open **Preferences > Plugins > Install plugin…** and pick it. The review lists the
SolidCraft commands it may use (sketches, revolves, extrudes, patterns, components, joints, the
design's parameters and print faces); it asks for no file or network access. OmiWheels' plugin id
is `omiwheels`, so its commands are `omiwheels.rim`, `omiwheels.tire`, `omiwheels.hub` and
`omiwheels.track`.

**Updates.** SolidCraft looks for newer versions itself, at each start and once a day, among the
releases of [omigamedev/omiwheels](https://github.com/omigamedev/omiwheels). A newer one shows
**Update to …** on the plugin's card in **Preferences > Plugins**.

## Classes and the scale

A rim's and a tire's sizes come from its **class**. Every size field left at 0 takes the class's
value; a size you type is used as it is. Left at 0, the rim's width and barrel wall also fit your
printer: a low overhang limit steepens the lips' and ridges' slopes, and a wide nozzle thickens
the lips and walls (two lines at least), so where the class's width is too narrow for them the rim
is made wider, to the half millimetre, and the reply says so. A micro crawler's 12 mm rim is 13.5
on 0.28 mm layers, whose 0.42 mm lines overhang at most 36.9°.

- **From the scale** (the default) is a 1/10 buggy wheel, 2.2 in, drawn at the design's scale:
  the `omi_scale` parameter every Omi plugin reads (10 for 1/10; OmiPrint's **Printer profile**
  writes it). Each size is the 1/10 one times 10/N, rounded and kept above what still prints: the
  bead seat 55.9 mm at 1/10, 69.9 at 1/8, 23.3 at 1/24, 20 at 1/28. Walls and lip thicknesses
  don't scale. Its hex is the bought one (7, 12 or 17 mm) nearest a 1/10 car's 12 mm at that
  scale: 17 at 1/8, 12 from 1/9 to 1/12, 7 from 1/13 down. A design without `omi_scale` is 1/10.
- **The real classes** keep their real sizes at any scale, so bought tires, hexes and nuts fit:

| Class | Bead seat | Rim width | Lips | Seat | Hex | Tire |
|---|---|---|---|---|---|---|
| Touring 26 mm (1/10) | 49.0 | 23.5 | 1.5 × 1.2 | 4.0 | 12 | 64 × 26 |
| Crawler 1.9 in (1/10) | 48.3 | 26.5 | 2.0 × 1.7 | 4.0 | 12 | 108 × 42 |
| Buggy 2.2 in (1/10) | 55.9 | 30 | 2.3 × 1.2 | 5.5 | 12 | 85 × 35 |
| Truck 2.8 in (1/10) | 71.1 | 42 | 2.5 × 1.5 | 6.0 | 12 | 112 × 50 |
| Buggy 3.3 in (1/8) | 83.8 | 42 | 2.5 × 1.5 | 6.0 | 17 | 115 × 46 |
| Monster 3.8 in (1/8) | 96.5 | 50 | 3.0 × 2.0 | 7.0 | 17 | 165 × 70 |
| Micro crawler 1.0 in (1/24) | 25.4 | 12 | 1.0 × 0.9 | 2.5 | 7 | 57 × 20 |

The nominal size is the bead seat's diameter (the tire's inside): 2.2 × 25.4 = 55.9 mm. The 1.9 in
crawler's and the 2.2 in buggy's seats, lips and ridges are measured real wheels' (Axial SCX10,
Team Associated B64 and B74); the touring rim's 52 mm across its lips is HPI's and Topline's. The
other classes' widths, lips and tires are estimates from their look, until a real wheel is
measured: tell us where yours differ.

![Wheels of five classes: micro crawler, touring, buggy, truck and 1/8 buggy](images/classes.png)

## Rims

![A 2.2 in buggy rim and its tire](images/buggy-wheel.png)

A rim is a barrel with a lip and a bead seat on each side, a ridge inside each seat that keeps the
tire's bead out at its lip, the face, and the hub in its middle. It prints **on its outer face**,
the face you see on the car, with its axis vertical: the face lies on the bed, the bead seats come
out round, and every slope that faces down, the lips' sides and the ridges, leans 45° (or the
printer's overhang limit, when that is less). The barrel stands across the layers on the face, and
a knock on the tire bends it off it, so a 45° chamfer ring fills the corner inside it: 1.5 times
the wall, 1.2 to 3 mm (2 mm at 1/10), and at least the wall on a small rim's face; less where the
vents need the room, and beside a beadlock's nut pockets or inserts, which go in from the seat's
top (0.5 mm and 1 mm at 1/10: there the barrel's root stays weak, and a tapped beadlock leaves it
1.8 mm). Where that leaves a small rim's spoke windows under 1 mm from inside to outside, which
would fuse shut, the face is solid.

| Field | Default | What it does |
|---|---|---|
| Class, bead seat Ø, rim width | from the scale | See [Classes and the scale](#classes-and-the-scale) |
| Offset | 0 | Where the hub's face sits from the rim's middle, as RC wheels are sold: positive is inboard, towards the car. At 0 the hub's face is at mid-width |
| Barrel wall | the class's, 1.4, or two printed lines when that is thicker | The barrel's thickness under the tire, at least two printed lines |
| Vent holes | 4 | Holes 2 mm across through the barrel, between the ridges, so air comes and goes as the tire squashes |

The reply gives the rim's numbers: bead seat, width, offset and where the hub's face lies, lips,
seat and ridge, outside diameter, the drive's pocket, hole and recess, the beadlock's screws, and
the print settings.

### Faces

![Rims with spokes, holes, a dish and a solid face with a beadlock](images/faces.png)

- **Spokes** (default 6, 3 to 12): straight spokes from the hub to the barrel, their windows'
  corners rounded. **Spoke width** at 0 is a third of the room each spoke has, halfway out.
- **Holes**: a flat face with round holes in it, as many as the spokes field says.
- **Solid**: a flat face, closed.
- **Dish**: a cone from the outer lip in to the hub, set back as a deep dish. Its slope leans 45°
  so that it prints, which takes room: it needs the hub's face well inboard, about an offset of +12
  on a 2.2 in rim. The form says how much when the offset is too small.

A face too small for windows (a rim at 1/28 with a large hex, say) is made solid, and the reply
says so.

### Drive: hex or pin

- **Hex** (default): a pocket for a bought wheel hex on the inner side, the hex's size across its
  flats plus the printer's snug fit and hole compensation (12.35 for a 12 mm hex with the P2S's
  profile), 4 mm deep for a 12 mm hex; the axle's threaded end through the hub (4.3 mm for the
  M4 wheel nut, plus compensation); and on the outer face a recess the wheel nut sits in, 14 × 3
  mm. The recess's roof is bridged by NopSCADlib's hanging hole: one layer of two bridges, one
  crossing layer, then an octagon and a 16-gon, so it prints without support. A hub too thin for
  the recess leaves it out and says so.
- **Pin**: a slot across the hub's inner side for a pin through the axle, as small cars and robots
  have; **Axle Ø**, **Pin Ø** and **Pin length** at 0 are 5, 2 and 10 at 1/10, scaled.

| Hex | Axle | Pin | Pocket depth | Wheel nut | Nut recess |
|---|---|---|---|---|---|
| 7 mm (1/24) | 4 | 1.5 × 6 | 3 | M3 | 8.5 × 2 |
| 12 mm (1/10) | 5 | 2 × 10 | 4 | M4 | 14 × 3 |
| 14 mm | 5 | 2 × 12 | 4.5 | M4 | 15 × 3 |
| 17 mm (1/8) | 8 | 3 × 14 | 5.5 | M12 × 1.0 | 23 × 4 |
| 24 mm | 12 | 4 × 20 | 7 | M17 × 1.0 | 30 × 5 |

The 12 mm hex's numbers are the RC norms (a 2 × 10 pin, an M4 nut, a pocket 4 to 4.7 deep, a 14 mm
recess) and the 7 mm's size, axle and thickness are the plan's; the rest are estimates.

### Beadlocks

![A crawler wheel with a beadlock ring](images/crawler-wheel.png)

With **Beadlock: screwed ring** the rim's outer lip is a separate ring screwed to its face: the
tire slides on from the outer side, with no lip to stretch over, and the ring clamps its outer bead,
squeezing it 0.3 mm. Crawlers want it: printed TPU is slippery, and it grows and slips when hot.

- M2 button-head screws (M3 on rims over 70 mm), about one every 14 mm round the rim, at least 5
  and as many as fit; or as many as **Screws** says.
- **Screws hold in**: hex nuts dropped into pockets on the rim's inner side (default), heat-set
  inserts pressed in from there, or the screws' own thread cut in the rim.
- The ring is a part of its own, printed flat, joined to the rim. The reply lists the screws, nuts
  or inserts to buy, and the screws' length.
- A dished face has no flat face to screw the ring to: choose another.

## Tires

![A tire with chevrons](images/tire.png)

A tire fits its rim exactly: its inside follows the rim's lips, seats and ridges. Its beads are
drawn 0.3 mm under the seat's diameter so they grip (the RC norm is 0 to 0.5), then opened by the
printer's hole compensation, since a printed hole comes out small.
Its form asks for the same rim as the rim's form, **class, bead seat, width and beadlock**, so a
tire made for a rim with the same inputs fits it. A rim can build its tire too (**Build its tire
too**): placed on the rim and joined to it, with its tread and insert.

It prints in TPU **on its outer side**, axis vertical. Every face that looks down leans 45°, or
the printer's overhang limit when that is less, as the rim's slopes do: the shoulder on the bed is
chamfered, the chambers' and the hollow's roofs slope, each lug's underside leans, and a lug's
tip that points down is chamfered back so it grows out of the tread band. Under a steep limit the
roofs fall faster, and a small tire may have no room left for chambers or an insert: chambered
(the default) or with a printed insert, or with the insert left out, it prints solid, and the reply
says so. The tire wraps the
rim's lips and stands a sidewall past each; on a beadlock it is flush with the rim's outer face, the
ring's side.

| Field | Default | What it does |
|---|---|---|
| Outside Ø | the class's, 85 | Over the tread |
| Tire width | the class's, 35 | At least the rim's width and a sidewall past each lip |
| Lug height | the class's, 2 | Ribs are 0.6 of it, crawler lugs 1.6 times; at most 0.3 of the tire's side, or 0.45 when typed |
| Lugs round the tire | one every 0.3 of the tire's width round the tread, every 0.5 for crawler lugs | 8 to 90 |
| Tread layer | 1.2 | The solid TPU under the tread, over the chambers or the insert; rounded to whole lines for the chambers |
| Insert | none: chambers and spokes | See below |
| Firmness: spokes | medium | The chambers' spokes: none, soft, medium or firm |

### Treads

![Slick, ribs, blocks, chevrons and crawler lugs](images/treads.png)

- **Slick**: no tread, for carpet and asphalt.
- **Ribs**: ribs round the tire, their sides at 45°: on-road grip.
- **Blocks** (default): two rows of diamond blocks, staggered half a step, their sides at 45°.
- **Chevrons**: V-shaped bars across the tread from both sides to the middle, their arms leaning
  35°.
- **Crawler lugs**: long lugs from each side past the middle, half a step apart and leaning 15°;
  the one from the inner side ends in a 45° point.

Each lug is drawn flat on a plane over its middle, extruded in onto the tread, and repeated round
the tire by a circular pattern. A flat top would stand past the tire's circle towards its ends
(0.7 mm on a buggy's chevrons), so the tire is then turned to its outside diameter: the lugs' tops
are round, and the tire is as large as the reply says.

### Inserts

![A rim, its tire and insert, and its hub, apart](images/apart.png)

- **None: chambers and spokes** (default): no insert. The tire is closed round the rim, and only
  the walls that carry load are printed: the tread band, the sidewalls, the beads and, between
  them, air in chambers turned round the tire. Every wall is a whole number of lines (two, 0.84 mm
  on a 0.4 mm nozzle, as printed airless RC tires use 0.8 mm walls) and every sidewall a whole
  number of layers, so the slicer prints them as solid perimeters and wastes no infill. The
  chambers' roofs are pointed arches, their legs leaning at most 45° (or the printer's limit), so
  each layer rests on half a line of the one below and nothing needs support; rings two lines
  thick stand between chambers so no roof spans too far, and 45° gussets fill the corners on the
  bed. Spokes cross the chambers from the beads to the tread band and from sidewall to sidewall,
  reaching 0.3 mm into every wall round them, and set how firm the tire is: **soft** (two lines, spaced 1.6 times the
  chamber's height), **medium** (two lines, spaced its height) or **firm** (three lines, spaced
  0.6 of it), or **none**, the arches and the air alone. A default buggy tire weighs about half
  what it and its printed insert did (44 against 87 cm³).
- **Printed insert**: the tire is hollow, and a TPU ring fills the hollow. Print it with one wall,
  no top or bottom layers and 4 to 6 % gyroid: it squashes as foam does. The default before
  chambers; scripts and designs that ask for it still get it.
- **Foam insert**: the tire is hollow for a bought foam ring; the reply gives the ring's outside
  and inside diameters and width, to cut one to.
- **Solid**: a solid tire, its core the slicer's infill (8 to 12 % gyroid).

The tire prints with its axis vertical, so its layers are rings round it: the tread's hoop tension
and squeeze run along the layers, its strong way, and so does the load a spoke carries from the
tread to the beads: in each layer a spoke is two or three lines laid from the bead wall to the
tread band and fused to both. What bends across the layers as the tire squashes, the weak way
(TPU's layers hold several times less than its lines), is the sidewalls and the arches' legs: no
wall meets another in a square notch, and each layer of an arch overlaps half a line of the one
below. Print TPU hot (230 to 240 °C) and don't cool it hard, so the layers bond.

The hollow's roof leans in at 45° so the tire prints, so the hollow is a little smaller than a
moulded tire's. Under the tread's shoulder its corner is cut off, so the TPU round the shoulder's
chamfer is as thick as the thinner of the sidewall and the tread layer. A small tire has no room
for one: it prints solid, and the reply says so. A wheel or tire made by OmiWheels 0.51, before
chambers, with its insert left out had a printed one (or printed solid, when too small for it), and
Edit part keeps that, saying so.

## Hubs

![Pinned, clamping, set-screw and free-turning hexes and a wheel adaptor](images/hubs.png)

A hub is a wheel hex that goes into a rim's pocket. It prints **flat on the hex's end**, axis
vertical: its bed edges chamfered, holes across it drawn as teardrops whose sides lean 45° (or the
printer's overhang limit, when that is less: 36.9° on 0.28 mm layers), a screw's clearance under a
counterbore or a nut's pocket cut flat where its point would rise through their roof, nuts lying
with a flat on top, and a bearing's seat over a smaller hole bridged by a hanging hole, its roof on
the layer boundary nearest the bearing's width (the bearing at most half a layer proud or sunk),
its last bridge taking in a layer's sliver left under the upper seat. A set
screw's nut slot keeps two lines of wall at its corners; a collar typed for the narrower collar it
had before is raised to the length the wider one needs, with a warning. A clamping hub's slit runs
down to the collar's cone and stops there, so the cone's neck, which carries the torque into the
hex across the layers, is a closed ring. A collar is wider than the
hex under it, so it stands on a cone from the hex's flats whose side leans 45° (or the printer's
overhang limit, when that is less), and its screw goes across it above the cone.

A set screw with a nut goes across the middle of the collar, unless its clearance hole would come
within a layer of the collar's top: its point rises higher where its sides lean under 45°. The
screw then comes down as far as that needs, keeping the whole hole over the collar's cone (or an
adaptor's shaft bore). Where even that is not enough, a collar left at 0 grows to fit; a typed one
keeps its length, and the reply warns by how much the hole rises too high and which length fits.
The reply gives the drop (`set_screw.drop_mm`) with a note. The worst drops, over 7 to 24 mm hexes
of every style and bore shape:

| Profile | The hex's own bore | A typed 3 mm bore |
|---|---|---|
| Default (0.2 mm layers, 46.4° limit) | 0 | 0.57 mm (17 mm adaptor) |
| 0.28 mm layers (36.9°) | 0.38 mm (24 mm adaptor) | 1.08 mm (24 mm adaptor) |
| 35° limit | 0.46 mm (24 mm adaptor) | 1.06 mm (24 mm adaptor) |
| 20° limit | 2.91 mm (24 mm set-screw hub) | 2.91 mm (24 mm set-screw hub) |

| Style | How it holds | Bought parts, as options |
|---|---|---|
| **Pinned** (default) | A pin through the axle sits in a slot across the hex's inner face, at least the pin's diameter deep, so the wheel nut can't drive the hex onto the bearing | The pin: printed by default (lying on a flat, a part of its own, joined to the hub), or a steel one |
| **Clamping** | A collar split and squeezed onto the shaft by a screw across the split | The screw's thread cut in the print by default, or a nut in a pocket |
| **Set-screw** | A collar with a set screw onto the shaft's flat | The thread in the print by default, or a nut in a slot from the collar's top |
| **Wheel adaptor** | A motor shaft in a long collar with a set screw: 6 mm at 1/10 (a 37D gearmotor's), 3 at 1/24 (an N20's), round unless **Bore shape** says D. The wheel is held by a screw in the hex's end (M4 on a 12 mm hex), its hole ending in a 90° cone (its sides at the printer's overhang limit when that is under 45°, cut flat where it would leave less than two layers, 0.6 mm at least, under the shaft's bore), under a washer that spans the wheel's centre hole: a plain one on 7 to 14 mm hexes, and a fender washer on 17 and 24 mm ones (5.3 × 20 and 6.4 × 25), whose wheels' centre holes, 13 and 18 mm, clear their M12 and M17 axles. The screw is long enough to go through its washer and the wheel's hub and hold 1.5 to 2 times its diameter of thread in the hex (M4 × 16 on the 1/10 buggy rim's 8 mm hub), stopping at least 0.5 mm short of the hole's end; where no screw sold for its size (up to 10 times its diameter, M2 × 20, M4 × 40) ends there, the hole is deepened to the next one (an M5 × 25 on a 17 mm hex), and a hub too thick for any is refused | As set-screw; the reply names the screw, its length and its washer |
| **Free-turning** | Turns on a fixed axle, for wheels that are not driven | A printed bushing by default (a sliding fit), or two ball bearings in seats: the largest in omicore's table that fits the axle and the hex |

| Field | Default | What it does |
|---|---|---|
| Hex | Auto: the bought hex for the design's scale, 12 at 1/10 | 7, 12, 14, 17 or 24 mm across flats |
| Hex thickness | the hex's, 6 on a 12 mm | It sets how far out the wheel sits |
| Bore, its shape and flat | the hex's axle, 5 on a 12 mm; an adaptor's 6 at 1/10 | Round, D, double D, hexagon, square or keyway, with the printer's snug fit (sliding on a free hex). Wherever it runs through the hex, or into an adaptor's hex thicker than the floor over its wheel screw, it must leave the hex's flats a wall |
| Pin Ø, length | the hex's, 2 × 10 | |
| Screw | from the hex: M2 on 7 mm, M3 on 12 and 14, M4 on 17, M5 on 24 | |
| Collar length | as short as the screw allows above the collar's cone | Over the hex, the cone included. An adaptor's grips its shaft 1.6 times the shaft's diameter |
| Wheel's hub | an OmiWheels rim's for the hex at an offset of 0: 8 mm on a 12 mm hex, 11.5 on a 17 | An adaptor's: how thick the wheel is where its screw goes through, from its hex pocket's floor to the wheel nut's recess. The screw's length follows it |

A rim and a hub with their defaults fit each other: both take the bought hex for the design's
scale, and the rim's pocket has the snug fit.

## Tracks

![A track system: the links round the loop, the sprocket, the idler on its tensioner and five road wheels](images/track-set.png)

`track` makes a whole track system in one run, every part a component: **one link**, placed round
the loop as many times as the track has links, the **drive sprocket**, the **idler** on its
**tensioner**, and the **road wheels** under the bottom run. The sprocket, the idler and the road
wheels turn on revolute joints geared to the sprocket at the track's speed, and the tensioner
slides on its slots: drive the sprocket's joint (**Assemble > Drive Joints**) and the wheels turn
with it. The links are placed round the loop without joints of their own.

At 1/10 a track has an 11 mm pitch, as printed robot tracks have, and is 40 mm wide; the sizes
follow `omi_scale` (8 mm and 25 mm at 1/16), and a size you type is used as it is. Left at 0,
they also fit your printer: a barrel keeps three lines round its pin's loose hole, and a wide
nozzle's two lines need room for the sprocket's teeth between the barrels and across the links'
window, so the pitch is made longer, the barrel thicker or thinner than 0.6 of it and the track
wider where the scale's are too small for them (at 1/16 with a 0.6 mm nozzle, a 10 mm pitch with
6.1 mm barrels). **Build: one
link** makes a single link and its printed pin as they print, to check the fit before printing a
whole track.

![Links apart: pinned links on filament, printed and steel pins, and snap links](images/track-links.png)

### Links and hinges

A link prints **on its outer face**, the face on the ground. Seen from the side it is a slab as
thick as its **barrels**, the round knuckles at its pins (0.6 of the pitch, 6.6 mm at 1/10, or
three printed lines round the pin's loose hole where that is thicker, 4.9 mm on 1.75 mm filament); the
faces under the barrels lean 45° to the bed, and the pin holes are teardrops pointing up, so
nothing overhangs. From above, three bands run along it: the centre knuckle round its first pin,
the two outer knuckles round its second, and gaps between them as wide as the printer's loose fit,
their bed edges chamfered against elephant's foot. The next link's centre knuckle goes between
this one's outer knuckles. A **window** through the middle takes the sprocket's teeth and lets dirt
fall out.

| Links | The hinge | Bought parts |
|---|---|---|
| **Pinned** (default) | A pin through the knuckles, pressed into the centre knuckle (its hole is the pin + the press fit + hole compensation) and turning in the outer knuckles (+ the sliding fit) | **1.75 mm filament** (default: cut to length, its ends melted over), **2.85 mm filament**, **printed pins** (3 mm at 1/10, lying on a flat, one a link), or **steel pins** (2 mm at 1/10) |
| **Snap** | Studs on the outer knuckles snap into the next link's centre knuckle. The outer knuckles are arms, cut free beside them, and spread as the next link goes in; the centre knuckle's corners are chamfered to start them | None. The arms stretch as they snap: the reply gives how much, and asks for nylon or TPU when it is past 4 % |

Filament pins suit tracks up to about 32 mm wide; wider ones bind and bend them, so the reply
suggests 2.85 mm filament or steel. Printed pins are made with the track, one at every hinge.

### Grousers and guide horns

The **grousers** are **bars**: a groove across the middle of each link leaves a bar of rubbing face
over every pin. The groove's sides lean 30° from vertical, so the links still print on that face,
and it opens on the bed only where every band of the link lies there, so no knuckle's edge hangs
over it: 1.6 mm deep at 1/10. Or the links are **flat**, for smooth floors or TPU pads glued on.
**Guide horns** stand on the inner face at both edges, as tall as 0.45 of the pitch, their faces
leaning so that two neighbours' horns miss each other as the track wraps the sprocket; the
sprocket, the idler and the road wheels run between them. A horn stands across the layers and a
wheel pushes it sideways in every turn, so its inner root flares in at 45° (the overhang limit,
when that is less), as little as lets it break no sooner across the layers than the plain horn
would along them: 3.2 mm across and up at 1/10. The flare stays on the outer knuckle's band;
where that or the wheels leave too little room for it, the horn is made a little thicker
instead. A flare is at least a printed line wide, or none. Where a sprocket's hub stands past the
horns' inner edges, the horns are made shorter until their tips, which pass nearest it at the
links' middles, clear it by 0.5 mm. A snap link's horns stand on its arms and have no room: print
snap links in nylon or TPU.

### Sprocket, idler and road wheels

| Part | What it is |
|---|---|
| **Sprocket** | Pockets on the pitch circle, p / sin(180°/N) across (42.5 mm for 12 teeth of 11 mm), each the barrel's radius plus the **pocket clearance** (0.5 mm: 0.15 packed with dirt in the research). The teeth's flanks are a roller chain's, arcs about the next pocket that clear a barrel as it rolls in. An even number of teeth, 8 to 30. It goes on the car's **wheel hex** as a rim does (the hex's pocket on the inner side, the wheel nut's recess under bridged layers on the outer face) or on a **pin** across the axle. It prints on its outer face |
| **Idler** | A smooth wheel the sprocket's size, its rim under the links' middles as they wrap it, so the runs are level |
| **Road wheels** | 30 mm at 1/10, evenly spaced under the bottom run, clear of the sprocket and the idler, and their axles clear of the tensioner; **0** fits as many as there is room for, 5 on a 1/10 track 200 mm long |

The idler and the road wheels turn on axles (4 mm at 1/10, an M4 bolt) on a **printed bushing**
(a sliding fit) or **two ball bearings** stacked in a seat from the inner side (624 on a 4 mm
axle). They print flat, their bed edges chamfered, and their rims chamfered as far as the horns'
roots flare, so they run as close between the horns as before (the chamfer on the bed leans 45°).

### The loop and the tensioner

The **centre distance** sets the link count. It is rounded to whole pitches, so that a track of
N teeth and k pitches between the axles has N + 2k links and is taut at the tensioner's middle:
200 mm asked at 1/10 builds 198, 48 links. The reply gives the centre distance asked and built,
the link count and the track's length.

The **tensioner** is a printed plate the idler turns on, screwed to the hull with two M3 screws
through its slots: slide it out to tension the track. It travels a pitch either way of the middle,
so a link can be taken out or put in. It stands up from the idler's axle beside the track, its two
slots along the track one above the other over the axle, so as it slides it stays clear of the
road wheels' axles: they stand back from it by a washer twice their size, and where that leaves
fewer road wheels room, the reply's count is the one that fits.

**One run.** SolidCraft gives a plugin's run 256 host calls, its commands and its progress
reports; a track keeps two spare and reports its progress only at the end. The links along the
straight runs are copied one command each, and those round the sprocket and the idler two each,
so at 1/10 a track 759 mm between the axles (150 links, 253 calls) on filament pins, or 319 mm
(70 links, 254 calls) with printed pins, is the longest one run builds. A longer one is refused
before anything is built, with how much shorter it must be. Left to the scale, the centre grows to
what the sprocket and the idler need (30 teeth on the 8 mm pitch from 1/18 down). A pitch typed
whose sprocket has no room for its hub between barrels three lines round the pin keeps the
thinner barrel, its knuckles warned of.

## Fits and printing

OmiWheels reads the printer profile from the design (`print_*` parameters, written by OmiPrint's
**Printer profile**; a design without them takes a Bambu Lab P2S with a 0.4 mm nozzle). Fits,
walls, gaps and the overhang limit don't scale.

| What | From the profile | P2S |
|---|---|---|
| Every hole and pocket | + hole compensation | + 0.2 mm |
| Hex pockets, pin slots, a hex hub's bore | + the snug fit | + 0.15 |
| A free hex's bushing, a link's outer knuckles on their pin, the track's wheels on their axles | + the sliding fit | + 0.35 |
| Bearing seats, a link's centre knuckle on its pin | + the press fit | − 0.05 |
| The gaps between a track's knuckles, its sprocket's teeth in the windows | the loose fit | 0.55 |
| The gap round a printed insert | the print-in-place gap | 0.3 |
| Slopes that face down | the overhang limit, at most 45° | 45° |
| Thin flat parts (faces, the beadlock ring) | whole layers | 0.2 |
| Bed edges and hole mouths on the bed | a chamfer twice the elephant's foot, 0.3 to 0.6 mm | 0.4 |

Every part marks its print face (`body.print_face`), so **File › Send to Slicer** lays it on the
bed the way it was drawn to print (as do STL and 3MF exports with `lay_on_print_faces`). The mark
goes well inside the flat face the part stands on, clear of its chamfers and holes; a hub whose
bore leaves its hex no flat ring between them is refused.

Each reply's `layer_lines` says, for every printed part, which way its layers run against the
loads it carries and whether each is strong, weak but sized or held, or weak; a weak one is also a
warning. A rim's barrel and hub, a hub's collar (a clamping hub's, slit, as an open ring), a
link's knuckles and guide horns and a sprocket's hub are sized for the loads that cross their
layers. What stays weak: a screw tapped across a clamping or set-screw hub's collar (**Screw holds
in: Nut** fixes it), a beadlock rim's barrel root beside its nut pockets or inserts, a snap link's
horns, and the knuckles of a pitch typed too short for three lines round the pin.

The replies give each part's material and settings:

- **Rims**: PETG, ASA or nylon, 4 walls, 30 to 40 % infill.
- **Tires**: TPU 95A (85A on a direct-drive printer grips better), 3 walls, slowly.
- **Inserts**: TPU, one wall, 4 to 6 % gyroid.
- **Hubs**: PETG, nylon or PC, 4 walls, 50 % infill or more.
- **Track links**: PETG, nylon or PLA (snap links nylon or TPU), 4 walls, 40 % infill or more; the
  sprocket and the wheels PETG or nylon.

**Joints.** A rim made with its tire or a beadlock ring turns on a revolute joint about its axle,
and its tire, insert and ring are held on it by rigid joints: drive the rim's joint (**Assemble >
Drive Joints**) and the whole wheel turns. Clear **Joints** to place the parts only. A tire's
printed insert, and a hub's printed pin, are held on their part the same way.

**Previews** leave out what they need not show, the print faces, joints, vents, the nut recess's
bridges, a lugged tire's turning and the track links' bevels, so the form's preview keeps up as you
type.

## Editing a part

Every rim, tire and hub keeps the inputs it was made with in the design. **Edit part**
(`omiwheels.edit`, in the Wheels menu) asks you to pick a part's body or one of its faces, and
opens the form that made it, filled in: change any input and **Apply**, and the part changes where
it is. A tire made with its rim is edited through the rim's form.

- **In place.** A part whose steps stay of the same kinds keeps its component, its sketches and its
  features, which take the new inputs, so features you added to it afterwards keep what they refer
  to. A part that now takes other steps (another face or drive, another tread) keeps its
  component and is built again in it. A part the inputs no longer make (a tire left out, a hub's
  printed pin) goes with its component, and one they add is made. The reply says
  `"edited": "in place"` or `"rebuilt"`; `failing` lists any later feature of yours that no longer
  computes.
- **Where you put it.** The wheel stays where you moved it, on the plane it was made on or another
  you choose; its joints are made again and turned as far as they were; each part is laid on its
  print face again.
- **Your names stay.** Names follow the new sizes ("Rim 55.9 x 35"), except names you gave: a part,
  body or feature you renamed keeps your name.
- **Scripts** edit a part by running its command with `op`, the record's key that the Edit form
  fills in, and only the inputs that change: `omiwheels.rim {"op": "1", "width": 35}`. The rest
  come from the record. An input shown only for some choice needs that choice given with it (the
  spokes with the rim's face), as SolidCraft 0.54 drops it otherwise. An input the part as made
  would not read (one shown only for another choice) is refused, with the field to give with it.
- The records live in the design: they are there after it is saved and opened again, they follow
  **Undo**, and a design opened without OmiWheels keeps them as they are. A design keeps any
  number of them.

## The Omi plugins

OmiWheels is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

| Plugin | What it makes |
| --- | --- |
| [OmiGears](https://github.com/omigamedev/omigears) | Gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives |
| [OmiPrint](https://github.com/omigamedev/omiprint) | The printer profile and its test pieces, a print check, support-free screw holes, and Split |
| **OmiWheels** | Rims, tires, hex hubs and tracks |
| [OmiDrive](https://github.com/omigamedev/omidrive) | Shafts, U-joints, couplings, bearings, differentials, gearboxes and axles |
| [OmiChassis](https://github.com/omigamedev/omichassis) | Ball joints, arms, knuckles, shocks, steering, grid blocks and brackets |
| [OmiPower](https://github.com/omigamedev/omipower) | Battery holders with contacts, motor and servo mounts, and trays |
| [OmiMold](https://github.com/omigamedev/omimold) | Molds for casting resin and rubber, silicone mold boxes and tire ring molds |
| [OmiLaser](https://github.com/omigamedev/omilaser) | Laser-cut plates, boxes, gears and engraving jigs, the kerf made up |
| [OmiLaser Export](https://github.com/omigamedev/omilaser-export) | LightBurn projects and laser SVGs of OmiLaser's parts |

## Building from source

OmiWheels is built from [omicore](https://github.com/omigamedev/omicore), the code all the Omi
plugins share, held here in `core/` and pinned to the commit each release is built from:
`plugins/omiwheels/` there holds its commands, forms, icons, pictures and tests. Changes to the plugin
are made, and issues opened, in omicore.

```bash
git clone --recursive https://github.com/omigamedev/omiwheels
cd omiwheels
./build.sh          # builds omiwheels-<version>.zip from core/
./build.sh --test   # and runs its host tests in SolidCraft
```

`./build.sh` needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools` and Python 3; with
`solidcraft-cli` on the `PATH` (or `SOLIDCRAFT_CLI` set to it) it also checks the package in
SolidCraft. A release is made by `./release.sh` with the GitHub CLI: see the
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#publishing-in-the-plugins-own-repository).

## License

[MIT](LICENSE).
