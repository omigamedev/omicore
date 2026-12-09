# OmiPower: a SolidCraft plugin

Printed parts round the bought electrical parts of an RC model or a robot, for
[SolidCraft](https://github.com/tangency-labs/solidcraft): battery holders whose contacts are
sized to your metal parts, motor and servo mounts sized from the makers' drawings, and trays and
boxes for packs and electronics. You fill in a form; OmiPower works the part out and builds it
with ordinary SolidCraft sketches and features, as a component of its own that prints without
supports on its marked face and carries holes on the building-block grid.

![OmiPower: battery holders, a motor bracket and a servo mount](images/omipower-landscape.png)

OmiPower is one of the [Omi plugins](https://github.com/omigamedev/omicore). Its commands sit
behind two buttons in the Model tab's Plugins group: **Power** (battery holders, trays) and
**Mounts** (motor and servo mounts).

## What it makes

| Command | What you get |
|---|---|
| Battery holder | AA, AAA, C, D, 9V, 14500, 16340/CR123A, 18650 (flat top, button top, protected, or any), 21700, CR2032 and custom cells, in series and parallel, side by side or end to end, with contact plates in slots sized to your metal, a printed spring or a bought one, wire exits, snap lips, a printed slide lid or strap slots |
| Tray or box | 2S LiPo (standard, shorty, low profile), NiMH stick, ESC, receiver or your own pack: a tray with rails and strap slots, or a box with a slide lid, and a notch for the leads |
| Motor mount | N20, 130 to 775 cans, Pololu 25D and 37D, TT, brushless inrunners and outrunners on a face plate, an L-bracket or a clamp, with slots towards the gear and the screws checked against the motor's drawing |
| Servo mount | Micro and standard servos on posts or through an L-bracket, held by printed pins or their own screws, with a printed spline horn or a plate for a bought horn |
| Edit part | Opens the form that made a holder, tray or mount you pick, filled in, and changes the part where it is ([Editing a part](#editing-a-part)) |

Every part is a component: move it, copy it or join it as any other. The parts go into the design
itself, whichever component is active, and that component stays active. Bought parts (a motor, a
servo) can be shown as reference bodies beside the mount, where they go; they are not printed.
A lid slides on a joint on its holder or box, a horn or a plate for a bought horn turns on one on
its mount, and a reference body is held on its mount by a rigid joint: drag the part and they go
with it.

## Install

Needs SolidCraft 0.51.0 or later. Use **Open in SolidCraft** on the plugin's Workshop page, or
download the zip from the [latest release](https://github.com/omigamedev/omipower/releases/latest)
and pick it in **Preferences › Plugins › Install plugin…**. OmiPower runs modelling commands on the
open design only: it asks for no file or network access.

## Battery holders

![Holders for AAA in line, 18650 in 2S2P, 9V blocks, coin cells and a C cell](images/battery-kinds.png)

### Cells and layouts

Pockets are sized from the **largest** cell the standard allows, and the contacts' travel from
the spread between the longest and the shortest:

| Cell | Largest | Shortest | Button |
|---|---|---|---|
| AA | Ø14.5 × 50.5 | 49.5 | Ø5.5 × 1.0 |
| AAA | Ø10.5 × 44.5 | 43.3 | Ø3.8 × 0.8 |
| C | Ø26.2 × 50.0 | 48.5 | Ø7.5 × 1.5 |
| D | Ø34.2 × 61.5 | 59.5 | Ø8.2 × 2.4 |
| 9V | 26.5 × 17.5 × 48.5 | 46.5 | snaps 12.7 apart |
| 14500 | Ø14.5 × 50.5 | 49.0 | |
| 16340 / CR123A | Ø17 × 35.2 | 34.0 | Ø6 × 1.0 |
| 18650 flat top | Ø18.4 × 65.0 | 64.7 | |
| 18650 button top | Ø18.4 × 67.5 | 66.5 | Ø5 × 1.0 |
| 18650 protected | Ø18.6 × 71.0 | 69.0 | Ø5 × 1.0 |
| 18650, any | Ø18.6 × 71.0 | 64.7 | |
| 21700 | Ø21.7 × 70.2 | 69.85 | |
| CR2032 | Ø20 × 3.2 | 3.0 | |

The pocket is the cell's largest diameter plus the printer profile's sliding fit and hole
compensation (0.55 mm by default). Cells never scale with the model: a 1/16 holder for AA is a
1/10 one but for its grid.

**Side by side**, each cell lies in a cradle of its own. Cells in series alternate, so the pack's
− end is at one end of the first cradle, a **bridging contact** joins every other end, and the
pack's + end is at the last cradle's free end. Cells in parallel share their contacts: a 2S2P pack
is two pairs of cradles. **End to end**, the cells in series touch + to − in one long cradle, and
parallel rows lie side by side with one contact across them at each end. The reply lists every
contact plate, its role (pack +, pack −, bridge) and its width.

### Contacts and the spring check

Every contact sits in a slot **0.1 mm thicker than the metal** (and the printer's hole
compensation more), cut into the end wall, or a printed spring's pusher, so that a plate the cell
pushes home is flush with the face the cell bears on: the slot's back lies the metal's thickness
behind that face, and its room in front. The spring check counts between the plates' faces. A
plate lies within its cell's end, so no printed lip can hold it there without taking the cell's
end instead: a drop of glue on its back keeps it in its slot with the cells out. Give the
plates' width, height and thickness: 0 takes 0.7 × the cell's diameter for both (10 × 10 for AA,
as Keystone's AA plates are). A plate on a printed spring stands in a slot in its pusher, which
keeps two printed lines either side of it, so it is 12.5 mm wide at most for AA and 8.5 for AAA.

Each row's − end has a compliant contact that takes up the cells' spread in length:

| Spring | What it is | Travel |
|---|---|---|
| **Printed spring** (default) | A zig-zag flexure printed with the holder, standing on the bed in a cavity through the floor, pushing a plate | 0.5 to 2 mm, as you set it |
| **Coil spring** (bought) | A coil spring on its plate, as battery contacts are sold | its free length less its solid length |
| **Leaf spring** (bought) | A bent leaf standing out from its plate | as you give it, at most its height |

**The spring check**: the travel must cover the spread of the cells it presses and still press the
shortest by 0.5 mm, so travel ≥ n × (L_max − L_min) + 0.5, where n is the number of cells end to
end in the row. AA needs 1.5 mm, AAA 1.7, C 2.0, D 2.5. An 18650 slot for flat tops to protected
cells needs 6.8 mm, which only a long coil spring gives. A spring that falls short is refused,
naming what it lacks. The slack left over is shared out, so the shortest cells and the longest are
pressed alike; the reply gives the numbers (`spring_check`).

The printed spring suits alkaline and NiMH cells only: Li-ion cells vary more, and draw more
current than a printed spring should carry. Spring holders in general suit about 2 to 3 A a cell;
above that, weld the cells into a pack with a BMS.

### The holder

- **Snap lips**: the walls wrap over the cells by the angle you give (20° by default), so the cells
  snap in. The angle is the lips' overhang, so it is checked against the printer's limit. A wall
  standing on the floor would flex across its layers at every cell change, so slits up through
  the floor beside each cradle free the side walls into beams along the holder, one stretch for
  each cell: held by the end walls and by a web of floor at each joint between cells in line, so
  each cell's walls are a beam of their own and the lips flex them along their layers. The lips
  wrap a stretch of each cell chosen so the walls strain no more than the material takes again
  and again and, with no cover, hold the cells against a 20 g knock (a hard landing or a tumble),
  each with a quarter to spare where a stretch does; beside a printed spring a web past its
  cavity ties the floor to the walls where that spares more, and past a side wire hole in front
  of its pusher. An outer wall, its foot freed by the slit, twists as well as bends as the lip
  pushes it, so it gives more easily and holds less, and the twist shears it across its layers;
  the hold counts the lip's friction on the cell, 0.2, which is about half of it. The reply gives
  the strain, the hold (`hold_cells_to_g`, the knock at which the lips let a cell go) and the
  twist's shear (`twist_shear_mpa`, against the 9.2 MPa PETG holds twisted across its layers, 11
  in PLA, 5.8 in ABS and ASA): 2 AA side by side 0.73% of PETG's 1.6%, 38 g and 2.9 MPa; AA in
  line on coil springs 0.53%, 26 g and 2 MPa, however many. Side walls too thin for the lips to
  fit grow by tenths, up to 2.4 mm (a motor clamp's walls), the end walls, the length and the
  base's holes staying where the walls you gave put them, and the reply says so. From 1.6 mm,
  with no cover: D cells to 1.7 to 2.3 mm in line, 2S2P and two side by side (in PLA only 2S2P,
  2.2 mm; in PA three side by side too); 21700 to 2.2 to 2.4 mm three side by side, and 2S2P in
  PC; C to 1.7 to 2.1 mm three side by side in PETG, PA-CF and PC; 18650 to 1.8 to 2 mm three side
  by side in PC. Past 2.4 mm the walls stay as you gave them and the reply warns, naming the walls
  that would fit, fewer degrees of lip and a lid or a strap: three D side by side in PETG, ABS
  and ASA (2.5 or 2.6 mm), and in PLA rows side by side of C, D and 16340, and three 16340 under
  a lid in ASA, whose middle cell opens the two walls between the rows by the whole reach, so
  thicker they strain more and no walls fit. Rows side by side share contact plates
  notched over the walls between them.
- **Cover**: none, a **printed slide lid** that slides along X into 45° grooves near the top of the
  side walls (from the + end), or **strap slots** in flanges either side for a hook-and-loop strap:
  two along a holder over 90 mm long, one along a shorter one, as many as fit with 4 mm beside
  each.
- **Wires** leave through the end walls, the side walls, or down through the floor under the end
  contacts (for their solder tabs). Through a side wall, a printed spring's wire leaves just in
  front of its pusher, clear of the spring.
- **9V blocks** lie in pockets with 10 mm for their snap clips and a slot for the clip's wires.
  **Coin cells** stack in round pockets on a plate, under a spring strip whose ends sit in slots
  through the rim, held down against the strip's bow by lips with 45° undersides over its edges
  (a narrow strip under a 45° roof); a hole under each stack pushes it out.
- Walls (1.6 mm), floor (1.2 mm) and the base's grid flanges are yours to set.

## Motor mounts

![An RS-540 on an L-bracket, its face slotted towards the gear](images/motor-bracket.png)

The motors, from their makers' drawings:

| Motor | Face | Usable screw depth |
|---|---|---|
| N20 (and 7.7 mm clones) | 2 × M1.6, 9.0 (7.7) apart | not in the drawing |
| 130, 280 | no tapped holes: a clamp holds them | |
| 180 | 2 × M2, 12.4 | 2.0 |
| 380 | 2 × M2.6, 16 | 4.0 |
| 445 | 2 × M3, 21 | 4.0 |
| 540 | 2 × M3, 25, Ø13 boss, vents | 5.0 |
| 550 | 2 × M3, 25 | 4.0 |
| 775 | 2 × M4, 29 | 5.0 |
| Pololu 25D | 2 × M3, 17 | 6.0 |
| Pololu 37D | 6 × M3 on Ø31, the shaft 7 off centre | 3.0 |
| TT | 2 × Ø3 through the gearbox, 17.6 apart | through-bolted |
| Brushless 3650 (540) | 2 × M3, 25 | |
| Brushless 2845 | M3 at 16 and 19 | |
| Brushless 4274 | M4, 25.4 | 5.5 |
| Outrunner 22xx | M3 cross 16 × 19 | |
| Outrunner 28xx | M3 cross 19 × 25 | |

A **custom** motor takes its body's diameter and length, two tapped face holes and their thread,
its shaft, its boss and how deep its screws may go. The mount's relief is 0.6 mm larger than the
boss; a boss of **0** is a flat face, and the relief is 0.6 mm larger than the shaft.

**Mounts**: a **face plate** (the motor's face against its underside, its shaft up through it,
grid holes round it), an **L-bracket** (a base with grid holes, a standing face plate and two
gussets rising to within four thicknesses of its top, so the face does not bend off the base across
its layers; the motor lies along X over the base and slides up the face towards its gear), or a
**clamp** (a cradle whose walls snap over the body, with slots for a cable tie) for cans whose
faces have no holes, N20s and TTs. A clamp's walls are the thickest, from 2.4 mm down to two
printed lines, whose lips snap over the motor once without straining more than the material takes
across its layers and which still carry the motor knocked at 20 g; the base, its tie slots and its
grid holes stay where 2.4 mm walls put them. **Snap lips** left at **-1** (the default) are the
steepest, up to 20°, whose walls are 1.6 mm or more and take both: 20° in PETG and nylon (2 mm
walls on a 540, 1.7 on a 280), 17° or 18° in PLA, 16° to 18° in PC, 14° to 17° in ABS and ASA,
with 1.6 to 2.4 mm walls, and none weak. Give an angle and it is kept: the walls thin for it, or
stay 2.4 mm and weak where none takes it, and the reply names the steepest they take; **0** is no
lips, the cable tie alone. A clamp recorded with its lips left out before they were automatic had
20° ones, and editing it keeps them; a script that leaves `lips` out now gets the shallower lips in PLA, ABS,
ASA and PC, its holes, base and fit unchanged. An N20's round can goes in the cradle, its flats
top and bottom so the lips hold its round sides, and its 12 × 10 gearbox past the clamp's end. A
TT's clamp is a cradle of two walls with its screws' holes and two M3 screws with nuts, the walls
sized for a 0.4 kg car (a bound: a small TT car with its pack) knocked sideways at 20 g on the
gearmotor's wheel: 3 mm in PLA, nylon and PC with M3 × 30 screws, 3.1 mm in PETG, 4.1 mm in ABS
and ASA with M3 × 35, the grid holes where 3 mm walls put them. A heavier car wants a sturdier
material or a plate. Outrunners bolt by their back to a plate or a bracket.
**Keep the vents clear** widens the boss relief to the screws on vented cans.

### Screw depth and mesh slots

A screw through a plate `t` thick reaches `length − t` into the motor, which must stay within the
drawing's usable screw length: a 3 mm plate on an RS-540 takes M3 × 8 at most, and a 4 mm plate on
a Pololu 37D M3 × 6 (its holes are only 3 deep, and deeper would reach its gears). Where the
drawing gives no depth, a screw may reach 1.5 × its diameter in (4.5 mm for M3). Give the screws
you have and a screw that reaches too far is refused, naming the longest that fits; leave it at 0
and the reply names the longest sold that fits. A screw must also hold by three threads.

The **mesh slot** lets the motor slide towards its gear: a pinion change moves the centre distance
by m·Δz/2, so a 3 mm slot covers 15 to 25 teeth at module 0.6. Each screw's slot keeps a wall of
one printed line at least between it, the boss relief and the other screws' slots, so the screw's
head keeps its seat. Left at 0 (the default), the slot is the longest that does, up to 4 mm; a slot
you give that is longer is refused, naming the longest the face takes. The reply gives the slot
used and the pinion range it covers at module 0.6, 32P, 48P and module 1. A pair of screws lies
across the slot and takes any length, so it gets 4 mm, but holes on the slot's line close in on the
relief as it grows: a 2845 takes 0.3 mm, a 22xx 1.3, a 28xx 1.8, a 4274 or a 37D 2. A bracket's
slots rise up its standing face, across the pair of screws as a plate's run across it, so the motor
slides up towards a gear above it; its holes lie flat, so they are teardrops, their tops cut flat
as low as the printer's longest bridge allows (a 4274 takes 1.2 mm there).

Print motor mounts in PETG, ASA or PC: motors run up to 77 °C, above PLA's softening point, and the
reply warns when the printer's material is PLA.

## Servo mounts and horns

![A standard servo on posts with a printed horn, and a micro servo through an L-bracket with a horn plate](images/servo-mount.png)

| Servo | Case | Ears |
|---|---|---|
| Micro (SG90 class) | 23.1 × 11.9 | one hole each, 27.9 apart, 15.8 up |
| Standard (40 × 20) | 40.2 × 20.2 | 49.5 × 10, 26.5 up |

An **ear mount** stands the servo between two posts under its ears, with a notch in one for its
wire; an **L-bracket** holds it through a cut-out in a plate, its ears on the plate, with a leg of
grid holes and gussets rising to within four thicknesses of its top, or to its top where the leg
over them would not carry the servo knocked and its horn pulled. In ABS and ASA the posts grow
outward along X and the bracket's leg inward toward the servo, so their roots carry those loads
across their layers; their bases and grid holes stay. The ears are held by
**printed pins** under their holes, or by the servo's own screws in pilot holes (EJOT's pilot rules
for your material). The pins only locate the ears: at the servo's stall torque they would bend off
across their layers, and the reply says so; where the servo works hard, use its screws.

A **printed horn** has the servo's spline (15T, 21T, 25T micro, 23T, 24T or 25T: Futaba 25T, Hitec
24T, JR 23T), prints arm down with the spline opening upward, and turns on the servo's output. A
printed spline under 6 mm is marginal on a 0.4 mm nozzle: print one, try it, and raise the **spline
calibration** if it is tight. The arm is 15 mm at 1/10, scaled. The hub round the spline twists
across its layers at the servo's stall torque, so it is as thick as OmiDrive's rule for printed
parts asks (the material's share of 20 MPa of shear: 9.2 in PETG): 10.8 mm for a standard's 25T
in PETG, 12.3 in ABS or ASA. It grows no closer than 1.5 mm to the arm's innermost hole, so a horn
keeps every linkage hole: a 15T feather spline on a standard servo stops at 8.9 mm, 15 MPa at
its 20 kg·cm stall, and the reply says it is weak. A **plate for a bought horn** is a
bar of grid holes that the horn screws to, so the servo drives grid parts.

## Trays and boxes

![A 2S LiPo tray, a shorty box and an ESC box](images/tray.png)

| Pack | Largest |
|---|---|
| 2S LiPo, standard hard case | 139 × 47 × 25.1 (the racing rules' limit, so every legal pack fits) |
| 2S LiPo, shorty | 97 × 47 × 25.1 |
| 2S LiPo, low profile | 139 × 47 × 18.5 |
| NiMH 6-cell stick | 140 × 48 × 25 |
| ESC (QuicRun 1060 class) | 36.5 × 32.2 × 18 |
| Receiver (3-channel) | 37.6 × 22.3 × 13 |

A **tray** is a floor with rails round the pack and slots either side for straps (as many as fit
along the pack); a **box** has walls to the pack's top and a printed slide lid. The lead notch, 16
mm wide, is in the +X end wall, leaving a wall's thickness of it either side (so the pack is 20 mm
wide or more with 2 mm walls), or in the side near the end (a pack 24 mm long or more). A pack
knocked at 20 g bends the walls off the floor across their layers, so a wall that would not hold it
is thickened outward and the reply says so, each end wall on its own section: a 2S tray's +X end
wall, beside the lead notch, is 2.34 mm (the tray 143.89 mm long, not 143.55), a 2S box's 2.38 and
2.93 mm (144.86); 145.21 and 146.64 in ABS or ASA. The grid holes stay where they were. The room
round the pack is the printer's loose fit
(0.55 mm) unless you set it. The reply of a LiPo tray carries the storage and charging limits:
store at 3.80 V a cell, charge to 4.20 V at most (4.35 V for HV), in a fireproof container.

## The grid

Every part carries holes on the building-block grid, so it pins or screws to any plate, beam or
mount and can be moved later. Two grids are offered:

- the **Omi grid** (default): 4.8 mm holes 10 mm apart at 1/10, following the model's scale
  (`omi_scale`), at least 5 mm apart and 2.5 mm across;
- the **toy grid**: 4.8 mm holes 8 mm apart at every scale, for the pins and axles of
  building-block toys.

Holes get the printer's hole compensation. Holders carry them in flanges at their ends, plates and
trays in their floor, brackets in their base or leg.

## Printing without supports

Every part prints in its marked orientation (its **print face**, so an STL or 3MF export lays it
flat) without supports:

- holders, trays and boxes print open side up; their contact slots and printed springs stand on
  the bed;
- lips and lid grooves overhang no more than the printer's limit (45° grooves; lips at the angle
  you give);
- holes whose axis lies flat (wire exits, a TT cradle's screws, a servo bracket's leg) are pointed
  teardrops, and a motor bracket's face holes teardrops cut flat within the printer's longest
  bridge, slotted upright;
- a horn prints arm down, its spline opening upward;
- every printed body names its loads against its layers in the reply (`layer_lines`): what lies in
  them, and what crosses them and what it is sized for;
- edges on the bed are chamfered against elephant's foot (twice the printer's elephant foot,
  0.3 to 0.6 mm; 0.4 mm on the P2S), and the print face is marked well inside the flat face, clear
  of the chamfer and of every hole through the floor.

Walls, fits and gaps come from the printer profile (`print_*` design parameters, a Bambu Lab P2S
with a 0.4 mm nozzle by default) and never scale. A form's live preview leaves out the chamfers and
the print faces.

## Editing a part

Every holder, tray and mount keeps the inputs it was made with in the design. **Edit part**
(`omipower.edit`, under **Power**) asks you to pick a part's body or one of its faces, a lid, a
horn or a reference body, and opens the form that made it, filled in: change any input and
**Apply**, and the part changes where it is.

- **In place.** A part whose steps stay of the same kinds keeps its component, its sketches and its
  features, which take the new inputs, so features you added to it afterwards keep what they refer
  to. A part that now takes other steps (another motor, a box for a tray) keeps its component and
  is built again in it. A part the inputs no longer make (a lid, a horn, a reference body left
  out) goes with its component, and one they add is made. The reply says `"edited": "in place"` or
  `"rebuilt"`; `failing` lists any later feature of yours that no longer computes.
- **Where you put it.** The part stays where you moved it. Its bed chamfers are picked by points,
  which SolidCraft 0.51.2 takes only at the part's origin, so the part goes back there while they
  change and returns. A lid's slider and a horn's joint are made again, as far open or turned as
  they were, and a reference body's rigid joint on its mount; each part is laid on its print face
  again.
- **Your names stay.** Names follow the new inputs ("Battery holder 3S AA"), except names you gave.
- **Scripts** edit a part by running its command with `op`, the record's key that the Edit form
  fills in, and only the inputs that change: `omipower.battery {"op": "1", "series": 3}`. The rest
  come from the record. An input shown only for some choice needs that choice given with it, as
  SolidCraft 0.54 drops it otherwise: `omipower.battery {"op": "1", "cell": "custom",
  "cell_diameter": 21}`. An input the part as made would not read (a custom cell's size for an AA
  holder) is refused, with the field to give with it.
- The records live in the design: they are there after it is saved and opened again, they follow
  **Undo**, and a design opened without OmiPower keeps them as they are.

## Scripts

Every command is the tool `omipower.<entry>` for SolidCraft's scripts, agents and MCP clients, with
the form's fields as its arguments; a field left out takes its default. Every reply is JSON: the
components made, the numbers that matter (the spring check, the screws, the slots), the hardware to
buy, and print notes.

## Sources

The cells, packs, contacts, motors and servos come from the research behind the Omi plugins
([`docs/research/`](https://github.com/omigamedev/omicore/tree/main/docs/research) in omicore):
Energizer's, Panasonic's, Samsung's and Molicel's cell sheets, Keystone's contacts, Mabuchi's and
Pololu's motor drawings, TowerPro's, Power HD's and Hitec's servo and spline sheets, and the racing
rules for LiPo packs. A value no drawing confirmed is marked in the source (`unverified`), as are
the rules chosen where no source gave one (`proposal`): the 0.5 mm preload, the printed spring's
shape, the 9V clip's room.

## The Omi plugins

OmiPower is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

| Plugin | What it makes |
| --- | --- |
| [OmiGears](https://github.com/omigamedev/omigears) | Gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives |
| [OmiPrint](https://github.com/omigamedev/omiprint) | The printer profile and its test pieces, a print check, support-free screw holes, and Split |
| [OmiWheels](https://github.com/omigamedev/omiwheels) | Rims, tires, hex hubs and tracks |
| [OmiDrive](https://github.com/omigamedev/omidrive) | Shafts, U-joints, couplings, bearings, differentials, gearboxes and axles |
| [OmiChassis](https://github.com/omigamedev/omichassis) | Ball joints, arms, knuckles, shocks, steering, grid blocks and brackets |
| **OmiPower** | Battery holders with contacts, motor and servo mounts, and trays |
| [OmiMold](https://github.com/omigamedev/omimold) | Molds for casting resin and rubber, silicone mold boxes and tire ring molds |
| [OmiLaser](https://github.com/omigamedev/omilaser) | Laser-cut plates, boxes, gears and engraving jigs, the kerf made up |
| [OmiLaser Export](https://github.com/omigamedev/omilaser-export) | LightBurn projects and laser SVGs of OmiLaser's parts |

## Building from source

OmiPower is built from [omicore](https://github.com/omigamedev/omicore), the code all the Omi
plugins share, held here in `core/` and pinned to the commit each release is built from:
`plugins/omipower/` there holds its commands, forms, icons, pictures and tests. Changes to the plugin
are made, and issues opened, in omicore.

```bash
git clone --recursive https://github.com/omigamedev/omipower
cd omipower
./build.sh          # builds omipower-<version>.zip from core/
./build.sh --test   # and runs its host tests in SolidCraft
```

`./build.sh` needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools` and Python 3; with
`solidcraft-cli` on the `PATH` (or `SOLIDCRAFT_CLI` set to it) it also checks the package in
SolidCraft. A release is made by `./release.sh` with the GitHub CLI: see the
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#publishing-in-the-plugins-own-repository).

## License

[MIT](LICENSE).
