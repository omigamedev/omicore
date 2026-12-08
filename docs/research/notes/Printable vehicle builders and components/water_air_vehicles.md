# Printable components from RC boats, planes, gliders, drones, hovercraft and airboats (late 2026): builders, standard dimensions and generator rules

Notes for the report writer. This round extends `docs/research/notes/Printable RC vehicle mechanics/other_vehicles.md` and does not repeat it. Already covered there: marine prop basics and Octura numbering, stuffing tubes and drive dogs, water jackets, rudder sizing, the M-Jet 30/35 and printed jet boats, the Ercoupe and A-10 build guides, hinge pins, control-horn throw ratio, and the E-flite X-mount patterns (16/19, 25, 39.6 mm).

"(search excerpt)" marks a fact taken from a search-engine summary of the linked page; the page itself was not opened, often because it refused automated fetching. Treat those as lower confidence. Pages read directly are unmarked. Dimensions are in mm unless stated otherwise. Proposed generators and parameter sets are my own reasoning and appear only under "Inferences".

Licence flags. These notes take ideas and standard dimensions only, never geometry.
- Planeprint says its own site is the only legal source of its original STLs, so they are paid files.
- The QuadMovr radial impeller is CC non-commercial.
- The M-Jet is a paid CGTrader model.
- I did not confirm the licence terms of 3DLabPrint or Eclipson files (see Gaps).

---

## Q1. Which builders and projects are notable, and what is clever about them?

### Takeaway
Three things are new since the earlier notes:
- **Single-line vase-mode wings with internal diagonal ribs.** Tom Stanton, 3DLabPrint and Eclipson use them. The trick is in the slicer, through "even-odd" slicing and a zero gap-closing radius, and is not a printer feature.
- **Printed ducted rotors that replace open propellers on drones.** These are radial or centrifugal impellers in vaned housings (QuadMovr and Baba, 2024–2026).
- **Measured data on printed water jets.** New Dexterity's waterjet log is the main source.

Academic work in 2025–2026 has moved from "can a printed prop fly" to stiffness-limited design of PETG blades.

