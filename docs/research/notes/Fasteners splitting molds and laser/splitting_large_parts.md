# Splitting oversized parts into printable pieces joined by connectors

Scope: rules and joint geometry for a SolidCraft "split for printing" feature. Default printer is a Bambu Lab P2S (256 × 256 × 256 mm), with a 0.4 mm nozzle, 0.20 mm layers, PLA/PETG/ASA and no supports. Researched 2026-11-28.

Source labels:
- "(source code)": a value read this session from the slicer repositories. Line anchors on `master`/`main` can drift.
- "(search snippet)": seen only in a search-result summary. Unverified.
- "(project notes)": taken from the earlier notes in `research_notes/Printable RC vehicle mechanics/` and not re-fetched.
- "(inference)": my own reasoning.

## 1. Slicer cut tools and automatic "split to fit" methods: what they do and which criteria they use

### Takeaway
PrusaSlicer, OrcaSlicer and Bambu Studio share one cut-tool code lineage:
- A planar cut or a "dovetail" (groove) cut.
- Connectors of type plug, dowel or snap. Bambu's current source adds "thread".
- Prism or frustum style, in triangle, square, hexagon or circle shape.
- Default connector: 2.5 mm diameter, 3 mm deep.
- A fixed default clearance, applied to the hole only: 0 mm diametral plus 0.1 mm depth in Prusa and Orca; 0.1 mm per side plus 0.1 mm depth in Bambu.

None of them decides where to cut. Research systems do: Chopper (2012), PackMerger (2014), Hu et al. (2014), Dapper (2015), Karasik et al. (2019) and Filoscia et al. (2020). They score cuts on:
- fit in the build volume;
- part count and use of the volume;
- room for connectors;
- no thin slivers or fins;
- stress at the cut;
- seam visibility;
- symmetry;
- printing without supports;
- packing.

### Cited Findings

