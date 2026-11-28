# Fastener holes for FDM parts: heat-set inserts, screw holes, nut traps, support-free holes and printed threads (design-data reference)

Conventions. All dimensions are in mm. Target printer: Bambu Lab P2S, 0.4 mm nozzle, 0.42 mm line width, 0.20 mm layers, PLA/PETG/ASA/TPU. "CAD" means the modelled size and "printed" the size as measured. "Diametral" applies to a diameter and "per side" to a radius. Source tags:
- **(primary):** a standard's own table or a manufacturer document.
- **(vendor):** a seller's page.
- **(secondary):** blogs and forums.
- **(snippet, unverified):** the number appeared only in a search-result summary, never on a fetched page.
- **(via sibling note):** the parallel researcher fetched it for `research_notes/Printable RC vehicle mechanics/structure_printing.md` (sections 3 and 8); I did not fetch it again.

This note extends that sibling note and does not repeat ISO 273 clearances, the ISO 4762 counterbore fits or ISO 7380, which SolidCraft's `solid.hole` already covers. Research date 2026-11-28.

## 1. Heat-set inserts: types, dimensions, hole diameter and depth, walls, chamfers, tapers, temperatures, strength, alternatives

### Takeaway
The de-facto 3D-printing insert is the straight, knurled brass CNC Kitchen/Ruthex type (M3 × 5.7: OD 4.6, nominal hole 4.0, minimum wall 1.6).
- **Hole:** CNC Kitchen's own test says to model printed holes about 0.2 mm larger than the datasheet hole (M3: 4.2 mm CAD). That keeps about 90% of peak pull-out, which averaged about 1400 N.
- **Depth:** blind holes about 1 mm deeper than the insert.
- **Shape:** straight holes, no chamfer needed.
- **Iron:** 10–20 °C above the print temperature (PLA about 225, PETG 245, ABS 265 °C). Melt in 90% of the way, then press flush.

Data on tapered (McMaster) inserts, imperial inserts and screw-in or press-in inserts could not be verified.

### Cited Findings

