# Hobbyist 3D-printed RC cars, trucks and crawlers: projects, conventions and failure modes (for a parametric RC-part generator)

Source access note: Printables, Thingiverse, MakerWorld, Cults3D, MyMiniFactory, Hackster.io and Arrmaforum returned HTTP 403 to the fetch tool in this session, and Instructables returned only page titles. Facts from those sites come from search-result snippets and are marked "(search snippet)". Facts marked "(fetched)", or carrying no marker, come from pages read in full: danielnoree.com, GitHub, Hackaday, hackaday.io, 3dsets.com, blog.prusa3d.com, notebookcheck.net, matterhackers.com, carlpaton.github.io, devilsu.github.io, forum.v1e.com, youmagine.com, unionfab.com, itkacher.com and magazine.raspberrypi.com. Today's date is 2026-11-28.

## Q1. Which printable RC vehicle projects are the most popular and best documented as of 2026?

### Takeaway
Three lines are the best documented. Daniel Norée's OpenRC (2012–c.2017; the Truggy passed 100,000 downloads by 2016) and Engineering Nonsense's Tarmo series (Tarmo3 2019, Tarmo4 2020, Tarmo5 December 2022) are free. 3DSets, a paid Czech studio, sells 1:8 models with build guides and shopping lists and is still releasing models (Model 23). Newer documented entrants are curv lab's WR1 (1/8 AWD rally, 2026) and MadBaxRC (1/18, 2025–26). Niche projects cover other scales: MyRCCar customizable 1/10 chassis and crawlers, zcar2 (1:28, Mini-Z compatible) and MRC24 (about 1/24 crawler). Large "maker" builds (a giant OpenRC F1, a 1/5 experimental car, Ivan Miranda's tanks) document failures rather than being reproducible kits.

