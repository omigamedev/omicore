# Printable wheels, rims, tires, cast tires, tracks and DC motor mounts: part-level design data for parametric generators

Scope note: these notes cover part geometry for (1) wheel rims and hub interfaces, (2) TPU-printed tires, (3) printed molds for cast silicone or urethane tires, (4) continuous tracks with sprockets, idlers and road wheels, and (5) DC motor and gearmotor mounts. They leave out general FDM tolerances, battery holders and the broad survey of tracked vehicles. Research date: 2026-11-28.

Method notes:
- Motor dimensions were read directly from manufacturer drawings: the Mabuchi catalog PDF, the Pololu PDFs and the Adafruit drawing.
- Many maker-site pages (Printables, MakerWorld, Cults3D, Thingiverse mirrors, Instructables, Markforged, rcdrone.top, RC10Talk) returned HTTP 403. Where a fact comes only from a search-result snippet of such a page, it is marked "(snippet)".
- The session's web-search budget ran out partway through the research, so several gaps below were not searched further.

---

## 1. Wheel rims: RC wheel classes and sizes, bead seat geometry, offset, spokes, beadlock rings, hub interfaces, print orientation

### Takeaway
The nominal RC wheel size (1.9", 2.2", 2.8", 3.8"…) is the diameter where the tire bead seats on the wheel, which is also the tire's inside diameter. In measured real wheels it equals the barrel outside diameter: about 48.3–48.6 mm for 1.9" and 55.9–56.8 mm for 2.2". The tire is held in a bead channel about 4–7 mm wide, between an outer lip 1.2–2.75 mm high and an inner ridge 0–3.5 mm high.

Hex interfaces follow the class: 12 mm for 1/10, 14 mm for some 1/10 monster trucks, 17 mm for 1/8 (with M12×1.0 serrated 17 mm nuts), and up to 24 mm for large trucks. A printed 12 mm hex pocket is modelled at 12.2–12.3 mm across flats and 4–4.7 mm deep, with a 4.2 mm axle hole for the M4 stub axle.

Crawler beadlock rings use M2 screws, roughly 2×M2×5 to M2×8; the count varies by design, from 5 to 24 screws per wheel.

### Cited Findings

