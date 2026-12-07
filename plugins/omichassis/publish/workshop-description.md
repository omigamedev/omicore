OmiChassis makes the corners and the frame of an RC model to 3D print: ball joints and links,
suspension arms, steering knuckles for OmiWheels' hubs, coil-over shocks with printed springs,
steering linkages solved for the Ackermann you ask for, and the grid's blocks and brackets that hold
it all together. Each part is a component, sized for your printer, that prints without supports on
its marked face, and the parts that move are joined, so driving the servo saver steers both wheels
and a shock's spring closes up as it compresses. Its commands sit behind two buttons in the Model
tab's Plugins group: **Corners** and **Frame**.

![A front axle: two knuckles on their A-arms, the bellcranks, drag link and tie rods](images/omichassis-landscape.png)

## Ball joints

- **Ball studs** printed on a 45° cone and a flange, so the ball needs no support, or cups for
  bought **4.8, 5.8 and 6.8 mm** steel pivot balls.
- **Rod ends** with a **snap lip** split into fingers, or a **screwed ring** that comes apart
  without force. The lip leans within your printer's overhang limit and leaves the ball 10° and
  more to swing.
- **Links**: one printed part of a fixed length, or two rod ends on a bought **threaded rod** or
  **turnbuckle**, the rod's length worked out for you.
- The seat is your printer's **snug, sliding or press fit** on top of its hole compensation.

## Suspension arms

- **Lower and upper A-arms** printed flat, the upper one upside down so its cup opens onto the
  knuckle's ball, and **trailing arms** printed on their side with the axle in their far end.
- On a **printed, steel or screw hinge pin**, turning in their own bore or in **flanged bearings**;
  a **ball cup** or a **pin clevis** at the outer end, up to six **shock holes**.
- Pin **yaw and pitch** for sweep and anti-squat, and a **mount** with holes on the building-block
  grid. The arm swings ±30° on its joint.

## Knuckles

- **Front knuckles** on two ball studs or a **kingpin in a C-hub**, **rear hub carriers** on ball
  studs or a hinge pin, left or right.
- **Caster and KPI**: the knuckle prints flat and leans its axle instead. The reply gives the
  **scrub radius**, the **trail** and the **camber at lock**.
- A **printed or steel stub axle** for OmiWheels' free-turning hex hub, or **bearing seats** for a
  driven axle: 7 to 24 mm hexes, from your design's scale.

![The bellcrank linkage steering both knuckles](images/steering-bellcrank.png)

## Steering

- **Bellcranks and a drag link**, or a **rack and pinion** on a dovetail rail, driven by a standard
  or micro servo.
- **Ackermann from your wheelbase and track**: the steering arms' angle is solved for the
  percentage you ask, from parallel to anti-Ackermann. The reply lists the inside and outside wheel
  angles every 5° up to the lock, the **Ackermann error** and the turning radius.
- A printed **servo saver**: skewed spokes between hub and ring bend when a wheel is hit. It takes
  the servo's spline (15T to 25T, with a calibration value) or its own horn.
- The tie rods are the ball joint's links, and **both knuckles** can come with it, mirrored, with
  the solved arms.

![Three shocks: air, oil and friction-damped, one compressed on its printed spring](images/shocks.png)

## Shocks

- A **coil-over** whose body, cap and collar print on a **90° thread**: no supports, and the collar
  sets the preload. 95 mm eye to eye at 1/10, the stroke about 0.31 of the length.
- Damped by an **O-ring's friction**, by **oil** through holes in the piston on a steel rod, by
  **sealed air**, or not at all.
- An **eye** for a tower's M3 screw or a **ball cup** for an arm's ball stud at each end.
- A **printed spring** of diamond-section wire, on its own or round the body, or a **bought** one.
  The reply gives its **rate** worked out from the plastic, the wire and the coils, the travel, the
  installed lengths and, from a corner's mass, the **wheel rate** and the **ride frequency**.

![Brackets: an angle bracket, a shock tower, a servo mount with its servo, a channel, a gusset plate and a tube clamp](images/brackets.png)

## Blocks and brackets

- **Grid blocks** on the Omi grid (10 mm at 1/10, following the scale) or the 8 mm **toy grid**:
  beams straight or bent, corners, tees, plates, cube connectors, friction and snap pins, cross and
  hex axles that print lying on a flat, and spacers.
- **Brackets** on the same grid: angle brackets with 45° gussets, U channels, gusset plates, tube
  clamps, body posts, **shock towers** with the arms' M3 pilots, **servo mounts**, the steering's
  bellcrank post and **TPU bumpers**. Their holes are the grid's, a screw's, its pilots, or your own.

## Edit part

Pick any part OmiChassis made, a knuckle, a ball stud or a coil too, and **Edit part** reopens the
form that made it, filled in with the inputs it was made with. Change them and the parts change
where they are: features you added to them keep what they refer to, the joints are made again and
turned or slid as far as they were, and the steering's loop closes again from the servo saver to
the knuckles.

## Made for printing

Fits, gaps, walls and the overhang limit come from the printer profile in your design (OmiPrint's
**Printer profile**, or a Bambu Lab P2S with a 0.4 mm nozzle). Every part marks its print face for
**Send to Slicer**, and the replies list the bought hardware: screws, pins, bearings, balls and
rods.

## Install

Needs SolidCraft 0.51.0 or later. Use **Open in SolidCraft** on this page, or download the zip from
the [GitHub release](https://github.com/omigamedev/omichassis/releases/latest) and pick it in
**Preferences › Plugins › Install plugin…**. OmiChassis only runs modelling commands on the open
design: it asks for no file or network access. Later versions are offered on the
plugin's card in Preferences › Plugins.

## The Omi plugins

OmiChassis is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

- [OmiGears](https://github.com/omigamedev/omigears): gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives
- [OmiPrint](https://github.com/omigamedev/omiprint): the printer profile and its test pieces, a print check, support-free screw holes, and Split
- [OmiWheels](https://github.com/omigamedev/omiwheels): rims, tires, hex hubs and tracks
- [OmiDrive](https://github.com/omigamedev/omidrive): shafts, U-joints, couplings, bearings, differentials, gearboxes and axles
- **OmiChassis**: ball joints, arms, knuckles, shocks, steering, grid blocks and brackets
- [OmiPower](https://github.com/omigamedev/omipower): battery holders with contacts, motor and servo mounts, and trays
- [OmiMold](https://github.com/omigamedev/omimold): molds for casting resin and rubber, silicone mold boxes and tire ring molds
- [OmiLaser](https://github.com/omigamedev/omilaser): laser-cut plates, boxes, gears and engraving jigs, the kerf made up
- [OmiLaser Export](https://github.com/omigamedev/omilaser-export): LightBurn projects and laser SVGs of OmiLaser's parts

The full manual, with every input and the rules behind it, is the
[README on GitHub](https://github.com/omigamedev/omichassis#readme). MIT licensed.
