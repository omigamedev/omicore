# Printable mechanisms from tracked vehicles, rovers, legged robots and mobile robots (late 2026): what Omi plugins could generate

Notes for the report writer. They build on `Printable RC vehicle mechanics/other_vehicles.md` and do not repeat it. That file already covers:
- HowToMechatronics tank links and sprockets, and Christie roadwheels;
- the OSR and Sawppy rocker-bogie;
- Tr8x2 and Tr8x8 leadnut dimensions;
- the NopSCADlib drag chain;
- BOSL2 hinges and print-in-place clearances.

The OmiGears/OmiDrive generator names below refer to the generators that already exist (cycloidal, cycloidal-drive, planetary, planetary-gearbox, sprocket, track and so on).

How to read these notes:
- "(search excerpt)" marks a fact taken from a search-engine summary because the page itself was not opened or refused fetching. Treat those facts as lower confidence.
- "Inferences" hold my own reasoning and the proposed parameter sets.
- Dimensions are in mm unless stated otherwise.
- Licence flags: we only extract ideas and standard dimensions, never geometry. Where a source's licence is non-commercial, GPL, Patreon-paid or unstated, it is flagged.

---

## Q1. Which projects and designers stand out, and what makes their mechanisms clever?

### Takeaway
The most useful designs to learn from are the **quasi-direct-drive (QDD) actuators**:
- **OpenTorque:** 8:1 planetary with a cross-roller output bearing.
- **Aaed Musa's OpenQDD:** 9:1 helical planetary.
- **CARA:** 8:1 rope capstan, which Musa uses instead of gears.
- **The University of Michigan pair:** 7.5:1 planetary and a 15:1 Wolfrom compound, the only rigorously characterised printed actuators found, run for 420k strides.
- **Berkeley Humanoid Lite:** a printed PLA cycloidal with an AS5600 encoder.

Also notable: James Bruton's printed cycloidal openDog V3, the strain-wave hobby builds (TPU flexspline), and the five-bar legs (Q8bot, Stanford Doggo/Minitaur lineage). They are clever because they keep the reduction ratio low (≤10:1) and push the plastic's weakness into features the designer can control: layer orientation, preload screws, steel pins, and rope instead of teeth.

### Cited Findings