**What the size number means and how tires fit**
- Tire and wheel sizes are in inches. The wheel's outside diameter equals the tire's inside diameter, so a 2.2" tire fits a 2.2" wheel; a 1.55" tire is too small and a 2.8" tire too big for a 2.2" wheel. Tires in the same size class can still differ in outside diameter because sidewall height differs. — [AMain Hobbies, Choosing the right off-road tires and wheels](https://amainhobbies.com/choosing-the-right-offroad-rc-tires-and-wheels/cp1106)
- A tire's inside diameter must match the wheel's outside diameter within 0.5 mm (snippet). — [EuroRC tire size chart](https://www.eurorc.com/page/100/rc-tire-size-chart--selection-guide-110-to-18-scale)
- Forum users disagree on what is measured:
  - One RC10Talk poster says the bead seat on a wheel labeled 2.2" is about 1.9" (snippet). — [RC10Talk](https://www.rc10talk.com/viewtopic.php?p=440989)
  - Another reports a Duratrax rim labeled 1.9" whose outer lip measured 2.3" (snippet). — [RC10Talk](https://www.rc10talk.com/viewtopic.php?p=440991)
  - Conflict: these are lip and bead measurements of particular wheels. They contradict the AMain and EuroRC definition only if the "nominal" number is read as the lip diameter.

**Size classes and hex sizes by vehicle class**

| Class | Wheel size | Hex | Source |
|---|---|---|---|
| 1/10 buggy | 2.2" most common | 12 mm (virtually all 1/10) | [AMain off-road](https://amainhobbies.com/choosing-the-right-offroad-rc-tires-and-wheels/cp1106) |
| 1/10 sport and monster trucks | 2.8" | 12 mm, some 14 mm | same |
| 1/8 buggy | 3.3", same front and rear | 17 mm | same |
| 1/8 monster trucks and truggies | 3.8" | 17 mm | same |
| 1/10 trail and crawler | 1.9" most common; 2.2" rock racers; 1.55" for scale looks | 12 mm | same |
| Large monster trucks | — | up to 24 mm; check the manual | same |
| 1/10 touring | 24 or 26 mm wide | 12 mm, "all brands" | [AMain on-road](https://amainhobbies.com/choosing-the-right-onroad-rc-tires-and-wheels/cp1119) |

- Hex size is measured flat to flat. — [AMain off-road](https://amainhobbies.com/choosing-the-right-offroad-rc-tires-and-wheels/cp1106)
- 1/8 wheels are retained by 17 mm serrated wheel nuts threaded M12×1.0 fine pitch (for example Tekno EB48, "any vehicle that uses a M12x1.0 fine thread pitch hub"). — [Adrenaline RC, Tekno 17 mm nut](https://www.adrenalinercracing.com/products/tekno-rc-aluminum-17mm-serrated-fine-thread-wheel-nut-gun-metal-4); [HobbyEtc, Tekno M12x1.0 nuts](https://store.hobbyetc.com/parts/view/88149)
- 1/10 axle stubs are threaded M4 for the wheel nut (for example a 1/10 crawler hub design notes "standard axle shafts are M4 threaded"), and aftermarket 12 mm hex sets ship with M4 lock nuts (snippets). — [MyMiniFactory wheel hubs](https://www.myminifactory.com/object/3d-print-wheel-hubs-190579); [desertcart HobbyPark 12 mm hex + M4 nuts](https://www.desertcart.co.za/products/163870990-hobbypark-aluminum-12mm-wheel-hex-nuts-and-m4-lock-nuts)

**1/10 touring and on-road rims**
- Several 26 mm touring rims are 26 mm wide and 52 mm in diameter: the HPI Vintage 5-spoke (0 mm offset, fits 190/200 mm touring bodies) and the HPI Mesh wheel. — [Crash n Bash, HPI 3816](https://crashnbashhobbies.com/parts-and-hop-ups/tires-and-wheels/tires-sponges/hpi-racing-3816-hpi-3816-vintage-5-spoke-26mm-black-0mm-offset-2.html); [HobbyEtc, HPI mesh 26 mm](https://store.hobbyetc.com/parts/view/1969); [Topline 52 × 26 mm drift wheel](https://www.adrenalinercracing.com/products/topline-long-champ-xr-4-drift-wheels-matte-silver-2-8mm-offset-w-12mm-hex)
- Offsets vary by product (snippets):
  - HPI TE37: −3 mm. — [eBay listing](https://www.ebay.ca/itm/375749865281)
  - Tamiya 6-spoke: +4 mm. — [Tamiya USA](https://www.tamiyausa.com/shop/wheels-spareoption/rc-red-plated-2pc-6-sp-wheels/26mm-width-offset-4/)
  - A 5-spoke set: 7.5 mm offset, sold with tires of 65 mm OD. — [eBay](https://www.ebay.de/itm/256689628330)
- Offset convention: zero offset means the hub mounting face is centred in the rim width. AMain's example is +3 mm, where the hub sits 3 mm behind the centreline. Extra negative offset is usually fine; extra positive offset can cause clearance problems. Wheels 30 mm wide or more may rub the shocks. — [AMain on-road](https://amainhobbies.com/choosing-the-right-onroad-rc-tires-and-wheels/cp1119)
- VTA wheels: fronts 26 mm wide with 0 offset; rears 31 mm wide with 6 mm offset. — same
- AMain lists ROAR competition limits of 24 mm maximum width and 50 mm maximum diameter. — same. Caution: the article does not say whether this is the tire or the wheel; verify against the current ROAR rulebook.
- Touring tire compounds and inserts: Sorex rubber 24R/28R/32R by track temperature; foam tires Shore 32–45. — same

**Measured bead seat and channel geometry of real wheels**
These figures come from the MIT-licensed wheel_studio OpenSCAD generator's presets, each modelled from a real wheel. Field meanings, from [wheel.scad](https://github.com/randall-frank/wheel_studio/blob/HEAD/src/wheel.scad):
- `shroud_dia`: barrel inside diameter. The barrel OD is `shroud_dia + 2·shroud_thickness`.
- `chan_outer_height` and `chan_thickness`: the outer lip ring.
- `chan_width`: the bead channel between the lip and the inner ridge.
- `chan_inner_height`: the inner ridge.
- `hex_size` and `hex_depth`: hex pocket across flats and depth.
- `wheel_pin_hole_dia`: axle hole.
- `hub_face_offset`: hub position from the inner face.

Preset files: [team_wheels.json](https://github.com/randall-frank/wheel_studio/blob/HEAD/src/presets/team_wheels.json), [axial_wheels.json](https://github.com/randall-frank/wheel_studio/blob/HEAD/src/presets/axial_wheels.json), [tamyia_wheels.json](https://github.com/randall-frank/wheel_studio/blob/HEAD/src/presets/tamyia_wheels.json), [kyo_wheels.json](https://github.com/randall-frank/wheel_studio/blob/HEAD/src/presets/kyo_wheels.json), [rlaarlo_wheels.json](https://github.com/randall-frank/wheel_studio/blob/HEAD/src/presets/rlaarlo_wheels.json). All dimensions in mm.

| Preset (real wheel) | barrel ID / wall | → barrel (bead) OD | width | lip h × t | channel w | inner ridge h | hex AF / depth | axle hole | hub Ø | hub face offset |
|---|---|---|---|---|---|---|---|---|---|---|
| Axial SCX-10 1.9 | 45 / 1.75 | 48.5 | 26.5 | 2.0 × 1.7 | 4.0 | 1.0 | 12.3 / 4 | 4.2 | 18.0 | 5.4 |
| Rlaarlo XTS 1.9 | 45.6 / 1.5 | 48.6 | 26 | 2.0 × 1.0 | 4.27 | 1.0 | 12.2 / 4.5 | 4.2 | 18 | 5.5 |
| Tamiya BBX | 45.4 / 1.5 | 48.4 | 25.9 | 2.0 × 2.0 | 4.1 | 1.0 | 12.3 / 4 | 4.2 | 17.6 | 13.9 |
| Tamiya F-150 (TA02T) | 45.6 / 1.2 | 48.0 | 26.0 | 1.95 × 2.0 | 4.3 | 1.95 | 12.3 / 4.7 | 4.2 | 17.0 | 12.0 |
| Kyosho Fazer Mk2 | 46 / 1.2 | 48.4 | 24.3 | 2.0 × 1.2 | 3.7 | 1.0 | 12.3 / 4 | 4.2 | 17 | 13.8 |
| TA B74 front (2.2 buggy) | 53.9 / 1.0 | 55.9 | 26.8 | 2.3 × 1.0 | 5.9 | 1.5 | 12.3 / 4 | 4.2 | 16.5 | 20.38 |
| TA B74 rear | 53.9 / 1.0 | 55.9 | 37.8 | 2.3 × 1.0 | 5.9 | 1.5 | 12.3 / 4 | 4.2 | 17.8 | 20.38 |
| TA B64 / TLR 22 front | 53.9 / 1.0 | 55.9 | 25.6 | 2.3 × 1.2 | 5.5 | 1.5 | 12.3 / 4 | 4.2 | 17.7 | 19.6 |
| TA B64 / TLR 22 rear | 53.9 / 1.0 | 55.9 | 38.2 | 2.3 × 1.2 | 5.5 | 1.5 | 12.3 / 4 | 4.2 | 17.7 | 23.2 |
| Kyosho Lazer front / rear | 53.8 / 1.5 | 56.8 | 28.6 / 34.9 | 2.75 × 1.5 | 5.7 | 2.5 | 12.3 / 4 | 4.2 | 16.8 | 15.7 / 19.7 |
| Rlaarlo XTS 2.2 | 55 / 1.5 | 58.0 | 27 | 2.0 × 1.0 | 5.9 | 2.0 | 12.2 / 4.5 | 4.2 | 19 | 10 |
| Kyosho Ultima rear | 48.0 / 1.5 | 51.0 | 33.6 | 1.5 × 1.5 | 7 | 3.5 | 12.3 / 4 | 4.2 | 17.0 | 16.6 |
| Kyosho Ultima front | 48.0 / 1.0 | 50.0 | 20.5 | 1.2 × 1.0 | 7 | 0 | 9.2 / 4 | 6 | 12.0 | 5.5 |

- The "→ barrel (bead) OD" column is computed from the preset fields with the code's formula `shroud_dia + 2·shroud_thickness`.
- Generator defaults:
  - Air holes Ø2.0 mm, four through the barrel at mid-width (tire vent).
  - "Hub pin inset diameter" 14.0 mm and "hub pin depth" 3.0 mm. The code comment says only `hub_pin_depth` covers the axle pin "to insure the nut can be affixed", which reads as a Ø14 recess so the wheel nut reaches the axle stub.
  - Spoke count, spoke duty (solid fraction of each 360/n slot), spoke twist and spoke holes are parameters.

  — [wheel_studio wheel.scad](https://github.com/randall-frank/wheel_studio/blob/HEAD/src/wheel.scad)
- The README: the model is a shroud (outer cylinder) and hub (inner cylinder) joined by spokes; two optional channels on the shroud guide where tires are glued; plate orientation affects print results. — [wheel_studio README](https://github.com/randall-frank/wheel_studio)

**How other generators parameterize wheels**
- "Highly Configurable Wheel" (OpenSCAD, 46 parameters):

  | Group | Parameters |
  |---|---|
  | Wheel and tire | wheelWidth; o-ring tire cross-section `tireCSDiameter`; tireID; tireStretch 1+0–5 % |
  | Rim | rimHeight (not smaller than the o-ring radius); encoder timing holes |
  | Tread styles | none, cross, o-rings, squares, spheres, cylindersX/Y/Z, spikes, slots, x, zigX, v |
  | Tread layout | knobSize [across, along, protrusion]; radialTreadSets; numberOfKnobs; staggerOffset |
  | Spoke styles | biohazard, circle, circlefit, diamond, fill, line, none, rectangle, spiral |
  | Hub | hubDiameter, hubHeight, shaftDiameter, flatted shaft; set screws with captive nut |
  | Servo horn | servo-horn hole patterns |

  Default captive nut for the M3 set screw: 5.4 mm across flats × 2.3 mm thick. — [Highly-Configurable-Wheel (GitHub)](https://github.com/alexfranke/Highly-Configurable-Wheel)
- OpenWheel (OpenSCAD) parameterizes wheel radius, thickness, axle diameter, bolt pattern, spoke count and screw holes around the axle. Tires and tracks are printed in NinjaFlex or Semiflex. — [Hackaday on OpenWheel](https://hackaday.com/2016/11/28/parametric-3d-printable-wheels-and-treads); [openWheel GitHub](https://github.com/sarinkhan/openWheel)

**Beadlock rings (crawlers)**
- Locked Up RC 1.9" ring:
  - Aluminium, 3 mm wide, drilled to the Axial 1.9" beadlock pattern.
  - On its "Easy Mount" wheels only 6 screws hold the ring to the wheel; 18 more screws thread into the ring (optional).
  - Suggested hardware M2×7 or M2×8, with M2×8 or shorter for the rest.
  - The ring also has 12 M3×0.5 tapped accessory holes.
  - The article is internally inconsistent: "12 tapped holes" vs "18 screws". — [RC Car Action, Locked Up RC ring](https://www.rccaraction.com/?p=331184)
- RC4WD Level 8 Bully Pro 6 1.9" beadlock: outer ring bolts are M2×6 mm (snippet). — [AMain RC4WD Bully Pro 6](https://www.amainhobbies.com/rc4wd-level-8-bully-pro-6-1.9-beadlock-wheels-grey-4-rc4zw0300/p1001600)
- Scale beadlock ring hardware is sold as M2×5 mm. — [Little Guy Racing](https://littleguyracingparts.com/en-ca/products/scale-beadlock-ring-bolt-hardware-m2-x-5mm)
- Bulk beadlock screw packs for 1.9"/2.2" rims are M2×4 (snippet). — [Walmart listing](https://www.walmart.com/ip/18325768149)
- A 3D-printed "Freewheel" 1.9" beadlock rim uses 5 × M2×12 screws plus nuts per wheel (snippet). — [MyMiniFactory Freewheel beadlock 1.9](https://www.myminifactory.com/object/3d-print-27520)
- Trade-off: beadlocks hold the tire mechanically and are reusable but heavier; the weight helps low-RPM trail trucks and hurts high-speed models. — [AMain off-road](https://amainhobbies.com/choosing-the-right-offroad-rc-tires-and-wheels/cp1106)

**Robot hub interfaces**
- Pololu 12 mm hex wheel adapter (#2686):

  | Property | Value |
  |---|---|
  | Length | 20 mm |
  | Bore | for 6 mm round or D shafts |
  | Shaft clamp | 2 × M3 set screws (1.5 mm hex key) |
  | Wheel retention | wheel side tapped M4; supplied 8 mm M4 screws hold the wheel |
  | Intended wheels | hobby RC wheels with a 12 mm hex, e.g. 120×60 mm Wild Thumper |

  — [Pololu 2686](https://www.pololu.com/product/2686)
- Pololu sells 12 mm hex adapters and universal aluminium hubs (M3 or #4-40 holes) for its 6 mm 37D shafts. — [Pololu 37D category](https://www.pololu.com/category/116/37d-metal-gearmotors)
- Shaft data for D-shaft hubs is given in section 5: micro metal 3 mm D with 2.5 mm across the flat; 25D 4 mm D; 37D 6 mm D; TT 5.4 mm double-D with 3.7 mm flats.
- Ball bearings used in printed wheels and road wheels of documented tank builds:
  - 624: 4×13×5 mm
  - 686: 6×13×5 mm
  - 684: 4×9×4 mm

  — [HowToMechatronics BEAST tank](https://howtomechatronics.com/projects/making-a-beast-of-a-3d-printed-rc-tank-with-dual-speed-gearbox/); [HowToMechatronics 3D printed tank](https://howtomechatronics.com/projects/fully-3d-printed-tank-tracked-robot-platform/)

### Inferences
**Nominal size to bead seat diameter.** Convert the nominal size to mm (×25.4):

| Nominal | mm |
|---|---|
| 1.0" | 25.4 |
| 1.55" | 39.37 |
| 1.9" | 48.26 |
| 2.2" | 55.88 |
| 2.8" | 71.12 |
| 3.0" | 76.2 |
| 3.3" | 83.82 |
| 3.8" | 96.52 |

The presets confirm that barrel OD ≈ nominal: 1.9" rims measure 48.0–48.6 mm and 2.2" buggy rims 55.9 mm. Some brands run larger (Kyosho Lazer 56.8, Rlaarlo 2.2 at 58.0). Make the bead seat diameter the primary parameter, defaulting to nominal × 25.4, and expose ±1 mm.

**Glue-on rim parameter set.** Suggested defaults:
- Wall 1.0–1.75 mm (presets).
- Outer lip 2.0–2.3 mm high × 1.0–1.7 mm thick.
- Bead channel 4–6 mm wide (1.9" ≈ 4 mm, 2.2" buggy ≈ 5.5–5.9 mm).
- Inner ridge 1.0–1.5 mm high, the same on both sides.
- 4 × Ø2 mm vent holes at mid-barrel.

**12 mm hex hub defaults.**
- Pocket 12.2–12.3 mm AF, 4–4.7 mm deep.
- Axle hole 4.2 mm.
- Nut counterbore Ø14 mm on the outer face.
- Hub boss Ø17–19 mm.
- Wheel offset driven by the hub face position relative to rim centre (the AMain convention: + = hub face inboard of centreline).
- 17 mm hex for 1/8, with a 12 mm axle hole for the M12×1.0 nut thread. The axle bore size for 17 mm hubs is not verified; see Gaps.

**Beadlock defaults.**
- M2 screws, 5–8 mm long.
- 6–24 screws per ring, scaling with diameter.
- A printed ring 3–4 mm thick; the aluminium Locked Up ring is 3 mm.
- Printed rims should use heat-set inserts or captive M2 nuts: the printed Freewheel rim uses M2×12 + nuts.

**Print orientation.** Print rims with the axle vertical, face down, so the bead seat circles are XY-plane circles. This gives round beads and no supports for the channel walls. It is consistent with the wheel_studio note that orientation matters, but no source tested orientations.

### Gaps
- The 12 mm hex drive pin size (commonly cited as 2 mm × 10 mm) and the hex hub thickness options (4/5/6 mm) were not confirmed by a fetched source. The pin lives inside the hex hub, so a wheel generator needs only the hex pocket.
- No source gave axle bore or nut-face geometry for 17 mm or 24 mm hex wheels, beyond the M12×1.0 nut thread.
- Micro scale (1/24–1/28, e.g. SCX24, FCX24, Mini-Z) wheel hex or pin interfaces and rim sizes: not found. The web-search budget was exhausted before this was searched.
- Short course 2.2"/3.0" and monster 2.8"/3.8" bead channel dimensions: no measured presets found.
- LEGO cross-axle and servo-spline hub dimensions: not researched (no source fetched).
- No authoritative source on spoke designs that print well was found. Only generator spoke styles are documented above.

---

## 2. TPU tires: Shore hardness, wall and infill strategy, tread patterns, bead fit, failure modes, generator parameters

### Takeaway
Printed TPU tires use TPU of 82A–95A. Common settings:
- 2–3 perimeters around a low-density gyroid core: about 10 % for tires, 15–20 % for a firmer tire, 4–6 % for foam-replacing inserts.
- Slow printing, 25–50 mm/s.

Several makers and testers report that even the softest printable TPU is much stiffer than RC tire rubber, which is roughly 20–30A. Cast urethane (about 30A) out-gripped printed TPU in a 2024 comparison; printed TPU came second and PLA and Flex Seal were worst. TPU tracks or tires can grow with heat and slip off.

Generators build treads from parametric primitives: knob or block arrays with stagger, chevrons ("v"), zig-zags, pins or spikes, and ribs.

### Cited Findings
- A 1/10 TPU tire listing recommends TPU from Shore 82A to 95A with gyroid infill at 10 %, rising to 15–20 % for a firmer tire (snippet). — [MakerWorld 2821172](https://makerworld.com/en/models/2821172)
- Tread-bearing tires are usually printed with 2–3 perimeters and 10–15 % infill for lateral stiffness, at 30–50 mm/s to keep extrusion even and avoid stringing in the tread. This comes from a search summary of these listings; the exact page for each number was not identified. — [MakerWorld 3313771](https://makerworld.com/en/models/3313771); [Cults3D 1.9" tire, no foam needed](https://cults3d.com/ja/3d-model/ge-mu/1-9-inch-rc-tires-no-foam-inserts-needed)
- TPU tire inserts that replace foam:
  - One 1.9" insert uses about 6 % gyroid; another about 4 % gyroid (snippets). — [Cults3D 1.9 class 0 insert](https://cults3d.com/en/3d-model/various/1-9-class-0-3-85-3-9-tire-insert-foam-for-rc-crawler); [Cults3D 1.9 × 5.4 insert](https://cults3d.com/en/3d-model/various/1-9-x-5-4-tire-insert-foam-pl-boggers)
  - "FlexCore RC" is a parametric OpenSCAD insert (BOSL2 required). v1.02 adds a tread generator. The designer suggests a very soft outer ring (NinjaTek 85A) with a firmer inner part (Overture 95A) (snippet). — [Printables FlexCore RC](https://www.printables.com/model/1612190-flexcore-rc-experimental-parametric-tpu-tire-inser)
- Reader print recipe for TPU treads: about 25 mm/s, temperature just below where the filament bubbles, 0.6 mm nozzle, 0.4 mm layers. — [Hackaday 2019 comments](https://hackaday.com/2019/01/30/3d-printed-wheels-get-some-much-needed-grip)
- Grip versus hardness:
  - TPU was rejected for tires as "much too rigid and stiff", which gives poor grip; soft cast resins were recommended instead. — [Make: NickCNC tire molds](https://makezine.com/article/digital-fabrication/3d-printing-workshop/how-to-3d-print-a-mold-to-cast-your-own-r-c-tires-at-home/)
  - Flexible SLA resin is about 60–70A versus about 20–30A for real tire rubber. — [Paul's DIY blog (positron96)](https://positron96.gitlab.io/2025/02/17/silicone-updates.html)
- Comparative test (Excessive Overkill, summarized by Hackaday, Oct 2024):
  - Four sets were tested: PLA knobby; ABS coated with Flex Seal; a TPU tire on a PLA rim; and urethane cast onto a PLA rim in a five-piece mold.
  - Methods: static and dynamic friction torque, a destructive wear test against concrete, and timed laps on mixed surfaces.
  - The article withholds numbers and calls the results mixed.
  - Commenters report: cast urethane best, then printed TPU, with PLA and Flex Seal poor; filament tires were slowest and wore fastest on asphalt.
  - A commenter identifies the urethane as Smooth-On ReoFlex 30.

  — [Hackaday, 3D printed tires by the numbers](https://hackaday.com/2024/10/24/3d-printed-tires-by-the-numbers)
- Heat failure: under heavy use or high speed, "TPU tracks will expand with the heat, and can slip off the wheels". The recommended high-performance layout is rigid links with TPU pads. — [Bambu Lab forum](https://forum.bambulab.com/t/printing-my-first-tank-need-advice-with-the-tracks/231357)
- O-ring style tires on printed rims: the Highly Configurable Wheel sizes the tire from the cross-section diameter and inside diameter, with tireStretch = 1 + 0–5 %. rimHeight must be at least the o-ring radius. — [Highly-Configurable-Wheel](https://github.com/alexfranke/Highly-Configurable-Wheel)
- Tread primitives in generators:
  - Highly Configurable Wheel treadStyle options: cross, o-rings, squares, spheres, cylindersX (across), cylindersY (along), cylindersZ (radial pins), spikes, slots, x, zigX, v (chevron). Layout: knobSize [across, along, protrusion], number of knobs per row, radial sets of two rows, staggerOffset and line thickness. — [Highly-Configurable-Wheel](https://github.com/alexfranke/Highly-Configurable-Wheel)
  - An OpenSCAD Customizer "Tires" design for TPU exposes tread pattern and tread depth (snippet). — [3dgo mirror of Thingiverse 7317402](https://3dgo.app/models/thingiverse/7317402)
- OpenWheel's TPU tyre module: a flexible band whose inside carries bumps matching the rim's bumps. The band thickness is a parameter, and external tread bumps are a count and thickness. — [openWheel3.scad](https://github.com/sarinkhan/openWheel)
- Mounting on the rim:
  - Glue-mount tires need glue (factory pre-mounted versions exist); beadlocks clamp mechanically. — [AMain off-road](https://amainhobbies.com/choosing-the-right-offroad-rc-tires-and-wheels/cp1106)
  - wheel_studio models two bead channels "to guide where the tires are glued". — [wheel_studio](https://github.com/randall-frank/wheel_studio)
  - Small cast silicone tires are fitted with a thin film of cyanoacrylate. — [Hackaday 2021](https://hackaday.com/2021/04/05/solid-tips-for-casting-colored-silicone-tires)

### Inferences
**Parameter set for a printed TPU tire generator:**

| Parameter | Suggested value |
|---|---|
| Bead inside diameter | rim bead OD − 0 to 0.5 mm interference, following EuroRC's ±0.5 mm match |
| Bead width | rim channel width − 0.2 mm |
| Bead thickness | fills the channel to lip height (2.0–2.3 mm) |
| Sidewall | 2–3 perimeters, about 0.8–1.3 mm with a 0.4 mm nozzle |
| Carcass | gyroid at 4–20 % (default 10 %) |
| Tread layer | solid, 1–1.5 mm |
| Tread lugs | separate parametric primitives |

Tread lugs by surface:
- Asphalt or carpet: low-profile pins or ribs, under 1 mm.
- Dirt: staggered blocks or chevrons, 2–3 mm.
- Crawling: tall lugs with siping.

All of these values are extrapolations from the snippets above, not tested values.

**Bead retention.** TPU's low friction and thermal growth argue for mechanical retention: a beadlock ring, or a bead lip that snaps into the rim channel. Glue remains an option. This follows the Bambu forum heat-slip report and AMain's beadlock description.

**Hardness choice.** Choose the TPU hardness by printer capability: 95A prints reliably, while 85A and below needs a direct drive. Expect less grip than cast 30A urethane, which is the main reason to offer mold generation (section 3) as an alternative.

### Gaps
- No fetched source quantified TPU tire friction coefficients or Shore-versus-grip data. The Hackaday 2024 piece withholds numbers.
- Delamination failure data (layer splitting under sidewall flex) and how wall count affects it: no source found.
- NinjaTek's product pages (NinjaFlex 85A, Cheetah 95A, Chinchilla 75A) could not be fetched (HTTP 522), so the hardness and elongation figures are not cited here.
- Exact parameter lists of the FlexCore and "OpenSCAD Tires" generators: the pages returned 403.

---

## 3. Cast tires in 3D-printed molds: mold design, materials, release and sealing, cure inhibition, tread negatives, examples

### Takeaway
Two practical routes are documented:
1. A 2- to 5-piece printed negative mold (outer shells carrying the tread as a negative, plus the rim or a core) filled with urethane or silicone.
2. A printed positive tire pattern, from which a silicone mold is made, then urethane is cast around a printed ribbed hub.

Urethane is the grip and wear choice:
- ReoFlex 30 or VytaFlex 30–60.
- 30–40A is soft and grippy; 60A is advised for carpet, where 40A wore in minutes.
- 60A is used for fast tracked vehicles.

Urethane sticks to almost everything, so it needs a release agent. Platinum silicones (Mold Star, Dragon Skin) release easily but are cure-inhibited by uncured SLA resin, sulfur, latex, tin silicone and fresh urethane or epoxy.

Smooth-On's tested recipe for printed patterns: seal with XTC-3D, let it cure, then apply Ease Release 200. Silicone tires bond poorly to rims and need mechanical retention.

### Cited Findings

**Materials (Smooth-On published data)**

Urethane rubbers:

| Product | Shore | Mix | Pot life | Demold or cure | Tear | Source |
|---|---|---|---|---|---|---|
| ReoFlex 30 | 30A | 1A:1B by volume and weight | 30 min | 16 h; optional post-cure 65 °C for 4–8 h | 82 pli | [ReoFlex 30](https://www.smooth-on.com/products/reoflex-30/) |
| VytaFlex 60 | 60A | 1A:1B by volume and weight | 60 min | 16 h at 23 °C; do not cure below 18 °C | 136 pli (Die C) | [VytaFlex 60](https://www.smooth-on.com/products/vytaflex-60/) |
| VytaFlex 10, 20, 30, 40, 45, 50 | 10A, 20A, 30A, 40A, 45A, 50A | — | — | — | 38, 60, 78, 82, 100, 102 pli | [Smooth-On urethane category](https://www.smooth-on.com/category/urethane-rubber/) |
| ReoFlex 20, 40, 50, 60 | 20A, 40A, 50A, 60A | — | — | — | 60, 85, 120, 132 pli | same |
| PMC-121/30 | 30A | — | 30 min | 16 h | — | same |
| PMC-724 | 40A | — | 20 min | 16 h | — | same |
| PMC-746 | 60A | — | 15 min | 16 h | — | same |
| PMC-780 | 80A | — | 25 min | 48 h | — | same |
| PMC-790 | 90A | — | 20 min | 48 h | — | same |
| Simpact 60A / 80A-II / 85A | 60A / 80A / 85A | — | — | — | tensile 990 / 2,295 / 1,573 psi | same |
| KX Flex 40 / 60 / 90 | 40A / 60A / 90A | — | 2.5 min | 24 h | — | same |

Further ReoFlex 30 and VytaFlex 60 data:
- ReoFlex 30: elongation 1,000 %, tensile 450 psi, viscosity 1,500 cps.
- VytaFlex 60: tensile 880 psi, elongation 480 %, viscosity 2,000 cps, shrinkage <0.001 in/in.

Platinum silicones:

| Product | Shore | Mix | Pot life | Cure | Tear | Source |
|---|---|---|---|---|---|---|
| Mold Star 30 | 30A | 1A:1B by volume (100:96 by weight) | 45 min | 6 h; 60 °C oven cuts a 1/2" section to about 10 min demold | 88 pli (Die B) | [Mold Star 30](https://www.smooth-on.com/products/mold-star-30/) |
| Mold Star 15 SLOW | 15A | — | 50 min | 4 h | — | [Smooth-On platinum category](https://www.smooth-on.com/category/platinum-silicone/) |
| Mold Star 16 FAST | 16A | — | 6 min | 30 min | — | same |
| Mold Star 19T | 19A | — | 3 min | 12 min | — | same |
| Mold Star 20T | 20A | — | 6 min | 30 min | — | same |
| Mold Star 31T | 30A | — | 5 min | 23 min | — | same |
| Dragon Skin 10 (Very Fast, Fast, Medium, Slow) | 10A | — | 4 / 8 / 20 / 45 min | 30 min / 75 min / 5 h / 7 h | — | same |
| Dragon Skin 20 | 20A | — | 25 min | 4 h | — | same |
| Dragon Skin 30 | 30A | 1A:1B | 45 min | 16 h | 108 pli | [Dragon Skin 30](https://www.smooth-on.com/products/dragon-skin-30/) |
| Smooth-Sil 940 / 950 / 960 | 40A / 50A / 60A | 100A:10B | — | — | — | [Smooth-On platinum category](https://www.smooth-on.com/category/platinum-silicone/) |
| SORTA-Clear 37 | 37A | 1:1 | — | — | — | same |
| SORTA-Clear 40 | 40A | 100:10 | — | — | — | same |

Further Mold Star 30 and Dragon Skin 30 data:
- Mold Star 30: elongation 339 %, viscosity 12,500 cps; optional degassing 2–3 min at 29 inHg.
- Dragon Skin 30: elongation 364 %, viscosity 20,000 cps; degas until the mix rises, breaks and falls, plus 1 min.

**Release, sealing and cure inhibition**
- Urethanes are adhesive and need a mold-making release on every contact surface. For Universal Mold Release: brush on, mist, dry 30 min, reapply before each casting. Thermoplastic models such as polystyrene need sealing before release. — [ReoFlex 30](https://www.smooth-on.com/products/reoflex-30/); [VytaFlex 60](https://www.smooth-on.com/products/vytaflex-60/)
- Urethane has the worst release properties and "will adhere to just about anything"; it is cheaper than silicones (snippet). — [Smooth-On how-to booklet](https://smooth-on.com/howtobooklet)
- Urethanes absorb moisture: work below 50 % RH using metal or plastic tools. Degassing is optional for ReoFlex and VytaFlex. Pour at one low point and let the rubber flow up. — [ReoFlex 30](https://www.smooth-on.com/products/reoflex-30/); [VytaFlex 60](https://www.smooth-on.com/products/vytaflex-60/)
- Platinum silicone inhibitors:
  - latex, tin-cure silicone, sulfur clays, certain woods, and newly cast polyester, epoxy or urethane;
  - clear acrylic lacquer helps, but sulfur surfaces inhibit even when sealed.

  — [Dragon Skin 30](https://www.smooth-on.com/products/dragon-skin-30/); [Mold Star 30](https://www.smooth-on.com/products/mold-star-30/)
- Smooth-On on cure inhibition generally:
  - Condensation-cure (tin) and addition-cure (platinum) silicones will not cure against each other.
  - With platinum silicone a sealer may not prevent inhibition; Inhibit X is the suggested treatment.
  - Sealer must dry thoroughly: about 30 min, or days at ≥80 % RH.

  — [Smooth-On FAQ 104](https://www.smooth-on.com/support/faq/104/)
- Printed patterns, SLA and UV resin (Smooth-On FAQ 210):
  - Post-cure at least 6 h, rotating the part.
  - Compatibility chart:
    - Ease Release 200 alone inhibits Mold Star 15 Slow, 16 Fast, 19T and 31T, Dragon Skin 10, 20 and 30, and Ecoflex 00-20 and 00-30.
    - **XTC-3D + Ease Release 200 is rated "Good" for every listed rubber.**
    - Krylon acrylic + 200 inhibits Mold Star 20T, Smooth-Sil 936/940/945 and SORTA-Clear 40.
  - Tin-cure silicones are less inhibition-prone but must be mixed by weight and have shorter library life.

  — [Smooth-On FAQ 210](https://www.smooth-on.com/support/faq/210); [Smooth-On UV resin molding guide](https://smooth-on.com/assets/pdf/Molding%20UV%20Cured%20Resin%20Best%20Practices%20Guide.pdf)
- XTC-3D:
  - Mix 2A:1B by volume (100:42 by weight); pot life 10 min; tack free in about 2 h; full cure 3.5 h, or about 15 min at 60 °C.
  - Keep each coat under 1/64" (0.4 mm); 1 oz covers 101 in².
  - Suitable for PLA, ABS, SLA and SLS prints; sandable.
  - Mold rubbers adhere to cured XTC-3D, so coat it with Ease Release 200 or 205 before pouring.

  — [Smooth-On XTC-3D](https://www.smooth-on.com/products/xtc-3d/)
- Maker failure:
  - Platinum silicone poured into a resin-printed tire mold cured only where the resin had no inhibitor (4 tire sections cured, the rest stayed gooey).
  - A silicone mold over a resin-printed tire, with acrylic primer, also failed.
  - Tin-cure silicone, mixed about 10:1, is less prone to inhibition.

  — [Paul's DIY blog (positron96), 2025, updated Jan 2026](https://positron96.gitlab.io/2025/02/17/silicone-updates.html)

**Mold architectures and examples**
- Two-piece negative mold (Build It Better):
  - Process: model the tire, model a two-piece negative mold, print, fill with silicone, degas, cure, demold and trim.
  - Reader comments:
    - VytaFlex 60 used for about 88 track links on a 50–60 km/h tracked vehicle; it is colourable and bonds to PLA.
    - Soft silicone tears on pavement.
    - Silicone bonds poorly to wheels, so mechanical retention or a beadlock is needed.
    - Release with heated Vaseline or silicone spray; casts "rarely" stick to PETG or PLA.
    - Degas with a bell jar or pressure pot (several short vacuum pulls).

  — [Hackaday, Make your own tires for RC cars (Dec 2025)](https://hackaday.com/2025/12/16/make-your-own-tires-for-rc-cars)
- Five-piece mold casting urethane directly onto a printed PLA rim. — [Hackaday 2024](https://hackaday.com/2024/10/24/3d-printed-tires-by-the-numbers)
- A printed ReoFlex 30 tire mold with two large fill holes and two small vents (snippet). — [MakerWorld 2925052](https://makerworld.com/models/2925052)
- A 1/10 26 mm touring tire mold with square-pin tread, using Smooth-On urethane at 30A or 40A, mica pigment, release agent and a 24 h cure (snippet). A user reports 40A tread on carpet "worn down in a matter of minutes" and suggests 60A for carpet (snippet). — [Printables 240545](https://www.printables.com/model/240545-110-26mm-touring-car-tire-mold-square-pin-tread)
- Pattern-to-silicone-mold route:
  1. A printed positive tire pattern carrying the tread is submerged in silicone (8 h cure) to make the mold.
  2. A smaller printed hub with a slight ribbed texture (for bonding) goes inside, with its OD slightly below the mold ID.
  3. Pigmented polyurethane is poured into the gap.

  Commenters: Smooth-On Mold Max 29NV (tin) needs no degassing. — [Hackaday 2019](https://hackaday.com/2019/01/30/3d-printed-wheels-get-some-much-needed-grip)
- Low-cost silicone caulk tires:
  - Two-piece molds over printed hubs; remove overflow before pouring.
  - A few drops of glycerin aid flow; acrylic paint pigments the mix.
  - About 5:1 silicone to cornstarch (by volume) cures thick sections in under an hour but adds bubbles.
  - Thick sealed caulk may never cure.
  - Fit small tires with a thin film of CA glue.

  — [Hackaday 2021](https://hackaday.com/2021/04/05/solid-tips-for-casting-colored-silicone-tires)
- Make: NickCNC casts soft resin tires in 3D-printed molds; the tires are reported as good as store-bought, with a custom profile. — [Make:](https://makezine.com/article/digital-fabrication/3d-printing-workshop/how-to-3d-print-a-mold-to-cast-your-own-r-c-tires-at-home/)

### Inferences
**Mold generator architecture.** The tire's tread is modelled as a positive, and the mold cavity is its boolean negative: mold block minus (tire ∪ rim core).
- **Split options:**
  - Two-piece: split on the tire's mid-plane, perpendicular to the axle. Works for symmetric treads without radial undercuts.
  - Three-piece: two half-shells plus a removable core or the actual rim as an insert. Use it for overmolding onto the rim.
  - Radial multi-segment ring: three or more outer segments around a core. Use it for deep lugs or siping that lock against an axial draw, as in the five-piece example.
- **Features to generate:**
  - Alignment keys (cones or pins) on the split face.
  - Bolt bosses: M3 through-holes with nut traps.
  - One or two large fill holes (5–8 mm) at the lowest point, or a bottom-fill sprue, per Smooth-On's "pour at one low point" advice.
  - One or two small vents (1.5–2.5 mm) at the highest points of each lug ring, per the MakerWorld "2 large fill, 2 small vents" layout.
  - An overflow reservoir.
- **Draft.** Draft is less critical for flexible rubbers. Still, adding 1–2° on lug side walls along the draw direction, plus fillets at lug roots, eases demolding and avoids torn lugs.

**Sealing and release recipe per material** (from the Smooth-On data):
- **Urethane into a PLA or PETG mold:** sand or XTC-3D the cavity, then release agent (Universal or Ease Release 200) before every pour.
- **Platinum silicone into an FDM mold:** XTC-3D + Ease Release 200 (rated Good for all). Avoid resin-printed molds unless fully post-cured.
- **Tin silicone:** used where inhibition risk is high.

**Rim interface for cast tires.** Silicone does not bond, so give the rim core mechanical keys:
- through-holes or radial ribs in the bead area that the rubber flows through;
- dovetail grooves;
- or a beadlock flange.

VytaFlex 60 is reported to bond to PLA. The ribbed-hub texture in the Hackaday 2019 build serves the same purpose.

**Hardness defaults.**

| Use | Hardness |
|---|---|
| Crawler or robot traction | 20–30A |
| Bash or asphalt | 30–40A |
| Carpet racing, fast tracks, pads | 60A |

### Gaps
- No fetched source gives numeric guidance on wall thickness of printed molds, draft angles, or vent and pour diameters. The values above are inferences.
- How FDM layer lines affect tread release, and the sanding grit used: not documented beyond XTC-3D's use.
- Whether PLA or PETG FDM prints themselves inhibit platinum silicone: Smooth-On's chart covers SLA and UV resin, not FDM. One commenter says casts "rarely stick to PETG/PLA".
- Body pages of the Instructables silicone-tire guides, Markforged's overmolding blog and the XRP tire mold returned 403 or empty, so their mold dimensions are missing.
- Two claims surfaced only in a search summary with no identifiable page, so they are not cited above: "cast detail is high, so higher-resolution mold prints give better-looking tires", and "demolding before full cure leaves tread pieces in the mold".

---

## 4. Continuous tracks: link designs, pins, continuous TPU loops, pitch and width per scale, sprockets, idlers, road wheels, tension

### Takeaway
Hobby printed tracks fall into three families:
1. Pinned rigid links (PLA, PETG, ABS or nylon), often with TPU pads.
2. Snap or ball-hinge links using 6 mm airsoft BBs.
3. Continuous TPU loops: a thin band with internal cogs.

Documented robot tracks use an 11 mm pitch with 2 mm steel, brass or welding-rod pins. Link holes are 2.0–2.1 mm (tight) on one side and 2.3–2.4 mm (loose) on the other. Sprocket pockets are about 0.15–0.5 mm larger in radius than the link's pin boss. Sprockets have 12–20 teeth, pitch diameter p/sin(180°/N).

Tension comes from a sprung or adjustable idler; one design links the idler to the front road wheel arm. A slightly slack top run is acceptable.

Continuous TPU loops use a pitch equal to twice the cog radius, ±0.25 mm cog clearance and a band of 0.6–2.25 mm. They are pre-stretched by setting the axle distance about 5 mm longer than the loop's nominal length.

### Cited Findings

**HowToMechatronics "Fully 3D printed tank" (robot platform)**
- Track:
  - Pitch 11 mm, defined by the link; PLA links printed on a raft without supports; 78 links per track.
  - Pins: 2 mm brass or copper welding rod, about 43 mm long.
  - Link holes: outer holes tight at 2 mm, inner holes loose at 2.3 mm.
- Sprocket:
  - 12 teeth, pitch diameter about 42 mm.
  - Sprocket "cylinder" 9.1 mm against the 8.8 mm link pin boss, later loosened by 0.2 mm.
  - Attached through a shaft coupler with an M3 grub screw.
- Running gear:
  - 4 road wheels per side, each with a shock absorber; forty 624 bearings (4×13×5).
  - Static tension by an M3 bolt and a 15 mm distance nut; dynamic tension because the front road-wheel arm pushes the idler forward as it rises.
  - A slightly loose top run is acceptable.
- Drive: 37 mm gearmotors mounted with six M3 bolts. Recommended 50–500 rpm and at least 1–2 A; 888 rpm under 500 mA was underpowered.
- Failure: dirt packed in the links where teeth engage; the links were redesigned with an opening.

— [HowToMechatronics](https://howtomechatronics.com/projects/fully-3d-printed-tank-tracked-robot-platform/)

**HowToMechatronics "BEAST" RC tank**
- Track:
  - Pitch 11 mm; 214 links (about 500 g of filament, about 30 h to print).
  - 2 mm welding-rod pins, about 12 m in total.
  - Holes 2.1 mm (tight) and 2.4 mm (loose).
- Sprocket:
  - 20 teeth, pitch diameter about 69 mm.
  - Three-part sprocket (coupler plus two halves, 3 × M3).
  - Sprocket pocket radius 4.9 mm against a 4.4 mm link-cylinder radius.
- Suspension: 6 road wheels per side on 3 bogies; 8 shocks (70 mm extended, 15 mm stroke) giving 22 mm road-wheel travel. Bearings: 686, 624 and 684.
- Drive: 895 motors (12 V, 200 W, 3000 rpm) through a 1.88:1 stage plus a 2.76:1 shiftable stage.
- Tension: the front road wheels are linked to the idler; static tension by bolt and distance nut.
- Print compensation: −0.07 mm XY contour and +0.07 mm holes.

— [HowToMechatronics BEAST](https://howtomechatronics.com/projects/making-a-beast-of-a-3d-printed-rc-tank-with-dual-speed-gearbox/)

**Other link designs**
- BB-hinge track: printed segments with hollows that snugly hold 6 mm plastic airsoft BBs as hinge and bearing, snapped together without fasteners (Thingiverse 3555491).
  - 4.5 mm steel BBs do not fit the 6 mm hollows.
  - A builder uses filament pins for tracks up to about 32 mm (1.25") wide and brad nails beyond that; binding puts "very large forces" on pins.
  - Plastic BBs let a broken track be popped back together.

  — [Hackaday 2019](https://hackaday.com/2019/04/20/3d-printed-tank-track-pops-together-with-plastic-bb-for-hinge)
- Filament-hinge track: interlocking printed parts with a filament hinge, pins to retain it, and pads held by zip ties.
  - The tread locks into sprocket teeth and a groove on the drive wheel.
  - PLA prototype; nylon planned.
  - Commenters: 3 mm filament is better for hinge pins; hinge points wear because dirt acts like sandpaper; one-piece molded rubber tracks avoid hinge wear.

  — [Hackaday 2018](https://hackaday.com/2018/03/31/3d-printed-tank-tracks)
- Research-robot tracks (snippets):
  - 2.85 mm filament was used as the joint pin.
  - Link thickness was reduced to 0.25 in.
  - TPU links gripped concrete but were weaker, so the final links printed the first 6 layers in TPU and the rest in PETG.

  — [Fermilab-hosted CCI paper](https://indico.fnal.gov/event/60714/contributions/272516/attachments/170032/228657/Elijah%20Wilkinson%20CCI%20Final%20Paper.pdf)
- Large printed treads ("Innovation Tank"):
  - Honeycomb-lattice PLA, later ABS, "thread" parts at 100 % infill with TPU grip pads at 20 % infill, joined by zip ties.
  - V3 increased each link to 3 teeth to spread sprocket shear.
  - V3 pitch is 1.5 × V2; larger honeycomb cells stop pebbles jamming.
  - Filament spools with two bearings each serve as road wheels.
  - Nylon is recommended for shock loads; bright or transparent filaments were brittle.

  — [Hackaday.io Innovation Tank](https://hackaday.io/project/168297-the-innovation-tank-3d-printed-treads)
- Rigid links with TPU or rubber pads are the robust layout; TPU-only tracks heat up, expand and slip off. Commercial snowmobile or drive-belt track parts are also used. — [Bambu Lab forum](https://forum.bambulab.com/t/printing-my-first-tank-need-advice-with-the-tracks/231357)

**Continuous TPU loops**
- Thingiverse loop design (snippet): a TPU track printable as one continuous loop or in sections, with OpenSCAD parameters. The connecting band thickness of 0.6 mm "seems to work best" for small Radio Shack RC tanks. — [3dgo mirror of Thingiverse 7073846](https://3dgo.app/models/thingiverse/7073846)
- Another one-piece flexible design adds a 1–2 mm layer joining the track lengths (snippet). — [STLFinder: RC Tank Tracks, flexible one piece](https://www.stlfinder.com/model/rc-tank-tracks-flexible-one-piece-hctgVOJE/1567458)
- OpenWheel continuous track and sprocket (openWheel3.scad):
  - Pitch = 2 × bump radius; default 2.5 mm, so 5 mm pitch. The sprocket has 27 bumps, so its pitch perimeter is 135 mm.
  - Track holes are modelled at cog radius + 0.25 mm and track cogs at − 0.25 mm.
  - Track band thickness 2.25 mm, with 150 external tread bumps.
  - Track length (in cogs) = 2 × axle distance in cogs + sprocket cogs, i.e. 2 × 16 + 27 = 59.
  - The axle distance includes an extra 5 mm "stretching distance" to pre-tension the loop.

  — [openWheel3.scad (GitHub)](https://github.com/sarinkhan/openWheel)
- The OpenWheel author found the track cogs spaced too tightly because the track deforms where it meets the sprocket. — [Hackaday 2016](https://hackaday.com/2016/11/28/parametric-3d-printable-wheels-and-treads)

**Scale reference and sprocket geometry**
- Heng Long 1/16 RC tanks use steel track pins of 1 mm × 38 mm, 1 mm × 41 mm and 1 mm × 49 mm, and 1.2 mm × 36 mm (HLG3838), depending on model. This bounds 1/16 metal-track width at about 36–49 mm with 1.0–1.2 mm pins. — [Motion RC 1×49](https://motionrc.com/products/heng-long-1-16-scale-tank-track-pins-1mm-x-49mm-20-hlg2775-005); [Motion RC 1.2×36](https://motionrc.com/products/heng-long-1-16-scale-tank-track-pins-1-2mm-x-36mm-20-hlg2775-009); [Motion RC 1×41](https://motionrc.com/collections/custom-collection-hlg3839-002/products/heng-long-1-16-scale-tank-track-pins-1mm-x-41mm-20-hlg2775-002); [Motion RC 1×38](https://www.motionrc.com/collections/custom-collection-hlg3949-002/products/heng-long-1-16-scale-tank-track-pins-1mm-x-38mm-20-hlg2775-004)
- Roller-chain sprocket geometry that applies to pin tracks:
  - Root diameter D_f = D_p − 2·r_i, where r_i is the roller seating radius, slightly larger than the roller radius.
  - Chordal pitch on the sprocket equals chain pitch.
  - Flank radii must blend smoothly into the seating curve.
  - Standard tooth forms lie between minimum and maximum gap forms; Inventor defaults to the minimum gap form.

  — [Autodesk Inventor roller chain geometry](https://help.autodesk.com/cloudhelp/2026/ENU/Inventor-Help/files/GUID-DCB5BD38-6092-4ADA-86E0-8D1B3DBC74F6.htm)

### Inferences
**Sprocket equations for a generator.**
- Pitch diameter D_p = p / sin(180°/N). This is chord geometry: each pitch is a chord subtending 360°/N.
- Check: 11 mm × 12 teeth → 42.5 mm, matching the "about 42 mm" build. 11 mm × 20 teeth → 70.3 mm, against the reported "about 69 mm".
- Tooth pocket (seating) radius = pin-boss radius + about 0.15–0.5 mm. The data: 4.4 → 4.9 mm radius (+0.5); Ø8.8 → Ø9.1 (+0.15 on radius), later loosened by another 0.2 mm; OpenWheel ±0.25. Default to +0.3–0.4 mm for PLA or PETG.
- Root diameter = D_p − 2·r_seat.
- Tip diameter is chosen so the tooth enters the gap between pin bosses without touching links.
- Expose an extra "dirt relief" opening in the link where the tooth lands.

**Track length.** For two equal sprockets or idlers of N teeth at centre distance C: links ≈ N + 2C/p, exact when C is a multiple of p, as OpenWheel uses. Add or subtract a fraction of a pitch for tension adjustment. Provide idler travel of at least one pitch so a whole link can be removed. That last rule is a design rule of thumb, not sourced.

**Pin joint defaults.**

| Item | Value |
|---|---|
| Steel or brass pin | Ø2.0 mm |
| Link hole, press side | 2.0–2.1 mm |
| Link hole, rotating side | 2.3–2.4 mm |
| Filament pin | 1.75 or 2.85 mm, holes about +0.1 / +0.4 mm on the same scheme |
| BB hinge | 6 mm sphere pockets for snap-together links |
| Track width per pin type | filament pins up to about 32 mm; nails or rods wider |

**Continuous TPU loop defaults.**
- Band 0.6–2.25 mm thick, scaled to the vehicle.
- Pitch = cog spacing.
- Cog and hole clearance 0.25 mm on radius, with extra pitch allowance on the sprocket because the band stretches at wrap.
- Pre-stretch by enlarging the centre distance about 3–6 % of track length; OpenWheel used 5 mm on about 85 mm.

**Scale pitch.** Divide the prototype pitch by the scale. No sourced prototype pitches were collected, so 1/16 printed links should be checked against the Heng Long pin data: 1.0–1.2 mm pins, 36–49 mm wide tracks.

**Road wheels and return rollers.** Use the documented bearing sizes: 624 for road wheels, 684 for small rollers and 686 for 6 mm axles. Add guide horns on the link centreline that run between paired road wheels. The horn design is not sourced; see Gaps.

### Gaps
- No source fetched gave link dimensions such as width, thickness and guide-horn height for popular printable tracks other than the pin data above. The Printables "TPU/TPE printed tank tracks" and "DragonTrack" pages returned 403.
- Prototype track pitches for scaling (Tiger I, Sherman, Panther) and Heng Long or Tamiya 1/16 link pitch: not found.
- Quantitative guidance on track sag (mm of sag per span) or tension force for RC tanks: not found. The only data is "slightly loose top run acceptable" and OpenWheel's 5 mm pre-stretch.
- Full ISO 606 tooth-form equations (seating radius min/max, flank radius, seating angle): the Autodesk page's formula images did not render, and the web-search budget was exhausted.

---

## 5. DC motor and gearmotor mounts: dimensions, mounting patterns, mount styles, mesh slots, heat, vibration

### Takeaway
Every common brushed can size has a distinctive front face pattern: two tapped holes at a fixed spacing, plus a centring boss. Each also has a manufacturer limit on how deep a mount screw may enter, between 2 and 5 mm from the mounting face. A mount generator should encode these exactly.

Gearmotors carry their own face patterns:
- Pololu micro metal (N20): 2 × M1.6 at 9 mm.
- Pololu 25D and JGA25: 2 × M3 at 17 mm.
- Pololu 37D and JGB37-520: 6 × M3 on a 31 mm circle, with the output shaft 7 mm off the gearbox axis.
- TT: Ø3 through-holes.

RC brushless 1/8 motors (42 mm) use a 25.4 mm (1") hole pattern. RC guidance keeps motors under about 160–170 °F (71–77 °C), which bears on printed mount materials.

### Cited Findings

**Brushed can motors (Mabuchi catalog drawings)**

All values in mm, from the Mabuchi product catalog PDF hosted on mikrocontroller.net. Columns:
- "Front boss" is the bearing boss Ø × height that a mount can use as a centring spigot.
- "Max screw" is the "usable machine screw length max. from motor mounting surface".

| Model (size class) | Body | Body length | Shaft Ø × protrusion | Front boss | Face holes | Max screw |
|---|---|---|---|---|---|---|
| FA-130RA/SA (130) | 20.1 round, flats 15.1 | 25.0 (38.0 overall) | 2.0 × 9.4 | 6.15 × 1.7 | none on face (rear boss Ø10) | — |
| FK-130RD/SD (130) | 20.4, flats 15.4 | 25.0 (38.0) | 2.0 × 9.6 | 6.15 × 1.6 | none on face | — |
| FK-180SH (180) | 20.4, flats 15.4 | 32.1 | 2.0 × 8.55 | 6.15 × 1.6 | ISO M2.0×0.4 ×2 at 12.4 | 2.0 |
| RD-180SA (180, round) | 21.3 | 29.0 | 1.5 × 9.5 | 6.15 × 1.7 | ISO M2.0×0.4 ×2 at 14.0 | 2.5 |
| RE-140RA (140) | 21.0 | 25.0 (38.0) | 2.0 × 10.0 | 6.15 × 1.7 | Ø2.0 holes ×2 at 10.0 | — |
| RE-260RA (260) | 23.8 (front face Ø19.0) | 26.9 (38.0) | 2.0 × 8.6 | 6.15 × 1.7 | Ø2.3 holes ×2 at 11.5 | — |
| RE-280RA/SA and RC-280 (280) | 24.2 / 23.8 | 30.5 (45.0) | 2.0 × 12.0 (RC: 12.2) | 6.35 × 1.6 | Ø2.3 holes ×2 at 14.0 | — |
| RS-365SH (365) | 27.7 | 32.6 (51.0) | 2.3 × 15.6 | 10.0 × 2.6 | JIS M2.6×0.45 ×2 at 16.0 | 3.0 |
| RS-380SH (380) | 27.7 | 37.8 (57.0) | 2.3 × 16.4 | 10.0 × 2.6 | JIS M2.6×0.45 ×2 at 16.0 | 4.0 |
| RS-385SH (385) | 27.7 | 37.8 (57.0) | 2.3 × 16.4 | 10.0 × 2.6 | JIS M2.6×0.45 ×2 at 16.0 | 3.0 |
| RS-445PA (445) | 30.4 (32.1 max) | 47.0 (67.0) | 3.17 × 13.0 | 9.9 × 3.6 | ISO M3.0×0.5 ×2 at 21.0 | 4.0 |
| RS-540RH/SH (540) | 35.8 | 50.0 (67.0) | 3.17 × 13.0 | 13.0 × 4.5 | ISO M3.0×0.5 ×2 at 25.0 | 5.0 |
| RS-545RH/SH (545) | 35.8 | 50.0 (71.0) | 3.17 × 17.0 | 13.0 × 4.5 | ISO M3.0×0.5 ×2 at 25.0 | 5.0 |
| RS-550PC/VC (550) | 35.8 (38.5 max) | 57.0 (75.0) | 3.17 × 13.2 | 13.0 × 4.5 | ISO M3.0×0.5 ×2 at 25.0 | 4.0 |
| RS-555VC (555) | 35.8 (38.5 max) | 57.0 (85.0) | 3.17 × 23.2 | 13.0 × 4.5 | ISO M3.0×0.5 ×2 at 25.0 | 4.0 |
| RS-775VC/WC (775) | 42.1 (47.0 max) | 67.0 (90.0) | 5.0 × 18.2 | 15.0 × 4.4 | ISO M4.0×0.7 ×2 at 29.0 | 5.0 |

— [Mabuchi Motors catalog PDF](https://mikrocontroller.net/attachment/641472/Mabuchi_Motors_Complete.pdf)

Additional Mabuchi drawing notes:
- 540, 545, 550, 555 and 775 have vent holes in the front face; 550, 555 and 775 have rear vent holes.
- The RS-540 drawing states "ISO M3.0×0.5 tapped hole, 2 places", 25.0 mm apart, with usable screw length 5.0 max (also in a separate RS-540RH/SH drawing). — [Mabuchi RS-540RH/SH drawing](https://www.mikrocontroller.net/attachment/228490/rs_540rhsh.pdf)

Retail listings disagree slightly on the 540 shaft: 3.17 mm per Mabuchi, 3.18 or 3.15 in some listings. — [HobbyKing RS-540SH-7520](https://hobbyking.com/en_us/mabuchi-rs-540sh-7520-brushed-motor.html?wrh_pdp=2)

**Gearmotors (manufacturer drawings unless noted)**

Pololu micro metal gearmotor (N20-class, "12 mm"), drawing dated 03 Apr 2024:

| Feature | Value |
|---|---|
| Gearbox cross-section | 12.0 × 10.0 |
| Face holes | 2 × M1.6, 4.5 mm each side of the shaft (9.0 mm apart) |
| Output shaft | Ø3.0 D, 2.5 mm across the flat, 10 mm long |
| Bushing | Ø4.0, protruding 0.7 |
| Gearbox length L | 9 mm for all ratios except 1000:1 (12.5 mm) |
| Motor length | 15 mm (HPCB carbon-brush 15.4) |
| Overall length, no encoder | max 25.6 (1000:1: 29.1) |
| Overall length, with 12 CPR encoder | 32.5 (36), encoder adds 8 mm |
| Encoder board | 12.5 wide × 13.6 |
| Extended rear shaft | Ø1.0 × 5 |

— [Pololu micro metal gearmotor dimensions PDF](https://pololu.com/file/0J949/micro-metal-gearmotor-dimensions.pdf). The M1.6 thread pitch is 0.35 mm. — [Pololu forum](https://forum.pololu.com/t/what-is-the-screw-size-pre-threaded-in-this-motor/7093)

Pololu micro metal gearmotor bracket: designed for 10 × 12 × 26 mm motors; plastic; captures nuts; uses #2-56 × 7/16" screws. — [Pololu 1089](https://www.pololu.com/product/1089)

Pololu 25D (datasheet Rev 2.0, July 2026):

| Feature | Value |
|---|---|
| Gearbox diameter | Ø25.0 |
| Motor can | Ø24.4 × 30.8 long |
| Face holes | 2 × M3, 8.5 mm above and below centre (17.0 mm apart), 6.0 mm deep |
| Output shaft | Ø4.0 D (3.5 dimension at the flat), 12.5 mm long |
| Bushing | Ø7.0 × 2.5 |
| Gearbox L | 17 (4.4:1, 9.7:1), 19 (20.4:1), 21 (34, 47:1), 23 (75, 99:1), 25 (172, 227:1), 27 (378, 499:1) |
| Encoder | adds 14.7 |
| Weight | 80–110 g |

— [Pololu 25D datasheet](https://www.pololu.com/file/0J1829/pololu-25d-metal-gearmotors-rev-2-0.pdf). Product-page advice: screw no further than 6 mm into the holes. — [Pololu 25D product](https://www.pololu.com/product/3258)

Pololu 37D (datasheet Rev 1.2):

| Feature | Value |
|---|---|
| Gearbox diameter | Ø37 (face ring Ø36.8) |
| Motor can | Ø34.8 × 30.7 |
| Face holes | 6 × M3 on a Ø31.0 bolt circle, threaded only 3.0 mm deep ("exceeding this depth can damage gears") |
| Output shaft | Ø6.0 D (5.4 dimension at the flat), 22.0 long, offset 7.0 mm from the gearbox centre |
| Bushing | Ø12.0 × 6.0 |
| Gearbox L | 20.0 (6.3, 10:1), 21.5 (19, 30:1), 24.0 (50, 70:1), 26.5 (100, 131, 150:1) |
| Encoder | adds 15.4 (Ø34.0) |
| Weight | 175–210 g |

— [Pololu 37D datasheet](https://www.pololu.com/file/0J1736/pololu-37d-metal-gearmotors-rev-1-2.pdf)

JGB37-520 (seller data, no manufacturer drawing found):
- 6 × M3 threaded holes on a 31 mm pitch circle, 4 mm deep. The seller's own drawing says 3.5 mm while its photo says 4 mm.
- Locating boss Ø12 × 6 mm.
- 6 mm D shaft; the CHIHAI variant lists 21 ± 0.5 mm projection, a 12 mm flat length and 5.4 +0/−0.1 mm across the flat.
- Motor body about Ø32.8; length varies with ratio.

— [rcdrone JGB37-520 (snippet)](https://rcdrone.top/products/jgb37-520-dc-gear-motor); [rcdrone JGB37-520 encoder (snippet)](https://rcdrone.top/products/jgb37-520-dc-gear-motor-with-encoder); [CHIHAI GM37-520 (snippet)](https://rcdrone.top/sv/products/chihai-chr-gm37-520-abhl-11ppr-hall-encoder-dc-gear-motor)

JGA25-370 (seller data):
- 4 mm D shaft; 25 mm body.
- Two M3 threaded holes at 17 mm centres, 4.5 mm deep.
- Conflict: one CNMAWAY manual lists 6-M3 on a PCD Ø31, which looks like 37 mm gearbox data.
- Length varies with ratio.

— [rcdrone JGA25-370 (snippet)](https://rcdrone.top/products/jga25-370-dc-gear-motor); [CNMAWAY manual (snippet)](https://manuals.plus/ae/32987942205); [NXP Cup JGA25-370 CAD files](https://nxp.gitbook.io/nxp-cup/jga25-370-files)

TT "yellow" gearmotor:
- Adafruit specifications: body 70 × 22 × 18 mm, 1:48, 3–6 V, 30.6 g. — [Adafruit 3777](https://www.adafruit.com/product/3777)
- Adafruit dimension drawing callouts:
  - 70.00 overall (62.20 and 48.20 intermediate).
  - Gearbox 37.00 long, 22.44 high, with a 4.80 tab beyond it.
  - Mounting holes: Ø3.00 holes, two at the motor end 17.60 apart, plus a Ø3.00 hole in the end tab.
  - Shaft: Ø5.40 double-D with 3.70 across the flats and a Ø1.95 centre hole for the wheel screw.
  - Gearbox thickness 18.60; shaft protrudes 8.70 and 9.30 from the two faces (36.60 tip to tip).
  - Other callouts: 8.60, 9.25, 11.30, 11.25, 14.00, 17.33, 5.00.

  — [Adafruit TT drawing](https://cdn-shop.adafruit.com/product-files/3777/3777_diagram.jpg). The hole-to-shaft offsets cannot be assigned unambiguously from the callout chain; verify on a sample.

**RC brushless**
- Hobbywing XeRun AXE R3 4274 (1/8–1/6 crawler motor):
  - Ø42 × 74 mm, 5 mm shaft, 405–415 g.
  - "4 sets of 25.4 mm mounting holes" plus 4 holes for M3 and M4.
  - Frames with 30 mm hole spacing need adapter PN 30850501.

  — [Hobbywing AXE R3](https://www.hobbywing.com/en/products/xerunaxer3motor); [Hobbies Direct adapter listing](https://hobbiesdirect.com.au/products/hobbywing-axe4274-motor-adapter-30850501-54770)

**Heat**
- RC Car Action: "Avoid raising the motor's temperature past 170°F" (about 77 °C) to avoid weakening rotor magnets. Reduce load with a pinion 2–3 teeth smaller and check the drivetrain for drag. — [RC Car Action, How hot is too hot](https://www.rccaraction.com/?p=284361)
- Hobbyist rule of thumb (forums, not manufacturer specs): a target of 160 °F or below, and 170–180 °F as the upper limit for brushless motors. — [Big Squid RC](https://bigsquidrc.com/the-retired-report-motor-meltdown-season-is-here); [R/C Tech forum](https://www.rctech.net/forum/radio-electronics/1085842-what-acceptable-maximum-temps-motors-how-do-you-manage-temperatures.html)

### Inferences
**Mount generator parameter set**

Inputs per motor:
- body Ø and flats (130 and 180 sizes have flats);
- face pattern (holes, thread, spacing or bolt circle, angle);
- boss Ø × height;
- shaft Ø, flat and protrusion;
- max screw engagement;
- for gearmotors, output-shaft offset (37D: 7 mm).

Derived plate geometry:
- Clearance holes: M1.6→1.8, M2→2.2–2.4, M2.6→2.9, M3→3.2–3.4, M4→4.3–4.5. These are standard clearance practice; general tolerances are covered by another researcher.
- Boss relief: boss Ø + 0.4–0.6 mm.
- Screw-length check: screw length ≤ plate thickness + manufacturer max engagement. For example, an RS-540 with a 3 mm plate takes M3 × 8 maximum (3 + 5); a Pololu 37D with a 4 mm plate takes M3 × 7 maximum (4 + 3).

**Mount styles to offer**
- **Face mount** (plate or bulkhead): uses the face pattern and boss. Best for 380, 540, 550, 775, 25D, 37D and N20.
- **Clamp or strap mount:** split cradle sized to body Ø plus about 0.2 mm, clamped with M3 screws. For can motors without face holes (130, 140, 260, 280) and for TT and N20 bodies.
- **L-bracket mount:** face plate plus base flange, like Pololu's brackets.

**Pinion mesh adjustment.** Use parallel slots aligned with the line of centres between pinion and spur. Slot length ≥ Δa = m·ΔZ/2 for the intended pinion-count range: module 0.6 with pinions from 15 to 25 teeth gives 3 mm. Alternatively, use an arc slot pattern when the motor rotates around one fixed hole. This is derived from gear geometry, not from a fetched RC source.

**Heat and ventilation.**
- Keep printed mounts clear of the front and rear vent holes on 540, 550 and 775 cans.
- Prefer PETG, ASA or PC over PLA near motors that may reach about 70–80 °C; the 160–180 °F guidance is above PLA's softening range. PLA softening was not sourced here.
- Add an aluminium heat-sink path for 540 and larger motors.

**Vibration.** Use metal screws into the motor's own tapped holes, with threadlocker on the motor screws, rather than relying on printed threads. Use heat-set inserts or captive nuts for the mount-to-chassis joint. This is common practice; no fetched source was found.

### Gaps
- RS-370, RS-390 and RS-300 Mabuchi drawings were not in the pages extracted. The Pololu 25D motor (Ø24.4 × 30.8) is a 370-class can, but its face pattern is the gearbox's.
- N30-size and GA12 variants, and other generic N20 suppliers' face patterns: not verified; they are assumed identical to Pololu's 12 × 10 mm layout.
- No source confirmed the face hole pattern of 540 brushless inrunners (assumed 25 mm M3 like the RS-540) or of 1/10 to 1/18 brushless sizes (2030, 2435, 3650, 3660).
- Search snippets attributed 4274 hole depths of 5.5 mm and 8 mm (screws ≤10 mm) to two different Hobbywing manuals; neither manual was fetched.
- Printable motor-mount generators (OpenSCAD libraries for N20, TT and 775 mounts): not researched, because the search budget was exhausted.
- No authoritative RC-manufacturer source on gear-mesh slot design, threadlocker or vibration loosening was fetched.