#### Straight knurled inserts (CNC Kitchen, Ruthex and clones): dimensions
- 3DJake's listing of the CNC Kitchen standard set. L = length, D1 = outer (knurl) diameter, D2 = centre tip diameter, D3 = hole diameter, W = minimum wall:

  | Thread | L | D1 | D2 | D3 (hole) | W min |
  |---|---|---|---|---|---|
  | M3 | 5.7 | 4.6 | 3.9 | 4.0 | 1.6 |
  | M4 | 8.1 | 6.3 | 5.5 | 5.6 | 2.1 |
  | M5 | 9.5 | 7.1 | 6.3 | 6.4 | 2.6 |

  The page gives no hole depth. It says to install at "10-20°C higher than the printing temperature" and that "only 90%" of the insert should be melted in with the iron. — [3DJake: CNC Kitchen threaded inserts set standard](https://www.3djake.uk/cnc-kitchen/threaded-inserts-set-standard) (vendor, fetched)
- Further CNC Kitchen rows, in the same columns (L / D1 / D2 / D3 / W). When I fetched that page it showed only the M3, M4 and M5 rows, so these are not re-verified:
  - M2: 3.0 / 3.6 / 3.1 / 3.2 / 1.3
  - M2.5: 4.0 / 4.6 / 3.9 / 4.0 / 1.6
  - M3 short: 3.0 / 4.6 / 3.9 / 4.0 / 1.6
  - M3 "Voron" (M3×5×4): 4.0 / 5.0 / 4.25 / 4.4 / 1.3
  - M4 short: 4.0 / 6.3 / 5.5 / 5.6 / 2.1
  - M5 short: 5.8 / 7.1 / 6.3 / 6.4 / 2.6
  - M6: 12.7 / 8.7 / 7.9 / 8.0 / 3.3

  The XXL set listing gives 5.7 mm holes for M4 and M5, which conflicts with this table. — [3DJake CNC Kitchen set](https://www.3djake.uk/cnc-kitchen/threaded-inserts-set-standard), [3DJake XXL](https://www.3djake.com/cnc-kitchen/thread-insert-set-xxl) (via sibling note)
- Prusa sells the CNC Kitchen line in these lengths: standard M3×5.7, M4×8.1 and M5×9.5; short M3×3, M4×4 and M5×5.8; an "M3 x 5 x 4 (Voron)" insert; and M8 and 1/4"-20. — [Prusa: threaded inserts M4 standard](https://www.prusa3d.com/en/product/threaded-inserts-m4-standard-50-pcs), [Prusa XXL set](https://www.prusa3d.com/product/heat-set-inserts-set-xxl-760-pcs/) (snippet, unverified)
- Ruthex RX-M3×5.7: D1 4.6, D2 3.9, D3 4.0, L 5.7, W 1.6, the same as the CNC Kitchen M3. — [3DJake: ruthex M3](https://www.3djake.com/ruthex/threaded-insert-m3-100-pieces?sai=15206) (snippet, unverified)
- Secondary reproductions of Ruthex data give a 4.4 mm hole for the M3×5×4 and a depth of at least L + 1 mm. — [Printables Ruthex tools](https://www.printables.com/model/707184-ruthex-practice-and-measurement-tools), [Helsinki Hacklab wiki](https://wiki.helsinki.hacklab.fi/3D-thread-inserts) (secondary, via sibling note)
- RS PRO M3 brass insert: 4.6 mm diameter, 5.7 mm depth, 4 mm fixing hole, 1.6 mm minimum material. These match the Ruthex/CNC Kitchen figures. — [RS PRO 2040616](https://uk.rs-online.com/web/p/threaded-inserts/2040616) (snippet, unverified)
- Generic M3 × 4 mm insert (DigiKey tutorial): smooth tip 3.75, knurl 4.2.
  - Hole rule: "slightly larger than the smooth tip diameter but smaller than the knurled section". Recommended 3.85 (tip + 0.1); the tutorial's Hole tool uses 3.9.
  - Depth: "at least 1 mm longer than the insert to accommodate melted plastic". The example is 5.2 = L + 1.2.
  - Wall: "minimum of 1.6 mm around the hole"; the tutorial uses 2 mm.
  - Iron: about 260 °C.

  — [DigiKey: Intro to FreeCAD part 4, heat-set inserts](https://www.digikey.com/es/maker/tutorials/2025/intro-to-freecad-part-4-how-to-use-heat-set-inserts) (fetched)
- Accu: "most M3 brass heat-set inserts require a 4.0 mm pilot hole in PLA, PETG, or ABS". — [Accu hole-size charts](https://accu-components.com/p/488-threaded-insert-hole-size-charts-for-3d-printing-pla-petg-resin) (snippet; the site refused the fetch with 403; unverified)

#### McMaster and tapered inserts
- McMaster 97171A310 (brass heat-set insert for plastic, M3, 5.7 mm installed length): maximum hole 4 mm, minimum material thickness 6.5 mm. — [McMaster 97171A310](https://www.mcmaster.com/product/97171A310/) (snippet, unverified)
- McMaster tapered M3 insert 94180A331. A university drawing gives a maximum hole of 0.199 in (5.05 mm) and a minimum material thickness of 4.57 mm. It also shows unlabelled values of 5.56, 3.80 and 5.16 mm. The PDF returned 404 when fetched. — [UW M3 Inserts Drawing](https://medesignlab.me.wisc.edu/wp-content/uploads/sites/2200/2024/08/M3-Inserts-Drawing.pdf) (snippet, unverified)
- McMaster's tapered-insert text says to drill a straight hole and then taper its top half, and that tapered inserts align in the hole more easily than straight ones. — [McMaster heat-set inserts](https://www.mcmaster.com/heat-set-inserts) (snippet from an M3.5 listing, unverified)

#### Hole diameter: CNC Kitchen's test and other rules
- CNC Kitchen tested about 50 M3 inserts in holes of 3.6–4.6 mm, three per diameter, both as printed and drilled to nominal. — [CNC Kitchen: Are our heat-set insert datasheets wrong?](https://www.cnckitchen.com/blog/are-our-heat-set-insert-datasheets-wrong) (fetched)
  - Printer and shrink: on a Prusa CORE One L with Polymaker PolySonic PLA, printed holes came out about 0.25 mm smaller than in CAD.
  - Pull-out: about 1400 N (about 150 kg) at small diameters, then a slow decline and a sharp drop. A 4.2 mm CAD hole kept about 90% of maximum. In drilled holes "the major drop in strength happens between 4.1 and 4.2 millimeters".
  - Quotes: "I have to increase the hole size in CAD to 4.2 mm to achieve similar ease of installation"; "for smaller inserts, I simply add about 0.2 to 0.3 mm to my diameters"; "size the hole so the insert can just be pre-seated with a bit of resistance".
  - The packaging value (4.0 mm, drilled) stays. The iron was at 240 °C. The insert's knurled section is itself tapered. The article does not discuss hole depth.
- University of Wisconsin design lab: hole = "the outer diameter of insert minus 0.3mm", i.e. an interference of about 0.2–0.4 mm on the OD. More interference holds better but leaves a build-up of plastic. It also advises at least 25% infill and 4 wall loops rather than 2. — [UW ME Design Lab: Heat Set Inserts](https://medesignlab.me.wisc.edu/?p=162) (fetched)
- Creative3DP gives printed M3 holes of 4.24 mm in PLA, 4.26 in PETG and 4.29 in ABS/ASA, a depth of L + 0.5 and a 1.5 mm wall. — [Creative3DP chart](https://tools.creative3dp.com/blog/heat-set-insert-hole-size-chart/) (secondary, via sibling note)

#### Depth, through holes, chamfers, orientation (CNC Kitchen installation guide)
Source for this subsection: [CNC Kitchen: Tips & Tricks for Heat-Set Inserts](https://www.cnckitchen.com/blog/tipps-amp-tricks-fr-gewindeeinstze-im-3d-druck-3awey) (fetched).
- Blind holes: "A blind hole should be slightly deeper than the length of the insert (approx. 1 mm)". Through holes need be no longer than the insert.
- Normally no chamfer is needed at the hole edge, and holes should be straight, not tapered.
- The bore should be just large enough for the iron tip to enter easily, with no burr left under the insert.
- Printed holes usually come out smaller than CAD, so test each orientation. Horizontal holes in vertical walls may print slightly smaller at the top. CNC Kitchen's calibration parts cover M1.6–M10.
- If a bolt binds at the end of the insert, the hole was too small.
- The UW page adds that the hole must also be deep enough for the screw not to bottom out. — [UW](https://medesignlab.me.wisc.edu/?p=162)
- A conflicting guide asks for a lead-in chamfer "usually 30 degrees from vertical" and at least 1/8 in (3.2 mm) of printed material around the insert, measured from its major diameter. — [Google Doc design guide (author not identified)](https://docs.google.com/document/d/1xTukkCH8FmgUPUiTcCuqqtLpBGG9q0Wo5Wm4dwvEyoc/export?format=pdf) (snippet, unverified)

#### Installation temperature and method
- CNC Kitchen sets the iron 10–20 °C above the printing temperature: "For PLA this is around 225 °C, for PETG 245 °C, and for ABS 265 °C." — [CNC Kitchen tips](https://www.cnckitchen.com/blog/tipps-amp-tricks-fr-gewindeeinstze-im-3d-druck-3awey)
  - M5 and 1/4"-20 inserts need a thick tip and slightly more heat. Non-adjustable irons run hot and can decompose the plastic.
  - Melt to "about 90% of the depth", press flush with a flat tool and hold "for a few seconds", because inserts creep back out.
  - Inserts can be shortened by cutting between knurls, which costs strength. Resin prints need glued inserts.
- Other temperature guidance:
  - UW: about 20 °C above the print temperature (PLA printed at 200–220 °C → iron at 240–260 °C). Press, then cool 15–30 s. — [UW](https://medesignlab.me.wisc.edu/?p=162)
  - DigiKey: about 260 °C. — [DigiKey](https://www.digikey.com/es/maker/tutorials/2025/intro-to-freecad-part-4-how-to-use-heat-set-inserts)
  - Prusa: print temperature + 10 °C. — [Prusa standard set](https://www.prusa3d.com/product/heat-set-inserts-set-standard-200-pcs/) (snippet, unverified)
- A Newegg-listed kit gives lower ranges (PLA 180–220, PETG 210–230, ABS 230–250, nylon/PC 280–350 °C). These conflict with the sources above. — [Newegg kit](https://www.newegg.com/p/0J6-04NJ-00554) (snippet, unverified, low quality)
- TPU: the flexible plastic does not hold an insert securely. — [Wevolver](https://www.wevolver.com/article/how-to-use-heat-set-inserts-to-securely-fasten-3d-printed-parts) (snippet, unverified). No source gave an ASA temperature.

#### Strength data (pull-out and torque)
- CNC Kitchen, Prusament PLA, 100% infill, 0.15 mm layers. — [CNC Kitchen: cheap vs expensive inserts](https://www.cnckitchen.com/blog/threaded-inserts-for-3d-prints-cheap-vs-expensive) (via sibling note)
  - Pull-out: Ruthex insert in a 4.0 mm hole 181 kg; eBay insert in a 4.1 mm hole 157 kg; an injection-moulding insert in a 4.5 mm hole 39 kg.
  - Torque: all reached 3–4 Nm, and the bolt heads sheared first.
  - An M3 screw driven straight into a 2.7 mm hole failed at about 1 Nm ("the plastic failed"). A direct screw in a "slightly undersized" hole reached 142 kg pull-out.
- CNC Kitchen's M5 comparison (50 parts; holes printed horizontal and vertical) covered printed threads, tapped threads, brass inserts and nut traps. — [Hackaday: threaded 3D printed part comparison](https://hackaday.com/2019/03/26/threaded-3d-printed-part-comparison) (fetched; video https://www.youtube.com/watch?v=iR6OBlSzp7I)
  - None of the methods reached the bolts' recommended torque, though they got fairly close.
  - Threads usually did not fail; the surrounding plastic cracked or delaminated instead.
  - Printed threads were somewhat worse but "surprisingly" usable. Orientation mattered.
  - The tester favours brass inserts.
- The cheapest inserts pulled out more easily than an M3 screw driven into an undersized printed hole. Undersized holes suit "bolt-and-forget" joints; inserts suit repeated assembly. — [Hackaday: money's worth from inserts](https://hackaday.com/2019/12/12/are-you-getting-your-moneys-worth-from-threaded-inserts/) (snippet, unverified)

### Inferences
- **Insert table for code.** Derived from the CNC Kitchen rows above.
  - CAD hole = D3 + `hole_comp`, with `hole_comp` defaulting to 0.2 (CNC Kitchen's M3 result: 4.2 CAD on a printer that shrinks holes by 0.25).
  - Blind depth = L + 1.0. A through hole is exactly L.
  - Boss OD = D1 + 2W. This is conservative, because it is unclear whether W is measured from D1 or D3.

  | Insert | L | D1 | D3 | CAD hole | Blind depth | W | Boss OD |
  |---|---|---|---|---|---|---|---|
  | M2 × 3 | 3.0 | 3.6 | 3.2 | 3.4 | 4.0 | 1.3 | 6.2 |
  | M2.5 × 4 | 4.0 | 4.6 | 4.0 | 4.2 | 5.0 | 1.6 | 7.8 |
  | M3 × 5.7 | 5.7 | 4.6 | 4.0 | 4.2 | 6.7 | 1.6 | 7.8 |
  | M3 × 3 (short) | 3.0 | 4.6 | 4.0 | 4.2 | 4.0 | 1.6 | 7.8 |
  | M3 × 5 × 4 (Voron) | 4.0 | 5.0 | 4.4 | 4.6 | 5.0 | 1.3 | 7.6 |
  | M4 × 8.1 | 8.1 | 6.3 | 5.6 | 5.8 | 9.1 | 2.1 | 10.5 |
  | M4 × 4 (short) | 4.0 | 6.3 | 5.6 | 5.8 | 5.0 | 2.1 | 10.5 |
  | M5 × 9.5 | 9.5 | 7.1 | 6.4 | 6.6 | 10.5 | 2.6 | 12.3 |
  | M5 × 5.8 (short) | 5.8 | 7.1 | 6.4 | 6.6 | 6.8 | 2.6 | 12.3 |
  | M6 × 12.7 | 12.7 | 8.7 | 8.0 | 8.2 | 13.7 | 3.3 | 15.3 |

  Also make sure the blind depth is at least insert depth + screw protrusion + 0.5, so the screw never bottoms out (UW rule).
- **Fallback for an unknown insert:** hole = D1 − 0.3 to D1 − 0.4 (UW), or smooth-tip diameter + 0.1 (DigiKey). Treat it as a user-overridable `insert` record {L, D1, D2, D3, W}.
- **Orientation:** prefer the insert axis vertical, opening on the top face. A horizontal insert hole needs a teardrop (section 4) and prints small at the top (CNC Kitchen). The hot insert reforms that region, but grip there is weaker.
- **Hole opening on the bed face.** Two adjustments:
  - Add a 0.3 × 45° entry chamfer, because the elephant-foot flare otherwise closes the entry. CNC Kitchen's "no chamfer" advice assumes a clean edge.
  - Give the blind end a 90° conical tip, i.e. `solid.hole`'s drill-tip angle at 90°, not 118°. The tip is then a 45° overhang rather than a flat bridge.
- **Iron-temperature hint per material:** PLA 225–240 °C, PETG 245 °C, ABS 265 °C, ASA about 260–265 °C (inferred from ABS; no source). For TPU, do not use inserts; use a through-bolt with a nut, or a rigid printed carrier.
- **Torque hint:** insert joints can be specified at 3–4 Nm for M3 in PLA, where the bolt is the weak link. Direct-screwed M3 in PLA should stay at about 1 Nm or less.

### Gaps
- No official Ruthex datasheet could be fetched; Ruthex numbers are search snippets only.
- McMaster tapered inserts: taper angle, top and bottom hole diameters and depths are unverified. McMaster pages are script-rendered and the UW drawing returned 404.
- No data was found for #4-40, #6-32 or 1/4"-20 inserts (hole and wall). UW has drawings for 6-32, 10-32 and 1/4"-20, but they are not on the page.
- No pull-out data was found for M2, M2.5, M4 or M5 inserts, or for PETG, ASA or PA. The only data is CNC Kitchen's M3 work in PLA and the qualitative M5 comparison.
- No 3D-print data was found for screw-in (self-tapping) or press-in inserts, apart from the injection-moulding insert's 39 kg.
- No source gives an ASA installation temperature, or derives the extra depth from the volume of displaced plastic.

## 2. Screw holes: print undersize and compensation, pan-head counterbores, countersinks (ISO 7046 90°, imperial 82°), self-tapping and thread-forming screws

### Takeaway
- **Hole size:** vertical printed holes come out about 0.1–0.3 mm undersize (CNC Kitchen measured 0.25 mm). One diametral `hole_comp` (default 0.2) or a nophead polyhole corrects this; never apply both.
- **Pan heads (ISO 7045:2011, M2–M5):** dk 4.0 / 5.0 / 5.6 / 8.0 / 9.5 and k 1.6 / 2.1 / 2.4 / 3.1 / 3.7. Old DIN 7985 heads are wider at M3 (6.0) and taller, so size pockets to the larger of the two.
- **Countersunk heads (ISO 7046-1:2011, M2–M5):** theoretical dk 4.4 / 5.5 / 6.3 / 9.4 / 10.4 and k 1.2 / 1.5 / 1.65 / 2.7 / 2.7. A 90° countersink facing the bed sits exactly at the 45° overhang limit; an 82° imperial one is at 41°.
- **Thread-forming plastic screws (EJOT PT):** pilot 0.70–0.80 d by material, boss 1.8–2.0 d, engagement 1.7–2.0 d.
- **Metric machine screws driven straight into a print:** the pilot sits near the pitch diameter (M3 2.7 CAD), and M3 in PLA fails at about 1 Nm.

### Cited Findings

#### How much holes print undersize, and how people compensate
- CNC Kitchen: printed holes "about 0.25 millimeters smaller than what I designed in CAD" (CORE One L, PLA), varying by printer and material. — [CNC Kitchen datasheets article](https://www.cnckitchen.com/blog/are-our-heat-set-insert-datasheets-wrong)
- Horizontal holes in vertical walls may print slightly smaller at the top. — [CNC Kitchen tips](https://www.cnckitchen.com/blog/tipps-amp-tricks-fr-gewindeeinstze-im-3d-druck-3awey)
- Nophead's polyholes. — [Hydraraptor: Polyholes](https://hydraraptor.blogspot.com/2011/02/polyholes.html) (via sibling note)
  - Causes of shrinkage: faceting (a CAD polygon is inscribed in its circle), ooze on short segments, arc shrinkage and corner cutting. He thinks corner cutting dominates.
  - Recipe: n = max(round(2d), 3) sides, polygon radius r = (d/2)/cos(180°/n). Drills from 1 to 10.5 mm fitted.
- Secondary compilations put vertical-hole undersize at 0.1–0.3 mm. Slicers offer compensation: X-Y hole compensation in Orca and Bambu Studio, XY size compensation in PrusaSlicer, and Hole Horizontal Expansion in Cura (default 0). Keep CAD at nominal when slicer compensation is on. — sources in the sibling note: [Cura fdmprinter.def.json](https://raw.githubusercontent.com/Ultimaker/Cura/main/resources/definitions/fdmprinter.def.json), [evetech](https://evezone.evetech.co.za/quick-bytes/holes-and-parts-print-the-wrong-size-fixing-dimensions-with-xy-compensation) (via sibling note)
- Prusa: an Original Prusa is "accurate to at least 0.2 mm". — [Prusa KB: Modeling with 3D printing in mind](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135) (via sibling note)

#### Pan heads: ISO 7045:2011 (cross recess), and the older DIN 7985
- ISO 7045:2011, Table 1. P = pitch, dk = head diameter, k = head height, rf = crown radius, da = transition diameter. Read from the standard's preview PDF. — [ISO 7045:2011 sample (iTeh)](https://cdn.standards.iteh.ai/samples/57372/fafe91d8504049fc8953281401736c79/ISO-7045-2011.pdf) (primary, text extracted with pypdf)

  | Size | P | dk max | dk min | k max | k min | rf ≈ | da max |
  |---|---|---|---|---|---|---|---|
  | M2 | 0.4 | 4.0 | 3.7 | 1.60 | 1.46 | 3.2 | 2.6 |
  | M2.5 | 0.45 | 5.0 | 4.7 | 2.10 | 1.96 | 4 | 3.1 |
  | M3 | 0.5 | 5.6 | 5.3 | 2.40 | 2.26 | 5 | 3.6 |
  | M4 | 0.7 | 8.0 | 7.64 | 3.10 | 2.92 | 6.5 | 4.7 |
  | M5 | 0.8 | 9.5 | 9.14 | 3.70 | 3.52 | 8 | 5.7 |
  | M6 | 1.0 | 12.0 | 11.57 | 4.6 | 4.3 | 10 | 6.8 |

  The standard covers M1.6–M10, product grade A, with type H or Z recesses.
- fasteners.eu's "ISO 7045" page actually shows DIN 7985 raised cheese heads. dk max / k max: M2 4 / 1.72, M2.5 5 / 2.12, M3 6 / 2.52, M4 7 / 3.25, M5 8 / 3.95, M6 10 / 4.75. Nominal k: 1.6, 2, 2.4, 3.1, 3.8, 4.6. — [fasteners.eu ISO 7045 page (DIN 7985 data)](https://www.fasteners.eu/standards/ISO/7045/) (fetched)
- For comparison, ISO 4762 socket heads are dk max 3.8 / 4.5 / 5.5 / 7.0 / 8.5 / 10.0 and k 2 / 2.5 / 3 / 4 / 5 / 6 (M2–M6). Common counterbores are 6.5 / 8 / 10 for M3 / M4 / M5. — [fasteners.eu ISO 4762](https://www.fasteners.eu/standards/ISO/4762/), [Engineer's Bible](https://engineersbible.com/counterbore-socket-iso/) (via sibling note)

#### Countersunk heads: ISO 7046-1:2011 (90°), DIN 965, ISO 10642, imperial 82°
- ISO 7046-1:2011, Table 1 (cross-recessed countersunk flat head). The footnote on dk and k refers to ISO 7721, the countersunk-head geometry standard; the head angle itself does not appear in the extracted text. — [ISO 7046-1:2011 sample (iTeh)](https://cdn.standards.iteh.ai/samples/57373/eec1f81ca47845038a18aa4c66b91e22/ISO-7046-1-2011.pdf) (primary, text extracted with pypdf)

  | Size | dk theoretical max | dk actual max | dk actual min | k max |
  |---|---|---|---|---|
  | M2 | 4.4 | 3.8 | 3.5 | 1.2 |
  | M2.5 | 5.5 | 4.7 | 4.4 | 1.5 |
  | M3 | 6.3 | 5.5 | 5.2 | 1.65 |
  | M4 | 9.4 | 8.40 | 8.04 | 2.7 |
  | M5 | 10.4 | 9.30 | 8.94 | 2.7 |
  | M6 | 12.6 | 11.30 | 10.87 | 3.3 |
- fasteners.eu's "ISO 7046" page actually shows a DIN 965 table: dk max 3.8 / 4.7 / 5.6 / 7.5 / 9.2 / 11.0 and k max 1.2 / 1.5 / 1.65 / 2.2 / 2.5 / 3.0 (M2–M6). At M4–M6 these are smaller than ISO 7046-1. — [fasteners.eu ISO 7046 page (DIN 965 data)](https://www.fasteners.eu/standards/ISO/7046/) (fetched)
- ISO 10642 (hex socket countersunk) theoretical dk / k: M3 6.72 / 1.86, M4 8.96 / 2.48, M5 11.20 / 3.10, M6 13.44. Older DIN 7991 heads are smaller (M3 6.0 / 1.7, M4 8.0 / 2.3, M5 10.0 / 2.8). — [Fuller Fasteners](https://fullerfasteners.com/tech/iso-10642-specifications-hex-socket-countersunk-head-screws/), [Roymech](https://www.roymech.co.uk/Useful_Tables/Screws/cap_screws.htm), [fasteners.eu (DIN 7991 data)](https://www.fasteners.eu/standards/ISO/10642/) (via sibling note)
- Imperial 82° flat heads (McMaster listings):
  - 4-40 Phillips flat (MS51959-15): head 0.225 in (5.72 mm) × 0.067 in (1.70 mm).
  - 6-32 Phillips flat: 0.279 in (7.09 mm) × 0.083 in (2.11 mm).
  - A 4-40 hex-drive flat head lists a larger 0.255 × 0.083 in head.

  — [McMaster MS51959-15](https://www.mcmaster.com/products/ms-51959-15-machine-screws/), [McMaster MS51959](https://www.mcmaster.com/ms-51959-13-machine-screws) (snippet, unverified; not the ASME B18.6.3 table itself)

#### Thread-forming screws for plastics (EJOT PT, DELTA PT)
These are distributor reproductions of EJOT data. EJOT's own flyers refused fetching with 403.
- EJOT PT design table (the "relief hole" is "particularly important"). d = nominal diameter, db = hole diameter, dA = boss outer diameter, te = screw-in depth. — [Böllhoff: self-tapping fasteners for plastics, p. 8](https://media.boellhoff.com/files/pdf13/8705-self-tapping-fasteners-en.pdf) (primary distributor catalogue, text extracted with pypdf)

  | Material | db | dA | te |
  |---|---|---|---|
  | ABS | 0.80 d | 2.00 d | 2.00 d |
  | ABS/PC | 0.80 d | 2.00 d | 2.00 d |
  | ASA | 0.78 d | 2.00 d | 2.00 d |
  | PA 4.6 | 0.73 d | 1.85 d | 1.80 d |
  | PA 6 / PA 6.6 | 0.75 d | 1.85 d | 1.70 d |
  | PBT | 0.75 d | 1.85 d | 1.70 d |
  | PE-LD | 0.70 d | 2.00 d | 2.00 d |
  | PE-HD | 0.75 d | 1.80 d | 1.80 d |
  | PET | 0.75 d | 1.85 d | 1.70 d |
  | PET-GF30 | 0.80 d | 1.80 d | 1.70 d |
  | POM | 0.75 d | 1.95 d | 2.00 d |
  | POM-GF30 | 0.80 d | 1.95 d | 2.00 d |
  | PP | 0.70 d | 2.00 d | 2.00 d |
  | PP-GF30 / PP-TV20 | 0.72 d | 2.00 d | 2.00 d |
  | PS | 0.80 d | 2.00 d | 2.00 d |
  | PVC (rigid) | 0.80 d | 2.00 d | 2.00 d |
  | SAN | 0.77 d | 2.00 d | 1.90 d |

  If the boss must be smaller, the order to follow is: reduce the tube diameter, increase the screw diameter, accept a lower axial load capacity, and increase the screw-in depth to compensate.
- PT thread form: "30° flank angle", core groove, low radial expansion. — [Böllhoff p. 7](https://media.boellhoff.com/files/pdf13/8705-self-tapping-fasteners-en.pdf); [Bossard: PT](https://www.bossard.com/global-en/product-solutions/brands/direct-assembly-screws/pt-ejot) (fetched)
- PT sizes from the E1412 table (button head, Phillips). d = nominal, P = pitch, d2 = core diameter, head dk × k:
  - 1.8: P 0.80, core 1.04, head 3.2 × 1.2
  - 2.2: P 0.98, core 1.25, head 3.9 × 1.5
  - 2.5: P 1.12, core 1.40, head 4.4 × 1.7
  - 3.0: P 1.34, core 1.66, head 5.3 × 2.0
  - 3.5: P 1.57, core 1.91, head 6.1 × 2.5
  - 4.0: P 1.79, core 2.17, head 7.0 × 2.7
  - 5.0: P 2.24, core 2.68, head 8.8 × 3.4

  Lengths run from 5 to 40 mm. The E1411 variant (with a pressed-on washer) has larger heads (2.2: 4.4; 3.0: 6; 5.0: 10). — [Böllhoff pp. 9–10](https://media.boellhoff.com/files/pdf13/8705-self-tapping-fasteners-en.pdf)
- DELTA PT. — [Böllhoff p. 13](https://media.boellhoff.com/files/pdf13/8705-self-tapping-fasteners-en.pdf)
  - "Hole diameter (db) = 0.8 x d1 ± 0.05 mm", "Screw-in depth (te) = 2 x d1", "dE = d1 x 1.05" (entry relief diameter).
  - "For high-performance/technical thermoplastics, the hole diameter can be increased up to db = 0.88 x d1."
  - The pilot's draft angle should be "no more than 1°".
  - The thread uses a 20°/30° flank-angle combination.
- General design notes. — [Böllhoff p. 3](https://media.boellhoff.com/files/pdf13/8705-self-tapping-fasteners-en.pdf)
  - A relief bore at the entry gives displaced material room to flow, gives even head contact and reduces radial stress at the edge of the bore.
  - Extra hole depth stops the screw tip touching the bottom before the head seats, and leaves a reservoir for chips.
  - The right pilot "can differ significantly depending on the material".
- EJOT flyers (search summaries):
  - PT: boss OD = 2 × d1.
  - EVO PT: installation depth te = 2 × d1 or deeper, 26° flank.
  - Cell PT (foamed plastics): hole about 0.7 × d1, counterbore depth 0.1–0.4 × d1.

  — [EJOT PT flyer](https://www.ejot.de/medias/sys_master/Industry_Flyer/Industry_Flyer/h54/h3c/9331729760286/EJOT-PT-Flyer-08.23-en.pdf), [EJOT EVO PT flyer](https://www.industrie.ejot.de/medias/sys_master/Industry_Flyer/Industry_Flyer/hd3/hbc/9334340976670/EJOT-EVO-PT-Flyer-08.23-en.pdf), [EJOT Cell PT flyer](https://www.ejot.de/medias/sys_master/Industry_Flyer/Industry_Flyer/h23/h32/9331731071006/EJOT-Cell-PT-Flyer-08.23-en.pdf) (snippet, unverified; fetch refused)

#### Screws driven directly into prints (maker data)
- CNC Kitchen: an M3 screw in a 2.7 mm hole (0.9 d) in Prusament PLA failed at about 1 Nm; a direct screw held 142 kg in pull-out. — [CNC Kitchen: cheap vs expensive](https://www.cnckitchen.com/blog/threaded-inserts-for-3d-prints-cheap-vs-expensive) (via sibling note)
- Prusa forum reports. — [Prusa forum: smallest thread](https://forum.prusa3d.com/forum/original-prusa-i3-mk3s-mk3-how-do-i-print-this-printing-help/what-is-the-smallest-thread-that-can-be-reliably-printed) (fetched, secondary)
  - One user self-taps M2.5 screws into holes of "1.2mm or so (radius)" in PLA and ABS, which survive several removals.
  - Another drives a 3 mm screw into a plain 3 mm hole in PETG. A 6 mm long hole broke out before the threads stripped. He recommends at least 3 perimeters and low part-cooling fan.
  - A third prints only the core hole and cuts the thread with a hand tap.
- A Bambu forum thread and a MakerWorld guide say a self-tapping screw fits best when the printed hole is slightly smaller than the screw's pitch diameter. Horizontal and vertical holes print differently, and PETG needs a different size from PLA. — [Bambu forum](https://forum.bambulab.com/t/how-to-design-screw-holes-for-3d-printing/217352), [MakerWorld guide](https://makerworld.com/en/community/post/1182854) (snippet, unverified; MakerWorld refused the fetch with 403)
- Hackaday on that MakerWorld guide: design lead-ins, thicken walls, and expect orientation and material to change the hole size. The page reproduces none of the guide's numbers. — [Hackaday 2026-05-07](https://hackaday.com/2026/05/07/how-to-avoid-failed-screw-holes-in-3d-printed-parts/) (fetched)
  - Reader comments (unverified): aim for about 50% thread engagement, i.e. a hole slightly larger than halfway between core and outer diameter. Drywall-type screws may split the part when the hole is under about 70% of the thread OD.
- A parametric Printables jig steps hole sizes by 0.1 mm to calibrate self-tapping holes. — [Printables 357084](https://printables.com/model/357084-metric-self-tapping-thread-test-jig-f3d-parametric) (snippet)
- Calculator sites suggest an M3 pilot of 2.3–2.5 (about 0.8 D), a boss of 2–2.4 D and engagement of 2–2.5 D. — [3dcalculators](https://3dcalculators.com/screw-hole-size-calculator), [grandpacad](https://grandpacad.com/en/blog/screw-hole-size-chart), [buildcad](https://buildcad.ai/guides/3d-print-hole-sizes) (secondary, via sibling note)

### Inferences
- **Compensation model.** All vertical internal diameters get `hole_comp` (default 0.2 diametral, range 0–0.3; 0 when the slicer compensates). Polyhole output is an alternative mode, never combined with `hole_comp`. Horizontal holes use teardrops (section 4) plus `teardrop_plus` elongation.
- **Pan-head counterbore** (covers both ISO 7045 and DIN 7985 heads): Ø = max(dk) + 1.0 and depth = max(k) + 0.5, both + `hole_comp`.

  | Size | Ø | Depth |
  |---|---|---|
  | M2 | 5.0 | 2.2 |
  | M2.5 | 6.0 | 2.6 |
  | M3 | 7.0 | 3.0 |
  | M4 | 9.0 | 3.8 |
  | M5 | 10.5 | 4.5 |
  | M6 | 13.0 | 5.3 |

  A strict ISO 7045 pocket would be dk + 1.0 (M3: 6.6). ISO 14583 hexalobular pans are assumed to equal ISO 7045 (unverified).
- **90° countersink for ISO 7046-1.** Top Ø = theoretical dk + 0.3, so the head sits about 0.15 mm below flush: M2 4.7, M2.5 5.8, M3 6.6, M4 9.7, M5 10.7, M6 12.9.
  - ISO 10642: 7.0 / 9.3 / 11.5 (M3 / M4 / M5).
  - DIN 965 and DIN 7991 heads are smaller and will sit lower.
- **82° countersinks** for imperial flat heads: top Ø = head + 0.3, i.e. #4 6.0 and #6 7.4.
- **Overhang of a countersink that opens on the bed.** The cone face is inclined at half the included angle from vertical:

  | Included angle | Overhang from vertical | Within the 45° limit? |
  |---|---|---|
  | 82° | 41° | yes |
  | 90° | 45° | yes, at the limit |
  | 100° | 50° | no |
  | 120° | 60° | no |

  Countersinks opening on the top face need no support.
- **PT-style plastics screws.** Pilot = factor × d + `hole_comp`, so that the printed hole matches EJOT's moulded-boss value (an inference: printed holes shrink about 0.2–0.25). Factors:
  - PLA has no EJOT row. Use 0.80, as for the stiff amorphous ABS, PS and PVC.
  - PETG ≈ PET: 0.75. ASA: 0.78. ABS: 0.80. PA: 0.75.

  For d = 2.2 / 2.5 / 3.0 / 3.5 / 4.0 / 5.0:
  - PLA/ABS printed target: 1.76 / 2.00 / 2.40 / 2.80 / 3.20 / 4.00
  - PETG: 1.65 / 1.88 / 2.25 / 2.63 / 3.00 / 3.75
  - ASA: 1.72 / 1.95 / 2.34 / 2.73 / 3.12 / 3.90
  - Boss OD 2.0 d: 4.4 / 5.0 / 6.0 / 7.0 / 8.0 / 10.0
  - Engagement 2.0 d (1.7 d is enough in PET)
  - Entry relief Ø 1.05 d: 2.31 / 2.63 / 3.15 / 3.68 / 4.20 / 5.25, depth about 0.3 d (inside Cell PT's 0.1–0.4 d)
  - Extra depth below the screw tip: at least 0.5 d or 1 mm

  Print bosses with 3–4 perimeters; the Prusa forum, Snapmaker and UW all recommend more walls.
- **Metric machine screws driven straight into prints** (common in RC builds). Size the hole by thread engagement e: printed hole = d − e × 1.0825 P. The 1.0825 P is the ISO 68-1 basic internal-thread depth, a standard formula from memory, not fetched. Default e = 0.7, so the printed targets are:

  | Size | Printed target | CAD (+0.2) |
  |---|---|---|
  | M2 | 1.70 | 1.9 |
  | M2.5 | 2.16 | 2.36 |
  | M3 | 2.62 | 2.82 |
  | M4 | 3.47 | 3.67 |
  | M5 | 4.39 | 4.59 |
  | M6 | 5.24 | 5.44 |

  The CNC Kitchen 2.7 mm CAD hole for M3 sits near this. Expose e (0.5–0.85) and offer a 0.1 mm test ladder. Torque limit in PLA: about 1 Nm at M3.
- **PT vs machine screws.** For the same nominal size, PT screws have a much deeper and coarser thread: PT 3.0 has a 1.66 core and a 1.34 pitch, against M3's 2.39 minor and 0.5 pitch. Their pilot factor (0.7–0.8 d) must not be applied to machine screws, where 0.8 d (2.4 for M3) is at the minor diameter, i.e. about 100% engagement.

### Gaps
- ISO 14583 and ISO 7049/7050 (tapping-screw heads) were not fetched.
- ISO 1478 tapping-screw thread data could not be fetched (fasteners.eu returned 404). These values are from memory and unverified (pitch / major / core):
  - ST2.2: 0.8 / 2.24 / 1.63
  - ST2.9: 1.1 / 2.90 / 2.18
  - ST3.5: 1.3 / 3.53 / 2.64
  - ST4.2: 1.4 / 4.22 / 3.10
- EJOT has no PLA or PETG rows, and no pull-out or stripping-torque data for PT screws in printed parts was found.
- The MakerWorld screw-hole tables (PLA, PETG and high-flow PETG; horizontal vs vertical) could not be read (403).
- ASME B18.6.3 tables were not fetched; the imperial head sizes are McMaster snippets.
- Bambu Studio's default X-Y hole compensation value for the P2S was not checked.

## 3. Nut traps: hex, thin, nylon-insert and square nuts; clearances; side-entry slots; printing pockets without supports

### Takeaway
Hex nut traps for M2–M6:
- **Size:** s + 0.2 across flats (s + 0.3 for slide-in slots) and m + 0.3 deep. A corner-to-corner Ø of AF / cos 30° gives about 0.3 mm of corner clearance.
- **Standards:** ISO 4032 gives s 4 / 5 / 5.5 / 7 / 8 / 10 and m 1.6 / 2.0 / 2.4 / 3.2 / 4.7 / 5.2. ISO 4035 thin nuts share s, with m 1.2–3.2. Nylon-insert DIN 985 nuts are 2.8 (M2) to 6.0 (M6) tall. Square DIN 562 thin nuts share s and suit side slots.
- **Down-facing pockets:** use the same two-layer hanging-hole bridge as counterbores (section 4).
- **Horizontal-axis pockets:** put a flat on top, never a vertex.

### Cited Findings
- **ISO 4032 hex nuts.** s = across flats, e = across corners, m = thickness: — [fasteners.eu ISO 4032](https://www.fasteners.eu/standards/ISO/4032/) (via sibling note)

  | Size | s | e min | m max | m min |
  |---|---|---|---|---|
  | M2 | 4.00 | 4.32 | 1.60 | 1.35 |
  | M2.5 | 5.00 | 5.45 | 2.00 | 1.75 |
  | M3 | 5.50 | 6.01 | 2.40 | 2.15 |
  | M4 | 7.00 | 7.66 | 3.20 | 2.90 |
  | M5 | 8.00 | 8.79 | 4.70 | 4.40 |
  | M6 | 10.0 | 11.05 | 5.20 | 4.90 |
- **ISO 4035 thin nuts:** — [fasteners.eu ISO 4035](https://www.fasteners.eu/standards/ISO/4035/) (fetched)

  | Size | s max | s min | e min | m max | m min |
  |---|---|---|---|---|---|
  | M2 | 4 | 3.82 | 4.32 | 1.2 | 0.95 |
  | M2.5 | 5 | 4.82 | 5.45 | 1.6 | 1.35 |
  | M3 | 5.5 | 5.32 | 6.01 | 1.8 | 1.55 |
  | M4 | 7 | 6.78 | 7.66 | 2.2 | 1.95 |
  | M5 | 8 | 7.78 | 9.79 | 2.7 | 2.45 |
  | M6 | 10 | 9.78 | 11.05 | 3.2 | 2.9 |

  The page's M5 e min of 9.79 is probably a typo, since ISO 4032 gives 8.79 for the same s = 8.
- **DIN 985 nylon-insert nuts** (h = overall height): M3 s 5.5, h 4.0 (min 3.7); M4 s 7, h 5.0 (4.7); M5 s 8, h 5.0 (4.7); M6 s 10, h 6.0 (5.7). — [fasteners.eu DIN 985](https://www.fasteners.eu/standards/DIN/985/) (via sibling note)
  - M2: s 4, h 2.8 (Accu: +0/−0.3; one McMaster black-oxide variant is 3 mm tall). M2.5: s 5, h 3.8 (Aspen: 3.5–3.8). — [McMaster M2 locknuts](https://www.mcmaster.com/nuts/nut-type~locknut/thread-size~m2), [Accu M2 DIN 985](https://accu-components.com/us/hexagon-nylon-locking-nuts/7942-HNN-M2-A2), [McMaster DIN 985](https://www.mcmaster.com/products/din-985-nuts/), [Aspen M2.5](https://www.aspenfasteners.com/m2-5-0-45-din-985-metric-hex-nylon-insert-stop-lock-nuts-class-8-steel-zinc-plated/) (snippets, unverified)
  - A Bossard datasheet notes that DIN 985 is withdrawn. — [Bossard BN 161](https://extranet.mandieselturbo.com/electronics/datasheets/Bossard/BN161/BN_161.pdf) (snippet)
- **ISO 7040 nylon-insert nuts.** fasteners.eu shows only M5 and M6, and labels its table DIN 982: M5 s 8, e 8.79, h 6.3 / 6.0, m min 4.4; M6 s 10, e 11.05, h 8.0 / 7.7, m min 4.9. These tall-pattern nuts are much taller than DIN 985. — [fasteners.eu ISO 7040](https://www.fasteners.eu/standards/ISO/7040/) (fetched)
- **DIN 562 square thin nuts.** s / m min: M2 4 / 1.2, M2.5 5 / 1.4, M3 5.5 / 1.6, M4 7 / 1.8, M5 8 / 2.3, M6 10 / 2.72. The page gives no m max, s tolerance or e. — [fasteners.eu DIN 562](https://www.fasteners.eu/standards/DIN/562/) (fetched)
- **DIN 557 square nuts** start at M5: M5 s 8 (min 7.64), m 4 (min 3.52), e min 9.93; M6 s 10 (9.64), m 5 (4.52), e min 12.53. There is no M4 or smaller. — [fasteners.eu DIN 557](https://www.fasteners.eu/standards/DIN/557/) (fetched)
- **Clearances used in practice:**
  - OpenFlexure sized M3 traps at 5.7 across flats (with a tighter 5.6 option), reasoning that printers undersize small holes. — [OpenFlexure MR 371](https://gitlab.com/openflexure/openflexure-microscope/-/merge_requests/371) (via sibling note)
  - Guides use +0.2–0.4 across flats and +0.2–0.3 in depth. — [loftsmith](https://loftsmith.com/guides/screw-holes-3d-printing), [starthere00](https://starthere00.com/blog/captive-nut-3d-print), [Matthew Mead](http://matthewtmead.com/blog/captive-nut-technique/) (secondary, via sibling note)
- **Buried nuts and bridging over them.** nophead buried M4 nuts at a print pause, then bridged the hole above them. — [Hydraraptor: buried nuts and hanging holes](https://hydraraptor.blogspot.com/2014/03/buried-nuts-and-hanging-holes.html) (via sibling note)
  - The pause came before the layer above the nut top, with the hot end dropped to 100 °C.
  - The hole above the nut was built as two crossed bridge layers, then an octagon.
- In CNC Kitchen's M5 comparison, nut traps were one of the methods. The surrounding plastic, not the thread, usually failed. — [Hackaday 2019](https://hackaday.com/2019/03/26/threaded-3d-printed-part-comparison)

### Inferences
- **Pocket table (CAD, before `hole_comp`).** AF snug = s + 0.2 (pressed in from the open side). AF slide = s + 0.3 (side-entry slot). Corner Ø = AF / cos 30° = 1.1547 AF.

  | Size | s | AF snug | Corner Ø snug | AF slide | ISO 4032 depth (m + 0.3) | ISO 4035 depth | DIN 985 depth (h + 0.3) |
  |---|---|---|---|---|---|---|---|
  | M2 | 4.0 | 4.2 | 4.85 | 4.3 | 1.9 | 1.5 | 3.1 |
  | M2.5 | 5.0 | 5.2 | 6.00 | 5.3 | 2.3 | 1.9 | 4.1 |
  | M3 | 5.5 | 5.7 | 6.58 | 5.8 | 2.7 | 2.1 | 4.3 |
  | M4 | 7.0 | 7.2 | 8.31 | 7.3 | 3.5 | 2.5 | 5.3 |
  | M5 | 8.0 | 8.2 | 9.47 | 8.3 | 5.0 | 3.0 | 5.3 |
  | M6 | 10.0 | 10.2 | 11.78 | 10.3 | 5.5 | 3.5 | 6.3 |

  Round each depth up to a whole number of layers (0.2 mm), so that a pause-at-height or a bridge starts on a layer boundary.
- **Square nuts (DIN 562)** in slots: width s + 0.3 (4.3 / 5.3 / 5.8 / 7.3 / 8.3 / 10.3).
  - Height: nominal m + 0.3, i.e. 1.5 / 1.9 / 2.1 / 2.5 / 3.0 / 3.5. The nominal m (1.2 / 1.6 / 1.8 / 2.2 / 2.7 / 3.2) is assumed from ISO 4035 and is unverified; fasteners.eu gives only minimums.
  - DIN 557 (M5, M6): 8.3 × 4.3 and 10.3 × 5.3.
- **Screw axis vertical, nut pocket opening at the top face:** no support needed.
- **Screw axis vertical, pocket opening on the bed face:** the screw hole above the pocket hangs over a void, so use the two-layer bridge (section 4).
- **Side-entry captive slot** (screw vertical, nut slid in from a side face): the slot ceiling is a flat bridge across AF slide, i.e. 5.8 / 7.3 / 8.3 mm for M3 / M4 / M5. That exceeds Hubs' clean-bridge guideline of 5 mm but is usually fine with full cooling.
  - The screw hole through the ceiling is a hanging hole over the slot, so apply the same two-layer recipe with the slot as the void.
  - Make the slot run past the screw axis by about s/2, so the nut centres on the hole.
- **Screw axis horizontal** (hex in the XZ plane): orient a flat on top. The top flat is a short bridge of length AF/√3 = 0.577 AF (M3 3.3, M4 4.2, M5 4.7) and the sloped sides sit 30° from vertical. A vertex on top makes the upper sides 60° overhangs from vertical, which breaks the 45° rule.
- **Material:** use nut traps instead of inserts in TPU and in parts that must be repairable. In PLA, prefer nylock or thin nuts in traps over printed or self-tapped threads where vibration matters (RC).

### Gaps
- No primary ISO 7040 table for M2–M4 was found; fasteners.eu lists only M5 and M6.
- DIN 985 M2 and M2.5 data are supplier snippets.
- DIN 562 nominal and maximum heights were not found.
- There is no measured data on the best nut-trap clearance for PETG or ASA, or on trap pull-out strength by wall thickness.

## 4. Support-free hole tricks: hanging holes over counterbores and nut pockets, teardrops, countersinks facing up or down, chamfered entries, slots

### Takeaway
- **Holes hanging over a counterbore or nut pocket:** NopSCADlib's `hanging_hole` is an exact, codeable recipe:
  - Layer 1: the void is reduced to a slot as wide as the hole.
  - Layer 2: the void is reduced to a square of side d.
  - Above: one layer as an octagon, then polygons with doubling side counts, then the round hole.

  The bridges are rotated to ±45° to follow the infill, and z must sit on a layer boundary.
- **Horizontal holes:** 45° teardrops. Truncate the tip at height R; the flat is then 0.828 R wide. Add `plus` elongation of layer_height/2. NopSCADlib provides tearslots for slots.
- **Countersinks facing down** print at up to 90° included angle.
- **Blind holes opening down** should end in a 90° cone, not a flat roof.

### Cited Findings
- **NopSCADlib `hanging_hole(z, ir, h = 100, h2 = 100)`**, "Hole radius `ir` hanging at the specified `z` value above a void who's shape is given by a 2D child". — [NopSCADlib hanging_hole.scad](https://raw.githubusercontent.com/nophead/NopSCADlib/master/utils/hanging_hole.scad) (primary source code, fetched)
  - It asserts that z is a multiple of `layer_height`.
  - The bridge direction alternates with layer parity: `infill_angle = z % (2 * layer_height) ? -45 : 45`.
  - The void (the 2D child) is extruded from below up to z + 2 × layer_height, then clipped:
    - From z to z + layer_height, the void is limited to |y'| ≤ ir, a slot of width 2·ir in the rotated frame. Material is left outside the slot: two bridges across the void.
    - From z + layer_height to z + 2·layer_height, it is also limited to |x'| ≤ ir: a 2ir × 2ir square. The new bridges span the slot.
  - Above z + 2·layer_height the hole is built by a recursive `polyhole`: one layer of an 8-sided polygon rotated 180°/n, then 16 sides and so on, until the side count reaches `sides(ir)`, after which it is a plain `poly_cylinder`. Very small holes (sides(ir) ≤ 4) use a `poly_cylinder` directly.
- nophead's 2014 description of the same method notes it is "slightly weaker" than printing a membrane and drilling it out, and that two extra layers can be added for strength. — [Hydraraptor 2014](https://hydraraptor.blogspot.com/2014/03/buried-nuts-and-hanging-holes.html) (via sibling note)
- **Pantheon Design's CAD version** for an inverted counterbore, with 0.2 mm layers: extrude-cut "a slot … the thickness of one print layer, in this case 0.2mm", then "a square … the thickness of two print layers, in this case 0.4mm", so "two overlapping layers of bridging … create a square hole for the circular clearance hole to sit on top of". It "also works for slots", and its slotted counterbore printed "without supports". — [Pantheon Design: Support Free Inverted Counterbores](https://pantheondesign.atlassian.net/wiki/spaces/docs/pages/676069672/Support+Free+Inverted+Counterbores) (fetched)
- **Slicer automation.** OrcaSlicer's `counterbore_hole_bridging` offers none, partially bridged, or sacrificial layer. The sacrificial layer closes the hole and must be broken through after printing. — [OrcaSlicer wiki: bridging](https://www.orcaslicer.com/wiki/print_settings/quality/quality_settings_bridging) (snippet), [OrcaSlicer GitHub wiki](https://github.com/OrcaSlicer/OrcaSlicer/wiki/quality_settings_bridging) (via sibling note)
- **Sacrificial membranes.**
  - A Hackaday post covers modelling a thin solid layer across the hole. — [Hackaday 2017](https://hackaday.com/2017/10/17/sacrificial-bridge-avoids-3d-printed-supports)
  - A Prusa forum user models the patch about 0.21 mm thick for 0.2 mm layers, so that the slicer keeps it. — [Prusa forum](https://forum.prusa3d.com/forum/prusaslicer/changing-print-order-within-a-layer-to-avoid-printing-in-the-air)

  (Both are snippets, unverified.)
- **NopSCADlib teardrops.** — [NopSCADlib teardrops.scad](https://raw.githubusercontent.com/nophead/NopSCADlib/master/utils/core/teardrops.scad) (primary source code, fetched)
  - Purpose: "For making horizontal holes that don't need support material. Small holes can get away without it, but they print better with truncated teardrops". `truncate = false` gives "traditional RepRap teardrops that don't even need bridging".
  - Geometry: the hull of a circle of radius R with either a square of half-width x = R·tan(teardrop_angle/2) spanning y from 0 to R (truncated), or a tip at y = R + x·tan(teardrop_angle) (pointed).
  - `plus = true` uses er = layer_height/2, R = r + er and an inward x offset of er. The hole gets er taller at the top and bottom with its width unchanged, "so when sliced the staircase tips do not intrude into the circle". The code cites [Hydraraptor: horiholes 2](https://hydraraptor.blogspot.com/2020/07/horiholes-2.html).
  - `tearslot(h, r, w)` is a horizontal slot (the hull of two teardrops w apart). `vertical_tearslot(h, r, l)` is a vertical slot.
  - `teardrop_chamfer` chamfers the hole ends by hulling the profile at r + chamfer/2 on the face with the profile at r, chamfer/2 deep. The result is a 45° entry chamfer that keeps the teardrop shape.
  - `teardrop_angle` is a library global that was not fetched. With a value of 45 the formulas give 45° flanks, a truncation flat 0.828 R wide and a pointed apex at 1.414 R. Those are the standard RepRap teardrop numbers.
- **Chamfers and fillets.**
  - Prusa: "If oriented towards the print bed, fillets create a very steep overhang". Use chamfers. — [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)
  - Hubs: put a 45° chamfer or radius on edges touching the build plate. — [Hubs](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)
  - Prusa: about 0.2 mm of elephant-foot compensation works for the 0.4 nozzle. — [Prusa KB: elephant foot](https://help.prusa3d.com/article/elephant-foot-compensation_114487)

  (All via sibling note.)
- Hubs: bridges longer than 5 mm may sag. Prusa: 45–60° overhangs print cleanly, and its 360°-cooled printers manage up to 75°. — [Hubs](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/), [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135) (via sibling note)

### Inferences
- **Hanging-hole algorithm for the plugin.** Inputs: void outline V (the counterbore circle, hex pocket or slot), void top z_v (snapped up to a multiple of the layer height, `lh` = 0.2), hole radius r (after `hole_comp`), and bridge angle θ = +45° on even layer indices and −45° on odd ones. Rotate the frame by θ to get x', y'.
  1. In [z_v, z_v + lh], cut V ∩ {|y'| ≤ r}. Two bridges span V along x'.
  2. In [z_v + lh, z_v + 2lh], cut the square {|x'| ≤ r, |y'| ≤ r}.
  3. In [z_v + 2lh, z_v + 3lh], cut a regular octagon circumscribing r (rotated 22.5°). Then a 16-gon for one layer, and so on, until the polygon has the hole's normal side count.
  4. Continue with the normal hole.
  - For M3 (r = 1.8), the bridges add 0.4 mm. The counterbore or pocket depth stays as specified, and the solid "floor" under the screw head is made of these bridges.
  - Option `sacrificial`: instead, one solid layer (lh, or lh + 0.01 so the slicer keeps it) across the hole at z_v, to be poked out after printing.
  - Option `extra_layers`: +2 layers when the head bears on the bridge.
  - The plugin should snap the void top to the layer grid. The P2S's first layer is assumed to be 0.2 mm; that is not verified.
- **Teardrop for any horizontal hole (axis parallel to the bed).** Point the tip at +Z. In 2D, with R = r + `hole_comp`/2 and, if `plus`, R += lh/2 vertically:
  - Circle(R) ∪ hull with the line pair x = ±(1.414 R − y) for 0 ≤ y.
  - Truncated: cap at y = R, giving a flat of width 0.828 R.
  - Pointed: apex at y = 1.414 R.
  - Use truncated for clearance holes of 5 mm or more; its flat is 0.83 R (a 2.1 mm bridge for a 5 mm hole). Use pointed for small or fluid holes.
  - Do not use a teardrop for press fits. Rotate the part instead, or ream.
- **Countersinks.** A countersink opening on the top face (upward) never needs support. One opening on the bed face is fine at an included angle of 90° or less; above 90°, warn and fall back to a 90° countersink.
- **Counterbores.** One opening upward is fine. One opening on the bed needs the hanging-hole recipe. `solid.hole` already does this for its own counterbores, so the plugin needs it only for nut pockets, insert pockets and arbitrary voids.
- **Blind holes and pockets whose open end faces the bed:** end them with a 90° cone (45° flanks), or a flat roof only if Ø ≤ 5 mm, the bridge limit. A 118° drill point gives 59° overhangs.
- **Entry chamfers:**
  - Hole opening on the bed: 0.3–0.5 × 45° against elephant's foot, about 2× the 0.15–0.2 mm elephant-foot compensation.
  - Screw lead-in on top faces: 0.3–0.5 × 45°.
  - Horizontal holes: chamfer with the teardrop-preserving hull, as in `teardrop_chamfer`.
  - Insert holes: none by default (CNC Kitchen), 0.3 on the bed side.
- **Slots for adjustment:**
  - Vertical holes: a stadium (the hull of two circles). This prints as-is.
  - Horizontal slot in a wall: a `tearslot` (the hull of two teardrops). Its roof is the teardrop tip line, so a long slot in a wall needs no bridge.
  - Vertical slot in a wall: a `vertical_tearslot`.
  - Size slot width as clearance-hole Ø + `hole_comp`.

### Gaps
- No measured comparison was found of hanging-hole bridges against sacrificial membranes (strength, accuracy) on a modern printer.
- OrcaSlicer's "partially bridged" mode was not documented in detail. Whether Bambu Studio (the P2S's slicer) has `counterbore_hole_bridging` was not checked.
- NopSCADlib's global `teardrop_angle` value was not fetched; 45 is inferred from the geometry.

## 5. Printed threads: smallest practical size at 0.4 nozzle and 0.2 layers, clearances, coarse or trapezoidal profiles, orientation, chamfered starts

### Takeaway
- **Size:** at a 0.4 nozzle, M6 (P 1.0) and up is the dependable floor for printed threads. M4–M5 work with care, and M3 only occasionally, as a vertical hole. Below M6, internal threads should be tapped, self-tapped, or replaced with inserts or nuts.
- **Orientation:** print threads with the axis vertical, at 0.12–0.16 mm layers for small pitches.
- **Clearance:** shrink the male thread, not the female. About 0.1–0.2 mm per side; sources agree on the order but none tested it.
- **Start:** add a 45° start chamfer or a blunt start.
- **Profile:** with a vertical axis, 60° V flanks are 60° overhangs, while a 90° "printable" profile gives 45°.

### Cited Findings
- Prusa forum reports. — [Prusa forum: smallest thread that can be reliably printed](https://forum.prusa3d.com/forum/original-prusa-i3-mk3s-mk3-how-do-i-print-this-printing-help/what-is-the-smallest-thread-that-can-be-reliably-printed) (fetched, secondary)
  - devilhunter: "A M3 Screw and a nut is the smallest i could go down with a 0.40mm Nozzle".
  - Area51: designs "as small as M3" when the threaded hole is printed vertically (PETG, 0.15 mm layers, extra perimeters).
  - Ewout: smallest was "M5x40 with a 0.8mm pitch", printed upright in PLA.
  - JLTX: "I have successfully printed an M4".
  - cwbullet: a 4-40 retry failed. A 0.2 mm nozzle worked but was "Not very strong".
  - Others print only the core hole and tap it.
- Snapmaker. — [Snapmaker: 3D printing threads](https://www.snapmaker.com/blog/3d-printing-threads) (fetched, vendor blog)
  - Print threaded parts upright; lying down squashes the profile into an oval.
  - Use 0.16 mm layers, "or even better, 0.12 mm".
  - "A minimum of 3 to 4 perimeters is strongly recommended".
  - Add a 45° chamfer on the screw's leading edge and the nut opening.
  - Design both parts at nominal size and apply "a small negative offset" to the male thread.
  - 60° V-threads "can be difficult to print accurately as overhangs"; it prefers ACME or trapezoidal profiles.
  - Prefer PETG or ABS to PLA; test with an M10 or M12 nut and bolt first.
- A search summary says: M6 and up is the "safe zone" at 0.4 mm, M3–M5 is possible but fragile, clearance is about 0.1–0.2 mm per side, and internal threads under 4 mm are better tapped. — [Sovol](https://www.sovol3d.com/blogs/news/3d-printing-threads-and-screws-how-to-design-reliable-fdm-fasteners), [SelfCAD](https://www.selfcad.com/blog/3d-printing-threads-and-screws-key-settings-and-tips), [All3DP](https://all3dp.com/2/3d-printing-threads-and-screws-all-you-need-to-know/), [Autodesk forum: modified metric threads](https://forums.autodesk.com/t5/fusion-design-validate-document/modified-metric-threads-for-3d-printing/m-p/13022271) (snippet, unverified; All3DP refused the fetch with 403)
- CNC Kitchen's M5 comparison: printed threads were somewhat worse than tapped threads, inserts and nuts, but worked, and would likely wear faster on repeated assembly. — [Hackaday 2019](https://hackaday.com/2019/03/26/threaded-3d-printed-part-comparison)
- BOSL2's thread modules take `thread_angle` (default 30, i.e. half of 60°), `blunt_start`, `teardrop` and `$slop`. "A 90° thread gives 45° flanks that print well". — [BOSL2 threading.scad](https://github.com/BelfrySCAD/BOSL2/wiki/threading.scad) (via sibling note)

### Inferences
- **Size rule for the plugin.** At least 5 layers per pitch, i.e. P ≥ 1.0 at 0.2 mm layers (P ≥ 0.6 at 0.12 mm), and a basic thread depth (0.54 P) of at least about 1.3 line widths (0.55 mm). That gives:
  - Printed metric threads only from M6 (P 1.0) at 0.2 mm layers; M5 (P 0.8) as an expert option at 0.12–0.16 mm layers.
  - Below that, emit a core hole for tapping, a self-tap pilot (section 2) or an insert or nut feature.
  - These rules are an inference, consistent with the M6 floor in the sources.
- **Clearance:** default 0.2 mm diametral removed from the male thread (0.1 per side), user range 0–0.4. Internal printed threads also need `hole_comp`.
- **Profile and orientation, with the axis vertical.** A thread flank's overhang from vertical is 90° minus its half-angle:

  | Profile | Overhang from vertical |
  |---|---|
  | ISO 60° | 60° |
  | Trapezoidal 30° | 75° |
  | Square | 90° (a bridge) |
  | 90° "printable" | 45° |
  | Buttress (45° flank facing down, near-flat load flank facing up) | 45° |

  The small radial size of the ridges is why 60° threads still print. The flat crests and roots of trapezoidal threads tolerate the 0.42 mm line better than sharp V crests, which is Snapmaker's argument, but their flanks are worse overhangs. This conflicts with Snapmaker's general preference for ACME.
  - For custom printed couplings (lids, tensioners), prefer a 90° or 45°-buttress profile with P ≥ 2 mm. Keep `solid.thread`'s metric and trapezoidal profiles for standard mating parts.
- **Starts:** 45° chamfer of 0.5 P at both ends, or a blunt start.
- **Walls:** 3–4 perimeters. Material: PETG, ASA or PA for repeated assembly.

### Gaps
- No controlled test was found of printed-thread strength or fit against size, clearance and layer height on a 0.4 nozzle.
- The All3DP article (403) and BOSL2's default `$slop` were not read.
- Snapmaker gives no numeric offset.

## 6. Which sizes matter for RC and robot builds, and imperial equivalents

### Takeaway
- **Metric:** M3 is the universal size (motors, brackets, chassis), with M2 and M2.5 for micro servos, electronics, small motors and beadlock rings, and M4 for wheel nuts on 12 mm hexes and the matching axles.
- **Imperial:** 4-40 (≈ M2.8) and 5-40 (≈ M3.2) survive in some US kits (Associated, Losi, older cars).
- **Mixing:** a #4 or M3 hole of 3.3 mm accepts either, but threads and nut traps do not interchange.
- **Plugin presets:** M2, M2.5, M3, M4 and M5, plus 4-40 and 6-32 on request.

### Cited Findings
- A 7.0 mm nut driver fits "M4 nuts found on wheel hexes". Team Associated sells M4 low-profile serrated wheel nuts. — [EuroRC: basic tools](https://www.eurorc.com/page/99/the-basic-tools-every-hobbyist-should-have), [eBay: Team Associated nuts](https://www.ebay.com/b/Team-Associated-Hobby-RC-Nuts/182211/bn_73826103) (via sibling note)
- The Hot Racing 12 → 17 mm hex adapter uses an M4 axle thread and ships with four M4 axle nuts. — [Hot Racing WH17HS01](https://store.hot-racing.com/product-page/wh17hs01-hex-hub-adapters-12mm-to-17mm-w-6mm-offset) (via sibling note)
- The sibling notes conflict on 17 mm (1/8 scale) wheel-nut threads (M12 × 1.0 vs M12 × 1.5 vs M5). See the sibling notes' drivetrain and structure sections.
- Pololu's standard-servo bracket has 2 × Ø3.3 holes "for #4 or M3 screws". — [Pololu bracket drawing](https://www.pololu.com/file/0J1580/mounting-bracket-for-standard-size-servos-dimensions.pdf) (via sibling note)
- Locked Up RC 1.9" beadlock rings use 24 M2 screws. — [Locked Up RC](https://www.lockeduprc.com/19-Gridlock_p_225.html) (via sibling note)
- Hobbywing's 1/12–1/14 motor documentation lists M2.5 and M3 screws. — [Hobbywing doc](https://www.hobbywing.com/en/uploads/file/20240229/820c9c132d74810656559529b808d501.pdf) (via sibling note; search summary there)
- Common RC metric threads are 2 × 0.4, 2.5 × 0.45, 3 × 0.5 and 4 × 0.7. 5-40 is still used on Associated's diff adjustment nut and on Losi shock shafts. — [RC10talk](https://rc10talk.com/viewtopic.php?p=361532) (snippet, unverified)
- Imperial or mixed hardware appears in some Team Associated vehicles, certain Losi kits and older American cars; most modern RC cars use metric hex screws. — [CompetitionX: RC screw types](https://www.competitionx.com/?p=960) (snippet, unverified)
- A 5-40 screw measured 3.15 mm and was first mistaken for metric. — [RobotShop forum: Lynxmotion screw](https://community.robotshop.com/forum/t/lynxmotion-screw-diameter/82979) (snippet, unverified)
- 4-40 means a #4 gauge with 40 threads per inch; a 5-40 is a #5 screw of about 1/8 in diameter. — [RCUniverse: screw size notation](https://www.rcuniverse.com/forum/rc-car-general-discussions-179/11435698-screw-size-notation.html) (snippet, unverified)
- McMaster lists 82° flat heads for 4-40 (0.225 in) and 6-32 (0.279 in). — [McMaster MS51959-15](https://www.mcmaster.com/products/ms-51959-15-machine-screws/) (snippet, unverified)

### Inferences
- **Default size set:** M2, M2.5, M3, M4, M5 (M6 optional).
  - M2: micro servos, beadlocks, small electronics.
  - M2.5: flight controllers and ESCs, small motors.
  - M3: everything structural.
  - M4: wheel nuts, axles, larger motor mounts.
  - M5: 1/8-scale and heavier mounts.
- **Imperial presets:** 2-56, 4-40, 5-40, 6-32.
  - Major diameters from the Unified formula d = 0.060 + 0.013·N in (from memory, unverified): #2 0.086 in = 2.18 mm, #4 0.112 in = 2.84 mm, #5 0.125 in = 3.18 mm, #6 0.138 in = 3.51 mm.
  - Pitches: 56, 40, 40 and 32 TPI = 0.454, 0.635, 0.635 and 0.794 mm.
  - Clearance holes: reuse the nearest metric ISO 273 normal class sized up (#4 → 3.4, #6 → 3.9 + `hole_comp`); this is an inference.
- **Hobby-servo mounting screws** are often small self-tappers. Offer a "PT-style 2.2 / 2.5" pilot from the section 2 table, as well as machine-screw holes.
- **Vibration:** prefer nylock or thin-nut traps (section 3) or inserts with threadlocker over direct-threaded plastic.

### Gaps
- No primary source was found for Traxxas's hardware standard, for servo-horn screw sizes (M2.5, M2.6 or M3 by brand) or for the screws supplied with micro servos.
- Imperial insert dimensions (#4-40, #6-32) and imperial nut sizes were not researched.
- The 17 mm wheel-nut thread remains disputed between sibling sources.
