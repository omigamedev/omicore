# Strong, light, lean and support-free FDM parts: design rules a generator can apply (beyond the earlier structure and fastener notes)

Scope note. The earlier notes already cover: hole shrinkage and polyholes, fit classes and print-in-place gaps, teardrops, the sacrificial-layer and two-layer bridging trick for hanging holes, overhang limits (45–60°, 75° on Nextruder printers), bridges, elephant-foot chamfers, anisotropy (Z about 0.5–0.67 of XY), CNC Kitchen's hook tests on perimeters and extrusion width, PLA annealing, rib and gusset proportions, heat-set inserts, nut traps, counterbores and printed threads (`Printable RC vehicle mechanics/structure_printing.md` sections 1, 2, 8; `Fasteners splitting molds and laser/fasteners_inserts_holes.md` sections 1–5). This file adds what those notes lack. Where a rule restates an earlier one, it is only referenced.

Source tags: **(primary)** = the test author, standard, datasheet or paper itself; **(secondary)** = vendor blogs, calculators, forums; **(snippet)** = only seen in a search-result summary, not on a fetched page.

## 1. Lightweighting: holes, pockets, webs, ribs, lattices, and how slicers turn them into perimeters and infill

### Takeaway
Strength in an FDM part follows the material that lies along the load path, and the cheapest load-bearing material is perimeter, not infill. So for lightweighting it beats cutting holes into a solid slab: make every web, rib and ligament an exact multiple of the extrusion line width, so the slicer fills it with solid perimeters and no gap fill or infill. Then let the slicer's sparse infill fill only thick, lightly loaded cores. I found no printing-specific rule for the ligament left around a lightening hole. The rules below rest on that perimeter logic, on Bayer/Hubs fillet ratios, and on gear-rim data.