### Cited Findings
**OpenRC (Daniel Norée), 2012 to about 2017, now dormant**
- Norée started the project in 2012 on a Thing-O-Matic. His second design was the OpenR/C Truggy, which had been "downloaded over 100,000 times" by Feb 19, 2016. The associated Google+ group had more than 5,000 members — [Hackaday tag page, "The OpenR/C Project" 2016-02-19 (fetched)](https://hackaday.com/tag/openrc)
- Norée's hardware page still lists suppliers for the OpenRC F1 (electronics and hardware kits at rcprinter.com and Banggood, sealed bearing kits, fastener kits, Tamiya F104 tires), the OpenRC Truggy (Hobby King electronics, Fast Eddy sealed bearing kit, a "168pcs" AliExpress fastener kit whose URL says 180 pcs, Conrad CVD shafts) and an OpenRC 220 FPV quad. It gives no 4WD buggy, touring or rally page — [danielnoree.com/openrc-electronics (fetched)](https://www.danielnoree.com/openrc-electronics)
- An OpenRC 1:10 4WD Touring Concept exists on MyMiniFactory (object 12626), but its details were not retrievable — [MyMiniFactory (search result)](https://www.myminifactory.com/object/3d-print-12626)
- Licenses: the OpenRC F1 on Printables and the OpenRC 1:10 4WD Truggy on Cults3D are listed as CC BY-SA — [Unionfab, Jan 2026 (fetched)](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts). The Truggy README says "released under the Creative Commons 3.0 License", © Daniel Norée — [GitHub mirror, bryancostanich/OpenRC (fetched)](https://github.com/bryancostanich/OpenRC/tree/master/Truggy)
- Community traffic moved to Maker Forums after Google+ closed. The F1 retrofit threads there were about 4,000 days old — [Maker Forums (search snippet)](https://forum.makerforums.info/t/retrofitted-the-car-with-some-tamiya-f104-parts-and-took-it-for-a-drive/69214)

**Tarmo (Engineering Nonsense / u/Krisshellman1), 2019 to 2022, community still active**
- Tarmo3 (Hackaday, Apr 9, 2019) was the third revision: a 4WD, double-wishbone car whose gearbox, differentials, driveshafts, arms and tie rods are printed in PLA. Files were on Thingiverse — [Hackaday 2019 (fetched)](https://hackaday.com/2019/04/09/nearly-entirely-3d-printed-rc-car-is-4wd-fun)
- Tarmo4 (Hackaday, Apr 9, 2020) took about one year of development. "Everything except the electronics, fasteners, tires, and shocks is plastic", and the gearbox and driveshafts are printed — [Hackaday tag page (fetched)](https://hackaday.com/tag/openrc). It was published on MyMiniFactory on 2020-04-07 with a printed gearbox base, a double-helix output gear, and both locked and open diff parts — [MyMiniFactory Tarmo4 (search snippet)](https://www.myminifactory.com/object/3d-print-116818)
- Tarmo5 is "the 5th version of my project to build a fast reliable RC car of mostly 3D printed parts". Its top speed is 40 MPH and its files are dated Dec 24, 2022 — [Printables 348623 (search snippet)](https://www.printables.com/model/348623-3d-printed-rc-car-tarmo5). The license is CC BY-NC-SA — [Unionfab (fetched)](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts); a "ccbyncsa" badge appears and archives were added 2025-07-09 — [YouMagine (fetched)](https://youmagine.com/designs/openrc-tarmo5)
- Tarmo5's ecosystem includes reinforcement remixes ("Tarmo5 MODS: reinforce all the frequently breaking parts", "Tarmo5 Beefed UP Parts", "Tarmo5 hop-up parts") — [Printables 424220](https://www.printables.com/model/424220-tarmo5-mods-reinforce-all-the-frequently-breaking-), [388932](https://www.printables.com/model/388932-tarmo5-beefed-up-parts), [423600](https://www.printables.com/model/423600-tarmo5-hop-up-parts) (titles from search results). A third party sells build kits — [rcprinter.com Tarmo5 Build Kits (search result)](https://rcprinter.com/products/tarmo5-build-kits). Independent build logs exist from 2024 — [carlpaton.github.io (fetched)](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/) and [devilsu.github.io (fetched)](https://devilsu.github.io/cool_stuff/tarmo5)

**3DSets (Czech studio; founders Jirka and Ondřej), about 2020 to present, commercial and active**
- The first model took over 1,500 hours of design. Buyers get STLs, a step-by-step guide and a shopping list, and updates are free. A set needs 3–4 kg of filament and up to two weeks of printing. A simpler free model is on PrusaPrinters — [Prusa blog, Jul 7, 2021 (fetched)](https://blog.prusa3d.com/3d-printed-off-road-rc-cars-by-3d-sets_56368/)
- The current catalog includes Model 23 Doppler / Doppler Eliminator, the Triton boats, Model 22 Mogster 4×4 Overland, Model 21 Mogster 6×6, Model 20 Mogster 4×4 Tipper, Model 19 Torq (1:8), Model 18 Reaper, Model 17 Sakura 240, Model 15 Max 4×4 (1/8), and Mini Truck and Mini 4×4 lines. Files are G-code for Prusa MK3 and Mini, 3MF, and STL. A quoted review cites "225 different printed pieces and 450 screws" for one model — [3dsets.com (fetched)](https://3dsets.com/)
- 3DMakerParts, which is not affiliated with 3DSets, sells hardware kits for 3DSets models such as Sakura and Landy — [West3D (search snippet)](https://west3d.com/products/3dsets-com-rc-vehicle-kits-by-3dmakerparts)

**Newer documented projects (2025–2026)**
- curv lab WR1 is a 1/8 AWD rally chassis rated beginner-level. Printing takes about 17 h and assembly about 1.5 h, with a 67-page guide. The files were free at first and now cost $35 — [Notebookcheck, 2026-03-11 (fetched)](https://www.notebookcheck.net/3D-printed-RC-car-chassis-Makers-develop-modular-diy-design.1248100.0.html)
- MadBaxRC is a 1/18 4×4 by Eugene Tkachenko, with STLs at $0.99 on sale. The same author ran a 1/5 experimental build in June 2025 — [itkacher.com (fetched)](https://itkacher.com/), [hackaday.io 203390 (fetched)](https://hackaday.io/project/203390-3d-printed-rc-car-1-5-scale)

**Other projects**
- Michael Rechtin's RC CyberTruck is on MakerWorld under CC BY-NC-SA. Kreato3D's "Street Basher" is 1:7 under CC BY-NC on Printables. Paid YouMagine designs include FV01 Formula 1, 3RONCO and Rippie 1:10 Tracked — [Unionfab (fetched)](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts)
- Rambros' "Dragon R1 open source RC car" (Printables) prints the chassis, body, steering and transmission, including a rear differential. Electronics, wheels, bearings and screws are bought — [Raspberry Pi / HackSpace magazine (fetched)](https://magazine.raspberrypi.com/articles/3d-printed-rc-car)

### Inferences
- "Most popular" in this hobby now means community ecosystems (remixes, hop-ups, kits, build logs) more than raw download counts. Tarmo5 has the largest free ecosystem seen here, and 3DSets is the reference for commercial completeness: guides, shopping lists, pre-sliced plates and hardware kits.
- OpenRC is historically the most-downloaded open project, but it is not maintained. Its value now is as a well-documented reference, with exact hardware lists for the F1 and Truggy.
- 1/8 is the dominant scale for fully printed off-road kits (all 3DSets cars, WR1), likely because bigger parts tolerate printed-plastic strength. Free high-speed printed cars cluster at 1/10.

### Gaps
- No download, like or make counts could be read from Printables, Thingiverse, MakerWorld or Cults3D (HTTP 403), so the popularity ranking rests on reported milestones and ecosystem size, not on numbers.
- I found no evidence of a Tarmo6 or of any official Tarmo update after Tarmo5. Whether the designer still maintains it is unconfirmed.
- 3DSets per-model hardware lists (bearings, screws) sit in its build guides, which were not accessible.

## Q2. Per-project specifications: scale, layout, diff, suspension, steering, bought hardware, electronics, materials, weak points, print orientation

### Takeaway
Printed RC designs fall into two families. Hybrids (OpenRC Truggy, MyRCCar, WR1, MadBaxRC) put bought CVDs, metal diffs and metal shafts where torsion is high. "All-printed" designs (OpenRC F1, Tarmo, 3DSets) print the gears, diffs, ball joints and even CV joints. The all-printed designs carry loads on unusually large thin-section bearings around fat printed shafts: 12x18x4 and 8x12x3.5 on the F1, 15x24x5 on Tarmo5, 10x15x4 on the Truggy and Tarmo-family BOMs. M3, or M4 at 1/10 high speed, is the near-universal fastener. A 12 mm hex is the 1/10 wheel interface.

### Cited Findings

#### OpenRC F1 (1/10, RWD pan-car style), Daniel Norée
- The scale is 1:10 — [YouMagine "OpenR/C 1:10 Formula 1 car" (search result)](https://youmagine.com/designs/openr-c-1-10-formula-1-car); [Unionfab (fetched)](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts)
- The complete bought-hardware totals in the official build guide are: bearings 2× 12x18x4 (rear axle) and 4× 8x12x3.5 (wheels); 32× M3x8 countersunk, 3× M3x8 round head, 3× M3x12 countersunk; 23× M3 nuts. The steering uses a printed servo saver (lower and upper parts) with 2 printed steering push pins, and an optional printed servo holder. The rear axle carries a printed spur gear. Rims are printed, and there is an optional rim for Tamiya F104 tires — [OpenRC F1 Build Guide (fetched)](https://danielnoree.com/openrc-f1-build-guide/)
- The F104 retrofit uses 4× 5x10x4 bearings in the front wheels. One builder used a 64P 23T pinion with a 93T spur. The stock Tamiya F104 runs a 540-J motor with a 17T pinion and 63T spur, plus a 6x110 mm rear shaft with a ball diff — [Maker Forums (search snippet)](https://forum.makerforums.info/t/retrofitted-the-car-with-some-tamiya-f104-parts-and-took-it-for-a-drive/69214). A community 1:18 version uses 6 bearings, 8x12x3.5 and 3x6x2.5 — [Printables 195183 (search snippet)](https://www.printables.com/model/195183-118-scale-openrc-f1-radio-controlled-car)
- Materials: "print everything in PLA except the tires which are done in a soft TPE such as NinjaFlex". The chassis plates are "the only ones I print with 3 perimeters or more and higher infill rate at about 35%". Other parts use 2 perimeters, 10–15% infill and 0.2 mm layers — [Build Guide (fetched)](https://danielnoree.com/openrc-f1-build-guide/)
- MatterHackers build (Alec Richter, Aug 9, 2017):
  - Nylon X was used for wear parts (spoilers, bottom panels). The upper and lower front "BOM" pieces were reprinted in PLA because Nylon X "is too flexible" and the part relies on PLA stiffness as a spring. After that reprint, rubber bands were unnecessary.
  - Rims can snap when tires are squeezed on.
  - M3 nuts press into inset slots and may need a hammer.
  - The steering-arm hole has to be drilled wider for the aluminium push-rod.
  - The motor gear and spur must be aligned.
  - Electronics have no screw-down points. — [MatterHackers (fetched)](https://matterhackers.com/articles/how-to-3d-print-and-build-an-rc-car)

#### OpenRC Truggy (1/10, 4WD shaft drive, 3 diffs), Daniel Norée
- Dimensions are 312 mm wide with a 280 mm wheelbase. The RTR weight is 2,100 g.
  - Chassis: the chassis plate is 2 pcs of printed ABS (a 1-pc version exists), and the top deck is 2 pcs of printed ABS.
  - Shocks: printed nylon OpenRC shocks.
  - Drivetrain: full-time shaft-drive 4WD with Reely CVD-cardan outer shafts (V23581L) and printed ABS "direct connection" centre shafts. The diffs are a printed ABS and nylon combo.
  - Gearing: diff pinion 16T and crown 40T front and rear, spur 65T, motor pinion 20T, listed "primary ratio 1:2.5".
  - Geometry: camber adjustable front and rear, caster 6.5° static, front toe adjustable.
  - Steering: a "centrally-positioned dual steering system without servo saver".
  - Running gear: HPI Firestorm body, Losi 320S Zombie Max tires, printed ABS rims.
  - Electronics: Turnigy Trackstar 3650 16T 4000 kV brushless motor, Trackstar 80A sensorless ESC, Turnigy 4000 mAh 2S 40C LiPo, HK GT-2 radio.
  - Bearings: "rubber-sealed high-speed", with sizes in BOM.md. — [GitHub README (fetched)](https://github.com/bryancostanich/OpenRC/tree/master/Truggy)
- Outer driveshafts are Conrad CVD 1:10, 118 mm (#231121). The front and rear diffs are printed (thing:79938), and the centre diff and centre shafts are printed (thing:42198) — [OpenRC Google Group setup thread (search snippet)](https://groups.google.com/g/openrc/c/5hMJhk7Auwc)
- In 2013 Norée gave early Truggy bearing counts as "10 pcs 4x10x15" for the drivetrain and "4pcs 4x6x12" for the steering — [OpenRC Google Group (search snippet)](https://groups.google.com/g/openrc/c/0nGBjXd876c)
- A community "OpenRC Truggy – metal driveline remix" exists — [Thingiverse 631901 (title from search)](https://www.thingiverse.com/thing:631901)

#### Tarmo3 / Tarmo4 (4WD, printed gearbox and diffs), Engineering Nonsense
- Tarmo3: 4WD with double-wishbone suspension. The gearbox, differentials, driveshafts, arms and tie rods are printed in PLA. Commenters said heat "absolutely destroys PLA gears", called the gears consumables lasting a few hours, and noted the gearbox was grease-filled and suggested PTFE lube — [Hackaday 2019 (fetched)](https://hackaday.com/2019/04/09/nearly-entirely-3d-printed-rc-car-is-4wd-fun)
- Tarmo4 files include a gearbox base, a "double-helix output gear", a diff gearbox, a diff box lid, and both locked and open diff parts — [MyMiniFactory (search snippet)](https://www.myminifactory.com/object/3d-print-116818). The designer was unhappy with commercial tires — [Hackaday 2020 via tag page (fetched)](https://hackaday.com/tag/openrc)

#### Tarmo5 (2WD, about 60 km/h / 40 mph; no source states a scale, but its 100–120 mm OD wheels suggest a 1/10-class car), Engineering Nonsense
- Layout: 2WD, described as a "fast street/drift car" at about 60 km/h. The reviewer says "such speeds demand an ESC with gyro" — [V1E forum review (fetched)](https://forum.v1e.com/t/3d-printed-rc-cars-a-double-review-of-3dsets-and-tarmo5/44104). Another source describes it as a "two wheel drive street and rally style chassis" — [UpsideParts (search snippet)](https://www.upsideparts.com/post/seven-ways-3d-printed-rc-cars-move-from-idea-to-track)
- The file list has 36 STLs.
  - Chassis: battery clip B08-T, bumper B07-T, centre chassis, chassis D01A and D01B, end chassis, front and rear A and B plates (B10-T to B13-T), gearbox B02, gearbox lid, motor mount B09.
  - Drivetrain: CV cage, CV gear housing, CV inner race, CV wheel housing, front axle, front wheel spacer, main gear, main gear hub, pinion gear, torque damper V3 (C05-T).
  - Suspension: control arm, front bearing hubs, front suspension mount, rear bearing hub, shock mount, steering arms A07/A08, steering bar A09, steering link A10.
  - Stated materials: PLA and "Cheetah TPU" — [YouMagine (fetched)](https://youmagine.com/designs/openrc-tarmo5)
- carlpaton.github.io build log (Jun 2024):
  - Motor: D3542 1450 kV outrunner ("meant for a plane"). ESC: Hobbywing 10BL120 sensored 120A, rated 2–3S ("need to find a 4s"). Servo: PDI-6221MG 20 kg digital. Radio: FS-GT2B or GT3B.
  - Wheels: 100/120 mm OD with 12 mm hex. Hub drivers: M4x35 hex-head screws ×4.
  - Shocks: 80 mm oil dampers.
  - CV joints use 6 mm steel balls ×18. The main gear adaptor has a 5 mm ID and 11 mm OD.
  - Bearings: 6802RS 15x24x5. Threaded rod: M3x350 ×3. Grease: Super Lube PTFE.
  - Fasteners: M3 cap screws (×6 8 mm, ×5 12 mm, ×9 16 mm), M3 nylock ×7; M4 cap screws (×6 12 mm, ×23 20 mm, ×24 40 mm), M4 nylock ×5, M4 washers ×5.
  - Materials: PLA body; ABS shock risers, control arms and gears; TPU 95A "shafts, bumpers, connectors" — [carlpaton (fetched)](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/)
- devilsu.github.io build log:
  - Bearings: 7× 15x24x5 (2 rear wheels, 2 gearbox, 1 motor, 2 front wheels).
  - Rod and fasteners: M3x350 threaded rod ×2, M4x35 hex bolts, the motor fixed with 4× M3x8.
  - Running gear: 80 mm rear shocks, 100 mm OD wheels.
  - Problems:
    - The left steering link broke.
    - Steering bar A09 bends when joined to the steering arms, so the builder added an M3 nut as a spacer.
    - Part C10 printed at the wrong size and had to be reprinted.
    - C01 and C02 look alike and are easy to confuse.
    - The BOM omits 4 M4 washers.
    - M4x40 screws were used where 45 mm was wanted. — [devilsu (fetched)](https://devilsu.github.io/cool_stuff/tarmo5)
- A Tarmo5-linked BOM draft lists 20× 10x15x4 bearings for "all axles except the differentials" and 4× 15x24x5 for the differentials — [Google Doc (search snippet)](https://docs.google.com/document/d/1hfrpDU1DQm6QKrioJsxxcMdq8ormYTlwAHaiswDuSHI/export?format=pdf). This conflicts with the two build logs above, which list only 15x24x5.
- Review: "the tolerances are not good, a lot of slack in the joints". The reviewer swapped the spur main gears for herringbone, which "decreased noise and wear and helped the gear stay more in line" — [V1E (fetched)](https://forum.v1e.com/t/3d-printed-rc-cars-a-double-review-of-3dsets-and-tarmo5/44104)

#### 3DSets Model 8 Buggster (1:8 buggy, RWD, belt drive)
- Size: 51.0 × 24.5 × 22.5 cm. Weight: 3 kg (2.7 kg of filament). 160 printed parts, $40.
  - Drivetrain: RWD on the "3D Sets BeltDrive" timing belts. The open differential is printed and integrated into the belt pulley, runs on standard bearings and uses no metal shafts. Brushed or brushless motors both work.
  - Suspension: front independent double wishbone with printed ball joints, designed for 50–65 mm short-travel shocks.
  - Bought parts: bearings, screws, nuts, rubber tires and shocks. The battery box has rotary locks.
  - Materials: PLA plus PC Blend for specific parts. Printing takes 16 days (about 10 days continuous). The minimum bed is 18×18 cm, with STLs also for 20×20 cm beds.
  - Robustness: metal nuts are embedded in stressed or repeatedly disassembled joints, the front axle is optimized for impact, and the windscreen frame is replaceable because it "can break in rollovers" — [3dsets.com Buggster (fetched)](https://3dsets.com/product/model-8-buggster/)

#### 3DSets Model 20 Mogster 4×4 Tipper (1:8 truck, portal axles)
- Size: 50.8 × 27.5 × 28 cm. Weight: 4.5 kg with battery (3.2 kg of filament). 266 parts, $59.
  - Layout: body-on-frame with portal axles, and a transfer case plus portal gears for high reduction.
  - v1.0.3 added a portal-gearbox variant with a TPU seal insert and reinforced the "Portal Gear 13T" wheel shaft. v1.0.1 added a narrow inner portal wheel for 45 mm tires and a beadlock wheel. M3x6 screws are used.
  - Printing: PLA, 9 d 9 h on an MK4, on an 18×18×18 cm bed. Soldering is required and no glue is used — [3dsets.com Mogster (fetched)](https://3dsets.com/product/model-20-mogster-4x4-tipper/)

#### 3DSets Bamboo 4×4 (crawler) and the 3DSets approach in general
- The Bamboo is PLA "plus a few parts of PC". Its open diff "had some issues". Fits and tolerances are "amazing", but tipping over "can break stuff, even at low speeds", and constant reprinting is "annoying". It cost about $50. The reviewer prefers the Buggy, Sakura and sports models, which have "belted gears and brushless" — [V1E (fetched)](https://forum.v1e.com/t/3d-printed-rc-cars-a-double-review-of-3dsets-and-tarmo5/44104)
- Gearbox gears and ball joints are printed and assembly is screw-only. The body is PLA and tires are bought ("flexible filaments are tricky ... inferior"). A DC motor is used. Models are designed on the Prusa i3 MK3S — [Prusa blog (fetched)](https://blog.prusa3d.com/3d-printed-off-road-rc-cars-by-3d-sets_56368/). The Landy 4×4 is about 45 cm long (1:8) — [Fillamentum (search snippet)](https://fillamentum.com/blogs/projects-blog/rc-car-landy-4x4-by-3dsets/)

#### curv lab WR1 (1/8 AWD rally, 2026)
- Early steel ball bearings "wore down or destroyed the softer plastic bearing mounts", and the fix was off-the-shelf steel parts. GPM metal differentials replaced the stressed plastic ones. Drive shafts snapped in torsion, and reprinting them in a longitudinal orientation "greatly improved strength". Early suspension geometry was poor. Suspension mounts are replaceable without reprinting the chassis. The main material is PETG — [Notebookcheck (fetched)](https://www.notebookcheck.net/3D-printed-RC-car-chassis-Makers-develop-modular-diy-design.1248100.0.html)

#### MadBaxRC (1/18 4×4) and the 1/5 experiment, Eugene Tkachenko
- MadBaxRC 1/18: 4×4 with independent suspension and "metal shafts and bearings". MG90S servo, brushed 550 motor, 3S LiPo up to 110×35×25 mm. Up to 35 km/h and 30+ min. PETG or nylon for arms, drive parts and gears; PLA for cosmetic parts — [itkacher.com (fetched)](https://itkacher.com/)
- 1/5 experimental car (Jun 2025): 775 brushed motor at 45°, 6S LiPo, an IBT-4 H-bridge that "failed twice", TPU stacked-disk springs with ball joints, and TPU airless tires (about 1 day to print each). Failures are listed under Q4 — [hackaday.io 203390 (fetched)](https://hackaday.io/project/203390-3d-printed-rc-car-1-5-scale)

#### zcar2, "Fully Printed 1:28 RC Car Chassis (Mini-Z compatible)", AlexY / alexyu132
- 1:28 with a 90 mm wheelbase (Mini-Z M shells; checked with the Kyosho MZQ101 AE86).
  - Drivetrain: 4WD with printed U-joints and no diffs, mid-mounted battery and motor for about 50/50 weight.
  - Suspension: independent sliding, with 4 springs of about 4 mm OD × 4 mm ("softer is better"; cut multicolour pen springs work).
  - Steering: parallel geometry for drifting, GH-S37D 3.7 g servo.
  - Hardware: 8× MR105 bearings; M3 button heads only (8× M3x10, 7× M3x8, 1× M3x12, 1× M3x18) with 17× M3 lock nuts.
  - Electronics: 130 brushed motor with a 2S brushed ESC, Venom Fly 300 mAh 2S, Flysky GR3E receiver with its case removed.
  - Tires: printed TPU.
  - License: GPL-3.0 on GitHub (76 stars, 9 forks) — [GitHub zcar2 (fetched)](https://github.com/alexyu132/zcar2). Unionfab lists the Printables version as GNU GPL v2 — [Unionfab (fetched)](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts)
- The Printables listing recommends ABS or PETG and links a RWD version — [Printables 165280 (search snippet)](https://www.printables.com/model/165280-fully-printed-128-rc-car-chassis-mini-z-compatible)

#### MRC24 (about 1/24 micro rock crawler)
- A hub motor drives each wheel. The chassis and both axles are printed, with a shock-and-linkage articulation. The BOM includes a 2S LiPo, an XT30 connector, a velcro strap and 4× MR63ZZ bearings — [Instructables (search snippet)](https://www.instructables.com/MRC24-3d-Printed-Micro-RC-Rock-Crawler), [MakerWorld 2175320 (search snippet)](https://makerworld.com/models/2175320), [Hackster news (search snippet)](https://www.hackster.io/news/mrc24-3d-printed-micro-rock-crawler-e340b55e966f)
- The MicroRunner T SCX24 kit is printed except for the chassis rails and hardware, and uses standard SCX24/AX24 parts. The seller warns it "will warp if left exposed to heat or sunlight" and is more brittle than moulded plastic — [Etsy (search snippet)](https://www.etsy.com/listing/4533095919)

#### MyRCCar (MyMiniFactory, customizable 1/10 chassis family)
- Mr. Crawley Basic is a 1/10 crawler with a wheelbase customizable from 253 to 313 mm ("313 mm as the market standard"). Mr. Crawley Complete adds portal axles and a printed gearbox, fits where an Axial SCX10 chassis fits, and uses bought metal-geared diffs and shafts, which the designer calls "quite more reliable than a fully 3D printed" design — [MyMiniFactory 414150](https://www.myminifactory.com/object/3d-print-414150), [414161 (search snippets)](https://www.myminifactory.com/object/3d-print-414161)
- MTC monster/crawler chassis: wheelbase configurable from 270 to 330 mm "by moving the front or rear platform and bars". The FJ Cruiser body needs 270/280 mm and the Pickup 290 mm. The transmission is shared with the OBTS (on-road, buggy, truggy, SCT) chassis — [STLFinder (search snippet)](https://www.stlfinder.com/model/myrccar-1-10-monster-crawler-chassis-with-configurable-270-to-330mm-wheelbase-qe7IKeB0/2048200), [MyMiniFactory 79883 (search result)](https://www.myminifactory.com/object/3d-print-79883). The MTC portal axles add 13 mm of clearance — [MyMiniFactory 229310 (search snippet)](https://www.myminifactory.com/object/3d-print-229310). The OBTS combo includes "Wheels, HEX, and Motor Pinions" — [MyMiniFactory 414197 (search result title)](https://www.myminifactory.com/object/3d-print-414197)

#### Drift cars
- Max Imagination's 3D-printed drift car with smoke is 4WD ("easier to control at this scale than RWD"), brushless, with printed gears and universal-joint axles, an Arduino-based radio and humidifier smoke. A commenter says it is not open source — [Hackaday 2024-07-25 (fetched)](https://hackaday.com/2024/07/25/3d-printed-rc-drift-car-comes-with-smoke-effects)
- 1/10 RWD drift chassis: a remix of DarkDragonWing's design, updated March 2023 — [Printables 430849 (search snippet)](https://printables.com/model/430849-110-rc-drift-chassis-rwd). A 1/24–1/25 RWD kit has an adjustable 98–114 mm wheelbase, with short-wheelbase parts (90–106 mm) and reinforced rear hubs added later — [CGTrader (search snippet)](https://www.cgtrader.com/3d-print-models/hobby-diy/other/rwd-drift-chassis-kit). There are also TT-01 and TT-02 RWD conversion kits; the TT-02 kit costs $9.90 — [CGTrader TT02 (search snippet)](https://cgtrader.com/3d-print-models/hobby-diy/automotive/tamiya-tt02-rwd-drift-car-conversion-kit)

#### Speed and large builds
- Jinan's RWD speed car hit 66 km/h (41 mph). It has a front double wishbone and two 5.2 Ah packs mounted low, and its gears were "designed from gear-geometry math, then generated with a built-in CAD tool". Iteration focused on driveshafts and links that fail at speed — [Hackaday 2023-09-13 (fetched)](https://hackaday.com/2023/09/13/3d-printed-rc-car-is-geared-for-speed/)
- Joel Telling's scaled-up OpenRC F1 used about 47 lb (21 kg) of PLA and printed bushings with graphite instead of bearings. It failed within seconds: lateral force from the drive-belt tension overwhelmed the printed axle bushing, and the suggested fix was to add a bearing — [Hackaday 2018-12-25 via tag page (fetched)](https://hackaday.com/tag/openrc)
- Ivan Miranda's large printed vehicles are tanks, not cars. His rideable tank moved from brushless motors with VESCs to an ODrive controller — [Hackster news (search snippet)](https://www.hackster.io/news/ivan-miranda-s-giant-3d-printed-tank-is-now-drivable-73e3bfaa61c7)
- Michael Rechtin's CyberTruck reportedly uses "tear-resistant filaments such as carbon fiber nylon", and Rechtin said PLA would also suffice — [3printr (search snippet)](https://www.3printr.com/youtuber-3d-prints-teslas-cybertruck-as-a-model-car-and-publishes-3d-model-files-0568011/)
- A 2-speed AWD Instructables car uses mostly 683 (3x7x3) bearings plus 605, 608, 6802 and 6804 sizes — [Instructables (search snippet)](https://www.instructables.com/3D-Printed-Remote-Controlled-2-speed-AWD-Car)

### Inferences
- The 2013 Truggy bearings "4x10x15" and "4x6x12" are very likely 10x15x4 and 6x12x4 written width-first. That would make the Truggy, the F1 (12x18x4 is the 6701 size, 8x12x3.5 is MR128) and the Tarmo family (15x24x5 is 6802, 10x15x4 is 6700) all users of thin-section, large-bore bearings that let a printed shaft be 8–15 mm thick. A generator should offer bearing seats from a catalogue that includes these sizes as well as the commercial 5x10x4 (MR105), 5x11x4, 3x6x2.5 (MR63) and 8x16x5.
- The F1 front "BOM" (Swedish *bom* = beam) seems to be a printed flexure beam that acts as the spring, since MatterHackers says it relies on PLA stiffness and rubber bands became unnecessary. Printed flexure springs are a recurring idea; the 1/5 build's stacked TPU disks are another.
- Tarmo5's TPU-suffixed parts (-T: bumper, battery clip, chassis plates, torque damper C05-T) suggest a convention of compliant TPU couplings in the drivetrain to absorb shock loads. The "TPU shafts" in the carlpaton list are probably the torque damper. This is an inference, not confirmed.
- The Tarmo5 file list has no diff parts (main gear, pinion and CV parts only), so it may run a spool or locked rear. This is unconfirmed (see Gaps).
- Truggy overall reduction: 65/20 × 40/16 = 3.25 × 2.5 = 8.125:1 (computed from the README's tooth counts).
- Chassis are routinely split to fit 180–200 mm beds: the Truggy chassis plate is 2 pcs, Tarmo5 has D01A/D01B, and 3DSets targets 18×18 cm. A chassis generator should split parts at a bed-size parameter with screw-joined laps.

### Gaps
- Not found: the OpenRC F1 motor, ESC, servo and battery, the F1 printed spur and pinion pitch, and its rear "diff". The rear is a single printed axle with a spur, which implies a spool, but that is unconfirmed.
- The Truggy BOM.md (bearing sizes and counts) was not opened, and the printed-diff spider gear count was not found for any project.
- Tarmo5 diff type, bearing count and printed gear module were not confirmed by an official source. The Google Doc BOM conflicts with the build logs.
- 3DSets hardware lists (bearing sizes, screw sizes) and electronics recommendations are not public on the product pages.
- No primary source was reachable for printed-crawler projects with detailed 4-link geometry (MyRCCar, M.O.A.W., 3DSets Bamboo). The Instructables bodies did not load.

## Q3. Which hardware conventions recur across projects?

### Takeaway
The recurring vocabulary is consistent. M3 is the default screw, with M4 on 1/10 high-speed cars. Nylock and lock nuts or embedded metal nuts are used rather than threads in plastic. The 1/10 wheel interface is a 12 mm hex with a 2×10 mm pin. Commercial wheel bearings are 5x10x4 or 5x11x4, while printed designs use large-bore thin-section bearings. Batteries are 2S LiPo (3S for small brushed-550 cars, 6S at 1/5). Servos run from 3.7 g micro through MG90S to 20 kg standard. Gear pitch follows the scale: 48P at 1/10, Mod 1 at 1/8, Mod 0.6 or 0.4 for Tamiya.

### Cited Findings
- **Bearing notation and 1/10 norms:** sizes are given as ID x OD x width. 1/10 touring and drift wheels usually run 5x10x4 or 5x11x4, steering 5x8x2.5, differentials 10x15x4, and spur gears 5x10x4 or 6x10x3 — [Hearns Hobbies (search snippet)](https://www.hearnshobbies.com/blogs/radio-control/what-those-numbers-on-rc-bearings-mean-and-when-size-matters), [Fast Eddy Bearings (search snippet)](https://www.fasteddybearings.com/blogs/news/bearing-sizes-explained-understanding-rc-bearing-measurements). An Axial SMT10 kit includes 5x10x4, 5x11x4, 8x16x5 and 10x15x4 — [RCScrewZ kit listing (search snippet)](https://www.walmart.com/ip/RCScrewZ-Rubber-Shielded-Bearing-Kit-axi024r-for-Axial-SMT10-Grave-Digger-90055-PRO/600129687)
- **Bearings in printed projects:**
  - OpenRC F1: 12x18x4 and 8x12x3.5 — [Build Guide](https://danielnoree.com/openrc-f1-build-guide/)
  - Tarmo5: 6802RS 15x24x5 — [carlpaton](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/)
  - Tarmo-linked BOM: 10x15x4 and 15x24x5 — [Google Doc (search snippet)](https://docs.google.com/document/d/1hfrpDU1DQm6QKrioJsxxcMdq8ormYTlwAHaiswDuSHI/export?format=pdf)
  - E-basher v1.1 2WD buggy deck: 10x15x4 ×6 plus 2 in the steering, M4 ball-joint ends, threaded shafts and cube magnets — [Google Slides (search snippet)](https://docs.google.com/presentation/d/1rrtVThEx6LWFzeDwkHBo9W17x2wmSfqCPiIUOTHYJQ0/htmlpresent)
  - Minis: MR105 in zcar2 — [GitHub](https://github.com/alexyu132/zcar2); MR63ZZ in MRC24 — [Instructables (search snippet)](https://www.instructables.com/MRC24-3d-Printed-Micro-RC-Rock-Crawler); 3x6x2.5 and 8x12x3.5 in the 1:18 F1 — [Printables 195183 (search snippet)](https://www.printables.com/model/195183-118-scale-openrc-f1-radio-controlled-car)
- **Wheel hex:** the 12 mm hex is secured with "standard 2x10 mm" drive pins marketed for 1/10 — [Atrek drive pins (search snippet)](https://www.jbhifi.com.au/products/atrek-2x10mm-drive-pins-10pcs), [Atrek 12 mm hexes with pins](https://www.jbhifi.com.au/products/atrek-metal-12mm-wheel-hexes-with-drive-pins-8pcs). Tarmo5 uses a 12 mm rim drive hex — [carlpaton](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/). Printable 12 mm hex hubs for Traxxas exist — [Printables 264636 (search result)](https://www.printables.com/model/264636-12mm-hex-wheel-hubs-for-traxxas). One buyer reports that the pin holes in an aftermarket axle and nut set do not line up — [eBay (search snippet)](https://www.ebay.com/p/24019037033)
- **Screws:**
  - OpenRC F1: only M3 (38 screws, 23 nuts) — [Build Guide](https://danielnoree.com/openrc-f1-build-guide/)
  - zcar2: only M3 button heads, with 17 lock nuts — [GitHub](https://github.com/alexyu132/zcar2)
  - Mogster: M3x6 — [3dsets](https://3dsets.com/product/model-20-mogster-4x4-tipper/)
  - Tarmo5: mostly M4 (M4x20 ×23, M4x40 ×24), M3x350 threaded rod as stock for pins, and nylock nuts — [carlpaton](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/)
  - 3DSets embeds metal nuts in stressed or repeatedly opened joints — [Buggster](https://3dsets.com/product/model-8-buggster/)
  - OpenRC uses press-fit inset M3 nuts — [MatterHackers](https://matterhackers.com/articles/how-to-3d-print-and-build-an-rc-car)
- **Pinion and spur pitch:**
  - 48P is common in 1/10 touring cars and off-road. Mod 1 is "standard for 1/8" and common on large bashers. Mod 0.8 ≈ 32P, and 0.8 module appears on some 1/8 buggies. Tamiya uses 0.6 module, which is "actually standard 42.3 pitch". Pinion and spur must match — [CompetitionX (search snippet)](https://www.competitionx.com/?p=9089), [RCTalk (search snippet)](https://www.rctalk.com/forum/threads/is-there-a-difference-between-mod-1-pinion-and-a-48p-pinion.133259/), [Robinson Racing 0.6 mod (search snippet)](https://hobbyking.com/robinson-racing-steel-pinion-gear-48-pitch-metric-6-module-14t.html), [Tamiya USA (search snippet)](https://www.tamiyausa.com/shop/spare-parts/rc-av-pinion-set-2223t/)
  - The Tamiya F1 spur set is 0.4 module 93/104T — [Tamiya USA (search result)](https://www.tamiyausa.com/shop/option-parts/rc-spur-gear-set-93104t-04/)
- **Driveshafts:**
  - OpenRC Truggy: bought 1:10 CVD, 118 mm (Conrad / Reely V23581L) — [Google Group (search snippet)](https://groups.google.com/g/openrc/c/5hMJhk7Auwc), [GitHub](https://github.com/bryancostanich/OpenRC/tree/master/Truggy)
  - Tarmo5: printed CV joints with 6 mm steel balls (×18) — [carlpaton](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/)
  - Printed U-joints in zcar2 — [GitHub](https://github.com/alexyu132/zcar2) and in Max Imagination's drift car — [Hackaday](https://hackaday.com/2024/07/25/3d-printed-rc-drift-car-comes-with-smoke-effects)
- **Shocks:** Tarmo5 80 mm oil shocks — [carlpaton](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/); Buggster front 50–65 mm — [3dsets](https://3dsets.com/product/model-8-buggster/); printed nylon shocks on the Truggy — [GitHub](https://github.com/bryancostanich/OpenRC/tree/master/Truggy); 4 mm × 4 mm springs on the 1:28 sliding pillar — [zcar2](https://github.com/alexyu132/zcar2)
- **Servos:** GH-S37D 3.7 g (1:28) — [zcar2](https://github.com/alexyu132/zcar2); MG90S (1/18) — [itkacher](https://itkacher.com/); PDI-6221MG 20 kg (Tarmo5) — [carlpaton](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/)
- **Motors and batteries:**
  - 130 brushed with 2S 300 mAh (1:28) — [zcar2](https://github.com/alexyu132/zcar2)
  - 550 brushed with 3S, pack up to 110×35×25 mm (1/18) — [itkacher](https://itkacher.com/)
  - 3650 4000 kV with 2S 4000 mAh (1/10 truggy) — [GitHub](https://github.com/bryancostanich/OpenRC/tree/master/Truggy)
  - D3542 1450 kV outrunner with a 120A 2–3S ESC (Tarmo5) — [carlpaton](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/)
  - 775 brushed with 6S (1/5) — [hackaday.io](https://hackaday.io/project/203390-3d-printed-rc-car-1-5-scale)
  - Hub motors with 2S and XT30 (1/24 crawler) — [Instructables (search snippet)](https://www.instructables.com/MRC24-3d-Printed-Micro-RC-Rock-Crawler)
- **Wheelbases:**
  - 280 mm: OpenRC Truggy — [GitHub](https://github.com/bryancostanich/OpenRC/tree/master/Truggy)
  - 313 mm: crawler "market standard" (SCX10-fit), range 253–313 mm — [MyMiniFactory (search snippet)](https://www.myminifactory.com/object/3d-print-414150)
  - 270–330 mm: MTC — [STLFinder (search snippet)](https://www.stlfinder.com/model/myrccar-1-10-monster-crawler-chassis-with-configurable-270-to-330mm-wheelbase-qe7IKeB0/2048200)
  - 90 mm: Mini-Z M — [zcar2](https://github.com/alexyu132/zcar2)
  - 98–114 mm and 90–106 mm: 1/24 drift — [CGTrader (search snippet)](https://www.cgtrader.com/3d-print-models/hobby-diy/other/rwd-drift-chassis-kit)
- **Tire and wheel standards seen:**
  - Tamiya F104 (F1) — [Build Guide](https://danielnoree.com/openrc-f1-build-guide/)
  - Losi 320S Zombie Max (Truggy) — [GitHub](https://github.com/bryancostanich/OpenRC/tree/master/Truggy)
  - 100/120 mm OD (Tarmo5) — [carlpaton](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/)
  - 45 mm-wide tires on the Mogster's narrow portal wheel — [3dsets](https://3dsets.com/product/model-20-mogster-4x4-tipper/)
  - Beadlock insert sizes 1.0", 1.55", 1.9", 2.2" — [MakerWorld (search snippet)](https://makerworld.com/models/1462743)

### Inferences
- Module equivalents for a gear generator, computed as module = 25.4 / DP: 48P = 0.529 module, 32P = 0.794 module, 64P = 0.397 module. Tamiya 0.6 = 42.3 DP. A generator that pairs a printed spur with a bought pinion must offer DP values (48P, 32P, 64P) next to modules (0.4, 0.5, 0.6, 0.8, 1.0). Inch-pitch pinions are not exactly metric.
- Standard part interfaces worth generating natively:
  - 12 mm hex hub with a 2 mm cross-pin and a nut or flange option
  - bearing seats for MR63, MR105, MR128, 6700, 6701, 6802, 5x11x4 and 8x16x5
  - M3/M4 clearance holes, counterbores and countersinks, plus nut traps for hex nuts and nylock
  - threaded-rod hinge pins (M3 cut from stock)
  - servo mounts for 3.7 g micro, 9 g (MG90S) and standard 20 kg
  - CVD or dogbone ends to fit bought 1:10 CVDs, or printed CV joints with steel balls
- The 5 mm ID gear adaptor on Tarmo5 implies the 3542 outrunner has a 5 mm shaft, so the generator needs a "motor shaft bore" parameter. Common values are 3.175 mm for 540/3650 cans and 5 mm for 3542 and 1/8 motors. This is general knowledge, not sourced here.

### Gaps
- No source settled whether the 2 mm or the 2.5 mm pin dominates per brand (Traxxas, Associated, Tamiya), or the 17 mm hex and pin norms for 1/8.
- Dogbone and CVD standard lengths and diameters beyond the 118 mm Conrad CVD, and standard shock dimensions by class (eye-to-eye lengths, shaft diameters), were not found.
- Battery tray standards (2S shorty versus full-size LiPo dimensions, 18650 packs, NiMH stick packs) were not found in project sources. Only MadBaxRC gives a maximum pack size.

## Q4. What fails or wears on printed RC cars, and what design changes fixed it?

### Takeaway
The dominant failures are drivetrain-related: gears and diffs melt (PLA) or strip, shafts snap in torsion, and printed bushings or bearing seats wear. Next come impact breaks (arms splitting along layers, rollover damage to steering links, windscreens and frames), then slop in printed joints and stripped screw holes. The fixes repeat across projects: metal diffs and shafts or bought CVDs, nylon or PETG instead of PLA, herringbone gears, real bearings, shafts printed lying down, arms printed flat with more walls and infill, embedded nuts or lock nuts, and replaceable sacrificial parts.

### Cited Findings
- **Heat in printed diffs and gears:**
  - PLA "melted within about ten seconds" and PETG also failed in the 1/5 car's differential. Nylon worked after dozens of iterations, and bearings were added. A sealed diff ran with vents but failed when sealed. On grass the plastic diff "shredded the pinion and ring gears", and the fix was a multi-stage planetary reduction. The pinion lost teeth more than once — [hackaday.io 203390](https://hackaday.io/project/203390-3d-printed-rc-car-1-5-scale)
  - On Tarmo3 commenters say heat "absolutely destroys PLA gears" and that the gears last a few hours. The gearbox was grease-packed, and PTFE lube was suggested — [Hackaday 2019](https://hackaday.com/2019/04/09/nearly-entirely-3d-printed-rc-car-is-4wd-fun)
  - The WR1 swapped plastic diffs for GPM metal diffs — [Notebookcheck](https://www.notebookcheck.net/3D-printed-RC-car-chassis-Makers-develop-modular-diy-design.1248100.0.html)
  - The 3DSets Bamboo open diff "had some issues" — [V1E](https://forum.v1e.com/t/3d-printed-rc-cars-a-double-review-of-3dsets-and-tarmo5/44104)
  - MyRCCar uses bought metal-geared diffs for reliability — [MyMiniFactory (search snippet)](https://www.myminifactory.com/object/3d-print-414161)
- **Gear noise and wear:** Tarmo5's spur main gears were replaced with herringbone, which cut noise and wear and kept the gear in line — [V1E](https://forum.v1e.com/t/3d-printed-rc-cars-a-double-review-of-3dsets-and-tarmo5/44104). Tarmo4 already used a "double-helix output gear" — [MyMiniFactory (search snippet)](https://www.myminifactory.com/object/3d-print-116818)
- **Shafts and joints:**
  - WR1 driveshafts "snapped under torsional load", and reprinting them longitudinally "greatly improved strength" — [Notebookcheck](https://www.notebookcheck.net/3D-printed-RC-car-chassis-Makers-develop-modular-diy-design.1248100.0.html)
  - On the 1/5 car a U-joint failed mid-run and was replaced with a CV joint — [hackaday.io](https://hackaday.io/project/203390-3d-printed-rc-car-1-5-scale)
  - The OpenRC Truggy used bought CVDs outboard — [GitHub](https://github.com/bryancostanich/OpenRC/tree/master/Truggy) — and the community published a metal-driveline remix — [Thingiverse 631901 (title)](https://www.thingiverse.com/thing:631901)
  - Jinan iterated specifically on driveshafts and links that fail at speed — [Hackaday 2023](https://hackaday.com/2023/09/13/3d-printed-rc-car-is-geared-for-speed/)
- **Bearings, bushings and seats:**
  - On the giant F1, printed bushings failed under belt side-load, and the fix was a bearing — [Hackaday tag page](https://hackaday.com/tag/openrc)
  - On WR1, steel bearings wore out or destroyed the plastic bearing mounts, and the fix was off-the-shelf steel parts — [Notebookcheck](https://www.notebookcheck.net/3D-printed-RC-car-chassis-Makers-develop-modular-diy-design.1248100.0.html)
- **Impact and layer lines:**
  - Layers should run perpendicular to the main stress and suspension arms should be printed flat on the bed — [Unionfab](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts). MadBaxRC says to orient parts to reduce layer stress, "e.g. not printing arms upright" — [itkacher.com](https://itkacher.com/)
  - The 1/5 wheel arm "shattered after a jump off a deck" and was replaced in PETG — [hackaday.io](https://hackaday.io/project/203390-3d-printed-rc-car-1-5-scale)
  - MadBaxRC was "tested, broke, and improved" over many crashes, and its updates mention reinforced suspension arms and steering links — [itkacher.com](https://itkacher.com/)
  - The 3DSets Bamboo breaks parts when it tips over, "even at low speeds" — [V1E](https://forum.v1e.com/t/3d-printed-rc-cars-a-double-review-of-3dsets-and-tarmo5/44104)
  - The Buggster windscreen frame "can break in rollovers", so it is designed to be swapped — [3dsets](https://3dsets.com/product/model-8-buggster/)
  - A dedicated "reinforce all the frequently breaking parts" mod exists for Tarmo5 — [Printables 424220 (title)](https://www.printables.com/model/424220-tarmo5-mods-reinforce-all-the-frequently-breaking-)
- **Steering:**
  - Tarmo5 has "a lot of slack in the joints" — [V1E](https://forum.v1e.com/t/3d-printed-rc-cars-a-double-review-of-3dsets-and-tarmo5/44104)
  - A Tarmo5 left steering link broke, and the steering bar bends under link tension — [devilsu](https://devilsu.github.io/cool_stuff/tarmo5)
  - The OpenRC Truggy deliberately runs dual steering "without servo saver" — [GitHub](https://github.com/bryancostanich/OpenRC/tree/master/Truggy) — while the F1 prints its own servo saver — [Build Guide](https://danielnoree.com/openrc-f1-build-guide/)
- **Screws in plastic:** stripped holes from over-tightening, "since printed holes are unthreaded" — [Unionfab](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts). The fixes in use are embedded metal nuts (Buggster), lock nuts throughout (zcar2) and nylock nuts (Tarmo5) — [3dsets](https://3dsets.com/product/model-8-buggster/), [zcar2](https://github.com/alexyu132/zcar2), [carlpaton](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/)
- **Heat and environment:**
  - A motor running above 60 °C suggests too high a gear ratio or friction — [Unionfab](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts)
  - The printed SCX24 kit warps in heat or sunlight — [Etsy (search snippet)](https://www.etsy.com/listing/4533095919)
  - ESCs: the IBT-4 H-bridge "blew up twice" with no thermal protection — [hackaday.io](https://hackaday.io/project/203390-3d-printed-rc-car-1-5-scale)
- **Wheels and tires:**
  - Printed rims can snap when tires are squeezed on — [MatterHackers](https://matterhackers.com/articles/how-to-3d-print-and-build-an-rc-car)
  - 3DSets says printed flexible tires are inferior and uses bought tires — [Prusa blog](https://blog.prusa3d.com/3d-printed-off-road-rc-cars-by-3d-sets_56368/)
  - TPU tires may need CA glue to stop them slipping on the rim — [MakerWorld (search snippet)](https://makerworld.com/models/2676032)
- **Fit and tolerances:** printed tolerances vary by printer. Inset nuts may need a hammer — [MatterHackers](https://matterhackers.com/articles/how-to-3d-print-and-build-an-rc-car). Tight holes should be fixed with hole horizontal expansion (about +0.1 mm), not by scaling. Scaling mechanical parts breaks screw-hole and bearing-seat fits — [Unionfab](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts)

### Inferences
- A generator should design for these failures by default:
  - Bearing seats with enough wall around them, and the option of a metal sleeve or bushing.
  - Real bearings wherever a belt or chain loads a shaft sideways.
  - Herringbone or double-helical main gears with a face width chosen for plastic.
  - Shafts modelled to print lying down, with a D-flat or hex drive instead of thin splines.
  - Nut traps or nylock pockets at every joint that is serviced repeatedly.
  - Deliberately weak, cheap fuse parts (windscreen frames, servo savers, bumpers in TPU) that break before expensive parts.
- Because printed diffs and gears are consumables, giving a gear-set generator matched "replacement part" outputs, such as the same gear in nylon, and printing hints (material, walls, orientation) adds real value.
- Fixes such as a 2 mm clearance offset, hole compensation and press-fit allowances should be exposed as tolerance parameters per printer, not baked into dimensions.

### Gaps
- No quantitative wear data was found (hours to failure, temperatures at failure) beyond the anecdotes above. No layer-line-orientation test data specific to RC arms was found.
- The contents of the Tarmo5 reinforcement mods (exactly which parts and what changes) could not be read (Printables 403).

## Q5. Which materials do builders use for which parts, and what print settings and orientations do projects recommend?

### Takeaway
PLA is the default in kit designs: OpenRC, 3DSets, Tarmo bodies, even structural parts in 3DSets. PETG is the general structural choice in newer projects such as WR1, and nylon or CF-nylon is the upgrade for arms, gears and diffs. ABS, ASA and PC appear for heat and impact parts, and TPU for tires, bumpers, battery clips, seals and drivetrain dampers. The usual recipe is 3–4 walls and 40–100% infill for structural parts, 2 walls and 10–20% infill for cosmetic parts, with arms printed flat, shafts printed lying along their axis and bodies printed upright.

### Cited Findings
- **OpenRC F1:** PLA everywhere except TPE (NinjaFlex) tires. Chassis plates get 3+ perimeters at about 35% infill. Everything else is 2 perimeters, 10–15% infill and 0.2 mm layers — [Build Guide](https://danielnoree.com/openrc-f1-build-guide/). Nylon X is too flexible for parts used as springs — [MatterHackers](https://matterhackers.com/articles/how-to-3d-print-and-build-an-rc-car)
- **OpenRC Truggy:** ABS chassis plates, top decks and rims. The diffs are an ABS and nylon combo, and the shocks are printed nylon — [GitHub](https://github.com/bryancostanich/OpenRC/tree/master/Truggy)
- **Tarmo5:** PLA and "Cheetah TPU" — [YouMagine](https://youmagine.com/designs/openrc-tarmo5). One builder used PLA for the body, ABS for shock risers, arms and gears, and TPU 95A for "shafts, bumpers, connectors" — [carlpaton](https://carlpaton.github.io/2024/06/tarmo5-3d-printed-rc-car/)
- **3DSets:** PLA for the body, with tires bought — [Prusa blog](https://blog.prusa3d.com/3d-printed-off-road-rc-cars-by-3d-sets_56368/). The Buggster is PLA plus PC Blend for specific parts — [3dsets](https://3dsets.com/product/model-8-buggster/). The Mogster is PLA with a TPU seal insert in the portal gearbox — [3dsets](https://3dsets.com/product/model-20-mogster-4x4-tipper/). The Bamboo is PLA plus a few PC parts — [V1E](https://forum.v1e.com/t/3d-printed-rc-cars-a-double-review-of-3dsets-and-tarmo5/44104). The Doppler Eliminator has "folding TPU seats" — [3dsets.com](https://3dsets.com/)
- **WR1:** PETG is the main material, "for a balance of strength, flexibility, and printability". High-stress parts were reinforced through wall thickness and infill, and shafts are printed longitudinally — [Notebookcheck](https://www.notebookcheck.net/3D-printed-RC-car-chassis-Makers-develop-modular-diy-design.1248100.0.html)
- **MadBaxRC:** PLA for non-load-bearing parts. PETG or nylon for arms, drive parts and gears, which need an all-metal hotend, and an enclosure for nylon. Infill of at least 40–50% or solid for critical parts, 3–4 perimeters, no upright arms, and dried filament — [itkacher.com](https://itkacher.com/)
- **zcar2, 1:28:** ABS or PETG recommended — [Printables 165280 (search snippet)](https://www.printables.com/model/165280-fully-printed-128-rc-car-chassis-mini-z-compatible). Tires are TPU — [GitHub](https://github.com/alexyu132/zcar2)
- **Large builds:** the 1/5 car used nylon for the diff, PETG for the wheel arm and TPU for springs and airless tires — [hackaday.io](https://hackaday.io/project/203390-3d-printed-rc-car-1-5-scale). Michael Rechtin used CF nylon and said PLA would suffice — [3printr (search snippet)](https://www.3printr.com/youtuber-3d-prints-teslas-cybertruck-as-a-model-car-and-publishes-3d-model-files-0568011/)
- **Unionfab material matrix (vendor guidance):**
  - PLA: shells and prototypes only, since it is brittle and has low heat resistance.
  - PETG: chassis plates, arms, shock towers and roll cages. It bends rather than breaks.
  - ABS/ASA: motor mounts, steering knuckles and outdoor parts; ASA for UV. Both need an enclosure.
  - TPU: tires, bumpers, bushings and body-post cushions, printed at about 20 mm/s with direct drive.
  - Nylon: heavy-duty arms, wing mounts and cages. It needs more than 250 °C and drying, and the vendor cites more than 60 kJ/m² impact strength and a heat deflection temperature (HDT) of 110 °C.
  - Settings: 3–4 walls (1.2–1.6 mm) and 15–20% infill for bodies, 40–100% for structure, with gyroid or cubic patterns. Layers should run perpendicular to the main stress and arms should be printed flat. Bodies are printed vertically with 1–2 perimeters and 0–10% infill. Use a brim on large flat parts and hole expansion of about +0.1 mm — [Unionfab](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts)
- **Builder opinions:** nylon for arms "is a bear to print. Usually not worth using because of that", and PETG "gets brittle over time". CF-filled PETG or nylon is suggested for stiffness — [Arrmaforum thread (search snippet)](https://www.arrmaforum.com/threads/what-filaments-are-needed-for-rc.77063/). PETG is the starting point for mounts, battery trays and guards, and nylon for arms, links and repeated-impact parts — [GoodPrints3D (search snippet)](https://www.goodprints3d.com/blogs/3d/best-filament-for-3d-printed-rc-car-parts-petg-nylon-tpu-or-asa)
- **Bed size as a design constraint:** 3DSets designs for 18×18 cm (Prusa Mini) and supplies STLs for 20×20 cm — [3dsets Buggster](https://3dsets.com/product/model-8-buggster/), [Mogster](https://3dsets.com/product/model-20-mogster-4x4-tipper/). 3DSets ships pre-sliced G-code and colour-matched plates, so orientation is the designer's choice — [Prusa blog](https://blog.prusa3d.com/3d-printed-off-road-rc-cars-by-3d-sets_56368/)

### Inferences
- Each generated part should carry metadata: a recommended material class (PLA/PETG/ABS-ASA/PA/PA-CF/TPU), walls, infill, and a print orientation. For example:
  - arms flat with layers in the plane of bending
  - shafts lying down along their axis
  - gears flat on their face
  - hubs with the hex axis vertical, unless a side-loaded flange makes flat better
  - TPU parts with no supports
- Different material classes need different tolerance presets, because PETG and nylon print with more shrink and ooze than PLA. Separate clearance defaults per material are worth exposing.

### Gaps
- No project published measured settings for PA-CF or PC parts, or layer-height and wall values by part type beyond those above.
- Orientation guidance for specific parts such as uprights, knuckles, hex hubs and diff cases was not found in the project documents read.

## Q6. Which generator-style tools already exist for RC parts, and which parameters do they expose?

### Takeaway
Existing RC "generators" are narrow OpenSCAD customizers: wheels and rims (diameter, hex driver size, hex placement), hex hubs with pin holes, and TPU tire and insert generators (diameters, width, stiffness, tread pattern and depth). Separately, chassis families expose wheelbase as a configuration option. No RC-specific Fusion 360 add-in or Onshape FeatureScript was found, and no tool generates a joined, moving RC assembly. Hobbyists otherwise rely on generic CAD gear generators.

### Cited Findings
- "Parametric RC car wheel" (MakerWorld, OpenSCAD) changes wheel diameter, hex driver size and centre-hex placement. The author notes "the OpenSCAD panel is a bit daunting" — [MakerWorld 2815988 (search snippet)](https://makerworld.com/en/models/2815988-parametric-rc-car-wheel)
- "Customizable rc wheel hex / hub" is "a wheel hub customizer which will allow you to create hex hubs for axles with pin holes" — [Printables 78473 (search snippet)](https://www.printables.com/model/78473-customizable-rc-wheel-hex-hub)
- A micro metal gearmotor hub adapts to RC 12 mm-hex wheels and includes an OpenSCAD source for customizing — [STLFinder (Thingiverse-sourced, search snippet)](https://www.stlfinder.com/model/micro-metal-gearmotor-hub-for-rc-12mm-wheel-hex-rTUECY1S/1579791)
- FlexCore RC is an experimental parametric TPU tire insert in OpenSCAD. It exposes diameters, width and stiffness, and v1.02 added a tread generator. It needs BOSL2 — [Printables 1612190 (search snippet)](https://www.printables.com/model/1612190-flexcore-rc-experimental-parametric-tpu-tire-inser)
- "OpenSCAD Tires" is a Thingiverse Customizer for TPU tires that sets tread pattern and depth. The wheel width must match the tire's inner width — [3dgo.app mirror of Thingiverse 7317402 (search snippet)](https://3dgo.app/models/thingiverse/7317402)
- OpenWheel (2016) is a parametric OpenSCAD system for wheels, tires and tracks for robotics — [Hackaday 2016-11-28 (search snippet)](https://hackaday.com/2016/11/28/parametric-3d-printable-wheels-and-treads)
- There is a parametric tyre for the OpenRC Truggy wheel, for NinjaFlex — [STLFinder (search snippet)](https://stlfinder.com/model/parametric-tyre-for-openrc-truggy-wheel-8VWwsCqR/1374061)
- Configurable chassis: the MyRCCar MTC wheelbase runs 270–330 mm by moving platforms and bars, and Mr. Crawley 253–313 mm — [STLFinder (search snippet)](https://www.stlfinder.com/model/myrccar-1-10-monster-crawler-chassis-with-configurable-270-to-330mm-wheelbase-qe7IKeB0/2048200), [MyMiniFactory 414150 (search snippet)](https://www.myminifactory.com/object/3d-print-414150). The 1/24 RWD drift kit wheelbase runs 98–114 mm — [CGTrader (search snippet)](https://www.cgtrader.com/3d-print-models/hobby-diy/other/rwd-drift-chassis-kit)
- Jinan generated his RC gears "from gear-geometry math ... with a built-in CAD tool", the generic gear-generator route — [Hackaday 2023](https://hackaday.com/2023/09/13/3d-printed-rc-car-is-geared-for-speed/)
- A planetary-style RC differential was modelled in Fusion 360 for the 1/5 car — [hackaday.io](https://hackaday.io/project/203390-3d-printed-rc-car-1-5-scale). Printable diff models exist as fixed files, for example a "1/10 – 1/8 RC Car Differential" — [Printables 1517903 (search result)](https://www.printables.com/model/1517903-rc-differential)

### Inferences
- The gap a parametric generator can fill: none of the tools found produces linked, moving assemblies, such as a diff with its ring, pinion and spider gears, a portal hub, a steering linkage with Ackermann, or a suspension arm set tied to bearing and screw catalogues. None ties parts to standard RC interfaces (hex, pin, bearing, pitch) or emits print metadata. Existing tools stop at single parts (wheels, hubs, tires).
- Parameters hobbyists already expect from wheel tools, and which should be offered:
  - wheel diameter and width
  - hex size (12 mm) and hex placement (offset)
  - pin hole diameter and position
  - tire inner width matching the rim
  - tread pattern and depth
  - insert stiffness
  - bead or beadlock size class (1.0", 1.55", 1.9", 2.2")

### Gaps
- No RC-specific Fusion 360 add-in or Onshape FeatureScript was found in searches; a targeted search of the Onshape FeatureScript library and the Fusion App Store could still turn one up.
- The full parameter lists of the OpenSCAD customizers could not be read (Printables and MakerWorld 403).

## Q7. Which single printable RC parts are downloaded most often, and what does that say about demand?

### Takeaway
No download ranking could be retrieved. The evidence shows where demand sits: wheels, rims, 12 mm hex hubs and TPU tires or inserts are the most re-made and parametrized parts. Upgrade and hop-up parts for popular kits (SCX24, TT-02 drift conversions, Tarmo5 reinforcements) and bodies are the other big categories. The one hard number is the OpenRC Truggy's 100,000+ downloads by 2016.

### Cited Findings
- The OpenRC Truggy was downloaded over 100,000 times by Feb 2016 — [Hackaday tag page](https://hackaday.com/tag/openrc)
- **Wheels, hubs and tires:** many separate 12 mm-hex rim listings exist — [Printables 1437543](https://www.printables.com/model/1437543-rc-car-rim-12mm-hex), [Printables 290764 (1/10 rim)](https://www.printables.com/model/290764-110-rc-rim-ss), [Printables 1518323 F1 wheel](https://www.printables.com/model/1518323-f1-rc-car-wheel), [CGTrader 5-spoke 12 mm hex](https://www.cgtrader.com/3d-print-models/hobby-diy/hobby-accessories/5-spoke-rc-wheel-for-12mm-hex), [MyRCCar 12 mm hex collection](https://stlfinder.com/model/myrccar-1-10-12mm-wheel-hex-collection-hyBCk0uW/2062230) (all search results). There are tire inserts in 1.0", 1.55", 1.9" and 2.2" sizes — [MakerWorld (search snippet)](https://makerworld.com/models/1462743) — and TPU tires — [Printables 1301660 (search result)](https://www.printables.com/model/1301660-tires-for-trenchy-flexible-tpu-treads-for-your-min)
- **SCX24 ecosystem:**
  - SCX-24 High Trail Kit ("reinforced shock towers and multiple mounting points") — [MakerWorld (search snippet)](https://makerworld.com/models/2355906)
  - "The Grackle" SCX24 comp chassis — [MakerWorld (search result)](https://makerworld.com/models/1434012)
  - SCX24 custom build — [Printables 1232352 (search result)](https://printables.com/model/1232352-scx24-custom-build)
  - MicroRunner T kit — [Etsy (search snippet)](https://www.etsy.com/listing/4533095919)
- **Tamiya TT-01/TT-02:** RWD drift conversion kits — [CGTrader TT02 (search snippet)](https://cgtrader.com/3d-print-models/hobby-diy/automotive/tamiya-tt02-rwd-drift-car-conversion-kit), and a TT-01 kit — [CGTrader (search result)](https://cgtrader.com/3d-print-models/hobby-diy/other/tamiya-tt01-rwd-drift-car-conversion-kit)
- **Hop-ups for printed kits:** three or more Tarmo5 reinforcement and hop-up projects — [Printables 424220](https://www.printables.com/model/424220-tarmo5-mods-reinforce-all-the-frequently-breaking-), [388932](https://www.printables.com/model/388932-tarmo5-beefed-up-parts), [423600](https://www.printables.com/model/423600-tarmo5-hop-up-parts); a CV joint and driveshaft upgrade for another printed truggy — [Printables 512061 (search result)](https://www.printables.com/model/512061-cramer-rc-truggy-upgraded-axle-driveshaft-cv-joint)
- **Scale and other 4WD listings:** a UNIMOG RC chassis at 1/10 appears among Printables "4wd" tag results with figures "749 4.4 3.3K". The meaning of those figures is unclear (possibly likes, rating and downloads) — [Printables tag page (search snippet)](https://www.printables.com/tag/4wd). There is also a 1/10 UNIMOG portal axle with +13 mm clearance — [Printables 489089 (search snippet)](https://www.printables.com/model/489089-portal-axle-for-unimog-rc-110-scale)
- **Parts Unionfab discusses most** (not ranked): suspension arms, shock towers, chassis plates, bumpers, body shells and tires — [Unionfab](https://www.unionfab.com/blog/2026/01/3d-printed-rc-car-parts)

### Inferences
- High-volume demand is for interface-standard single parts that bolt onto bought RTR cars (hex rims and hubs, tires and inserts, shock towers, chassis and link kits for SCX24/TRX-4M-class micros, drift conversions) more than for whole printed cars. A generator that nails standard interfaces, such as 12 mm hex with a 2 mm pin, SCX24/SCX10 mounting patterns, bead sizes and servo footprints, serves the largest audience.
- Whole-car projects generate secondary demand for reinforced replacement parts. Being able to regenerate one part stronger (thicker wall, nylon preset, metal-insert option) without rebuilding the assembly matches how builders actually work.

### Gaps
- No platform-wide "most downloaded RC parts" data was accessible: Printables, Thingiverse, MakerWorld and Cults3D sorting pages returned 403, and no third-party ranking was found. Upgrade-part demand for specific RTR platforms (Traxxas, Axial SCX10/SCX24, TRX-4M, WLtoys 144001, MJX Hyper Go) is supported only by the existence of listings, not by counts.
