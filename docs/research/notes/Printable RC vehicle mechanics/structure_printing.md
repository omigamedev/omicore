# Structure printing: design-for-FDM rules and structural parts for 3D-printed RC vehicles

Conventions: unless stated, numbers are for a 0.4 mm nozzle (about 0.45 mm line width), 0.2 mm layers and PLA or PETG. A "diametral" allowance applies to a diameter. A "per side" (radial) allowance applies to each wall. "Secondary" marks vendor blogs, calculator sites and forums. Where a search tool summarised several such pages without tying each number to one page, all the pages are listed after the claim. Research date: 2026-11-28. The ROAR rules cited are Ver. 26-10a (effective 16 Oct 2026). The session's web-search budget ran out while questions 8 and 9 were being researched. Those two sections therefore rest on direct fetches of slicer documentation and source code, which are primary sources, and not on searches.

## 1. Fits on a 0.4 mm nozzle FDM printer: clearances, print-in-place, press fits, hole shrinkage, polygon and teardrop holes, minimum walls, overhangs, bridges, elephant foot

### Takeaway
Printed holes come out about 0.1–0.3 mm undersize. CNC Kitchen measured about 0.25 mm on a 2025-generation Prusa. Every CAD fit allowance therefore has to include a printer-specific hole compensation. On top of that, sources converge on these clearances per side: about 0.05–0.10 mm for press fits, 0.1–0.15 mm snug, 0.2–0.3 mm sliding and 0.3–0.5 mm print-in-place, with a vertical gap of at least 2 layers. For geometry, they converge on overhangs of 45° or less (60° on well-cooled printers, 75° on Prusa's 360°-cooled printers), clean bridges of 5 mm or less, walls of at least 2 perimeters (0.9 mm) and 45° chamfers on edges that touch the bed.

### Cited Findings

#### Printer accuracy and hole shrinkage
- Prusa states an Original Prusa is "accurate to at least 0.2 mm". It suggests an initial clearance of at least 0.3 mm for parts that must move, such as hinges, and says the right value depends on size, orientation, material and calibration. — [Prusa KB: Modeling with 3D printing in mind](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)
- CNC Kitchen tested M3 heat-set inserts on a Prusa CORE One L with PolySonic PLA. Its printed holes came out "about 0.25 millimeters smaller than what I designed in CAD", and it notes that the shrinkage varies by printer and material. — [CNC Kitchen: Are our heat-set insert datasheets wrong?](https://www.cnckitchen.com/blog/are-our-heat-set-insert-datasheets-wrong)
- Secondary compilations put vertical-hole undersize at 0.1–0.25 mm (one source) or 0.1–0.3 mm (another). They give typical XY accuracy as about ±0.2 mm on a calibrated printer and suggest modelling holes about 0.2 mm oversize as a starting point. — [grandpacad](https://grandpacad.com/en/blog/3d-printing-tolerances), [lightning-studio](https://lightning-studio.org/blog/tolerances-for-functional-parts/), [buildcad](https://buildcad.ai/3d-print-tolerance), [ucuz3d](https://www.ucuz3d.com/en/why-do-horizontal-holes-come-out-oval-achieving-exact/) (secondary)
- Hubs: vertical holes print undersized. If the diameter is critical, print the hole undersize and drill it. — [Hubs: How to design parts for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)
- nophead (polyholes) lists four causes of shrinkage:
  - Faceting: a CAD polygon lies inside its circle, which shrinks it by cos(π/n). "You need 10 vertices to reduce the error to 5% and 22 for 1%."
  - Pauses between short segments, which let extra filament ooze.
  - Arc shrinkage: excess plastic piles up on the inside of a curve.
  - Corner cutting, which the author thinks is dominant.

  He gives thermal shrinkage as "usually about 0.5%". — [Hydraraptor: Polyholes](https://hydraraptor.blogspot.com/2011/02/polyholes.html)
- Polyhole recipe: use `n = max(round(2*d), 3)` vertices and a corrected radius `r = (d/2)/cos(180/n)`, so that the polygon's flats touch the intended circle. On test holes from 1 to 10.5 mm, all drills fit: large drills fit snugly and small ones a little loosely. The method also worked with a 0.5 mm nozzle. — [Hydraraptor: Polyholes](https://hydraraptor.blogspot.com/2011/02/polyholes.html)

#### Clearance by fit class (spread between sources)
- Press fit: most sources give about 0.05–0.10 mm of CAD clearance per side. One gives hole = pin + 0.10 mm on the diameter. Another gives about 0.1 mm total, varying from 0.0 to 0.2 mm between printers. These CAD clearances are positive because printed holes shrink. — [loftsmith](https://loftsmith.com/guides/3d-printing-tolerances), [mandarin3d](https://mandarin3d.com/blog/3d-printing-tolerances-clearance-for-every-fit), [grandpacad calculator](https://grandpacad.com/en/tools/tolerance-fit-calculator), [buildcad](https://buildcad.ai/3d-print-tolerance) (secondary)
- Snug fit: 0.1–0.15 mm per side. Sliding fit: 0.2–0.3 mm per side. One source gives about 0.4 mm on the diameter for a part that slides freely. Check whether a source quotes per side or total. — same sources (secondary)
- Loose and print-in-place: 0.3–0.5 mm per side. One source warns that gaps below about 0.3 mm often fuse. — same sources (secondary)

#### Print-in-place gaps
- PrintStack3D: 0.20–0.30 mm radial clearance for free-spinning hinges on calibrated Bambu Lab printers, and 0.15 mm for snug friction joints. — [PrintStack3D](https://printstack3d.nl/en/blog/print-in-place-clearance-guide) (secondary)
- BuildCAD gives 0.20 mm for tuned machines, 0.30 mm for most printers in PLA and 0.35 mm for PETG. It says some cite Prusa at 0.3 mm or more, while tuned Bambu and Prusa users run about 0.2 mm. For the vertical gap it gives 0.40 mm (2 layers), with 1 layer as the minimum and 2–3 layers as safer, because the surface printed above too thin a gap sags like a bridge. — [BuildCAD tolerance](https://buildcad.ai/3d-print-tolerance), [BuildCAD hinge](https://buildcad.ai/3d-print-hinge) (secondary)
- Bambu forum: use a defined gap such as 0.3 or 0.4 mm so the parts don't fuse. The slicer may not add support under a captive hinge pivot with a 0.3 mm gap, so check the layer preview for floating parts. — [Bambu forum: mid-air overhang](https://forum.bambulab.com/t/help-with-mid-air-overhang/231438), [Bambu forum: small Z gap](https://forum.bambulab.com/t/small-z-gap-support/32310) (secondary)

#### Press fits for bearings and steel pins (608 bearing, 22.000 mm OD)
- Suggested pocket diameters, from tightest to loosest:
  - 21.8 mm for PLA and 21.7 mm for PETG. — [3DPut](https://3dput.com/complete-guide-to-3d-printing-tolerances-and-fit-clearance-for-moving-parts-2/)
  - 21.9 mm for PLA and 21.8 mm for PETG. — [Meshra](https://meshra.ai/blog/3d-printed-bearing-mount-that-fits)
  - 22.0 mm plus the printer's own hole compensation, with a 0.5 mm × 45° lead-in chamfer. — [Creative3DP calculator](https://tools.creative3dp.com/tools/hole-tolerance-calculator/)
  - 22.1 mm. — [Loftsmith](https://loftsmith.com/guides/3d-printing-tolerances)
  - 22.15 mm (range 22.1–22.3 mm), with the axis vertical and an entry chamfer. — [BuildCAD](https://buildcad.ai/3d-print-tolerance)
  - Anecdote: a 22.1 mm fit was snug in PLA and PETG without breaking the part. — [Printables 608 fit tester](https://www.printables.com/model/683019-608rs-bearing-fit-tester-calibrate-3d-printed-pins)

  The total spread is −0.3 to +0.3 mm around the nominal OD. (All secondary.)
- Hubs: pins under 5 mm in diameter are printed from perimeters only, with no infill. Pins over 5 mm get perimeters and infill. — [Hubs: How to design parts for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)

#### Horizontal holes and teardrops
- In a horizontal hole the roof has to bridge, so it sags and the hole prints oval. XY compensation does not fix the sag. The suggested fixes are a teardrop with a 45° top, or adding 0.1–0.2 mm in Z. Enlarging the whole bore makes the rest of the hole loose. — [ucuz3d](https://www.ucuz3d.com/en/why-do-horizontal-holes-come-out-oval-achieving-exact/), [DuffAM](https://www.duffam.com/blog/undersized-holes-aren-t-one-error-they-re-three-stacked), [starthere00](https://starthere00.com/rules-of-thumb/3d-printing/dfm/holes-bores) (secondary)
- Hubs: a cylinder printed lying down shows more faceting and is less accurate. A cylinder printed upright gives "a relatively smooth and accurate cylindrical surface". — [Hubs: part orientation](https://www.hubs.com/knowledge-base/how-does-part-orientation-affect-3d-print/)
- NopSCADlib (nophead) on teardrops:
  - Purpose: "For making horizontal holes that don't need support material. Small holes can get away without it, but they print better with truncated teardrops."
  - Setting `truncate = false` makes "traditional RepRap teardrops that don't even need bridging".
  - `teardrop_plus` elongates the teardrop vertically by the extrusion edge radius `er = layer_height/2`, "so when sliced the staircase tips do not intrude into the circle".
  - The library also has `tearslot` and `vertical_tearslot` for slots that need no support.
  - In the truncated form the flat top sits at height R.

  — [NopSCADlib teardrops.scad](https://raw.githubusercontent.com/nophead/NopSCADlib/master/utils/core/teardrops.scad)
- Slicer hole-compensation settings:
  - Cura's "Hole Horizontal Expansion" (`hole_xy_offset`) defaults to 0. — [Cura fdmprinter.def.json](https://raw.githubusercontent.com/Ultimaker/Cura/main/resources/definitions/fdmprinter.def.json)
  - OrcaSlicer and Bambu Studio call it X-Y hole compensation. PrusaSlicer has XY Size Compensation. Suggested starting values are about 0.10–0.20 mm on the radius or 0.1–0.25 mm on the diameter.
  - If slicer compensation is on, keep the CAD at nominal so the correction isn't applied twice. — [evetech](https://evezone.evetech.co.za/quick-bytes/holes-and-parts-print-the-wrong-size-fixing-dimensions-with-xy-compensation) (secondary)

#### Minimum walls and features
- Prusa: the stock 0.4 mm nozzle prints a 0.45 mm line in PrusaSlicer. 1, 2, 3 and 4 perimeters are about 0.45, 0.9, 1.35 and 1.8 mm thick. "Walls thinner than one nozzle perimeter are not printable". Its printability table also marks walls between one and two perimeters as not printable, and walls of more than two perimeters as printable. — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)
- Hubs: "All 3D printers can successfully print components with wall thicknesses greater than 0.8 mm." — [Hubs: key design considerations](https://www.hubs.com/knowledge-base/key-design-considerations-3d-printing/)
- Cura base defaults: Minimum Feature Size 0.1 mm, Minimum Thin Wall Line Width 0.2 mm, Minimum Wall Line Width 0.3 mm, Maximum Resolution (the shortest line segment after slicing) 0.5 mm. — [Cura fdmprinter.def.json](https://raw.githubusercontent.com/Ultimaker/Cura/main/resources/definitions/fdmprinter.def.json)
- Ribs should be at least 2–3 nozzle diameters thick. — [Luis Llamas](https://www.luisllamas.es/en/3d-printing-ribs-stiffness/) (secondary)
- Hubs: printed corners and edges get a radius equal to the nozzle size. — [Hubs: How to design parts for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)

#### Overhang and bridge limits
- Prusa: "A 3D printer can cleanly print overhanging structures with an angle between 45 and 60 degrees". Printers with the Nextruder and 360° cooling (MK4S, CORE One/+ and CORE One L) manage "up to 75° without supports". With a 0.25 mm nozzle the limit may fall below 45°. — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)
- Hubs: overhangs print up to 45° "without compromising quality". At 45° each new layer rests on 50% of the layer below. Its overhang test went up to 70° in 5° steps. — [Hubs: How to design parts for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/); [Hubs: key design considerations](https://www.hubs.com/knowledge-base/key-design-considerations-3d-printing/)
- Hubs: "If a bridge exceeds 5mm, sagging or marks from support material can occur." — [Hubs: How to design parts for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)

#### Elephant foot and bottom edges
- Prusa: about 0.2 mm of elephant-foot compensation usually works well for the 0.4 mm nozzle, and the official profiles have it enabled. — [Prusa KB: Elephant foot compensation](https://help.prusa3d.com/article/elephant-foot-compensation_114487)
- Bambu Studio commonly uses 0.15 mm on 0.4 mm profiles, per a third-party source. — [mensa3d](https://mensa3d.com/en/blogs/aktualnosci/elephant-foot-jak-usunac) (secondary). Bambu says the best value changes between build plate types. — [Bambu wiki: elephant foot](https://wiki.bambulab.com/en/software/bambu-studio/parameter/elephant-foot)
- OrcaSlicer applies a positive distance by which the first layer is shrunk, decreasing linearly over the set number of compensation layers. — [OrcaSlicer wiki: precision](https://github.com/OrcaSlicer/OrcaSlicer/wiki/quality_settings_precision). Cura's "Initial Layer Horizontal Expansion" defaults to 0. — [Cura fdmprinter.def.json](https://raw.githubusercontent.com/Ultimaker/Cura/main/resources/definitions/fdmprinter.def.json)
- Hubs: "include a 45° chamfer or radius on all edges touching the build plate" to reduce elephant foot and warping. — [Hubs: How to design parts for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)

#### Calibration that moves these numbers
- Hole shrinkage varies by printer and material. — [CNC Kitchen](https://www.cnckitchen.com/blog/are-our-heat-set-insert-datasheets-wrong)
- Corner cutting (a motion effect) is the dominant cause of shrinkage. — [Hydraraptor](https://hydraraptor.blogspot.com/2011/02/polyholes.html)
- The right elephant-foot value changes with the build plate. — [Bambu wiki](https://wiki.bambulab.com/en/software/bambu-studio/parameter/elephant-foot)
- The right tolerance depends on size, orientation, material and calibration. — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)
- Every secondary source recommends printing a tolerance coupon. — [loftsmith](https://loftsmith.com/guides/3d-printing-tolerances), [buildcad](https://buildcad.ai/3d-print-tolerance) (secondary)

### Inferences
- **One calibration parameter.** Give the plugin one printer parameter, `hole_comp`: a diametral allowance added to every vertical internal diameter. Default 0.2 mm, range 0–0.3 mm, and 0 when slicer hole compensation is used. Every fit class below is applied on top of it. This explains most of the spread between sources: a source that recommends a 21.9 mm pocket for a 22 mm bearing assumes a printer that already compensates, while one that says 22.15 mm assumes it doesn't.
- **Proposed diametral CAD allowances**, applied on top of `hole_comp` to a nominal shaft or part diameter d:

| Fit | Allowance on d | Notes |
|---|---|---|
| Press (bearing OD, steel pin, dowel) | −0.10 to 0.00 | Add a 0.5 × 45° lead-in. The generator should offer a test ladder in 0.05–0.1 mm steps. |
| Snug / locating | +0.10 to +0.20 | |
| Sliding / rotating | +0.30 to +0.40 | |
| Loose | +0.50 to +0.60 | |
| Print-in-place | 0.30 mm radial in PLA, 0.35–0.40 mm in PETG | Vertical (Z) gap of at least 2 layers, i.e. 0.4 mm at 0.2 mm layers. |
- **Small vertical holes.** Use a polyhole (`n = round(2d)` sides, circumscribed) or `hole_comp`, but not both on the same hole. A 3 mm hole then becomes a hexagon with 1.5 mm apothem, and a 5 mm hole a 10-gon.
- **Horizontal holes.** Use a 45° truncated teardrop with its flat at the circle top, plus `teardrop_plus` elongation of about layer_height/2, or rotate the part so the hole is vertical. Don't rely on a horizontal hole for a press fit.
- **Walls.** Default to 2 perimeters (0.9 mm) for cosmetic walls and 3–4 (1.35–1.8 mm) for structural ones. Flag walls between 0.45 and 0.9 mm, the band Prusa marks unprintable.
- **Bottom edges.** Chamfer outer bottom edges 0.4–0.6 mm × 45°, which is 2–3 times the 0.15–0.2 mm elephant-foot compensation. Chamfer holes and pockets that open onto the bed 0.3–0.5 mm, so the first-layer flare doesn't close them.

### Gaps
- I found no controlled multi-printer study of hole shrinkage against hole diameter or material. The 0.25 mm figure is from one printer and one PLA.
- Teaching Tech's calibration pages were not consulted, because the search budget ran out.
- Bambu Studio's default elephant-foot value is from a third-party page only.
- I found no fit data for nylon, PC or PA-CF, which shrink more than PLA.

## 2. Strength: anisotropy, orientation rules, fillets, walls vs infill, ribs and gussets

### Takeaway
FDM parts are weakest across layers. Controlled PLA tests show about a 33% loss of tensile strength along Z, while a vendor rule of thumb claims XY is 4–5 times stronger. Load paths should therefore run in the XY plane. Per gram, perimeters add more strength than infill. Rib and fillet rules are adapted from injection molding: ribs about 0.5 times the wall thickness, at least 2–3 line widths thick, and at most 3 times the wall in height; fillets of at least half the thinner member at loaded inside corners.

### Cited Findings
- Hubs: FDM tensile strength is "typically 4 to 5 times higher" in XY than in Z. Pins or bolts under shear should be printed lying down, so the force has to cut across many solid strands. — [Hubs: part orientation](https://www.hubs.com/knowledge-base/how-does-part-orientation-affect-3d-print/)
- A Z-pinning study reports about a 33% drop in ultimate tensile strength from X to Z for solid PLA. — [OSTI: Z-pinning approach](https://www.osti.gov/servlets/purl/1808415)
- A droplet-spray study found only a 10–20% difference for neat PLA, which its authors attribute to solvent blurring the layer interfaces. That process is not typical of FDM. — [PMC6416554](https://pmc.ncbi.nlm.nih.gov/articles/PMC6416554/)
- PLA specimens ranked flat (X) strongest, then on edge (Y), then upright (Z). — [Springer: Effect of build orientation on PLA](https://link.springer.com/chapter/10.1007/978-981-32-9433-2_26). Vertically printed PLA had lower ultimate tensile strength than X or Y prints. — [MDPI Materials 14(22):7062](https://www.mdpi.com/1996-1944/14/22/7062)
- A review notes that the XY-to-Z differences in FDM are "sometimes by an order of magnitude". — [d-nb.info PLA strength paper](https://d-nb.info/1189583909/34)
- CNC Kitchen hook tests with 20% infill. Two perimeters at 100% width failed at about 20 kg, four at 100% at 33 kg, three at 133% at 37 kg, and two at 200% width at 39 kg. Layer adhesion rose from 90% extrusion width up to a maximum around 150%. — [CNC Kitchen: extrusion width](https://www.cnckitchen.com/blog/the-effect-of-extrusion-width-on-strength-and-quality-of-3d-prints)
- In a CNC Kitchen test of two hooks of equal weight, the one with 5 perimeters and 10% infill was about 22% stronger than the one with 2 perimeters and 42% infill. A "smart infill" variant was about 33% stronger than the strongest control. — [3ders on CNC Kitchen](https://www.3ders.org/articles/20190208-stefan-at-cnc-kitchen-experimenting-with-smart-infill-for-stronger-3d-prints.html) (secondary). 100% infill gives the highest absolute strength, but more perimeters give the best strength-to-weight. — [runtechengineer](https://runtechengineer.com/best-infill-for-strength/) (secondary)
- Annealing PLA (CNC Kitchen) gave 7.5% more tensile strength and 16% more on lying hooks. Layer adhesion was unchanged (42 kg before, 42 kg after), and warping overshadowed the gain of about 10%. — [CNC Kitchen: annealing PLA](https://www.cnckitchen.com/blog/better-performing-3d-prints-with-annealing-but-part-1-pla)
- Layer adhesion was greatest at 110–120% of the minimum viable print temperature, per a secondary summary of a CNC Kitchen test. — [Guru card on layer adhesion](https://app.getguru.com/card/i6jMEEET/Layer-Adhesion) (secondary)
- Fillets:
  - "Replacing sharp internal corners with fillets (rounded corners) prevents stress concentrations." Ribs on large flat areas spread thermal stress and reduce warping. — [Hubs: key design considerations](https://www.hubs.com/knowledge-base/key-design-considerations-3d-printing/)
  - Fillets are optional in FDM but reduce stress concentrations. — [Forerunner 3D](https://forerunner3d.com/fdm-part-design-guide/) (secondary)
  - Loaded inside corners need a fillet of at least half the thickness of the thinner member, and rib roots at least a third of the rib thickness. — [InnoStation](https://www.innostation3d.com/en/blogs/3d-college/ribs-gussets-fillets-and-bosses-shaping-a-single-3d-printed-part-so-it-breaks-where-you-want) (secondary)
  - Injection-molding guidance puts the rib-base fillet at 0.25–0.4 times the nominal wall. — [Wikipedia: design of plastic components](https://en.wikipedia.org/wiki/Design_of_plastic_components)
- Ribs and gussets:
  - Xometry: ribs half the wall thickness, spaced at least twice the wall thickness apart. — [Xometry: strong parts](https://xometry.pro/en/articles/3d-printing-strong-parts/)
  - One vendor gives 60–80% of the wall thickness. — [Fictiv](https://www.fictiv.com/articles/best-practices-for-adding-ribs-and-gussets-to-3d-printed-parts-for-structural-integrity)
  - Injection molding uses 0.4–0.6 times the wall. — [Wikipedia](https://en.wikipedia.org/wiki/Design_of_plastic_components)
  - Keep rib height at or below about 3 times the wall, and prefer several small ribs to one tall one. — [Fictiv](https://www.fictiv.com/articles/best-practices-for-adding-ribs-and-gussets-to-3d-printed-parts-for-structural-integrity), [Luis Llamas](https://www.luisllamas.es/en/3d-printing-ribs-stiffness/)
  - The molding rule exists because of sink marks, which FDM doesn't have. — [Qidi](https://qidi3d.com/blogs/print-lab/3d-printed-shelf-brackets-load-capacity-design)

  (All secondary, and they conflict.)
- Prusa: structural parts should be printed in the orientation that optimises their strength, because "FFF prints are stronger in one direction than another". — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)

### Inferences
- **Design assumption.** Treat Z strength (tension across layers) as 0.5 times the XY strength for design margin. That sits between the controlled 0.67 and the vendor's 0.2–0.25.
- **Orientation rules for generators:**
  - Suspension arms, links, steering knuckle plates and brackets: print lying flat, so the bending plane is in XY and no layer line runs across the main bending stress.
  - L and U brackets: print with the bracket profile in the XY plane, lying on its side, so the corner is formed by continuous perimeters. Mounting holes then become horizontal and need teardrops (question 8). If the holes must be vertical, add a large inside fillet or a 45° gusset and assume the Z-strength factor.
  - Gears and wheels: print with the axis vertical, so teeth and spokes are in-plane and the bore and hex print round and accurate.
  - Printed shafts and pins under bending or shear: print with the axis horizontal (Hubs), with a flat underside (a D profile) so they need no support.
- **Walls and infill.** Default structural parts to 4 perimeters (1.8 mm) and 20–40% infill, with a gyroid or grid pattern. For thin arms, size cross-sections so they are mostly perimeters.
- **Fillets.** Inside-corner fillet r ≥ max(1 mm, 0.5 × thinner member). Rib-root fillet ≥ rib thickness / 3. On downward-facing edges, swap the fillet for a 45° chamfer (question 8).
- **Ribs.** Thickness = max(2–3 line widths, 0.9–1.35 mm; 0.5–0.8 × wall). Height ≤ 3 × wall. Spacing ≥ 2 × wall. Gussets: a 45° hypotenuse, which is self-supporting.

### Gaps
- I found no controlled Z-to-XY ratios for PETG, ABS/ASA, PA or PA-CF.
- I found no fatigue data on fillet radius in printed parts.
- I found no reconciliation of Hubs' 4–5× claim with the measured 33%.
- I found no original CNC Kitchen page for the 22% walls-versus-infill test; it is cited via 3ders.

## 3. Fasteners in plastic: clearance holes, self-tapping pilots, heat-set inserts, nut traps, captive slots, counterbores, countersinks, set screws, dowel pins, retaining rings

### Takeaway
- **Clearance holes:** ISO 273 sizes, plus the printer's hole compensation.
- **Heat-set inserts:** use CNC Kitchen's datasheet holes (M2 3.2, M2.5 4.0, M3 4.0, M4 5.6, M5 6.4 mm), about 0.2 mm larger when the hole is printed, with depth about L + 1 mm.
- **Direct M3 screws:** a pilot of about 2.4–2.7 mm, which in PLA fails at about 1 Nm of torque.
- **Nut traps:** across flats + about 0.2 mm, depth + 0.2–0.3 mm.
- **Socket-head counterbores:** 6.5, 8 and 10 mm for M3, M4 and M5, about 0.5 mm deeper than the head.
- **Flat heads:** 90° countersinks sized to the ISO 10642 theoretical head diameter (6.72, 8.96 and 11.20 mm for M3, M4 and M5).

### Cited Findings

#### ISO 273 clearance holes (fine / medium / coarse, mm)
- M2: 2.2 / 2.4 / 2.6. M3: 3.2 / 3.4 / 3.6. M4: 4.3 / 4.5 / 4.8. Fine corresponds to ISO 286 H12, medium to H13 and coarse to H14. These are secondary chart sites, and their values agree. — [isocnc](https://isocnc.com/resources/clearance-hole-chart/), [mechcodex](https://mechcodex.com/reference/metric-clearance-hole-sizes), [builderology M3](https://builderology.com/thread-charts/m3-clearance-hole-size/)
- M5: 5.3 / 5.5 for fine and medium. — [Noramark countersink chart](https://www.noramark.com/resources/charts/countersink-dimensions/)

#### Heat-set inserts
- CNC Kitchen standard inserts, as reproduced from the datasheet on 3DJake (mm). L = length, D1 = insert outer diameter, D2 = centre tip diameter, D3 = hole diameter, W = minimum wall:

| Size | L | D1 | D2 | Hole D3 | Min wall W |
|---|---|---|---|---|---|
| M2 | 3.0 | 3.6 | 3.1 | 3.2 | 1.3 |
| M2.5 | 4.0 | 4.6 | 3.9 | 4.0 | 1.6 |
| M3 | 5.7 | 4.6 | 3.9 | 4.0 | 1.6 |
| M3 short | 3.0 | 4.6 | 3.9 | 4.0 | 1.6 |
| M3 Voron | 4.0 | 5.0 | 4.25 | 4.4 | 1.3 |
| M4 | 8.1 | 6.3 | 5.5 | 5.6 | 2.1 |
| M4 short | 4.0 | 6.3 | 5.5 | 5.6 | 2.1 |
| M5 | 9.5 | 7.1 | 6.3 | 6.4 | 2.6 |
| M5 short | 5.8 | 7.1 | 6.3 | 6.4 | 2.6 |
| M6 | 12.7 | 8.7 | 7.9 | 8.0 | 3.3 |

  — [3DJake: CNC Kitchen threaded inserts set](https://www.3djake.uk/cnc-kitchen/threaded-inserts-set-standard). The page gives no hole depth. The XXL set lists 5.7 mm holes for M4 and M5, which differs. — [3DJake XXL](https://www.3djake.com/cnc-kitchen/thread-insert-set-xxl)
- CNC Kitchen tested nearly 50 M3 inserts in holes from 3.6 to 4.6 mm:
  - The 4.0 mm packaging value is "a good number" for drilled holes.
  - As printed, a 4.2 mm CAD hole gave easy pre-seating with no burr under the insert, at about 90% of maximum strength.
  - Pull-out averaged about 1400 N (about 150 kg) at small diameters, then fell, sharply for large holes. In drilled holes the major drop came between 4.1 and 4.2 mm.
  - For smaller inserts, add 0.2–0.3 mm to the CAD diameter.
  - Install with the iron at 240 °C. Another CNC Kitchen article advises 10–20 °C above the print temperature, melting the insert about 90% of the way in and then pressing it flush.

  — [CNC Kitchen: datasheets](https://www.cnckitchen.com/blog/are-our-heat-set-insert-datasheets-wrong)
- CNC Kitchen also compared insert types in Prusament PLA at 100% infill and 0.15 mm layers:

| Insert | Hole | Pull-out | Torque |
|---|---|---|---|
| Ruthex | 4.0 mm | 181 kg | 3–4 Nm (the bolt heads sheared first) |
| eBay | 4.1 mm | 157 kg | 3–4 Nm |
| Injection-molding insert | 4.5 mm | 39 kg | 3–4 Nm |

  — [CNC Kitchen: cheap vs expensive inserts](https://www.cnckitchen.com/blog/threaded-inserts-for-3d-prints-cheap-vs-expensive)
- Ruthex (secondary reproductions of its drawing): 4.0 mm for the RX-M3x5.7 and 4.4 mm for the M3x5x4 (Voron) variant. Depth should be at least L + 1 mm, which is 6.7 mm for the 5.7 mm insert. Minimum wall 1.6 mm. — [Printables Ruthex tools](https://www.printables.com/model/707184-ruthex-practice-and-measurement-tools), [Helsinki Hacklab wiki](https://wiki.helsinki.hacklab.fi/3D-thread-inserts) (secondary)
- Creative3DP's chart gives printed M3 holes of 4.24 mm in PLA, 4.26 mm in PETG and 4.29 mm in ABS/ASA, with depth L + 0.5 mm and a 1.5 mm minimum wall. This conflicts on depth. — [Creative3DP chart](https://tools.creative3dp.com/blog/heat-set-insert-hole-size-chart/) (secondary)
- Generic chart (holes for a different insert design): M2 3.2, M2.5 3.7, M3 4.0, M4 5.3 mm. — [Albany County Fasteners](https://www.albanycountyfasteners.com/media/64/3d/5a/1764619189/heat-set-insert-specs.pdf)
- Xometry's inserts for plastic use smaller holes: M3 0.126 in (about 3.2 mm) and M4 0.167 in (about 4.2 mm). These are a different insert type. — [Xometry: standard inserts](https://www.xometry.com/standard-inserts/)

#### Screws driven directly into plastic (self-tapping machine screws)
- CNC Kitchen: an M3 screw in a 2.7 mm hole in Prusament PLA failed at about 1 Nm of torque ("the plastic failed"). A direct screw in a "slightly undersized" hole held 142 kg in pull-out, close to the good inserts. — [CNC Kitchen: cheap vs expensive inserts](https://www.cnckitchen.com/blog/threaded-inserts-for-3d-prints-cheap-vs-expensive)
- Calculators and guides put the M3 pilot at 2.3–2.5 mm; one suggests 2.4 mm (about 0.8 × D) and another about 2.6 mm. They suggest a boss of about 2–2.4 × D and engagement of 2–2.5 × D. — [3dcalculators](https://3dcalculators.com/screw-hole-size-calculator), [grandpacad chart](https://grandpacad.com/en/blog/screw-hole-size-chart), [buildcad hole sizes](https://buildcad.ai/guides/3d-print-hole-sizes) (secondary)

#### Hex nuts, nylon-insert nuts and nut traps
- ISO 4032 dimensions (mm). s = across flats, e = across corners, m = thickness:

| Size | s | e min | m max | m min |
|---|---|---|---|---|
| M2 | 4.00 | 4.32 | 1.60 | 1.35 |
| M2.5 | 5.00 | 5.45 | 2.00 | 1.75 |
| M3 | 5.50 | 6.01 | 2.40 | 2.15 |
| M4 | 7.00 | 7.66 | 3.20 | 2.90 |
| M5 | 8.00 | 8.79 | 4.70 | 4.40 |
| M6 | 10.0 | 11.05 | 5.20 | 4.90 |

  — [fasteners.eu ISO 4032](https://www.fasteners.eu/standards/ISO/4032/)
- DIN 985 nylon-insert nuts (mm). s = across flats, h = total height, m = height of the nut part:

| Size | s | h max | h min | m min |
|---|---|---|---|---|
| M3 | 5.5 | 4 | 3.7 | 2.4 |
| M4 | 7 | 5 | 4.7 | 2.9 |
| M5 | 8 | 5 | 4.7 | 3.2 |
| M6 | 10 | 6 | 5.7 | 4 |

  The page has no M2 or M2.5. — [fasteners.eu DIN 985](https://www.fasteners.eu/standards/DIN/985/)
- The OpenFlexure project sized its M3 nut traps from ISO 4032 at 5.7 mm across flats, reasoning that printers undersize small holes. It also offers a tighter 5.6 mm option. — [OpenFlexure MR 371](https://gitlab.com/openflexure/openflexure-microscope/-/merge_requests/371)
- Other guides make the pocket 0.2–0.4 mm wider across flats (5.7–5.9 mm for M3) and 0.2–0.3 mm deeper than the nut. They suggest a 3.4–3.6 mm M3 bolt hole. When a nut is inserted at a pause, its top should sit level with or below the top of the print. — [loftsmith screw holes](https://loftsmith.com/guides/screw-holes-3d-printing), [meshra bolt holes](https://meshra.ai/blog/bolt-and-screw-holes-3d-printing), [starthere00 captive nuts](https://starthere00.com/blog/captive-nut-3d-print), [Matthew Mead](http://matthewtmead.com/blog/captive-nut-technique/) (secondary)
- nophead buried M4 nuts (nominally 3.2 mm thick) with a 2.4 mm base and lid in 0.4 mm layers. He paused before the layer above the nut top (Z 6.0) and dropped the extruder to 100 °C while paused. He placed the nuts on a screw to avoid touching hot plastic. Steel doesn't bond to ABS, so the holes printed over the nuts were messy. — [Hydraraptor: buried nuts and hanging holes](https://hydraraptor.blogspot.com/2014/03/buried-nuts-and-hanging-holes.html)

#### Socket-head screws (ISO 4762) and counterbores
- ISO 4762 dimensions (mm). dk = head diameter, k = head height, s = hex socket size, t = socket depth:

| Size | dk max | k max | s | t min |
|---|---|---|---|---|
| M2 | 3.80 | 2.00 | 1.5 | 1.0 |
| M2.5 | 4.50 | 2.50 | 2 | 1.1 |
| M3 | 5.50 | 3.00 | 2.5 | 1.3 |
| M4 | 7.00 | 4.00 | 3 | 2.0 |
| M5 | 8.50 | 5.00 | 4 | 2.5 |
| M6 | 10.00 | 6.00 | 5 | 3.0 |

  — [fasteners.eu ISO 4762](https://www.fasteners.eu/standards/ISO/4762/)
- Counterbore diameter:
  - Most sources give 6.5 mm for M3, 8.0 mm for M4 and 10.0 mm for M5. — [Engineer's Bible](https://engineersbible.com/counterbore-socket-iso/), [kod5](https://www.kod5.com/k-engineering-data-sheets.html)
  - Alternatives: 9.5 mm for M5 — [Whole-Spec](https://whole-spec.com/en/counterbore/counterbore); 8.25 and 9.75 mm for M4 and M5 — [True Precision](https://www.trueprecisionmachining.com/engineering/countersink-counterbore-chart/); 8.5 mm for M4 — [AIMS](https://aimsindustrial.com.au/blogs/product-guides/counterbore-drill-bits-size-chart-types-countersink-comparison)
- Counterbore depth:
  - Head height for a flush fit: 3, 4 and 5 mm. — [True Precision](https://www.trueprecisionmachining.com/engineering/countersink-counterbore-chart/)
  - 3.4, 4.6 and 5.7 mm. — [Mavlon](https://mavlon.co/post/counterbore-and-countersink-size-chart)
  - 3.5, 4.8 and 5.8 mm. — [Engineer's Bible](https://engineersbible.com/counterbore-socket-iso/)
  - Head height + 0.5–1 mm. — [Whole-Spec](https://whole-spec.com/en/counterbore/counterbore)

  Several sources attribute these to DIN 974-1, but none reproduces the standard's table.

#### Countersunk screws (ISO 10642 vs DIN 7991)
- ISO 10642 theoretical head diameter / head height (mm): M3 6.72 / 1.86, M4 8.96 / 2.48, M5 11.20 / 3.10. M6 dk is 13.44. Roymech notes that BS EN ISO 10642:2026 supersedes the 2019 edition. — [Fuller Fasteners](https://fullerfasteners.com/tech/iso-10642-specifications-hex-socket-countersunk-head-screws/), [Roymech](https://www.roymech.co.uk/Useful_Tables/Screws/cap_screws.htm), [Noramark](https://www.noramark.com/resources/charts/countersink-dimensions/)
- The older DIN 7991 heads are smaller. Values are dk max / dk min / k max / socket: M3 6 / 5.7 / 1.7 / 2, M4 8 / 7.64 / 2.3 / 2.5, M5 10 / 9.64 / 2.8 / 3, M6 12 / 11.57 / 3.3 / 4. The page shows "90°" for the head angle in a garbled layout. Note that fasteners.eu serves this DIN 7991 table under its ISO 10642 URL. — [fasteners.eu (ISO 10642 page showing DIN 7991)](https://www.fasteners.eu/standards/ISO/10642/)

#### Set screws (grub screws)
- ISO 4026 covers flat-point hex socket set screws from M1.6 to M24. DIN 913–916 correspond to ISO 4026–4029. An M3 set screw takes a 1.5 mm key, with key engagement of about 1.2 mm on short screws and 2 mm on longer ones, and a flat point of about 2.0 mm. Common lengths are 3, 4, 5, 6, 8 and 10 mm. A supplier suggests machining a flat on the shaft where the screw bears, for holding power. — [Engineers Edge ISO 4026](https://www.engineersedge.com/iso_set_screw.htm), [J&E Supply](https://www.jandesupply.com/reference-metric-set-screw-dimensions.php), [Induskart](https://www.induskart.co.in/grub-screw-sizes-and-point-types/)

#### Retaining washers (E-clips), DIN 6799
- Nominal dimensions (mm), where the size equals the groove diameter:

| Size (= groove dia) | Groove width m | Shaft range | Thickness s | Outer dia |
|---|---|---|---|---|
| 1.2 | 0.34 | 1.4–2 | 0.3 | 3.25 |
| 1.5 | 0.44 | 2–2.5 | 0.4 | 4.25 |
| 1.9 | 0.54 | 2.5–3 | 0.5 | 4.8 |
| 2.3 | 0.64 | 3–4 | 0.6 | 6.3 |
| 3.2 | 0.64 | 4–5 | 0.6 | 7.3 |
| 4 | 0.74 | 5–7 | 0.7 | 9.3 |
| 5 | 0.74 | 6–8 | 0.7 | 11.3 |
| 6 | 0.74 | 7–9 | 0.7 | 12.3 |

  — [fasteners.eu DIN 6799](https://www.fasteners.eu/standards/DIN/6799/)

### Inferences
- **Proposed fastener defaults** (CAD, vertical holes, `hole_comp` = 0.2 mm; values derived from the tables above):

| Feature | M2 | M2.5 | M3 | M4 | M5 |
|---|---|---|---|---|---|
| Clearance, normal (ISO medium + hole_comp) | 2.6 | 3.1* | 3.6 | 4.7 | 5.7 |
| Clearance, close (ISO fine + hole_comp) | 2.4 | 2.9* | 3.4 | 4.5 | 5.5 |
| Self-tap pilot (0.8 D; CNC Kitchen used 0.9 D for M3) | 1.6 | 2.0 | 2.4 (to 2.7) | 3.2 | 4.0 |
| Heat-set hole, printed (CNC Kitchen D3 + 0.2) | 3.4 | 4.2 | 4.2 | 5.8 | 6.6 |
| Heat-set depth (L + 1) | 4.0 | 5.0 | 6.7 | 9.1 | 10.5 |
| Heat-set boss OD (D3 + 2W) | 5.8 | 7.2 | 7.2 | 9.8 | 11.6 |
| Nut trap across flats (s + 0.2) | 4.2 | 5.2 | 5.7 | 7.2 | 8.2 |
| Nut trap depth (m + 0.3) | 1.9 | 2.3 | 2.7 | 3.5 | 5.0 |
| Nylock trap depth (h + 0.3) | n/a | n/a | 4.3 | 5.3 | 5.3 |
| Counterbore Ø (dk + 1.0; M5 table value 10.0) | 4.8 | 5.5 | 6.5 | 8.0 | 10.0 |
| Counterbore depth (k + 0.5) | 2.5 | 3.0 | 3.5 | 4.5 | 5.5 |
| Countersink 90°, top Ø (ISO 10642 dk + 0.3) | n/a | n/a | 7.0 | 9.3 | 11.5 |

  Values marked * use unverified ISO 273 M2.5 values (see Gaps).
- **Hex pockets.** Generate across-corners as s / cos 30°. Print traps with the nut axis vertical, so the hexagon is in XY.
- **Captive sliding-nut slots.** Make the slot s + 0.3–0.4 mm wide and m + 0.3–0.4 mm tall (looser than a trap, so the nut slides). The entry must not need support: put it on a side face with a teardrop or chamfered roof (question 8).
- **Underside nut traps and counterbores.** Generate a two-layer hanging-hole bridge above the cavity (question 8).
- **Countersinks.** Countersinks in top faces print without support. Countersinks opening onto the bed are 45° cones and are also support-free. DIN 7991 heads are smaller than ISO 10642 heads and will sit about 0.3–0.6 mm below a surface cut for ISO.
- **Torque.** Direct-screwed M3 joints in PLA should be specified for no more than about 1 Nm. Use inserts where torque or repeated assembly is expected.
- **E-clips** retain metal shafts in printed parts. Pick the clip whose shaft range starts at the shaft diameter: size 2.3 for a 3 mm shaft, 3.2 for 4 mm, 4 for 5 mm. Grooves of 0.64–0.74 mm cut into printed shafts would be weak, so use e-clips only on metal shafts.
- **M3 grub screws** clamping on a shaft should thread into a heat-set insert or a nut trap rather than plastic.

### Gaps
- ISO 273 values for M2.5 (commonly 2.7 / 2.9 / 3.1) and the M5 coarse value (commonly 5.8) were not verified from a fetched source.
- ISO 10642 data for M2 and M2.5 and DIN 985 data for M2 and M2.5 were not found.
- The DIN 974-1 counterbore table itself was not found.
- I found no dowel-pin data (ISO 8734 / ISO 2338, m6 tolerance), so 2 and 3 mm pins fall back on the press-fit rule in question 1.
- I found no pilot-hole data for PETG, ABS or nylon specifically, and no pull-out data at a known pilot diameter.
- Ruthex values come only from secondary reproductions.

## 4. Materials for printed RC parts: PLA, PLA+, PETG, ABS/ASA, PA6/PA12, PA-CF, PC, TPU

### Takeaway
Secondary sources agree on a split by part type:
- **PETG:** the default for most structural parts (chassis, mounts, trays, brackets).
- **Nylon or PA-CF:** high-stress, repeated-impact parts (A-arms, steering links, shock towers, motor mounts).
- **TPU (95A):** tires and bumpers.
- **ASA:** parts exposed to sun or heat.
- **PLA:** prototypes only. It softens near 55–60 °C.

Heat deflection values at 0.45 MPa, from manufacturer datasheets via compilations: PLA about 56–57 °C, PETG 69–72 °C, ABS 87–100 °C, ASA 91–103 °C, PC 112–115 °C, PA about 145 °C on average, PAHT-CF about 194 °C.

### Cited Findings
- Heat deflection temperatures from secondary compilations of datasheets. All are at 0.45 MPa unless stated, and the compilations don't always tie each value to one page:
  - Bambu Lab: PLA Basic about 57 °C, PETG Basic about 71 °C, ABS about 87 °C, ASA about 100 °C, PC about 112 °C, PAHT-CF about 194 °C. Bambu publishes no HDT for TPU 95A HF.
  - Polymaker: PETG 69 °C; ASA 103 °C at 0.45 MPa and 100 °C at 1.8 MPa.
  - Prusament PC Blend: 113 °C at 0.45 MPa and 93 °C at 1.80 MPa.
  - Filabase averages: PA about 145 °C, PC 115, ASA 91, ABS 89, PETG 72, TPU 68, PLA 56.
  - Another guide gives ABS at about 98–100 °C.

  — [OzFDM HDT chart](https://ozfdm.com.au/blogs/knowledge-base/ozfdm-heat-deflection-temperature-chart), [Spoolharbo](https://spoolharbo.com/heat-resistant-filament-buyers-guide/), [Filabase](https://filaments.ai-driven.ai/content/filament-properties-guide-mechanical-thermal-summary), [Wellwhisk](https://wellwhisk.com/3d-filament-heat-resistance-chart/) (secondary)
- Annealing:
  - Annealing in plaster raised PLA's heat resistance from about 60 °C to as high as 180 °C. In that test, PLA's average strength fell by more than 30% while PETG parts gained strength. — [CNC Kitchen: annealing in plaster](https://www.cnckitchen.com/blog/r85hx5mwi0vxk0gwdb7ko4rfj1g5y2)
  - Free annealing of PLA gave about +7.5% tensile strength, no change in layer adhesion, and warping. — [CNC Kitchen: annealing PLA](https://www.cnckitchen.com/blog/better-performing-3d-prints-with-annealing-but-part-1-pla)
  - Reported shrinkage conflicts: 1–2% in one source; about 5% in X and Y with about 2% growth in Z in another. — [Wevolver](https://www.wevolver.com/article/annealing-pla-to-maximize-strength-and-heat-resistance), [3DBite](https://3dbite.com/annealing-pla-petg-does-it-make-prints-stronger/) (secondary)
- Material by part:
  - PETG is "the best starting filament for 3D printed RC car parts" and the general-purpose pick for body mounts, battery trays, guards and moderate-duty brackets.
  - Nylon suits suspension arms, steering links and repeated-impact parts "when you can control moisture, print orientation, and dimensional fit", and also shock towers, A-arms and motor mounts.
  - TPU suits bumpers and tires.
  - ASA suits sun or hot-car exposure.
  - PLA is avoided for structural parts because it is brittle and softens with heat.

  — [Goodprints3D](https://www.goodprints3d.com/blogs/3d/best-filament-for-3d-printed-rc-car-parts-petg-nylon-tpu-or-asa), [3dprintem](https://www.3dprintem.com/best-filaments-for-rc-car-parts/), [itkacher](https://itkacher.com/pages/3d-print-settings-for-an-rc-car), [Arrma forum](https://www.arrmaforum.com/threads/what-filament-for-3d-rc-parts.41415/), [RC Cars Guide](https://rccarsguide.com/blog/3d-printed-rc-cars) (secondary, no controlled tests)
- Nylon printing: a forum user had to raise flow for consistent extrusion and stresses freshly dried filament. — [Arrma forum](https://www.arrmaforum.com/threads/what-filament-for-3d-rc-parts.41415/) (secondary)
- TPU:
  - 95A is the consensus hardness for tires. Soft tires balloon and rip at high speed. — [Siraya: TPU Shore hardness](https://siraya.tech/blogs/news/tpu-shore-hardness?shpxid=9ce1493f-5f9a-4480-90cd-ca8a482f3f58), [Cults printable RC tire pack](https://cults3d.com/en/3d-model/game/printable-rc-tire-pack) (secondary)
  - Starting settings: 230 °C nozzle, 35–60 °C bed, a maximum volumetric speed of 3 mm³/s (about 35 mm/s at 0.2 mm layers), and 0–1 mm retraction at 20–30 mm/s. Another guide prints at 20 mm/s. Tune flow within 95–105%, and dry Prusament TPU 95A for at least 4 h at 60 °C. — [3dstarter TPU](https://3dstarter.com/en/material/tpu-filament-guide), [Sovol TPU guide](https://www.sovol3d.com/blogs/news/tpu-3d-printing-guide-best-settings-for-flexible-parts-without-stringing-or-jams), [SlicerGuide TPU](https://slicerguide.com/posts/best-slicer-settings-for-tpu-flexible/) (secondary)

### Inferences
- **Default materials per generator:**

| Generator | Material |
|---|---|
| Tires | TPU 95A |
| Bumpers, skid nose pads | TPU 95A, or PETG for skid plates |
| Chassis plates, ladder rails, tubs, body posts, brackets, servo mounts | PETG (ASA when outdoors or in sun) |
| Arms, links, shock towers, motor mounts, hubs and wheels for bashers | PA or PA-CF, with PETG as the easy fallback |
| Gears | PA or PETG |
| Prototypes and fixtures | PLA |

- **Heat.** PLA's heat deflection of about 57 °C makes it unsuitable next to motors, ESCs, batteries, or a car parked in the sun. Use PETG or ASA from about 70–100 °C, and PA, PA-CF or PC for hotter spots.
- **Annealing.** Don't rely on annealing for printed fits. It shrinks or distorts the part and does not improve layer adhesion.

### Gaps
- Prusa's material table (truncated when fetched) and Bambu's filament table (HTTP 402) could not be read, so per-brand numbers for impact strength, tensile strength and moisture uptake (PA6, PA12, PA-CF, PC) are missing.
- I found no tire traction or wear data comparing TPU 85A and 95A.
- No manufacturer-recommended "functional part" print profiles were collected.
- PLA+ is uncharacterised: there is no standard for it.

## 5. Brackets: L brackets, corner gussets, U/channel brackets, servo and motor brackets, tube clamps

### Takeaway
No source gives standard parametric dimensions for printed brackets. Bracket generators have to be assembled from four things: the fastener tables (question 3), the rib, fillet and orientation rules (question 2), the support-free rules (question 8), and the few RC mounting patterns that were found. Those patterns are: 540 motors with a 36 mm can and 25 mm hole spacing (thread disputed, M3 or M2.6); adjustable mounts that accept 19–25 mm spacing with screws up to 3 mm; and conflicting, low-quality servo patterns.

### Cited Findings
- 540-size motors have mounting holes 25 mm apart, centre to centre. — [RC Tank Warfare forum](https://www.rctankwarfare.co.uk/forums/viewtopic.php?t=14031), [Magom HRC 540 motor listing](https://magomhrc.com/en/motors/7188-geared-motor-22-rpm.html)
- The thread is disputed: one forum calls them "M2.6 tapped", while a listing says M3. — same sources (secondary)
- An adjustable mount for 28 and 36 mm motors fits 19–25 mm hole spacings with screws no larger than 3 mm. — [Offshore Electrics](https://www.offshoreelectrics.com/proddetail.php?prod=ose-80080-c)
- A forum post says standard 1/8 and 1/10 motor mounts use 26 mm spacing, so a 25 mm motor may need a 1 mm slot. — [RC Tech forum](https://www.rctech.net/forum/electric-off-road/502933-can-540-550-motor-fit-1-8-motor-mount.html) (secondary)
- Servo hole patterns from low-quality sources:
  - Standard servos: 49.5 mm centre to centre with 3.2 mm holes, or alternatively 48.0 × 26.0 mm with 3.0 mm holes.
  - 9 g micro servos: 23 × 32, 26 × 26, 28.5 × 23 or 27–28 mm centre to centre, with 2.0–2.2 mm holes.

  — [Kpower servo drawings](https://www.kpower.com/insight_servo/7505.html), [microservomotor.com](https://microservomotor.com/common-specifications-and-parameters/micro-servo-mounting-pattern.htm) (secondary, mutually inconsistent)
- Boss sizing: a boss of about 2–2.4 × D for screws. — [buildcad hole sizes](https://buildcad.ai/guides/3d-print-hole-sizes) (secondary). Insert bosses need at least the minimum wall W from the insert table. — [3DJake CNC Kitchen table](https://www.3djake.uk/cnc-kitchen/threaded-inserts-set-standard)
- Bolt bearing is FDM's weak point, and one source recommends brass heat-set inserts for heavy loads. — [InnoStation](https://www.innostation3d.com/en/blogs/3d-college/ribs-gussets-fillets-and-bosses-shaping-a-single-3d-printed-part-so-it-breaks-where-you-want) (secondary)

### Inferences
Proposed parameter sets, derived from questions 1–3 and 8:
- **L bracket** (arm length a, width b, thickness t):
  - t = max(3 mm, 1.5 × screw D), which is at least 4 perimeters plus infill.
  - Holes are clearance holes; slots for adjustment are the clearance diameter wide and travel + diameter long.
  - Edge distance from hole centre to edge ≥ hole radius + 3 perimeters (1.35 mm). For M3 that is ≥ 3.1 mm; with an insert it is ≥ insert hole/2 + W = 3.6 mm.
  - Inside fillet ≥ max(1 mm, 0.5 t). Optional centre or edge gusset at 45°, with thickness = rib rule.
  - Print it lying on its side, profile in XY, with holes as teardrops; or flat with a large fillet and a Z-strength factor of 0.5.
- **Corner gusset:** a 45° triangular web, thickness 0.5–0.8 t (at least 2–3 line widths), with a fillet at the root ≥ web/3.
- **U or channel bracket:** wall t as above, and inside width = clamped part + snug allowance (+0.1–0.2 mm diametral equivalent). Print it opening upward (floor on the bed) so no roof needs bridging. Through-holes in the side walls are teardrops.
- **Motor plate (540):** a 36 mm boss or can pocket (+0.3–0.5 mm clearance), two M3 slots at 25 mm spacing (19–26 mm adjustable), and a pinion window. Use PETG or PA, since motor heat rules out PLA.
- **Servo bracket:** take the hole pattern from the servo model's own data. The plugin environment has a servo-assets tool, and the web patterns above conflict. Use self-tap pilots or M3 inserts for the tabs.
- **Tube clamp** (tube Ø d):
  - Bore = d + 0.1–0.2 mm, snug, printed with its axis vertical.
  - Split slot 1.5–2 mm wide.
  - Clamp screw M3: clearance hole on one side and nut trap or insert on the other, at a distance from the bore ≥ nut s/2 + 2 perimeters.
  - The clamp bolt axis is horizontal, so use teardrop holes and a hexagonal nut trap with a flat or teardrop top.

### Gaps
- No reliable servo hole patterns (use manufacturer drawings).
- No load-test data for printed brackets.
- No tube-clamp design guidance.
- The 540 thread size is unresolved.
- No 380 or 550 motor patterns.
- No standard RC bracket thickness.

## 6. Chassis and body: plate, ladder and tub chassis; wheelbase and track per class; body posts, clips, bumpers, skid plates, magnet mounts

### Takeaway
The 2026 ROAR rulebook gives primary dimensional envelopes for the racing classes. Some width limits apply to the chassis and others include the body, so compare like with like:

| Class | Wheelbase | Width | Length |
|---|---|---|---|
| 1/10 touring | 250–270 mm (typically about 257 ± 2 mm) | 190 mm max without body, 195 mm with body | ≤ 460 mm |
| 1/10 buggy | 229–292 mm | ≤ 250 mm | ≤ 457.2 mm |
| 1/10 short course | 320–335 mm | 273–296 mm | — |
| 1/8 electric buggy | 270–330 mm | ≤ 310 mm | — |
| 1/12 pan car | 184–222 mm | chassis ≤ 172 mm, body ≤ 174 mm | — |

Scale and RTR references from manufacturer and retailer specs:

| Model | Wheelbase | Width or track |
|---|---|---|
| Axial SCX10 III | 312–313 mm | — |
| Traxxas TRX-4 | 324 mm (adjustable 300 / 312 / 336) | about 249 mm wide |
| Axial SCX24 C10 | about 132–133 mm | — |
| Kyosho Mini-Z MR-03 | 90 / 94 / 98 / 102 mm | treads 56.5–68.5 mm |
| Traxxas 1/16 E-Revo | 202 mm | 239 mm track |
| Traxxas Slash 2WD | 335 mm | 296 mm |

Body posts are about 6 mm in diameter (magnet kits require 6 mm or less). Bumpers in ROAR classes must be shock-absorbing and non-metallic, which TPU satisfies.

### Cited Findings

#### ROAR Rules Ver. 26-10a (effective 16 Oct 2026), primary source
- **§1.1.1, 1/10 electric off-road buggy:** wheelbase 229–292 mm; length ≤ 457.2 mm; width ≤ 250 mm; height ≤ 203.2 mm. Minimum weight 1474 g (2WD) or 1588 g (4WD). Wheels are 2.2" nominal or 61 mm nominal; tires are rubber only, ≤ 90 mm in diameter and ≤ 44.45 mm wide. 540 motor, 2S LiPo. — [ROAR Rule Book](https://www.roarracing.com/downloads/ROAR_Rule_Book.pdf)
- **§1.2.1, 1/10 electric off-road (stadium) truck:** wheelbase 229–292 mm; length 387–457.2 mm; width ≤ 330 mm. Minimum weight 1701 g (2WD) or 1815 g (4WD). — same
- **§1.3.1, 1/10 short course truck:**
  - Wheelbase 320–335 mm (12.59–13.19 in).
  - Length: 2WD minimum 540 mm, 4WD minimum 511 mm, maximum 568 mm.
  - Vehicle height ≥ 199 mm.
  - Width: 2WD 290–296 mm, 4WD 273–296 mm.
  - Minimum weight 2098 g (2WD) or 2505 g (4WD).
  - §1.3.5: front and rear bumpers made of non-metallic material with no sharp edges.
  - §1.3.6: the front bumper must be at least 171.45 mm (6.750 in) wide and no wider than the inner sidewall of the front tire when the wheels are straight.

  — same
- **§1.4.1, 1/8 electric off-road buggy:** wheelbase 270–330 mm; length ≤ 730 mm; width ≤ 310 mm; height ≤ 250 mm with the suspension fully compressed; minimum weight 3200 g. — same
- **§1.7.1, 1/12 electric on-road (IFMAR):** wheelbase 184–222 mm; length 320–380 mm; height ≥ 70 mm. Width: chassis ≤ 172 mm, body ≤ 174 mm. Minimum weight 730 g; ground clearance ≥ 3 mm. §1.8.1 (GT12) has the same wheelbase and chassis width. — same
- **§1.10.1, 1/10 electric touring (T-2, IFMAR ISTC):**
  - Wheelbase 250–270 mm; total length ≤ 460 mm.
  - Height ≥ 117 mm with 10 mm blocks under the chassis.
  - Track width ≤ 195 mm with body, ≤ 190 mm without.
  - Minimum race weight 1300 g.
  - Minimum ground clearance (on carpet): "F=4 mm/R=5 mm". The same table uses F for foam and R for rubber in its wheel rows, so this most likely means 4 mm with foam tires and 5 mm with rubber.
  - §1.10.4, body (GBS-II): shell width ≤ 195 mm; total body length 410–460 mm.

  — same
- **§9.2 bumpers:** bumpers are not required in all classes. When used, they "must be shock absorbing and non-metallic, with no sharp edges". Rigid bumpers such as fiberglass and composites are not permitted. A bumper may not extend to the side beyond the outer edge of the tires. — same
- **§10.1.2:** nuts or axles may not protrude more than 1/16" beyond the outer edge of the tire. — same

#### Manufacturer and retailer specifications
- 1/10 touring cars mostly fall between 255 and 260 mm of wheelbase, about 257 ± 2 mm, and most bodies are made for a 190 mm width. — [EuroRC body size guide](https://www.eurorc.com/page/138/rc-car-body-size-guide), [Printables wheelbase reference 255/257/260](https://www.printables.com/model/844868-rc-car-110-wheelbase-reference-255257260-milimeter), [RC Tech forum](https://www.rctech.net/forum/rookie-zone/1086125-first-touring-street-car.html)
- Team Associated B6.1 and B6.1D: 277–279 mm. B6 and B6D: 280–282 mm. B6.3D: 280–282 mm. — [Associated B6.1D](https://www.associatedelectrics.com/news/latest_products/2100-new_rc10b6_1d_team_kit), [Associated B6/B6D](https://www.associatedelectrics.com/news/latest_products/1797-new_rc10b6_and_rc10b6d_team_kits), [Hobbies Galore B6.3D](https://hobbies-galore.com/team-associated-rc10-b6-3d-team-1-10-2wd-electric-buggy-kit/)
- Traxxas Slash 2WD: 335 mm (13.2 in) wheelbase, 296 mm (11.65 in) width. — [RC Visions](https://rcvisions.com/products/traxxas-slash-2wd-hd-w-usb-c), [Hobby Addicts](https://www.hobby-addicts.com/products/traxxas-slash-2wd-hd)
- Traxxas TRX-4: 324 mm stock, adjustable to 300, 312 or 336 mm; width 248.5–249 mm. — [Big Squid RC review](https://www.bigsquidrc.com/traxxas-trx-4-scale-trail-crawler-review/), [manuals.ca TRX-4 specs](https://manuals.ca/traxxas/trx-4/specifications)
- Axial SCX10 III: 12.3 in (312 mm per Hobbytown, 313 mm per another table). The Gladiator is about 353 mm. — [Hobbytown SCX10 III](https://www.hobbytown.com/axial-scx10-iii-base-camp-rtr-4wd-trail-truck-white-axi-1375t1/p1589165), [RC Cars Guide SCX10 III](https://rccarsguide.com/blog/axial-scx10-iii-review)
- Axial SCX24: the C10 is about 132 mm (one source) or 5.2 in (133.2 mm) (another). The Gladiator is 155 mm. A comparison table lists the TRX-4M Bronco at 155 mm. — [Midwest Model RR](https://midwestmodelrr.com/axi00001v2t3/), [Crawler College](https://www.crawlercollege.com/axial-scx24-1-24-chevrolet-c10-review/), [RC Cars Guide SCX24](https://rccarsguide.com/blog/axial-scx24-review) (secondary)
- Kyosho Mini-Z MR-03, wheelbase and tread (front / rear):
  - MR-03EVO N-MM2: 94.0 mm, tread 61.5–63.0 mm.
  - MR-03EVO W-MM: 98.0 mm, tread 61.5–66.5 / 61.5–65 mm.
  - MR-03VE PRO: 98.0 mm; wide tread 61.5 / 59 mm, narrow tread 56.5 mm at zero offset.
  - RWD N-RM: 90.0 mm, tread 59.5 / 57.0 mm.
  - RWD W-LM: 102 mm, tread 68.5 / 65.0 mm.
  - Across bodies the range is 86–106 mm, with 98 mm popular for racing.

  — [Kyosho 32794](https://rc.kyosho.com/en/32794.html), [Kyosho 32790](https://rc.kyosho.com/en/32790.html), [Kyosho 32742](https://rc.kyosho.com/en/32742.html), [EVS Mazda Roadster](https://www.evshobbiesusa.com/products/mini-z-rwd-mazda-roadster), [RC Bombshells GT-One](https://rcbombshells.com/product/kyosho-mr-03-mini-z-ready-set-w-toyota-gt-one-no-3-body-red/), [Wikipedia Mini-Z](https://en.wikipedia.org/wiki/Mini-Z)
- Traxxas 1/16 E-Revo VXL: 202 mm (7.9 in) wheelbase, 239 mm track. Some brushed Slash and E-Revo variants are listed at 206 mm. — [AMain E-Revo VXL](https://www.amainhobbies.com/traxxas-1-16-erevo-vxl-4wd-brushless-truck-w-battery-wall-charger-tra7108/p34422), [RCMart blog](https://blog.rcmart.com/rc-traxxas-116-titan-380-brushed/), [RC Race Shop](https://www.rc-race-shop.de/en/rc-brands/traxxas/models/erevo-slash/)
- Body posts and magnetic mounts:
  - Magnetic marker kits require a 1/10 body post of at most 6 mm in diameter. — [Bittydesign marker kit](https://www.bittydesign.net/en/body-post-marker-kit)
  - Alloy magnetic posts list a 15 mm magnet, a 6 mm holder hole and 22 mm height. — [Amazon listing](https://www.amazon.com/Pothyes-Magnetic-Stealth-Invisible-Compatible/dp/B0D6W718D9) (secondary)
  - ABC Hobby sells a 6 mm conductive magnetic mount set. — [RCMart ABC Hobby](https://www.rcmart.com/abc-hobby-conductive-magnetic-body-mount-6mm-set-69291-00057286)
  - 15 × 1.5 mm holeless neodymium magnets and hollow magnets are sold for RC bodies. — [Green Stuff World](https://www.greenstuffworld.com/en/528-rc-body-magnets)

### Inferences
- **Chassis presets for the generators:** wheelbase and track from the tables above. Width defaults: 190 mm track for 1/10 TC, 250 mm for 1/10 buggy, 296 mm for SC, about 249 mm for a TRX-4-like crawler, about 170 mm for 1/12. The track rule for 1/12 is a chassis-width limit, so measure it without the body.
- **Body post:** 6 mm OD by default, with a clip-hole row. A magnetic post needs a 15 mm magnet pocket. Press fit per question 1 (magnet Ø + `hole_comp` − 0.05 to 0.1), or glue it. 15 × 1.5 mm magnets fit thin printed plates.
- **Bumpers:** default to TPU (shock-absorbing, non-metallic, no sharp edges), no wider than the tires. For SC, at least 171.45 mm wide. Skid plates are rigid PETG or PA plates under a TPU nose, with 45° chamfered leading edges, which are also support-free.
- **Ladder and plate chassis:** print rails and plates flat, with holes vertical. Rails get vertical-face ribs, which need no overhang.

### Gaps
- No chassis plate thickness, ladder rail section (for example SCX10 rail width and thickness), or tub wall data.
- No body-clip hole diameter or clip wire size.
- The SCX24's commonly quoted 133.7 mm could not be confirmed; sources give 132–133.2 mm.
- No 1/10 drift or 1/16 class rules.
- No buggy or SC track figures beyond the ROAR maximum widths.
- No magnet pull-force data.

## 7. Wheels and tires: sizes per class, 12 mm hex hubs and pins, offsets, beadlocks, printable rims, printed TPU tires, foam inserts

### Takeaway
The ROAR 2026 limits give the wheel and tire envelopes:

| Class | Wheel | Tire |
|---|---|---|
| 1/10 touring | Ø 47–50 mm (rubber) or ≤ 53 mm (foam); width 24–26 mm (rubber) or ≤ 28 mm (foam) | OD 63–67 mm, width 24–28 mm |
| 1/10 buggy | 2.2" bead, 55.88 ± 0.33 mm; width ≤ 38.43 mm | OD ≤ 90 mm, width ≤ 44.45 mm |
| 1/10 short course | 2.2" outer bead and 3.0" inner bead | mounted OD ≥ 106.68 mm (target 4.30" new) |
| 1/8 buggy | bead 79.0–83.5 mm | OD 109.22–119.38 mm |

- **Market TC wheels:** 52 mm diameter, 24 or 26 mm wide, offsets 0–9 mm.
- **12 mm hex hubs:** 5–7 mm thick, 5 mm axle bore, 2 × 10 mm drive pin, M4 axle nut.
- **SCX24:** 7 mm hex, 3 mm thick.
- **1.9" beadlocks:** typically 24 M2 screws per ring (6 through-screws and 18 threaded).
- **Printed TPU tires:** 95A, 2–3 walls, about 20% infill. Printed TPU foam inserts: 1 wall, 3.5–6% gyroid.

### Cited Findings
- **ROAR §1.10.1, touring:**
  - Wheel diameter ≤ 53 mm for foam and ≤ 50 mm for rubber, ≥ 47 mm for all types.
  - Wheel width ≤ 28 mm for foam and ≤ 26 mm for rubber, ≥ 24 mm.
  - Tire diameter ≤ 67 mm, and ≥ 63 mm for rubber.
  - Tire width 24–28 mm.
  - No capped tires; rubber only on pavement.

  — [ROAR Rule Book](https://www.roarracing.com/downloads/ROAR_Rule_Book.pdf)
- **ROAR §1.1.1, 1/10 buggy wheel drawing:**
  - 2.2" nominal: bead 2.20 in (55.88 mm) ± 0.013 in (0.33 mm); maximum diameter 2.42 in (61.468 mm); width ≤ 1.513 in (38.43 mm).
  - 61 mm nominal: bead 60.45–61.65 mm; maximum 65.30 mm; width ≤ 38.43 mm.

  — same
- **ROAR §1.2.1, stadium truck:** wheel bead 55–57 mm, overall wheel ≤ 62.5 mm, wheel width ≤ 51 mm. Tires ≥ 91.5 mm in diameter and 51–54 mm wide, rubber, not belted. — same
- **ROAR §1.3, short course:**
  - Wheel inner bead ≤ 76.20 mm (3.0"); outer bead ≤ 55.88 mm (2.2"); bead width ≤ 39.37 mm (1.55"); wheel width ≤ 41.91 mm (1.65").
  - Mounted tire ≥ 106.68 mm (4.20") for 2WD and ≥ 99 mm (3.9") for 4WD. The new-tire target is 4.30 in.
  - No dish-style wheels; no belted tires.

  — same
- **ROAR §1.4.1, 1/8 buggy:** wheel bead 79.00–83.50 mm, overall ≤ 88.50 mm, width ≤ 44.45 mm. Tires 109.22–119.38 mm in diameter and ≤ 46.99 mm wide, measured on the carcass. — same
- **ROAR §1.7.1, 1/12:** wheels 29–38 mm in diameter and 13–38 mm wide; foam tires. — same
- **ROAR §10:**
  - §10.2.4: internal locking rings may only retain the tire.
  - §10.3.1.1: foam inserts are allowed but may not be bonded.
  - §10.3.6: no more than 1/16" of rim may be exposed.

  — same
- **Market 1/10 TC sets:**
  - A 64 mm × 26 mm tire on a 52 mm, 12 mm-hex wheel with 3, 6 or 9 mm offset. — [LAFEINA listing](https://www.amazon.com/LAFEINA-Plating-Plastic-Replacement-Touring/dp/B0D2CXPH3X)
  - 24 mm wheels at 0 offset and 26 mm wheels at 2 mm offset. — [RC Ride](https://www.rc-ride.com/p/6/)
  - TC wheels are generally 24 or 26 mm wide and virtually all tourers accept either. Offset is the hub position relative to the rim width. — [AMain on-road guide](https://www.amainhobbies.com/choosing-the-right-onroad-rc-tires-and-wheels/cp1119)
- **Short course tire heights (Pro-Line):** Bald Eagle 4.1 in (104 mm), Hot Lap 4.21 in (107 mm, 45 mm wide), Street Fighter 4.3 in (109 mm), Mirage TT and Dumont 4.8 in (122 mm). Generic SC tires are listed at 106 mm and 118 mm. — [AMain Bald Eagle](https://www.amainhobbies.com/proline-bald-eagle-2.2-3.0-short-course-truck-tires-2-mc-pro10210-17/p1421150?v=1415904), [AMain Hot Lap](https://www.amainhobbies.com/proline-1-10-hot-lap-2.2-3.0-dirt-oval-short-course-tires-2-clay-pro10231-17/p1491084?v=1485415), [Fast Eddie's Street Fighter](https://www.fasteddiesrc.com/store/PRO1167-01-Pro-Line-Street-Fighter-SC-2-2-3-0-Short-Course-Truck-Tires-2-M2-p705665211), [AMain Mirage TT](https://www.amainhobbies.com/proline-mirage-tt-2.2-3.0-belted-short-course-truck-tires-2-medium-pro10248-11/p1596183?v=1578085), [HackFab Dumont](https://www.hackfabhobbies.com/products/proline-dumont-paddle-sc-2-2-3-0-sand-and-snow-tires), [Amazon 118 mm SC](https://www.amazon.com/3-0inch-Short-Course-Height-4-64inch/dp/B08THBPKKZ)
- **Crawler tires:** the "1.9" and "2.2" labels are wheel bead diameters. 1.9" tires are typically 108–121 mm (4.3–4.75 in) in outer diameter; the Mickey Thompson Baja Claw is 4.75 in (120 mm). 2.2" tires are typically 5.25–5.75 in; the Pro-Line Hyrax 2.2 is 5.75 in. — [RC Cars Guide crawler tires](https://rccarsguide.com/blog/rc-crawler-tires-guide), [RCCarHQ chart](https://rccarhq.com/rc-crawler-tire-size-chart/), [JConcepts crawler tires](https://jconcepts.net/crawler-tires) (secondary)
- **12 mm hex hubs:**
  - A stock 12 mm hex measured 6 mm thick on a 5 mm shaft with a 2 mm × 10 mm pin. A Traxxas hex used a 2 mm pin only 6 mm long. A hex that sits too deep can drive into the axle bearing when the wheel nut is tightened. — [RCTalk 12 mm wheel hexes](https://www.rctalk.com/forum/threads/12mm-wheel-hexes.133464/)
  - Aftermarket sets: 5 and 7 mm thick with a 5 mm axle hole and 2 × 10 mm pins; 5.5 and 7 mm; 7 mm. — [Rchobbytop](https://www.amazon.com/clp/B09LXN41TX), [KEAcvise](https://www.amazon.com/KEAcvise-Wheel-Aluminum-Adapter-Thickness/dp/B0GRZ23J38), [Integy](https://integy.shop/products/tires-inserts-wheels-for-1-10-rc-on-road-m-chassis-touring-cars-c31082silver)
- **12 mm to 17 mm adapter (Hot Racing WH17HS01):** 6 mm offset, 20 mm total length, 5 mm maximum axle diameter, M4 axle thread, 5 mm hex depth. It requires a 12 mm hex at least 5 mm thick and ships with four M4 axle nuts. — [Hot Racing](https://store.hot-racing.com/product-page/wh17hs01-hex-hub-adapters-12mm-to-17mm-w-6mm-offset)
- **17 mm wheel-nut threads:** M12 × 1.0 on some systems and M12 × 1.5 on Traxxas; the two are not interchangeable. — [Tekno forum](https://www.teknoforums.com/threads/convert-my-tekno-sct410-2-0-from-12mm-hex-hubs-to-17mm.3690/), [Corally forum](https://www.corallyforum.com/threads/17mm-drive-hubs-cross-brand-compatibility.390/) (secondary)
- **SCX24:** 1.0 in (25 mm) wheels with a 7 mm hex, 3 mm thick. One retailer says 1.3 in wheels use the same 7 mm hex. — [RC4WD 7 mm hex](https://store.rc4wd.com/axial-124-scx24-hex.html), [Axial Black Rhino 1.0](https://www.axialadventure.com/product/axial-black-rhino-wheel-1.0-7mm-hex-4-scx24/AXI-1796.html), [Injora SCX24 guide](https://www.injora.com/blogs/blog/scx24-tires-wheels-guide-how-to-choose-the-right-setup-beginner-to-advanced)
- **1.9" beadlocks:**
  - Locked Up RC rings use 24 M2 screws. Six pass through small holes and hold the ring to the wheel (M2 × 7 or × 8); the other 18 thread into the ring (M2 × 8 or shorter). — [Locked Up RC 1.9 Gridlock](https://www.lockeduprc.com/19-Gridlock_p_225.html)
  - Gear Head RC EZ-Loc 1.9: 12 mm hex, −6.4 mm offset, 6.4 mm backspacing, 32.8 mm wide with rings, six M2 × 6 screws per ring. — [Gear Head RC](https://www.gearheadrc.com/products/ghd00028)
- **Printed TPU tires and inserts:**
  - A printable tire pack recommends 95A or softer, 2–3 walls, 20% infill, and supports on rims and tires. — [Cults printable RC tire pack](https://cults3d.com/en/3d-model/game/printable-rc-tire-pack)
  - A printed crawler foam insert in 95A uses wall line count 1 and 6% gyroid; 3.5–6% infill is ideal. — [Cults class 0/1 tire insert](https://cults3d.com/en/3d-model/various/class-0-and-1-tire-insert-foam)
  - Soft TPU tires balloon and rip at high speed. — [Siraya](https://siraya.tech/blogs/news/tpu-shore-hardness?shpxid=9ce1493f-5f9a-4480-90cd-ca8a482f3f58)

  (All secondary.)

### Inferences
- **Printable 12 mm-hex rim:**
  - Hex pocket across flats = 12.0 + 0.15–0.2 mm (the nut-trap rule, s + 0.2), across corners = AF / cos 30°. Pocket depth = hub thickness (5, 6 or 7 mm; default 6) + 0.2–0.5 mm, so the hub's outer face seats on the wheel web.
  - Axle bore 5.2–5.5 mm: the hex locates the wheel, so the bore is clearance.
  - Web thickness 3–4 mm. Seat an M4 flanged or nylon nut (s 7) on the outside, in a counterbore of about 8 mm if recessed.
  - Print the wheel with its axis vertical, face down, so the hex prints accurate and no support is needed. Spokes, bead flanges and any lip must be ≤ 45° overhangs.
  - Offset = signed distance from the rim's centre plane to the hub mounting face. Presets: TC 0 / 3 / 6 mm; crawler about −6 mm.
- **Bead seat diameters for printed rims:**

| Rim | Bead seat |
|---|---|
| 2.2" | 55.88 mm |
| 1.9" | 48.26 mm (1.9 × 25.4) |
| 1.0" | 25.4 mm |
| SC outer | 55.88 mm |
| SC inner | 76.20 mm |
| 1/8 buggy | 79–83.5 mm |

  Keep rim widths inside the ROAR limits when a class is selected.
- **Printed TPU tire** (95A default, 85A option for crawlers): 2–3 perimeters and 10–20% gyroid. Print it on its side, with the axis vertical, so tread blocks are vertical extrusions and the sidewall is in XY. Tread block undersides must respect the 45° rule.
- **Printed insert:** 1 perimeter, 3.5–6% gyroid.
- **Beadlock ring for printed rims:** 6 + 18 M2 screws. M2 self-tap pilots of 1.6 mm (0.8 D) into PETG or PA rings, or clearance holes and nuts.

### Gaps
- No tread pattern rules for printed tires, no inner-diameter stretch allowance for TPU tires on bead seats, and no TPU traction or wear tests.
- 2.2" beadlock screw counts were not found.
- No detail on 1/8 buggy hub retention (axle thread, hub thickness).
- Mini-Z wheel mounting was not found.
- No TC offsets specified per chassis.
- I found no source stating that 1/10 touring tires are exactly "26 mm"; the rubber rule is 24–26 mm wheel width and 24–28 mm tire width.

## 8. Support-free design techniques: overhang limits, bridges, horizontal holes, hanging holes and counterbores, chamfers instead of fillets, arches and domes, splitting with pins, orientation, first-layer chamfers, text, ribs and bosses

### Takeaway
A support-free generator can rely on these primary-sourced rules:
- **Overhangs:** faces at most 45° from vertical by default, raised to 60° for good printers and 75° for 360°-cooled printers (Prusa).
- **Bridges:** at most 5 mm for clean results (Hubs; also the length below which Cura prints unsupported walls with normal wall settings).
- **Horizontal holes:** truncated 45° teardrops (nophead/NopSCADlib).
- **Holes hanging over a counterbore or nut trap:** a two-layer bridge trick. Layer 1 has two bridges with a hole-wide gap, layer 2 is a perpendicular bridge that closes the gap to a square, then the hole continues as an octagon. OrcaSlicer automates this as "Bridge counterbore hole" (partial bridge or sacrificial layer).
- **Downward fillets:** replace with chamfers (Prusa).
- **Bottom edges:** 45° chamfer (Hubs).
- **Large parts:** split them and join with alignment pegs (Prusa).

### Cited Findings

#### Overhang limits
- Prusa:
  - "A 3D printer can cleanly print overhanging structures with an angle between 45 and 60 degrees."
  - The Nextruder printers with 360° cooling (MK4S, CORE One/+ and CORE One L) manage "up to 75° without supports".
  - A 0.25 mm nozzle may manage less than 45°.

  — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)
- Hubs: 45° without loss of quality, because at 45° each layer rests on 50% of the previous one. Its test pieces ran to 70°. — [Hubs: How to design parts for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)
- Geometry-modification features in slicers:
  - OrcaSlicer's "Make overhang printable" converts overhangs beyond a maximum angle into printable conical material. "90° will not change the model at all", and its tip says about 45–60° usually works. — [OrcaSlicer wiki: overhangs](https://github.com/OrcaSlicer/OrcaSlicer/wiki/quality_settings_overhangs)
  - Cura's equivalent ("Make Overhang Printable") is off by default, with Maximum Model Angle 50. — [Cura fdmprinter.def.json](https://raw.githubusercontent.com/Ultimaker/Cura/main/resources/definitions/fdmprinter.def.json)

#### Bridges and what makes them sag
- Hubs: "If a bridge exceeds 5mm, sagging or marks from support material can occur." — [Hubs: How to design parts for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/). Prusa: "short horizontal bridges can be printed without supports". — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)
- Cura's bridge settings (Enable Bridge Settings is off by default). Taken together, these defaults show the slicer's levers against sag: less material, slower, more cooling.
  - Detection: Minimum Bridge Wall Length 5 mm ("Unsupported walls shorter than this will be printed using the normal wall settings"). Bridge Skin Support Threshold 50% ("If a skin region is supported for less than this percentage of its area, print it using the bridge settings").
  - Material and motion: Bridge Wall Coasting 100, Bridge Wall Speed 15 mm/s, Bridge Wall Flow 50%, Bridge Skin Speed 15 mm/s.
  - Cooling and layers: Bridge Fan Speed 100%. Bridge Has Multiple Layers is on, so the second and third layers above air also use bridge settings.

  — [Cura fdmprinter.def.json](https://raw.githubusercontent.com/Ultimaker/Cura/main/resources/definitions/fdmprinter.def.json)
- OrcaSlicer bridging:
  - Effective flow = bridge flow ratio × filament flow ratio × object flow ratio. A ratio below 1.0 reduces material against sag.
  - Bridge density defaults to 100%; recommended above 100%, up to a maximum of 125%; minimum 10%.
  - "Thick bridges" set the bridge line height equal to the nozzle diameter.
  - Extra bridge layers default to disabled; the page recommends at least "External bridge only".
  - "Bridge counterbore hole" options are none, partially bridge and sacrificial layer.

  — [OrcaSlicer wiki: bridging](https://github.com/OrcaSlicer/OrcaSlicer/wiki/quality_settings_bridging)
- A print-in-place surface over a Z gap that is too thin sags like a bridge, so use 2–3 layers. — [BuildCAD](https://buildcad.ai/3d-print-tolerance) (secondary)

#### Horizontal holes: teardrop, truncated teardrop, plus, slots
- NopSCADlib:
  - Teardrops are "For making horizontal holes that don't need support material. Small holes can get away without it, but they print better with truncated teardrops."
  - Setting `truncate = false` makes "traditional RepRap teardrops that don't even need bridging".
  - `teardrop_plus` elongates the profile by `er = layer_height/2` "so when sliced the staircase tips do not intrude into the circle".
  - `tearslot` and `vertical_tearslot` make slots that need no support.
  - Geometry: tangent half-width `x = R*tan(teardrop_angle/2)`, apex height `R + x*tan(teardrop_angle)`. The truncated version caps the shape with a flat at height R.

  — [NopSCADlib teardrops.scad](https://raw.githubusercontent.com/nophead/NopSCADlib/master/utils/core/teardrops.scad)
- Secondary guides: a teardrop with a 45° top, or adding 0.1–0.2 mm in Z, fixes the sagging roof of a horizontal hole. — [ucuz3d](https://www.ucuz3d.com/en/why-do-horizontal-holes-come-out-oval-achieving-exact/), [starthere00](https://starthere00.com/rules-of-thumb/3d-printing/dfm/holes-bores)

#### Holes hanging over a void (counterbores and nut traps on the underside): the bridging trick
- nophead (2014) builds the hole above the cavity in layers:
  1. Two bridges over the cavity, leaving a gap equal to the small hole's diameter. Each is a one-layer rectangle, clipped to the cavity and rotated to match the infill direction.
  2. A bridge in the opposite direction, which closes the opening into a square. Two sides rest on the layer below and two span the gap.
  3. An octagon, with four edges on the square and four spanning small gaps.
  4. Octagonal walls up to the top.

  This is "slightly weaker" than a printed membrane that is drilled out afterwards; add two layers of thickness if more strength is needed. — [Hydraraptor: buried nuts and hanging holes](https://hydraraptor.blogspot.com/2014/03/buried-nuts-and-hanging-holes.html)
- NopSCADlib `hanging_hole(z, ir, h = 100, h2 = 100)` makes a "Hole radius ir hanging at the specified z value above a void who's shape is given by a 2D child". The two bridge layers occupy z to z + 2·layer_height. The bridged square has side 2·ir. Bridge directions alternate between +45° and −45°. Above the bridges the hole is an 8-sided polygon, or a polyhole for larger radii. — [NopSCADlib hanging_hole.scad](https://raw.githubusercontent.com/nophead/NopSCADlib/master/utils/hanging_hole.scad)
- OrcaSlicer can do this at slice time: `counterbore_hole_bridging` = none, partially bridge or sacrificial layer. — [OrcaSlicer wiki: bridging](https://github.com/OrcaSlicer/OrcaSlicer/wiki/quality_settings_bridging)

#### Chamfers vs fillets on downward edges; first-layer chamfers
- Prusa: "If oriented towards the print bed, fillets create a very steep overhang." Use a chamfer when the finish matters; variable layer height can partly improve fillets. Chamfers on the edges of parts that slot together ease assembly. — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)
- Hubs: "include a 45° chamfer or radius on all edges touching the build plate". — [Hubs: How to design parts for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)

#### Splitting parts, alignment pins, orientation
- Prusa:
  - Splitting a model lets each part be oriented for better results and "minimize the number of supports required". Use PrusaSlicer's cut tool or Meshmixer.
  - Glue surfaces should be smooth and clean; light sanding and ironing help, and superglue can be too viscous for rough surfaces.
  - Add pegs "for alignment and strength".
  - Structural parts should be oriented for strength. Surfaces printed over supports come out rougher, so turn important surfaces toward the bed.

  — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)
- Hubs: print pins and bolts loaded in shear lying down. — [Hubs: part orientation](https://www.hubs.com/knowledge-base/how-does-part-orientation-affect-3d-print/)

### Inferences
- **Overhang rule for every generator.** Angle α is measured from vertical; a face whose normal points downward with n_z < −sin(α_max) is an overhang. Default α_max = 45°, with a printer option of 60° or 75°. The face test is n_z < −0.707 at 45°, −0.866 at 60° and −0.966 at 75°. Faces touching the bed (z ≤ first layer) are exempt.
- **Bridges.** A downward horizontal face is acceptable only if it is anchored on at least two opposite sides and its anchor-to-anchor span is at most 5 mm (option 10 mm for tuned printers). Long roofs should be replaced with 45° roofs, arches or ribs.
- **Horizontal holes.** For any hole whose axis is parallel to the bed, default to a 45° truncated teardrop. Its flat top is 2·R·tan 22.5° ≈ 0.83·R wide, a short bridge (2.1 mm for a 5 mm hole). Untruncated 45° teardrops reach R·√2 ≈ 1.414·R above centre and need no bridge at all.
  - Add the `teardrop_plus` Z-elongation of about layer_height/2.
  - A diamond (a square rotated 45°) with an inscribed circle of d has a diagonal of d·√2. It is fully self-supporting, but contact is only at four points, so it suits clearance holes only.
- **Underside counterbores, nut traps and bearing seats** that step down to a smaller through-hole: insert two bridge layers (0.4 mm at 0.2 mm layers).
  - Layer 1: two strips leaving a slot as wide as the hole.
  - Layer 2: perpendicular strips leaving a square of side d.
  - Then an octagon and the round hole.
  - Alternatively, generate a one-layer sacrificial membrane to be drilled out, or rely on Orca's slice-time option. Add 2 layers when the screw head bears on the bridged area.
- **Downward edges.** Use 45° chamfers instead of fillets. Keep fillets on vertical edges and upward-facing edges. Bottom outer edges get 0.4–0.6 mm × 45°.
- **Arches and domes.**
  - A pointed (gothic) arch whose two sides meet at ≤ 45° from vertical is self-supporting.
  - A semicircular arch needs a flat top or teardrop cap, bridged at ≤ 5 mm.
  - Domes are the same profile revolved.
  - Window and cable openings in vertical walls: teardrop or pointed tops.
- **Ribs and bosses:**
  - Vertical ribs (in Z) need no support.
  - Ribs under a horizontal face need 45° undersides (gusset shape).
  - Bosses hanging under a face need a 45° conical transition, which is the same as the cone Orca and Cura's "make overhang printable" add.
- **Text.** Put text on top faces (embossed or engraved) or on vertical walls. On vertical walls, engraved text is safest. The tops of letters have tiny overhangs, so use stroke ≥ 2 line widths (0.9 mm) and depth or height ≥ 2 layers. These are proposed numbers, not sourced (see Gaps).
- **Splitting.**
  - When no orientation passes both the strength rule (question 2) and the overhang rule, split the part on a plane that leaves each piece with a flat bed face.
  - Add 2–3 alignment pins (printed or steel dowels) with snug fit allowances (question 1).
  - Pin holes are vertical in both halves. Printed pins are D-shaped if printed horizontally.
  - Joining options: glue, a screw through clearance holes into an insert or nut, or a snap or dovetail.
- **Priority order when strength and support-free conflict** (an inference from Prusa's and Hubs' orientation advice):
  1. Keep load-bearing layers in XY.
  2. Remove overhangs by geometry (chamfers, teardrops, bridging layers).
  3. Split the part.
  4. Only then accept a weaker orientation.

### Gaps
- The search budget ran out, so I found no measured data on bridge sag against length or temperature, and no overhang-angle test results beyond Prusa's and Hubs' statements.
- No sourced rules on text size, arches or domes, ribs or bosses for FDM, or diamond holes.
- No source for the "flat-topped" bridge-length limit of truncated teardrops at large diameters.
- No dovetail or snap-joint sizing data.

## 9. Printability analysis methods: how slicers detect overhangs and bridges, minimum feature size, automatic orientation optimizers and their cost functions, and how a checker should report problems and fixes

### Takeaway
Slicers measure overhang angles in different ways:
- PrusaSlicer measures its support threshold from the horizontal plane (90 = vertical).
- OrcaSlicer generates support for slopes below its threshold angle, and falls back to a percentage of line width when the threshold is 0.
- Cura uses a "Support Overhang Angle" that defaults to 50 and adds less support as the angle rises.

Bridges are found per layer: Cura treats a skin region as a bridge when less than 50% of it is supported, and ignores unsupported walls under 5 mm. Orca classifies overhanging walls by the unsupported fraction of the line width, and prints a 100% overhang as a bridge.

The open-source orienter Tweaker-3 (GPL-3.0; weights trained by an evolutionary algorithm) and Bambu Studio's `Orient.cpp`, which uses the same parameter names, both score each candidate orientation. Their cost rises with overhang area and falls with bottom contact area and contour.

### Cited Findings

#### Overhang thresholds and conventions
- PrusaSlicer's overhang threshold is "the most horizontal slope (measured from the horizontal plane) that you can print without support material" (90 = vertical). "The lower the value, the less support will be generated." The page shows examples at 15, 35 and 55. Other relevant settings:
  - "Don't support bridges" prevents support under bridged areas.
  - Top contact Z distance of 50–75% of the layer height works well.
  - Support enforcers and blockers.

  — [Prusa KB: Support material](https://help.prusa3d.com/article/support-material_1698)
- OrcaSlicer: "Support will be generated for overhangs whose slope angle is below the threshold." When the threshold is 0, normal supports use the threshold overlap instead (a percentage of the outer wall line width), and tree supports use 30°. — [OrcaSlicer wiki: support](https://github.com/OrcaSlicer/OrcaSlicer/wiki/support_settings_support)
- Cura base defaults:
  - Support Overhang Angle 50 ("The minimum angle of overhangs for which support is added").
  - Support Z distance 0.1 mm, X/Y distance 0.7 mm.
  - Tree Maximum Branch Angle 60.
  - Minimum Support Area 0.
  - Overhanging Wall Angle 90 (walls overhanging more than this are printed with the overhang-wall settings).
  - Maximum Resolution 0.5 mm.

  — [Cura fdmprinter.def.json](https://raw.githubusercontent.com/Ultimaker/Cura/main/resources/definitions/fdmprinter.def.json)

#### Overhang walls, bridges and minimum features at slice level
- OrcaSlicer's "Detect overhang wall" "Detects the overhang percentage relative to the line width". Walls with "100% overhang are printed with the bridge settings". Related options:
  - "Extra perimeters on overhangs" adds wall paths where bridges cannot be anchored.
  - "Unsupported wall last" prints loops hanging in mid-air after the walls that anchor them.

  — [OrcaSlicer wiki: overhangs](https://github.com/OrcaSlicer/OrcaSlicer/wiki/quality_settings_overhangs)
- Cura's bridge detection uses Minimum Bridge Wall Length 5 mm and Bridge Skin Support Threshold 50% (both quoted in question 8). Thin features below Minimum Feature Size 0.1 mm are dropped, and thin walls are printed at no less than 0.2–0.3 mm line width. — [Cura fdmprinter.def.json](https://raw.githubusercontent.com/Ultimaker/Cura/main/resources/definitions/fdmprinter.def.json)

#### Tweaker-3 (Christoph Schranz), source code and README
- The README says it finds an object's orientation, with parameters "trained by an evolutionary algorithm". By default it minimises support volume; `--minimize surfaces` minimises supported surface instead. Extended mode (`-x`) "yields the most reliable results, but needs slightly more computation time". `--favside` boosts a preferred direction. The licence is GPL-3.0. The whitepaper is "Tweaker - Auto Rotation Module for FDM 3D Printing" (Schranz, 2016, ResearchGate 311765131). — [Tweaker-3 GitHub](https://github.com/ChristophSchranz/Tweaker-3)
- Candidate orientations (`MeshTweaker.py`):
  - The start orientation (0, 0, −1).
  - The 10 normals with the largest summed face area (`area_cumulation(10)`, exact-match grouping).
  - In extended mode, normals of random vertex triangles (`death_star(12)`) and 18 fixed supplements such as [0, 0, −1] and [0.7071, 0, −0.7071].
  - Duplicates within 5° are removed.

  — [Tweaker-3 MeshTweaker.py](https://raw.githubusercontent.com/ChristophSchranz/Tweaker-3/master/MeshTweaker.py)
- Cost ("unprintability", surface mode): `TAR_A·(overhang + TAR_B) + RELATIVE_F·(overhang + TAR_C)/(TAR_D + CONTOUR_F·contour + BOTTOM_F·bottom)`. Default constants: TAR_A 0.02325, TAR_B 0.17968, RELATIVE_F 11.2509, CONTOUR_F 0.21952, BOTTOM_F 1.32062, TAR_C −0.01656, TAR_D 1.05925. In volume mode the overhang is divided by 25, the denominator adds TAR_E·overhang, and a separate constant set applies (RELATIVE_F 6.6106, BOTTOM_F 1.1672, …). — [Tweaker-3 MeshTweaker.py](https://raw.githubusercontent.com/ChristophSchranz/Tweaker-3/master/MeshTweaker.py)
- Features:
  - Overhang faces: those whose normal's projection on the orientation is below ASCENT (−0.078 by default).
  - Surface-mode overhang: `2·Σ area·|min(n·o − ASCENT, 0)|²`, a squared penalty that grows as faces approach horizontal. Extended mode subtracts `PLAFOND_ADV·plafond`.
  - Volume mode: each face is weighted by `height_offset + height_log·log(height_log_k·h + 1)` and by `|inner|^OV_H`.
  - Bottom: the area of faces within FIRST_LAY_H (0.0475) of the lowest point.
  - Contour: `4·√bottom` in standard mode, or the summed bottom edge length plus CONTOUR_AMOUNT per edge in extended mode.
  - Faces smaller than NEGL_FACE_SIZE (0.474) are ignored unless 100 or fewer faces would remain.

  — [Tweaker-3 MeshTweaker.py](https://raw.githubusercontent.com/ChristophSchranz/Tweaker-3/master/MeshTweaker.py)

#### Bambu Studio auto-orient (src/libslic3r/Orient.cpp and Orient.hpp)
- Candidates:
  - The original pose.
  - 10 area-clustered face normals, with normals quantised to 1/1000.
  - 14 directions on the convex hull.
  - The principal axes of the area-weighted covariance, snapped to a real face normal within 1°.
  - 18 fixed supplements.
  - Duplicates removed.

  Ties prefer (0, 0, 1). — [Bambu Studio Orient.cpp](https://raw.githubusercontent.com/bambulab/BambuStudio/master/src/libslic3r/Orient.cpp)
- Cost, as summarised from the code:
  - Numerator: RELATIVE_F·(overhang·TAR_C + TAR_D + TAR_LAF·area_low_angle_faces).
  - Denominator: TAR_D + CONTOUR_F·contour + BOTTOM_F·bottom + BOTTOM_HULL_F·bottom_hull + TAR_PROJ_AREA·projected_area.
  - Penalty: +100 when bottom < BOTTOM_MIN.
  - Contour: estimated as `4·√bottom`, which the code says works better for "small bridges".
  - Bridges: no explicit detection.

  — [Bambu Studio Orient.cpp](https://raw.githubusercontent.com/bambulab/BambuStudio/master/src/libslic3r/Orient.cpp)
- Face weighting:
  - Appearance faces get weight ×(APPERANCE_FACE_SUPP + 1) = ×4.
  - Faces whose projection lies between −0.97 and −0.6427 (normals 14–50° from straight down) get a "cooling" weight (1 − projection).
  - "Low-angle faces" lie between LAF_MIN (cos 14°) and LAF_MAX (cos 1.4°).

  — [Bambu Studio Orient.cpp](https://raw.githubusercontent.com/bambulab/BambuStudio/master/src/libslic3r/Orient.cpp)
- Default parameters (`OrientParams`):
  - overhang_angle 30°, with `ASCENT = cos(π − overhang_angle)` = −0.866.
  - FIRST_LAY_H 0.2.
  - Bottom weights: 0.5 within FIRST_LAY_H and 1.0 within FIRST_LAY_H/2.
  - BOTTOM_MIN 0.1, APPERANCE_FACE_SUPP 3.
  - RELATIVE_F 6.6106, CONTOUR_F 0.23229, BOTTOM_F 1.16715, TAR_C 0.24308, TAR_D 0.62845. These are identical to Tweaker-3's volume-mode constants.
  - The header comments name no origin.

  — [Bambu Studio Orient.hpp](https://raw.githubusercontent.com/bambulab/BambuStudio/master/src/libslic3r/Orient.hpp)

### Inferences
- **Lineage.** Bambu Studio's orienter is evidently derived from Tweaker-3: it uses the same constant names, the same volume-mode constant values and the same cost structure. Tweaker-3 is GPL-3.0, so the plugin should re-implement the published idea (cost = overhang over bottom and contour) rather than copy code.
- **Recommended checker pipeline** for OmiGears generators (all inference). The `hole_comp` and wall checks come from question 1, the bridge limit from Hubs and Cura, the hanging-hole fix from nophead, and the orientation score from Tweaker and Bambu.
  1. **Face pass (fast, on the B-rep or mesh).** For each face with unit normal n and build direction +Z, compute the overhang angle from vertical as asin(−n_z) for n_z < 0. Flag the face if n_z < −sin(α_max) and the face is not at bed level (z_min ≤ first-layer height). Severity grows with the face area times (−n_z − sin α_max), mirroring Tweaker's squared penalty.
  2. **Classify flagged faces.**
     - Horizontal downward faces (n_z ≈ −1) are bridge candidates. Measure the shortest anchor-to-anchor span by checking which edges border material below. OK if the span is ≤ 5 mm (option 10 mm); otherwise flag it as a long bridge. If the face has no anchor at all, flag it as an island or mid-air start, which is always an error.
     - Cylindrical faces with a horizontal axis are holes or bosses lying down. Flag them if the radius is above about 1.5 mm (small holes "can get away without it", per NopSCADlib).
     - Downward-facing fillets are concave or convex toroidal or cylindrical faces whose normals sweep through steep angles.
  3. **Slice pass (robust, catches what normals miss).** Slice at the layer height. For each layer, compute area(L_k) − offset(L_{k−1}, layer_h·tan α_max). Here layer_h·tan α_max is the allowed outward step per layer: 0.2 mm at 45° and 0.35 mm at 60° for 0.2 mm layers. Leftover regions anchored on two opposite sides with span ≤ L_bridge count as bridges; the rest is unsupported. This mirrors Orca's "overhang percentage relative to the line width".
  4. **Minimum-feature pass.**
     - Error: walls < 1 line width (0.45 mm).
     - Warning: walls between 1 and 2 widths (0.45–0.9 mm).
     - Error: print-in-place gaps < 0.3 mm in XY or < 2 layers in Z.
     - Warning: features < 0.1 mm (Cura drops them).
     - Warning: horizontal pins under 5 mm, which are perimeter-only and weak.
     - Info: holes without `hole_comp`.
  5. **Orientation score** when the user asks "find a better orientation". Evaluate candidates: area-clustered normals, the principal axes, and ±X, ±Y, ±Z plus the 45° tilts. Cost = overhang (severity-weighted) / (1 + k1·bottom area + k2·contour) + k3·height. Add a strength term the slicers lack: a penalty when a generator-declared load axis or bending plane would put tension across layers.
- **Report format.** Each issue should carry:
  - Feature id and name from the generator.
  - Location: world point and bounding box, for highlighting in the viewport.
  - Kind: overhang, long bridge, island, horizontal hole, downward fillet, thin wall, small gap, Z gap.
  - Measured value against the limit (for example "62° from vertical, limit 45°" or "span 8.4 mm, limit 5 mm").
  - Area, and a severity: error (cannot print), warning (prints badly) or info.
  - A ranked list of concrete fixes, with the parameter change each implies, where possible as one-click generator parameter edits:
    - "chamfer edge 45° × 1.2 mm"
    - "convert hole to truncated teardrop (+0.1 mm Z)"
    - "add 2 bridging layers (hanging hole) above counterbore"
    - "rotate part 90° about X (cost 0.8 → 0.2)"
    - "split at z = 12 mm, add 2 × Ø3 mm pins"
    - "raise wall to 0.9 mm"

  Sort the report by severity, then by area, and give a summary score so the designer can compare orientations or variants. Re-run the check after a fix is applied, to show that the issue cleared.

### Gaps
- The academic literature on support-minimising build orientation, and its alternative cost terms (support volume, build time, surface roughness, staircase error), was not reached because the search budget was exhausted. The Tweaker whitepaper itself (ResearchGate) was not read.
- I could not confirm whether PrusaSlicer offers automatic orientation optimisation for FFF prints, as opposed to SLA.
- The Cura auto-orientation plugin page that I guessed (github.com/nallath/AutoOrientation) returned 404.
- I could not confirm whether OrcaSlicer's auto-orient is the inherited Bambu code.
- I did not establish exactly how PrusaSlicer detects bridges internally; I found no documentation of it.
- The Bambu cost formula is as summarised from source by the fetch tool. Read `Orient.cpp` directly before re-implementing it.