**Printed QDD actuators**
- **OpenTorque (Gabrael Levine).**
  - A QDD actuator with a large brushless motor, an encoder and a small 8:1 planetary gear set. Printing keeps it cheap. — [Hackaday 2019](https://hackaday.com/2019/06/24/a-better-motor-for-chickenwalkers/)
  - v2 replaced two thin-section ball bearings with a single cross-roller bearing.
  - The 8:1 ratio was chosen for higher peak torque and lower I²R losses.
  - The author rejected cycloidal because its higher ratio means higher reflected inertia, citing Kalouche's thesis for a maximum QDD ratio of 10:1.
  - The design was to be shared once finished; no licence was stated in the log.
  - [OpenTorque v2 log](https://hackaday.io/project/159404-opentorque-actuator/log/156019-opentorque-v2)
  - The designer reported no noticeable gear wear or added backlash in a user exchange (search excerpt). — [OpenTorque project](https://hackaday.io/project/159404-opentorque-actuator)
- **SpryDrive (bbokser)** is inspired by OpenTorque but uses a low-cost metal gearbox with a printed housing. It reports about 0.13° output backlash at 7:1 with a Herlea X8318S or Turnigy 9235 motor (search excerpt from the repo description). — [GitHub sprydrive](https://github.com/bbokser/sprydrive)
- **OpenQDD V1 (Aaed Musa).**
  - 90KV Eagle Power BLDC, ODrive S1 with an onboard encoder at the bottom of the actuator, and a 9:1 helical planetary at the top. Helical was chosen for high load and low noise.
  - The output bearing sits inside the assembly, so no gearbox cover is needed.
  - 16.36 Nm peak holding torque, 935 g, $247, 13 printed parts with vents for passive cooling.
  - Inspired by OpenTorque and James Bruton's cycloidal actuator. CAD is on GitHub; the licence is not on the page.
  - [aaedmusa.com OpenQDD](https://www.aaedmusa.com/projects/openqdd)
- **University of Michigan actuators (Urs, Enninful Adu, Rouse, Moore, arXiv 2202.12395, 2022).**
  - Two open-source QDD actuators for an 8–15 kg quadruped, under $200 each, with a T-Motor RI50 motor: a 7.5:1 planetary and a 15.04:1 "bilateral drive", a compound planetary of the Wolfrom topology.
  - Results: 7.5:1 has 19.1 Nm peak (2 s) and 4.4 Nm continuous at 482 g and 90×70 mm. 15:1 has 38.2 Nm peak and 8.8 Nm continuous at 536 g and 90×90 mm. The MIT Mini Cheetah benchmark is 17 Nm, 6:1, 480 g.
  - After 420k strides of Mini-Cheetah gait playback (57 h), efficiency fell only 2% and backlash grew by 26 mrad, with no failures.
  - Gears in FDM PLA. Parts near the motor are in SLA High-Temp resin, because the temperature can exceed PLA's glass transition.
  - Two 30×10 mm centrifugal fans nearly double the thermally limited torque.
  - [arXiv 2202.12395 PDF](https://arxiv.org/pdf/2202.12395)
- **Berkeley Humanoid Lite (2025).**
  - Printed PLA cycloidal actuators (housing, disks, input and output shafts), with a brass hex standoff embedded in the input shaft for stiffness. Motors are 6512 (M6C12 150KV) and 5010; the driver is a B-G431B-ESC1; the encoder is an **AS5600**. A 6811ZZ bearing sets the 6512's size.
  - Measured: about 90% mechanical efficiency and about 319.5 Nm/rad stiffness, against about 1468 Nm/rad for a PA-CF cycloidal in prior work. Maximum backlash across six new units was 0.0229 rad.
  - Cost: $188 per 6512 actuator; under $5,000 for the 16 kg robot.
  - Hardware is "fully open-source", but no licence is named in the paper.
  - [arXiv 2504.17249](https://arxiv.org/html/2504.17249v1)
- **James Bruton, openDog V3.**
  - Moved from belt reduction (only about 5:1 in V2 because of space) to his own printed cycloidal drives, 12 in the full robot.
  - Publicly released December 2021.
  - Later dog designs put basic files on GitHub and fuller files on Patreon. **Flag: partly paid (Patreon).**
  - [Hackaday 2021](https://hackaday.com/2021/12/18/opendog-version-3-is-ready-to-go-walkies) (search excerpt); [Hackster](https://www.hackster.io/news/james-bruton-designed-his-newest-robot-dog-for-you-to-build-bef78c03a7a8) (search excerpt)
- **Cycloidal QDD for a quadruped (scferro).**
  - 19:1, "the highest tested ratio that remained easily back-drivable". Two disks 180° out of phase to reduce vibration, needle bearings on the cam lobes, and a 5008 BLDC with an ODrive.
  - Encoder: an AS5045B on a PCB behind the motor, with the magnet glued to the shaft end.
  - Over 12 Nm static (the controller's current limit, not the gearbox). 454 g, Ø80×67 mm, under $60.
  - Practice: print slightly tight, then run a break-in, because the gearbox loosened as print imperfections wore down.
  - [scferro.github.io](https://scferro.github.io/projects/03-actuator)
- **Skyentific's 7-DOF printed arm** uses belt plus planetary reduction (ratio above 8) and a two-motor differential. The builder accepted backlash and durability issues to avoid cables (search excerpt). — [Hackster](https://www.hackster.io/news/a-3d-printed-7dof-robotic-arm-13900fcd63fe)

**Capstan (rope) drives: Aaed Musa**
- **CARA** ("Capstans Are Really Awesome") is a quadruped with 12 joints, each an 8:1 printed capstan drive. It uses Eaglepower 90KV motors, ODrive S1 with magnetic encoders, and Dyneema DM20 rope; parts are in PC and PET-CF. Musa found cycloid foot trajectories best among triangular, rectangular and cycloid. **Flag: files via Patreon (paid).** (search excerpt) — [Hackster](https://www.hackster.io/news/aaed-musa-s-capstan-drive-equipped-robot-dog-amazes-us-9ae9cea22714); [Interesting Engineering](https://interestingengineering.com/innovation/us-cara-robot-dog-ropes)
- **Musa's capstan test actuator.**
  - 8.55:1 achieved. Exactly 8:1 drum diameters did not give 8:1, which he attributes to the helical drum pattern.
  - Dyneema DM20 was chosen after a two-week endurance test. Stainless wire broke within 5 h in every trial, and Vectran was also evaluated.
  - 3–5 turns give enough friction against slip. A lead screw tensions the rope, and the rope is fixed to the big drum at both ends. Both drums carry a helical groove.
  - 852 g, 120° rotation, claimed zero backlash.
  - Lessons: the drum-to-rope D/d ratio matters more than rope strength. Synthetic rope creep adds slack, so low-creep rope is critical.
  - The test stand is on GitHub; no licence is named.
  - [aaedmusa.com Capstan Drive](https://www.aaedmusa.com/projects/capstandrive)

**Strain-wave (harmonic) hobby builds**
- **Hackaday.io 187309.**
  - Circular spline with 50 teeth and flexspline with 48. The strain-wave ratio is 48/(50−48) ≈ 24:1, followed by a GT2 16→36 belt stage (2.25:1), for about 54:1 in total.
  - Spur and double-helical teeth interlocked around the whole circumference, even at a 4-tooth difference. Strain-wave teeth must be "much shorter and more straight".
  - A PLA flexspline "pretty much exploded" after minutes; TPU worked.
  - The wave generator went from 4 to 6 bearings to add contact area and stop slipping with TPU.
  - 41.3 kg·cm (about 4 Nm) at 12 V with a 775 brushed motor.
  - No licence stated; files are on an external site.
  - [hackaday.io project 187309](https://hackaday.io/project/187309-3d-printable-strain-wave-gearbox-harmonic-drive)
- **Fictiv, testing printed flexsplines** (cup type, teeth outside the open end):
  - MJF nylon worked at about 100 and about 500 rpm ("very rigid and a bit elastic").
  - SLS nylon worked at low speed but stuck above about 200 rpm.
  - PolyJet 90A was too flexible and stuck at high speed.
  - The circular spline must have two more teeth than the flexspline. Strain-wave ratios run 30:1 to 320:1.
  - [Fictiv "Finding Flexibility"](https://www.fictiv.com/articles/finding-flexibility)

**Split-ring compound planetary (high-ratio arms)** (search excerpts)
- A GitHub WIP gives 70.5:1 at 0.15 Nm net torque, for a 6-DOF arm. — [AdwaitZarbade](https://github.com/AdwaitZarbade/SplitRing-Compound-Planetary-Gearbox)
- A NEMA17 reducer at 120:1 ships with a parametric spreadsheet. — [MakerWorld 498342](https://makerworld.com/en/models/498342-split-ring-compound-planetary-gear-1-120-ratio)
- The RR1 arm shoulder uses 40:1 on NEMA23. — [Printables 826668](https://www.printables.com/model/826668-split-ring-planetary-gearbox)
- 180:1 from stacked 4 mm rings, under 1 cm thick. — [Awesci](https://awesci.com/3d-printed-split-ring-planetary-gearbox/)
- A 2026 paper (BiPathCPG) notes compound planetaries sit between efficient but low-torque single-stage planetaries and high-torque but less efficient wolfrom and differential types. It also says small second-stage planets force wide second-stage gears, adding mass in both metal and printed versions. — [arXiv 2611.24142](https://arxiv.org/pdf/2611.24142)

**Leg designs**
- **Stanford Pupper.** Open-source quadruped under $2000, buildable in under 8 h, with torque-controllable brushless motors and parts "easily purchased or 3D printed" ([arXiv 2110.00736](https://arxiv.org/abs/2110.00736)). It uses M2006 motors with a two-stage planetary and mounts the knee motor at the knee, so no extra transmission is needed (search excerpt from the same paper). **Flag:** the arXiv listing is CC BY-NC-SA 4.0, and the hardware licence was not confirmed.
- **Petoi Bittle.**
  - 12 PWM servos (EMAX 12 g on Bittle Evo, per a community reverse-engineering file).
  - The printed prototype cracked where elasticity was needed, so production moved to injection moulding (search excerpts).
  - [Hackster Petoi Bittle](https://www.hackster.io/RzLi/petoi-bittle-bbfb96); [GrabCAD rev-engineering](https://grabcad.com/library/petoi-bittle-evo-quadruped-robot-rev-engineering-1)
- **Q8bot (2025).**
  - Four identical five-bar legs, "similar to Stanford Doggo and Minitaur".
  - Each leg has 4 printed segments, 3 small ball bearings and 3 self-tapping screws.
  - Motors sit side by side, not coaxially, which simplifies the stack but shrinks the workspace.
  - Dynamixel XL330-M077 servos; 220 g; about $300.
  - Parts are identical copies mirrored across sides. Offset foot segments help turning in place, and a rubber band on the tip helps grip.
  - [arXiv 2508.01149](https://arxiv.org/html/2508.01149)
- **Stoch** uses a co-axial five-bar with carbon tubes joined by printed PLA connectors (search excerpt). — [arXiv 1901.00697](https://arxiv.org/pdf/1901.00697)
- **Hexapods.** The standard is 18 servos (SG90, MG92B) in a coxa, femur and tibia layout per leg.
  - Bob the Hexapod uses SG90s and a Pico, with IK only on femur and tibia. — [GitHub](https://github.com/Papouc/Bob-The-Hexapod)
  - Hexapod Mochi uses MG92B, an ESP32 and two PCA9685 boards. — [MakerWorld](https://makerworld.com/en/models/2399303)
  - **Flag:** Hexapod Macaroon's firmware is GPL v3. — [MakerWorld](https://makerworld.com/en/models/3326507-hexapod-macaroon)
  - All three are search excerpts.
- **MiniRHex (CMU)** is a 1-DOF-per-leg RHex hexapod with compliant printed legs. Its first printed leg was too stiff (search excerpt). — [MiniRHex paper](https://www.andrew.cmu.edu/user/amj1/papers/RSS2018ws_MiniRHex.pdf)

**Walking linkages**
- **Jansen "holy numbers"** (units are Jansen's):
  - Crank m = 15; fixed pivot at a = 38, l = 7.8 from the crank axle.
  - Links: j 50, b 41.5, k 61.9, c 39.3, d 40.1, e 55.8, f 39.4, g 36.7, h 65.7, i 49.
  - The foot T is the tip of the rigid triangle W–U–T.
  - Step 56.1, lift 22.3, slip of the grounded foot 2.86. The foot is grounded 31 of 72 positions.
  - Three legs share one crank, a third of a turn apart.
  - [planex2d Jansen example](https://planex2d.org/docs/examples/jansen-linkage.html)
- Jansen found the numbers by evolutionary computer search on gait criteria. A 2026 paper argues they are not optimal once joint wear is counted (search excerpt). — [arXiv 2606.22129](https://arxiv.org/pdf/2606.22129)
- **Klann linkage.**
  - 6 links per leg (Jansen: 8): frame, crank, two grounded rockers, two couplers.
  - Proportions optimise foot linearity over half of the crank turn; the rest lifts the foot. Two linkages coupled 180° apart keep the frame level.
  - Patent coordinates (US 6,260,862, unitless): crank shaft (1.599, 0.750), rocker axles (1.366, 1.366) and (1.009, 0.574), and crank pin (1.331, 0.750) in the extended position. The foot moves from x 0 to 1 at y 0.
  - [Wikipedia: Klann linkage](https://en.wikipedia.org/wiki/Klann_linkage)

### Inferences
- **The clever pattern.** Every successful printed actuator keeps the printed reduction low (7–10:1 QDD, 8:1 capstan, 15–19:1 at most for printed cycloidal or Wolfrom), uses a big off-the-shelf output bearing (cross-roller or 6811, 6807), and puts an absolute magnetic encoder on the motor axis. OmiGears has the gear stages already; the missing pieces are the actuator wrapper around them: output-bearing seat, magnet pocket, cooling vents, and carrier preload screws.
- **Capstan is the newest "gear" a generator could add.** Ratio by pitch diameters, a helical groove, a D/d check and a lead-screw tensioner make a generator distinct from anything in OmiGears, and it avoids printed-tooth wear entirely.
- **Leg generators:** Jansen (fixed proportions, scale only), Klann (patent proportions, scale only) and five-bar (free parameters) cover toys, walkers and real robot legs. Five-bar legs are the useful robot-grade one.

### Gaps
- OpenTorque's tooth counts and module, and OpenQDD's stage tooth counts, bearings and licence, were not on the pages read. Both are on GitHub, which I did not open.
- CARA drum diameters and rope diameter: not stated publicly (Patreon).
- Stanford Pupper's link lengths and Petoi's leg linkage were not retrieved.
- Skyentific's own backlash figures were not found.
- No printed Horstmann bogie build log was found. The only new torsion-bar items are a hackaday.io plan for spring-steel torsion bars in bushings ([hackaday.io 171690](https://hackaday.io/project/171690/logs), search excerpt) and a forum suggestion to use steel wire as a model torsion bar ([armorama archive](https://archive.armorama.com/forums/236095/index.htm), search excerpt).

---

## Q2. For each component type worth adding: standard dimensions and design rules

### Takeaway
Each candidate has a compact, sourceable rule set:
- strain wave: circular spline = flexspline + 2 teeth, with short straight teeth;
- cycloidal: lobes = pins − 1, ratio = lobes;
- capstan: ratio = pitch-diameter ratio, 3–5 wraps, a D/d minimum by rope type;
- mecanum: 45° rollers, at least 8 rollers for a round outline;
- AS5600: diametric magnet, 30–90 mT, 0.5–3 mm gap, ≤0.25 mm off-centre for Ø6;
- igus-style chains: pitch 10–20 mm with bend radius tied to pitch;
- Jansen and Klann: fixed proportions;
- printed BB slewing rings: 6 mm airsoft balls and "don't overfill".

### Cited Findings

**Strain-wave gear**
- The circular spline has two more teeth than the flexspline, and teeth fully mesh only at two opposed points. One wave-generator turn moves the flexspline two teeth the other way. — [Fictiv](https://www.fictiv.com/articles/finding-flexibility); [HowToMechatronics strain wave](https://howtomechatronics.com/how-it-works/what-is-strain-wave-gear-harmonic-drive-a-perfect-gear-set-for-robotics-applications/) (search excerpt)
- Ratio example: (48 − 50)/48 → 24.04:1, output reversed. Teeth must be short and straight; a bearing-roller wave generator (4–6 bearings) works with a TPU flexspline. — [hackaday.io 187309](https://hackaday.io/project/187309-3d-printable-strain-wave-gearbox-harmonic-drive)
- The flexspline must be "flexible at the sides yet rigid at the teeth". MJF nylon was the best material; SLS nylon was limited to about 200 rpm. — [Fictiv](https://www.fictiv.com/articles/finding-flexibility)
- Metal-AM flexspline patents print the flexspline vertically so every tooth has identical curvature (search excerpt). — [US11198181B2](https://patents.google.com/patent/US11198181B2/en)

**Cycloidal (rules for the existing generator)**
- HowToMechatronics 15:1 cycloidal: 15 disk lobes and 16 ring rollers. An initial even-ratio design "failed to assemble".
- Ring pins Ø6×30 with bushings ID6×OD10×L16. Output pins Ø6×24–25 (×6).
- Bearings: one 6807 (35×47×7) output, three 6803 (17×26×5) and one 6801 (12×21×5).
- XY compensation: disk contour −0.15 (−0.20 loose) and hole +0.10 (+0.15 loose); eccentric bearing seat contour +0.07 and hole +0.03.
- [HowToMechatronics drive comparison](https://howtomechatronics.com/how-it-works/what-is-the-best-3d-printed-drive-for-your-next-robotic-project/)
- Two disks 180° out of phase reduce vibration, and needle bearings ride on the lobes. — [scferro](https://scferro.github.io/projects/03-actuator)

**Planetary for printed actuators**
- All gears use a **30° pressure-angle** involute "to increase strength". — [arXiv 2202.12395](https://arxiv.org/pdf/2202.12395)
- The planet carrier is the output in a simple planetary. In the Wolfrom (bilateral) type the output is the second ring.
- Splines retain the ring torsionally, and carrier halves are aligned by pin-and-socket features. — [arXiv 2202.12395](https://arxiv.org/pdf/2202.12395)
- HowToMechatronics 2-stage 4:1×4:1 helical planetary:
  - Ball bearings in each planet (12 × 686, 6×13×5); pins Ø6×22; bearings 6807 and 6802 (15×24×5).
  - A design offset of 0.1 mm on the gears in CAD.
  - Ring and planet XY compensation 0 gave the least backlash (about 30 arcmin).
  - [HowToMechatronics drive comparison](https://howtomechatronics.com/how-it-works/what-is-the-best-3d-printed-drive-for-your-next-robotic-project/)
- The QDD ratio ceiling is about 10:1 (Kalouche thesis, as cited). — [OpenTorque v2](https://hackaday.io/project/159404-opentorque-actuator/log/156019-opentorque-v2)

**Capstan drive**
- Ratio = sector pitch diameter ÷ drum pitch diameter, both measured at the cable centre (search excerpt). — [Capstan drive design (Scribd)](https://www.scribd.com/document/849136589/Capstan-drive)
- Minimum D/d: 8:1 for braided Vectran. Steel-cable makers recommend 18:1 (Sandia synthetic-fibre capstan paper, search excerpt). — [OSTI 1340266](https://www.osti.gov/servlets/purl/1340266)
- A PETG printed drive with 1 mm steel wire rope reached 54,000 cycles. Undersized input drums failed early from bending stress (search excerpt). — [MDPI 2025](https://www.mdpi.com/2673-4591/159/1/52)
- 3–5 wraps prevent slip. Tension with a lead screw; the rope is anchored at both ends of the large drum; both drums carry a helical groove; the real ratio drifts from the nominal (8 → 8.55). — [aaedmusa.com Capstan](https://www.aaedmusa.com/projects/capstandrive)
- A Fusion add-in, "robotic-reducers", generates capstan, belt and cycloidal drives for steppers (search listing; licence not checked). — [GitHub dawidSowa2/robotic-reducers](https://github.com/dawidSowa2/robotic-reducers)

**Mecanum and omni wheels**
- Mecanum (Bengt Ilon, Mecanum AB). Rollers sit at 45° to the wheel plane and 45° to the axle line.
- Left- and right-handed wheels alternate on a four-wheel vehicle. The top roller axles are parallel to the vehicle diagonal.
- Diagonal pairs counter-rotating give sideways motion.
- [Wikipedia: Mecanum wheel](https://en.wikipedia.org/wiki/Mecanum_wheel)
- Academic roller counts are N = 6 or 8; at least 8 rollers are needed for the roller shape to give a circular outline (search excerpt). — [ERAU thesis](https://commons.erau.edu/cgi/viewcontent.cgi?article=1249&context=edt); [ResearchGate mecanum geometry](https://www.researchgate.net/publication/378304735_Geometry_and_Kinematics_of_the_Mecanum_Wheel_on_a_Plane_and_a_Sphere)
- Printed mecanum examples (search excerpts):
  - A 63.7 mm wheel with 9 rollers. — [MakerWorld 1405653](https://makerworld.com/en/models/1405653-mini-mecanum-wheels-n20-tt-cross-axle)
  - Kinisi: 150 mm with 14 rollers, PLA or ABS cores and TPU tires (a rigid tire cannot be fitted on the core). — [Printables 240567](https://www.printables.com/model/240567-kinisi-mecanum-wheels-model-1-150-mm-14-rollers)
  - A 100 mm prototype with a 19.5 mm maximum roller diameter. — [ResearchGate prototype](https://www.researchgate.net/publication/367259339_Prototype_of_3D_printed_mecanum_wheel)
  - A geared design with 9 TPU roller tires in spiral vase mode, pinned by 18 × M3×5 screws. — [Printables 1651226](https://www.printables.com/model/1651226-geared-mecanum-wheel)
  - Rollers printed vertically with a brim and sequential printing to avoid TPU stringing. — [Instructables](https://www.instructables.com/3D-Printed-Mecanum-Wheels/)
  - 26 mm dressmaker's pins as roller axles. — [Thingiverse 3127629](https://www.thingiverse.com/thing:3127629)
- Omni wheels (search excerpts):
  - A 60 mm V2 design: TPU rollers, PETG hub sides, M2.5 hardware. — [Printables 842937](https://www.printables.com/model/842937-60mm-omni-wheel-v2)
  - Double-row designs left too little clearance between rims, so the faces were offset. — [Fab Academy Oulu](https://fabacademy.org/2021/labs/oulu/students/kenichi-komatsu/projects/details/Omni-wheels/)
  - A nested "rollers inside rollers" single-row design, whose V2 swapped bearings for a bolt and bushing. — [MakerWorld 719381](https://makerworld.com/models/719381)
  - Rollers coated in silicone rubber. — [kiddo_omniwheel](https://github.com/makerspet/kiddo_omniwheel/)

**AS5600 encoder magnet**
- Use a diametrically magnetised on-axis magnet. Typical air gap 0.5–3 mm, depending on the magnet; a larger, stronger magnet allows a larger gap.
- Tune the gap so AGC sits mid-range (0–255 at 5 V, 0–128 at 3.3 V).
- With a Ø6 mm magnet, the rotation axis may be at most 0.25 mm off the package centre.
- Required Bz 30–90 mT; 8 mT minimum for magnet detection.
- [AS5600 datasheet (Mouser)](https://www.mouser.com/pdfdocs/AMS_AS5600_Datasheet_EN.PDF) (search excerpt; the PDF timed out on fetch); [ams magnet selection guide AN000271](https://www.mouser.com/pdfDocs/AnglePositionOnAxis_AN000271_2-00.pdf) (search excerpt)
- Printed actuators commonly glue the magnet on the rear end of the motor shaft and mount the encoder PCB behind the motor. — [scferro](https://scferro.github.io/projects/03-actuator); [Berkeley Humanoid Lite (AS5600)](https://arxiv.org/html/2504.17249v1)

**Cable chains (igus E2 micro family)** (search excerpts, catalogue years differ)
- Series 03: pitch 10 mm, inner height 5 mm, inner widths 5–10 mm, bend radii 10–28 mm. — [igus UK E2 micro](https://igus.co.uk/info/energy-chains-e-chains-e2-micro)
- Series 08: pitch 20 mm, bend radii 28, 38 and 48 mm. — [RS datasheet](https://docs.rs-online.com/215c/0900766b8141aaf2.pdf)
- Series 045: pitch 13 mm. — [igus s045](https://www.igus.com/us/pdf/s045.pdf)
- Series 06: listings conflict on pitch (inner height 10.5 mm, radii 18–38 mm). — [igus UK](https://www.igus.co.uk/wpck/1767/overview_E2micro)
- igus recommends the newer E2C-10, E2C-15, E2-10 and E2-15 for new designs. — [igus 2025 catalogue](https://blog.igus.ca/wp-content/uploads/2025/08/E2-Micro_Mini_E2000-2025.pdf)

**Slewing rings and large printed bearings** (search excerpts)
- Printed 6 mm BB race designs:
  - Suit low speed and moderate load. Do not overfill the races; a small unfilled gap is normal. — [MakerWorld 540530](https://makerworld.com/en/models/540530-6mm-bb-bearings-includes-f3d)
  - Sand the grooves before assembly, because stringing gets into the track. An OpenSCAD source generates other sizes and more rings for heavier loads. — [Thingiverse 653011](https://www.thingiverse.com/thing:653011)
  - One design needed more clearance in the BB track. — [3dmdb slewing](https://3dmdb.com/en/3d-models/slewing/)
- A gothic-arch (four-point) race gives two contact points per race, carrying radial, thrust and moment loads at once. One four-point bearing suits robot shoulder, elbow and wrist joints. — [Emerald "Bearings for robots"](https://www.emerald.com/insight/content/doi/10.1108/ir.2008.04935bad.005/full/html); [Machine Design](https://www.machinedesign.com/technologies/silver-linings)
- Slewing bearings are thin, so the structure they bolt to must be stiff enough not to distort them. — [Wikipedia: Slewing bearing](https://en.wikipedia.org/wiki/Slewing_bearing)

**Rover wheels: grousers and flexures** (search excerpts)
- DLR SCOUT rimless wheel: a hub, three POM flexure spokes and three TPU feet. An earlier spoke bent about 180° into a semicircle, which made attachment awkward. — [DLR ASTRA 2025](https://elib.dlr.de/221461/1/DF-astra25_final_v2.pdf)
- UCL Racing Mars wheel:
  - Airless TPU 1301 (Shore 86A) with a radial honeycomb lattice.
  - Earlier concepts used an ABS core with a TPU outer layer, joined by interference fit or interlocking teeth for servicing.
  - [Xometry case study](https://xometry.asia/en/case-studies/ucl-racing-flexible-airless-tyre/)
- On flat ground, grouser wear concentrates on the outer edge, and wear was visible on Sawppy's grousers. — [hackaday.io 167736 log](https://hackaday.io/project/167736/log/182667)
- "95A" names a nominal hardness class, not the stiffness, fatigue or tear strength of the printed part, so test coupons. — [arXiv 2610.36816](https://arxiv.org/pdf/2610.36816)

### Inferences
- **Strain-wave generator parameters:**
  - Flexspline teeth Zf, with the circular spline at Zf + 2 (fixed), giving ratio Zf/2.
  - Module, plus a short, straight-flank tooth (addendum well below a standard involute's).
  - Flexspline: cup or hat, wall thickness, TPU or nylon hint.
  - Wave generator: an ellipse with a thin bearing, or 4–6 roller bearings (623/624/684) on an elliptical carrier.
  - Since the hackaday build reached about 4 Nm with TPU, the generator should label it a low-torque, high-ratio option.
- **Cycloidal checks.** The existing generator should enforce lobes = pins − 1 and offer two disks at 180°. It should expose the roller-bushing option (Ø6 pin + 10 mm OD bushing) and an XY-compensation pair (contour/hole) per part. The "even ratio failed to assemble" note suggests checking disk-phase and output-hole symmetry when two disks are used. That is my reading, not the author's stated cause.
- **Capstan generator parameters:**
  - Rope diameter d and type (Dyneema, Vectran, steel).
  - Drum pitch diameter, with a warning when D/d is below 8 for synthetic rope and below 18 for steel.
  - Sector pitch diameter, giving the ratio; sector angle (120° on Musa's).
  - Wraps 3–5 with a helical groove pitch slightly above d.
  - Anchor holes at both sector ends, and a lead-screw tensioner block.
  - Report the "true" ratio as (D_sector + d)/(D_drum + d), both measured at the rope centre.
- **Mecanum or omni generator parameters:**
  - Wheel OD, roller count (default ≥8; printed examples are 9 at 63.7 mm and 14 at 150 mm, about 22–34 mm of rim per roller).
  - Roller angle (45° mecanum, 90° omni), handedness (L/R pair).
  - Roller core plus TPU tire thickness.
  - Axle type (M3 screw, pin, 2 mm rod), hub bore (reuse the OmiWheels hub).
  - The roller's outer profile should be solved so the wheel's silhouette is a circle, which is the geometry the ResearchGate paper treats.
- **Encoder magnet holder (small, high value).** Magnet Ø6 (default), with thickness, press-fit or glue pocket, and shaft adapter (D, 5 mm, 8 mm). The sensor-side spacer should set a 0.5–3 mm gap (default about 1.5 mm, adjustable). Add a concentricity note (≤0.25 mm) and a PCB standoff for the common AS5600 breakout. Every printed actuator above uses one.
- **Cable chain.** Reuse NopSCADlib-style parameters (already in the earlier notes), adding presets that mirror igus pitches (10, 13, 15, 20 mm) and the matching bend-radius sets.
- **Slewing ring.** BB Ø6 (airsoft) default, race pitch diameter, ball count = floor(π·PCD/(d + gap)) with a gap of at least one ball's play. Gothic-arch race option, a fill-plug or split-race assembly, and a bolt circle with stiff flanges.
- **Rover wheel generator** (extends OmiWheels): grouser count, height and angle; a flexure-spoke option (curved spokes or 3-spoke rimless); TPU tread over a rigid core with an interlock-teeth option.

### Gaps
- **AS5600 magnet thickness.** The common "Ø6 × 2.5 mm" figure was not confirmed: the datasheet fetch timed out, and the search found no source naming 2.5 mm. Treat it as unverified.
- **Strain-wave tooth profile.** No source gave dimensions such as addendum, flank angle or module for printed teeth. The flexspline wall thickness used was also not found.
- **Mecanum roller profile.** No closed-form equation was retrieved (the ResearchGate paper was not opened).
- **Slewing rings.** No printed BB race clearance figure, and no ball-count formula from a primary source. The formula above is my own.
- **Lead screws.** Tr8 nut dimensions are in the earlier notes; nothing new was searched.
- **Not researched (no time):** pan-tilt heads, robot wrist designs (bevel differential wrists), and Petoi's leg linkage.

---

## Q3. Which printable approaches give low backlash and strength, and what fails?

### Takeaway
Measured data favours, in order:
1. **belt stages** (about 25 arcmin, 95–97% efficient, adjustable after wear);
2. **planetary with zero XY offset** (about 30 arcmin rising to about 60 after 8 h);
3. **capstan** (zero backlash, but rope creep and steel-wire fatigue);
4. **printed cycloidal**, whose results swing from good (BHL ≤0.023 rad, about 79 arcmin) to poor (HowToMechatronics: failed after about 2 h with PLA disk wear).

Strength comes from orientation and hardware more than from tooth form: gears printed axis-vertical, steel pins against delamination, screw preload on carriers, 30° pressure angle, metal nut pockets, and cooling.

### Cited Findings
- **HowToMechatronics, all PLA with a NEMA17:**
  - Cycloidal 15:1: about 60 arcmin tight, about 150 arcmin loose; about 60–66% efficient; failed after about 2 h with visible disk and output-hole wear.
  - Planetary 16:1: about 30 arcmin, rising to about 60 after 8 more hours; 78–84% efficient.
  - GT2 belt 16:1: about 25 arcmin, rising to about 35; 95–97% efficient when tight.
  - The author "would definitely avoid" printed cycloidal and recommends belts, because they can be re-tensioned after wear.
  - [HowToMechatronics drive comparison](https://howtomechatronics.com/how-it-works/what-is-the-best-3d-printed-drive-for-your-next-robotic-project/)
- **Printed cycloidal tolerance trade-off:**
  - Tight cam and lobe fits made back-driving hard or impossible, and loose fits lost precision. Print tight, then break in. — [scferro](https://scferro.github.io/projects/03-actuator)
  - Printed tolerances need more clearance than machined ones, which raises backlash. — [U. Twente thesis](https://essay.utwente.nl/fileshare/file/103595/103595_Volbeda_MA_EEMCS.pdf) (search excerpt)
  - Cycloidal is usually cited as lower-backlash than planetary, but with torque ripple and vibration. — [arXiv 2410.16591](https://arxiv.org/pdf/2410.16591) (search excerpt)
- **Berkeley Humanoid Lite cycloidal (PLA):**
  - Backlash ≤0.0229 rad across six units; 60 h pendulum test: backlash rose gradually but stayed acceptable, and efficiency recovered after an initial dip.
  - Failure concerns: wear, heat at high load, and breaks along layer boundaries.
  - PLA stiffness about 319 Nm/rad against about 1468 Nm/rad for PA-CF.
  - [arXiv 2504.17249](https://arxiv.org/html/2504.17249v1)
- **University of Michigan design rules for printed actuators:**
  - Print gears with the axis along Z so tangential tooth forces stay in the strong XY plane.
  - Where loads cross layers, add metal pins.
  - Stop delamination with compression preload (screws between the carrier halves).
  - Embed metal nuts in pockets rather than heat-set inserts near edges, which warp.
  - Use splines for torsional retention, and resin parts near the hot motor.
  - Durability: 420k strides gave 26 mrad backlash growth and 2% efficiency loss.
  - [arXiv 2202.12395](https://arxiv.org/pdf/2202.12395)
- **Capstan:** stainless wire broke within 5 h, so use Dyneema DM20 or Vectran for low creep; D/d dominates life. — [aaedmusa.com Capstan](https://www.aaedmusa.com/projects/capstandrive). Undersized drums fail early from bending stress (search excerpt). — [MDPI 2025](https://www.mdpi.com/2673-4591/159/1/52)
- **Strain wave:** a PLA flexspline exploded within minutes; TPU worked. — [hackaday.io 187309](https://hackaday.io/project/187309-3d-printable-strain-wave-gearbox-harmonic-drive). SLS nylon stalls above about 200 rpm and soft PolyJet stalls at speed. — [Fictiv](https://www.fictiv.com/articles/finding-flexibility)
- **Metal gears in a printed housing:** SpryDrive steel gears reach about 0.13° (about 8 arcmin) at 7:1 (search excerpt). — [GitHub sprydrive](https://github.com/bbokser/sprydrive)
- **Printed robot-arm output bearing:** smooth by hand but noticeable backlash; tightening the raceways for axial play added friction that cut torque (search excerpt). — [Hackaday.io 157812 discussion](https://hackaday.io/project/157812-3d-printed-robot-actuator/discussion-109180)
- **Legs:** Petoi's printed prototype cracked where elasticity was needed (search excerpt). — [Hackster Petoi](https://www.hackster.io/RzLi/petoi-bittle-bbfb96). MiniRHex's first compliant printed leg was too stiff (search excerpt). — [MiniRHex](https://www.andrew.cmu.edu/user/amj1/papers/RSS2018ws_MiniRHex.pdf)

### Inferences
- **Unit check.** 0.0229 rad ≈ 1.31° ≈ 79 arcmin and 26 mrad ≈ 1.5°. So "low backlash" for printed reducers means roughly 0.5–1.5°, against about 0.13° for steel gears. The generators should state this honestly in tooltips.
- **Wear can be adjusted out only in belts and capstans.** The belt and capstan types can be re-tensioned; gear types cannot. A tensioner (slot, eccentric or lead screw) is therefore a feature worth generating alongside the OmiGears pulley and any future capstan.
- **What fails, and the generator countermeasure:**

  | Failure | Countermeasure |
  |---|---|
  | PLA cycloidal disk wear | Steel-pin bushings, and a nylon or PA-CF material hint |
  | Layer delamination | Axis-vertical gears, plus preload screws and alignment pins in carriers |
  | Heat near the motor | Vents or fan ducts, and a high-temperature material hint |
  | Rigid PLA flexures (flexspline, legs) | TPU or nylon hints, and minimum-thickness warnings |
  | Steel rope on small drums | D/d check |

### Gaps
- No controlled comparison of printed strain-wave against planetary backlash was found.
- No measured backlash for split-ring compound planetaries.
- No printed torsion-bar or Horstmann spring-rate data.

---

## Q4. Which of our existing components (tracks, sprockets, cycloidal, planetary) could be improved from these projects?

### Takeaway
The best returns come from:
- adding an **actuator mode** around the existing planetary and cycloidal generators: output bearing seat, AS5600 magnet pocket, carrier preload screws and pins, 30° pressure-angle option, vents;
- adding **Wolfrom and split-ring compound** options to planetary;
- making cycloidal **dual-disk with bushing rollers and per-part XY compensation**;
- giving tracks and sprockets **tensioner, torsion-bar and TPU tread options**.

The new generators worth adding are capstan, strain wave, mecanum/omni wheel, leg linkage (Jansen, Klann, five-bar), encoder magnet holder, slewing ring and cable chain.

### Cited Findings
- **Planetary.**
  - The QDD sweet spot is 7.5–10:1 single stage, with a cross-roller or large thin bearing at the output. — [arXiv 2202.12395](https://arxiv.org/pdf/2202.12395); [OpenTorque v2](https://hackaday.io/project/159404-opentorque-actuator/log/156019-opentorque-v2)
  - The Wolfrom (bilateral) compound gives 15:1 in the same 90 mm diameter at twice the peak torque (38.2 vs 19.1 Nm) for 54 g more. — [arXiv 2202.12395](https://arxiv.org/pdf/2202.12395)
  - Helical planetaries are used in OpenQDD and HowToMechatronics. — [OpenQDD](https://www.aaedmusa.com/projects/openqdd); [HowToMechatronics](https://howtomechatronics.com/how-it-works/what-is-the-best-3d-printed-drive-for-your-next-robotic-project/)
  - Split-ring compounds reach 40–180:1 for steppers on arms. — [Printables 826668](https://www.printables.com/model/826668-split-ring-planetary-gearbox); [Awesci](https://awesci.com/3d-printed-split-ring-planetary-gearbox/) (search excerpts)
- **Cycloidal.** Two disks at 180°, needle or bushing rollers, slightly tight printing with break-in, and an absolute encoder at the motor. — [scferro](https://scferro.github.io/projects/03-actuator); [HowToMechatronics](https://howtomechatronics.com/how-it-works/what-is-the-best-3d-printed-drive-for-your-next-robotic-project/); [Berkeley Humanoid Lite](https://arxiv.org/html/2504.17249v1)
- **Tracks and suspension.**
  - Torsion bars of spring steel in bushings (search excerpt). — [hackaday.io 171690](https://hackaday.io/project/171690/logs)
  - Lead-screw tensioning appears in capstans, and the screw-and-nut tensioner on tanks is in the earlier notes. — [aaedmusa.com Capstan](https://www.aaedmusa.com/projects/capstandrive)
  - TPU tread over a rigid core with interlocking teeth, used on rover wheels (search excerpt). — [Xometry UCL](https://xometry.asia/en/case-studies/ucl-racing-flexible-airless-tyre/)
- **Wheels.** Mecanum and omni wheels are standard robot-platform parts. Printed versions use rigid cores with TPU roller tires, M2.5/M3 screw axles or pins, and 9–16 rollers. — [Printables 240567](https://www.printables.com/model/240567-kinisi-mecanum-wheels-model-1-150-mm-14-rollers); [Printables 842937](https://www.printables.com/model/842937-60mm-omni-wheel-v2) (search excerpts)

### Inferences
- **omigears_planetary / planetary-gearbox:**
  - Add a pressure-angle option (20°/25°/30°) with 30° flagged for printed strength.
  - Add an "actuator" output: carrier as output with a bearing seat (6807, 6811 or cross-roller presets), carrier halves joined by preload screws and alignment pins, a spline-retained ring, and a magnet pocket on the sun or input shaft.
  - Add per-gear XY compensation (ring 0, planet 0 as the HowToMechatronics best case) and planet bearing seats (686).
  - Add Wolfrom (two rings, stepped planets) and split-ring compound modes.
  - Report a QDD warning above 10:1.
- **omigears_cycloidal / cycloidal-drive / cycloidal-reducer:**
  - Enforce lobes = pins − 1, offer dual disks at 180°, and offer pin + bushing rollers (Ø6 pin, 10 mm OD bushing preset).
  - Expose contour and hole compensation per part.
  - Add a tooltip that printed PLA cycloidal wears quickly (HowToMechatronics, about 2 h) and suggests nylon or PA-CF.
  - Add an eccentric shaft with a magnet pocket.
- **omiwheels_track / omigears_sprocket:**
  - Add tensioner variants (slot screw, lead-screw block, eccentric idler), a torsion-bar socket on road-wheel arms (hex or D, for steel rod or wire), grousers on links, and a "rubber-band" TPU belt mode with internal drive lugs.
  - Torsion-bar sizing data is missing, so expose the bar diameter only.
- **omiwheels_rim / tire:** add grousers (count, height, chevron angle), a flexure-spoke rim, and a TPU tire over a toothed core.
- **New generators, in priority order:**
  1. AS5600 magnet holder and encoder mount: tiny, and used by every actuator.
  2. Mecanum and omni wheel.
  3. Capstan drive.
  4. Leg linkages: Jansen and Klann at fixed proportions, scaled; five-bar with free links.
  5. Strain wave (labelled experimental, low torque).
  6. BB slewing ring and turntable.
  7. Cable chain with igus-like pitch presets.
- **Licence handling.** Patreon-gated designs (CARA, Bruton) and GPL firmware (Hexapod Macaroon) are referenced for ideas only. The Jansen proportions are published widely, and the Klann proportions come from a patent: US 6,260,862, filed after a 1998 provisional, so it has almost certainly expired by 2026 (my inference, not verified).

### Gaps
- I did not measure the existing OmiGears generators against these rules. The inferences assume features from the generator names only.
- No source gave the torsion-bar diameter or material for printed-scale tanks, or guide-horn dimensions (that gap carries over from the earlier notes).
- Pan-tilt heads and robot wrist (bevel differential) designs were not researched.
