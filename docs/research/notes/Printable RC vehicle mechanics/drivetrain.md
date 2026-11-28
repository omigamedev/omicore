# Drivetrain mechanics for printable RC vehicles: differentials, universal joints, CV/dogbone drives, shafts, axles and hubs, transmissions, bearings

Notation used below: ω = angular speed, T = torque, β = joint bend angle, m = module (mm), z = tooth count, DP = diametral pitch (teeth per inch of pitch diameter), "printed" = FDM unless stated. Bracketed sources are where each fact came from. Values that come from forum posts, retailer listings or search excerpts (page not fetchable) are marked as such. Everything under "Inferences" is my own derivation or design proposal, not a sourced fact.

## 1. Differentials: anatomy, tooth counts, spider count, where the input gear sits, spools and limited-slip types, formulas, printed adaptations

### Takeaway
An open bevel differential is a carrier (case) holding a cross shaft with 2 to 4 small bevel "spider" (planet) gears that mesh with two larger "side" (sun) gears on the outputs. The carrier turns at the mean of the two output speeds and, ignoring friction, splits torque equally. Limited-slip types add a bounded torque difference, and a spool locks both sides. RC cars use 4-spider gear diffs (often oil-filled) or ball diffs. The input gear is either a bevel ring gear on one side of the case (axle diffs, Tamiya TT-02) or a spur gear driven by an idler or pinion (2WD gearboxes, center diffs). Printed diffs fail through tooth stripping and heat, and no test data exists for a minimum printable module.

### Cited Findings

