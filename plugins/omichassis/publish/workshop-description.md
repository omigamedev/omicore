OmiChassis makes the corners of an RC model to 3D print: ball joints and links, suspension arms,
steering knuckles for OmiWheels' hubs, and steering linkages solved for the Ackermann you ask for.
Each part is a component, sized for your printer, that prints without supports on its marked face,
and the parts that move are joined, so driving the servo saver steers both wheels. Its commands sit
behind one button in the Model tab's Plugins group: **Corners**.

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

## Made for printing

Fits, gaps, walls and the overhang limit come from the printer profile in your design (OmiPrint's
**Printer profile**, or a Bambu Lab P2S with a 0.4 mm nozzle). Every part marks its print face for
**Send to Slicer**, and the replies list the bought hardware: screws, pins, bearings, balls and
rods.

**Requires SolidCraft 0.51.0 or later.** The plugin asks for no file or network access.