### Cited Findings
**Aircraft builders**
- **Tom Stanton** designed a wing modelled with internal ribs "in a diagonal grid pattern", lightening holes along the span and a cylinder at the core for a carbon spar.
  - The ribs were a separate body, "split into four quadrants", then combined with the shell so the slicer treats the whole print "as a continuous external perimeter line".
  - It is printed in lightweight PLA, which oozes when extrusion stops, and the single continuous line avoids that.
  - The method is "primarily intended for straight wings with a continuous profile" and took about 3 weeks of experiments to get working. The airfoil is NACA 4412 (from the comments).
  - [Hackaday 2022, "A guide to 3D printing model aircraft wings"](https://hackaday.com/2022/08/26/a-guide-to-3d-printing-model-aircraft-wings)
- Tom Stanton also built a 3D-printed air-powered helicopter (2021). — [Fabbaloo](https://www.fabbaloo.com/?p=200854)
- In April 2026 he flew a 15.6 g printed plane powered by a hand-cranked supercapacitor. — [DroneXL 2026](https://dronexl.co/2026/09/20/quadmovr-3d-printed-radial-impeller-drone/)
- **3DLabPrint files** "notably" require the slicer's "Even-Odd" slicing mode, and the "Slice Gap Closing Radius" must be 0 for them to slice correctly. (search excerpt) — [Bambu forum, "3Dlabprint planes - any ideas"](https://forum.bambulab.com/t/3dlabprint-planes-any-ideas/6293); [Bambu wiki, studio settings for RC models](https://wiki.bambulab.com/en/knowledge-sharing/studio-settings-for-rc-models) (402 when fetched)
- 3DLabPrint's PolyLight LW-PLA datasheet advises spiral vase mode where possible, or avoiding travel moves, to reduce stringing. (search excerpt) — [3DLabPrint PolyLight 1.0 datasheet](https://3dlabprint.com/wp-content/uploads/2022/01/polyair.pdf)
- **Eclipson:**
  - The Spark can be printed as a hybrid: a PLA+ fuselage with LW-PLA wings and tail. — [air-rc Spark listing](https://www.air-rc.com/aircraft/Eclipson-Airplanes_Spark_spark) (search excerpt)
  - An Eclipson e-VTOL dual-motor tailsitter is discussed on the ArduPilot forum. — [ArduPilot Discourse](https://discuss.ardupilot.org/t/eclipson-e-vtol-3d-printable-dual-motor-tailsitter) (search excerpt)
- **Planeprint:** the Cub manual lists carbon tubes and rods cut to set lengths, "rod connection holes" and ball bearings, which points to carbon spars in printed sockets. Planeprint says its site is the only place to get original Planeprint STLs legally. (search excerpt) — [Planeprint Cub manual](https://air-rc.com/assets/pdf/Cub_3980.pdf)
- **3DAeroventures** (Super Chipmunk, X-100 Infinity Wing) builds with carbon tubes and rods plus dowel pins. (search excerpt) — [Super Chipmunk build guide](https://flounder-roadrunner-k277.squarespace.com/s/Super-Chipmunk-Build-Guide-12302021.pdf); [X-100 Infinity Wing V2 guide](https://flounder-roadrunner-k277.squarespace.com/s/X-100-Infinity-Wing-V2-Build-Guide-01312021.pdf)
- **Nikodem Bartnik:** the only direct hit is a 2017 Arduino blog profile of a custom Arduino-controlled quadcopter ("Ludwik"). His attempt to print the frame failed and he bought one. I found no Bartnik printed plane or drone design. — [Arduino blog 2017](https://blog.arduino.cc/2017/04/21/teenage-maker-builds-his-own-arduino-drone/)
- **Academic:** Skawiński and Goetzendorf-Grabowski (2019) designed and built a small RC motor-glider with as many FDM parts as possible to check material tests and design assumptions. (search excerpt) — [Aircraft Engineering and Aerospace Technology](https://emeraldinsight.com/doi/abs/10.1108/AEAT-07-2018-0189?af=R)
- **Other wing builds:**
  - A printable NACA 4412 vase-mode wing has double spars. — [Printables 519332](https://printables.com/model/519332-vase-mode-wing-with-double-wing-spars-naca-4412) (search excerpt)
  - An LW-PLA glider has two integrated channels for PLA reinforcement in the wing. — [MakerWorld 3187790](https://makerworld.com/models/3187790) (search excerpt)
  - An SDSU 2026 design-day project describes a "vase-mode shell + PLA internal reinforcement (bonded)" hybrid with spars built into the wing and tail. — [SDSU 2026 project 37](https://mechanical.sdsu.edu/design-day/_files/2026/project37.pdf) (search excerpt)

**Drone builders**
- **QuadMovr radial-impeller quad (2026):**
  - The design remixes Baba's 2024 MakerWorld "Drone radial Impeller Propeller" for T-mount motors. Air enters at the top centre, the vanes throw it outward, and the housing turns it downward.
  - Impeller 60 mm; whole unit 90 mm in diameter and 28 mm tall; impeller-to-housing gap 0.3 mm.
  - Mount: T-mount with 2 × M2 screws and a 1.5 mm centre hole, assuming a 12.8 mm motor height.
  - Printed in PETG at 0.16 mm layers with 5 perimeters and 0% infill, about 7 h over two plates.
  - Flown unbalanced on NewBeeDrone FLOW 2004 1750 kV motors on 6S. Baba suggests 1700–2200 kV on 6S for the 60 mm wheel.
  - No flight data was published. Licensed CC non-commercial. WillpowerFPV flew Baba's original at a MultiGP race on a 5-inch quad.
  - [DroneXL 2026](https://dronexl.co/2026/09/20/quadmovr-3d-printed-radial-impeller-drone/)
- **RCLifeOn (2018):**
  - Flew a quad on printed 3-blade props in PETG and PLA, with "no major difference" between the materials. To get a counter-rotating set of four, two props are mirrored on Y.
  - Every printed prop broke, even in the softest crashes, and the article advises eye protection on first spin-up.
  - A commenter reported no failures with printed ducted fans.
  - [Hackaday 2018](https://hackaday.com/2018/01/06/3d-printed-propellers-take-to-the-skies)

**Water and hover builders**
- **New Dexterity, "Low-Cost, Waterjet-Powered Robotic Speedboats" (2021):**
  - Tested combinations of impeller blade count, pitch and nozzle diameter.
  - The best thrust was 4.5 kg at 38% efficiency, from 4 blades at 40 mm pitch with a 30 mm nozzle. The recommended balance of acceleration and top speed was 3 blades at 40 mm pitch with a 25 mm nozzle.
  - Steering by thrust vectoring at ±30° (60° total). The reversing bucket redirects the flow at 45°.
  - [hackaday.io log 199174](https://www.hackaday.io/project/182005/log/199174-updated-waterjet-design)
- **M-Jet 30** (paid). The designer says a single-blade impeller "greatly improves efficiency", and a 4-path nozzle shortens the pump assembly. (search excerpt) — [CGTrader M-Jet 30](https://cgtrader.com/3d-print-models/hobby-diy/other/m-jet-3d-printable-jet-drive-for-rc-boats)
- **HillPrinties HPW25:** 25 mm nominal jet, for 0.8–1.2 kW brushless motors up to 3S. (search excerpt) — same search; [Printables 900500 open-source jet](https://www.printables.com/model/900500-rc-boat-water-jet-propulsion-complete-open-source)
- **Open-source jet (Printables 900500):** the author says the impeller lead is not optimal for jet efficiency and that other leads were not tested. (search excerpt) — [Printables 900500](https://www.printables.com/model/900500-rc-boat-water-jet-propulsion-complete-open-source)
- **Cults3D jet drive:** comes in 70, 80 and 90 sizes, with separate nozzle, propeller and stator parts. (search excerpt) — [Cults3D 185704](https://cults3d.com/:185704)
- **Hovercraft:**
  - "Swamp Thing v2" replaces the inflatable bag with a one-piece TPU finger skirt. The designer says it lasts longer and screws in place for replacement. (search excerpt) — [Printables 411700](https://www.printables.com/model/411700-swamp-thing-v2)
  - Other printed builds are covered by Hackaday: "Hotshot", described as devastatingly fast, a single-motor one-piece craft, and a compact living-room craft. (search excerpts) — [Hackaday 2024 Hotshot](https://hackaday.com/2024/01/27/hotshot-3d-printed-hovercraft-is-devastatingly-fast); [Hackaday 2018 single motor](https://hackaday.com/2018/03/08/single-motor-single-piece-3d-printed-hovercraft); [Hackaday 2019 compact](https://hackaday.com/2019/12/26/compact-3d-printed-hovercraft-is-loungeroom-floor-fun)

### Inferences
- The cleverest transferable idea is **geometry that makes the slicer do the structure**: overlapping or touching internal ribs inside one closed shell, sliced in even-odd mode with no gap closing, become one continuous single-wall toolpath. A CAD generator controls that geometry fully, so a "vase-ready" output mode (ribs merged into the skin, slit joints, no closed internal volumes) is something OmiGears can own.
- **Ducted or shrouded printed rotors are a safer bet than open printed props.** RCLifeOn's open props all broke, while a commenter's ducts survived, and QuadMovr flies ducted impellers at a 0.3 mm gap. Duct plus rotor plus stator is one parametric family across EDF, jet pump, radial lift fan and hovercraft lift fan.

### Gaps
- A search summary said Eclipson's Model V was made specifically for LW-PLA and that Eclipson calls it the lightest RC plane by wing loading. The summary gave no page I could tie it to, so it is excluded from the findings.
- I could not read Eclipson's or 3DLabPrint's own build manuals in this round. Their internal-rib layouts, spar diameters and licences are unconfirmed.
- I found nothing from Nikodem Bartnik on printed aircraft or drones beyond 2017. The brief's mention of him may refer to work outside the search index (YouTube).
- I found no Tom Stanton airboat or printed-propeller video through the search engine. The supercapacitor plane is known only from one DroneXL line.
- No primary page was found for "Hotshot" hovercraft dimensions.

---

## Q2. Components: standard dimensions, the generator's geometry rule, and print rules

### Takeaway
The highest-value new standards are:
- **Drone stacks:** 20×20 (M2 or M3, about 3.5 mm holes, often with grommets), 25.5×25.5 (whoop and AIO boards) and 30.5×30.5 (M3).
- **Drone motor bolt patterns:** 9×9 and 12×12 with M2 for small motors, 16×16 or 16×19 with M3 for 22xx/23xx, then 19×19 and 25×25.
- **FPV camera widths:** 14, 19, 21 and 26–28 mm.
- **Prop shafts and collets:** 3.17, 4, 5 and 6 mm motor shafts to 6 or 8 mm (or 1/4-28) prop shafts, with O-ring prop savers.
- **Pushrods and clevises:** M2 clevis for a 1.8–2 mm rod with a 2 mm pin; 2-56 is slightly larger than 2 mm.
- **Jet pumps:** a 3–4 blade impeller at 40 mm pitch with a 25–30 mm nozzle (data point), ±30° steering and a 45° reversing bucket.

Each needs few parameters, so they are cheap generators.

### Cited Findings

**Drone frame stacks and motor mounts**
- Stack patterns are conventions, not a formal Betaflight standard. The search found no official Betaflight specification.
  - The SpeedyBee F405 Mini stack is 20×20 mm with 3.5 mm holes, fits M2 or M3 hardware, and suits 2–4 inch drones. — [Oscar Liang, SpeedyBee F405 Mini](https://oscarliang.com/speedybee-f405-mini-fc-stack) (search excerpt); [FPV Faster listing](https://www.fpvfaster.com.au/products/speedybee-f405-mini-stack-flight-controller-bls-35a-mini-v2-4in1-esc-20x20mm)
  - Tinywhoop flight controllers (except BetaFPV's) use 25.5×25.5. A 0.5 mm mismatch with 26 mm boards is too much for soft-mounting. — [IntoFPV Beta85X thread](https://intofpv.com/t-beta85x-frame-fc-mounting-pattern-and-cheap-fc-choise) (search excerpt)
  - One frame retailer lists a 20×20 M3 pattern for the main stack, with 25.5 and 30.5 hole sets for the video transmitter, and typical ESC holes 30.5 mm apart. — [IntoFPV archive 26975](https://intofpv.com/archive/index.php/thread-26975.html) (search excerpt)
  - Some frames mount the stack with M2 rather than M3. — [Thangs 5-inch FPV discussion](https://thangs.com/designer/Vixen%20Printz./3d-model/5-Inch%20FPV%20Drone-1288636/discussions) (search excerpt)
  - A printable adapter converts a "Gorilla mount" to 20×20 M2. — [Printables 1270444](https://www.printables.com/model/1270444-gorilla-mount-to-20x20-m2-mount-adapter-for-escsta)
- Motor naming and bolt patterns:
  - The motor code "WWHH" is stator width × height in mm: 1404 has a 14 mm stator, 2207 a 22 mm stator (the usual 5-inch size). — [Oscar Liang, motors](https://oscarliang.com/motors); [GetFPV motors guide](https://www.getfpv.com/learn/new-to-fpv/all-about-multirotor-drone-motors/) (search excerpts)
  - Small motors use 9×9 or 12×12 with M2. 110x motors are often 9×9 with threaded M2 holes, and 130x–140x are commonly 12×12. — [Oscar Liang, prop/motor table](https://oscarliang.com/table-prop-motor-lipo-weight); [RaceDayQuads 12×12 collection](https://www.racedayquads.com/collections/2-3-frames-1/motor-bolt-pattern_12x12mm) (search excerpts)
  - Most 5-inch motors use 16×16 with M3. 22xx and 23xx share the same pattern, generally 16×16 or 16×19. — [IntoFPV 9457](https://intofpv.com/archive/index.php/thread-9457.html); [IntoFPV 15618](https://intofpv.com/printthread.php?tid=15618) (search excerpts)
  - Larger motors use 19×19 or 25×25. — [RaceDayQuads 19×19 collection](https://www.racedayquads.com/collections/brotherhobby-products/motor-bolt-pattern_19x19mm) (search excerpt)
  - **Conflict:** one forum thread says the pattern figure is measured diagonally ("19×19 means 19 mm between diagonal holes"), while others describe it as centre-to-centre spacing. — [IntoFPV 6353](https://intofpv.com/archive/index.php/thread-6353.html) (search excerpt)
  - Screw length matters: a common failure is a motor screw that reaches the windings. — [Unmanned Tech Shop, motor mounting](https://www.unmannedtechshop.co.uk/blogs/knowledge-base/fpv-drone-motor-mounting-how-to-install-wire-brushless-motors) (search excerpt; no numeric rule captured)

**FPV camera mounts (TPU)**
- Camera body widths: nano 14 mm, micro 19 mm, mini 21 mm, standard 26–28 mm. — [Unmanned Tech Shop, choosing an FPV camera](https://www.unmannedtechshop.co.uk/blogs/knowledge-base/how-to-choose-the-right-fpv-camera-for-your-build) (search excerpt)
- Many older frames take only 28 mm full-size cameras, and some accept nano or mini cameras with adapter plates. — [Oscar Liang, micro FPV camera mount](https://oscarliang.com/micro-fpv-camera-mount/) (search excerpt)
- For a TPU mount, either scale it to 98% or use the next size down, because TPU prints oversize or stretches. (search excerpt) — [Printables 381833 O3/Walksnail pod mount](https://www.printables.com/model/381833-fpv-pod-mount-for-o3-walksnail-anything-max-fov-no)
- Hole patterns are set by each mount, not by camera class; one whoop mount lists a 25.5×25.5 AIO pattern. — same search, [BetaFPV micro canopy](https://betafpv.com/products/micro-canopy-for-hd-camera) (search excerpt)
- Action-camera mounts for "max FOV" are a common printable TPU category (DJI Action, O4 Pro/Lite pods). — [Printables 726658](https://www.printables.com/model/726658-fpv-mount-for-action-3-4-5-dji-tpu-drone-mounts-ma); [Printables 1141936](https://www.printables.com/model/1141936-dji-o4-prolite-pod-mount-fpv-max-fov-almost-any-qu)

**Propeller notation, adapters, collets, spinners, prop savers**
- APC nomenclature: two numbers separated by "x", diameter then pitch, both in inches. — [APC Propeller Nomenclature PDF](https://www.apcprop.com/wp-content/uploads/2023/05/APC-Propeller-Nomenclature.pdf) (search excerpt)
- In marine notation a third number is the blade count: "15x17x3" is 15 in diameter, 17 in pitch, 3 blades. Pitch is the distance the prop would advance in one turn "through a soft solid". — [West Marine](https://www.westmarine.com/west-advisor/propeller-pitch-diameter-explained.html) (search excerpt). Reading FPV strings such as "5x4.3x3" the same way is my inference, not a sourced statement.
- Collet adapters:
  - 1/8" (3.2 mm) shaft to a 1/4-28 prop shaft, and 4 mm to 6 mm. — [ReadyMadeRC prop parts](https://www.readymaderc.com/collections/propellers/prop-parts?from=36) (search excerpt)
  - 4 mm motor shaft to 6 mm prop shaft with a 24 mm prop-shaft length. — [HobbyKing collet adapter 4 mm](https://hobbyking.com/propeller-adapter-collet-type-4mm.html) (search excerpt)
  - 5 mm shafts to 6 mm, 8 mm or 1/4-28 prop shafts. — [ReadyMadeRC](https://www.readymaderc.com/collections/propellers/prop-parts?from=0) (search excerpt)
  - Collet spinners for a 3.17 mm shaft to a 6.35 mm prop hub. — [HobbyKing AC376 spinner](https://hobbyking.com/en_us/alloy-e-prop-spinners-ac376-3-17mm-to-6-35mm.html) (search excerpt)
  - Folding-prop spinners take swappable 3.17, 4, 5 and 6 mm collets. — [BuddyRC ProSpin collets](https://www.buddyrc.com/products/prospin-extra-collets-for-folding-prop-spinners) (search excerpt)
  - The E-flite long 5 mm prop adapter uses a setscrew. — [Walmart EFLM1932L](https://www.walmart.com/ip/37605430) (search excerpt)
- Prop savers hold the prop with O-rings; MPI sells replacement 2 mm × 20 mm O-rings. — [ReadyMadeRC prop parts](https://www.readymaderc.com/collections/propellers/prop-parts) (search excerpt)
- No listing confirmed M5 or M6 metric prop-shaft threads. — same search

**Pushrods, Z-bends, clevises**
- The "2" in 2-56 is a machine-screw gauge number, not a fraction, and 56 is the threads per inch. — [RCU clevis size tutorial](https://www.rcuniverse.com/forum/kit-building-121/10003202-clevis-size-tutorial.html) (search excerpt)
- 2-56 rod is slightly larger than 2 mm. Many .40–.60-size ARFs come with 2 mm pushrods, which are a slightly loose fit in 2-56 clevises. — [RCU "how thick 2-56 pushrods"](https://www.rcuniverse.com/forum/beginners-85/2777798-how-thick-2-56-pushrods-mertic-system.html) (search excerpt)
- Clevises are meant for rolled threads. Rolled 2-56 rods are mostly under .08 in, and music wire should not be threaded. — [RCU 2-56 control rod question](https://www.rcuniverse.com/forum/beginners-85/6302762-2-56-control-rod-question.html) (search excerpt)
- An M2 clevis fits 1.8–2 mm tie rods with a 2 mm hole, and some swap the plastic pin for a 2 mm bolt and nut. — [Gator-RC M2 clevis](https://www.gator-rc.com/products/gator-rc-m2-aluminum-clevis-red); [HobbyKing POM clevis with 2 mm bolt](https://hobbyking.com/pom-clevis-with-2mm-bolt-10pc.html) (search excerpts)
- Pushrod stock: 1 and 1.5 mm piano wire, plus 2 and 3 mm threaded steel rod for M2/M3 clevises. — [Esprit Model threaded rods](https://www.espritmodel.com/steel-rods-threaded-metric-m2-m3.aspx) (search excerpt)
- The usual pushrod has a clevis screwed onto the threaded end and a "Z" bend at the other. — same search (search excerpt)
- The Sullivan SUL515 pushrod is 36" of 1/16" cable with clevis. — [Horizon SUL515](https://www.horizonhobby.com/product/pushrods-36-cable-1-16-with-clevis2/SUL515.html) (search excerpt)

**Water-jet pump (impeller, stator, nozzle, steering, reverse)**
- New Dexterity's results:
  - Best thrust: a 4-blade, 40 mm pitch impeller with a 30 mm nozzle gave 4.5 kg static at 38% efficiency, but it performed poorly in the second test (a thrust versus jet-velocity trade-off). Balanced choice: 3 blades, 40 mm pitch, 25 mm nozzle.
  - A smaller hub is more efficient at high flow. The best pitch must be found by testing with the motor and nozzle.
  - The stator vane count should be chosen from the impeller blade count (no number given). The impeller is printed with a D-slot that fits the shaft key.
  - Steering by thrust vectoring at ±30°; the reversing bucket deflects the flow at 45°.
  - [hackaday.io log 199174](https://www.hackaday.io/project/182005/log/199174-updated-waterjet-design)
- The M-Jet 30 uses a single-blade impeller for efficiency and a 4-path nozzle to shorten the pump. (search excerpt) — [CGTrader M-Jet 30](https://cgtrader.com/3d-print-models/hobby-diy/other/m-jet-3d-printable-jet-drive-for-rc-boats)

**Ducted fans (EDF) and radial impellers**
- Ducted fan thrust drops as tip clearance grows, because tip leakage increases. — [EBSCO abstract, ducted fans for large-scale electric aircraft](https://www.ebsco.com/articles/engineering/8ea77918-cfeb-5b35-b638-cdf053bb14d3/aerodynamic-performance-of-ducted-fans-for-large-scale-electric-propulsion-aircraft-under-variable-operating-conditions/) (search excerpt)
- An EDF design-parameter study names blade-to-wall clearance among the most important parameters, alongside blade count and fan diameter. — [MDPI Applied Sciences 13(5) 2787](https://www.mdpi.com/2076-3417/13/5/2787/pdf) (search excerpt)
- DARcorporation's EDF whitepaper:
  - The duct is printed in sections on a Formlabs Form2. Eight sections alternate, with every other one carrying a slot for a stator, so the stators are captured between printed rings.
  - [DARcorporation Ducted Fan Whitepaper Rev. B](https://www.darcorp.com/wp-content/uploads/2023/07/DARcorporation-Ducted-Fan-Whitepaper-Rev.-B.pdf) (search excerpt)
- An Embry-Riddle 2026 poster studies the efficiency gains of printed fans and ducts with pre- and post-processing. — [ERAU Discovery Day 2026](https://commons.erau.edu/discovery-day/db-discovery-day-2026/poster-session/82) (search excerpt; no numbers)
- QuadMovr radial impeller: 0.3 mm impeller-to-housing gap on a 60 mm wheel, PETG, 5 walls, 0% infill (see Q1). — [DroneXL 2026](https://dronexl.co/2026/09/20/quadmovr-3d-printed-radial-impeller-drone/)

**Hovercraft skirts, lift and thrust**
- Skirt types, easiest to hardest to build: bag, wall, finger. The skirt is "the most critical component". A finger skirt is many small triangular segments and handles rougher terrain. — [UNL lab handout](https://cse.unl.edu/~carrick/courses/2011/436/lab1/lab1.pdf) (search excerpt)
- A vented bag skirt is called the best compromise of ease, cost and efficiency. — [Instructables Custom Hovercraft Skirt](https://www.instructables.com/Custom-Hovercraft-Skirt) (search excerpt)
- Two-motor layouts are common: one lift fan and one thrust fan, with the skirt often a trash bag. In plenum designs the lift air hits a plenum that turns it sideways to inflate the skirt. — [Hackster DIY RC hovercraft](https://blog.hackster.io/diy-radio-controlled-hovercraft-5c325d1c7cdf); [Hackaday 2019 garbage-bag skirt](https://hackaday.com/2019/03/07/a-garbage-bag-skirt-is-fit-for-a-hovercraft) (search excerpts)
- A TPU finger skirt printed in one piece and screwed on (Swamp Thing v2; see Q1). — [Printables 411700](https://www.printables.com/model/411700-swamp-thing-v2)
- One hovercraft STL designer advises against printing thrust props: "3D printed props tend to disintegrate or become very heavy". — [stlfinder hovercraft](https://stlfinder.com/model/hovercraft-z99QR5k3/1975427) (search excerpt)
- Student design reports (Olin, Rochester, Oregon State ASME IAM3D) document printed hovercraft. — [Olin hoverbois mechanical](https://olincollege.github.io/pie-2022-03/hoverbois/docs/mechanical); [OSU IAM3D report](https://events.engineering.oregonstate.edu/sites/expo.engr.oregonstate.edu/files/osu_iam3d_hovercraft_design_report_1_0.pdf) (search excerpts; not opened)

**Wing spars and joiners**
- One general UAV guide gives the main spar of a printed wing as typically a round carbon tube, 8–16 mm for 1–3 m spans. — [UAVModel blog, "The case for 3D printed wing structures"](https://blog.uavmodel.com/the-case-for-3d-printed-wing-structures/) (search excerpt; general practice, not tied to a kit)
- One Instructables build uses a 16 mm carbon tail boom and a 3–4 mm carbon wing spar. — [Instructables "Design and Build Your Own 3D Printed RC Plane"](https://www.instructables.com/Design-and-Build-Your-Own-3D-Printed-RC-Plane) (search excerpt)

### Inferences
Proposed generators. Each would be a new OmiGears or OmiPower command; the parameters come from the standards above.

- **Drone frame plate and arm** (OmiChassis or OmiPower):
  - Stack pattern 20×20, 25.5×25.5 or 30.5×30.5. Hole size for M2 or M3, or about 3.5 mm for grommets.
  - Motor pattern 9×9 or 12×12 (M2), 16×16 or 16×19 (M3), 19×19 or 25×25.
  - Arm length from prop diameter plus a tip clearance, and an X or H layout.
  - A screw-length check: motor-mount thickness plus clearance must stay under the screw's reach to the windings.
  - Because of the diagonal-versus-side conflict, label patterns as "hole spacing (side)" and show the diagonal (side × √2) in the hint.
- **FPV camera cradle (TPU):**
  - Camera width 14, 19, 21 or 26–28 mm, side-screw M2 position, tilt angle range and uptilt markings.
  - A TPU undersize factor defaulting to about −2%, per the 98% advice.
  - The mount base reuses the stack or standoff patterns.
- **Prop adapter, collet and spinner:**
  - Motor shaft 2, 3, 3.17, 4, 5 or 6 mm. Prop-shaft output: a printed boss of 5, 6 or 8 mm, or a 1/4-28 / M5 / M6 printed thread (flagged as weak; see Q3).
  - Collet slot count (3–4) and taper, a set-screw boss, and an O-ring prop-saver hook spaced for 2 × 20 mm O-rings.
  - Spinner: base diameter, length and ogive profile, plus a back plate with the prop-blade slots.
  - Printed collets are a weak-point candidate. Suggest a printed sleeve over a metal collet, or a clamp hub like OmiDrive's.
- **Pushrod kit:**
  - Z-bend keeper and horn holes sized from the wire (1.0, 1.2, 1.5 or 2 mm wire, plus a 0.1–0.2 mm clearance as a parameter).
  - An M2 / 2-56 clevis boss for horns.
  - A pushrod guide tube with an exit angle.
  - These complete the earlier horn and hinge proposal.
- **Water-jet pump** (OmiGears "rotor" family, beside the marine prop):
  - Duct bore D, impeller blades (1–4) and pitch (default 40 mm for a roughly 30–35 mm class jet), hub-to-tip ratio, tip clearance.
  - Stator vane count chosen co-prime with the impeller blades, so that blade passing does not line up.
  - Nozzle exit diameter as a ratio to D (25 and 30 mm in the data), a steering nozzle on a vertical pivot with ±30° stops and a servo-arm boss.
  - A reversing bucket at a 45° deflection on its own pivot, a raked intake grate, and a bearing seat (MR84 per the earlier notes).
  - A shaft D-slot or key.
- **EDF / ducted rotor / radial lift fan:**
  - Duct ID, a rotor sized from duct ID minus 2 × tip clearance (default 0.3 mm from QuadMovr), and a bell-mouth inlet radius.
  - Stator count with a captured-ring assembly (DARcorp alternating sections), so stators print flat and are trapped.
  - Motor pattern as above; an optional T-mount hub (2 × M2, 1.5 mm centre).
  - The same generator covers a hovercraft lift fan and an airboat ducted thrust fan.
- **Hovercraft skirt:**
  - A finger-skirt ring (TPU) from hull perimeter, finger count, finger height (hover gap) and a screw-flange pitch.
  - A bag-skirt template mode would give a flat pattern to cut from film, not a print; a DXF via OmiLaser is a natural fit.
  - A plenum divider that sets the lift and thrust split.
- **Airboat cage:** a ring guard around the prop disc (prop diameter + clearance), spoke count, rudder posts mounted downstream in the slipstream, and a mount plate on the motor pattern. No specific source was found (see Gaps).
- **Spar and joiner:**
  - Spar tube OD (3, 4, 6, 8, 10, 12, 16 mm per sources) with a socket depth of about one chord fraction and a glue groove.
  - Dowel-pin alignment holes (3DAeroventures, Planeprint).
  - A joiner sleeve for two wing halves.

### Gaps
- Z-bend clearance and horn hole size for each wire diameter: no source gave numbers.
- Standard FPV camera side-screw positions and drone arm thickness or arm-width rules: not found.
- Impeller-to-duct clearance for printed water jets, and stator counts: not found. New Dexterity gives no figures, and M-Jet geometry is behind a paywall.
- Airboat cage geometry and rules (prop-to-cage clearance, rudder area in the slipstream) were not researched successfully. No source was found in this round.
- Hovercraft lift-fan sizing (cushion pressure = weight / cushion area, and the flow needed) was not sourced. That formula is standard physics, but no hobby source was read.
- Drone landing gear and TPU damper ball sizes: not covered.
- Dimensions and pitch of the T-mount motor hub beyond "2 × M2, 1.5 mm centre": not found.

---

## Q3. How do printed propellers and impellers fare (efficiency, balancing, failure), and which design choices matter?

### Takeaway
Printed props fly but are a few percent to about 10% less efficient than moulded ones, and open printed props break in any crash. Stiffness, meaning tip deflection, limits a printed blade before stress does, so a generator should check deflection and default to thicker, lower-aspect, stiffer airfoils. The things that help:
- Orient the rasters along the span, with continuous perimeters at the root.
- Duct or shroud the rotor.
- Use PETG or nylon.
- Mirror for counter-rotation, and balance after printing.

### Cited Findings
- A PLA replica of a DJI 9455S propeller gave 9–11% less thrust than the commercial one above 4000 rpm. The authors blame FDM surface roughness, stiffness and geometric deviation. (search excerpt) — [Preprints.org 202606.2074](https://www.preprints.org/manuscript/202606.2074)
- **IJAME study:** FDM and SLA props were printed in ABS and PLA. A NACA 4412 blade gave 15.86% more static thrust and 9.32% higher efficiency than Clark-Y. (search excerpt) — [IJAME (UMP) article 11113](https://journal.ump.edu.my/index.php/ijame/article/view/11113)
- **Popișter 2025 (Polymers):** compares PETG, TPU and resin, and a toroidal against a conventional 3-blade prop, on thrust, strength, noise and heat. (search excerpt; numbers not retrieved) — [MDPI Polymers 17(11) 1466](https://www.mdpi.com/2073-4360/17/11/1466)
- An FDM toroidal prototype delaminated at 21,000 rpm (239 g thrust). (search excerpt) — [Frontiers search result context](https://www.frontiersin.org/journals/mechanical-engineering/articles/10.3389/fmech.2026.1948017/full); the original toroidal study was not identified, so attribution is uncertain.
- **Talhi, Djeffal and Ghoul (2026, Frontiers in Mechanical Engineering):** a 2-blade, 9.4 in PETG prop for a 1.8 kg F450-class quad, designed for 4.5 N per rotor. Read directly. Findings:
  - The aerodynamically best blade (APC planform, E63 airfoil, 68.26% figure of merit) **failed the stiffness limit**. The limit was 0.03R tip deflection (3.6 mm), and the E63 candidates deflected 5.81–9.00 mm while their stress was under 40 MPa.
  - Chosen design: APC planform with the E216 airfoil, 65.30% FoM, 1.89 mm deflection, 14.80 MPa. After twist optimisation: 67.35% FoM, about 11% lower rpm, but 2.75 mm deflection.
  - Lower rpm reduces centrifugal stiffening, so a stiffness margin must be kept after slowing down.
  - Planform scaled to 9.4 in at 4 N: APC-derived needs 5100–5200 rpm, DJI-derived 5680–5800, T-Motor-derived 6400–6450.
  - Recommendations: rasters along the spanwise load path, no weak interlayer plane across the root, continuous root perimeters with a gradual thickness transition, static proof-load and dynamic balance checks, and coupon tests. A 20% drop in effective modulus would use most of the margin.
  - Limits: the PETG properties are literature values, and the print settings were not fixed.
  - [Frontiers 2026](https://www.frontiersin.org/journals/mechanical-engineering/articles/10.3389/fmech.2026.1948017/full)
- RCLifeOn: PETG and PLA props both flew, unbalanced, and all broke even in soft crashes. Counter-rotating pairs come from mirroring. — [Hackaday 2018](https://hackaday.com/2018/01/06/3d-printed-propellers-take-to-the-skies)
- A Hackaday commenter suggested parametric OpenSCAD NACA-profile props exported at 10× size and scaled down in the slicer, to avoid faceting. — same page
- The radial-impeller quad flew unbalanced PETG impellers at 5 walls and 0% infill, with no efficiency data. The article expects shorter hover time than 3-inch props. — [DroneXL 2026](https://dronexl.co/2026/09/20/quadmovr-3d-printed-radial-impeller-drone/)
- Water jets: 38% best measured static efficiency (4 blades, 40 mm pitch, 30 mm nozzle); a smaller hub is better at high flow. — [hackaday.io New Dexterity](https://www.hackaday.io/project/182005/log/199174-updated-waterjet-design)
- Hovercraft thrust props: one designer says printed props "disintegrate or become very heavy". — [stlfinder hovercraft](https://stlfinder.com/model/hovercraft-z99QR5k3/1975427) (search excerpt)

### Inferences
- **Generator defaults for an air propeller** (same "rotor" family as the marine prop):
  - Diameter and pitch in inches or mm, written "D x P x B". Blade count 2–3, mirror for CW/CCW.
  - Airfoil choice: NACA 4412, Clark-Y or E216-like thick sections. Expose a minimum thickness ratio, because thin sections fail on deflection.
  - Root fillet and a gradual thickness ramp from hub to about 30% radius.
  - Hub sized for the collet or adapter. Export at true size with a fine tessellation option, since faceting matters.
  - A computed "tip-deflection estimate" warning, treating the blade as a cantilever beam with a material E entered by the user. It is a cheap check that encodes the Frontiers lesson.
- **Print guidance to attach:**
  - Print blades flat with the rasters spanwise (the paper's guidance).
  - PETG or nylon, never LW-PLA.
  - Balance by sanding the heavy blade.
  - For anything over a few thousand rpm without a duct, label the part a "test / bench" prop.
  - Prefer the EDF or ducted-rotor mode for flying printed rotors.
- **Expected penalty:** budget about 10% less thrust than a moulded equivalent (the DJI replica study). NACA 4412 is a better default than Clark-Y for printed props (IJAME).

### Gaps
- No source gave maximum safe tip speed by material for FDM props, beyond one 21,000 rpm delamination figure of uncertain origin.
- Balancing methods and tolerances specific to printed props were not sourced.
- Printed EDF rotors in hobby use, with thrust or efficiency against commercial 64/70 mm units: no data found.
- The 2025 Polymers paper's PETG and TPU thrust numbers were not retrieved.
- Popular printable FPV prop or EDF projects with published test data in 2026: none found besides QuadMovr, which has no data.

---

## Q4. Which techniques make light, strong airframes, and can they apply to car bodies, wings and covers?

### Takeaway
The proven recipe:
- A closed single-wall skin in LW-PLA or PLA, with ribs on a diagonal (geodesic-like) grid modelled to merge into the skin, so the whole part prints as one continuous perimeter.
- Spar or reinforcement channels sized for carbon tubes or press-in filament.
- The slicer set to vase mode or even-odd with a zero gap-closing radius.
- LW-PLA foaming controlled by temperature and flow (about 0.56–0.60 flow at 230–265 °C).

Solid inserts carry the loads, as the earlier notes found. The same geometry rules transfer directly to car bodies, covers and fairings: a thin skin with internal diagonal ribs, solid bosses only at fasteners.

### Cited Findings
- **Stanton's method:** diagonal-grid ribs, lightening holes, a spar cylinder, and ribs split into quadrants and merged with the shell, so the slicer sees one continuous external perimeter. Best on straight constant-profile wings, adaptable to taper or sweep. — [Hackaday 2022](https://hackaday.com/2022/08/26/a-guide-to-3d-printing-model-aircraft-wings)
- **Slicer settings for RC model files:**
  - Even-odd slicing mode and gap-closing radius 0. Some designs, notably 3DLabPrint's, need even-odd mode.
  - Not every plane is designed for vase mode: on one older model, vase mode dropped sliced pieces and the part sliced correctly with it off.
  - (search excerpts) — [Bambu wiki, studio settings for RC models](https://wiki.bambulab.com/en/knowledge-sharing/studio-settings-for-rc-models); [Bambu forum, spiral vase mode for RC aircraft](https://forum.bambulab.com/t/using-spiral-vase-mode-for-rc-aircraft-models-wings-fuselage/259959); [Bambu forum, 3DLabPrint planes](https://forum.bambulab.com/t/3dlabprint-planes-any-ideas/6293)
- **LW-PLA settings:**
  - Nozzle 210–250 °C, bed 55–60 °C. Faster printing needs a higher temperature for the same expansion. — [Prusa help, LW-PLA](https://help.prusa3d.com/article/lw-pla_304914) (search excerpt)
  - Within a range, a higher temperature gives a larger foaming ratio for PLA Aero. — [Bambu wiki](https://wiki.bambulab.com/en/knowledge-sharing/studio-settings-for-rc-models) (search excerpt)
  - Higher temperatures increase foaming but cost quality through stringing and lost detail. — [UW–Madison additive lab, "Impact of printing parameters on PLA Aero weight"](https://additive-mfg.me.wisc.edu/?p=4081) (search excerpt)
  - One user printed 3DLabPrint PolyLight on a Bambu P1S at 265 °C, bed 60 °C, flow 0.60, with the auxiliary part-cooling fan at 0. — [Model Aviation, printing airplanes on a Bambu P1S](https://www.modelaviation.com/article/printing-airplanes-bambu-p1s) (search excerpt)
  - Another used flow 0.56 at 0.25 mm layers, a 230 °C first layer, and no retraction on layer change. — [Bambu forum LW-PLA part 3](https://forum.bambulab.com/t/printing-with-lightweight-pla-lw-pla-part-3-other-settings/9300) (search excerpt)
- **Hybrid construction:**
  - The Eclipson Spark can combine a PLA+ fuselage with LW-PLA wings and tail. — [air-rc Spark](https://www.air-rc.com/aircraft/Eclipson-Airplanes_Spark_spark) (search excerpt)
  - SDSU 2026: a vase-mode shell with bonded PLA internal reinforcement. — [SDSU project 37](https://mechanical.sdsu.edu/design-day/_files/2026/project37.pdf) (search excerpt)
  - An LW-PLA glider has two wing channels for PLA reinforcement. — [MakerWorld 3187790](https://makerworld.com/models/3187790) (search excerpt)
  - The NACA 4412 vase wing has double spars. — [Printables 519332](https://printables.com/model/519332-vase-mode-wing-with-double-wing-spars-naca-4412) (search excerpt)
- A mini Spitfire build printed parts thin and flat and bent them into shape afterwards. Another guide warns that printed aircraft often come out at twice the expected weight with high wing loading. (search excerpts) — [Instructables 3D Printed Mini RC Airplane](https://www.instructables.com/3D-Printed-Mini-RC-Airplane); [Instructables, designing a thin-walled printable R/C aircraft](https://www.instructables.com/Designing-a-3D-Printable-RC-Aircraft-Thin-Walled-L/)
- The PETG propeller paper's rule of rasters along the load path, with continuous perimeters at roots, generalises to any thin printed cantilever. — [Frontiers 2026](https://www.frontiersin.org/journals/mechanical-engineering/articles/10.3389/fmech.2026.1948017/full)

### Inferences
- **"Vase-ready shell" output mode for OmiPrint**, usable on wings, car bodies, covers, hatches and ducts:
  - Generate an outer skin plus internal ribs on a ±45° diagonal grid at spacing s.
  - Split the ribs into quadrants with tiny slits (one extrusion width) so the whole part stays one continuous path.
  - Add lightening holes in the ribs, and a spar tube channel with OD and clearance.
  - Emit a slicer note: vase mode or even-odd, gap-closing radius 0, 1 perimeter, no top or bottom.
  - Solid bosses (inserts, screw pads) stay separate bodies to print with 3+ perimeters, as the earlier notes found on the Ercoupe.
  - Pre-flight warnings: closed internal volumes, which break vase mode, and walls thinner than the nozzle.
- **Car bodies:** an RC car shell built this way, a skin with a diagonal rib grid in PETG or ASA rather than LW-PLA, would beat a solid-infill body on weight and stiffness. Mount posts become solid inserts. The Q2 spar channel becomes a body-post channel.
- **Wing-section generator:**
  - NACA 4-digit airfoil (4412 default), chord, span, taper, sweep and washout.
  - Spar count and positions (about 25% chord main, optional rear spar) with tube OD.
  - Rib grid spacing, and the vase-ready output above.
  - Auto-split into bed-length sections with joiner sockets.
  - It shares the NACA code with the propeller generator.
- **Material defaults by part type:**
  - LW-PLA for skins.
  - PLA or PETG for spar sockets and horns.
  - TPU for hinges, skirts and camera mounts.
  - PETG or nylon for rotors.
  - ASA or PETG for anything sun- or water-exposed.

### Gaps
- No source measured strength or weight for diagonal-rib vase wings against foam or balsa. A Hackaday comment claimed a comparison but it was unverified.
- Rib spacing, slit width and wall-thickness numbers for vase wings were not found in a primary source. Stanton's article gives none, and the 3DLabPrint and Eclipson manuals were not read.
- LW-PLA mechanical properties (density at a given foaming ratio, layer adhesion) were not sourced. The 3DLabPrint materials-page excerpt was ambiguous in the earlier notes too.
- No source applies vase-mode ribbed construction to RC car bodies. That transfer is my inference.