#### Anatomy and kinematics (real vehicles)
- A differential is "a gear train with three drive shafts" in which "the rotational speed of one shaft is the average of the speeds of the others." The ring-and-pinion type's parts are the output shafts (axles), drive gear, output gears, planetary gears, carrier, input gear and input shaft (driveshaft) — [Wikipedia: Differential](https://en.wikipedia.org/wiki/Differential_(mechanical_device))
- The ring-and-pinion stage turns the drive axis by 90° and gives a reduction, because "many differentials in motor vehicles provide a gearing reduction by having fewer teeth on the pinion than the ring gear." Driving straight with equal resistance, the planet gear "doesn't rotate on its axis." In a turn it rotates, so one sun gear slows and the other speeds up — [Wikipedia: Differential](https://en.wikipedia.org/wiki/Differential_(mechanical_device))
- Symmetric speed relation: ωc = (ω1 + ω2)/2, with ωc the carrier speed and ω1, ω2 the outputs — [Firgelli: Ball differential](https://www.firgelliauto.com/blogs/mechanisms/ball-differential)
- Spur-gear differential (example: Oldsmobile Toronado): "equal-sized spur gears at each end," with input "via the rotating carrier." The pinion pairs "rotate in opposite directions" and mesh only along part of their length. The speed relationship is the same as other open differentials — [Wikipedia: Differential](https://en.wikipedia.org/wiki/Differential_(mechanical_device))
- Epicyclic differentials are used "to send certain proportions of torque to the front axle and the rear axle" in AWD. The page marks this "citation needed" — [Wikipedia: Differential](https://en.wikipedia.org/wiki/Differential_(mechanical_device))
- An open differential "can send most of the power to the wheel with the lesser traction." A locking differential locks both wheels on an axle together and is mostly used off-road — [Wikipedia: Differential](https://en.wikipedia.org/wiki/Differential_(mechanical_device))

#### Torque split, spools and limited-slip types
- LSD torque split: slower output Trq1 = ½·Trq_in + ½·Trq_d, faster output Trq2 = ½·Trq_in − ½·Trq_d, and Trq1 + Trq2 = Trq_in. Trq_d comes from the slip-limiting mechanism: it depends on input torque in geared LSDs and on speed difference in viscous LSDs. Turning without slip, the inside wheel gets more torque, which can cause understeer — [Wikipedia: Limited-slip differential](https://en.wikipedia.org/wiki/Limited-slip_differential)
- Clutch-pack ramp LSDs: symmetric ramps give a 2-way unit (same limit forward and reverse), saw-tooth ramps with one vertical face give 1-way (open on overrun), and asymmetric ramps give 1.5-way. Vertical ramp faces are 80–85° in practice to avoid chipping. Fixed-value units keep Trq_d constant with spring-loaded clutches — [Wikipedia: LSD](https://en.wikipedia.org/wiki/Limited-slip_differential)
- Viscous LSD: silicone fluid and interleaved perforated discs. Heat can make it "hump" and gently lock. After about 60,000 miles (97,000 km) it usually acts largely open — [Wikipedia: LSD](https://en.wikipedia.org/wiki/Limited-slip_differential)
- Geared, torque-sensing LSDs: Torsen T-1 (Gleasman design, crossed-axis helical/worm gears), T-2 (parallel gear arrangement, compatible with C-clip axles), T-2R (adds a clutch pack for preload) and T-3 (dual differential for AWD). Also the Quaife ATB, and Eaton Truetrac, which is similar to the T-2 with "slightly less torque bias" — [Wikipedia: LSD](https://en.wikipedia.org/wiki/Limited-slip_differential); [Wikipedia: Torsen](https://en.wikipedia.org/wiki/Torsen)
- Torque bias ratio (TBR) is the ratio of high-traction to low-traction torque the differential can sustain while remaining locked — [Torsen: How it works](https://torsen.com/how-it-works/)
- With a 3:1 bias, one side can take ¾ of the applied torque and the other ¼ — [Wikipedia: Torsen](https://en.wikipedia.org/wiki/Torsen)
- A 4:1 unit can deliver four times as much torque to the better-traction wheel, and about 2.5 times more total torque to the axle than an open differential — [Traction Control article (PDF)](https://h-body.org/dave/'77%20Hatchback/Vega/Rear%20End/Traction_Control_Article.pdf)

#### Spider count, tooth counts and pressure angle
- Gear Technology's reference forged bevel differential has a normal pressure angle of 22.5°, a face width of 22 mm and four pinions. The article's crown-gear comparison uses an 11-tooth pinion and a 16-tooth gear at 20° — [Gear Technology: crown gears vs bevel gears](https://www.geartechnology.com/design-and-load-capacity-of-crown-gears-in-comparison-to-bevel-gears)
- Patent US 9,140,352 describes a differential whose straight bevel pinions have 10 teeth and whose side gears have 14 — [USPTO 9140352](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9140352)
- The pressure angle of standard bevel gear designs is limited to 20°, so 22.5° differential gears are special designs — [SDP/SI: Elements of metric gear technology](https://www.sdp-si.com/resources/elements-of-metric-gear-technology/page4.php)
- With low tooth numbers, the side gear is modified to avoid undercut in differential bevels — [USPTO 4754661](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/4754661)
- Two pinions versus four: forum posters argue four-pinion carriers are stronger because each pinion carries less load — [Ford-Trucks forum](https://www.ford-trucks.com/forums/1409888-dana-60-differences-2.html); [IH8MUD forum](https://forum.ih8mud.com/threads/front-differential-2-pinion-vs-4-pinion-unit.108809/). Yukon markets a "rugged 4-pinion design" Dana 60 carrier with 4320 chromoly spider gears — [AmericanTrucks/Yukon listing](https://www.americantrucks.com/yukon-gear-ram1500-differential-carrier-ydgd60-3-35.html). These are anecdote and marketing, not test data.
- A clunk that happens only while turning indicates broken or damaged spider gears — [Randy's Worldwide FAQ](https://www.randysworldwide.com/faq)

#### Where the input gear sits (real and RC)
- Axle diff: a bevel ring gear on the carrier, driven by a pinion at 90°, as described above — [Wikipedia: Differential](https://en.wikipedia.org/wiki/Differential_(mechanical_device))
- Tamiya TT-01/TT-02 (shaft-driven 4WD) follow the same pattern. Per forum posts, the ring gear is "the large plastic gear that is on the outside & part of the differential assembly," the bevel pinion attaches to the propeller joint, and the spur gear sits on the rear propeller joint. The internal ratio is 2.6 on both TT-01 and TT-02. Final drive = spur/pinion × 2.6, so 68T/31T gives 5.7. The stock spur is 70T — [RCTech TT-02 thread (forum)](https://www.rctech.net/forum/electric-road/700357-tamiya-tt02-thread-139-printthread.html)
- 2WD buggy gearbox (Team Associated B6.1 family): an idler drives the diff, either a 39T idler (laydown) or a 26T idler (layback, standup 3-gear and standup 4-gear). V2 slipper pads are used in all layouts, and the 48P spur gears fit all of them — [AE 6.1 gearbox configurations (PDF)](https://img2.associatedelectrics.com/pdf/cars_and_trucks/RC10B6.1D/6.1-gearbox-configurations-04-2019.pdf). The B6.1 manual's gear chart is labelled "internal gear ratio 2.60:1" — [AE B6.1 manual (PDF), via search excerpt](https://img2.associatedelectrics.com/pdf/cars_and_trucks/RC10B6.1/Factory_Lite/manual-RC10B6.1FL-90022.pdf)
- Crawler axle diffs: each TRX-4 axle has an 11-tooth pinion and a 34-tooth ring gear, for 3.09:1. Different axle gearing gives 11%, 13% or 27% front overdrive — [Traxxas: TRX-4 overdrive explained](https://traxxas.com/news/trx4-overdrive-explained). Straight-axle ring-and-pinion ratios are "usually around 3:1." The TRX-4 has "remote-locking differentials" — [Traxxas: TRX-4 trail tech](https://traxxas.com/news/trx4-bronco-trail-tech)

#### RC differentials
- Traxxas diff gear sets contain output gears (2), spider gears (4) and spider gear shafts (2) — [Wheelspin Models listing](https://wheelspinmodels.co.uk/i/traxxas-gear-set-differential-output-gears-2-293976/); [OzRC: Traxxas 6783 spider gear set](https://ozrc.com.au/products/traxxas-6783-spider-gear-set). An X-Maxx 8S diff set listing also includes two 16×23.5×0.5 mm PTFE washers (thrust washers behind the output gears) — [RC Street Shop listing (attribution from search excerpt)](https://rcstreetshop.com/drivetrain/7270-traxxas-differential-gear-set.html)
- Silicone oil viscosity in gear diffs is the tuning variable. EuroRC's base setup for 1/8 bashing trucks is 10,000 cSt front, 7,000 cSt center and 5,000 cSt rear. For 1/10 4x4 buggies it is 5,000 / 5,000 / 3,000 cSt. Thicker oils suit high-traction surfaces — [EuroRC: differential oil recommendations](https://eurorc.com/page/149/differential-oil-recommendations)
- A ball differential uses small balls rolling between two plates instead of bevel gears — [Wikipedia: Ball differential](https://en.wikipedia.org/wiki/Ball_differential)
- Ball diff slip capacity: T_slip = 2·μ·F_clamp·r_track, where F is the total axial preload, μ the effective traction coefficient and r the ball-track radius. Worked example: F = 50 N, μ = 0.05, r = 10.5 mm and 12 balls give 52.5 N·mm. Capacity is linear in preload. Ball count cancels in this simple model but still sets contact stress. A ball diff "shouldn't be relied on as a slipper clutch" — [Firgelli: Ball differential](https://www.firgelliauto.com/blogs/mechanisms/ball-differential)
- In an RC ball diff, a spring and a small thrust bearing on the through-screw set the preload. Too loose slips; too tight damages the plates and balls — [RC Scrapyard: differentials (attribution from search excerpt)](https://rcscrapyard.net/differentials.htm)

#### Printed differentials (hobby evidence)
- One builder's printed differential gears shredded in PLA and in PETG, and switching to nylon did not fix it. Heat also softened printed gears until they stripped — [Hackster: "A fully 3D printed RC car, here's what really happened" (page blocked; claims from search excerpt)](https://www.hackster.io/eugene-tkachenko/a-fully-3d-printed-rc-car-here-s-what-really-happened-5ec448)
- An RC10 "Big Bear" ran bevel gears printed in plain nylon on a Bambu X1C "for quite a while without a single issue" (anecdote) — [RC10Talk](https://rc10talk.com/viewtopic.php?p=554900)
- A printed-gear service-life bench test found PETG the best of the materials tested; commenters questioned the setup — [Hackaday](https://hackaday.com/2025/07/17/this-service-life-study-really-grinds-our-gears)
- One printable RC differential uses a module-1 main gear. This was the only module figure found for printed RC diffs — [MakerWorld: Rectangular differential](https://makerworld.com/es/models/1564777-rectangular-differential)
- Tarmo5 (Engineering Nonsense) community parts: a printed "Torsen Type 2" diff chosen for off-road traction [3dgo mirror of Printables 1468311](https://3dgo.app/models/printables/1468311); a "MODS" remix that reinforces frequently breaking parts, including a main gear hub redesign [Printables 424220](https://printables.com/model/424220-tarmo5-mods-reinforce-all-the-frequently-breaking-/files); and hop-up parts addressing tolerances [Printables 423600](https://www.printables.com/model/423600-tarmo5-hop-up-parts)
- A printable 1/10 4WD buggy ("MK Ultra") driveshaft listing says its bundled differential kit was removed for "subpar quality," and that two bearings failed after one run — [Printables 957495 (search excerpt)](https://www.printables.com/model/957495-mk-ultra-3d-printable-110-4wd-rc-buggy-drive-shaft)
- A printed 2-speed AWD car relied mostly on 683 bearings (3×7×3 mm), plus 605, 608, 6802 and 6804 — [Instructables: 3D-printed 2-speed AWD car](https://www.instructables.com/3D-Printed-Remote-Controlled-2-speed-AWD-Car)

### Inferences

#### Formulas a generator can use
- **Speed.** ω_case = (ω_L + ω_R)/2. With a ring ratio i = z_ring/z_pinion, ω_input = i·ω_case. In the carrier frame the side gears turn at ±(ω_L − ω_R)/2, so each spider spins on its pin at ω_spider = ((ω_L − ω_R)/2)·(z_side/z_spider). This sets the sliding speed on the cross pin, which matters for printed pins and bores.
- **Torque, open diff.** T_L = T_R = ½·η·i·T_input.
- **Torque, biased diff (TBR = B).** T_high ≤ B·T_low, so the largest share one side can take is B/(1+B): 67% at 2:1, 75% at 3:1, 80% at 4:1. Before the low-traction wheel spins, total axle torque is (1+B)·T_low,max, against 2·T_low,max for an open diff. That is (1+B)/2 times more, or 2.5× at 4:1, which matches the cited Traction Control figure. A spool is the limit B → ∞.
- **Ball diff.** T_slip = 2μF·r_track, as sourced.
- **Clutch-pack or slipper friction.** By the same argument, T ≈ n_faces·μ·F·r_mean.
- **Bevel geometry for a 90° shaft angle.** δ_spider = atan(z_spider/z_side) and δ_side = 90° − δ_spider. For 10/16 that gives 32.0°/58.0°; for 10/14, 35.5°/54.5° (the patent's counts); for 11/16, 34.5°/55.5°. Outer cone distance R_e = (m/2)·√(z_spider² + z_side²). Side-gear pitch diameter = m·z_side, which with R_e sets the size of the case's internal cavity.

#### Assembly rule for N equally spaced spiders
- Two identical side gears meshing with N spiders at 360°/N requires 2·z_side/N to be an integer. This is the planetary condition (z_sun + z_ring)/N with both "suns" being side gears. So N = 2 always assembles, N = 3 needs z_side divisible by 3, and N = 4 needs even z_side. The generator should check this, or offer only valid counts.
- More spiders share the load, consistent with the four-pinion claims. N = 4 needs a cross (one through pin plus two half pins, or a cross block). N = 3 needs a Y-shaped spider block. N = 2 is a single through pin.

#### Input gear placement modes to offer
- (a) **Axle diff:** a bevel ring gear on one side flange of the case, with a pinion at 90°. A hypoid offset is optional, since OmiGears already has hypoid gears.
- (b) **Spur or helical ring around the middle of the case:** for center diffs and 2WD transaxles, where an idler or pinion drives the diff (B6 style).
- (c) **Worm-driven case:** for slow robots and crawler-style builds.
- (d) **Spool:** the case and both outputs rigidly joined.
- (e) **Selectable locker:** a sliding dog collar on a hex or spline locks one side gear to the case. This is a generic design; the TRX-4 locker mechanism was not found.
- (f) **Ball diff:** plates, balls, thrust bearing and spring.
- (g) **Sealed gear diff for oil:** O-ring grooves on the outdrive bores plus a gasket land on the case split face.

#### Printable module floor (unverified)
- Tooth thickness at the pitch line is π·m/2: 0.94 mm at m 0.6, 1.26 mm at m 0.8, 1.57 mm at m 1.0, 2.36 mm at m 1.5.
- With a 0.4 mm nozzle, m ≈ 1 is the smallest module that puts about 4 extrusion lines across a tooth. I would treat m 1.0 as the floor for load-bearing printed diff bevels at 1/10 scale, and m 1.25–1.5 at 1/8 to 1/5 scale.
- Finer modules (the 0.6–0.8 found in molded RC parts) need 0.2–0.25 mm nozzles, resin or metal. This is a geometric argument, not test data.

#### Printable construction rules (proposed defaults)
- Use steel cross pins: a dowel, the unthreaded shank of an M3 screw, or 2–3 mm rod.
- Run the side gears in case bores against PTFE or brass thrust washers, mirroring Traxxas's PTFE washers.
- Split the case on a plane through the cross-pin axis, and bolt it with 3–6 M2.5/M3 screws.
- Support each case end in a ball bearing.
- Keep printed gears away from motor heat, and prefer PETG, nylon or PC, given the heat failures reported.

#### Generator parameter set (proposed)
diff_type {open, spool, locker, ball, sealed-oil}; input {bevel ring (left/right), spur ring (center), helical ring, worm}; z_ring, z_pinion, ring module, hypoid offset; N_spiders {2, 3, 4}; z_spider, z_side, bevel module, pressure angle (20–25°), face width; cross-pin diameter and material; side-gear hub bore and outdrive interface {dogbone cup, CVD yoke, hex, D, spline}; case split type; fastener count and size; bearing size per case end; thrust washer thickness; seal grooves; radial and axial clearances.

### Gaps
- No primary source gave tooth counts or modules for RC spider and side gears (Traxxas, Associated, Tamiya), or cross-pin diameters. Parts listings give piece counts only, so "typical 1/10 RC diff = 4 × ~10T spiders + 2 × ~13–16T sides" stays unverified.
- No test data on the smallest printable bevel module that survives RC loads. The only figure found is one design's choice of module 1.
- No per-model TBR values for Torsen T-1 or T-2. No data on how much locking a given silicone oil viscosity gives in an RC gear diff.
- The TRX-4 remote locker (T-Lock) mechanism and Tamiya TT-02 ring and pinion tooth counts were not found. The TT-02 2.6 ratio is forum-sourced.
- The common bevel rule "face width ≤ R/3" was not verified in this research.
- The Hackster printed-car article returned 403, so its failure claims come from a search excerpt.

## 2. Universal (Cardan) joints: kinematics, practical angles, double Cardan phasing, proportions, slip yokes, RC and printable versions

### Takeaway
A single Cardan joint's output speed swings between ω·cosβ and ω/cosβ twice per revolution. Two joints at equal angles, with the crosses 90° apart about the intermediate shaft (its two yokes in one plane), cancel this. Spicer limits full-size driveshafts to about 3° for vibration-free running, and the RPM table falls as speed rises. Industrial DIN 808 joints give good proportions for a generator: OD about 2× bore, single-joint length about 2.1× OD, ±45° per joint, plain bearings below 1000 rpm. RC crawler shafts are 5 mm steel telescoping shafts with threaded cross pins and up to 50° operating angle. Printed joints use steel pins or print-in-place clearances around 0.15 mm radial.

### Cited Findings

#### Kinematics
- Angle relation: tan γ1 = cos β · tan γ2, i.e. γ2 = arctan(tan γ1 · sec β). The continuous form is γ2 = atan2(sin γ1, cos β · cos γ1), where γ1 is the input angle, γ2 the output angle and β the bend angle (0 = straight) — [Wikipedia: Universal joint](https://en.wikipedia.org/wiki/Universal_joint)
- Output speed: ω2 = ω1 · cos β / (1 − sin²β · cos²γ1). Output acceleration: a2 = a1·cos β/(1 − sin²β cos²γ1) − ω1²·cos β·sin²β·sin 2γ1/(1 − sin²β cos²γ1)². ω2 fluctuates with half the shaft's rotation period, so twice per revolution — [Wikipedia: Universal joint](https://en.wikipedia.org/wiki/Universal_joint)
- Double Cardan shaft: with joint 2 rotated 90° relative to joint 1, the output follows the input exactly. The driving and driven shafts must be at equal angles to the intermediate shaft, "but not necessarily in the same plane." The intermediate shaft still oscillates, giving bending moments, bearing loads and "launch shudder" in RWD cars — [Wikipedia: Universal joint](https://en.wikipedia.org/wiki/Universal_joint)
- Double Cardan joint with a centre yoke: if the input-to-centre angle equals the centre-to-output angle, it acts as a CV joint. The Thompson coupling is a refined version with "slightly increased efficiency" — [Wikipedia: Universal joint](https://en.wikipedia.org/wiki/Universal_joint)
- As a CV joint, a double Cardan needs a centering element to keep the two angles equal. That adds torque demand and some vibration at higher speeds. It is used in steering columns and rugged 4WD driveshafts — [Wikipedia: Constant-velocity joint](https://en.wikipedia.org/wiki/Constant-velocity_joint)

#### Practical angle limits (Spicer, full-size driveshafts)
- Spicer's maximum operating angle by driveshaft RPM:

  | RPM | Max angle |
  |---|---|
  | 5000 | 3.2° |
  | 4500 | 3.7° |
  | 4000 | 4.2° |
  | 3500 | 5.0° |
  | 3000 | 5.8° |
  | 2500 | 7.0° |
  | 2000 | 8.7° |
  | 1500 | 11.5° |

  Operating angles "should always be at least one-half degree," should be "equal within one degree of each other," and "should not be larger than three degrees" for vibration-free performance. Anything above 3° "will lower universal joint life and may cause a vibration" — [Spicer: operating angles](https://spicerparts.com/node/202)

#### DIN 808 industrial joints (proportions for a generator)
- Elesa-Ganter's DIN 808 table. Columns: d1 = OD, d2 = bore H7 (square s H10), l1 = single length, l2 = double length, l3 = hub half-length from cross centre, l4 = spacing between the two cross centres, t = maximum shaft insertion. All in mm. Selected friction-bearing rows (EG single / DG double):

  | d1 | d2 | l1 | l2 | l3 | l4 | t |
  |---|---|---|---|---|---|---|
  | 16 | 6 | 34 | 56 | 17 | 22 | 8 |
  | 16 | 8 | 40 | 62 | 20 | 22 | 11 |
  | 16 | 10 | 52 | 74 | 26 | 22 | 14 |
  | 22 | 10 | 48 | 74 | 24 | 26 | 12 |
  | 22 | 12 | 62 | 88 | 31 | 26 | 18 |
  | 25 | 12 | 56 | 86 | 28 | 30 | 13 |
  | 25 | 16 | 74 | 104 | 37 | 30 | 21 |
  | 28 | 14 | 60 | 96 | 30 | 36 | 13 |
  | 32 | 16 | 68 | 105 | 34 | 37 | 16 |
  | 32 | 20 | 86 | 124 | 43 | 38 | 24 |
  | 42 | 20 | 82 | 128 | 41 | 46 | 18 |
  | 50 | 25 | 108 | 163 | 54 | 55 | 26 |
  | 70 | 35 | 140 | 212 | 70 | 72 | 35 |

  Bores are plain (B), keyed per DIN 6885 (K) or square (V). Pins and bearing sleeves are case-hardened. The drawing marks ±45° at each joint of the double version — [Elesa-Ganter DIN 808 (PDF)](https://www.elesa-ganter.com/siteassets/PDF/EN/DIN%20808.pdf)
- For friction (plain) bearing joints, "For over 1000 r.p.m. universal joints with needle bearing should be used." Needle-bearing joints allow "speeds of up to 4000 r.p.m" in ideal applications, and are considerably more efficient at 3–5° angles. Stainless joints are not case-hardened, so speeds over about 200 rpm "may become critical." Continuous use needs a grease-filled gaiter — [Elesa-Ganter DIN 808 (PDF)](https://www.elesa-ganter.com/siteassets/PDF/EN/DIN%20808.pdf)

#### RC universal and telescoping driveshafts
- Hot Racing SCX10 II steel U-joint shafts (SCXT37A02) are hardened 5 mm steel shafts with an 11.5 mm OD. Aluminum screw-on sleeves hold the telescoping pins, and an aluminum ring retains the cross pin. The short shaft is 61.5 mm joint-to-joint compressed and 84 mm extended (about 22 mm travel). The long shaft is 108 mm compressed and 130 mm extended — [Active Powersports listing](https://www.activepowersports.com/hot-racing-heavy-duty-steel-scale-look-u-joints-shafts-for-scx10-ii-scxt37a02)
- The same kit reuses Axial AXA0286 M4×2.5×13 mm "screw shafts" (threaded cross pins), an AX31148 joint and an AX31028 2×11 mm pin. The original SCX10/AX10 shafts used AXA0175 M3×2.5×11 mm screw shafts — [AMain listing (attribution from search excerpt)](https://amainhobbies.com/hot-racing-axial-scx10-ii-heavy-duty-steel-scale-look-ujoints-shafts-hrascxt37a02/p650275)
- SSD's SCX10 II/TRX-4 short front steel driveshaft uses M4 screw pins and is rated for up to 50° operating angle. SSD's SCX10 III rear shaft fits 5 mm diameter shafts — [AMain: SSD00255](https://www.amainhobbies.com/ssd-rc-trx4-scx10-ii-scale-steel-short-front-driveshaft-ssd00255/p759744); [AMain: SSD00315](https://www.amainhobbies.com/ssd-rc-trail-king-front-scx10-iii-rear-steel-driveshaft-ssd00315/p1271160)
- RC "CV-style" joints all derive from MIP's original CVD, "a variety of universal joint" — [RC Car Action "Joint Chief" (PressReader)](https://www.pressreader.com/usa/rc-car-action/20180701/281681140583184)

#### Printed U-joints
- A printed double-Cardan demonstrator uses 0.15 mm radial clearance on its moving fits. Stringing and elephant's foot can make the fits too tight — [MakerWorld: Double Cardan joint educational model](https://makerworld.com/models/2058446-double-cardan-joint-educational-model)
- A printed Cardan model recommends well-dried PETG for dimensional accuracy, 0.1 or 0.08 mm layers, and a random seam for smoother rotation — [Printables 1458401](https://www.printables.com/model/1458401-educational-model-of-cardan-universal-joint)
- A tolerance test card tests gaps of 0.05–0.30 mm, stated as the difference in radii between pole and hole, not in diameters — [MakerWorld: Multi-tolerance test card](https://makerworld.com/en/models/1067041-multi-tolerance-test-card)
- There is "no universal print-in-place hinge tolerance." It depends on process, material, joint shape, orientation and calibration, so print a sample with several gaps — [JLC3DP: print-in-place hinge clearance](https://jlc3dp.com/blog/print-in-place-hinge)
- A parametric OpenSCAD universal-joint generator exposes x, y and z clearances as parameters — [MakerWorld 1727284](https://makerworld.com/models/1727284)

### Inferences

#### Speed fluctuation by bend angle
The maximum ratio is ω2/ω1 = 1/cosβ (at γ1 = 0°, 180°) and the minimum is cosβ (at γ1 = 90°, 270°). Peak-to-peak variation is sin²β/cosβ.

| β | min ratio | max ratio | peak-to-peak |
|---|---|---|---|
| 10° | 0.985 | 1.015 | 3.1% |
| 20° | 0.940 | 1.064 | 12.4% |
| 30° | 0.866 | 1.155 | 28.9% |
| 45° | 0.707 | 1.414 | 70.7% |

#### What the Spicer chart encodes
- For small β, the output acceleration amplitude is about ω1²·β² (β in radians, from the cited formula with a1 = 0).
- Plugging in the Spicer table gives roughly 1000 rad/s² at every row: 994 at 1500 rpm/11.5°, 1010 at 3000/5.8°, 943 at 4000/4.2°, 855 at 5000/3.2°.
- So the chart amounts to a near-constant inertial-excitation limit, β_max ≈ √1000/ω ≈ 31.6/ω (rad, with ω in rad/s). The generator could show this as an advisory for heavy, fast shafts.
- RC wheel shafts run far above this limit, for example about 3,000 rpm at 25°. They survive because their inertia is tiny, but the oscillation explains the "chatter" that DCJs and CVDs are bought to reduce.

#### Phasing and keyed telescoping profiles
- "Crosses 90° apart about the intermediate shaft" is the same condition as "both yokes on the intermediate shaft lie in one plane" (in phase).
- A telescoping intermediate shaft must keep that phase. A hex profile can be assembled 60° or 120° out of phase, and a square can be assembled 90° out (fully wrong).
- A profile with only 180° symmetry (double-D, rectangle, or a hex or spline with one master tooth) can only go together in phase. The generator should default to a keyed profile, or add an index mark.

#### Z and W layouts
Equal angles are needed at both ends. Parallel input and output shafts give a Z layout; intersecting shafts give a W layout. Both satisfy the cited equal-angle condition. The generator should report both joint angles and flag a mismatch over 1°, the Spicer rule.

#### DIN 808 proportions as defaults
These ratios come from the table above:
- OD d1 ≈ 2.0 × bore, or 1.6–1.7 × bore for the large-bore variants.
- Single length l1 ≈ 2.1 × d1 (long series 2.6–2.8 × d1), with l3 = l1/2.
- Cross-centre spacing of a double joint l4 ≈ 1.1–1.4 × d1.
- Maximum shaft insertion t ≈ 0.45–0.58 × l3, so the shaft stops short of the cross region.
- Treat ±45° per joint as the design ceiling; above that, use a double joint.

#### Printed U-joint rules (proposed)
- Carry the load on steel pins: dowels, the unthreaded shanks of M2/M3 screws, or Axial-style threaded pins (M3 thread with a 2.5 mm pin). Filament pins are only for light or display parts.
- Start bore clearance at 0.15–0.25 mm radial, and calibrate with a test card.
- Print yokes lying down, with the pin axis vertical. The ears are then made of continuous perimeters and the pin holes come out round. Printing the shaft axis vertical makes the ears fail between layers.
- The maximum angle is geometric: it is reached when an ear tip of one yoke touches the other yoke's hub. Compute it from the ear gap, hub diameter and cross span, and check it against the required suspension and steering angles.

#### Generator parameter set (proposed)
bore profile {round, D, double-D, hex, square, spline} and size; OD (default 2 × bore); single or double; hub half-length l3; cross span and arm (pin) diameter; ear thickness and ear gap; spacing l4 for a double joint; pin type {steel dowel d, M2 or M3 screw, threaded pin, print-in-place}; radial and axial clearance; telescoping section (profile, length, travel, phase key); maximum-angle check; Spicer-style advisory.

### Gaps
- DIN 808 tables do not list cross or pin diameters, and the single-joint maximum angle is not annotated separately. The ±45° is drawn on the double version.
- No strength data for printed U-joints, whether pinned or print-in-place.
- Dimensions of automotive slip yokes and their splines (e.g., Spicer 1310 series) were not collected.
- Tamiya "universal shaft" pin and cross dimensions, and the SCX10 joint cross dimensions beyond the "2×11 mm pin" listing, were not found.

## 3. CV joints, dogbones and CVDs: car joints, RC equivalents, what prints well

### Takeaway
Cars use fixed ball-type joints at the wheel (Rzeppa/Birfield, 45–48°, up to 54°) and plunging joints at the inboard end (tripod: 26° and up to 50 mm plunge). RC cars use dogbones (simplest, lowest friction, but they bind or fall out at high angles), "CVDs" (really rebuildable pin-in-slot universal joints) and double-Cardan "DCJ" joints for near-constant velocity. For printing, dogbone cups and outdrives, pin-type CVDs and double-Cardan joints with steel pins are the practical choices. Rzeppa and Birfield geometry has been printed only as large educational models.

### Cited Findings
- **Rzeppa:** a spherical inner race with 6 grooves, 6 balls and a cage with 6 windows. "Typical Rzeppa joints allow 45°–48° of articulation, while some can give 54°." Used at the outboard end, retained by a circlip. **Birfield** is a Rzeppa-based joint with six balls in elliptical tracks, used outboard in modern cars — [Wikipedia: Constant-velocity joint](https://en.wikipedia.org/wiki/Constant-velocity_joint)
- **Tripod:** "up to 50 mm of plunge travel" and "26 degrees of angular articulation." Used at the inboard end of car driveshafts. It has less angular range than many types, but lower cost and higher efficiency — [Wikipedia: CV joint](https://en.wikipedia.org/wiki/Constant-velocity_joint)
- **Weiss/Bendix:** two ball yokes located by (usually) four balls plus a centering ball, with no cage. **Tracta:** two forks and two semi-spherical sliders, used in 1920s–30s FWD cars. **Thompson coupling:** two nested cardans, and a minimum 2° offset is recommended because running at 0° causes wear. Torn boots let contaminants in and fail joints quickly. Boots are filled with molybdenum disulfide grease — [Wikipedia: CV joint](https://en.wikipedia.org/wiki/Constant-velocity_joint)
- Birfield joints have been modelled as printable educational models, which shows the ball-track geometry can be printed at demonstration size — [MakerWorld: Birfield joint educational model](https://makerworld.com/en/models/2673368-birfield-joint-educational-model)
- **RC dogbones** "will bind once they get to a certain point" of steering. CVD and universal joints avoid the dogbone "falling out" problem. True CV joints can run higher angles without binding, but "RC cars don't have true CV joints" (forum) — [RCTech: CVDs vs universals](https://www.rctech.net/forum/nitro-off-road/829528-cvds-vs-universals.html)
- **RC CVDs** all spring from MIP's original CVD (constant-velocity drive), which is "a variety of universal joint" — [RC Car Action "Joint Chief" (PressReader)](https://www.pressreader.com/usa/rc-car-action/20180701/281681140583184)
- **High-angle CVDs and DCJs:** "high angle" CVDs give more steering angle "at the price of severe velocity differences." DCJs give about the same steering angle as a standard touring-car CVD with reduced velocity differences (forum) — [RCTech: High angle CVDs vs DCJs](https://www.rctech.net/forum/showthread.php?p=14097136)
- **Tuning effects (rsrc.biz):**
  - Dogbone center shafts "allow for a more direct transmission and less power loss," with few moving parts, little friction and limited wear.
  - Universal shafts don't spin the wheel at constant speed once angled.
  - CVDs are closer to constant, and the double-jointed shaft is "the closest type."
  - CVDs at the front give more steering and front traction. Universals suit soft steering or high grip.
  - CVDs at the rear keep the car flatter under acceleration but reduce bump absorption.
  
  — [RSRC tutorial #10: driveshafts](https://rsrc.biz/en/module/prestablog/blog?id=115)

### Inferences

#### Plunge and articulation
- Each driven, suspended half-shaft needs one articulating element at the wheel and one plunge element: an inboard tripod, a dogbone sliding in its cup, or a telescoping shaft. The generator should compute half-shaft length change and angle over the suspension travel (and steering lock at the front), then size the plunge and the maximum angle with margin.

#### Dogbone (parametric)
- Parts: a steel bone of diameter d_b; at each end a ball or barrel of diameter D_ball, cross-drilled for a pin of diameter d_p that projects on both sides; and a cup (outdrive) with bore D_ball + c and two slots of width d_p + c running axially.
- Slot length sets the plunge.
- The angle limit comes from the bone hitting the cup mouth: tan β_max ≈ (r_mouth − d_b/2)/h, where h is the depth of the ball centre below the mouth lip.
- The bone is held only by the two cups. The generator must check that engagement remains at full droop (otherwise the bone falls out) and that the pins don't bottom out at full bump.

#### CVD (pin in ball)
The axle end is a cross-pinned ball inside a slotted cup, with the bone's pin acting as the second cross axis. The kinematics are Cardan, so use the U-joint velocity formula. It is rebuildable because the pin is replaceable.

#### DCJ (double Cardan)
Two short crosses in a centre block. Without a centering element the two angles are not forced equal, so the velocity cancellation is only approximate. This follows from the Wikipedia statement that a centering element is needed.

#### Printability (proposed)
- Print the cups and outdrives with the axis vertical, so slot walls are perimeters, and give the slot root a large fillet. Use steel for the bone and the pins (pins 2–2.5 mm at 1/10 scale, by analogy with the 2 mm hex pins and 2.5 mm screw-pin shanks found elsewhere).
- A printed plunging tripod is feasible: a three-arm spider with miniature ball bearings (MR series) as rollers, in a three-slot printed tulip.
- A printed Rzeppa is realistic only at large scale, for example 6 mm airsoft BBs as balls. That suggests about 40 mm OD and up, which is my estimate.

#### Generator parameter set (proposed)
- type {dogbone, CVD pin-in-ball, single U, DCJ, tripod};
- bone or shaft diameter and length;
- ball or barrel diameter; pin diameter and length;
- cup inner diameter, slot width and length, cup depth, mouth chamfer;
- required plunge and angle, with checks;
- outdrive interface to the diff side gear {spline, hex, D, cross-pin}.

### Gaps
- No reliable source for double-offset joint (DOJ) angle or plunge figures.
- No manufacturer specs for RC dogbone or CVD maximum angles, pin diameters (2 vs 2.5 vs 3 mm) or outdrive slot dimensions. The only data are forum statements and crawler-shaft listings.
- No test data on printed dogbone cups or printed tripod joints.

## 4. Shafts: profiles, standard keys, retaining-ring grooves, splines, hex and D shafts, motor shafts, torsion sizing, telescoping shafts

### Takeaway
A shaft generator needs four families of standard numbers: DIN 6885 keyways, DIN 471 and DIN 6799 ring grooves, DIN 5480 splines (30° pressure angle, module 0.5–10), and hobby profiles (3.175 and 5 mm motor shafts with set-screw flats, D-shafts, 5 mm and ½" hex, rounded hex). Printed shafts are weak in torsion between layers. They should be printed lying down and sized by the solid-shaft torsion formula with a large margin. For anything carrying post-reduction torque, use a steel shaft with printed hubs.

### Cited Findings

#### Parallel keys (ISO/DIN 6885-1)

| Shaft d (mm) | Key b × h (mm) | Shaft depth t1 (mm) | Hub depth t2 (mm) | Key length (mm) |
|---|---|---|---|---|
| 6–8 | 2 × 2 | 1.2 | 1.0 | 6–20 |
| 8–10 | 3 × 3 | 1.8 | 1.4 | 6–36 |
| 10–12 | 4 × 4 | 2.5 | 1.8 | 8–45 |
| 12–17 | 5 × 5 | 3.0 | 2.3 | 10–56 |
| 17–22 | 6 × 6 | 3.5 | 2.8 | 14–70 |
| 22–30 | 8 × 7 | 4.0 | 3.3 | 18–90 |

Source: [Engineers Edge: ISO 6885 parallel keys](https://engineersedge.com/hardware/parallel_key_and_taper_keys_dimensions_15236.htm). Fasten.it marks the DIN 6885-1 norm as cancelled, though its values match — [Fasten.it DIN 6885-1](https://fasten.it/en/norms/norm/din_6885-1). DIN 808 U-joints are offered with DIN 6885 keyways — [Elesa-Ganter DIN 808](https://www.elesa-ganter.com/siteassets/PDF/EN/DIN%20808.pdf)

#### DIN 471 external retaining rings (circlips)

| Shaft d1 (mm) | Groove d2 (mm) | Groove width m (mm) | Ring thickness s (mm) |
|---|---|---|---|
| 3 | 2.8 | 0.5 | 0.4 |
| 4 | 3.8 | 0.5 | 0.4 |
| 5 | 4.8 | 0.7 | 0.6 |
| 6 | 5.7 | 0.8 | 0.7 |
| 8 | 7.6 | 0.9 | 0.8 |
| 10 | 9.6 | 1.1 | 1.0 |
| 12 | 11.5 | 1.1 | 1.0 |

These supplier tables agree with each other but are not the standard's own text (DIN 471:2011-04) — [SDP/SI DIN 471 (PDF)](https://shop.sdp-si.com/media/pdf/80510036.pdf); [McMaster-Carr DIN 471](https://www.mcmaster.com/products/din-471-retaining-rings/)

#### DIN 6799 E-clips (retaining washers)
Clip size equals the groove diameter.

| Clip/groove d2 (mm) | Shaft range (mm) | Groove width m (mm) | Thickness s (mm) | Clip OD d3 (mm) | Edge margin n (mm) |
|---|---|---|---|---|---|
| 1.2 | 1.4–2 | 0.34 | 0.3 | 3.25 | 0.6 |
| 1.5 | 2–2.5 | 0.44 | 0.4 | 4.25 | 0.8 |
| 1.9 | 2.5–3 | 0.54 | 0.5 | 4.80 | 1.0 |
| 2.3 | 3–4 | 0.64 | 0.6 | 6.30 | 1.0 |
| 3.2 | 4–5 | 0.64 | 0.6 | 7.30 | 1.0 |
| 4 | 5–7 | 0.74 | 0.7 | 9.30 | 1.2 |
| 5 | 6–8 | 0.74 | 0.7 | 11.30 | 1.2 |
| 6 | 7–9 | 0.74 | 0.7 | 12.30 | 1.2 |
| 7 | 8–11 | 0.94 | 0.9 | 14.30 | 1.5 |
| 8 | 9–12 | 1.05 | 1.0 | 16.30 | 1.8 |
| 9 | 10–14 | 1.15 | 1.1 | 18.80 | 2.0 |
| 10 | 11–15 | 1.25 | 1.2 | 20.40 | 2.0 |
| 12 | 13–18 | 1.35 | 1.3 | 23.4 | 2.5 |

Source: [Westfield Fasteners: DIN 6799](https://www.westfieldfasteners.co.uk/Standards/Clip-EClip.html). The page's layout is ambiguous in places, so verify against DIN 6799:2017-06.

#### Splines (DIN 5480)
- DIN 5480 covers "involute splines and spline joints" for modules 0.5 to 10, 6 to 82 teeth and a 30° pressure angle — [standards.ie: DIN 5480-1](https://shop.standards.ie/en-ie/standards/din-5480-1-e-2006-381666_saig_din_din_867576)
- Designation, for example "W 120 x 3 x 38 x 8f": W = shaft ("Welle"), then reference diameter × module × number of teeth × tolerance class. The reference diameter is neither the major nor the minor diameter — [Scribd copy of DIN 5480 (secondary)](https://www.scribd.com/doc/251622937/Spline-DIN-5480)

#### Robotics hex, round-hex and D-shafts
- REV's 5 mm hex shafts are precision-ground stainless steel that "fit snugly in all other REV hex drive components" — [REV DUO docs](https://docs.revrobotics.com/duo-build/motion/intro/shaft)
- REV's ½" rounded hex is a ½" hex with corners rounded to a 13.75 mm circle, so it runs in compatible round bearings — [REV: ½" rounded hex shafts](https://revrobotics.com/.5in-Rounded-Hex-Shafts)
- ThunderHex stock has rounded corners that let it pilot inside a 10.25 mm (3/8" class) or 13.75 mm (½" class) round bearing instead of a hex bearing — [ThunderHex reseller page](https://idesignsol.com/ThunderHex-Stock-36-inches)
- WCP lists 13.75 mm (½" rounded hex) bearings in 0.875" and 1.125" flanged sizes — [WCP hardware docs (search excerpt)](https://docs.wcproducts.com/frc-build-system/hardware-and-tools/hardware)
- From Game Manual 0 (FTC):
  - REV HD Hex motors have a 5 mm hex shaft.
  - UltraHex is a ½" hex shaft with a 5 mm hex bore.
  - goBILDA 5201/5202 motors and AndyMark NeveRest use 6 mm D-shafts; D-shafts also come in 4.7 mm and ¼".
  - REX (round plus hex profile) comes in 8 mm and 12 mm.
  - An 8 mm round shaft "cannot use set screws," and set screws are "generally discouraged."
  - VersaPlanetary outputs include ½" hex, ⅜" hex, and ½" round with a ⅛" keyway.
  - Two-stage spur gearboxes are about 85% efficient, against 94% for most two-stage planetaries.
  
  — [Game Manual 0: motor hardware](https://game-manual-0.readthedocs.io/en/stable/docs/motor-guide/motor-hardware.html)

#### RC motor and pinion shafts
- Pinions for 1/10 brushed and brushless motors with 3.175 mm (⅛") shafts are sold with M3 (some M4) grub screws — [MyMiniFactory: mod-1 pinion collection for 3.175 mm shafts](https://www.myminifactory.com/object/3d-print-214860). Motors with 5 mm shafts take 5 mm-bore pinions, or a 3.175→5 mm sleeve adapts a small shaft to a 5 mm pinion — [Bearings Canada: 3.175→5 mm pinion adapter](https://bearingscanada.com/products/3175mm-to-5mm-pinion-gear-adapter-for-rc-motors-st)
- The grub screw must sit on the shaft's flat. Motor shafts are hardened, so adding a flat takes a diamond file — [RCTalk thread](https://www.rctalk.com/forum/threads/circular-motor-shaft-gear-with-a-flat-spot-what-do-i-do.138700/)
- Arrma's 5 mm "Safe-D" Mod1 pinion has a D-shaped bore and comes with an M4×4 mm set screw and a 3.2 mm E-clip, so drive isn't lost if the screw backs out — [Horizon Hobby ARA311136](https://horizonhobby.com/product/pinion-gear-31t-mod1-safe-d5/ARA311136.html)

#### Torsion of printed shafts
- In torsion tests of printed PLA, ±45° infill beat 0°/90° in torsional capacity and shear modulus, and PLA Tough beat standard PLA — [Springer Professional: torsion of AM PLA](https://www.springerprofessional.de/en/preliminary-insight-into-torsion-of-additively-manufactured-poly/27658892)
- A torque test reported peak shear stress of about 62 MPa in heat-treated PLA at 100% infill — [Springer: Experimental Mechanics](https://link.springer.com/doi/10.1007/s11340-024-01105-6)
- Build orientation strongly affected the torsional strength of printed gear shafts, with horizontally printed FFF shafts best — [Budzik et al. 2018 (PDF)](https://yadda.icm.edu.pl/baztech/element/bwmeta1.element.baztech-97f91677-f6f6-4d38-9c00-cf0ab4ef6b94/c/13_Budzik_RC_11-12_2018-1.pdf)
- Shear strength of printed polymers (ABS, PA and others) is weakest when force acts along the layer surface — [DOAJ: interlayer shear study](https://doaj.org/article/0a1755b3f59644a5bcca737f5ff673fd)

#### Telescoping driveshafts (RC)
Steel crawler shafts are 5 mm steel with sleeves holding telescoping pins and about 22 mm of travel on a 61.5→84 mm shaft. Threaded cross pins are M3×2.5×11 (SCX10) or M4×2.5×13 (SCX10 II) — see Section 2 — [Active Powersports listing](https://www.activepowersports.com/hot-racing-heavy-duty-steel-scale-look-u-joints-shafts-for-scx10-ii-scxt37a02)

### Inferences

#### Torsion sizing
- **Formulas.** For a solid shaft τ = 16T/(πd³). For a hollow shaft τ = 16T·D/(π(D⁴ − d⁴)). Twist θ = T·L/(G·J), with J = πd⁴/32. These are standard mechanics, not taken from the sources above.
- **Swapping material at equal torque.** d_new/d_old = (τ_old/τ_new)^(1/3). If a printed material's usable shear stress is one-eighth of steel's, the printed shaft must be twice the steel shaft's diameter. A 3 mm steel shaft becomes about 6 mm printed, and more once layer weakness and the stress raisers at flats, keyways and cross holes are counted.
- **Allowable stress for printed parts.** Treat the 62 MPa PLA figure as a best case (heat-treated, 100% infill). A design allowable of about 15–25 MPa for printed parts is my assumption.

#### Profile geometry
- Hex across corners = 1.1547 × across flats:
  - 5 mm hex → 5.77 mm
  - 7 mm → 8.08 mm
  - 12 mm → 13.86 mm
  - ½" (12.7 mm) → 14.66 mm; REV's rounded hex trims this to 13.75 mm
  - ⅜" (9.525 mm) → 11.0 mm; rounded to 10.25 mm
  - 17 mm → 19.63 mm
- Square across corners = 1.414 × across flats.
- A D-flat is set by its "across-D" dimension. A double-D is two opposite flats.

#### Hub fits and retention
- Set-screw-on-flat suits light loads only. Safe-D (a D bore plus a retaining clip) and hex or square bores transmit torque by shape rather than by the screw.
- Printed hubs on steel shafts should transmit torque by profile (hex, D, double-D, spline, key or cross-pin), not by friction.

#### Shoulders and grooves
- Place DIN 471 or DIN 6799 grooves by bearing width plus a small axial gap. A groove's edge margin n (DIN 6799) is the minimum distance to the shaft end.
- On printed shafts, avoid grooves: use printed shoulders and an external clip, or a screw-and-washer end retention.

#### Splines for printing
DIN 5480's smallest modules (0.5–0.8) are below the FDM floor. A printable spline should use about m ≥ 1, fewer teeth, the same 30° flat-root form, and 0.1–0.2 mm radial clearance for sliding. OmiGears' involute engine can generate these as internal/external pairs.

#### Generator parameter set (proposed)
length; nominal diameter; list of segments (start, end, profile {round, D, double-D, hex, square, spline, keyed}, size); shoulders; grooves (auto-sized from the DIN 471 or 6799 tables by diameter); cross holes (pin diameter, position); flats (depth, length); keyways (auto-sized from DIN 6885 by diameter); threaded ends (M size and length); chamfers; material flag (steel stock vs printed) for the torsion check.

### Gaps
- ISO 4156 spline tables and DIN 5480 tables for small sizes (W8 to W15) were not retrieved; only the scope and the designation format were.
- DIN 471 rows for 7, 9 and 11 mm, and groove tolerances, were not retrieved.
- No standard for D-shaft flat depths (e.g., NEMA 17's 5 mm D-shaft) was found.
- No torsion or interlayer-shear data for PETG or nylon printed shafts.
- No sourced allowable shear stresses for steel shafts.
- VEX square shafts (⅛" and ¼") and ¼" hex shafts were not covered by any source found.

## 5. Axles and hubs: axle types, how wheels and joints attach at the axle end, housings and bearing placement, portal reductions, wheel hexes, pins and nuts

### Takeaway
Pick the axle type from the job. A live beam axle has half-shafts inside a rigid tube; a dead axle only locates the wheels; a split axle with joints gives independent suspension; a swing axle uses its half-shafts as suspension arms; a portal axle has an offset hub gear set. Floating design decides which parts carry load: full-floating puts vehicle weight on the housing and torque only on the shaft, which suits printed parts. RC wheels attach through a hex: 7 mm (1/24 SCX24), 12 mm with a 2×10 mm pin and an M4 nut (1/10), or 17 mm with an M5 nut (1/8 and big 1/10). Crawler portals add about 1.9–2.6:1 on top of a ring and pinion of about 3:1.

### Cited Findings

#### Axle types and load paths
- **Live (drive) axle:** rotating inner cores (half-shafts) transmit torque while a rigid outer tube locates the wheels. **Non-driving axle:** has no shaft and serves only as a suspension and steering part, as on heavy-truck front beam axles. **Straight (beam) axle:** one rigid part ties both wheels to a common axis. **Split axle:** a separate shaft per side, which allows a differential and independent suspension. **Swing axle:** the half-axles also act as load-bearing suspension arms — [Wikipedia: Axle](https://en.wikipedia.org/wiki/Axle)
- **Full-floating:** the casing carries the vehicle's weight, and the half-shafts only transmit torque. Two bearings sit on a fixed spindle, one inside and one outside the hub. The shaft flange bolts to the hub, which a large spindle nut retains. If a shaft breaks, the wheel stays on. Common on ¾- and 1-ton trucks — [Wikipedia: Axle](https://en.wikipedia.org/wiki/Axle)
- **Semi-floating:** the shaft itself carries the vehicle's weight, with one bearing at the housing end. The inner ends are retained by circlips in grooves held by the differential side gears. If a shaft breaks, the wheel is likely to come off — [Wikipedia: Axle](https://en.wikipedia.org/wiki/Axle)
- Wheels are "either bolted or splined in fixed relation" to rotating axles. Wheels that spin on a stationary axle use a bearing or bushing in a central hole. In FWD, each half-axle reaches its wheel through a CV joint. In RWD, a driveshaft with universal joints runs to a split rear axle with a differential — [Wikipedia: Axle](https://en.wikipedia.org/wiki/Axle)

#### Portal axles
- The axle tube or half-shaft sits above the hub centre, and a small gearbox at each hub carries power down to the wheel. Hub reduction lets the half-shafts spin faster at lower torque, so the differential, transfer case and driveshafts can be lighter. "Bolt-on portals" (drop boxes) convert ordinary axles. The WWII VW Kübelwagen used 1.4:1 hub gears and gained a "useful lift of 50 mm." Downsides: more unsprung weight and complexity, and hubs can overheat at speed. Low-floor buses use inverted portals, with the axle below the wheel centre — [Wikipedia: Portal axle](https://en.wikipedia.org/wiki/Portal_axle)
- Traxxas: "The TRX-series portal axle has a total gear reduction of 7.90:1." Steel shafts in the tubes each turn a pair of gears at the wheel, so the transmission needs less reduction — [Traxxas: TRX-4 trail tech](https://traxxas.com/news/trx4-bronco-trail-tech). TRX-4 ring and pinion are 34T/11T, 3.09:1 — [Traxxas: overdrive explained](https://traxxas.com/news/trx4-overdrive-explained)
- Axial SCX10 III portals: an aftermarket overdrive gear set is 1.33:1, against 1.92:1 for the standard gears. Rear housings changed mid-production, so the set may not fit them — [Vanquish: portal overdrive gear set](https://www.vanquishproducts.com/axial-portal-overdrive-gear-set-15-20)

#### Wheel hexes, drive pins and nuts
- 1/10 vehicles use 12 mm hexes and 1/8 vehicles 17 mm. Traxxas uses 12 mm by default. 12→17 mm adapters let 1/8 wheels go on 1/10 trucks — [UNICORN racing blog](https://hmcl-unist.github.io/unicorn-racing/posts/12mm-to-17mm-hex-hub-adapter-en/)
- 12 mm hexes are driven by 2×10 mm pins — [Arrma ARA-3116 12 mm hex set](https://www.arrma-rc.com/en/product/12mm-metal-wheel-hex-set-4-blue/ARA-3116.html); [Hobby Etc. Traxxas-compatible hexes](https://store.hobbyetc.com/parts/view/181319). One Traxxas 9069 hub listing gives 2×9.8 mm — [eBay listing](https://www.ebay.com/itm/154971643104). Pin depth matters: a hex too shallow for the pin leaves it exposed — [RCTalk: 12 mm wheel hexes](https://www.rctalk.com/forum/threads/12mm-wheel-hexes.133464/)
- A 7.0 mm nut driver fits "M4 nuts found on wheel hexes" — [EuroRC: basic tools](https://www.eurorc.com/page/99/the-basic-tools-every-hobbyist-should-have). Team Associated sells M4 low-profile serrated steel wheel nuts (ASC91150) — [eBay: Team Associated nuts](https://www.ebay.com/b/Team-Associated-Hobby-RC-Nuts/182211/bn_73826103)
- 17 mm hexes use 17 mm serrated lock nuts on M5 threads (Traxxas Maxx 4S, for example) — [Hobby Etc.: 17 mm serrated wheel nuts](https://store.hobbyetc.com/parts/view/30909). Some 1/8 buggy nuts are fine-thread (JConcepts "17mm Fine Thread" nuts), and buyers report 1/8 nuts that don't fit Arrma cars because the pitch differs — [eBay listing (search excerpt)](https://www.ebay.com/itm/116351398103)
- Axial SCX24 (1/24) wheels mount on 7 mm hexes — [AMain: RC4WD SCX24 7 mm hex conversion](https://amainhobbies.com/rc4wd-axial-scx24-7mm-wheel-hex-conversion-rc4zs2169/p1348034). Hot Racing's brass SCX24 hexes are 7 mm with a 4 mm bore — [RC Visions: Hot Racing SCX24 hex](https://rcvisions.com/products/hot-racing-axial-scx24-brass-7mm-wheel-hex-hub-4). One RC4WD SCX24 hex is listed as 0.11 in (3 mm) thick — [AMain: RC4WD RC4ZS2169 (search excerpt)](https://amainhobbies.com/rc4wd-axial-scx24-7mm-wheel-hex-conversion-rc4zs2169/p1348034)
- Robotics crossover: 12 mm hex adapters are sold for 4 mm motor shafts — [Pimoroni](https://shop.pimoroni.com/en-nz/products/12mm-hex-wheel-adapter-for-4mm-shaft-2-pack)

### Inferences

#### Axle-end attachment menu
| Attachment | Locks rotation by | Locks axial by | Notes |
|---|---|---|---|
| Round + set-screw flat | screw on flat | screw | Light duty only |
| D / double-D | profile | clip or screw | Double-D is balanced |
| Hex (7, 12, 17 mm wheel hexes; 5 mm, ⅜", ½" robotics) | profile | nut or clip | Self-centering; hex bores print well |
| Square | profile | nut or clip | |
| Key per DIN 6885 | key | separate retention | |
| Spline (DIN 5480 style) | teeth | separate retention | |
| Cross-pin (2×10 in a 12 mm hex) | pin in hex slot | wheel nut | |
| Threaded end + nut (M4, M5; serrated flange nut) | — | nut clamps wheel against hex | |

The RC wheel interface combines three of these: a cross pin locks rotation, the hex couples it to the wheel, and the threaded nut gives axial clamp.

#### Hub generator geometry
- Across-corners = 1.1547 × across flats: 7 mm → 8.08 mm, 12 mm → 13.86 mm, 17 mm → 19.63 mm.
- Pin slot width = pin diameter + 0.1–0.2 mm.
- Slot depth: at least the pin diameter, so the 2 mm pin seats fully. This follows from the pin-depth warning.
- Hex thickness sets wheel offset, so make it a parameter.
- Bore = axle diameter (4 mm on SCX24 hubs; commonly 5 mm at 1/10, unverified).
- Nut = M4 (12 mm) or M5 (17 mm), with a serrated flange face.

#### Full-floating layout for printed axles
Put the wheel bearings on a fixed stub (the printed knuckle or axle tube end), and drive the hub through a hex or pin from a separate shaft. Vehicle weight then goes into the printed housing in compression and bending, and the drive shaft carries only torque. That suits plastics better than the semi-floating RC layout, where the stub axle carries both.

#### Portal gearing
- The portal ratio is i_p = z_wheel-gear/z_shaft-gear. The centre distance a = m(z1 + z2)/2 is roughly the ground clearance gained under the axle tube.
- Total axle ratio = ring ratio × portal ratio.
- The TRX-4 portal ratio, inferred from the Traxxas numbers, is 7.90/3.09 ≈ 2.56:1. Gear counts are not published.
- Each portal gear shaft should run on two bearings, because the portal box sees the full wheel torque after reduction.

#### Bearing placement in a printed solid axle (proposed)
- **Pinion:** two bearings spaced at least 1 × pinion diameter apart, to resist bevel thrust and overturning.
- **Diff carrier:** a bearing at each side.
- **Axle shaft:** one bearing at each tube end or C-hub, plus the portal box bearings if used.
- **Steering axle:** C-hub plus knuckle with kingpin screws, and a U-joint or CVD centred on the kingpin axis so plunge stays small.

#### Swing axles
Each half-shaft pivots near the diff, with one joint per side. Camber changes with travel, which the generator can compute from pivot position. The handling problems of swing axles are not covered by the sources here.

#### Generator parameter set (proposed)
axle type {live beam, portal beam, dead beam, split/IFS stub, swing}; track width; tube OD/ID; housing split; ring and pinion (z, module, offset); diff type; portal (z1, z2, module, idler yes/no, box width); bearing sizes per station; stub length; hex size {7, 12, 14, 17} and thickness (offset); pin diameter and length; nut thread {M3, M4, M5}; knuckle/C-hub (kingpin inclination, caster, steering arm).

### Gaps
- No source confirmed which vehicles use 14 mm hexes.
- Standard hub widths and offsets were not found; offsets vary by product.
- 1/8 axle diameters and the M5 thread pitch (coarse vs fine) were not confirmed.
- SCX10 and TRX-4 axle bearing sizes and TRX-4 portal gear tooth counts were not found.
- RC use of swing axles was not researched.

## 6. Transmissions and gear reductions in RC: pitch vs module, gearbox layouts and idlers, slipper clutches, two-speeds and overdrive, worm and robot gearboxes

### Takeaway
RC spur and pinion sizes come in diametral pitch (32P, 48P, 64P) or module (0.4–1.0). They are not interchangeable even where they are close: 48P ≈ m 0.529, 32P ≈ m 0.794, 64P ≈ m 0.397, and Tamiya's m 0.6 ≈ 42.3P. A 2WD buggy gearbox is top shaft (with slipper), one or two idlers, and the diff gear, giving about 2.6:1 internal. Shaft-driven 4WD (Tamiya TT) puts the spur on the propeller shaft with bevel diffs at each end, about 2.6:1. Crawlers stack transmission (optionally 2-speed), about 3:1 ring and pinion, and portals of about 1.9–2.6:1. Slippers are spring-loaded friction plates on the spur gear.

### Cited Findings

#### Pitch and module
- DP counts teeth per inch of pitch diameter, so a higher DP means smaller teeth; a higher module means larger teeth. 32P ≈ module 0.794 and 64P ≈ module 0.397. By class:

  | Pitch | Used on |
  |---|---|
  | 32P | monster trucks, short course, bashers, higher-power 1/8 |
  | 48P | 1/10 touring, off-road, race and general hobby cars |
  | 64P | touring, pan and F1 cars |
  | Mod 1.0 | large scale, high power, high-torque drivetrains |

  Pinion and spur "must use the same pitch." 32P and mod 0.8 are "not technically the same standard," and 64P and mod 0.4 "should not be treated as interchangeable." Coarse teeth tolerate dirt better but are louder; 64P is "less forgiving of poor gear mesh" — [CompetitionX: RC gear pitch](https://www.competitionx.com/?p=9089)
- Module = 25.4/DP, so 48P ≈ 0.529 module, a 5.8% difference from mod 0.5. Forum advice is not to mix 0.5 pinions with 48P spurs — [RCTalk: mod vs 48P](https://www.rctalk.com/forum/threads/is-there-a-difference-between-mod-1-pinion-and-a-48p-pinion.133259/)
- Tamiya's 0.6 module ("48 metric") is roughly 42.3 pitch, not 48P (forum) — [RCUniverse: 48 pitch vs 0.6 mod](https://m.rcuniverse.com/forum/showthread.php?p=12188553)
- Axial sells a pinion labelled "14T 48dp/0.5Mod," so some manufacturers treat the two as one — [Hobbies Direct: Axial AX30569](https://hobbiesdirect.com.au/Axial-14T-48dp-Pinion-Gear-AX30569)

#### Gearbox layouts
- **Team Associated B6.1 family:**
  - Laydown 3-gear uses a 39T idler.
  - Layback 3-gear, standup 3-gear and standup 4-gear use a 26T idler.
  - Each layout has its own gearbox case, motor plate and top shaft.
  - Slipper parts: V2 pads, slipper springs, inner and outer slipper hubs, or an "FT Direct Drive Kit" in place of the slipper.
  - 48P spur gears fit all configurations.
  
  — [AE 6.1 gearbox configurations (PDF)](https://img2.associatedelectrics.com/pdf/cars_and_trucks/RC10B6.1D/6.1-gearbox-configurations-04-2019.pdf)
- The B6.1 manual's chart gives an internal gear ratio of 2.60:1 — [AE B6.1 manual (search excerpt)](https://img2.associatedelectrics.com/pdf/cars_and_trucks/RC10B6.1/Factory_Lite/manual-RC10B6.1FL-90022.pdf)
- In the 4-gear box, the second idler "changes the direction of the whole drivetrain," which puts the motor on the opposite side from the 3-gear layout — [PetitRC: B6D build, gearbox](https://site.petitrc.com/setup/associated/setupb6/B6D_TonyPhalen_Build/4)
- Tamiya TT-01/TT-02 (forum): the spur gear is on the rear propeller joint, bevel ring gears are on the diffs, the internal ratio is 2.6, and final drive = spur/pinion × 2.6 — [RCTech TT-02 thread](https://www.rctech.net/forum/electric-road/700357-tamiya-tt02-thread-139-printthread.html)
- Traxxas TRX-4: a "shift-on-the-fly High-Low transmission" plus remote-locking diffs and portal axles — [Traxxas: trail tech](https://traxxas.com/news/trx4-bronco-trail-tech). The Sport variant is single-speed — [Traxxas TRX-4 crawler kit page (search excerpt)](https://traxxas.com/trx-4-crawler-kit-82216-4)
- Front-axle overdrive of 11%, 13% or 27% by changing axle gearing: "the front axle will spin its tires at 113rpm" when the rear turns at 100 rpm with 13% overdrive. Overdrive helps the front pull, but can make the rear skid in High and adds load and heat — [Traxxas: overdrive explained](https://traxxas.com/news/trx4-overdrive-explained)
- TRX-4M (1/18) 2-speed: a retailer gives low 32.7:1 and high 9.9:1 — [BeachRC](https://beachrc.com/traxxas-trx-4m-high-low-2-speed-transmission). The Traxxas instruction sheet gives 19.1:1 low and 5.8:1 high transmission ratios, with optional "trail" 16.6:1 and "crawl" 40.3:1 gear sets — [Traxxas TRX-4M gearing sheet (PDF)](https://astramodel.cz/manualy/K/KC24043-R01_TRX-4M%20Transmission%20Gearing%20Instruction%20Sheet-EN.pdf). The two sources conflict, possibly transmission-only versus overall ratio.

#### Slipper clutches and couplings
- The slipper clutch is built into the spur gear. Friction pads sit on the spur, and a spring and nut press on them. It slips when torque exceeds the set limit — [CompetitionX: slipper clutch explained](https://www.competitionx.com/?p=443)
- Two metal plates, one fixed to the spur gear and one to the drive, clamp a fibre or rubber pad. The spring-loaded nut adjusts it. Too loose, and heat "will melt the spur gear." Too tight, and the transmission can be damaged. Pad wear shifts the setting. Losi's Hydra-Drive instead couples through two impellers in sealed silicone oil, and some cars use a fully locked spur mount (attribution from search excerpt) — [RC Scrapyard: slipper clutch](https://www.rcscrapyard.net/slipper-clutch.htm)
- Traxxas's starting point: tighten the nut until the spring fully collapses (without overtightening), then back off per the instructions — [Traxxas: adjust slipper clutch](https://beta.traxxas.com/support/How-Adjust-Slipper-Clutch). HPI's rule: the slipper should slip just a little, so the spur can be turned very slowly — [HPI: slipper settings](https://www.hpiracing.com/en/slipper-clutch-settings)

#### Robot and worm gearboxes (Tamiya, via Pololu)
- The 70097 twin-motor gearbox builds as 58:1 or 203:1 (some listings say 204:1).
- The double gearbox offers 12.7, 38, 115 or 344:1, plus worm options of 101, 269 and 719:1.
- Another Tamiya gearbox offers 84, 216, 555.4 and 1428.2:1.

— [Pololu: Tamiya gearbox ratio comparison](https://www.pololu.com/docs/0J8); [Pololu: 70097 twin-motor gearbox](https://www.pololu.com/product/61)

### Inferences

#### Ratio formulas
- Final drive ratio = (z_spur/z_pinion) × i_internal, with i_internal = 2.6 in B6 and TT-02 examples.
- Crawler total = (z_spur/z_pinion) × i_transmission(gear) × i_ring&pinion × i_portal. For the TRX-4: 3.09 × ≈2.56 = 7.90 at the axle.
- Rollout per motor revolution = π·D_tire/total ratio.
- Overdrive percentage = (i_rear/i_front − 1) × 100.

#### Idlers
- Each external mesh reverses rotation. An idler changes centre distance and direction but not ratio.
- So a 3-gear box (top shaft → idler → diff) turns the diff the same way as the top shaft, and a 4-gear box (two idlers) reverses it. That moves the motor to the other side, as the cited build guide says.
- The 39T versus 26T idler choice trades centre distance for layout: laydown versus standup.
- Generator layout constraint: every mesh's centre distance a = m(z1 + z2)/2, and idler positions satisfy triangle constraints with the case walls.

#### Slipper sizing
T_slip ≈ n_faces · μ · F_spring · r_mean, with two faces on a spur-sandwich slipper. The spring rate and nut travel set F. Printed spurs need the pad contact on a steel or aluminium plate: heat at the slip interface is the documented failure (melted spur).

#### 2-speed construction
A layshaft with two gear pairs, and a sliding dog collar or shift fork on a hex or spline section of the output shaft, moved by a servo (TRX-4 style remote shift). Dog teeth need ramps or backlash for engagement. The dog profile is an OmiGears candidate: face dogs with 3 to 6 lugs.

#### 4WD centre gearbox
A spur on a centre diff or spool, with front and rear outdrives, either dogbone cups or yokes for U-joint shafts. Use a centre diff with oil (EuroRC weights) for buggies, and a spool or straight-through gearbox for crawlers.

#### Twin-motor and worm boxes
Two independent trains (skid-steer). A worm stage gives large single-stage ratios (Tamiya worm options 101:1 to 719:1 with spur stages). OmiGears already has worm geometry; the gearbox template needs housing bores, bearings and an output-shaft profile.

#### Generator parameter set (proposed)
layout {2WD 3-gear laydown/standup, 4-gear, 4WD centre, TT-style propshaft, crawler 1- or 2-speed, twin-motor, worm}; motor shaft {3.175 mm, 5 mm} and pinion fixing {set screw on flat, D plus clip}; pitch system {DP, module}; pinion and spur teeth; slipper {none, single, dual pads}, spring force, pad radius; idler count and teeth; internal ratio target; output interfaces (outdrive type, hex or spline size); shift mechanism (dog lug count, fork, servo mount); bearing sizes per shaft.

### Gaps
- Top-shaft and diff-gear tooth counts for B6, Losi and TLR gearboxes, and TT-02 ring and pinion counts, were not found; only idler counts and the 2.6:1 ratio.
- The TRX-4 1/10 high and low ratios were not found, and the TRX-4M figures conflict.
- Centrifugal 2-speeds (Traxxas Revo/E-Revo) and RC worm-drive transmissions were not researched.
- No source quantified slipper spring forces or pad friction coefficients.

## 7. Joints and interfaces between transmission, driveshafts and axles: which profiles slide and which lock (parameter sets)

### Takeaway
Every driveline link needs one element that articulates and one that changes length. In RC the length change comes from a dogbone sliding in its cup, a telescoping shaft (pins in sleeves, or a hex, square or spline in a tube), or a plunging tripod. Rotation is locked by profile (hex, square, D, double-D, spline or key) or by a cross pin. Set screws on round shafts are the weakest choice and are discouraged in robotics practice. For printed sliding fits, start at 0.15–0.25 mm radial clearance and calibrate.

### Cited Findings
- Telescoping crawler shafts: steel 5 mm shafts with aluminum sleeves holding the telescoping pins, compressed 61.5 mm and extended 84 mm (about 22 mm travel), with threaded cross pins M3×2.5×11 (SCX10) or M4×2.5×13 (SCX10 II) — [Active Powersports listing](https://www.activepowersports.com/hot-racing-heavy-duty-steel-scale-look-u-joints-shafts-for-scx10-ii-scxt37a02); [AMain listing](https://amainhobbies.com/hot-racing-axial-scx10-ii-heavy-duty-steel-scale-look-ujoints-shafts-hrascxt37a02/p650275). Steel crawler shafts reach 50° operating angle — [AMain: SSD00255](https://www.amainhobbies.com/ssd-rc-trx4-scx10-ii-scale-steel-short-front-driveshaft-ssd00255/p759744)
- Dogbones bind past a certain angle and can fall out. CVDs and U-joints don't fall out — [RCTech: CVDs vs universals](https://www.rctech.net/forum/nitro-off-road/829528-cvds-vs-universals.html)
- The tripod plunging joint gives up to 50 mm plunge at 26°; Rzeppa outboard joints are fixed — [Wikipedia: CV joint](https://en.wikipedia.org/wiki/Constant-velocity_joint)
- DIN 5480 standardizes involute "splines and spline joints" (30°, module 0.5–10) — [standards.ie: DIN 5480-1](https://shop.standards.ie/en-ie/standards/din-5480-1-e-2006-381666_saig_din_din_867576)
- In robotics practice, set screws are "generally discouraged," and 8 mm round shafts can't use them. Hex, REX (round plus hex), D and keyed outputs are offered instead — [Game Manual 0](https://game-manual-0.readthedocs.io/en/stable/docs/motor-guide/motor-hardware.html). The D-bore "Safe-D" pinion adds an E-clip as backup — [Horizon Hobby ARA311136](https://horizonhobby.com/product/pinion-gear-31t-mod1-safe-d5/ARA311136.html)
- Rounded-hex shafts (corners turned to a 13.75 mm circle on ½" hex) let a hex shaft run directly in round bearings — [REV](https://revrobotics.com/.5in-Rounded-Hex-Shafts)
- Printed clearance data points: 0.15 mm radial in a printed double-Cardan demonstrator — [MakerWorld](https://makerworld.com/models/2058446-double-cardan-joint-educational-model); test range 0.05–0.30 mm (radius difference) — [MakerWorld test card](https://makerworld.com/en/models/1067041-multi-tolerance-test-card); XY holes about 0.2 mm larger than desired (Oakland University guideline, via Sovol) — [Sovol](https://www.sovol3d.com/blogs/news/3d-printing-bearing-housings-how-to-design-and-fit-bearings-in-fdm-parts)
- Joint angles should match within 1° and never be below 0.5° (full-size practice) — [Spicer](https://spicerparts.com/node/202)

### Inferences

#### Profile behaviour (for choosing sliding vs locking joints)

| Profile | Torque by | Slides under torque? | Assembly symmetry (U-joint phasing risk) | Print notes |
|---|---|---|---|---|
| Round + set screw on flat | screw friction and flat | no (fixed) | n/a | weakest; avoid on printed hubs |
| D (one flat) | flat face | yes, loosely; load concentrates on the flat edge | 360°, keyed | good for printed hubs on metal D-shafts |
| Double-D | two flats | yes, balanced | 180°, always in phase | good printed telescoping profile |
| Hex | six faces | yes; self-centering | 60°, can assemble out of phase | prints well, especially as a vertical-axis hole |
| Square | four faces | yes; corner stress | 90°, can assemble fully out of phase | simple; round the corners |
| Spline (involute 30°) | many teeth | best under load | z-fold; add a master tooth | use m ≥ 1 for FDM |
| Key (DIN 6885) | key | yes, if feather-key fit | keyed | for steel shafts with printed hubs |
| Cross-pin | pin shear | no | 180° | the hole weakens the shaft; keep pin diameter about ≤ 0.3–0.4 × shaft diameter |

#### Telescoping rules (proposed)
- Engagement at full extension of at least 1.5–2 × profile across-flats.
- Travel = suspension-induced length change + 20% margin.
- Radial clearance 0.15–0.25 mm, printed on printed.
- A dry-lubricant-friendly material pair: steel or brass inner in a PETG or nylon outer.
- A key the profile so the yokes stay in phase.

#### Outdrive cup for dogbones and CVDs
Cup ID, slot count (2), slot width (pin + c), slot length (plunge), wall thickness, and the interface to the diff side gear (spline, hex or D with clip). Generate it as one component jointed to the diff's side gear, matching OmiGears' "separate components with joints" model.

#### Generator parameter sets (proposed)
- **Dogbone:** shaft diameter, length, end ball diameter, pin diameter and length, cup ID, slot width and length, mouth chamfer, β_max check, retention check at droop and bump.
- **CVD:** stub-axle ball diameter, cross pin, bone pin, slot geometry, retaining collar or set screw, β_max.
- **U-joint and DCJ:** as in Section 2.
- **Telescoping shaft:** profile, size, clearance, overlap, travel, phase key, end yokes.
- **Slip yoke:** internal spline or hex length, seal or boot groove.

### Gaps
- No measured friction or wear data comparing printed hex, square and spline telescoping joints under torque.
- No RC manufacturer dimensions for outdrive cups and slots.
- No source for typical engagement-length rules in RC telescoping shafts.

## 8. Bearings: standard sizes for RC and hobby builds, printed housings and press fits, retention, printed and BB bearings

### Takeaway
RC and printed builds draw on a small set of bearing sizes:
- **Miniature MR series:** MR52 2×5, MR63 3×6, MR74 4×7, MR85 5×8, MR105 5×10, MR115 5×11, MR128 8×12.
- **62x/68x/69x series:** 623 3×10×4, 624 4×13×5, 625 5×16×5, 626 6×19×6, 608 8×22×7, 688 8×16×5, 6800 10×19×5, 6900 10×22×6.

Shielded versions are often 0.5–1 mm wider than open ones. Printed housings need calibration because printed holes deviate by up to about 0.1 mm. Good starting points are about 0.05–0.10 mm interference per side, a 0.3–0.5 mm lead-in chamfer, and pockets printed with the axis vertical. Airsoft-BB printed bearings (actual ball size 5.94–5.95 mm) suit low-speed, moderate-load uses.

### Cited Findings

#### Standard sizes

| Bearing | Bore × OD × width (mm) | Source |
|---|---|---|
| MR52 | 2 × 5 × 2 open, 2.5 shielded | [SKDIN MR series](https://www.skdin.com/products/bearings/ball-bearings/deep-groove-ball-bearings/mr-series-miniature-bearings/) |
| MR63 | 3 × 6 × 2 open, 2.5 shielded | SKDIN; [NSK MR63MC3P6](https://www.nsk.com/engineering/mr63mc3p6-apn.html) confirms 3 × 6 × 2 |
| MR74 | 4 × 7 × 2 open, 2.5 sealed | SKDIN |
| MR85 | 5 × 8 × 2 open, 2.5 shielded | SKDIN |
| MR105 | 5 × 10 × 3 open, 4 shielded | SKDIN; [Misumi](https://my.misumi-ec.com/vona2/detail/221000531116/) gives 4 mm for MR105ZZ |
| MR128 | 8 × 12 × 3.5 | [Bambu Lab store listing](https://uk.store.bambulab.com/collections/top-selling-parts/products/micro-steel-deep-groove-ball-bearings) |
| MR115ZZ | 11 OD × 4 width (bore not legible in excerpt) | [SMB catalogue](https://old.albeco.com.pl/data/catalogueb/smb_katalog_glowny.pdf) |
| 623 | 3 × 10 × 4 | [igus dimension table](https://www.igus.co.uk/ball-bearings/wiki/ball-bearing-dimension-table) |
| 624 | 4 × 13 × 5 | igus |
| 625 | 5 × 16 × 5 | igus |
| 626 | 6 × 19 × 6 | igus |
| 688 | 8 × 16 × 5 | igus |
| 6800 | 10 × 19 × 5 | igus; [NSK single-row deep groove](https://www.nsk.com/engineering/products/bearings/ball-bearings/deep-groove-ball-bearings/single-row-deep-groove-ball-bearings.html) |
| 6900 | 10 × 22 × 6 | igus; NSK |
| 6700 | 10 × 15 × 3 (unlabelled column, uncertain) | [McMaster ultra-thin](https://www.mcmaster.com/products/ball-bearings/ultra-thin-ball-bearings-6) |
| 608 | 8 × 22 × 7, 0.3 mm corner radius (NMB) | [Sovol](https://www.sovol3d.com/blogs/news/3d-printing-bearing-housings-how-to-design-and-fit-bearings-in-fdm-parts) |
| 6001 | 12 × 28 × 8 | Sovol |
| 6002 | 15 × 32 × 9 | Sovol |
| 683 | 3 × 7 × 3 | [Instructables AWD car](https://www.instructables.com/3D-Printed-Remote-Controlled-2-speed-AWD-Car) |
| Axial part AXI237033 (same dimensions as a 6802; my identification) | 15 × 24 × 5 | [Walmart listing](https://www.walmart.com/ip/Axial-15-x-24-x-5mm-Ball-Bearing-2-AXI237033-Bearings-All/318906326) |

- Bearings are specified as ID × OD × width in mm — [MRO Supply: ball bearing size chart](https://mrosupply.com/blog/ball-bearings-size-chart). DIN 625 specifies dimensions and tolerances of radial deep-groove ball bearings — [DIN 625 listing (search excerpt)](https://din.de/en/wdc-beuth:din21:138667459)

#### Press fits in printed housings
- XY-plane holes print small, so make them about 0.2 mm larger than desired (Oakland University guideline). Start press fits at 0.05–0.10 mm interference per side and prove them with a coupon. Printed PLA deviates by up to about 0.12 mm (Wei et al., 2025), more than the target interference. Use a 0.3–0.5 mm mouth chamfer. A vertical pocket axis gives a continuous circle per layer; horizontal pockets are less round and need supports. Coupon: print stepped pockets in the same material, layer height and orientation. A good fit goes in with firm thumb pressure, needs a drift to remove, and spins without grit. Check the filament's heat deflection temperature against service temperature — [Sovol: bearing housings in FDM](https://www.sovol3d.com/blogs/news/3d-printing-bearing-housings-how-to-design-and-fit-bearings-in-fdm-parts)
- University of York measured data for a 26 mm Igus bearing pocket (ASA, Stratasys F170, 0.254 mm layers, horizontal):
  - Pocket 0.10 mm under nominal (25.9 mm): N7, pushed in by hand, ran freely.
  - 0.15 mm under: P7/N7, moderate force.
  - 0.20 mm under: P7, heavy force, noticeable extra drag.
  
  Pockets were slightly elliptical, and the seam changes the local diameter, so deburr it — [University of York: 3DP tolerances and fits](https://uoy.atlassian.net/wiki/spaces/TSS/pages/286918165/3DP+Tolerances+and+Fits)
- A 608 press-fit test model on Printables recommends a 22.2–22.3 mm hole for a 608 (22 mm OD), and warns that over-tight presses squeeze the outer ring — [Printables 608 sizer (fetch blocked; figure from search excerpt, attribution uncertain)](https://www.printables.com/model/264577-608-skateboard-bearing-sizer)

#### Speed limits of plain vs rolling joints (DIN 808 analogue)
Friction-bearing joints should give way to needle bearings above 1000 rpm; needle joints reach about 4000 rpm — [Elesa-Ganter DIN 808](https://www.elesa-ganter.com/siteassets/PDF/EN/DIN%20808.pdf)

#### Printed and BB bearings
- Real airsoft BBs measure 5.94–5.95 mm rather than 6 mm, and one designer scaled their model to 99.01% to suit (attribution from search excerpt) — [MakerWorld BB bearing](https://makerworld.com/en/models/485170)
- A 6812-size (60×78×10) printable bearing uses 6 mm BBs, with raceways sized so they roll freely. BBs vary, and higher-grade BBs give the best results — [Printables 1411581](https://www.printables.com/model/1411581-6812-60x78x10-mm-3d-printable-bearing-uses-6-mm-ai)
- Open Source Ecology lists a 6 mm-BB print-in-place bearing with the balls dropped in — [OSE wiki: 3D printed bearing](https://wiki.opensourceecology.org/wiki/3D_Printed_Bearing)
- A parametric hybrid radial/axial BB bearing exposes clearance as a parameter — [Printables 859778](https://www.printables.com/model/859778-hybrid-radialaxial-bearing-airsoft-bbs)
- BB bearings are "generally suitable for low speed, moderate load applications" (designer note via search excerpt) — [MakerWorld BB bearing](https://makerworld.com/en/models/485170)

### Inferences

#### Pocket sizing
- Pocket diameter = bearing OD + hole_comp − interference.
- hole_comp is a calibrated per-printer value, typically +0.1 to +0.3 mm on consumer FDM (Oakland's +0.2 mm). On an industrial machine like York's F170 it can be negative (nominal −0.10 mm already gave a hand-press fit).
- The generator should expose hole_comp and fit class {slip, push, press} rather than hard-coding a value. Suggested interference: push 0 to 0.05 mm per side, press 0.05–0.10 mm.
- A 0.3–0.5 mm entry chamfer, plus optional crush ribs (3 to 6 ribs, about 0.15 mm high) to tolerate printer variation. Crush ribs are a common practice but not sourced here.

#### Seats and retention
- A pocket floor or lip whose inner diameter clears the bearing's inner ring and shield, but still backs the outer ring: about OD − 1.0 to 1.5 mm for MR sizes and OD − 2 to 3 mm for 62x/68x/608. This is my rule; standard abutment dimensions were not retrieved.
- Retention by a printed lip on one side and, on the other, a screwed cap, a DIN 472 internal circlip groove (not covered here), or a snap ring.
- Shaft side: a shoulder plus a DIN 471/6799 clip or a spacer to the next part.

#### Housings
- **Pillow block:** base with two M3/M4 slots; bearing centre height; pocket printed vertical.
- **Flanged housing:** 2 or 3 bolt flange on a PCD.
- **Axle-tube end cap:** pocket plus clip.
- **Diff case end:** bearing seat on a case boss.
- All printed with the bearing axis vertical where possible. That follows Sovol's roundness note.

#### Plain vs rolling elements
- Printed bushings, or steel on PETG/nylon, are acceptable for slow pivots: steering, suspension arms, portal idlers in crawlers.
- Ball bearings are needed on shafts running at motor or spur speed and anywhere carrying gear separating forces. This parallels DIN 808's plain/needle threshold of about 1000 rpm, which is an analogy, not RC data.

#### BB bearings
- Design the raceways around the measured ball diameter (5.94–5.95 mm), and make clearance a parameter.
- Suited to large, slow bearings: turntables, steering columns, wheel bearings on slow crawlers. Not suited to transmission shafts.

#### Generator parameter set (proposed)
bearing catalogue entry (designation, d, D, B, open/shielded width, flange OD and thickness if flanged); fit class; hole_comp; interference; chamfer; crush ribs; lip inner diameter; retention type {lip, cap screws, circlip groove, snap}; housing type {pillow block, flange 2/3-bolt, boss in case, tube end}; base thickness and bolt size; print orientation hint.

### Gaps
- Flanged MF-series dimensions (flange OD and thickness) were not retrieved.
- Thrust bearing sizes used in RC (ball-diff and slipper thrust bearings) were not retrieved.
- RC "Tamiya-style" bearing codes (such as 850 and 1150) were not confirmed.
- The 6700 width conflicts: the only source read as 10×15×3, while other catalogues are commonly cited at 4 mm. Verify before use.
- The MR115 bore and the open-type MR128 width were not confirmed.
- ISO abutment shoulder dimensions were not collected.
- No measured load or life data for printed or BB bearings.
- The 22.2–22.3 mm 608 pocket figure could not be fetched to confirm its source page.
