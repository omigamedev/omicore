# Printable mechanisms for tracked vehicles, rovers, boats, aircraft, and generic robot mechanisms (OmiGears generator planning)

Notes for the report writer. "(search excerpt)" means the fact came from a search-engine summary of the linked page and the page itself was not opened. Usually the page refused automated fetching (403) or needed scripts to render. Treat those facts as lower confidence than facts from pages that were read directly. "Inferences" hold my own reasoning, including the proposed generators and their parameter sets. Dimensions are in mm unless stated otherwise.

---

## Q1. Tracked vehicles (RC tanks, robot platforms): track links and pins, sprockets matched to pitch, idlers and tensioners, road wheels, suspension, and popular projects

### Takeaway
Hobby printed tracks are almost always rigid pin-jointed links (PLA or PETG, sometimes with a TPU tread layer) at a pitch of about 11 mm, with steel, brass or filament pins. The drive sprocket follows the roller-chain rule PD = p / sin(180°/N). The failures the builders document are tooth-to-pin clearance that is too tight (dirt packs into it), pin hole fit, weak springs and motor sizing. None of the libraries I checked generates a matched set of link, sprocket, idler and road wheel, which makes a "track system" the clearest new generator for vehicles.

### Cited Findings

**Track links and pins**
- HowToMechatronics "Fully 3D Printed Tank" (v1): track link pitch 11 mm. Each link connects to the next "with just one additional part or pin". 78 links per track, pins about 43 mm long (which sets the track width), about 3.5 m of 2 mm rod per track. The pins are 2 mm brass welding rod or copper rod. Holes: the outer holes are a tight fit and the inner holes a loose fit, 2 mm at one end and 2.3 mm at the other. Links printed in PLA without supports, on a raft. 156 links took about 96 h to print. Slicer compensation: horizontal expansion 0.02 mm, hole horizontal expansion 0.04 mm, about 30% infill. — [HowToMechatronics v1](https://howtomechatronics.com/projects/fully-3d-printed-tank-tracked-robot-platform/)
- HowToMechatronics "BEAST" tank (v2): still 11 mm pitch. 214 links in total (about 500 g, about 30 h of printing). 2 mm pins in a 2.1 mm tight hole at one end and a 2.4 mm loose hole at the other. The BOM has about 12 m of 2 mm welding rod. Creality Print compensation: X-Y contour −0.07, hole +0.07. The author recommends test prints. — [HowToMechatronics v2](https://howtomechatronics.com/projects/making-a-beast-of-a-3d-printed-rc-tank-with-dual-speed-gearbox/)
- Fermilab student robot track (search excerpt; the PDF returned 403):
  - 2.85 mm printer filament used as the link joint pin, chosen for its strength, low cost and availability.
  - Hybrid links: the first six layers in TPU for traction and the rest in PETG at 240 °C, printed in one job with a filament swap. PLA did not bond to TPU.
  - TPU-only links gripped concrete better but lacked strength.
  - The team had earlier replaced bought tank treads with four wheels because of the cost and availability of replacement tracks, which is why they printed tracks.
  - [Fermilab CCI paper](https://indico.fnal.gov/event/60714/contributions/272516/attachments/170032/228657/Elijah%20Wilkinson%20CCI%20Final%20Paper.pdf)
- A Thingiverse track revision (search excerpt) says to clean the link holes with a 2 mm drill for 1.75 mm filament pins and a 3 mm drill for M3 screws or 3 mm filament pins. Another user said pin-type links are tight and need pushing and twisting to assemble. — [RC Tank Track mods v2 (stlfinder mirror)](https://stlfinder.com/model/rc-tank-track-mods-v2-vzPgKR2q/2158190) (the excerpt did not name its page; this listing is the likely source, not confirmed)
- An all-TPU track must be printed in TPU, because PLA, PETG and ABS "will not be flexible enough" (search excerpt). — [Printables TPU/TPE printed tank tracks](https://printables.com/model/613519-tputpe-printed-tank-tracks)
- From antweight combat robots: the tread's pliability and grip must suit the robot, or the tread bunches up. — [Hackaday 2022](https://hackaday.com/2022/12/18/antweight-combat-robot-tips-shared-from-experience)
- "Iron Maiden" (Open Robotics Discourse, posted 10 Feb 2026, replies to April 2026):
  - Rigid 3D-printed treads with more than 100 h of runtime on the tread and drivetrain.
  - The author's alternative, a TPU four-piece bolted drive belt, is quieter and lighter but slips when the robot turns in place.
  - A reviewer said tracks are slower, more failure-prone and noisier than wheels, and asked about rock intrusion and durability.
  - [Open Robotics Discourse](https://discourse.openrobotics.org/t/fully-3d-printable-industrial-grade-autonomous-tank-platform/52439)
- PiPBOT-1 by 3D Honza: a one-piece print-in-place tank chassis that prints flat, treads and wheels included, then folds "like a taco" around a chunky hinge.
  - Printing: about 7 h in PLA at 0.3 mm draft on a Prusa MK3S+.
  - Commenters' failures: the hinge seemed "welded" and could not fold, the tracks "were stuck together", one track broke off, and PLA did not stick to the bed.
  - [Hackaday 2023](https://hackaday.com/2023/01/20/one-piece-tank-chassis-pushes-print-in-place-to-new-heights)

**Sprocket geometry**
- Sprocket pitch diameter is PD = P / sin(180°/N), with P the chain pitch and N the tooth count. Pin centres travel on the pitch circle. — [Engineers Edge](https://engineersedge.com/calculators/sprocket_pitch_diameter_15579.htm); the same constant method appears in the [Tsubaki catalog](https://catalog.ustsubaki.com/view/303869790/216/) (28T, 1.750" pitch gives 15.630" PD)
- HowToMechatronics v1 sprocket:
  - 12 teeth, pitch diameter about 42 mm.
  - Three printed parts (a shaft coupler plus left and right halves) joined by three M3 bolts.
  - Tooth gap 9.1 mm against an 8.8 mm link barrel, for a loose fit.
  - Outdoors, dirt packed between links and sprocket. The fix was openings in the links and a sprocket offset 0.2 mm looser.
  - [HowToMechatronics v1](https://howtomechatronics.com/projects/fully-3d-printed-tank-tracked-robot-platform/)
- HowToMechatronics v2 sprocket: 20 teeth, pitch diameter about 69 mm, again in three parts joined by three M3 bolts. The link barrel radius is 4.4 mm and the sprocket is 4.9 mm, for a loose fit. — [HowToMechatronics v2](https://howtomechatronics.com/projects/making-a-beast-of-a-3d-printed-rc-tank-with-dual-speed-gearbox/)
- Component terms (full-size practice):
  - The drive sprocket sits at the front or the rear. German slack-track designs usually drove at the front, while the T-55 and M60 drive at the rear.
  - The idler is at the opposite end, and tensioning the track is its main job.
  - Return rollers keep the top run straight. Christie suspension uses slack track that droops onto large road wheels.
  - Guide horns on the inner surface engage grooves or gaps between the wheels to stop the track being thrown.
  - "Dead" track uses hinge-type pins and lies flat. "Live" track has bushings, so it curls slightly and helps the sprocket.
  - Rubber band tracks cannot be disassembled for repair.
  - [Wikipedia: Continuous track](https://en.wikipedia.org/wiki/Continuous_track)

**Idlers, tensioning, road wheels and suspension**
- HowToMechatronics v1:
  - Christie-style suspension with one spring and shock per roadwheel: 8 RC shocks, 41 mm extended, 11 mm travel. Four roadwheels per side with 16 mm of vertical travel.
  - Each roadwheel pivots on an M4×30 bolt with two 624 (4×13×5) bearings. Wheels are printed in two halves joined by three 2 mm × 23 mm rods.
  - Dynamic tension comes from a lever on the front arm. Static tension comes from an M3 bolt and a 15 mm M3 distance nut.
  - The stock springs were too weak: with 78 links the last roadwheel lifted, so all eight springs were replaced.
  - [HowToMechatronics v1](https://howtomechatronics.com/projects/fully-3d-printed-tank-tracked-robot-platform/)
- HowToMechatronics v2:
  - Bogies carrying two roadwheels each, with three spring and shock units per side: 70 mm shocks with 15 mm stroke giving 22 mm of wheel travel.
  - The front roadwheels are linked to the front idler, so the idler moves forward when the wheels rise and the track stays tensioned. Static tension uses a bolt and distance nut.
  - Hardware: 18 × 686 (6×13×5), 44 × 624 (4×13×5) and 6 × 684 (4×9×4) bearings, about 20 M3 inserts and about 30 M3 grub screws.
  - [HowToMechatronics v2](https://howtomechatronics.com/projects/making-a-beast-of-a-3d-printed-rc-tank-with-dual-speed-gearbox/)
- Drive sizing lessons:
  - v1 used 12 V 37 mm DC gearmotors. 888 rpm and 1280 rpm versions were "underpowered", while 20 rpm motors "were powerful enough to climb any obstacle". The author suggests about 50 rpm for slow speeds and no more than 500 rpm with at least a 1 to 2 A rating.
  - v2 moved to two 895 motors (12 V, 200 W, 3000 rpm) and a servo-shifted two-speed gearbox: a fixed 1.88:1 stage, then 2.76:1 (low, about 5.2:1 total, about 570 rpm) or 1:1 (high, about 1600 rpm).
  - A 25 kg servo moves the shifter, and it shifts while running. Gear bores are 5.9 mm on M6 threaded rod.
  - Sources: [v1](https://howtomechatronics.com/projects/fully-3d-printed-tank-tracked-robot-platform/); [v2](https://howtomechatronics.com/projects/making-a-beast-of-a-3d-printed-rc-tank-with-dual-speed-gearbox/)
- Size and print planning: v1 is about 400 × 300 mm. v2 is 547 × 397 mm, with a main body of about 1 kg of filament split in two for a 300 mm bed (four sections on a 220 mm bed). — [v1](https://howtomechatronics.com/projects/fully-3d-printed-tank-tracked-robot-platform/); [v2](https://howtomechatronics.com/projects/making-a-beast-of-a-3d-printed-rc-tank-with-dual-speed-gearbox/)
- Torsion bars and springs in printed scale tanks (search excerpts):
  - RC mini Panzer: torsion bars glued into the suspension arms. — [Printables 2189](https://www.printables.com/model/2189-rc-mini-panzer-with-working-suspension-and-fpv)
  - 1/20 T-34: torsion of the axles, with a slotted T-block. — [Printables 705346](https://www.printables.com/model/705346-another-t34-tank-120-scale)
  - 1/20 Sherman: small compression springs in the shocks. — [Printables 924831](https://www.printables.com/model/924831-another-sherman-tank-rev-2-rc)
  - 1/16 VK-16.02 Leopard: needs long-shaft gearboxes and comes with a suspension assembly document. — [Printables 245702](https://www.printables.com/model/245702-116-rc-panzer-tank-vk-1602-leopard-v093)
  - A 1/35 builder made Horstmann-style units from pen springs. — [RC Tank Warfare forum](https://www.rctankwarfare.co.uk/forums/viewtopic.php?p=373438)
- On printed springs, a Hackaday commenter argues they "aren't very springy". — [Hackaday 2018](https://hackaday.com/2018/05/03/3d-printed-tank-scores-suspension)
- In full-size practice torsion bars are the most common military suspension. Interleaved wheels allow longer torsion bars but trap mud and complicate maintenance. — [Wikipedia: Continuous track](https://en.wikipedia.org/wiki/Continuous_track)

### Inferences
- **The sprocket rule checks out against the builds.** 11/sin(15°) = 42.5 mm for 12T and 11/sin(9°) = 70.3 mm for 20T, which match the reported "about 42" and "about 69" mm. A generator can therefore reuse the roller-chain formula OmiGears already needs for sprockets. Other tooth counts at 11 mm pitch: 8T 28.7 mm, 10T 35.6 mm, 16T 56.4 mm.
- **Clearance defaults.** v1 had about 0.15 mm radial clearance (9.1 against 8.8) and packed with dirt outdoors. v2 used 0.5 mm radial (4.9 against 4.4). A sensible default is about 0.5 mm radial between tooth pocket and link barrel, plus dirt-relief windows in the link.
- **Pin holes.** Stepped holes are the documented pattern: tight 2.0–2.1 mm and loose 2.3–2.4 mm for a 2 mm rod. Filament pins: about 2.0 mm holes for 1.75 mm filament, about 3.0 mm for 2.85 mm filament or M3. Expose a pin type and a tight/loose clearance pair.
- **Proposed "Track system" generator, parameters:**
  - Pitch.
  - Link: width, thickness and barrel diameter.
  - Pin type and diameter (1.75 or 2.85 mm filament, 2 or 3 mm steel or brass rod, M3 screw) with tight and loose hole diameters.
  - Number of knuckles.
  - Guide horn: none, centre or double; height, width and draft.
  - Grouser height and pattern.
  - Optional TPU pad (thickness or number of first layers).
  - Dirt-relief windows.
  - Sprocket: tooth count and pocket clearance; split into halves with a bolt circle (3 × M3 in both builds); hub bore (D-flat, set screw, clamp or a gearbox output).
  - Idler: toothed or smooth, with a bearing seat.
  - Road wheel: diameter, bearing seat (624, 686 or 684), single wheel or a double wheel that straddles the horn.
  - Track loop: sprocket–idler centre distance, giving a link count of N = ceil((2C + π·PD)/p) for equal diameters, plus the resulting sag or tension travel.
- **Companion "suspension arm / bogie" generator, parameters:**
  - Pivot bolt (M4 in the builds) and bearing pair.
  - Arm length and angle.
  - Spring or shock mount points (41/11 mm and 70/15 mm shocks appear in the builds), with wheel travel computed from the shock stroke and lever ratio (v2 got 22 mm of wheel travel from a 15 mm stroke).
  - Torsion-bar socket (hex or D) as an alternative to shocks.
  - A tensioner as either a slot with a screw (static) or a link from the front arm to the idler (dynamic).
- **Joints.** Each link as a component with a revolute joint fits OmiGears' "every part a component, joined pairs" model. The joint count is large (78–107 links per side in the builds), so a patterned or instanced link is probably needed for performance.
- **Gearbox tie-in.** The servo-shifted two-speed gearbox in the v2 tank shows demand for a sliding-gear or dog-shift option in OmiGears gearboxes.

### Gaps
- I found no printed design that documents guide-horn dimensions or the guide-to-wheel gap.
- No printed Horstmann or torsion-bar design gave bar diameters, materials or spring rates.
- No wear data compares filament pins with steel or brass pins over time.
- One search excerpt reported that only links printed from very cheap filament broke outdoors, but I could not tell which page it came from, so it is excluded from the findings.
- The Fermilab paper and a Hackster article about a reusable track system returned 403. Their details come from search excerpts only.
- The rubber-band style TPU track versus the rigid-link trade-off is anecdotal (Iron Maiden, Fermilab). I found no measured traction data.

---

## Q2. Rovers: rocker-bogie suspension (JPL Open Source Rover, Sawppy), differential bar or gear, link proportions, wheel and motor modules

### Takeaway
The hobby rocker-bogie is a six-wheel pair of rockers, each carrying a two-wheel bogie, tied across the body by a differential. That differential is usually a top bar with turnbuckle or rod-end links (Sawppy, OSR) and sometimes a bevel-gear differential (a 2023 IAC research design). Load sharing is set by lever-arm ratios. The parts a generator could own are the pivot hubs with bearing seats, the link layout from wheel spacing, a differential (bar plus links, or three bevel gears, which reuses the existing OmiGears bevel generator), angle limiters, and steering or drive corner modules.

### Cited Findings
- JPL Open Source Rover (OSR) overview:
  - A scaled-down, build-it-yourself version of JPL's 6-wheel rover, made mostly from COTS goBILDA aluminium parts, at about $1600 total.
  - 10 motors. Top speed about 1.6 m/s, depending on motors; goBILDA 5203-series options trade stall torque for speed.
  - A 7.2 Ah battery gives at least 3 h of driving. The rover powers down below 13–14 V.
  - The design "can accommodate different wheel sizes". The docs call v3.1.0 the "previous major version", so a newer major version is current.
  - [OSR README](https://raw.githubusercontent.com/nasa-jpl/open-source-rover/master/README.md)
- OSR rocker-bogie:
  - Claimed to traverse obstacles "over 2 times the height of the wheel" and optimised for forward climbing. "Modular link lengths" allow custom geometry.
  - A rigid support resists lateral bending and twisting about the bogie joint.
  - The bogie uses two 96 mm extrusions. The rocker includes a long shaft of 288 mm (from the part number).
  - Joint: ball bearings in a hub, joined to a plastic control arm with M4 screws. The middle clamp is asymmetric, so 4 mm and 6 mm spacers are used, which "prevents the joint from flexing from side to side".
  - The rocker connects through a 45° bracket with M4×6 screws ("Avoid screws longer than 6mm").
  - [OSR Rocker-Bogie docs](https://open-source-rover.readthedocs.io/en/latest/mechanical/rocker_bogie/index.html)
- OSR differential pivot (search excerpt): it offloads forces from one side to the other while climbing and helps keep all six wheels on the ground. The pivot legs attach to the rocker-bogie 45° brackets with M4×8 screws, and the pivot mounts through an idler bearing hub with two M4×6 screws. — [OSR Main Body docs](https://open-source-rover.readthedocs.io/en/latest/mechanical/body/index.html)
- Sawppy (Roger Cheng):
  - Reproduces the Curiosity and Perseverance rocker-bogie kinematics, with LX-16A serial-bus servos and Misumi HFS3 aluminium extrusions joined by 3D-printed parts.
  - Budgets: V1 $500, Micro Sawppy target $100, V2 target $400.
  - The v1.0 chassis climbed a backpack "nearly twice the height of a wheel diameter". v1.1 added a rocker joint angle limiter.
  - Builders found V1 too complex and expensive, which led to Micro Sawppy.
  - [Sawppy README](https://github.com/Roger-random/Sawppy_Rover)
- Sawppy differential parts:
  - Parts: DiffBrace ×2, DiffEnd ×2 (one mirrored), DiffLink ×2, DiffLower, DiffUpper, Rod Support ×2.
  - The brace must be rotated 45° to fit a 200 × 200 mm bed.
  - The DiffLink is the most dimension-critical part. It grips the 8 mm differential rod with set screws, is reamed to 8 mm, and has M3 threads for a turnbuckle to the rocker arm.
  - The rod supports are also reamed. The lower part takes four M3 heat-set inserts, and the upper and lower parts each hold a bearing.
  - [Sawppy docs mirror: Print Differential](https://docs.ncnynl.com/en/sawppy/Print%20Differential/)
- Micro Sawppy Beta 1 used a thin "U" living hinge in its differential link. The author called it technically subpar but it did not visibly hinder the differential. The early design also had no mechanical rotation limiter at the bogie-to-rocker joint, which a later version added with M3 screws and washer spacers. (search excerpt) — [newscrewdriver.com Sawppy archive](https://newscrewdriver.com/category/projects/sawppy-the-rover/page/6)
- In Sawppy-family rovers the two rockers are joined by a differential bar across the top of the body. Another builder notes the differential carries the body's forward weight. (search excerpts) — [Sawppy components on Hackaday.io](https://hackaday.io/project/158208/components); [Hackaday.io "Weight on wheels" log](https://hackaday.io/project/165401/log/181234-weight-on-wheels)
- General rocker-bogie notes from Hackaday (2023):
  - Claims obstacles "up to twice the wheel's diameter" with all six wheels kept on the ground.
  - The chassis sits at the average angle of the two rockers, and there are no springs. Perseverance's top speed is about 0.12 km/h.
  - Many homebrew builds copy the six-wheel layout but omit the differential, which reduces climbing.
  - The article says Spirit and Curiosity use a geared differential and earlier designs used a differential pivot bar. I could not verify this; see Gaps.
  - [Hackaday 2023](https://hackaday.com/2023/09/14/rocker-bogie-suspension-the-beloved-solution-to-extra-planetary-rovers)
- A 2023 IAC paper (Politecnico di Torino) says the rocker-bogie differential "could consist of a differential bar or a gearbox". It chose straight bevel gears mainly to reduce production error compared with Gleason or hypoid gears. (search excerpt) — [Polito IRIS](https://iris.polito.it/retrieve/handle/11583/2992528/745021)
- A suspension patent says the vertical reaction-force ratios are set by the link-length ratios La:Lb and Lc:Ld, and gives an example of Fa:Fb1:Fb2 = 2:1:1. (search excerpt) — [US patent 11731473](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/11731473)
- Rocker-bogie optimisation studies use three or four link lengths and three wheel radii as design variables. (search excerpt) — [IARJSET paper (Scribd)](https://www.scribd.com/document/458633117/IARJSET-NCDMETE-13-pdf)

### Inferences
- **Equal-load layout, derived from statics** (consistent with the patent's ratio statement):
  - Put the bogie pivot midway between its two wheels, so each carries half the bogie load.
  - On the rocker, the horizontal distance from the body pivot to the single wheel should be twice the distance to the bogie pivot (moment balance: F·a = 2F·b).
  - With equal wheel spacing s, this puts the body pivot horizontally above the middle wheel.
  - A generator can take wheel diameter, wheel spacing, ground clearance and pivot heights, and solve the rocker and bogie link lengths and angles.
- **Climbing claims.** The sources say "2× wheel height" (OSR), "2× wheel diameter" (Hackaday) and "nearly 2× wheel diameter" (Sawppy). Treat about 2× wheel diameter as an upper bound for well-tuned builds.
- **Proposed "Rocker-bogie" generator, parameters:**
  - Wheel diameter and width, wheel spacing.
  - Pivot hub type: bearing seat (608, or the 686/624 family) with a shaft diameter (8 mm in Sawppy), or a printed bushing.
  - Link stock: printed beam, or a socket for 15 mm extrusion (Sawppy HFS3) or goBILDA-style channel.
  - Joint angle limits.
  - Differential: (a) a top bar with rod-end or turnbuckle links (M3 threads in Sawppy), or (b) a three-bevel-gear differential inside the body, built with the existing OmiGears bevel generator at a 1:1 pair with an idler.
  - Corner steering modules: servo pocket (LX-16A or standard servo, matching the existing servo-assets plugin) plus a steering knuckle.
  - Drive wheel hub: servo horn spline, D-shaft with set screw, or a 4 or 6 mm motor shaft clamp.
  - Bore options with a ream allowance and heat-set insert pockets, as Sawppy needs.
- **Joints.** Output revolute joints at all pivots, plus a coupling relation for the differential (equal and opposite rocker rotation), so users can check articulation before printing.

### Gaps
- I did not retrieve dimensioned OSR or Sawppy layouts: wheel diameters, link lengths and pivot heights live in their Onshape CAD, which I did not open.
- The real-rover history is unresolved. Hackaday says Spirit and Curiosity use geared differentials, and I found no primary NASA or JPL source to confirm or refute which missions used bars or gears.
- Bearing sizes and turnbuckle lengths in Sawppy's differential were not on the pages read.
- I found no hobby build that uses a printed bevel-gear differential instead of a bar.

---

## Q3. Boats: propellers, prop shafts and stuffing tubes, flexible couplings and dogbones, rudders and tiller arms, water-cooled motor mounts, popular printable boats

### Takeaway
Printed propellers do work at hobby scale. FDM two-blade props beat nylon "exotic" designs in one test, and printed PLA/ABS props survive 2S brushless jet boats. The weak points are impact and hub shear, and PETG fails by shattering. Sizes are spoken of as diameter plus pitch ratio ("442" = 42 mm at 1.4 P/D in the Octura scheme, per a forum). The rest of the drivetrain is standard sizes: 4 mm or 3/16" flex shafts, a 5→4 mm coupler, greased stuffing tubes and drive-dog gaps, and water jackets for 29/36/40/56 mm motor cans. Printable jet drives (M-Jet 30/35) power the most popular fully printed boats.

### Cited Findings

**Propellers**
- A printable 4-blade prop: 40 mm diameter, 20 mm pitch, for a 3 mm shaft. Printed without supports in bronze-fill filament at 0.15 mm layers. — [MyMiniFactory 54690](https://www.myminifactory.com/object/3d-print-boat-propeller-rc-54690)
- A parametric OpenSCAD boat-propeller generator (search excerpt; page returned 403):
  - Diameter, pitch and blade count are adjustable, in conventional, weedless and cleaver styles.
  - The blades need supports, with tree supports working best.
  - Tested on a brushed 775 motor with a 5 mm shaft.
  - The author suggests it for replacement props and for thrust bench tests.
  - [MakerWorld 2856599](https://makerworld.com/en/models/2856599-parametric-boat-propeller-generator)
- A solar boat test compared a home FDM 2-blade prop with professionally printed nylon bi-blade and toroidal props. "The 2-blade FDM-printed propeller ended up performing the best." Bubble tests showed stalling on the bi-blade and toroidal designs, and sanding or surface treatment made no noticeable difference. No diameters or pitches were given. — [Hackaday 2023](https://hackaday.com/2023/07/02/testing-futuristic-propeller-designs-with-a-3d-printer-and-a-solar-powered-boat)
- Mini RC Jet Boat: the hull, propeller, motor mount, servo holder, battery tray and servo coupler are all printed. A printed ABS or PLA propeller "holds up to the brushless outrunner on 2S just fine". (search excerpt) — [Instructables Mini RC Jet Boat](https://instructables.com/Mini-RC-Jet-Boat)
- Material and failure notes (search excerpts):
  - PETG "does tend to shatter when it fails", and nylon trades rigidity for toughness (a forum comment). — [BoingBoing BBS thread](https://bbs.boingboing.net/t/3d-printed-engine-fan-fails-spectacularly/202356?page=2)
  - In one modular marine prop, the hub rather than the blades was the weak point: it handled normal loads but not the shear of a strike. — [CompositesWorld](https://compositesworld.com/articles/boat-propellers-with-replaceable-interchangeable-blades)
- Octura prop numbering (forum, unverified):
  - The digits are pitch ratio then diameter in mm. "442" means P/D 1.4 at 42 mm, for example 1.65" × 1.4 = 2.31" pitch. "642" means P/D 1.6 at 42 mm.
  - [OffshoreElectrics forum](https://forums.offshoreelectrics.com/home/forum/offshoreelectrics-fe-boating-forums/prop-talk/64043-in-need-of-remembering-prop-number-conversions?p=1096514)
  - An X442 is suggested as a starting point for a 6S setup. — [RCU thread](https://www.rcuniverse.com/forum/speed-electric-109/11681456-propeller-starting-point.html)
- Full-size pitch ratios run 0.55–0.80 for working boats and 2.0 or more for racing boats. These figures do not transfer directly to RC. (search excerpt; the excerpt did not name its page and this one is the likely source) — [Powerboat & RIB "Perfect pitch"](https://powerboatandrib.com/boating-tuition/perfect-pitch/)

**Jet drives and popular printable boats** (search excerpts)
- The M-Jet 30 printable jet drive suits hulls of 35–55 cm. Its STLs are FDM-printable, mostly without supports, at about $18. — [CGTrader M-Jet](https://www.cgtrader.com/3d-print-models/hobby-diy/hobby-accessories/m-jet-3d-printable-jet-drive-for-rc-boats)
- The free Ragnarok jetsprint hull is 550 mm long, about 1/7.3 scale. — [CGTrader Ragnarok](https://www.cgtrader.com/free-3d-print-models/hobby-diy/hobby-accessories/ragnarok-3d-printable-rc-jetsprint-boat)
- The Panoko jet boat is 672 × 245 × 245 mm, for the M-Jet 35. — [CGTrader Panoko](https://www.cgtrader.com/3d-print-models/hobby-diy/hobby-accessories/panoko-jet-boat)
- A widely downloaded printable RC jet boat (with a newer hull and an extension) uses melt-in M3 threaded inserts. — [Printables 51680](https://www.printables.com/model/51680-3d-printed-rc-jet-boat-old-design); [Instructables](https://instructables.com/3D-Printed-RC-Water-Jet-Boat-Customizable-UNDER-CO)
- A "fully printable RC Jet Boat": water-cooled 2440 motor, 20 kg-class servo, MR84 bearing, a drive shaft with propeller, and about 16 h of printing. — [MakerWorld 1663291](https://makerworld.com/en/models/1663291-rc-jet-boat)

**Shafts, couplers, stuffing tubes** (search excerpts from listings and forums)
- 4 mm and 3/16" (4.76 mm) are the common flex-shaft sizes. Pro Boat sells a 5 mm motor to 4 mm flex-shaft coupler (PRB286010). Couplings of 8→6.35 mm and 6→4.76 mm are sold for 1/4" and 3/16" shafts. — [Walmart: Pro Boat PRB286010](https://www.walmart.com/ip/51101936); [eBay.de coupling listing](https://www.ebay.de/itm/154852836541)
- RCU forum guidance:
  - Leave about 3/16" between the drive dog and the strut on a .187" flex cable, because flex cables shorten under load.
  - The stuffing tube sets the shaft curve. Examples are a 9/32" tube for a .187" Teflon-lined cable and a 5/32" tube for a .098" cable without liner.
  - Keep the gap from tube end to strut under 2".
  - Grease stops water climbing the tube. Manuals say to coat the full flex shaft in marine grease, and builders fill the tube with a syringe.
  - Users disagree about running unlined tubes.
  - Sources: [RCU post](https://www.rcuniverse.com/forum/9069185-post10.html); [RCU stuffing tube help](https://rcuniverse.com/forum/speed-rc-gas-boats-236/3281590-stuffing-tube-help.html); [RCU stuffing box question](https://www.rcuniverse.com/forum/rc-boats-general-discussion-77/8344577-stuffing-box-question.html); [Traxxas boat maintenance](https://beta.traxxas.com/news/basic-boat-maintenance)

**Water cooling, rudders** (search excerpts)
- Water jackets are sold for 29, 36, 40 and 56 mm motor cans and for specific frame sizes (2960/3660/3674/4074/4082, 5684/5694). — [eBay.de jacket for 2960–4082 motors](https://www.ebay.de/itm/184097752374); [eBay.de 45 mm jacket for 36 mm motors](https://www.ebay.de/itm/204587857971); [eBay.de jacket for 5684/5694](https://www.ebay.de/itm/135074268593); [eBay.de 56 mm motor jacket](https://www.ebay.de/itm/115977813280); [VXB 36 mm jacket](https://vxb.com/products/beefy-aluminum-water-cooling-jacket-for-36mm-rc-bo); [Castle 1500-series jacket](https://amainhobbies.com/castle-creations-1500-series-motor-water-cooling-jacket-cse011-0170-00/p1503638) (listing titles; one listing also gave 5 mm OD fittings)
- A water-cooling mount exists for the BL2815 outrunner. — [HobbyKing Quanum](https://hobbyking.com/jp_jp/quanum-water-cooling-mount-of-bl2815-motor-for-v2-version.html)
- A printable 36 mm jacket needs 2 O-rings. — [MyMiniFactory 181029](https://www.myminifactory.com/object/3d-print-181029)
- A printed jet boat was run on a 540-size (3650) inrunner with a water jacket and a water-cooled ESC. — [tubespace: water cooling a 3D printed jetboat](https://tubespace.io/rcprinter/water-cooling-a-3dprinted-jetboat)
- One homebuilt boat's "rudder was too small to turn the boat", and its cooling loop overheated the motor and then the ESC. — [Instructables "Revolution"](https://www.instructables.com/Homemade-Brushless-RC-Boat-Revolution-)
- Rudder sizing:
  - Forums say there is no universal rule of thumb. On hydros the rudder must counter the turn fin. Keep no more than about 30% of the rudder area ahead of the post, and "a little bigger rather than smaller".
  - Copy the rudder shape from scale plans. On airboats, height matters more than width.
  - [Model Boats forum](https://www.modelboats.co.uk/forums/topic/rudder-sizes/); [OffshoreElectrics rudder size](https://forums.offshoreelectrics.com/home/forum/offshoreelectrics-fe-boating-forums/fast-electric-rc-boating-talk/13328-rudder-size)

### Inferences
- **Proposed "Marine propeller" generator.** It would be a new "rotor" family next to the gears, parameters:
  - Diameter, pitch (or P/D, with an Octura-style "442" shorthand), blade count 2–4, rotation (LH/RH).
  - Blade area ratio, rake, skew, cup.
  - Section: flat-face or ogival, to reduce supports.
  - Minimum edge and root thickness tied to the nozzle width.
  - Hub diameter and length, with a fillet at the blade root because the hub fails in shear on strikes.
  - Bore: 2, 3, 4, 4.76 or 5 mm, as a plain bore, D-flat, M4 thread or drive-dog slot.
  - Print orientation hint (hub axis vertical).
- **Proposed "jet drive" generator:** impeller with stator vanes, nozzle, steering nozzle, intake grate, plus housing bolts and a bearing seat (MR84 in one design). The M-Jet 30/35 sizes give the reference scale, roughly 35–55 cm hulls for the 30 mm unit.
- **Drivetrain parts, simple to make and on every boat:**
  - Motor-to-shaft coupler: a dogbone or universal type for the 5→4 mm step, and a flex-cable drive dog.
  - Stuffing tube with liner, a grease port and a strut or stinger.
  - Rudder: area from hull length, ≤30% balance ahead of the post, post diameter, and a tiller arm with hole radii matching the servo horn.
  - Water jacket: can diameter (29/36/40/56), length, O-ring grooves, barb fittings.
  - These would sit naturally beside OmiGears' existing hubs and bores.
- **Placement.** Boats need few gears (direct drive is the norm), so propellers, impellers and couplings, not gearboxes, are the generators that make boats buildable.

### Gaps
- I found no measured limits for printed props: maximum rpm or tip speed by material, or creep under load.
- No source gave stuffing-tube bore standards in metric, or the size of RC dogbone couplers.
- No data on rudder torque or tiller-arm sizing; the forums say "no rule".
- M-Jet impeller geometry (blade count, pitch, clearance) was not available.
- No source covered leakage of printed stuffing tubes or the sealing of printed hulls.

---

## Q4. Aircraft: control horns, hinges, servo mounts, firewall motor mounts (X-mount patterns), pushrod guides and clevises, landing gear; what popular printable planes need

### Takeaway
Printed planes split into two camps:
- **Hardware-assisted kits** (Lofted Aero / 3D Lab Gang Ercoupe): bought barbed pin hinges glued into printed sockets, 1.2 mm piano-wire pushrods with Z-bends or EZ connectors, a 3 mm wire nose gear with 3.5 mm collars, small shocks, and self-tapping screws into solid printed pylons.
- **"No additional parts" vase-mode LW-PLA kits** (3DLabPrint): hinges, reinforcement and landing-gear sockets are printed or made from filament.

In both, the solid inserts a generator could make are the control horns, hinge sockets or knuckles, servo pockets, motor-mount crosses for the standard X patterns (16/19 mm, 25 mm, about 40 mm square), pushrod guides and landing-gear blocks. The thin vase-mode skins are not a generator's job.

### Cited Findings
- Lofted Aero Ercoupe (3D Lab Gang guide, hosted by 3DLabPrint). The guide was read directly.
  - Specs: 1500 mm span, 1003.5 mm length, 37.9 dm² wing area, 1500 g print weight, 3000 g flying weight, 79 g/dm² wing loading, NACA 4412 modified airfoil.
  - Power: Turnigy SK3 3542-800kV, 40 A ESC, 4S 5500 mAh, 11×7 propeller.
  - Servos: Hitec HS-85MG ×3 (ailerons and elevator) and HS-65MG ×3 (rudder and nosewheel).
  - Hardware list:
    - 2.5 × 43 "Round Pins" ×14 as hinge pins.
    - K&S 3 mm rod for the nose gear, with 3.5 mm wheel collars.
    - K&S 1.2 mm piano wire for pushrods, with Du-Bro EZ-Connectors optional.
    - M4×14 self-tapping screws for the motor and gear pylon.
    - M6×60 nylon wing bolts and nuts.
    - 68 mm × 15 mm shock absorbers for the landing gear, with M3×40 axle screws, M3×22 strut screws and M2/M2.5 shock-mount screws.
  - [Ercoupe Build Guide](https://3dlabprint.com/wp-content/uploads/2019/03/Ercoupe_Build_Guide_3DLabGang.pdf)
- Ercoupe printing and assembly. Printing:
  - Most parts are sliced with 1 perimeter, no solid top or bottom and no infill.
  - "Solid" parts (landing gear components, hatch latch, wing-nut holders) get 3 perimeters, 3 solid top and bottom layers, and about 40% infill.
  - PLA (eSun PLA+ recommended) at 210–220 °C with no cooling fan, on a 0.4 mm nozzle and at least a 200 × 200 × 150 mm bed.

  Assembly:
  - The hinge pins are glued into mount holes "aligned with the aileron's hingeline", and CA activator is sprayed while the hinge is worked back and forth so the pins stay free.
  - Servos are secured in printed pockets with servo tape, E6000 or low-temperature hot glue.
  - Pushrod wire with Z-bends goes to printed control horns, or EZ-Connectors are used instead.
  - 300 mm servo extensions run through printed tubes in the wing, and a pen spring drives the hatch latch.

  [Ercoupe Build Guide](https://3dlabprint.com/wp-content/uploads/2019/03/Ercoupe_Build_Guide_3DLabGang.pdf)
- 3DLabPrint A-10 Thunderbolt II (user guide rev. 2024/04, read directly):
  - Specs: 1:11 scale, 1560 mm span, 1450 mm length, 38.2 dm² wing area, 91.6 g/dm² wing loading, CG 85 mm from the leading edge.
  - Weights: 1494 g airframe print weight, 3500 g takeoff weight on 6S 5500 mAh.
  - Power and performance: 2 × 70 mm 12-blade EDFs, VNE 130 km/h, stall 28 km/h.
  - Printed in 100% vase mode in PolyLight 1.0 LW-PLA, with some parts in PolyAir and FlexiLight LW.
  - "No additional parts needed – for the airframe you don't have to buy … carbon rods, nuts/bolts, hinges… You just need filament, CA glue and bunch of standard self-tapping screws."
  - A "filament reinforcement system (press in and glue)" is used in stressed parts, and an "LG socket parts system" makes the landing gear more durable and accepts different retracts.
  - [A-10 User Guide 1](https://3dlabprint.com/wp-content/uploads/2024/04/A-10-Thunderbolt-user-guide-1.pdf)
- 3DLabPrint's materials page covers foaming lightweight filaments (LW-PLA foams while printing). The excerpt's line about "weaker inter-layer adhesion" may describe a different foaming filament, so it is ambiguous. (search excerpt) — [3DLabPrint materials](https://3dlabprint.com/?p=1415291)
- Eclipson Model Y (search excerpt): 1000 mm span, high wing, steerable nose gear, flaperons. — [air-rc listing (now redirects to skyraccoon.com)](https://www.air-rc.com/aircraft/Eclipson-Airplanes_Model-Y_modelY)
- Hinge practice in printed planes (search excerpts):
  - An LW-PLA glider requires TPU-printed hinges, and the LW-PLA profile must not be applied to them. — [MakerWorld 3187790](https://makerworld.com/models/3187790)
  - Pin hinges use 0.6 mm wire as the hinge joint ("about the smallest" with a 0.4 mm nozzle). Another printed pin hinge fits snugly into a 3 mm hole. — [stlfinder: RC aircraft pin hinge](https://stlfinder.com/model/rc-aircraft-pin-hinge-iYuqEcIr/2234950); [stlfinder: Hinge for R/C plane](https://stlfinder.com/model/hinge-for-r-c-plane-UzPohHxd/2132115)
  - A printed jig drills hinge holes for 4.5–5 mm dowels, with brass bushings. — [MakerWorld 2014658](https://makerworld.com/en/models/2014658)
  - A "no-slop" hinge horn uses a cut piece of music wire (about 5 mm), reamed holes and light lubricant. — [stlfinder: No-Slop linkage hardware](https://stlfinder.com/model/no-slop-linkage-hardware-for-th-crack-lite-series-airplanes-rin4H2Gk/5938920)
- Printed control horns are glued with medium CA, and their holes are sized for a 1.2 mm control rod. (search excerpt) — [MyMiniFactory control horns 75 mm](https://www.myminifactory.com/object/3d-print-102109)
- Linkage geometry (forums and magazine, search excerpts):
  - The servo arm should sit at 90° to the pushrod at neutral, and the servo centreline at 90° to the hinge line.
  - The horn-to-arm ratio trades throw against torque. With a 3:1 horn-to-arm ratio, 45° at the servo gives 15° at the surface.
  - The longest practical servo arm reduces slop: one report measured more than 2° of free play with the shortest arm and less than 0.01° with the longest.
  - Shortening the surface horn raises hinge stress.
  - Sources: [Model Aviation "Project Extra – controlling systems"](https://library.modelaviation.com/article/project-extra-volume-iv-controlling-systems); [HobbyKing servos and horns](https://hobbyking.com/blog/servos-control-horns); [RCU long servo arms vs short horns](https://www.rcuniverse.com/forum/8148600-post6.html); [RCU pushrod geometry](https://www.rcuniverse.com/forum/beginners-85/10810818-pushrod-geometry.html)
- Motor mount bolt patterns (search excerpts):
  - The E-flite Park 400 X-mount's inner, motor-side holes are spaced 16 mm and 19 mm, shared with the Park 370. — [Horizon Park 400](https://horizonhobby.com/product/park-400-brushless-outrunner-motor-740kv-3.5mm-bullet/EFLM1300.html)
  - The E-flite X-Mount for Power 10/15/25 and Cyclon 20/30 lists a "25mm hole offset to attach to motor" and a 41 mm offset to the firewall. — [E-flite X-mount listing](https://www.adrenalinercracing.com/products/e-flite-x-mount-w-hardware-power-10-15-25-cyclon-20-30)
  - The Power 60 X-mount uses a 39.6 × 39.6 mm square. — [Horizon Power 60](https://horizonhobby.com/product/power-60-brushless-outrunner-motor-470kv-4mm-bullet/EFLM4060B.html)

### Inferences
- **Proposed "RC aircraft linkage kit" generators**, which fit beside OmiGears' servo-assets plugin:
  - **Control horn:** hole radii list (row of holes), height above the hinge line, hole diameter for 1.2/1.5/2 mm wire or an M2 clevis pin, base type (slot-in tab with glue grooves, flanged plate with screw holes, or a through-bolt pair), thickness, and a "no-slop" option (reamed hole plus a wire pin).
  - **Hinge set:** pinned knuckle hinge with a filament or wire pin (0.6–3 mm), sockets for commercial barbed hinge points (2.5 × 43 mm on the Ercoupe), a slot for a TPU strip hinge, and a living-hinge option. Also hinge count and spacing along a hinge line, and gap or bevel for throw.
  - **Motor mount / firewall cross:** patterns 16/19 mm, 25 mm and about 39.6 mm square, plus a centre hole for the shaft or bearing boss. Also the firewall bolt pattern and offset (41 mm on the E-flite mount), down-thrust and right-thrust angles as parameters, and self-tap pilot holes (the Ercoupe uses M4×14 self-tappers).
  - **Servo pocket or tray:** from the existing servo-assets dimensions (HS-85MG/HS-65MG micro class on the Ercoupe), with a pushrod exit slot and a lead tube.
  - **Pushrod guide, Z-bend keeper and EZ-connector boss.**
  - **Landing gear:** wire clamp block for a 3 mm rod, wheel hub for a 3 mm axle with 3.5 mm collars, mount ears for 68 × 15 mm shocks, and an optional printed tire.
- **Solid inserts, not skins.** Printed airframes are 1-perimeter or vase-mode shells, so these parts must be solid inserts with glue faces (3 perimeters and about 40% infill on the Ercoupe's solid parts), not features cut into thin skins.
- **Throw calculator.** Surface deflection ≈ asin((r_arm / r_horn) · sin θ_servo) for a parallel linkage. Linear for small angles: δ_surface ≈ δ_servo × r_arm / r_horn. The generator can report it from the chosen hole radii.

### Gaps
- I could not retrieve Eclipson's build manual: its hinge method, spar diameters and motor-mount pattern are unconfirmed.
- A search excerpt said some printed-plane builds pin hinged parts with carbon rod or tube (3 mm dowels) or 2.0–2.5 mm shaft pieces. I could not tell which build guide it came from, so it is unverified.
- The A-10 guide pages I read did not show how 3DLabPrint forms hinges and horns (only "no hinges to buy").
- I did not research printed aircraft propellers or their safety.
- Landing-gear wire diameters for other sizes, and standard clevis dimensions (M2, 2-56), were not sourced.
- Down-thrust and right-thrust typical values were not sourced.

---

## Q5. Generic mechanisms (linkages, cams, lead screws, winches, couplings, clutches and freewheels, tensioners, print-in-place hinges, snap fits, cable chains): rules, dimensions, usefulness

### Takeaway
The generic mechanisms that recur in the vehicle and robot builds above are:
- shaft couplings and hubs;
- tensioners;
- rod-end, turnbuckle and four-bar linkages (rover differentials, steering, control surfaces);
- hinges and snap fits for bodies and hatches;
- worm winches;
- lead screws for robot actuators;
- cable chains for arms.

Cams are less common in vehicles. Each has a compact rule set: Grashof's condition, a pressure-angle limit of ≤30° or ≤45° for cams, Tr8 nut standards, about 0.2–0.5 mm print-in-place clearance, and snap-fit strain limits that depend on material and orientation.

### Cited Findings
- **Four-bar and slider-crank linkages:**
  - Grashof condition: S + L ≤ P + Q means the shortest link can rotate fully relative to a neighbour.
  - Classification: crank-rocker, double-crank and double-rocker (Grashof), and rocker types (non-Grashof).
  - The slider-crank is the RRRP four-bar. An offset slider gives quick return, with time ratio Q = (180° + β)/(180° − β).
  - [Wikipedia: Four-bar linkage](https://en.wikipedia.org/wiki/Four-bar_linkage)
- **Cams** (search excerpts):
  - Keep the maximum pressure angle at or below 30° for translating followers and 45° for swinging followers. — [Mechanical Design Handbook: cam design](https://mechanical-design-handbook.blogspot.com/2007/12/cam-design.html)
  - A speed-based version allows ≤45° below 30 rpm and ≤30° above. The maximum occurs at half the rise or return for inline roller followers. The designer picks α_max and solves for the base-circle radius: a larger angle gives a smaller cam but more side thrust. — [METU course notes](https://blog.metu.edu.tr/eresmech/?p=2312)
- **Lead screws:**
  - Tr8×8 (search excerpt): 2 mm pitch, 8 mm lead, 4 starts, brass flange nut with M3 mounting screws. — [Handsontec T8 nut datasheet](https://handsontec.com/dataspecs/linear%20motion/T8-Copper-Nut.pdf)
  - NopSCADlib leadnut table. The fields are unlabelled in the file, so the meanings below are inferred from position and values.
    - LSN8x2: bore 8, body Ø10.2, length 15, flange Ø22 × 3.5, 4 × Ø3.5 holes on a 16 mm circle, M3 screws, lead 2.
    - LSN8x8 ("RobotDigg"): body Ø12.75, length 19, flange Ø25.4 × 4.1, 3 × Ø3.5 holes on a 19.05 mm circle, lead 8.
    - SFU1610: flange Ø48 with a 40 mm flat.
    - [NopSCADlib leadnuts.scad](https://github.com/nophead/NopSCADlib/blob/master/vitamins/leadnuts.scad)
  - BOSL2 `trapezoidal_threaded_rod()` and `..._nut()` take d, l, pitch, thread_angle (default 30), thread_depth (default pitch/2), flank_angle, starts, teardrop and $slop. A 90° thread gives 45° flanks that print well. There are also ACME (29°), square, buttress and ball-screw rods, and blunt-start threads by default. — [BOSL2 threading.scad](https://github.com/BelfrySCAD/BOSL2/wiki/threading.scad)
- **Couplings:**
  - NopSCADlib has only two couplings: SC_5x8_rigid (L 25, OD 12.5, bores 5/8) and SC_6x8_flex (L 25, OD 19, bores 6/8). — [NopSCADlib shaft_couplings.scad](https://github.com/nophead/NopSCADlib/blob/master/vitamins/shaft_couplings.scad)
  - Oldham couplings handle parallel offset with a floating centre disk (two sliders at 90°). A printable Oldham model using 608ZZ bearings is "just a model not a functional part". A UW capstone proposed an Oldham with a flexible intermediate element. Material-flexible couplings work by flexing their elements. (search excerpts) — [MyMiniFactory Oldham](https://www.myminifactory.com/object/3d-print-108687); [UW capstone poster](https://www.engr.washington.edu/industry/capstone-projects/images/annotated-Oldham_Expo_Poster-62d096cfd38be.pdf); [Renold flexible couplings guide](https://www.globalspec.com/renbrandt/ref/FlexibleCouplingsforPowerTransmissionDesigns.pdf)
- **Print-in-place clearances.** Sources disagree on whether figures are per side or total:
  - 0.3–0.5 mm for clearance fits, including print-in-place hinges. — [Snapmaker tolerances](https://www.snapmaker.com/blog/3d-printing-tolerances)
  - 0.2–0.3 mm pin-to-barrel on calibrated printers, and lower the flow 2–5% if joints fuse. — [Snapmaker hinges](https://www.snapmaker.com/blog/3d-printed-hinges/)
  - About 0.3 mm per side (0.6 mm on diameter), with a coupon test at 0.2/0.3/0.4/0.5 mm. — [hinge coupon lesson](https://hex-3d-gon.pages.dev/lessons/tolerance-005)
  - PLA standard 0.25 mm, and keep supports out of the gaps. — [Sovol print-in-place guide](https://www.sovol3d.com/blogs/news/print-in-place-3d-printing-how-to-design-hinges-joints-and-moving-parts-that-actually-work)
  - There is no universal value. — [JLC3DP](https://jlc3dp.com/blog/print-in-place-hinge)
  - Print-in-place needs larger clearances than assembled parts. — [UF makerspace](https://makerspace.uflib.ufl.edu/services/3dprocess/recommended-software-for-3d-printing/designing-for-3d-printing-tolerances-on-the-mk4-and-xl/)
- **BOSL2 hinge defaults:**
  - `knuckle_hinge` defaults: knuckle_diam 4, pin_diam 1.75 (a printer-filament pin), gap 0.2, arm_angle 45°. Offset must be at least the knuckle radius.
  - The print-in-place option uses 45° interlocking cones with a base diameter of knuckle_diam − 1.
  - `living_hinge_mask` leaves 2 × layer height of material, with a default gap equal to the layer height.
  - [BOSL2 hinges.scad](https://github.com/BelfrySCAD/BOSL2/wiki/hinges.scad)
- **Snap fits:**
  - Allowable strain for PLA 4–8% (ABS 7%). Strain ≈ 1.5·t·y/(L²·Q). — [Fictiv](https://www.fictiv.com/articles/how-to-design-snap-fit-components)
  - Elongation at break: PLA 8%, ABS 10%, PETG 24%, nylon 100%. For PETG, use 10–15% of that figure to avoid permanent set. — [Hackaday "Oh Snap"](https://hackaday.com/2022/11/11/oh-snap-3d-printing-snapping-parts-without-breakage)
  - Cantilevers printed along Z lose about 50% elongation and 20–30% tensile strength, so halve the allowable strain. — [Core77/Fictiv](https://www.core77.com/posts/65318/how-to-design-snap-fit-components)
- **Cable chain** (NopSCADlib `drag_chain`):
  - Parameters: inner size (link length, width, height), travel, wall 1.6, bottom wall 1.5, top wall 1.5, clearance 0.1, supports on or off, M2 end screws.
  - Bend radius = link length / (2·sin 22.5°), so 45° per link.
  - Link count = ceil(travel / link length) + 4.
  - Supportless printing uses conical pins.
  - [NopSCADlib drag_chain.scad](https://github.com/nophead/NopSCADlib/blob/master/printed/drag_chain.scad)
- **Winches** (search excerpts):
  - A worm stage is self-locking when the lead angle is below about 5°. A 98:1 printed hoist uses a 40-tooth worm wheel, and its PLA first-stage helical pinion was the weak link. — [CGTrader worm hoist](https://www.cgtrader.com/3d-print-models/hobby-diy/mechanical-parts/3d-printed-high-torque-gearbox-worm-gearbox-electric-hoist)
  - An N20 12 V 200 rpm motor was "too weak for a 2.5kg crawler". — [stlfinder RGT EX861 winch](https://www.stlfinder.com/model/rgt-ex861-diy-winch-wyru3Aw7/2464818)
  - An in-line printed winch reaches more than 4 kgf in PETG, though a resin worm runs smoother. — [Printables Lil Winch V2](https://www.printables.com/model/718442-lil-winch-v2)
- **Shifting and tensioning in a real vehicle:**
  - The v2 tank shifts a two-speed gearbox with a 25 kg servo while running.
  - It tensions the track statically (bolt plus distance nut) and dynamically (roadwheel arm linked to the idler).
  - [HowToMechatronics v2](https://howtomechatronics.com/projects/making-a-beast-of-a-3d-printed-rc-tank-with-dual-speed-gearbox/)

### Inferences
- **Usefulness ranking for vehicles and robots:**
  1. Shaft couplings and hubs: in every drivetrain, and boats need the 5→4 mm step.
  2. Linkages with rod ends and turnbuckles: rover differentials, steering, control surfaces.
  3. Tensioners and idlers: tracks, belts.
  4. Hinges and snap fits: hatches, bodies, print-in-place.
  5. Worm winch: crawlers, robots; reuses the OmiGears worm and worm wheel with a self-locking check.
  6. Lead screw and nut: actuators, robot Z axes.
  7. Cable chain: robot arms.
  8. Cams: walkers, toys, indexing; less common in vehicles.

  Dog clutches and freewheels matter mainly for multi-speed gearboxes and winches (free-spool). The existing OmiGears ratchet already covers the freewheel case.
- **Parameter sets:**
  - **Coupling:** bore1/bore2 (with D-flat, keyway, set screw M3 or clamp slit), OD, length, type (rigid clamp, jaw with TPU spider, Oldham with floating disk and slot clearance, beam/helical slot pitch, dogbone/universal pin size), allowable offset and angle, and a hub-to-component joint.
  - **Four-bar / slider-crank:** link lengths (with a Grashof classifier and a warning), ground pivot positions, offset (quick-return Q), pin type (filament, M3, bearing), print-in-place clearance, and range of motion with the transmission angle plotted.
  - **Cam:** motion law (harmonic, cycloidal, polynomial), rise and dwell table, follower type (flat, knife, roller radius, translating or swinging), α_max (30° or 45°) giving the base circle, and a cam-to-follower joint.
  - **Lead screw:** profile (Tr metric, ACME or a print-friendly 90° form), d, pitch, starts (Tr8×2 or Tr8×8 presets), length, and nut style (Tr8 flange: Ø22 flange, 16 mm PCD, 4 × Ø3.5 holes; or a printed anti-backlash split nut), with $slop-style clearance.
  - **Winch drum:** drum Ø, flange Ø, width, line Ø (gives capacity per layer), anchor hole, free-spool dog, and a driven worm wheel from OmiGears.
  - **Cable chain:** NopSCADlib's parameter set is a ready template.
- **Clearance defaults.** Print-in-place parts should default to about 0.3 mm per side (0.25 mm for PLA, per Sovol), exposed as a user setting with a coupon.

### Gaps
- I did not retrieve standard jaw/spider coupling sizes (the L-series) or beam-coupling slot geometry.
- Dog-clutch tooth geometry (tooth angle, engagement depth, backlash) for printed parts was not found.
- I found no printed sprag or roller freewheel test data.
- No common transmission-angle guideline was verified for four-bars (the Wikipedia page does not cover it).
- No winch drum-to-line diameter ratio or fleet-angle rule for hobby winches was sourced.
- No belt-tensioner design standards for printed parts beyond the tank examples.

---

## Q6. Existing parametric libraries and generators (OpenSCAD BOSL2, MCAD, NopSCADlib, Fusion 360 add-ins, Onshape FeatureScripts): what they cover, the parameters they expose, where users say they fall short

### Takeaway
The OpenSCAD libraries cover threads and lead screws, hinges and snaps (BOSL2), belts, pulleys, couplings, leadnut vitamins and printed drag chains (NopSCADlib), and old gears and servo outlines (MCAD). Onshape and Fusion have gear, belt, pulley, chain and cam add-ons that users report break with updates or fail at extreme values. None of the libraries checked generates printable track links with matched sprockets, marine propellers or impellers, rocker-bogie linkages, RC-aircraft horns, hinge sets or motor mounts, or motor water jackets. Those are the open niches for OmiGears.

### Cited Findings
- **BOSL2 `hinges.scad`:**
  - `knuckle_hinge(length, segs, offset, inner, arm_height, arm_angle=45, fill, clear_top, seg_ratio=1, gap=0.2, round_top, round_bot, knuckle_diam=4, pin_diam=1.75 | "M3", pin_fn, teardrop, screw_head, screw_tolerance, tap_depth, in_place, clip, clearance, knuckle_clearance)`.
  - A screw-spec pin makes clearance holes plus a self-tap hole in the last segment. Inner and outer halves must share the same segment count.
  - Also `living_hinge_mask`, `apply_folding_hinges_and_snaps`, `snap_lock` and `snap_socket` (snaplen 5, snapdiam 5, layerheight 0.2).
  - [BOSL2 hinges.scad](https://github.com/BelfrySCAD/BOSL2/wiki/hinges.scad)
- **BOSL2 `threading.scad`:** threaded_rod and threaded_nut, trapezoidal, ACME, NPT, BSPP, buttress, square, ball_screw, garden hose, generic and thread_helix. Common parameters are starts, left_handed, bevel, blunt_start, teardrop and $slop. — [BOSL2 threading.scad](https://github.com/BelfrySCAD/BOSL2/wiki/threading.scad)
- **NopSCADlib:**
  - Vitamins include Leadnuts, Shaft_couplings, Pulleys, Belts, Springs, Rod_ends, Servo_motors, Gear_motors, Geared_steppers, Ball_bearings, Bearing_blocks, Pillow_blocks, Linear_bearings (LM3UU–LM16LUU), Inserts and Circlips.
  - Printed parts include Drag_chain, Door_hinge, Flat_hinge, Printed_pulleys, Press_fit and Knob.
  - Belt profiles: GT2x6/9/12, GT3x6/9/12, T2p5x6, T5x6, T5x10.
  - "Gears" is a utility. Sprockets and wheels were not in the content read.
  - [NopSCADlib readme](https://github.com/nophead/NopSCADlib)
- **NopSCADlib depth is shallow in places:** only 2 coupling types and 3 leadnut types are defined. — [shaft_couplings.scad](https://github.com/nophead/NopSCADlib/blob/master/vitamins/shaft_couplings.scad); [leadnuts.scad](https://github.com/nophead/NopSCADlib/blob/master/vitamins/leadnuts.scad)
- **MCAD:**
  - Contents: involute_gears.scad (gear, bevel_gear, bevel_gear_pair), an "old version" gears.scad, motors.scad (stepper mount), nuts_and_bolts, bearing, screw (augers), servos (outlines), stepper (NEMA), linear_bearing, lego_compatibility and trochoids.
  - The README says the library "is currently unfinished and you can expect some API changes", tools are "alpha and beta quality", and maintainers "aren't very responsive". Testing is minimal. LGPL 2.1.
  - [MCAD GitHub](https://github.com/openscad/MCAD)
- **Onshape:**
  - Built-in sample features include Spur Gear (with bore and keyway) and a Belt feature around any number of pulleys. — [Onshape belt routing tech tip](https://www.onshape.com/en/resource-center/tech-tips/how-custom-features-make-belt-routing-easy)
  - Community FeatureScripts include a timing-belt pulley (GT2-2M and GT2-3M). — [Onshape forum: Timing Belt Pulley](https://forum.onshape.com/discussion/18844/timing-belt-pulley-new-featurescript)
  - A roller-chain generator handles arbitrary sprockets and tensioners, with sprocket diameters computed from pitch and tooth count. A flat-cam feature works from a 2D sketch with a law of motion. (search excerpts) — [Onshape forum chain post](https://forum.onshape.com/discussion/comment/74011); [custom feature list (Google Doc)](https://docs.google.com/document/d/1B7uMF1vOM0ENSeka1yGR_ilth8njTZ1AWoT-3bascNc/export?format=pdf)
  - FRC team 401's standard FeatureScript set: Design Constants (belt, gear and bolt distances), Robot Belt, Belt and Chain Gen (double-sided belts), Shaft, Spacer, Gusset, Motor Mounting (FRC motors), Threads for 3D-printed parts, 3D Printing mass, Part Lighten and CheeseIt. The page notes a FeatureScript "might be broken" and need its version updated. — [Team 401 FeatureScripts](http://team401.org/Docs/design/featurescripts)
- **Fusion:**
  - The Spur Gear add-in exposes module, pressure angle and root fillet radius, and warns that too large a fillet can trigger an error and undercut. — [Autodesk blog: create and insert gears](https://www.autodesk.com/products/fusion-360/blog/create-insert-gears-autodesk-fusion/)
  - User reports (search excerpts):
    - GF Gear Generator failed on a 267-tooth internal gear. FM Gears handled it, but a later Fusion update broke FM Gears. — [Autodesk forum: gear design](https://forums.autodesk.com/t5/fusion-api-and-scripts/gear-design/m-p/11679209)
    - A thread is titled "gear generator is not able to generate gears with more than 250 teeth". — [Autodesk forum](https://forums.autodesk.com/t5/fusion-support-forum/gear-generator-is-not-able-to-generate-gears-with-more-than-250/m-p/13192288)
    - A helical gear generator crashed Fusion. — [Autodesk forum](https://forums.autodesk.com/t5/fusion-design-validate-document/helical-gear-genrator-crashes-fusion/m-p/7707120)
    - A community sprocket script warns that "not all combinations of values work". — [kylediaz/Sprocket](https://github.com/kylediaz/Sprocket)
    - A GT timing-pulley add-in notes that the February 2026 Fusion upgrade requires choosing the component type, and that the timeline group may not appear when inserting several pulleys. — [Autodesk Marketplace: Generate GT Timing Pulley](https://marketplace.autodesk.com/apps/4f216882-21d4-451c-b2e0-d63bad6c5538)

### Inferences
- **Covered elsewhere:** threads and lead screws, knuckle and living hinges, snap locks, drag chains, belt and pulley routing, and chain routing on Onshape.
- **Not covered by any library checked:** printable track-link and sprocket systems with suspension parts, marine propellers and jet impellers, rocker-bogie linkages and differentials, RC-aircraft horn, hinge and motor-mount kits, water jackets, and boat couplings, stuffing tubes and rudders. OmiGears could own these.
- **User pain points:** generators that break after host-app updates, fail at extreme tooth counts or bad value combinations, crash, or lack platform support. A native generator that validates its inputs, warning on Grashof failure, undercut or impossible clearances, has a clear advantage.
- **Suggested priority for new OmiGears generators** (ordered by vehicle reach × lack of existing coverage × reuse of existing OmiGears code):
  1. Track system: link, sprocket, idler, road wheel, suspension arm, tensioner (reuses sprocket math).
  2. Couplings and hubs: rigid clamp, jaw with TPU spider, Oldham, beam, dogbone, flex-cable drive dog, D-flat and set-screw bores.
  3. Marine propeller and jet impeller with stator and nozzle.
  4. RC aircraft kit: control horn, hinge set, X-mount and firewall, servo pocket (servo-assets), pushrod guide, landing-gear blocks and wheel hubs.
  5. Rocker-bogie with a bar or bevel differential (reuses the bevel generator).
  6. Linkages: four-bar, slider-crank, rod ends, turnbuckles.
  7. Worm winch drum (reuses worm and worm wheel).
  8. Lead screw and nut (Tr8×2 and Tr8×8 presets).
  9. Cam and follower.
  10. Cable chain.
  11. Water jacket, stuffing tube and rudder/tiller (simple boat accessories).

### Gaps
- I did not fetch the BOSL2 gears page, or BOSL2 joiners and linear-bearing modules, to list their parameters.
- GF Gear Generator's full feature list (sprockets? pulleys?) is unknown.
- The parameters of the Onshape community chain and cam features were not verified.
- No survey or forum thread compared these libraries directly for vehicle builds, so the "where they fall short" points are individual bug reports, not systematic findings.