#### PrusaSlicer: documented behaviour
- **Opening and modes.** Key C or the left toolbar opens the Cut tool. It has two modes, **Planar** and **Dovetail**.
- **Placing the plane.** The plane can be moved on Z, X and Y, rotated with the widget arrows, or given an exact position in mm. Shift-clicking two points defines a plane perpendicular to the view. Right-clicking a region chooses whether it is cut or kept connected. "Reset cut" also removes the connectors. — [Prusa KB: Cut tool](https://help.prusa3d.com/article/cut-tool_1779)
- **Connectors.** Left-click adds a connector and right-click removes one. The standard connector is a circular prism plug.
  - Plug "adds a plug to one side and subtracts the space from the other side".
  - Dowel "subtracts the pin from both sides and generates an extra object to print as the connector".
  - Snap "adds a snap-fit connector on one side and subtracts the matching space on the other".
  - "Flip cut plane" switches which side gets the plug or snap.
  - Adjustable options are style, shape, depth, size and rotation. The article gives no numbers or units. — [Prusa KB: Cut tool](https://help.prusa3d.com/article/cut-tool_1779)
- **Dovetail mode** creates "a trapezoidal pin and tail". An extra arrow moves the tail. The "parts" result is not available in Dovetail mode. — [Prusa KB: Cut tool](https://help.prusa3d.com/article/cut-tool_1779)
- **Result.** The cut gives either two objects or one object with two parts. Each object can keep its orientation, be placed cut face down on the bed, or be flipped upside down. — [Prusa KB: Cut tool](https://help.prusa3d.com/article/cut-tool_1779)

#### PrusaSlicer and OrcaSlicer: values from source code
Values are from PrusaSlicer tag `version_2.9.0`, because `master` has been restructured into `src/slic3r-domain/...` (e.g. `CutConnector.hpp`), and from OrcaSlicer `main`.
- **Lists.** Connector types are Plug, Dowel and Snap; styles are Prism and Frustum; shapes are Triangle, Square, Hexagon and Circle. Connector modes are "Auto" and "Manual", with Manual the default. (source code) — [GLGizmoCut.cpp L206–L224](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/slic3r/GUI/Gizmos/GLGizmoCut.cpp#L206-L224)
- **Defaults:**
  - `m_connector_depth_ratio{3.f}`. Despite the name, it is used directly as the connector height in mm (scale `(radius, radius, height)`).
  - `m_connector_size{2.5f}`, a diameter (radius = 0.5 × size).
  - `m_connector_depth_ratio_tolerance{0.1f}` and `m_connector_size_tolerance{0.f}`.
  - `m_snap_bulge_proportion{0.15f}` and `m_snap_space_proportion{0.3f}`.

  (source code) — [GLGizmoCut.hpp L132–L144](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/slic3r/GUI/Gizmos/GLGizmoCut.hpp#L132-L144); [GLGizmoCut.cpp L2328–L2342, L2820–L2827](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/slic3r/GUI/Gizmos/GLGizmoCut.cpp#L2328-L2342)
- **Tolerance goes on the hole only.** `apply_tolerance()` is commented "make a 'hole' wider" and "make a 'hole' dipper". It adds `radius_tolerance` to the hole's X/Y scale (the radius) and `height_tolerance` to its depth. Prusa stores `radius_tolerance = 0.5 × size tolerance`, so the size tolerance is diametral: hole Ø = size + size tolerance. With the default 0, the plug and the hole are modelled at the same diameter. (source code) — [CutUtils.cpp L28–L56](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/libslic3r/CutUtils.cpp#L28-L56); [GLGizmoCut.cpp L2337–L2342](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/slic3r/GUI/Gizmos/GLGizmoCut.cpp#L2337-L2342)
- **Which part gets what.** (source code) — [CutUtils.cpp L100–L160](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/libslic3r/CutUtils.cpp#L100-L160)
  - Plug: the upper part gets the hole (a negative volume plus tolerance) and the lower part keeps the plug as solid.
  - Snap: the hole in the upper part is a plain cylinder of the connector radius.
  - Dowel: both parts get toleranced holes. The dowel is added as a separate object, and the code says "discard rotation and Z-offset for this volume".
- **Prism dowels** get double height (2 × depth), i.e. the depth into each side. (source code) — [GLGizmoCut.cpp L3222–L3236](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/slic3r/GUI/Gizmos/GLGizmoCut.cpp#L3222-L3236)
- **Snap shape** (`its_make_snap`): radius r at the base, (1 + bulge)·r at mid-height and 0.5·r at the tip. Flats at space·r from the axis cut a slot. UI ranges: Bulge default 15% (5% to the Space value) and Space default 30% (10–50%). (source code) — [TriangleMesh.cpp L1312–L1330](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/libslic3r/TriangleMesh.cpp#L1312-L1330); [GLGizmoCut.cpp L2351–L2352](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/slic3r/GUI/Gizmos/GLGizmoCut.cpp#L2351-L2352)
- **Connector tolerance sliders** run from 0 to 0.5 × a "mean size". Elsewhere in the gizmo, the mean size is (X + Y + Z)/30 of the object's bounding box; I assume the slider uses the same value. (source code) — [GLGizmoCut.cpp L573–L614, L688–L691](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/slic3r/GUI/Gizmos/GLGizmoCut.cpp#L573-L614)
- **Dovetail ("groove") defaults:**
  - depth = max(1 mm, 0.5 × (X+Y+Z)/30), and width = 4 × depth;
  - flap angle 60° (range 30–120°) and groove angle 0° (range 0–15°);
  - depth and width tolerance 0.1 mm each, with the tolerance slider capped at min(0.3 × value, 1.5 mm);
  - the tolerance is applied by shifting the cut planes of the middle (tongue) part.

  (source code) — [GLGizmoCut.cpp L1786–L1791, L2519–L2525, L2714–L2717](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/slic3r/GUI/Gizmos/GLGizmoCut.cpp#L1786-L1791); [CutUtils.hpp L42–L53](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/libslic3r/CutUtils.hpp#L42-L53); [CutUtils.cpp L612–L625](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/libslic3r/CutUtils.cpp#L612-L625)
- **OrcaSlicer `main`** has the same connector defaults: depth 3, size 2.5, depth tolerance 0.1, size tolerance 0, snap 0.15/0.3. Its groove tolerances are also 0.1/0.1. (source code) — [OrcaSlicer GLGizmoCut.hpp L147–L159](https://github.com/SoftFever/OrcaSlicer/blob/main/src/slic3r/GUI/Gizmos/GLGizmoCut.hpp#L147-L159); [OrcaSlicer CutUtils.hpp L52–L53](https://github.com/SoftFever/OrcaSlicer/blob/main/src/libslic3r/CutUtils.hpp#L52-L53)

#### Bambu Studio
- **Documentation.** The official wiki describes the Plug, Dowel and Snap connectors. A Shopify-hosted copy of the cut-tool guide lists two modes, "Planar" and "Dovetail". Dovetail adds mortise-and-tenon shapes with adjustable Depth, Width, Flap Angle and Groove Angle. (search snippets; the wiki returned HTTP 402 when fetched) — [Bambu wiki: cut tool](https://wiki.bambulab.com/en/software/bambu-studio/cut-tool); [Cut_Tool.pdf](https://cdn.shopify.com/s/files/1/0224/5205/files/Cut_Tool.pdf)
- **Defaults (master).** Connector depth 3 and size 2.5. Both tolerances equal `CUT_TOLERANCE = 0.1f`. Snap space is 0.3 and bulge 0.15. (source code) — [GLGizmoAdvancedCut.hpp L190–L197](https://github.com/bambulab/BambuStudio/blob/master/src/slic3r/GUI/Gizmos/GLGizmoAdvancedCut.hpp#L190-L197); [CutUtils.hpp L63](https://github.com/bambulab/BambuStudio/blob/master/src/libslic3r/CutUtils.hpp#L63)
- **Default clearance.** Bambu passes `m_connector_size_tolerance` straight in as the radius tolerance, where Prusa halves it. Since `apply_tolerance` adds it to the hole radius, the default Bambu hole is 0.2 mm larger in diameter than the plug and 0.1 mm deeper. The tolerance slider goes to 2 mm. (source code) — [GLGizmoAdvancedCut.cpp L2141, L3471](https://github.com/bambulab/BambuStudio/blob/master/src/slic3r/GUI/Gizmos/GLGizmoAdvancedCut.cpp#L2141); [Bambu CutUtils.cpp L25–L45](https://github.com/bambulab/BambuStudio/blob/master/src/libslic3r/CutUtils.cpp#L25-L45)
- **Groove.** Same initialisation formula as Prusa (depth = max(1, 0.5 × mean size), width = 4 × depth, flaps π/3, angle 0). Groove depth and width tolerance are `CUT_TOLERANCE` (0.1 mm). (source code) — [GLGizmoAdvancedCut.cpp L482–L487, L2706–L2709](https://github.com/bambulab/BambuStudio/blob/master/src/slic3r/GUI/Gizmos/GLGizmoAdvancedCut.cpp#L2706-L2709)
- **Dowel objects** have their rotation reset to zero, as in Prusa. (source code) — [Bambu CutUtils.cpp L208](https://github.com/bambulab/BambuStudio/blob/master/src/libslic3r/CutUtils.cpp#L208)
- **"Thread" connector.** Bambu master lists a fourth type, "Thread", and forces its shape to circle. I did not find it in the documentation I could reach, so it may be unreleased. (source code) — [GLGizmoAdvancedCut.cpp L2017, L3245–L3276](https://github.com/bambulab/BambuStudio/blob/master/src/slic3r/GUI/Gizmos/GLGizmoAdvancedCut.cpp#L2017)
- **Forum reports:**
  - Users must select "dowel", not "plug", to get separate pins. (search snippet) — [Bambu forum](https://forum.bambulab.com/t/don-t-know-how-to-setup-connectors-in-bambu-studio/35745)
  - Parts cut with connectors sometimes refuse later edits; the workaround is "Export as one STL" and reimport. (search snippet) — [Bambu forum](https://forum.bambulab.com/t/cant-move-or-merge-primitive-to-a-cut-part-with-connectors/257084)

#### Automatic partitioning research
- **Chopper (Luo, Baran, Rusinkiewicz, Matusik, SIGGRAPH Asia 2012)** — [Chopper paper](https://gfx.cs.princeton.edu/pubs/Luo_2012_CPM/chopper.pdf)
  - **Goals:** printability (fits the volume), assemblability, efficiency (few, not tiny, parts), connector feasibility, structural soundness (no thin slivers; seams away from high stress) and aesthetics (unobtrusive seams that follow the model's symmetry).
  - **Search:**
    - Cuts are restricted to planes in a BSP tree. This guarantees fit by recursing until every part fits, and assemblability by reversing the cut order.
    - Beam search with width b = 4. Each step cuts the largest part.
    - Candidate normals are 129 uniform directions (a thrice-subdivided octahedron) plus the part's OBB axes. Offsets are sampled every 0.5 cm.
    - A near-duplicate BSP is discarded if its RMS distance is under 0.1 × the printing-volume diagonal.
    - Backtracking did not beat greedy search.
  - **Objectives and weights:**
    - Part count: the number of print volumes that tile each part's minimal OBB (α_part = 1).
    - Utilization: 1 − V_P/(Θ·V) (α_util = 0.05).
    - Connector feasibility (α_connector = 1): every connected component of every cut must host at least one connector. It scores the convex-hull area of feasible connector sites against the component area, clamped at T_c = 10.
    - Fragility (α_fragility = 1): a cut is infeasible if a surface whose normal is nearly parallel to the cut normal (n_p·n > 0.95) lies closer than 1.5 × the connector diameter to the plane.
    - Seam cost (α_seam = 0.1): ambient-occlusion-weighted seam length, or user-painted regions.
    - Symmetry (α_symmetry = 0.25).
    - Optional FEA structural term: integrated tension and shear on the cut, with compression ignored.
  - **Connectors:**
    - "Pentagonal prisms, with a male prism extruding from the surface of one part and fitting into a female prism on another part", which prevents rotation. "Supporting glue would be strictly easier."
    - "Several connectors in a straight line are not as robust as the same number of connectors spread out in 2D."
    - "Having too many connectors can make the part hard to clean."
    - Placement is by simulated annealing. Each connector "covers" radius r_C = 20 × the connector radius, clamped to ≤ 0.5·√(component area), so connectors are spaced roughly r_C apart. The run is 15,000 zero-temperature iterations plus 300,000 annealing iterations.
  - **Printers:**
    - In 2012, volumes ranged from 10 × 10 × 10 cm to 50 × 40 × 20 cm.
    - Parts printed on a Fortus 400mc and an Objet Connex500 fit together reasonably well.
    - A Bits from Bytes BFB-3000 distorted, so the volume was reduced. Makerbot Thing-O-Matic parts were unusable.
  - **User study:** Chopper found a 5-part partition in 139 s, while six humans needed 6–9 parts and 252–728 s.
  - **Limitations:** planar cuts only. Non-planar cuts, partitioning for hollow printing and minimising support were left as future work.
- **Dapper (Chen et al., SIGGRAPH Asia 2015)** — [Dapper paper](https://www.cs.utexas.edu/~huangqx/Chen15SiggA.pdf)
  - Combines decomposition with packing, "to minimize support material, build time, and assembly cost". For FDM, the main objective is to minimise the overhang volume that needs support.
  - "As the parts must be glued or locked up by connectors…, a low part count is preferred to reduce excessive seams, lower assembly cost, and improve integrity."
  - Uses pyramidal primitives: terrain-like shapes with a flat base, "printing-friendly, since no support material is needed to print them upright", and closed under vertical and horizontal cuts.
  - Works on voxelised pyramidal polycubes with axis-aligned cuts, rotated only in 90° steps, using a bounded beam search plus local refinement.
- **PackMerger (Vanek et al., CGF 2014)**, as described by the Dapper authors: it converts the object into shells and works on tetrahedralised input, "possibly leading to uneven gluing boundaries". It is bottom-up (over-segment, then merge and pack) and searches arbitrary rotations. — [Dapper paper](https://www.cs.utexas.edu/~huangqx/Chen15SiggA.pdf). Reported savings are 5–30% printing time and 15–65% support material. (search snippet) — [PackMerger paper](https://www.cs.purdue.edu/homes/bbenes/papers/Vanek14CGF.pdf)
- **Hu et al. 2014 (approximate pyramidal decomposition):** decomposes a model into a few approximately pyramidal parts for low-cost FDM printing. — [Dapper paper](https://www.cs.utexas.edu/~huangqx/Chen15SiggA.pdf)

  Karasik et al. argue that the pyramidal restriction "leads to a higher number of subparts than needed as existing printers are capable of printing protrusions with a slope up to 150°". — [Karasik et al.](https://www.cs.huji.ac.il/~raananf/projects/3dpart/3DPrinting.pdf)
- **Karasik, Fattal, Werman, "Object Partitioning for Support-Free 3D-Printing" (Eurographics 2019)** — [paper](https://www.cs.huji.ac.il/~raananf/projects/3dpart/3DPrinting.pdf)
  - Recursive cutting planes proposed by shape analysis (base extraction, tip extraction, T-junction splitting), with a stochastic search that minimises the number of parts.
  - Printability uses two conditions:
    - The critical protrusion angle (CPA, θ_crit): every face must form an inner angle below θ_crit with the base plane. Consumer FDM printers "can sustain up to θ_crit = 150°", and the authors printed successfully at 150° (Printrbot Simple Metal, E3D v6, PLA at 185 °C, 0.4 mm nozzle). Pyramidal decomposition equals θ_crit = 90°.
    - The supporting-face (SF) condition: "every vertex or edge belonging to a face, pointing towards the base, must have support from below".
  - The authors prove the two conditions are necessary and sufficient.
  - Example: cutting a hand model with one plane gave a cleaner surface, a 20 min shorter print and 70 cm less filament than printing it with supports.
  - Related work they summarise:
    - Song et al. 2015: interlocking parts that need no glue and allow repeated assembly.
    - Wei et al. 2018: skeleton-based cuts for shell models.
    - Yu et al. 2017: randomized genetic BSP that minimises overhang area and cut count, so some support may remain.
    - Demir et al. 2018: near-convex parts, which gives too many parts.
- **Filoscia et al., "Optimizing Object Decomposition to Reduce Visual Artifacts in 3D Printing" (CGF 2020).** Uses non-planar cuts that follow the object's shape. It optimises the trade-off between supports and cuts, and favours occluded surface regions for both. (abstract/search snippet) — [ISTI-CNR page](https://vcg.isti.cnr.it/publication/2020/FAGMCC20)
- **Jadoon et al. 2018 (IEEE CG&A).** An interactive tool built on Chopper, adding no-go region painting, cutting-plane specification and part reunion. (search snippet) — [TU Delft record](https://research.tudelft.nl/en/publications/interactive-partitioning-of-3d-models-into-printable-parts)
- **Disney patent US10025882.** Recursive BSP partitioning, connectors placed after all parts fit, and cuts that minimise seam saliency while maximising structural soundness. (search snippet) — [Google Patents](https://patents.google.com/patent/US10025882)

### Inferences
- **Don't copy the slicer defaults for RC parts.** The 2.5 mm × 3 mm connectors and 0 or 0.1 mm clearance suit small display prints. Hubs says printed pins under 5 mm print as perimeters only and are weak (question 2). A part generator should size connectors from the cut cross-section and wall thickness, and expose clearance as a printer calibration value. The slicers use a fixed constant and never adapt it to material or printer.
- **Plug placement works against support-free printing.** The default plug sits on the lower part's cut face. Printed in its original orientation, that part grows the plug upward as a vertical boss, which is weak across layers. In dowel mode, both halves go cut face down with vertical round holes. However, the generated dowel has its rotation reset, so it stands on end: rotate it to lie down before slicing. The dowel orientation is read from code (rotation zeroed on a Z-axis prism), not stated in the documentation.
- **Map the 45° rule onto Karasik's conditions.** "Overhang ≤ 45° from vertical" is CPA θ_crit = 135°. The SF condition must be added: no downward-pointing vertex or edge without material below it, i.e. no local minima in mid-air. A piece is support-free in an orientation if both hold. Bed-contact faces and bridges of ≤ 5 mm with two anchors are allowed (Hubs, question 4).
- **Proposed SolidCraft algorithm** (Chopper-style, with support-free and RC terms):
  1. Build the envelope: 256 mm minus a margin per side. A Gridfinity tool recommends 250 mm usable on 256 mm Bambu beds (question 2).
  2. Candidate planes: the body's OBB and symmetry axes plus about 30–130 uniform normals. Use 5 mm offsets, matching Chopper's 0.5 cm.
  3. Hard rejects:
     - any piece too big in every allowed orientation;
     - any cut cross-section component that cannot host at least 2 connectors with edge margin;
     - fragility: a surface nearly parallel to the plane (n·n_p > 0.95) closer than 1.5 × the connector diameter;
     - a cut through a user no-cut zone, such as a bearing seat, screw boss, hinge line or axle.
  4. Score: part count, utilisation, seam visibility (penalise visible top and side surfaces, reward undersides, insides and panel lines), symmetry, and a support-free penalty from the best orientation's non-printable face area.
  5. Search: beam search with b = 4, always cutting the largest part.
  6. Connectors: place them last (Chopper), then build the joint geometry with `solid.combine` cut plus `offset` = radial clearance, and chamfer the cut-face edges.
  7. Output: pieces and pins as components, each laid on its bed face, with assembly numbering.

### Gaps
- The Bambu wiki cut-tool page (HTTP 402) and an All3DP article on Bambu Lab research into AI model splitting (HTTP 403) could not be read. Bambu's values come from `master` source, and the released version may differ.
- A third-party guide reportedly says a groove angle of about 10° makes the parts slide in one direction only. I saw this only in a search summary and could not tie it to a page, so it is unverified.
- The Chopper paper gives no connector clearance in mm.
- The OrcaSlicer wiki cut page was not fetched; Orca values are from source only.
- PrusaSlicer's "Auto" connector mode exists in source, but I did not find what it does or whether it is exposed.
- PackMerger's savings figures are from a search snippet only.

## 2. Joint types for seams: geometry, FDM clearances, how many and where

### Takeaway
The default seam joint should be dowels: holes in both halves and separate pins. With each half printed cut face down, the holes are vertical and round. Pins printed lying down, or steel or filament pins, take shear across the strands. Other joints by use:
- Flat plates: vertical jigsaw or dovetail edges.
- Load-bearing or serviceable seams: screw laps or flanges with inserts or nut traps.
- Removable covers: magnets.
- Permanent seams: glue.

Sourced slip clearances cluster at 0.1–0.25 mm per side (0.2–0.5 mm on the diameter). Every source says to calibrate with a test coupon. Chopper's rules for count and placement:
- at least one connector per cross-section component;
- connectors spread in 2D, not in a line;
- spacing about 20 × the connector radius;
- no more than needed.

### Cited Findings

#### Clearances and fits (FDM)
- **Slicer defaults** (question 1): Bambu leaves 0.1 mm per side on the hole radius and 0.1 mm extra depth. Prusa and Orca leave 0 on the diameter and 0.1 mm depth; dovetail tolerances are 0.1 mm on depth and width in all three. — [Bambu CutUtils.hpp](https://github.com/bambulab/BambuStudio/blob/master/src/libslic3r/CutUtils.hpp#L63); [Prusa GLGizmoCut.hpp](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/slic3r/GUI/Gizmos/GLGizmoCut.hpp#L139-L144)
- **BOSL2 joiners:**
  - `snap_pin()` defaults to clearance 0.2.
  - `rabbit_clip()` defaults to compression 0.1 and clearance 0.1, and advises a socket deeper than the clip ("try 0.4 mm").
  - Dovetail `$slop` adds clearance "on each of the three sides" of the female.

  — [BOSL2 joiners.scad](https://github.com/BelfrySCAD/BOSL2/wiki/joiners.scad)
- **BOSL2 partitions:** `$slop` "should probably be smaller than 0.2". The examples use `offset=-0.5` for a clearance band and `$slop = 0.2` with `offset(r=-$slop)`. — [BOSL2 partitions.scad](https://github.com/BelfrySCAD/BOSL2/wiki/partitions.scad)
- **University of Melbourne (MSD) knowledge base:** aligning pins "typically have a tolerance of 0.5mm", and "around a 0.25mm gap will do". — [Unimelb: split models](https://ms-kb.msd.unimelb.edu.au/next-lab/3d-printing/key-techniques/split-models-rhino-3d-and-physical-joining)
- **Hubs:** vertical holes print undersized, so print them undersized and drill to final size where accuracy matters. — [Hubs: designing for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)
- **Project fit classes** (project notes; inference by the earlier researcher). All are diametral and apply on top of a printer hole compensation `hole_comp` (default 0.2 mm). `structure_printing.md` in `research_notes/Printable RC vehicle mechanics/`.

  | Fit | Allowance on d |
  |---|---|
  | Press (steel pin or dowel) | −0.10 to 0.00, with a 0.5 × 45° lead-in |
  | Snug | +0.10 to +0.20 |
  | Sliding | +0.30 to +0.40 |
  | Loose | +0.50 to +0.60 |

#### Dowels and pins
- **Separate pins.** Prusa and Bambu dowels are separate objects with holes in both halves. — [Prusa KB: Cut tool](https://help.prusa3d.com/article/cut-tool_1779)
- **Pin size (Hubs).** "Pins under 5mm print perimeter-only, creating a weak joint". For pins under 5 mm, add a base fillet, or for critical functions put an off-the-shelf pin in a drilled hole. — [Hubs: designing for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)
- **Pin orientation (Hubs).** FDM tensile strength in XY "is typically 4 to 5 times higher than in the Z direction". For pins and bolts, "a horizontal orientation ensures the shear force has to cut across thousands of solid plastic strands". — [Hubs: part orientation](https://www.hubs.com/knowledge-base/how-does-part-orientation-affect-3d-print/)
- **Printable pins (BOSL2).** Snap pins "have flat sides so they can be printed" and by default lie "flat side down on the xy plane". Fins "may help when printing tip up". — [BOSL2 joiners.scad](https://github.com/BelfrySCAD/BOSL2/wiki/joiners.scad)

  BOSL2 snap-pin presets (mm):

  | Preset | Length | Diameter | Snap | Nub depth | Thickness | Preload |
  |---|---|---|---|---|---|---|
  | tiny | 4 | 2.5 | 0.25 | 0.9 | 0.8 | 0.10 |
  | small | 6 | 3.2 | 0.40 | 1.2 | 1.0 | 0.16 |
  | medium | 8 | 4.6 | 0.45 | 1.5 | 1.4 | 0.20 |
  | standard/large | 10.8 | 7 | 0.50 | 1.8 | 1.8 | 0.20 |
- **Filament pins.** Short pieces of filament can serve as alignment dowels, placed vertically or horizontally. The connection is "not a strong connection" and is for alignment only. — [Unimelb](https://ms-kb.msd.unimelb.edu.au/next-lab/3d-printing/key-techniques/split-models-rhino-3d-and-physical-joining)
- **Printed or bought pins.** Pins can be printed or bought. A tight fit needs a printer that reproduces small diameters, and thin parts may be too thin for strong pins. — [DigiKey Maker.io: split and join large prints](https://www.digikey.com/en/maker/blogs/2024/how-to-split-and-join-large-3d-prints)
- **SuperSlicer wiki.** Pin holes must be "slightly larger" than the pins, depending on the printer. Printed pins may need supports unless the object can stay upright. (search snippet) — [SuperSlicer wiki: pins & holes](https://github.com/supermerill/SuperSlicer/wiki/Splitting-an-object-with-pins-&-holes)
- **Steel pins in earlier project notes.** Use steel cross pins (dowels, M3 screw shanks, 2–3 mm rod); keep filament pins for light or display parts. (project notes, `drivetrain.md`)

#### Plug and key connectors; snaps
- **Integral plugs.** Prusa and Bambu plugs are one-piece and protrude from one cut face (question 1). Chopper used pentagonal-prism male/female keys so the parts cannot rotate. — [Chopper](https://gfx.cs.princeton.edu/pubs/Luo_2012_CPM/chopper.pdf)
- **Prusa snap.** A split pin that bulges to 1.15 r at mid-height and tapers to 0.5 r at the tip. Its socket is a plain cylinder of radius r, so it holds by compression rather than a true undercut (inferred from source). — [TriangleMesh.cpp](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/libslic3r/TriangleMesh.cpp#L1312-L1330); [CutUtils.cpp](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/libslic3r/CutUtils.cpp#L108-L121)
- **BOSL2 `rabbit_clip()`** has types pin, socket, male, female and double. Clips and sockets extend 0.02 below their base. — [BOSL2 joiners.scad](https://github.com/BelfrySCAD/BOSL2/wiki/joiners.scad)
- **LuBan** splits a model "into multiple pieces with interlocking keys for later assembly". — [Make: LuBan](https://makezine.com/article/maker-news/luban-helps-you-make-big-stuff-with-your-3d-printer-or-laser/)

#### Dovetails, tongue and groove
- **BOSL2 `dovetail()`:**
  - `slope` defaults to 6, i.e. 1:6 (`angle` is the alternative).
  - Options are `taper`/`back_width`, `chamfer`, `radius`, `round`, `extra` = 0.01 and `entry_slot_length` = 0.
  - Female `$slop` applies on three sides.
- **BOSL2 `half_joiner()`/`joiner()`:** l = 20/40, w = 10, base = 10, ang = 30, with an optional `screwsize` screw hole.

  — [BOSL2 joiners.scad](https://github.com/BelfrySCAD/BOSL2/wiki/joiners.scad)
- **Slicer dovetail defaults** (question 1): depth = max(1 mm, (X+Y+Z)/60), width = 4 × depth, flap angle 60° (30–120°), groove angle 0–15°, and 0.1 mm depth and width tolerance. For example, a 300 × 200 × 100 mm part gets a 10 mm deep, 40 mm wide dovetail (calculated). — [GLGizmoCut.cpp](https://github.com/prusa3d/PrusaSlicer/blob/version_2.9.0/src/slic3r/GUI/Gizmos/GLGizmoCut.cpp#L1786-L1791)
- **Interlocking joints in general (DigiKey).** They slide together and lock in one orientation, give better strength and often need no glue, so the parts can be taken apart. Because the surface is no longer flat, "support structures are often needed". They also need an accurate printer, with "material shrinkage during cooling" allowed for. — [DigiKey Maker.io](https://www.digikey.com/en/maker/blogs/2024/how-to-split-and-join-large-3d-prints)

#### Jigsaw and puzzle edges for flat plates
- **BOSL2 cut patterns** (question 3) include jigsaw, dovetail, hammerhead, finger, comb, sawtooth and others. Pieces are scaled with `pattern_size` and repeated to fill `cut_width`; a negative `offset` gives clearance. — [BOSL2 partitions.scad](https://github.com/BelfrySCAD/BOSL2/wiki/partitions.scad)
- **GridFlock (Gridfinity baseplate generator).** It splits plates that are too big for the bed. Its "intersection" puzzle connectors are easy to print but "can sometimes lead to gaps"; "edge" connectors fit more accurately but are harder to print and use more filament. (search snippet) — [GridFlock](https://github.com/yawkat/gridflock)
- **CLICKbase.** Small printed clips join the plates, with "2 or 3 clips, one at each end … (and maybe one in the middle)", and seating them needs firm pressure. (search snippet) — [Printables CLICKbase](https://www.printables.com/model/982173-clickbase-a-no-magnet-latching-gridfinity-baseplat)
- **Auto-split drawer baseplate.** Tiles are joined with bottom X-connectors. It lists 256 mm usable on Bambu X1/P1P/P1S and recommends 250 mm. (search snippet) — [MakerWorld 2246126](https://makerworld.com/en/models/2246126-parametric-gridfinity-drawer-baseplate-auto-split)

#### Lap, scarf and butt joints with adhesive
- **Flat butt joint (DigiKey).** It needs glue, is the weakest option, has no keying and cannot be taken apart. — [DigiKey Maker.io](https://www.digikey.com/en/maker/blogs/2024/how-to-split-and-join-large-3d-prints)
- **ULTEM 9085 (Bürenhaus et al. 2019).** Of six bond designs, the best results came from the scarf and the finger joint. (search snippet) — [Welding in the World](https://link.springer.com/doi/10.1007/s40194-019-00810-4)
- **ABS (Spaggiari and Favali).** Single-lap and joggle joints failed in the printed substrate, so scarf joints were used to force failure in the adhesive. (search snippet) — [Emerald RPJ](https://www.emerald.com/insight/content/doi/10.1108/RPJ-09-2021-0259/full/html)
- **PLA stepped-lap (Khosravani et al. 2023).** Damage in bonded PLA joints starts in the overlap from peel stress; stepped-lap geometries were compared with single-lap. (search snippet) — [DOAJ record](https://doaj.org/article/3b93bab9681747d4ad1d3b6367be65af)
- **Scarf joints in ABS, PETG and PLA (Ribeiro et al. 2025).** With Araldite 2015 and Sikaforce 7752, PLA with Araldite 2015 gave the best strength and stiffness, and Sikaforce gave more energy absorption. Hiremath et al. are cited for 0° raster orientation giving the highest scarf-joint load. (search snippet; HTTP 403 when fetched) — [MDPI JMMP 9(4):115](https://www.mdpi.com/2504-4494/9/4/115)

#### Bolted flanges, inserts and nut traps
- **Screws and nuts (DigiKey).** The simplest method is matching holes with a bolt and nut. Modelled threads need an accurate printer. For screws "smaller than M6", tap threads into a slightly undersized bore, and keep walls round bores thick enough not to break. — [DigiKey Maker.io](https://www.digikey.com/en/maker/blogs/2024/how-to-split-and-join-large-3d-prints)
- **Embedding hardware.** PrusaSlicer's Pause Print can "embed nuts, magnets, or other material right into your prints". — [Prusa blog: gluing and joining](https://blog.prusa3d.com/the-ultimate-guide-to-gluing-and-joining-3d-prints_44908/)
- **Earlier project note.** A chassis generator "should split parts at a bed-size parameter with screw-joined laps". (project notes, `hobby_rc_projects.md`)

#### Magnets
- **Use (DigiKey).** Heat-melt small magnets into the parts. They suit prints that should show no screws or holes, and removable access flaps. — [DigiKey Maker.io](https://www.digikey.com/en/maker/blogs/2024/how-to-split-and-join-large-3d-prints)
- **Pockets (Pantheon Design wiki).**
  - Oversize the pocket by 0.25 mm and add grip nubs of at least 0.5 mm.
  - Put the pocket top on a whole layer.
  - Pause there and press the magnet fully below the top layer, or the nozzle can be damaged.

  (search snippet) — [Pantheon Design](https://pantheondesign.atlassian.net/wiki/spaces/docs/pages/10813526/Embedding+Magnets+in+a+Part)
- **Depth and gauges (MakerWorld).** Make the pocket depth a multiple of the layer height and watch until two layers cover the magnet. A depth gauge uses ±0.1 and ±0.2 mm offsets. (search snippet) — [MakerWorld post](https://makerworld.com/en/community/post/968465)

#### Count and placement
- **Chopper's rules:**
  - Each connected component of each cut gets at least one connector.
  - Spread connectors in 2D; a line is weaker.
  - Spacing about r_C = 20 × the connector radius, clamped to ≤ 0.5·√(component area).
  - No connector closer than 1.5 × its diameter to a surface parallel to the cut (fragility).
  - Too many connectors make parts hard to clean.

  — [Chopper](https://gfx.cs.princeton.edu/pubs/Luo_2012_CPM/chopper.pdf)
- **Bed Fit Splitter (Blender).** Settings are dowel diameter, socket depth, clearance (extra socket radius), dowels per joint and minimum wall around a socket. It has Tight, Standard and Loose presets. A joint with no room for a dowel produces a warning to glue it instead. — [Bed Fit Splitter docs](https://superhivemarket.com/products/bed-fit-splitter/docs)
- **Earlier project note.** Add 2–3 alignment pins per split, printed or steel. (project notes, `structure_printing.md`)

### Inferences
Proposed joint catalogue for the plugin (my proposal, built on the sources above). Clearances are diametral, on top of `hole_comp`.

| Joint | Use | Geometry (proposed defaults) | Clearance | Print orientation |
|---|---|---|---|---|
| Printed dowel, separate | Default alignment and shear | d = 5 mm (range 4–8; ≥ 5 per Hubs). Engagement e = 1.5·d per side (BOSL2 snap pins are about 1.5–1.9 × d long overall). Pin length 2e − 0.4. Profile: round with two flats at 0.15·d or an octagon. 0.5 × 45° end chamfers. | Hole d + 0.2 (slip or glue fit), depth e + 0.3 | Pins lie on a flat. Holes vertical, with both halves cut face down. |
| Steel dowel | High shear or repeated assembly | Ø3/4/5/6, length 2e | Press: −0.10 to 0.00 (project fit table), or d + 0.1 glued | Holes vertical |
| Filament pin (1.75 mm) | Alignment only (shells, display) | e ≥ 4 mm | Hole ≈ 1.95 mm (1.75 + 0.2) | Holes vertical |
| Non-round integral key (square, hex or pentagon prism, Chopper-style) | One face must stay clean, or no room for a separate pin | Key height ≤ 1 × width | 0.1 per side (Bambu default) | Key grows vertically, so it is weak in Z: alignment only |
| Sliding dovetail | Rails, plates, removable modules | Flank 1:6 (BOSL2) or 30° from the normal (Prusa's 60° flaps) | 0.1–0.2 per side (`$slop`) | Slide axis vertical (profile in XY), or each half printed tongue or groove up (question 4) |
| Jigsaw or dovetail edge | Flat plates printed flat | BOSL2 `jigsaw`/`dovetail`. Tab neck ≥ 3 line widths (≈ 1.4 mm); pattern size 10–20 mm | `offset` −0.1 per side | Plates flat; the joint walls are vertical, so no overhang |
| Half-lap or splice plate with screws | Load-bearing chassis seams, serviceable | Overlap ≥ 3 × plate thickness; ≥ 2 screws per seam. For insert and nut-trap sizes see the fastener notes. | Clearance holes per the fastener notes | Each plate printed with its thinned step facing up |
| Magnets | Removable covers and bodies | Disc pockets on layer boundaries | +0.25 with nubs (Pantheon) | Pause-and-insert, or glued in from the open side |
| Butt plus glue | Cosmetic shells | Add keys or splice tabs for alignment | — | Cut face down |

Placement rules (inference from Chopper plus wall rules):
- At least 2 connectors per cross-section component, so a round pin cannot act as a pivot; 1 is enough only with a non-round key.
- Spacing of about 10 × pin diameter, e.g. 50 mm for 5 mm pins, which is Chopper's r_C.
- Hole edge at least max(d, 2 perimeters + 1 mm) from the cut outline.
- Not collinear when the section allows.
- Holes kept out of screw bosses and bearing seats.
- Where the section is a thin shell wall (1.2–2 mm), dowels don't fit. Add internal lands (local pads at least 3·d wide) or separate glued splice tabs across the seam, as fuselage "joining tabs" do (question 5).

### Gaps
- I found no FDM-specific source for bowtie (butterfly) keys. CLICKbase-style clips (search snippet) are the closest flat-plate analogue.
- Snap-fit hook design (allowable strain for PLA, PETG and ASA, hook geometry) was not researched here; check the fastener notes.
- No source gave steel-dowel hole sizes for printed parts (ISO 2338/8734). The press-fit row comes from the project's own fit table, not a measured study.
- The 0.15–0.25 mm clearance range and "increase clearance by 0.05–0.1 mm if too tight" appeared in search summaries without a clearly attributable page.
- Scarf and lap strength numbers (MPa, angles) for PLA, PETG and ASA could not be read: MDPI returned 403 and the other papers were seen only as snippets.

## 3. OpenSCAD BOSL2 `partition()` / `partition_mask()` and other split tools

### Takeaway
BOSL2 has deprecated `partition()`, `partition_mask()` and `partition_cut_mask()`. Their replacements are:
- `back_half()`;
- `half_of()` and its wrappers, which take a `pattern`;
- `half_mask()`;
- `partition_path()`.

These cut with a 2D profile. The named sections are flat, sawtooth, square, triangle, halfsine, semicircle, sinewave, comb, finger, dovetail, hammerhead and jigsaw. Sections are resized, repeated, flipped, skewed or pinched, and a negative `offset` (or `$slop`) gives clearance. Other tools that split to fit the bed include Blender add-ons (Bed Fit Splitter), Rhino Boolean splits, LuBan, Model Splitter and Hi3D. All add pins or keys, with clearance left to the user.

### Cited Findings
All BOSL2 items are from [BOSL2 partitions.scad](https://github.com/BelfrySCAD/BOSL2/wiki/partitions.scad) unless marked otherwise.
- **Deprecated API** (defaults as documented):
  - `partition(size, spread=10, cutsize=10, cutpath="jigsaw", gap=0, spin=0, $slop)` is deprecated; use `back_half()`. `$idx` is 0 on the back part and 1 on the front.
  - `partition_mask(l, w, h, cutsize, cutpath, gap=0, cutpath_centered=true, inverse, $slop, spin=0, orient=UP)` is deprecated; use `half_mask()`. `inverse` makes the mating mask, and `cutpath` can be a named path or a 2D path (X 0–1, Y −0.5–0.5).
  - `partition_cut_mask(l, cutsize=10, cutpath="jigsaw", gap=0, …)` is deprecated; use `partition_path()`. Here `$slop` "should probably be smaller than 0.2".
  - `gap` means "empty gaps between cutpath iterations".
- **`half_of()`** and the wrappers `left_half`, `right_half`, `front_half`, `back_half`, `bottom_half` and `top_half`:
  - `v` is the normal or an `[A,B,C,D]` plane, `cp` the origin, and `s` = 100 the mask size.
  - `pattern`, `pattern_size`/`pattern_width`, `repeat` (`"odd"`/`"even"`/`"any"` with `cut_width`, else a count) and `cut_angle`.
  - `flip` = false/true/`"both"`, with `spread` = H + 2·max(offset, 0) + max(1, 0.1·H).
  - `offset`: "negative shrinks for clearance".
- **`half_mask()`:** size 100; `planar`; and the same pattern, repeat, flip and offset options. A negative `offset` "provides clearance", and with `flip="both"` it "removes the border between two cut parts". Example 9 uses `offset=-0.5`.
- **`partition_path()`:** `pattern`, `pattern_size`, `pattern_width`, `repeat`, `cut_width`, `length`, `path` (to follow a curve, e.g. an `arc()`), `y` (closure), `width` = 1, `seglen` = 25 and `segwidth` = 25.
  - Modifiers: `"jigsaw 3x"` (copies) and `"jigsaw 20x30"` (width × height); `xflip` and `yflip`; `addflip`/`wave`; `skew:15`; `pinch:33` or `pinch:33%` (range 0–200); and `pinch:20deg` (walls angled inward; negative flares outward).
  - A number or `"flat 30"` adds a flat section. Example 27 uses `offset(r=-$slop)` with `$slop = 0.2`.
- **BOSL2 joiners** (question 2): `dovetail()`, `snap_pin()`/`snap_pin_socket()`, `rabbit_clip()` and `half_joiner()`/`joiner()`, each with clearance options. — [BOSL2 joiners.scad](https://github.com/BelfrySCAD/BOSL2/wiki/joiners.scad)
- **Bed Fit Splitter (Blender add-on):** — [Bed Fit Splitter docs](https://superhivemarket.com/products/bed-fit-splitter/docs)
  - Bed presets or manual Bed X/Y and max height, plus a safety margin on every side.
  - "Preview Cuts" shows the cuts and the part count. Cut-offset sliders shift the cuts, limited so the end parts still fit.
  - Dowel settings as in question 2. Exports one STL per part plus dowel plates, and a `print_plan.txt` with numbering and assembly order.
  - Re-split always starts from the hidden original.
- **Rhino (Unimelb).** Use `BooleanSplit` (NURBS) or `MeshBooleanSplit` (meshes, which can split along curves). Avoid `MeshSplit`/`MeshTrim`, which leave open meshes. Pins and sockets are made with `BooleanUnion` and `BooleanDifference`. — [Unimelb](https://ms-kb.msd.unimelb.edu.au/next-lab/3d-printing/key-techniques/split-models-rhino-3d-and-physical-joining)
- **LuBan.** Interlocking keys and hollowing; a licence is needed to export. — [Make:](https://makezine.com/article/maker-news/luban-helps-you-make-big-stuff-with-your-3d-printer-or-laser/)

  A 2019 review adds: a split editor with cutting planes, automatic detection of "residual" pieces, part numbering and an assembly sequence, and a US$400 licence. (search snippet) — [Fabbaloo 2019](https://www.fabbaloo.com/blog/2019/5/23/luban-3d-printing-very-large-objects)
- **Model Splitter.** Lists pins, loose tenons, push-fit joints or magnet holes at each cut. (search snippet) — [Snapcraft: Model Splitter](https://snapcraft.io/model-splitter)
- **Hi3D "split to print".** Divides character models, seals the meshes, adds connectors and arranges the pieces on the plate. (search snippet) — [All3DP on Hi3D](https://all3dp.com/4/we-used-hi3ds-split-to-print-beta-to-turn-an-ai-model-into-printable-parts-heres-how-it-went/)

### Inferences
- **Flat plates.** BOSL2's model matches SolidCraft's tools. Sketch a 2D cut path in the plate's plane (`"jigsaw"`, `"dovetail"` or `"hammerhead"`, sized by `cutsize` and repeated across the cut width), extrude it through the thickness, and split the body with it (`solid.split_body` by a sketch line). Then give each side a clearance with an inward offset of 0.1 mm per side (`solid.combine` cut with `offset`, or offsetting the sketch). Because the joint walls are vertical, both pieces print flat with no overhang.
- **Locking in one direction.** BOSL2's `pinch:Ndeg` modifier and the slicers' 0–15° groove angle both taper the joint so it locks one way. A taper of 10–15° stays well inside the 45° overhang limit.
- **What to copy from the tools.** Copy the safety-margin envelope, "preview cuts and part count" before committing, re-splitting from the original body, numbered parts with an assembly order, and a "glue only" warning where a joint has no room.

### Gaps
- Meshmixer's Plane Cut was not researched; Meshmixer is discontinued. From memory and unverified: Edit → Plane Cut with a "slice, keep both" option. Prusa mentions Meshmixer as an alternative to its cut tool (project notes, citing [Prusa KB: modeling with 3D printing in mind](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135)).
- Other Blender add-ons ("Split 3DPrint"), the Fusion 360 split-joint plugins and Netfabb were not examined.
- I could not confirm whether BOSL2's new `half_of()`/`partition_path()` API is in a tagged release or only in the wiki and dev branch.

## 4. Printing the pieces: orientation, chamfers, glue, and how strong a seam is

### Takeaway
Print each piece with its cut face on the bed. The cut face is flat, sticks well and has the best accuracy, and all joint holes then run vertical, so they come out round. Avoid features that protrude from a cut face: they grow in Z and are 4–5 times weaker across layers. Print pins as separate parts lying down.

Glue choice by material:
- CA works on PLA, PETG and ASA.
- Acetone solvent-welds ABS and ASA, and works on PLA.
- PETG resists hobby solvents.
- Epoxy fills gaps.

In Prusa's rough tensile test, glued seams reached only about 2–13 MPa. A seam is therefore a weak point: place it away from high stress, add shear keys, or bolt it.

### Cited Findings
- **Orientation options.** The cut tool can place each resulting object "cut face down" on the bed. — [Prusa KB: Cut tool](https://help.prusa3d.com/article/cut-tool_1779)
- **Why flat faces down (DigiKey).** A flat face on the bed improves adhesion and keeps the piece from tipping, and a failed section can be reprinted alone. — [DigiKey Maker.io](https://www.digikey.com/en/maker/blogs/2024/how-to-split-and-join-large-3d-prints)
- **Hubs FDM rules:**
  - Overhangs up to 45° "usually" print without quality loss, depending on material.
  - Bridges over 5 mm sag.
  - Add a 45° chamfer or radius on edges touching the bed.
  - Pins under 5 mm print as perimeters only and are weak.
  - Vertical holes print undersized.

  — [Hubs: designing for FDM](https://www.hubs.com/knowledge-base/how-design-parts-fdm-3d-printing/)
- **Hubs on orientation:**
  - XY tensile strength is "typically 4 to 5 times higher than in the Z direction", and pins and bolts should lie horizontal.
  - Vertical cylinders give "a relatively smooth and accurate cylindrical surface". Horizontal ones increase faceting and reduce accuracy, and their bed-contact side is flattened.

  — [Hubs: part orientation](https://www.hubs.com/knowledge-base/how-does-part-orientation-affect-3d-print/)
- **Support-free conditions.** Karasik's CPA and SF conditions; consumer FDM printers sustain inner angles up to 150°. — [Karasik et al.](https://www.cs.huji.ac.il/~raananf/projects/3dpart/3DPrinting.pdf)
- **Chamfers.** "If oriented towards the print bed, fillets create a very steep overhang", so use chamfers. Chamfers on parts that slot together ease assembly. (project notes, citing [Prusa KB: modeling with 3D printing in mind](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135))

  Proposed values (project notes): chamfer bottom outer edges 0.4–0.6 mm × 45° and holes opening onto the bed 0.3–0.5 mm.
- **Glue (Prusa blog):** — [Prusa blog: gluing and joining 3D prints](https://blog.prusa3d.com/the-ultimate-guide-to-gluing-and-joining-3d-prints_44908/)
  - **CA** "is almost equally suitable for all common 3D printed materials", and porous print surfaces improve the bond. It reaches full hardness after 8–24 h.
  - **CA under heat:** regular CA keeps about 50% of its strength at 80 °C and about 20% at 100 °C. Heat-resistant CA keeps 80% at 120 °C. CA turns brittle when frozen.
  - **Solvent welding:** "ABS and ASA can be glued with acetone". "PLA can be glued with acetone just fine". "Only PETG is unfortunately inert to all chemicals normally available to a hobbyist." Solvent joints can take days to cure and may sink slightly, and clamping "can greatly improve the strength".
  - **Epoxy** cures in under 90 s to over 12 h; slower types are stronger and less brittle. Tack the parts with CA, then fill with epoxy.
  - **Rough tensile test of glued joints** (MPa, single samples):

    | Glue | PLA | PET | ASA |
    |---|---|---|---|
    | Peckalep Medium | 10.20 | 12.58 | 7.23 |
    | Alteco Super Glue | 9.81 | 13.06 | 9.44 |
    | Loctite Control | 9.47 | 5.94 | 4.62 |
    | Alteco Super Glue D | 7.95 | 4.47 | 11.30 |
    | 5-min epoxy | 6.33 | 5.12 | 2.03 |
    | Tamiya Extra Thin Cement | 4.38 | 2.23 | 6.06 |
    | Humbrol Poly cement | 3.17 | 3.45 | 7.44 |
    | Revell Contacta | 2.02 | 0 | 0 |
- **CNC Kitchen hook test** (via Hackaday). Hooks in two orientations held about 53 kg or under 25 kg untreated. Thin superglue gave 58 kg; viscous superglue was little better; epoxy cracked before the plastic and in one orientation was weaker than untreated. Adding glue "did not improve the parts" in that test. — [Hackaday](https://hackaday.com/2019/12/28/stronger-3d-prints-glue-or-carbon-fiber); [CNC Kitchen video](https://www.youtube.com/watch?v=wN1AFG08P28)
- **Glued joints in the literature.** Bonded FDM single-lap and joggle joints can fail in the printed substrate rather than the adhesive. Scarf and finger joints did best in an ULTEM comparison. (search snippets) — [Emerald RPJ](https://www.emerald.com/insight/content/doi/10.1108/RPJ-09-2021-0259/full/html); [Welding in the World](https://link.springer.com/doi/10.1007/s40194-019-00810-4)
- **Splitting also helps printing.** Splitting lets each part be oriented for the best result and minimises supports. (project notes, citing [Prusa KB](https://help.prusa3d.com/article/modeling-with-3d-printing-in-mind_164135))

  Karasik's hand example: one cut gave a cleaner surface, 20 min less print time and 70 cm less filament. — [Karasik et al.](https://www.cs.huji.ac.il/~raananf/projects/3dpart/3DPrinting.pdf)

### Inferences
- **Orientation rule for the generator.**
  - By default, each piece's bed face is its largest cut face. Check that orientation with the CPA 135° and SF test.
  - If it fails, try the opposite original face, then 90° rotations. Only add another cut if all fail; this is the Karasik and Dapper idea.
  - Joint axes should be normal to the cut face, so they are vertical in print.
- **Plugs versus dowels.** A plug or key that protrudes from a cut face cannot sit on the bed. Its piece must stand on another face, and the plug then grows in Z, with its root loaded across layers (Hubs 4–5×). Use separate dowels for anything structural. Reserve integral keys for alignment, or for a piece that must stand on its opposite face anyway.
- **Dovetail across a cut face.** Prusa's default flap angle is 60°. The code uses side = depth / sin(flap), so I read the angle as measured from the cut plane, which puts the flanks 30° from the cut normal.
  - If the profile is undercut (a true dovetail, as the KB's "trapezoidal pin and tail" suggests):
    - Tongue half, printed tongue up: the flanks overhang 30° from vertical, which is OK.
    - Groove half, printed groove up: the walls lean in 30°, which is OK, and the groove floor sits on solid material.
  - Groove half, printed groove down on the bed: the groove floor becomes a bridge at least about 4 × depth wide (default width = 4 × depth, plus about 1.15 × depth of flaps if width is measured at the mouth). That is over 5 mm once depth exceeds about 1.25 mm, which breaks the short-bridge rule.
  - The tongue protrudes past the cut face, so the tongue half can never lie on its cut face.

  In short, neither half of a cross-face dovetail prints well on its cut face. Either both halves stand on their opposite faces, or the slide axis is vertical, so the dovetail profile prints in XY. The undercut reading is from code and naming, not confirmed in a render.
- **Chamfers.**
  - Cut-face outer edges: 0.5 × 45°. This hides elephant foot, makes a neat V-groove at the seam that fills easily, and acts as a glue reservoir.
  - Hole mouths: 0.4 × 45°.
  - Pin ends: 0.5 × 45°.
  - Never fillet a downward edge.
- **Glue by material:**
  - PLA: CA, or acetone or epoxy.
  - PETG: CA or epoxy only; no solvent.
  - ASA: acetone weld or CA. Prusa's table has no solvent-weld figure, so the two can't be compared from it.
  - For RC parts near motors, ESCs or exhaust heat, or left in the sun, prefer heat-resistant CA or epoxy plus mechanical keys, because regular CA keeps only about 50% of its strength at 80 °C.
- **Seam strength expectation.**
  - Treat a glued planar butt seam as roughly 10 MPa in tension at best (Prusa's best CA). The bulk-strength comparison needs a source; PLA XY tensile strength is commonly quoted around 50–60 MPa (from memory, unverified).
  - Seams should run where loads are compressive or shear is carried by pins, keys or laps, not across bending peaks. Example: a chassis plate's seam belongs away from mid-span and between mounting points.

### Gaps
- No controlled test was found comparing a one-piece FDM part with the same part split and joined by pins, glue or a dovetail (same material and geometry). The CNC Kitchen test measured reinforcing hooks with glue, not joining split parts.
- Bulk tensile strengths for PLA, PETG and ASA were not sourced in this session.
- No source was found on the strength of pins printed lying down versus upright. Hubs' 4–5× anisotropy is the only quantitative basis.
- Solvent-weld strength for ASA versus CA was not measured in any source I read.

## 5. Examples from RC vehicles and other large prints

### Takeaway
RC builders split bodies into 2–6 planar sections, glued with CA or epoxy and sometimes bolted, then filled, sanded and painted. Chassis plates are split in two to fit 180–220 mm beds and screwed together. Printed planes glue fuselage sections that key together, using CA and accelerator. Flat storage grids (Gridfinity) are split automatically to the bed size with puzzle edges or clips.

### Cited Findings
- **Mazda 787B (1:10).** The body is printed in PLA, and its sections are bolted as well as glued together. (search snippet) — [Instructables: Mazda 787B](https://www.instructables.com/Mazda-787B-3D-Printed-RC-Car/)
- **ZMorph-printed RC car.** The body was split into six parts at 0.15 mm layers and assembled with high-strength glue. (search snippet) — [3DPrint.com](https://3dprint.com/87737/zmorph-3d-printed-rc-car/)
- **Axial SCX6 (1:6).** Because of its size, the body was printed in pieces, then glued, painted and sanded. (search snippet) — [Horizon Hobby blog](https://www.horizonhobby.com/blog-3d-printed-axial-scx6-mudders-dream-machine)
- **Scuttle robot cover.** Designed to print in sections, joined with clamps and superglue or PVC glue. (search snippet) — [Scuttle Robot: body cover](https://www.scuttlerobot.org/?p=2482)
- **Body-shell guide (secondary).** Split 1/10 bodies into 2–4 sections with cutting planes and glue them with CA or epoxy. Walls 1.2–1.5 mm in PLA or PETG, and 2 mm for crash-prone cars. (search snippet) — [zbotic guide](https://zbotic.in/3d-print-rc-car-body-custom-shell-design/)
- **OpenRC Truggy.** The chassis plate is 2 pieces of printed ABS (a 1-piece version exists), and so is the top deck. (project notes, citing [OpenRC Truggy on GitHub](https://github.com/bryancostanich/OpenRC/tree/master/Truggy))

  Tarmo5 has a two-part chassis, D01A and D01B, and 3DSets designs for 18 × 18 cm beds. (project notes, `hobby_rc_projects.md`; [3DSets Mogster](https://3dsets.com/product/model-20-mogster-4x4-tipper/))
- **HowToMechatronics tracked platform.** v2 is 547 × 397 mm; its main body (about 1 kg of filament) is split in two for a 300 mm bed, or four for 220 mm. (project notes, citing [HowToMechatronics](https://howtomechatronics.com/projects/making-a-beast-of-a-3d-printed-rc-tank-with-dual-speed-gearbox/))
- **3DLabPrint planes.** Assembly needs no extra tools or hardware: "just glue printed parts together", in Polylight LW-PLA. (search snippet) — [3DLabPrint A6M2 guide (Scribd)](https://www.scribd.com/document/661187797/A6M2-Zero-user-guide)

  They also use a "filament reinforcement system (press in and glue)" in stressed parts. (project notes, `other_vehicles.md`)
- **Model Aviation.** Printed-plane parts "are designed to key together" and glue well with medium CA and accelerator. (search snippet) — [Model Aviation](https://www.modelaviation.com/node/2031)
- **Hurricane print guide.** Aligning the fibres horizontally gives fuselage sections the torsion strength they need. (search snippet) — [Cults3D Hawker Hurricane](https://cults3d.com/en/3d-model/game/full-rc-hawker-hurricane-3d-printed-project)

  A Printables model of "fuselage joining tabs / alignment tabs" exists (title only). — [Printables 128025](https://printables.com/model/128025-fuselage-joining-tabs-alignment-tabs/collections)
- **Gridfinity bed-size splitting** (search snippets): GridFlock, CLICKbase and the auto-split baseplate (question 2). A 7 × 8 split baseplate uses pieces that fit a 5 × 5 grid (210 × 210 mm). — [MakerWorld 179455](https://makerworld.com/en/models/179455)
- **Chopper's demonstrations.** A chair, a helmet, a kitten and an armadillo were partitioned, printed and assembled. The chair was sat on, and the paper's Fig. 1 shows a person seated on it. — [Chopper](https://gfx.cs.princeton.edu/pubs/Luo_2012_CPM/chopper.pdf)

### Inferences
- **Two RC split patterns to support.**
  1. *Shells* (bodies, covers, fuselages): planar cuts along panel lines, wheel arches or window edges, which keeps seams where they are hard to see (Chopper and Filoscia's seam idea). Thin walls (1.2–2 mm) can't take dowels, so join with separate glued splice tabs or internal lands, plus CA or epoxy. Optional magnets or screws for removable sections.
  2. *Plates and structural parts* (chassis, decks, trays): straight cuts placed between mounting points and away from bending peaks. Join with screwed half-laps or splice plates (screw-joined laps per the project notes), or with a vertical jigsaw or dovetail edge plus glue for non-structural plates.
- **Default bed envelope.** 250 × 250 mm usable on the 256 mm P2S. This leaves room for a brim and matches the Gridfinity tool's recommendation.
- **Fewer, larger pieces win.** Chopper's part-count objective, Dapper's argument that fewer seams mean lower assembly cost and better integrity, and the RC builds that use 2–6 pieces all point the same way. Prefer the fewest cuts that fit, then add one only if it removes a non-printable overhang (Karasik).

### Gaps
- Cosplay and prop splitting guides (helmets, armour, keys and magnets) were not fetched; no cited examples here.
- RC body seam-finishing methods (soldering-iron welding from inside, plastic weld fillers) appeared only in search summaries without a reliable page attribution, so they are left out.
- I found no RC build that documents its joint clearances or pin sizes in mm.