### Cited Findings
#### Perimeters, infill and material placement
- CNC Kitchen's gradient-infill test (3-point bending bars, Prusa i3, Cura 4.4) found that grading infill density by distance from the walls (25–300% flow over a 4 mm gradient) gave a bending stiffness per weight of 3.2–3.4. Weight-matched uniform 46% infill gave 2.7, and plain 30% infill 2.85. The text claims "almost 30%" more stiffness at equal weight, but the chart values work out to about 19–26%. Stiffness per print time was 7.2–7.4 against 4.5–4.6. On a hook, the gradient did not beat simply raising the infill. The author's reasoning is that most parts are loaded most at the surface and least in the core, and he notes that the gradient is inefficient when the load case is unknown. — [CNC Kitchen: Gradient infill](https://www.cnckitchen.com/blog/gradient-infill-for-3d-prints) (primary)
- CNC Kitchen's nozzle comparison found strength "basically proportional to the amount of material". Bigger nozzles do not bond layers better or reinforce the plastic. — [CNC Kitchen: Big nozzles](https://cnckitchen.com/blog/big-nozzles-how-do-they-make-your-3d-prints-stronger?format=amp) (primary, via search summary)
- CNC Kitchen, on hooks: "instead of a lot of infill, increase the number of perimeters". In a hook printed flat, the lines then follow the internal forces. Two perimeters at double extrusion width (39 kg) beat four at standard width (33 kg). — [CNC Kitchen: Extrusion width vs strength](https://www.cnckitchen.com/blog/the-effect-of-extrusion-width-on-strength-and-quality-of-3d-prints) (primary; the numbers are also in the earlier notes)
- CNC Kitchen compared printed PLA and PETG with wood: per unit weight, the prints "lacked stiffness" and are "not very well suitable for lightweight applications if you don't properly tune infill and perimeters". — [CNC Kitchen: 3D prints or wood](https://www.cnckitchen.com/blog/whats-stronger-3d-prints-or-wood) (primary, via search summary)
- A PLA study cited by Snapmaker reports stiffness rising from 626 to 720 to 804 MPa for 1, 2 and 3 perimeters at 20% infill. — [Snapmaker: wall thickness](https://blog.snapmaker.com/blog/3d-printer-wall-thickness/) (secondary)
- The Voron print profile is 0.4 mm line width, 0.2 mm layers, 40% infill, 4 perimeters and 5 top/bottom layers, with no supports. Some heavily loaded V2 frame parts call for 5 perimeters, 8 top/bottom layers and 50% infill. — [HackMD Voron print notes](https://hackmd.io/P_XMpxHGRCe9__FdwCZJsg?view=1) (secondary); Voron's own calibration cube lists 40% infill and 0.2 mm layers — [Printables: Voron Design Calibration Cube](https://www.printables.com/model/758730-voron-design-calibration-cube) (primary)

#### Walls as multiples of line width (why they matter)
- Prusa: with the 0.4 mm nozzle the line is 0.45 mm wide, so 1–4 perimeters make 0.45 / 0.9 / 1.35 / 1.8 mm walls. In Prusa's table a wall between one and two perimeters is marked not printable. "Detect thin walls" cannot repair walls thinner than one perimeter. — [Prusa KB: Modeling with 3D printing in mind](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135) (primary)
- The Arachne generator (now the PrusaSlicer, Cura and Orca default) produces perimeters and gap fill with varying widths, and it greatly reduces the small gap-fill extrusions. For gap fill that matters cosmetically or functionally, Prusa says to use Classic perimeters. — [Prusa KB: Arachne perimeter generator](https://help.prusa3d.com/article/arachne-perimeter-generator_352769) (primary)
- A PrusaSlicer issue notes that the slicer recommends a wall thickness for each extrusion width. In the example, a 0.49 mm width gives a recommended two-perimeter wall of 0.92 mm, and a 0.9 mm wall left gaps between the perimeters. — [PrusaSlicer issue #8578](https://github.com/prusa3d/PrusaSlicer/issues/8578) (secondary, user report)
- Akaki Kuumeri chose 0.75 mm flexure walls because, on a 0.4 mm nozzle, "your slicer will print exactly two lines wide". — [Akaki Kuumeri: 3D printed flexures (Core77 webinar)](https://s3files.core77.com/images/c77_webinar_series/Akaki-Kuumeri-3D-printed-flexures.pdf) (primary)

#### Ribs, webs and rims (proportions that carry over from moulding and gearing)
- Rib thickness is 60–80% (or 40–60%) of the wall, rib height at most 3× the wall, and rib spacing at least 2× the wall. Adding ribs beats making them taller. A fillet at the rib root is "no greater than 50% of the rib thickness". Thick ribs and intersections should be cored out to keep walls uniform. — [eFunda rib design](https://www.efunda.com/designstandards/plastic_design/ribs.cfm), [Core77 ribs and gussets for 3D printing](https://www.core77.com/posts/66446/Best-Practices-for-Adding-Ribs-and-Gussets-to-3D-Printed-Parts-for-Structural-Integrity) (secondary; moulding-derived. The earlier notes give the FDM version: rib ≥ 2–3 line widths.)
- Gear rims: AGMA recommends a rim no thinner than 1.2 × the whole tooth depth (backup ratio m_B ≥ 1.2). In tests of thin-rim gears with holes, the bending fatigue limit "significantly decreased" at a rim-thickness-to-module ratio of 2.5. That study did not vary web thickness. — [Springer, Int. J. Automotive Technology 2024: thin-rim gears with holes](https://link.springer.com/article/10.1007/s12239-024-00020-y) (primary)
- A lightweight-gear patent: the web has uniform thickness except where lightening apertures are cut. Fewer, larger holes saved weight and still met the stiffness and stress targets. — [US 10,865,867 Lightweight torque transmission gear](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10865867) (primary)
- Hole-to-edge and hole-to-hole spacing in plates: practitioners use about 1.5 × D from centre to edge and about 1.5 D between holes. AS 4100 (bolted steel) gives 1.75 d_f to sheared edges and 2.5 d_f pitch. These are bolt rules, not lightening-hole rules. — [Eng-Tips: minimum edge distance](https://www.eng-tips.com/threads/minimum-edge-distance-for-bolt-holes.486677) (secondary)
- Kuhn and Levin's NACA reports on shear webs with flanged lightening holes give design charts for the lightest web proportions. I did not open them. — [DTIC ADA801382](https://apps.dtic.mil/sti/tr/pdf/ADA801382.pdf) (not read)

#### Exposed lattices (honeycomb, gyroid)
- In PLA FDM lattices, wall thickness and cell size were the main drivers of tensile strength and modulus, with contributions of 36.5% and 53.5%. More cells and thicker walls raised both properties. Corner fillets reduced them in that prismatic-cell tensile study. Strength-to-weight was about 5.78 MPa/g. — [Khan et al., Aston: Tensile properties of 3D printed PLA prismatic cellular structures](https://publications.aston.ac.uk/id/eprint/46681/1/H_Khan_et_al_Tensile_properties_of_3D_printed_PLA_prismatic_cellular_structures_an_experimental_investigation.pdf) (primary, via search summary)
- FDM ABS gyroid lattices followed Gibson–Ashby scaling, and the authors fitted predictive formulae. — [Birmingham: ABS gyroid FDM](https://research.birmingham.ac.uk/files/179865010/1_s2.0_S1751616122003526_main.pdf) (primary, via search summary)
- A PLA scaffold study reported about 18% higher compressive strength and 16% higher modulus for a Schoen gyroid than a Schwarz primitive. Pure-PLA gyroid and primitive lattices beat their PLA-CF versions in strength and specific energy absorption. — [PMC10975718](https://pmc.ncbi.nlm.nih.gov/articles/PMC10975718), [PMC9654767](https://pmc.ncbi.nlm.nih.gov/articles/PMC9654767) (snippet; I did not verify which of the two articles holds which claim)
- NASA studied FDM lattices in 2024. — [D'Souza, Polymers 2024 (NTRS)](https://ntrs.nasa.gov/api/citations/20240011026/downloads/2024_DSouza_Polymers_FDM_Lattice.pdf) (not read)

### Inferences
- **Line-width quantisation (the core rule).** Every thin web, rib, spoke, ligament and flexure gets thickness t = w + (k − 1)·s for an integer k ≥ 2. Here w is the line width and s the perimeter spacing. Classic Slic3r spacing is s ≈ w − h(1 − π/4); for w = 0.45 and h = 0.2 that gives about 0.41 mm, so 2/3/4 lines ≈ 0.86/1.27/1.68 mm. Prusa's round values (0.9/1.35/1.8) and the issue's 0.92 mm for w = 0.49 bracket this formula. The formula itself is my inference from Slic3r flow maths and is not on a fetched page. Under Arachne a near-miss is filled by widening lines, so being exact matters less. It still avoids gap fill and the "1–2 perimeter" dead band. Expose `line_width` (default 0.45) as a printer parameter and snap thickness to the nearest k.
- **Ligament around a lightening hole.** Each hole boundary gets its own n perimeters. So a ligament between a hole and an edge, or between two holes, holds 2·n lines when solid: about 1.7 mm at n = 2, 2.6 mm at n = 3, 3.4 mm at n = 4. Propose ligament ≥ 2·n·w (no infill inside), and never below the 1.5 D edge-distance practice when the hole carries a fastener.
- **Gears (spur, helical, sprockets).** Keep the rim below the root at least 2.5 m, and better 3 m. That is above the 2.5 m fatigue knee and at least 1.2 × 2.25 m whole depth = 2.7 m. Use a web of at least 3 lines, or 0.3–0.5 × face width for helicals, and a hub of 2–2.5 × the bore or insert wall (see the earlier notes). Cut lightening holes as 3–6 round or kidney cut-outs (fewer, larger, per the patent). Keep ligament ≥ 2·n·w between holes, and fillet the cut-out corners with r ≥ 0.5 × web thickness. On a gear printed flat, lightening holes are vertical holes and need no support.
- **Arms and plates.** For bending, put material in flanges: an I or channel section of two wall-thickness flanges joined by a 2–3-line web, or a triangulated truss of 2–4-line struts with 45–60° members. Flat-printed truss struts are vertical walls, so they are support-free. Prefer this to a solid plate with 20% infill. CNC Kitchen's material-proportional and outer-fibre results mean the slicer's infill core is the least efficient material.
- **Pocket floors.** A blind pocket cut from the top face has a floor that is just bottom layers plus infill. Make it at least the slicer's bottom-shell thickness (5 × 0.2 = 1.0 mm Voron-style) and give it a corner radius ≥ the line width. A pocket opening downward needs a bridged or 45° ceiling (see section 4).
- **Exposed lattices.** Use them for cosmetic or energy-absorbing panels only. A generator-made honeycomb should use 2-line walls (about 0.86–0.9 mm) and cells ≥ 6 mm across flats, with vertical walls so it is support-free. The cell-size limit is my inference: smaller cells raise strength per the Aston study but add print time and seams.

### Gaps
- I found no FDM test of the ligament width around lightening holes, of pocketed versus solid gear webs, or of web-hole fatigue in printed gears.
- Slant 3D's design guide and the Bambu wiki were not reached; no search returned them.
- I found no CNC Kitchen test of a printed honeycomb or truss against the same mass of slicer infill.

## 2. Strength: orientation versus load, materials (PLA, PETG, ASA, PA-CF, TPU), annealing, fillets and bosses

### Takeaway
Layer adhesion is the governing weakness. In CNC Kitchen's hooks, standing parts kept 55% of flat strength in PLA, 46% in PETG and 29% in ASA (ASA without an enclosure). Bambu's PAHT-CF datasheet gives a Z/XY tensile ratio of 0.51. Orient so that bending and tension run along the layers, and choose the material by the failure mode. PLA is stiffest and strongest but brittle and softens at about 60 °C. PETG is tougher and usable to about 80 °C. ASA is toughest and handles heat, but has weak layer bonds without a chamber. PA-CF is stiff and heat-resistant. TPU is for compliance only. Annealing helps PETG (around 110 °C), not ASA or ABS, and shrinks parts in X/Y while growing them in Z.

### Cited Findings
- **CNC Kitchen, PLA vs PETG vs ASA** (Prusa MK3S, stock profiles; nozzle at 215, 250 and 260 °C):
  - Flat hook failure load: PLA 73 kg, PETG 55 kg, ASA 57 kg.
  - Standing hook (layer adhesion): PLA 40 kg (55% of flat), PETG 25 kg (46%), ASA 17 kg (29%). ASA rose to 20 kg (+20%) in a 30 °C enclosure.
  - Bending modulus: PLA 3300 MPa, PETG 1900 MPa, ASA 2300 MPa.
  - Notched Izod impact: PLA 5 kJ/m², PETG 8.6 kJ/m², ASA 18 kJ/m².
  - Softening onset: PLA 60 °C, PETG 80 °C, ASA 110 °C. Failure under load at about 65, 85 and 120 °C.
  - Source: [CNC Kitchen: Comparing PLA, PETG & ASA](https://cnckitchen.com/blog/comparing-pla-petg-amp-asa-feat-prusament?format=amp) (primary)
- **Bambu PAHT-CF datasheet v2** (dry state; specimens at 100% infill, 290 °C nozzle, 100 mm/s; density 1.06 g/cm³):
  - Tensile strength: XY 92 ± 7 MPa, Z 47 ± 5 MPa.
  - Young's modulus: XY 3860 MPa, Z 2180 MPa.
  - Elongation at break: XY 8.4%, Z 4.1%.
  - Bending strength: XY 125 MPa, Z 61 MPa.
  - Notched impact (XY): 22.8 kJ/m².
  - Drying: 80 °C for 8–12 h; store below 20% RH. Annealing at 80–130 °C.
  - Source: [Bambu PAHT-CF TDS v2 (U. Waterloo copy)](https://uwaterloo.ca/rapid-prototyping-centre/sites/default/files/uploads/documents/bambu_paht-cf_technical_data_sheet_v2.pdf) (primary). Another sheet version reportedly gives Z = 64 ± 3 MPa. — [Bambu PAHT-CF TDS (Shopify CDN)](https://cdn.shopify.com/s/files/1/0380/5149/files/Bambu_PAHT-CF_Technical_Data_Sheet.pdf) (snippet)
- Bambu PETG HF datasheet: tensile 34 ± 4 MPa in XY and 23 ± 4 MPa in Z (ratio about 0.68). Bambu ASA-CF: Z 30 ± 4 MPa. — [Bambu filament TDS listings](https://www.lesimprimantes3d.fr/dl/Bambus_ASA-CF_Technical_Data_Sheet.pdf) (snippet; the PETG HF sheet was not fetched)
- A Bambu forum thread reports poor layer adhesion for Bambu PA6-CF and PPA-CF relative to their class. One commenter says Siraya PPA-CF bonds about twice as well as PA6-CF. — [Bambu forum: Z strength with PA-CF](https://forum.bambulab.com/t/z-layers-strength-with-pa-cf/221649) (secondary, anecdotal)
- **Annealing, Prusa test.** 560 prisms of 80 × 10 × 4 mm, annealed at 70–170 °C.
  - PLA: strongest at 90 °C and above, with heat resistance "dramatically increased", but severe warping above 70 °C.
  - PETG: improved above 110 °C and degraded at 70–90 °C. The authors pick 110 °C for 30 min. Above 130 °C, PETG was the only material to repeatedly survive the 4 J Charpy limit.
  - ASA and ABS: "outright unsuitable".
  - Dimensions: shrinkage is largest along the longest axis (X), smaller in Y, and Z grows. Compensate by measuring a test batch and scaling the next.
  - Source: [Prusa blog: How to improve your 3D prints with annealing](https://blog.prusa3d.com/how-to-improve-your-3d-prints-with-annealing_31088/) (primary)
- CNC Kitchen's plaster annealing: PETG tensile rose from about 30 to 41 MPa and the layer lines disappeared. PLA became brittle. — [CNC Kitchen: Annealing in plaster](https://www.cnckitchen.com/blog/r85hx5mwi0vxk0gwdb7ko4rfj1g5y2) (primary, via search summary)
- An "I built a thing" test, reported by Hackaday in June 2026, ran 160 samples of PLA, PLA-CF, PETG and PETG-CF. Annealing helped PETG substantially and PLA and PLA-CF little. PETG-CF performed worse than PETG and worse than both PLAs. Carbon fibre reduced annealing shrinkage and Z growth. — [Hackaday 2026-06-22](https://hackaday.com/2026/06/22/investigating-annealing-as-fix-for-poor-cf-adhesion-in-3d-prints/) (secondary report of a video test)
- **Fillets at stress raisers.** Bayer's photoelastic comparison found that a constant-section snap arm with a sharp root "uses 17% more material and exhibits 46% higher strain" than the optimised tapered arm. Hubs asks for a root fillet ≥ 0.5 × base thickness on cantilevers. — [Bayer: Snap-Fit Joints for Plastics](https://fab.cba.mit.edu/classes/S62.12/people/vernelle.noel/Plastic_Snap_fit_design.pdf), [Hubs: snap-fit joints](https://www.hubs.com/knowledge-base/how-design-snap-fit-joints-3d-printing/) (primary)
- Bosses: see the earlier notes (2–2.4 × D for screws; insert walls from the insert tables). Nothing new was found.

### Inferences
- **Per-material Z factor for the strength check** (the ratio of standing to flat strength): PLA 0.55, PETG 0.46 (hook) to 0.68 (Bambu dog-bone), ASA 0.29 open-air or 0.35 enclosed, PA-CF 0.5. Use the hook values, because hooks are bending-dominated like RC parts.
- **Material defaults for RC parts.** Use PETG for parts that take impact: arms, bumpers, knuckles and anything that must flex before breaking. Use PLA for stiff, cool, indoor parts such as gearbox housings and battery trays away from the motor. Use ASA, PA or PA-CF near motors and ESCs, or outdoors in the sun. Use TPU only for tyres, bumpers and dampers. PLA's 3300 MPa modulus (1.7 × PETG) matters for gear-tooth deflection and chassis stiffness.
- **Annealing option.** Offer it for PETG only. The generator should scale by a user-measured shrink factor, with X/Y shrinkage and Z growth taken separately, and warn that clearances shift.

### Gaps
- I found no hook or adhesion test that puts PA-CF or TPU on the same rig as CNC Kitchen's PLA, PETG and ASA.
- No exact annealing shrinkage percentages: the Prusa charts were not readable as text.
- Bambu's own wiki pages on strength were not reached.

## 3. Snap fits, flexures, living hinges, printed springs

### Takeaway
Cantilever clips follow the Bayer strain method. The undercut is y = 0.67·ε·l²/h for a constant section, or 1.09·ε·l²/h if the arm tapers to h/2 at the tip, which allows over 60% more deflection. The force is P = b·h²·E_s·ε/(6·l). For a joint that is opened repeatedly, use about 60% of the one-time strain. Print the arm lying flat, with layers along its length, and give the root a fillet ≥ 0.5 h. For printed hinges, folding tests separate the materials by orders of magnitude: PP over 1 million cycles and TPU over 2 million without damage, against PETG at about 860, nylon about 200 and PLA about 160. So a "living hinge" in PLA or PETG is a few-cycle part. For flexures, Akaki Kuumeri's tested primitive is a wall 0.75 mm thick (2 lines), at least 10 mm wide and at least 40 mm long, printed vertically, with end stops and never left loaded. Printed springs creep: PETG is best but still lost 5–10% in 8 hours under constant load.

### Cited Findings
#### Snap fits (Bayer / Covestro method)
- **Undercut.** The deflection y equals the undercut. For a rectangular arm that tapers linearly to half thickness at the tip ("design 2"), y = 1.09·ε·l²/h. This version "increases the permissible deflection by more than 60% compared to a snap-fitting arm of constant cross section". — [Bayer MaterialScience: Snap-Fit Joints for Plastics – A Design Guide](https://fab.cba.mit.edu/classes/S62.12/people/vernelle.noel/Plastic_Snap_fit_design.pdf) (primary)
- **Deflection force:** P = b·h²·E_s·ε / (6·l), with E_s the secant modulus at the design strain. — same (primary)
- **Mating force:** W = P·(μ + tan α)/(1 − μ·tan α), where α is the lead angle. Separation uses the return angle α′. — same (primary)
- **Worked example.** PC arm, l = 19 mm, b = 9.5 mm, y = 2.4 mm, 30° lead angle, ε = 2% (half the 4% limit). The result is h = 3.28 mm and P = 32.5 N at E_s = 1815 MPa. — same (primary)
- **Permissible strain.**
  - In a single brief snap, partially crystalline plastics may be strained almost to yield, and amorphous ones to about 70% of the yield strain.
  - Glass-filled grades without a yield point: about half the elongation at break.
  - Frequent separation: about 60% of these values.
  - Table values: PC 4%, PC/ABS 2.5–3.5%, 10–20% glass-filled PC 2.0–2.2%.
  - Source: same (primary)
- **Friction coefficients** on steel: PP 0.25–0.30, PA 0.30–0.40, PC 0.45–0.55, ABS 0.50–0.65. For two parts of the same plastic, multiply by up to 1.2–1.5. — same (primary)
- **Hubs, FDM-specific:**
  - Root fillet ≥ 0.5 × base thickness, minimum clip width 5 mm, nominal FDM clearance 0.5 mm.
  - Avoid cantilevers built up in Z, and taper the beam toward the tip.
  - Deflect only during assembly, never in service, and add lugs to take shear.
  - Prefer ABS, PETG and nylon; PLA is less suitable.
  - Source: [Hubs: How to design snap-fit joints](https://www.hubs.com/knowledge-base/how-design-snap-fit-joints-3d-printing/) (primary)
- Hackaday cites PLA elongation at break of about 8% and PETG about 24%, and suggests designing to 10–15% of those values (PLA about 0.8–1.2%, PETG 2.4–3.6%). — [Hackaday: Oh snap](https://hackaday.com/2022/11/11/oh-snap-3d-printing-snapping-parts-without-breakage) (snippet). Fictiv gives PLA 4–8% and ABS 7% as permissible strain. — [Fictiv: snap-fit components](https://www.fictiv.com/articles/how-to-design-snap-fit-components) (snippet). **These conflict by a factor of about 4 for PLA.**

#### Living hinges and folding
- **Balderrama-Armendariz et al. (SFF 2016)** tested printed living hinges folded through 180° at 2.22 Hz.
  - Hinge section: 1.5 mm long × 1 mm wide × 25 mm high, printed in the XYZ orientation with a 0° raster. In PLA, raster angle made no significant difference but orientation did.
  - Specimens were pre-bent 10 times at 80 °C.
  - Mean cycles to failure: PETG 856.6 (s 92.6), PLA 163.2, nylon 198.8, PP 1,071,928, TPU over 2,000,000 with no visible damage.
  - Axial load before deformation: PETG 6.86 kgf, PLA 6.30, PP 4.70, TPU 0.59, nylon 6.56.
  - Maximum axial load: PLA 80.6 kgf, PETG 66.9, nylon 66.6, PP 29.9, TPU 27.3.
  - Source: [Balderrama-Armendariz et al., Folding endurance appraisal (UT Austin SFF 2016)](https://utw10945.utweb.utexas.edu/sites/default/files/2016/188-Balderrama-Armendariz.pdf) (primary)
- A 2019 IJAMT paper by related authors again reports PP at 1 million and TPU at over 2 million cycles, with the others below 1000. — [Springer s00170-019-04196-x](https://link.springer.com/doi/10.1007/s00170-019-04196-x) (snippet)
- **Hubs on FDM living hinges:**
  - Thickness 0.4–0.6 mm, with at least two layers.
  - The example FDM hinge reached 25 cycles. SLS hinges last 30–50 cycles.
  - Build the hinge width up layer by layer.
  - Anneal by flexing the hinge while hot in boiling water.
  - For multi-material, use a TPU hinge in a rigid body.
  - Source: [Hubs: How to design living hinges](https://hubs.com/knowledge-base/how-design-living-hinges-3d-printing) (primary)

#### Flexures
- **Akaki Kuumeri's flexure primitive:**
  - A wall 0.75 mm thick, 40 mm long, with 5 mm displacement at the end, "selected through trial and error".
  - 0.75 mm is "exactly two lines wide" on a 0.4 mm nozzle; walls thicker than three lines suffer from non-isotropy.
  - Width ≥ 10 mm, or the wall twists too easily. Length ≥ 40 mm: shorter does not bend well, longer may bend in several places.
  - "Always printed vertically." If a flexure must lie flat, the lines must run along it.
  - Keep the seam away from the flexure: filleted corners plus seam attractors. Extend flexures from a parallel wall. "You can bridge vertical flexures in thin air."
  - Longevity: use end stops, since printed plastic yields early, and never leave a flexure under tension, since it creeps. Left bent for a day, it "won't return to center".
  - PLA+ was most useful in his "very non-clinical" tests, and PETG made little difference.
  - Source: [Akaki Kuumeri: 3D printed flexures (Core77)](https://s3files.core77.com/images/c77_webinar_series/Akaki-Kuumeri-3D-printed-flexures.pdf) (primary)
- An EPFL Materials & Design paper says research on 3D-printed flexure hinges is "scarce" and that fatigue is crucial because of the local strain. It covers PA6 and aramid composites. — [EPFL infoscience 276486](https://infoscience.epfl.ch/record/276486/files/Manuscript_AM_of_hinges_Rev1.pdf?version=1) (snippet)

#### Printed springs
- Under 8 hours of constant extension, PETG springs did best but still deformed about 5–10%, and PLA did worst. The tester concluded that no filament tested can serve as a spring under constant load. — [Hackaday: 3D printed springs](https://hackaday.com/tag/3d-printed-spring/) (snippet)
- In April 2026 Hackaday covered neotoy's fully printed compliant toggle with a spiral spring, in PETG. The article states that "PLA makes for a very poor spring material", and the video gives no measurements. — [Hackaday 2026-04-27](https://hackaday.com/2026/04/27/the-challenges-of-3d-printing-reliable-springs/), [Printables 1695930 compliant toggle](https://www.printables.com/model/1695930-compliant-toggle) (secondary)
- Support-free spiral spring: at a certain pitch the coil is flat enough to work and steep enough to print without supports. Print several at once to give each layer cooling time. PETG is best and PLA "will not work well". — [Printables 617291](https://www.printables.com/model/617291-printed-spiral-spring-no-supports-needed) (secondary)
- A PETG compression-spring test plate uses zig-zag springs with 4 mm diameter corners, 10–20 mm wide and 4–6 mm high. A commenter found 3 mm-high springs wider than 10 mm useless. — [MakerWorld 834972](https://makerworld.com/en/models/834972-test-plate-for-compression-spring-forces) (secondary)
- Square-section printed coil springs tend to deform into trapezoids during forming. — [IIETA spring study](https://iieta.org/download/file/fid/114449) (snippet)

### Inferences
- **Constant-section arm deflection.** From beam theory (end load: y = P·l³/(3EI), root strain ε = M·c/(EI)), y = (2/3)·ε·l²/h ≈ 0.67·ε·l²/h. This matches Bayer's tapered 1.09 coefficient being "60% more". The derivation is my own; Bayer's Table 1 is an image.
- **Generator snap-clip defaults** (arm printed flat, lines along the arm, taper h → h/2):
  - Design strain: PLA 1.0%, PETG 2.0%, ASA/ABS 2.0%, PA 3%. Multiply by 0.6 for a "reusable" clip. These values are my compromise between Hackaday's conservative 10–15% of elongation and Bayer's yield-based rule; validate them with a test coupon.
  - h = 1.09·ε·l²/y. Clamp h to a line-width multiple and l ≥ 5·h (common practice; not sourced here).
  - Root fillet 0.5 h, width ≥ 5 mm, lead angle 30°, return angle 90° for permanent or 45° for releasable.
  - P from Bayer, using CNC Kitchen's bending moduli (3300, 1900, 2300 MPa) as E_s.
- **Hinge choice per material.**
  - PLA or PETG body: don't generate a thin living hinge for anything opened more than about 100 times. Use a print-in-place pin hinge (earlier notes) or a 2–3-line vertical flexure with an end stop.
  - PP or TPU: 0.4–0.6 mm hinges (2 layers or 1–2 lines) are fine.
  - Multi-material: a TPU web inside a PETG body.
- **Flexure rule set:** thickness = 2 lines (about 0.75–0.86 mm), width ≥ 10 mm, length ≥ 40 mm for ±5 mm travel. Scale the travel linearly with length² / thickness at the same strain, per the beam formula. Print it vertically, add hard stops, and put a seam-hiding corner away from the flexure.
- **Springs.** Treat printed springs as preload-free return springs only: actuated briefly, rested unloaded. Prefer flat or zig-zag leaf springs printed so the leaves are vertical walls, which are support-free with lines along the leaf. A coil spring printed with its axis vertical needs a pitch angle steep enough to self-support, and a section with a 45° underside (a diamond or rotated square) avoids flat overhangs. I found no source testing diamond-section wire; this is inference.

### Gaps
- No controlled cyclic-fatigue test of printed snap clips or flexures in PETG or PLA versus strain.
- No measured permissible strain for PLA or PETG from a filament maker. Hackaday's and Fictiv's figures conflict.
- No test of diamond- or rhombic-section printed coil springs, or of printed wave springs.
- CNC Kitchen spring or hinge tests were not found.

## 4. Support-free tricks beyond the basics: splitting and joining, keyholes, arches, vertical bridging

### Takeaway
The earlier notes already cover teardrops, sacrificial layers, the two-layer hanging-hole bridge, 45° chamfered undersides and elephant-foot chamfers. New here: dovetail and split-joint clearances from Formlabs and RapidMade, flexures bridged in mid-air, and the orientation rules that let clips and flexures print without supports. Sources give no standard dovetail angle; test coupons printed in both orientations are the community method.

### Cited Findings
- FDM interlocking joints need more clearance than SLA or SLS joints. For SLA/SLS, Formlabs gives 0.4 mm for larger features and 0.2 mm under 20 mm². — [Formlabs: interlocking joints](https://formlabs.com/blog/how-to-3d-print-interlocking-joints/) (secondary)
- RapidMade (MJF) classes dovetails as "geometrically locked". Parts printed already assembled need about 0.7 mm clearance, or about 0.3 mm with thin walls. Split the clearance c by offsetting the male feature inward by c/2 and the female outward by c/2. — [RapidMade: interlocking joints](https://rapidmade.com/advanced-interlocking-joints-for-additive-manufacturing/) (secondary)
- Dovetail tolerance coupons should be printed both vertically and horizontally, because the fit changes with orientation. Bambu Studio's 0.10 mm dovetail cut does not behave like 0.10 mm in CAD. — [MakerWorld 132619 Dovetail tolerance test](https://makerworld.com/en/models/132619) (secondary)
- Thermal warping can lock up an otherwise well-sized dovetail. — [GrabCAD: fits, offsets and 3D printing](https://blog.grabcad.com/blog/2015/11/21/fits-offsets-and-3d-printing/) (secondary)
- Vertical flexures can be bridged "in thin air", and extending a flexure from a parallel wall helps it print. — [Akaki Kuumeri](https://s3files.core77.com/images/c77_webinar_series/Akaki-Kuumeri-3D-printed-flexures.pdf) (primary)
- Prusa: splitting lets each part be oriented for fewer supports; model "some pegs for alignment and strength". Chamfers on slotting edges ease assembly. Prusa gives no dimensions. — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135) (primary)

### Inferences
- **Split-joint generator.**
  - Cut along a plane parallel to the bed where possible, so both halves print flat.
  - Align with 2 cylindrical pins: printed pegs ≥ 4 mm diameter, with 0.1–0.15 mm per side of clearance from the earlier notes, a 0.5 mm × 45° lead chamfer, and the socket 0.5 mm deeper than the peg.
  - Alternatively use a dovetail: a 60°–75° flank (inference: steep enough to lock, and its overhang ≤ 30° from vertical when the dovetail axis is vertical), 0.15–0.2 mm per side when sliding, chamfered entries.
  - Clamp with screws into inserts (earlier notes).
- **Keyhole and arched ceilings.** Treat any downward-facing pocket roof as one of three cases: a bridge ≤ 5–10 mm (earlier notes), a 45° gable roof, or a pointed arch (an inverted teardrop). Pointed arches are the teardrop rule extended to any width. The earlier notes cover the limits.
- **Orientation rule for compliant features.** Snap arms and leaf springs lie in XY with lines along the arm. Flexures are vertical walls bending about Z. These two orientations need no support by construction.

### Gaps
- No measured dovetail angle or clearance study for FDM PLA/PETG; all numbers above are SLA, SLS or MJF guidance or my inference.

## 5. Looks: edge breaks, text, textures, seams, colour

### Takeaway
Consistent edge breaks follow the overhang rule: a 45° chamfer on bed-facing and downward edges, and fillets on top and vertical edges. Text needs a stroke ≥ 1–2 line widths and a height of about 4–6 mm at 0.4 mm nozzle. Debossed text is deeper (about 4 layers) than embossed text (about 3 layers). These text numbers are only secondary, and they agree with each other. Slicer fuzzy skin hides layer lines but costs accuracy and, in displacement mode, strength. Put seams on concave corners away from flexures, or use random seams for strength.

### Cited Findings
- Prusa: fillets facing the bed create a steep overhang; "use a chamfer when a perfect finish is the priority". Chamfers on slotting edges reduce assembly effort. — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135) (primary)
- **Text stroke.** The narrowest stroke should be at least the nozzle width; strokes under about 0.5 mm on a 0.4 mm nozzle are "asking for trouble". Another source asks for at least twice the nozzle diameter, and another for about 0.5 mm. — [Sovol: text and logos](https://www.sovol3d.com/blogs/news/3d-printing-text-and-logos-how-to-emboss-engrave-and-print-clean-details), [Xometry: 3D printed text](https://www.xometry.com/resources/3d-printing/ultimate-guide-to-3d-printed-text/) (secondary)
- **Text height and depth.** About 4.5 mm for bold and 6 mm for regular text at 0.4 mm, with an absolute floor of about 2.4 mm. Depth is layer height × 3 for raised text and × 4 for engraved, so 0.6 and 0.8 mm at 0.2 mm layers. — [3dprintcalcs text emboss calculator](https://3dprintcalcs.pages.dev/design/text-emboss-calculator/) (secondary). A Prusa forum user found 4 mm the smallest size that worked for embossed text. — [Prusa forum: writing small text](https://forum.prusa3d.com/forum/prusaslicer/writing-small-text?language=de) (secondary). HLH Rapid gives a minimum emboss of 0.3 mm for FDM. — [HLH Rapid: text guide](https://hlhrapid.com/knowledge/3d-printing-design-guide-adding-text-lettering-and-symbols/) (snippet). Use sans-serif fonts with even strokes. — same sources
- **OrcaSlicer fuzzy skin.**
  - Modes: none, external, hole, all, allwalls, painted. Generators: displacement, extrusion, combined. Noise: classic, perlin, billow, ridged-multi, voronoi, ripple.
  - Keep thickness "below or near your outer wall line width". In extrusion or combined mode, a line can't be thinner than about 23% of the layer height.
  - Displacement mode "reduces the strength of the whole shell" and opens pores. Combined mode keeps walls "strong and tight".
  - Fuzzy skin affects dimensional accuracy, and applying it to the first layer can hurt bed adhesion.
  - Hole mode texturises only holes; painted mode targets grip areas.
  - Source: [OrcaSlicer wiki: fuzzy skin](https://www.orcaslicer.com/wiki/print_settings/others/others_settings_fuzzy_skin) (primary)
- Community starting value for fuzzy skin: 0.1 mm thickness for a subtle effect. — [33d.ch fuzzy skin](https://33d.ch/en/blog/how-to-get-this-fuzzy-skin-3d-print) (secondary)
- OrcaSlicer seam positions are nearest, aligned, aligned_back, back and random. Aligned or back usually look best; random spreads the weak point across layers for strength. — [OrcaSlicer wiki: seam](https://www.orcaslicer.com/wiki/print_settings/quality/quality_settings_seam.html) (snippet)
- Filleted corners plus seam attractors keep the seam off a flexure. — [Akaki Kuumeri](https://s3files.core77.com/images/c77_webinar_series/Akaki-Kuumeri-3D-printed-flexures.pdf) (primary)

### Inferences
- **Edge-break rule for the generator.**
  - Bed-contact and downward-facing outer edges get a 45° chamfer of 0.6 mm. This is 3 × the elephant-foot compensation, per the earlier notes, and it reads as deliberate.
  - Vertical outer edges get a fillet of r = 1–2 mm, or 0.5 × wall.
  - Top edges get a fillet of r = 0.6–1 mm.
  - Every visible edge then has one of two treatments, a single chamfer size and a single fillet size per part. That consistency carries most of the "designed" look.
- **Text and logo rule.** Put text on top faces or vertical faces, never on the underside. Minimum cap height 5 mm (4 mm bold). Stroke ≥ 2 line widths (0.9 mm), or ≥ 1 line width on a top face. Emboss 0.6 mm (3 layers); deboss 0.8 mm (4 layers) on vertical faces or 0.4–0.6 mm on top faces. On a vertical face, a debossed text ceiling is a small bridge, which is acceptable at character widths of 2–4 mm. For a multi-material option, recess 2–3 layers and fill with a second colour (a common practice; not sourced here).
- **Textures.** Don't bake texture into geometry. Emit a hint: "fuzzy skin: external, combined, thickness ≤ 0.3 mm" for grips and covers, and never on mating faces, bearing seats or gear teeth.
- **Seams.** Give each part a sharp concave vertical corner, or a vertical "seam groove", at the back so aligned seams land there. Keep seams off flexures, snap arms and gear-tooth flanks. Gears printed flat have no natural corner, so recommend a random seam or a seam at the hub keyway.

### Gaps
- No primary source (Prusa, Bambu, Slant 3D) with tested minimum text sizes; all text numbers are secondary.
- Bambu wiki fuzzy-skin defaults were not fetched.
- No data on fuzzy skin's strength loss in numbers.

## 6. Estimating filament mass, length and print time from geometry (for a part report)

### Takeaway
A shell-plus-infill model computed from mesh volume and surface area gets within the right range. Extruded volume ≈ shell + infill × (V − shell). Mass = extruded volume × density, and length = volume ÷ (π·0.875²) for 1.75 mm filament. Print time ≈ extruded volume ÷ effective volumetric flow, where flow = line width × layer height × speed, capped by the hotend maximum. A first-order surface factor beats the "15% shell" heuristics because it scales with part thinness. All sources say to calibrate against one slicer run.

### Cited Findings
- An open-source estimator subtracts the shell volume from the mesh volume, scales the interior by the infill fraction, and converts to length through the filament cross-section π(d/2)² and to mass through density. — [DEV: 3D print estimator](https://dev.to/ksolomon/weekend-rec-builds-3d-print-estimator-3pk9) (secondary)
- A calculator uses mass = solid mass × (shell fraction + (1 − shell fraction) × infill %), with a default shell fraction of about 15%. Another uses 15–40% and says it needs tuning per model. — [3dprintcalcs filament weight](https://3dprintcalcs.pages.dev/filament/filament-weight-calculator), [Superhive filament estimator docs](https://superhivemarket.com/products/filament-estimator/docs) (secondary)
- Browser STL tools estimate filament from volume and surface area with walls, top and bottom layers and infill. They do not simulate supports, brim, ironing or seams. — [FixMySTL](https://fixmystl.github.io/FixMySTL), [Superhive docs](https://superhivemarket.com/products/filament-estimator/docs) (secondary)
- Flow (mm³/s) = nozzle diameter × layer height × speed; for example 0.4 × 0.2 × 100 = 8 mm³/s. Max speed = max volumetric flow ÷ (layer height × line width). — [Polymaker wiki: printing speeds](https://wiki.polymaker.com/the-basics/3d-slicers/printing-speeds), [Polymaker: max volumetric speed](https://wiki.polymaker.com/the-basics/fun-3d-printing-facts/max-volumetric-speed-limits-your-print-speed) (secondary, vendor)
- Total time = total volume ÷ volumetric build rate, T = V_T/Q, in a scaling paper. — [arXiv 2307.14497](https://arxiv.org/pdf/2307.14497) (primary)
- Density example: Bambu PAHT-CF 1.06 g/cm³. — [Bambu PAHT-CF TDS](https://uwaterloo.ca/rapid-prototyping-centre/sites/default/files/uploads/documents/bambu_paht-cf_technical_data_sheet_v2.pdf) (primary)

### Inferences
- **Generator part-report model.** Inputs from the B-rep: volume V and surface area A, split into A_side (faces with |n_z| < 0.7) and A_flat (faces facing up or down).
  - shell ≈ A_side·(n_walls·w_eff) + A_flat·(n_tb·h), where w_eff ≈ the perimeter spacing (about 0.42 mm) and n_tb·h is the top/bottom thickness (e.g. 5 × 0.2 = 1.0 mm).
  - Halve A because each face's shell lies inside the solid only once.
  - Clamp shell ≤ V, since thin parts are all shell.
  - extruded = shell + f_infill·(V − shell).
  - mass = extruded × ρ, length_m = extruded / (π·0.875²) / 1000.
  - time ≈ extruded / Q_eff + layers × t_layer_overhead, with Q_eff about 40–60% of the hotend's maximum flow to cover acceleration, travel and slower perimeters. That factor is an inference; calibrate it.
  - Report "solid equivalent" alongside, so lean, standard and strong presets can be compared.
- **Densities to ship.** Use per-material values from the filament datasheet, and let the user override them. Only PAHT-CF (1.06) was verified here.

### Gaps
- No published validation of shell-and-infill estimators against slicers (error %).
- Densities for PLA, PETG, ASA and TPU were not verified on a datasheet in this round.
- No source gives a time-overhead model for acceleration or minimum layer time.

## 7. Which rules a generator can apply automatically, and how "lean / standard / strong" should change geometry

### Takeaway
Nearly every rule above is geometric and local, so a generator can apply it. Snap thickness to line-width multiples, set ligaments to 2·n·w, size gear rims to at least 2.5 m, size clip h from the Bayer formula, chamfer downward edges at 45° and fillet the rest, keep flexures at 2 lines × ≥ 10 mm × ≥ 40 mm, and orient compliant features by the XY or Z rule. A three-level option should mainly change wall count and the solid fraction of webs. Infill should change little: the tests show perimeters buy more strength per gram than infill.

### Cited Findings
- At equal weight, 5 perimeters with 10% infill were about 22% stronger than 2 perimeters with 42% infill. — CNC Kitchen via 3ders (earlier notes, [structure_printing.md §2](../Printable%20RC%20vehicle%20mechanics/structure_printing.md))
- Graded density near the walls raises stiffness per weight by about 19–30% when the load case is known, and does not help when it is unknown. — [CNC Kitchen: Gradient infill](https://www.cnckitchen.com/blog/gradient-infill-for-3d-prints) (primary)
- Voron uses 4 perimeters and 40% infill as its standard, and 5 perimeters, 8 top/bottom layers and 50% infill for highly loaded parts. — [HackMD Voron notes](https://hackmd.io/P_XMpxHGRCe9__FdwCZJsg?view=1) (secondary)
- Tapering a clip to h/2 gives over 60% more deflection, and a sharp-root constant arm uses 17% more material with 46% more strain. — [Bayer snap-fit guide](https://fab.cba.mit.edu/classes/S62.12/people/vernelle.noel/Plastic_Snap_fit_design.pdf) (primary)

### Inferences
Proposed presets, all inference, built from the findings above (w = line width, about 0.45; n = wall count):

| Rule | lean | standard | strong |
|---|---|---|---|
| Slicer hint: walls / top-bottom / infill | 2 / 4 / 10–15% gyroid | 3–4 / 5 / 20–25% gyroid | 5–6 / 6–8 / 40% gyroid or grid |
| Web and rib thickness | 2 lines (≈0.9) | 3 lines (≈1.3) | 4 lines (≈1.7) |
| Ligament around lightening holes | 2·2·w ≈ 1.7 mm | 2·3·w ≈ 2.6 mm | no lightening holes in load paths |
| Gear rim below root | 2.5 m | 3 m | 3.5 m, solid web |
| Gear and pulley web | 3–6 holes, web = 3 lines | 3 holes, web = 4 lines | solid web |
| Arms and links | truss or I-section, 2-line webs | I-section, 3-line webs | solid section, 6 walls |
| Inside fillets | r = 0.5 × thinner member | same | r = 0.75 × thinner member |
| Snap design strain (PETG) | 2.0% | 1.6% | 1.2% (≈60% reusable factor) |
| Bottom chamfer / top fillet | 0.4 / 0.6 mm | 0.6 / 1.0 mm | 0.6 / 1.0 mm |

- **Mass-aware option.** Compute the section-6 estimate per preset and show "g saved versus standard" in the part report.
- **Automatic checks (print-check)**:
  - Flag webs and ribs not within ±0.05 mm of a k-line thickness, and any wall between 1 and 2 lines.
  - Flag clips whose computed strain exceeds the material limit, and living hinges in PLA or PETG.
  - Flag flexures shorter than 40 mm or narrower than 10 mm.
  - Flag text strokes under w and text heights under 4 mm.
  - Flag downward fillets (convert them to chamfers).
- **Tests that prove a spring, clip or flexure** (a coupon the plugin could emit):
  1. Print the coupon in the generator's orientation with no supports. Pass if the slicer reports zero support volume.
  2. Run a static deflection to the design undercut. Pass if it shows no whitening or crack.
  3. Cycle 100× for a snap (reusable) or 1000× for a flexure at full travel. The pass criterion is return to within 5% of the start position. This copies the folding-endurance and creep-percentage methods above, and the thresholds are mine.
  4. Hold 8 h deflected, then measure the set after 1 h of rest. PETG springs lost 5–10% in the Hackaday-reported test.

### Gaps
- No public source defines lean, standard and strong geometry presets for printed parts; the table is synthesis.
- No fatigue S-N data for printed PETG or PLA beams usable for cycle-life prediction.
