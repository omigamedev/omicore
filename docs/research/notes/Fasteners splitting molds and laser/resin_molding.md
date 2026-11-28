# Casting resin and rubber in 3D-printed molds and in silicone molds from printed masters (design rules and material data for a mold generator)

Notes on sources. "Fetched" means the page was read in full with WebFetch, or for PDFs as text extracted with pdftotext (Dragon Skin bulletin, Smooth-On UV-resin guide, Bambu PLA Basic TDS). Items marked **[snippet, unverified]** come only from search-result summaries. The page itself was not read, or it refused fetching (Printables, MoldForge, Markforged, Bambu filament guide). Items marked **[memory, unverified]** are not from a source. Unit conversions in Inferences are my own arithmetic.

## 1. Mold types for hobbyists (printed rigid molds, printed boxes for silicone, tire ring molds, inserts, sacrificial molds)

### Takeaway
There are two main routes. (a) Print a rigid multi-part mold and cast straight into it. Formlabs sorts these as compression, injection-filled two/multi-part, overmold and sacrificial "eggshell". (b) Print a master and a mold box, pour silicone round the master (one-part, two-part with keys, or a cut "zipper" mold), then cast resin or urethane in the silicone. Route (a) needs draft and no undercuts. Route (b) tolerates 90° walls and light undercuts. Tire molds are a special case of (a): a ring mold with the tread in the outer ring and a core or hub inside.

### Cited Findings
- Formlabs' mold-type table for printed (SLA) molds that cast silicone: **Compression**: no undercuts, high-durometer silicone putty, dozens of casts. **Injection-filled (two-part or multi-part)**: minor undercuts, two-part liquid silicones, dozens of casts. **Overmold**: encapsulates internal hardware, minor undercuts, dozens of casts. **Eggshell**: large undercuts and holes, single use — [Formlabs: How to Cast Silicone Parts in 3D Printed Molds](https://formlabs.com/blog/casting-silicone-guide/)
- Eggshell molds are "thin (<1 mm)" shells that conform to the cavity and are cracked away after cure, so they are sacrificial — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)
- Formlabs' design order for injection-filled molds and overmolds: base volume (with any encapsulated hardware), then parting line and split, subtract the part from the mold stock, fill gate, air vents, alignment features to hold encapsulated hardware, registration features, silicone trough, gate shaped to fit a syringe, then pry points on the outside — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)
- One-piece (open) silicone mold: use only when the master has a flat side and no deep undercuts. Two-piece mold: for masters without a flat side or with deep undercuts. Seams form if the halves are not flush — [Formlabs: How to Make Silicone Molds](https://formlabs.com/blog/how-to-make-silicone-molds/)
- One-piece molds suit "simple, completely convex objects". Two-part underpoured block molds are recommended for beginners. A "jeweler's cut" (cut/zipper) mold is cut open with staggered hills and valleys — [Make: Primer: Moldmaking](https://makezine.com/projects/primer-moldmaking/)
- Two-part silicone molds made against a clay parting surface separate "like a zipper". Models that still lock in two parts need a third part or more, one per extra parting line — [MatterHackers: How To Use 3D Printing to Make Two-Part Silicone Molds](https://matterhackers.com/articles/how-to-use-3d-printing-to-make-two-part-silicone-molds)
- Prusa describes a two-part silicone mold in a 3D-printed shell (mold box) printed with "4 perimeter walls" on an MK3S. A mold can give "as much as 30-50 casts", depending on detail — [Prusa: Beginner's guide to mold making and casting](https://blog.prusa3d.com/the-beginners-guide-to-mold-making-and-casting_31561/)
- **Tire molds:** one video series starts from a 3D model of the tire, makes a two-piece negative mold, fills it with silicone, degasses and demolds — [Hackaday, 2025-12-16](https://hackaday.com/2025/12/16/make-your-own-tires-for-rc-cars). Make: summarises NickCNC's printed-mold RC tire series. The mold structure is only in the videos, not in the text — [Make:](https://makezine.com/article/digital-fabrication/3d-printing-workshop/how-to-3d-print-a-mold-to-cast-your-own-r-c-tires-at-home/)
- A urethane tire workflow: coat the mold with release, "seat the tire core", mix, wait 24 h — [Printables XRP tire](https://www.printables.com/model/924409-xrp-siliconurethane-molded-tire-upgrade) **[snippet, unverified]**
- **Hub cast in place:** a robot wheel had a printed TPU hub (Shore 95A) with circular cutouts inside a PVA mold. Material was injected through the hub cutouts with a nozzle. The mold was "very tall" and deliberately overfilled, then trimmed — [Eleccelerator: 3D Printed Molds for Small Robot Wheels](https://eleccelerator.com/3d-printed-molds-for-small-robot-wheels/)
- **Sacrificial / dissolvable mold:** the same project printed the mold in water-soluble PVA and freed the tire by soaking the mold in water. No release agent was needed — [Eleccelerator](https://eleccelerator.com/3d-printed-molds-for-small-robot-wheels/)
- **Inserts:** for overmolding, Formlabs adds "alignment features to hold encapsulated hardware". It also uses mold release "anytime two different materials come into contact", including on hardware that will later be removed from an overmolded sheath — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)
- Bonding to a hub: platinum silicone bonds weakly to wheels, so the wheel must hold the tire mechanically (a bead lock may help). VytaFlex 60 urethane "bonds to PLA" — [Hackaday comments](https://hackaday.com/2025/12/16/make-your-own-tires-for-rc-cars) (anecdotal reader comments)
- Make suggests removing thin, far-reaching parts (e.g. arms) and casting them separately — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)

### Inferences
- The generator should offer at least: (1) a **rigid split mold** (2..N parts, sprue, vents, keys, bolt flanges), (2) a **silicone mold box** (one-part open box; two-part box with a printed parting board, keys and pour-spout and vent pins; optional "cut mold" box with no parting board), (3) a **tire ring mold** (outer ring split into 2+ segments carrying the tread negative, a central core or printed hub held by a spigot, top and bottom caps, fill from a low point with vents at the top ring face), and (4) a **thin-shell sacrificial mold** (eggshell, <1 mm for SLA; an FDM equivalent would be about 2–3 perimeters, unverified).
- Inserts (nuts, hex hubs, threaded inserts) need a locating pin or pocket in the mold that holds the insert on its axis, with release on any pin that must be pulled. The hub-as-core tire layout above is the same idea. Urethane rubbers can bond chemically to PLA, so a printed hub can act as an inserted core. Silicone needs mechanical keys (holes, grooves, bead lock) in the hub.

### Gaps
- No source gave dimensions for cast-in nuts or threaded inserts: pocket clearance, pin fits, minimum resin round a nut.
- The Formlabs white paper "Silicone Part Production With 3D Printed Tools" (critical-feature design rules) was not read. Its table of contents appeared in search only: https://formlabs.com/white-papers/silicone-part-production-with-3d-printed-tools/
- The NickCNC and Build It Better tire-mold geometry is only in videos. Printables and MakerWorld tire-mold pages refused fetching (403).

## 2. Parting-line placement and draft angles (rigid against flexible molds and castings)

### Takeaway
Silicone molds need no draft. They handle 90° walls and light undercuts. Rigid printed molds casting rigid resin need real draft: 2–5° is the usual starting figure, more for FDM layer texture. Those figures come from search snippets of Formlabs and Hackaday, so treat them as rules of thumb. Place the parting line along the silhouette and its high points, where flash is easy to clean, and away from visible surfaces.

### Cited Findings
- Silicone "can handle 90-degree angles or light undercuts". For reusable molds, minimise flexing or choose a silicone with high tear strength — [Formlabs: How to Make Silicone Molds](https://formlabs.com/blog/how-to-make-silicone-molds/)
- Keep outlines at or under 90° to the parting plane. Silicone's elasticity allows "a certain level of overhangs" — [Prusa guide](https://blog.prusa3d.com/the-beginners-guide-to-mold-making-and-casting_31561/)
- The parting line should run across the base and round the model, following corners and high points. Flash forms along the seam, so place it where flash is easy to sand and fill — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Keep the seam out of visible areas (on a bust, split front from back rather than through the face). Orient the seam so each half pulls straight back with little or no flexing. Internal channels are not suitable — [MatterHackers](https://matterhackers.com/articles/how-to-use-3d-printing-to-make-two-part-silicone-molds)
- For 3D-printed injection molds, Formlabs suggests "a 2 to 5 degrees draft angle if possible" — [Formlabs: FAQ Injection Molding With 3D Printed Molds](https://formlabs.com/uk/blog/3d-printed-injection-molds-faq) **[snippet, unverified]**
- For FDM thermoforming molds, aim for about 5° because FDM layer lines give an inherently rough surface — [Hackaday 2023](https://hackaday.com/2023/09/02/make-better-3d-printed-molds-for-thermoforming-plastics) **[snippet, unverified]**
- Printed molds are "lightly rippled" from layer fusing, which makes manual release harder. Drafts built from layers show staircasing that can catch — [Nexa3D: Design for Freeform Injection Molding](https://support.nexa3d.com/hc/en-us/articles/15661204453403-Design-for-Freeform-Injection-Molding) **[snippet, unverified]**
- Stratasys: draft is unnecessary in FDM parts and "usually only required when parts are used as master patterns for urethane casting" — [Stratasys FDM design guide](https://www.stratasys.com/siteassets/sdm/content---website-storage/design-guides/dg_sdm_fdm_0725a.pdf) **[snippet, unverified]**
- No single draft angle applies to all designs — [Protolabs](https://www.protolabs.com/resources/design-tips/improving-part-moldability-with-draft/) **[snippet, unverified]**
- Clamp printed molds "starting in the direction of the draw" — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)
- A mold printed on an FDM machine will be much harder to open once the casting has cured — [All3DP](https://all3dp.com/2/3d-printed-molds-all-you-need-to-know-to-diy/) **[snippet, unverified]**

### Inferences
- Default thresholds for `inspect.draft` in the check tool:
  - **Rigid printed mold with rigid casting** (Smooth-Cast, epoxy): fail below 1°, warn below 3°, recommend about 5° on FDM faces.
  - **Rigid printed mold with flexible casting** (urethane rubber 20–60A, silicone): 0° is acceptable and 1–2° preferred. Small undercuts can be stripped. Scale how much is allowed with Shore A and elongation (VytaFlex 20 elongation 1000%).
  - **Silicone mold over a printed master**: no draft needed. Flag only undercuts deep enough to need an extra mold part.
  - All of these are judgement calls derived from the sources above, not published limits.
- Draft and support-free printing coincide. If each rigid half is printed **parting face up**, a cavity with non-negative draft relative to that half's pull direction (+Z) is a bowl that prints without supports. Negative-draft (undercut) faces are exactly the overhangs. So `inspect.draft` along +Z per half is both the demold check and the printability check. Outer flanges, bolt bosses and keys need only the usual FDM overhang rule (about 45°, general practice, not sourced here).
- The parting-line generator should place the line on the silhouette edge for the chosen pull direction, the boundary between positive and negative draft faces. Bias the choice toward edges and high points (Make) and away from the user's "cosmetic" faces (MatterHackers).

### Gaps
- No primary source gave tested draft values for resin cast in FDM molds. The 2–5° and 5° figures are from snippets about injection molding and thermoforming.

## 3. Wall thickness of printed molds, and silicone thickness round a master

### Takeaway
Silicone round a master: at least 10 mm (Formlabs minimum), 13 mm (½", Smooth-On's standard "over the highest point"), and up to 19 mm (¾", Make: thinner walls deform under poured resin). Box clearance on all sides is ½"–1" in hobby guides. No source gave a numeric wall thickness for a rigid printed mold. Prusa's mold box used 4 perimeters.

### Cited Findings
- "The liquid rubber should level off at least 1/2" (1.3 cm) over the highest point of the model surface" — [Mold Star 15 Slow](https://www.smooth-on.com/products/mold-star-15-slow/); same in [Dragon Skin series bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf) and [OOMOO 30](https://www.smooth-on.com/products/oomoo-30/)
- "Cover it with at least one centimeter of silicone" — [Formlabs: How to Make Silicone Molds](https://formlabs.com/blog/how-to-make-silicone-molds/)
- "Keep at least ¾" between the model and the outside of the mold". Thinner walls can deform under poured resin; thicker ones waste silicone and are harder to cut — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Mold box: about 1" wider and longer than the print ("½ inch of space on all sides"), "at least an inch taller than your object" (1.5" for room). Cover the print with "at least half an inch of silicone". Raise the print on a ½"-thick block or clay slab — [MatterHackers](https://matterhackers.com/articles/how-to-use-3d-printing-to-make-two-part-silicone-molds)
- The Smooth-On Mold Max 25 two-part mold tutorial uses a box with 1" clearance — [Smooth-On tutorial](https://www.smooth-on.com/tutorials/mold-max-25-create-2-silicone-mold/) **[snippet, unverified]**
- Prusa printed the mold shell with "4 perimeter walls" and gave no thickness in mm — [Prusa guide](https://blog.prusa3d.com/the-beginners-guide-to-mold-making-and-casting_31561/)
- Formlabs eggshell (sacrificial) molds are "<1 mm" thick — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)
- A ½" silicone section heat-cured at 140°F (60°C) demolds in about 10 min (Mold Star 15 Slow) — [Mold Star 15 Slow](https://www.smooth-on.com/products/mold-star-15-slow/)

### Inferences
- Defaults for the silicone mold box: gap from master to box wall and above the top = 13 mm (range 10–25 mm). Floor gap when the master is raised = 13 mm. Fill height = top of master + 13 mm.
- Default for rigid printed molds (no source): cavity wall about 4–6 mm, at least 4 perimeters at 0.4 mm nozzle (about 1.7–1.8 mm of solid perimeters), plus infill. Flanges about 8–10 mm wide for M3/M4 bolts. Mark this as a tunable default, not a sourced rule. The main failure modes are leaks with low-viscosity resins (80–100 cps Smooth-Cast) and distortion under clamping.
- The printed box itself only holds liquid silicone (no pressure), so 3–4 perimeters (about 1.2–1.8 mm) and low infill should do. Seal the seams of split boxes (see §6).

### Gaps
- No source gave a tested wall thickness for printed rigid molds, or the pressure-pot load (60 psi) a printed mold box can take.

## 4. Registration keys: shape, size, count and placement

### Takeaway
Use at least 4 keys near the corners, made asymmetric (lock-and-key) when the part is not symmetric. Keys must not be so small or deep that they tear silicone or cause suction. In a cut (zipper) mold, cuts are ≤3/16" (3–4 mm) deep with ≥2 complete hill-and-valley passes. Formlabs adds 0.1 mm clearance on printed alignment features (SLA).

### Cited Findings
- Four cylindrical bumps with matching divots at the mold corners. "Our partner recommends adding 0.1 mm of clearance for alignment features". Identical keys are fine for rotationally symmetric parts; irregular shapes need a lock-and-key layout that fits only one way — [Formlabs: How to Make Silicone Molds](https://formlabs.com/blog/how-to-make-silicone-molds/)
- Press divots into the clay or carve channels. "You can never have too many". Keys must not be too small or too deep, or they can create suction or tear the silicone — [MatterHackers](https://matterhackers.com/articles/how-to-use-3d-printing-to-make-two-part-silicone-molds)
- Registers should line up along the midpoints of the mold boundary edges — [MatterHackers / SlideShare silicone mold primer](https://www.slideshare.net/slideshow/silicone-mold-primer/48490502) **[snippet, unverified]**
- Smooth-On's Mold Max 25 tutorial half-embeds small acorn nuts round the perimeter of the clay to form keys — [Smooth-On tutorial](https://www.smooth-on.com/tutorials/mold-max-25-create-2-silicone-mold/) **[snippet, unverified]**
- Holes (e.g. made with a brush handle) or carved grooves stop the halves slipping. No dimensions given — [Prusa guide](https://blog.prusa3d.com/the-beginners-guide-to-mold-making-and-casting_31561/)
- Jeweler's cut: cut no deeper than 3/16" (3–4 mm) at a time; hills and valleys no wider than 3/16"; at least 2 complete passes between model and block edge; stagger the cuts so the halves cannot slide along one axis; cut from the inside out — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Formlabs expects iteration: "larger offsets between mating features, relocated alignment pins" — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)

### Inferences
- Silicone-to-silicone keys formed by a printed parting board: hemispheres or 45° cones, diameter about 8–12 mm and depth no more than about ½ the diameter, so they release and do not tear (MatterHackers' warning). Use 4 minimum, one per corner zone, with one key offset or of a different size (Formlabs' one-way rule). Keep each key at least the silicone wall (about 10–13 mm) from the cavity.
- Rigid printed halves (FDM, 0.4 mm nozzle): conical pins and sockets with 45° flanks print without supports. Use a radial clearance of about 0.15–0.25 mm per side. Formlabs' 0.1 mm is for SLA, so FDM needs more. This is unverified practice; the check tool should expose it.
- Placement: on the flange outside the cavity, along the edge midpoints or at the corners, not crossing sprue or vent grooves.

### Gaps
- No source gave key diameters or depths for silicone-on-silicone or printed keys. The sizes above are inferred.

## 5. Sprue, pour funnel, vents and risers; bottom fill against top pour

### Takeaway
Fill from the lowest point (underpour, or pour at the lowest point and let material rise) and vent every local high point. The part is full when material shows in every vent. Typical sizes: pour channel at least 10 mm wide and 30–50 mm long for resins (at least 30 mm for plaster, wax or concrete). Vents are small (Make used 0.06"/1.5 mm square strips) with minimal contact area at the cavity.

### Cited Findings
- Underpouring: pour into a main sprue that curves round to fill from below, while smaller vents on top let air out. This generates fewer bubbles and lets them rise into the vents. A hemispherical pour gate acts as a spill-proof cup. If resin does not reach the vents, a vent is blocked or the sprue needs to be thicker — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Vents: .06" square styrene strips. Add vents in bubble-prone areas (folds). Keep the vent's contact with the cavity as small as possible. The mold is full when resin appears in the vents. Vents can be added later if bubbles show up — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Pour channel: length "at least 3-5 cm (2")"; width at least 3 cm (1.2") for plaster, concrete or wax, otherwise 1 cm (0.5") is "sufficient". Cut "at least one air vent", placed above where the channel meets the cavity and at any spot where air could be trapped. A good cast has all vents filled. Pour silicone from at least 10 cm (4") height — [Prusa guide](https://blog.prusa3d.com/the-beginners-guide-to-mold-making-and-casting_31561/)
- Vents go "over the highest points in the top half of the mold". Smooth-On punched them with sharpened brass tubing and filled through a vent with a syringe until plastic appeared at each vent — [Smooth-On: venting tutorial](https://www.smooth-on.com/tutorials/venting-silicone-mold-eliminate-bubbles-finished-casting/)
- Printed silicone molds: silicone enters a channel at the top, the cavity fills from the bottom, and air leaves through outlets at the top. Fill gate shaped to fit a syringe. A "silicone trough" catches overflow. Add vents where bubbles get trapped — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)
- Smooth-On: "pour your mixture in a single spot at the lowest point of the containment field. Let the rubber seek its level" — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf); same rule for Smooth-Cast 300 — [Smooth-Cast 300](https://www.smooth-on.com/products/smooth-cast-300/)
- Pour silicone in a narrow stream, starting at the lowest point and working up the master's contours — [Formlabs: How to Make Silicone Molds](https://formlabs.com/blog/how-to-make-silicone-molds/). Pour in a stream "about as thin as pencil lead" at one spot away from the part — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Wax shrinks as it cools, so keep the channel completely full (it acts as a riser) — [Prusa guide](https://blog.prusa3d.com/the-beginners-guide-to-mold-making-and-casting_31561/)
- Mixed viscosities to size channels for: Smooth-Cast 300/305 80 cps, Smooth-Cast 325 100 cps, EpoxAcast 690 280 cps, VytaFlex 20 1,000 cps, OOMOO 30 4,250 cps, Mold Star 15 Slow 12,500 cps, Dragon Skin 20,000–23,000 cps — [Smooth-Cast 300](https://www.smooth-on.com/products/smooth-cast-300/), [305](https://www.smooth-on.com/products/smooth-cast-305/), [325](https://www.smooth-on.com/products/smooth-cast-325/), [EpoxAcast 690](https://www.smooth-on.com/products/epoxacast-690/), [VytaFlex 20](https://www.smooth-on.com/products/vytaflex-20/), [OOMOO 30](https://www.smooth-on.com/products/oomoo-30/), [Mold Star 15 Slow](https://www.smooth-on.com/products/mold-star-15-slow/), [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf)

### Inferences
- Generator defaults:
  - Sprue: tapered cone, at least 10 mm at the cavity end and 20–30 mm at the funnel, with a funnel cup (hemisphere or cone) on top. The sprue enters at the lowest point (bottom fill) for silicone and urethane rubber, or with a short downward-curving runner.
  - Vents: about 1.5–3 mm diameter, one at every local high point of the cavity in the pour orientation (see §16 air-trap check), each rising to above the funnel's fill level.
  - Overflow: extend the sprue and vents 5–10 mm above the top face as risers.
  - Thick silicones (above about 10,000 cps) should get a syringe-size gate (Formlabs) or a larger sprue. Thin urethanes (about 80 cps) need tight seams and vents no bigger than needed.
- For a two-part rigid mold printed parting-face up, sprue and vents are grooves in the parting face (no supports). For a horizontal parting plane, they are vertical holes through the top half, which print as plain holes.

### Gaps
- No source tied vent diameter to viscosity or gave a minimum vent size. The 1.5 mm figure is Make's single example.

## 6. Clamping, sealing, overflow and pry gaps

### Takeaway
Rigid printed molds are clamped (spring clamps, a vise, or in practice bolts through flanges) in the draw direction and opened with pry points or chamfered edges. Silicone two-part molds should be held with no pressure (boards and tape) so the cavity does not distort. Mold-box seams must be sealed before pouring.

### Cited Findings
- Spring clamps for injection-filled printed molds, a benchtop vise for compression molds, clamping "starting in the direction of the draw". Add pry points on the outside and open with a flathead screwdriver twisted in the pry point. Remove external silicone before opening — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)
- Chamfer mold edges so the halves can be pried apart with a spatula or screwdriver — [Formlabs: How to Make Silicone Molds](https://formlabs.com/blog/how-to-make-silicone-molds/)
- Clamp silicone halves between two wooden boards held with masking tape. Tape applies no clamping pressure, which avoids distorting the casting — [MatterHackers](https://matterhackers.com/articles/how-to-use-3d-printing-to-make-two-part-silicone-molds)
- Check the whole hot-glue seam of the mold box before pouring. Stop leaks with a wet paper towel or water-based clay, not hot glue — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Overflow: a "silicone trough" in the mold design — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/). A tall, deliberately overfilled mold trimmed after cure — [Eleccelerator](https://eleccelerator.com/3d-printed-molds-for-small-robot-wheels/)

### Inferences
- Rigid molds: bolt flanges with M3/M4 or M5 holes (clearance holes plus hex-nut traps, which print support-free if the trap is on top), spaced about every 30–50 mm around the cavity. Add two pry slots (about 2 × 10 mm notches across the parting line) on opposite sides. Add a 5–10 mm overflow trough or riser at the top. Spacing and sizes are inferred, not sourced.
- Silicone mold boxes: split box walls (four walls plus floor, or two halves) with a tongue-and-groove or rib seam so the box can be removed from cured silicone. Use bolts or clips, and tell the user to seal seams (clay, hot glue outside).

### Gaps
- No source compared rubber bands, clamps and bolts, or gave bolt spacing or clamp force for printed molds.

## 7. Shrinkage per material

### Takeaway
Silicone and urethane rubber shrink negligibly (<0.001 in/in) except tin-cure OOMOO 30 (0.0025). Rigid urethane plastics shrink 0.65–1% (Smooth-Cast 305: 0.0065; 300 and 325: 0.01). Casting epoxy shrinks 0.2%. Shrinkages compound through a silicone mold.

### Cited Findings
- Mold Star 15 Slow: <.001 in./in. — [Smooth-On](https://www.smooth-on.com/products/mold-star-15-slow/)
- Dragon Skin 10/15/20/30: < .001 in./in. — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf)
- OOMOO 30 (tin cure): 0.0025 in./in. — [Smooth-On](https://www.smooth-on.com/products/oomoo-30/)
- VytaFlex 20: <0.001 in./in. — [Smooth-On](https://www.smooth-on.com/products/vytaflex-20/)
- Smooth-Cast 300: 0.01 in./in.; Smooth-Cast 305: 0.0065 in./in.; Smooth-Cast 325: 0.01 in./in. — [300](https://www.smooth-on.com/products/smooth-cast-300/), [305](https://www.smooth-on.com/products/smooth-cast-305/), [325](https://www.smooth-on.com/products/smooth-cast-325/)
- EpoxAcast 690: 0.002 in./in. — [Smooth-On](https://www.smooth-on.com/products/epoxacast-690/)
- Platinum silicones offer better long-term dimensional stability and very low shrinkage. Tin silicones are less stable over time and shrink more — [Formlabs: How to Make Silicone Molds](https://formlabs.com/blog/how-to-make-silicone-molds/)

### Inferences
- Scale factor for the cavity or master = 1/(1−s), compounded over each step: master → silicone mold → casting. Examples: Smooth-Cast 300 cast in a printed mold, ×1.0101. Master → OOMOO 30 mold → Smooth-Cast 300 part, ×1/((1−0.0025)(1−0.01)) ≈ ×1.0126. A 50 mm Smooth-Cast 300 part comes out about 0.5 mm short without compensation, which matters for bearing seats and fits in RC parts.
- Store shrinkage per material in the material table and apply it as a uniform scale about the part's centroid before the cavity is made with `solid.combine`. The clearance offset in `solid.combine` is a separate setting.

### Gaps
- Smooth-On's linear shrinkage is a single number. No source gave how it varies with section thickness or post-cure, nor the shrinkage of PMC-121.

## 8. Surface finish: layer lines; sealing or smoothing with XTC-3D, epoxy, primer, acetone vapour

### Takeaway
Layer lines transfer into castings from FDM molds and from FDM masters. Smooth-On's XTC-3D is the documented sealer and smoother: <1/64" (0.4 mm) per coat, works on PLA, ABS and SLA, and needs Ease Release 200/205 afterwards because rubbers stick to it. Krylon Crystal Clear acrylic is the cheaper sealer but leaves slight texture. Primer-putty sanding and acetone vapour (ABS) are hobby methods with little sourced data here.

### Cited Findings
- FDM molds leave visible layer lines on cast silicone. Formlabs recommends 50 µm layers (25 µm for fine detail) for SLA molds — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)
- Print layers do not hinder release from a silicone mold, but they show on the final cast. Resin printing is preferred for masters — [Prusa guide](https://blog.prusa3d.com/the-beginners-guide-to-mold-making-and-casting_31561/)
- XTC-3D: mix 2A:1B by volume (100A:42B by weight); pot life 10 min; thin-film working time 20 min; less than 1/64" (.039 cm) per coat, and one thin coat recommended for most prints; recoat after 90 min ("tacky hard"); 1 oz (28.3 g) covers 101 in² (651 cm²) at 1/64"; tack-free 2 h; cure 3.5–4 h, or 15 min at 150°F (60°C); Shore 80D; SG 1.09. Works on SLA, SLS, PLA, ABS, Laywoo and powder prints. Liquid mold rubbers "will adhere to cured XTC-3D", so coat with Ease Release 200 or 205 first. Highly exothermic in mass: do not mix in glass or foam containers, and move it outdoors if it heats up — [Smooth-On XTC-3D](https://www.smooth-on.com/products/xtc-3d/)
- For UV-resin masters Smooth-On recommends XTC-3D or Krylon Crystal Clear Acrylic Spray (Gloss) as sealers. XTC-3D leaves "a smooth, glass-like finish". Krylon "will leave a slight texture" — [Smooth-On: Molding UV Cured Resin Best Practices Guide](https://smooth-on.com/assets/pdf/Molding%20UV%20Cured%20Resin%20Best%20Practices%20Guide.pdf)
- A light mist of Ease Release 200 on the master "will help minimize scuffs and scratches and improve the surface finish significantly" — [Smooth-On UV resin guide](https://smooth-on.com/assets/pdf/Molding%20UV%20Cured%20Resin%20Best%20Practices%20Guide.pdf)
- Spray primer-putty in thin coats, then sand, to remove FDM layer lines on molds — [Hackaday 2023](https://hackaday.com/2023/09/02/make-better-3d-printed-molds-for-thermoforming-plastics) **[snippet, unverified]**. Sanding reduces layer lines and improves sealing during casting — [Xometry](https://www.xometry.com/resources/3d-printing/3d-printed-molds-for-casting/) **[snippet, unverified]**
- PLA can approach SLA-like surface quality with ironing and 0.05 mm layers — [MIT CBA group page](https://fab.cba.mit.edu/classes/863.25/CBA/group_assignments/week10) **[snippet, unverified]**
- Formlabs (exact page not confirmed, possibly the white paper) suggests an epoxy coating as a barrier between silicone and the printed mold, plus acetone rinse, 60–120 min over-cure and a 24–48 h wait before casting — [Formlabs white paper page](https://formlabs.com/white-papers/silicone-part-production-with-3d-printed-tools/) **[snippet, unverified]**
- A very smooth PVA-printed tire mold gave a slippery tire. The author roughened it with 120-grit sandpaper — [Eleccelerator](https://eleccelerator.com/3d-printed-molds-for-small-robot-wheels/)

### Inferences
- With the P2S at 0.20 mm layers, cavity faces at shallow angles to the bed will show 0.2 mm steps. Suggest printing cavity halves with the main cavity walls near vertical, or 0.08–0.12 mm layers for cavity parts. Offer a "coating allowance" offset (for example +0.3–0.4 mm on cavity faces per XTC-3D coat) so coated molds keep size.
- Tire treads may benefit from a matte (FDM-textured) surface, per the Eleccelerator observation that a glassy tire was slippery.

### Gaps
- Acetone-vapour smoothing of ABS molds (dimensional change, effect on silicone cure) was not covered by any fetched source.
- No measured surface roughness comparisons for printed molds were found.

## 9. Printed plastics for molds: exotherm heat against glass transition and HDT

### Takeaway
PLA is the weak link: Bambu PLA Basic has Tg 60 °C, Vicat 57 °C and HDT 54 °C (1.8 MPa) / 57 °C (0.45 MPa). Several recommended heat cures and post-cures (60–100 °C) and thick or exothermic resin pours exceed this. PETG and especially ABS/ASA (HDT about 87–100 °C, snippet data) give more margin. Rule: never heat-cure or post-cure inside a PLA mold, and keep exothermic resin sections thin.

### Cited Findings
- Bambu PLA Basic TDS V2.0: density 1.24 g/cm³; glass transition 60 °C (DSC); Vicat 57 °C; HDT 54 °C at 1.8 MPa and 57 °C at 0.45 MPa (ISO 75) — [Bambu PLA Basic TDS](https://cdn.shopify.com/s/files/1/0380/5149/files/Bambu_PLA_Basic_Technical_Data_Sheet.pdf)
- Bambu PLA Tough HDT 53 °C (1.8 MPa) / 55 °C (0.45 MPa) — [Bambu PLA Tough TDS](https://cdn.shopify.com/s/files/1/0380/5149/files/Bambu_PLA_Tough_Technical_Data_Sheet.pdf) **[snippet, unverified]**
- Bambu ASA (V3.0) HDT 92 °C (1.8 MPa) / 100 °C (0.45 MPa) — [Bambu ASA TDS](https://polyalkemi.no/wp-content/uploads/2024/01/Bambu_ASA_Technical_Data_Sheet.pdf) **[snippet, unverified; direct fetch returned 404]**
- Bambu filament guide lists 87 °C for ABS (load not stated) and 74 °C for PETG-CF. PLA is ranked lowest for heat resistance — [Bambu filament guide](https://cdn1.bambulab.com/filament/a5e185aed14e6/filament-guide-en-4.pdf) **[snippet, unverified; fetch refused (402)]**
- Heat cures and post-cures recommended by Smooth-On that a PLA mold could not survive:
  - Mold Star 15: heat-cured at 140°F (60 °C) — [Mold Star 15 Slow](https://www.smooth-on.com/products/mold-star-15-slow/)
  - Dragon Skin post-cure: 2 h at 176°F (80 °C) plus 1 h at 212°F (100 °C) — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf)
  - Smooth-Cast 300/305/325 post-cure: 4–6 h at 150°F (65 °C) — [300](https://www.smooth-on.com/products/smooth-cast-300/), [305](https://www.smooth-on.com/products/smooth-cast-305/), [325](https://www.smooth-on.com/products/smooth-cast-325/)
  - VytaFlex post-cure: 4–8 h at 150°F (65 °C) — [VytaFlex 20](https://www.smooth-on.com/products/vytaflex-20/)
  - XTC-3D accelerated cure at 150°F (60 °C); "some print media may melt above 200°F" — [XTC-3D](https://www.smooth-on.com/products/xtc-3d/)
- Smooth-Cast: "large castings may be hot after curing". Thin-walled or low-mass castings take longer to cure than high-mass ones — [Smooth-Cast 300](https://www.smooth-on.com/products/smooth-cast-300/); [305](https://www.smooth-on.com/products/smooth-cast-305/)
- EpoxAcast 690 limits: maximum casting thickness 3/8" (0.95 cm) at 70°F/21 °C, 3/4" (1.9 cm) with fan cooling; maximum batch 20.8 lb (9.43 kg) per pour. Larger batches risk high exotherm, and the material "may cure in the mixing container with a high exotherm potential". Pour thick parts in layers, each after the previous has cured. Thin castings (≤1/4") cure more slowly — [EpoxAcast 690](https://www.smooth-on.com/products/epoxacast-690/)
- Fast-curing resins generate heat that shortens (silicone) mold life — [MatterHackers](https://matterhackers.com/articles/how-to-use-3d-printing-to-make-two-part-silicone-molds)
- A Fab Academy student recorded an epoxy cast in a PLA mold as a failure. The snippet did not say whether the mold deformed — [Fab Academy 2024](https://fabacademy.org/2024/labs/fabc/students/charlotte-vandenbulcke/assignments/week12.html) **[snippet, unverified]**
- Easy Composites advises against high-temperature prepreg tooling from printed patterns (heat and vacuum distort the print) — [Easy Composites](https://www.easycomposites.co.uk/making-a-composites-mould-from-a-3d-print) **[snippet, unverified]**

### Inferences
- Material picker rule for the mold plugin:
  - **PLA**: allowed for silicone mold boxes, for masters, and for rigid molds casting silicone or urethane rubber at room temperature. Warn on rigid urethane plastics and epoxy when any cavity section exceeds about 10 mm. Block heat cure.
  - **PETG**: allowed for rigid molds with moderate exotherm.
  - **ABS/ASA**: for thick or fast urethane plastic castings and for warm post-cure up to about 65 °C, which is still below their 87–100 °C HDT (snippet values).
  - Always tell the user to demold before any post-cure.
- The check tool can compute the thickest section of the casting (largest inscribed sphere) and compare it with per-material limits: EpoxAcast 690 0.95 cm standard. Smooth-On publishes no limit for Smooth-Cast, so use a conservative warning threshold (for example 10 mm in PLA; inferred, not sourced).

### Gaps
- No fetched source gave peak exotherm temperatures for Smooth-Cast 300/305/325 or VytaFlex. Their product pages do not list it. The SDS documents were not fetched.
- Verified Bambu PETG, ABS and ASA TDS values were not obtained. The URLs guessed for direct fetch returned 404.

## 10. Release agents (Ease Release 200, petroleum jelly, PVA, powders)

### Takeaway
Ease Release 200 (brush, then light mist, dry 30 min) is the Smooth-On default for silicone-on-silicone, for urethane, polyester and epoxy cast in silicone, and over XTC-3D or acrylic sealers. Universal Mold Release is the default for urethanes in other molds. Thermoplastic (printed) surfaces under urethane rubber need shellac or PVA. Urethane can bond to PLA. Petroleum jelly and powder are hobby fallbacks.

### Cited Findings
- Release is usually not needed for silicone; Ease Release 200 is recommended "for releasing silicone from silicone or other surfaces" — [Mold Star 15 Slow](https://www.smooth-on.com/products/mold-star-15-slow/)
- Ease Release 200 is "a proven release agent for making molds with silicone rubber": brush lightly with a soft brush over all surfaces, follow with a light mist, and let dry 30 minutes. It is recommended before casting polyurethane, polyester and epoxy resins into silicone molds, to prevent mold degradation. Not needed for wax or gypsum — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf)
- Smooth-Cast 300/305/325: Universal Mold Release or Ease Release 200 applied liberally to all contact surfaces (brush, light mist, dry 30 min). Silicone molds usually need none unless casting silicone into them, but release extends mold life — [Smooth-Cast 300](https://www.smooth-on.com/products/smooth-cast-300/); [305](https://www.smooth-on.com/products/smooth-cast-305/); [325](https://www.smooth-on.com/products/smooth-cast-325/)
- VytaFlex (urethane rubber): Universal Mold Release recommended. Porous models (gypsum, concrete, wood, stone) must be sealed (SuperSeal, One Step, Sonite Wax or shellac). Thermoplastics need shellac or PVA — [VytaFlex 20](https://www.smooth-on.com/products/vytaflex-20/)
- EpoxAcast 690: Ease Release 200 or 205 on non-porous surfaces — [EpoxAcast 690](https://www.smooth-on.com/products/epoxacast-690/)
- Which silicones need only Ease Release 200 on a fully UV-cured resin master, and which need a sealer (XTC-3D or Krylon) plus Ease Release 200:
  - "Not Recommended" with Ease Release 200 alone: Mold Star 15 Slow, Mold Star 16 Fast, Mold Star 19T, Mold Star 31T, Dragon Skin 10 (all speeds, including NV), Dragon Skin 20 and 30, Sorta-Clear 12/18, Ecoflex 00-20/00-30, Smooth-Sil 960.
  - "Good" with Ease Release 200 alone: Mold Star 30, Mold Star 20T, Dragon Skin FX-Pro, Ecoflex 00-10/00-35/00-50, Rebound 25/40, Smooth-Sil 936/940/945/950, Sorta-Clear 40, Body Double, Skin Tite, EZ-Brush Vac, Solaris.
  - "Good" with XTC-3D + 200: every product in the table.
  - Krylon + 200 is "Not Recommended" for Mold Star 20T, Smooth-Sil 936/940/945 and Sorta-Clear 40.
  - Source: [Smooth-On UV resin guide](https://smooth-on.com/assets/pdf/Molding%20UV%20Cured%20Resin%20Best%20Practices%20Guide.pdf)
- Two-piece silicone molds: apply a thin release layer to the master and the first half before pouring the second. Mist, dry about 10 min, and reapply before each casting — [Formlabs: How to Make Silicone Molds](https://formlabs.com/blog/how-to-make-silicone-molds/)
- Release on master and first half; for casting resins, dust the mold halves with baby powder and blow out most of it — [MatterHackers](https://matterhackers.com/articles/how-to-use-3d-printing-to-make-two-part-silicone-molds). Dust with cornstarch or talc to help alignment and draw resin into detail — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Hobby reports: sticking was rare with PETG or PLA molds, and melted petroleum jelly was brushed on when needed. A silicone dry-release spray was also suggested — [Hackaday comments](https://hackaday.com/2025/12/16/make-your-own-tires-for-rc-cars) (anecdotal). Stoner Urethane Mold Release E236, one application lasting several pulls, was used on a printed tire mold — [Printables tire mold](https://www.printables.com/model/240545-110-26mm-touring-car-tire-mold-square-pin-tread) **[snippet, unverified]**
- Formlabs used Ease Release 200 and Krylon high-gloss acrylic spray in its printed-mold example, letting them cure or dry fully before filling — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)

### Inferences
- The plugin's report should print a release instruction per material pair:
  - silicone into silicone: Ease Release 200 (mandatory)
  - urethane or epoxy into silicone: Ease Release 200 (recommended)
  - urethane rubber or plastic into a PLA/PETG mold: Universal or Ease Release 200, or a PVA film. Mandatory, because urethane can bond to PLA.
  - silicone into a PLA/PETG mold: Ease Release 200 (recommended)
  - over a sealed master (XTC-3D or acrylic): Ease Release 200 (mandatory)

### Gaps
- No source quantified the PVA film thickness or its effect on dimensions or surface. No release-agent comparison specific to PETG molds was found.

## 11. Cure inhibition: platinum silicone against SLA resin, sulfur, tin, latex, FDM PLA/PETG; sealing

### Takeaway
Platinum (addition-cure) silicone is poisoned by sulfur clays (even when sealed), latex (including gloves), tin-cure silicone residue, freshly cast urethane, epoxy or polyester, and under-cured UV resin. Smooth-On's fix for resin prints: IPA wash, soap and water, at least 6 h full UV post-cure (rotate the print; clear resin preferred), seal with XTC-3D or Krylon, then Ease Release 200. Use Inhibit X or switch to tin-cure if it still fails. FDM PLA/PETG is disputed: a Smooth-On support article lists "PLA/PETG" as a frequent cause, while hobby reports find PLA fine. Always do a test patch.

### Cited Findings
- Inhibitors: "Latex, tin-cure silicone, sulfur clays, certain wood surfaces, newly cast polyester, epoxy, tin cure silicone rubber or urethane rubber". Test by putting rubber on a non-critical area; inhibition shows as gummy or uncured rubber after the cure time. One or more coats of clear acrylic lacquer usually prevents it; let the sealer dry thoroughly. "Even with a sealer, platinum silicones will not work with modeling clays containing heavy amounts of sulfur". "Wear vinyl gloves only. Latex gloves will inhibit the cure" — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf)
- Mold Star 15 "will not cure against surfaces containing sulfur, even when sealed" — [Mold Star 15 Slow](https://www.smooth-on.com/products/mold-star-15-slow/)
- UV resin prints: "platinum silicones are more subject to cure inhibition against a UV cure resin model that is not fully cured". Procedure: dip in 91% IPA, wash with dish soap and water, dry, then UV cure chamber or sunlight "for a minimum of 6 hours", rotating so light hits every surface ("you cannot overexpose the model"). Clear or translucent resin is better; "do not use an opaque resin" for prints to be molded. Deep recesses and pass-throughs that UV cannot reach cause inhibition. Inhibit-X is for "extraordinarily complicated models" and platinum silicone only. Tin-cure silicones are "far less likely to be inhibited by UV cure resin", but they have shorter library life, must be mixed by weight, need vacuum degassing, and cannot be used if final parts will be cast in platinum silicone — [Smooth-On UV resin guide](https://smooth-on.com/assets/pdf/Molding%20UV%20Cured%20Resin%20Best%20Practices%20Guide.pdf); [Smooth-On FAQ 210](https://www.smooth-on.com/support/faq/210/)
- A Smooth-On support article lists causes of tacky platinum silicone: sulfur clays; "Latex, and many urethanes/epoxies that aren't fully cured"; "Tin-cure silicone residue, and some adhesives/tapes"; "Certain 3D-printed resins and PLA/PETG, a very frequent modern cause"; "Condensation/moisture or recently used cleaning solvents". Remedy: test patch, a barrier coat (compatible sealer or thin acrylic or shellac, fully dried), and for prints a full wash, UV post-cure and seal. "Inhibited silicone cannot be 're-cured'" — [Smooth-On knowledgebase article 46](https://support.smooth-on.com/knowledgebase.php?article=46)
- Contradicting evidence for PLA (anecdotal):
  - A user reported no issues with PLA or Accura Xtreme White — [Hubs forum](https://hubs.com/talk/t/objet-3d-printed-molds-vero-materials-for-silicone-injection-help-best-practices/13959) **[snippet, unverified]**
  - Grey resin worked "perfectly" with platinum silicone — [Formlabs forum](https://forum.formlabs.com/t/silicone-mold-making-from-form-1-parts-silicone-cure-inhibition/1579) **[snippet, unverified]**
  - Smooth-On's Mold Star 15 page links a tutorial using tin-cure Mold Star 20T over a 3D-printed PLA model — [Mold Star 15 Slow](https://www.smooth-on.com/products/mold-star-15-slow/)
- In humid conditions (80%+ RH), sealer solvents can take days to dry, or never dry. This comes from a Smooth-On page in search results; the exact page is not confirmed, possibly [Smooth-On FAQ 104 "What is cure inhibition?"](https://www.smooth-on.com/support/faq/104/) **[snippet, unverified; not fetched]**
- Tin-cure silicone molds can inhibit or spoil urethane casts through residual alcohol and water. Smooth-On post-cured Mold Max XLS (tin) mold halves at 200°F/93 °C for 4 h before casting TASK 4 — [Smooth-On venting tutorial](https://www.smooth-on.com/tutorials/venting-silicone-mold-eliminate-bubbles-finished-casting/). OOMOO 30's optional post-cure, 4 h at 150°F (65 °C), "removes residual moisture and alcohol" — [OOMOO 30](https://www.smooth-on.com/products/oomoo-30/)
- OOMOO 30 (tin) inhibitors listed: sulfur clays and latex — [OOMOO 30](https://www.smooth-on.com/products/oomoo-30/)
- A Fab Academy student saw silicone react with a resin print and stay wet after 6 h — [MIT Fab Academy page](https://fab.cba.mit.edu/classes/863.25/people/AwuChen/assignments/week10/index.html) **[snippet, unverified]**

### Inferences
- The plugin's report should carry a compatibility table: casting or mold material × master or mold material, giving "OK", "seal + release" or "test patch".
  - Platinum silicone against SLA resin: "full UV post-cure ≥6 h + XTC-3D or Krylon + Ease Release 200".
  - Platinum silicone against PLA or PETG: "test patch; seal with XTC-3D or acrylic if tacky".
  - Tin silicone against anything except a platinum casting: "OK + release".
- Never put tin silicone and platinum silicone in the same chain. For example, if the final part is Dragon Skin, the mold must not be tin-cure.

### Gaps
- No manufacturer test data on platinum silicone against unsealed FDM PLA, PETG, ABS or ASA was found. The support article's PLA/PETG statement gives no mechanism or test.

## 12. Vacuum degassing against pressure pot

### Takeaway
Silicone, with long pot life, is vacuum-degassed: at least 29 inHg (1 bar); let it rise, break and fall, then 1 more minute (Dragon Skin), or 2–3 min (Mold Star). Fast urethane plastics (pot life 2.5–7 min) are not vacuumed. They are pressure-cast at 60 psi (4.2 kg/cm²) for the full cure. Casting epoxy EpoxAcast 690 must not be vacuumed. Without equipment, vibration (a palm sander for about 5 min) and a thin, high pour help.

### Cited Findings
- Dragon Skin: vacuum degassing recommended; pump "must pull a minimum of 29 inches of mercury (or 1 Bar / 100 KPa)". Leave room for expansion. "Vacuum material until it rises, breaks and falls. Vacuum for 1 minute after material falls" — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf)
- Mold Star 15: vacuum optional, "2-3 minutes at 29 inches of mercury" — [Mold Star 15 Slow](https://www.smooth-on.com/products/mold-star-15-slow/)
- OOMOO 30: "vacuum degassing is not necessary" — [OOMOO 30](https://www.smooth-on.com/products/oomoo-30/)
- Tin-cure silicones are very thick and require vacuum degassing — [Smooth-On UV resin guide](https://smooth-on.com/assets/pdf/Molding%20UV%20Cured%20Resin%20Best%20Practices%20Guide.pdf). This conflicts with the OOMOO 30 page, a low-viscosity (4,250 cps) tin silicone that says vacuum is "not necessary" — [OOMOO 30](https://www.smooth-on.com/products/oomoo-30/). The guide's statement applies to the thicker tin silicones.
- Smooth-Cast 300 and 305: vacuum "not necessary". Best results from pressure casting the whole mold assembly at 60 PSI (4.2 kg/cm²) for the full cure — [Smooth-Cast 300](https://www.smooth-on.com/products/smooth-cast-300/); [305](https://www.smooth-on.com/products/smooth-cast-305/)
- VytaFlex: vacuum degassing not necessary, but it can reduce trapped air if done before pouring — [VytaFlex 20](https://www.smooth-on.com/products/vytaflex-20/)
- EpoxAcast 690: "Do not vacuum the material" — [EpoxAcast 690](https://www.smooth-on.com/products/epoxacast-690/)
- Vibrate the housing (e.g. with a handheld electric sander) to remove bubbles — [Formlabs: How to Make Silicone Molds](https://formlabs.com/blog/how-to-make-silicone-molds/). Hold an orbital palm sander against the table next to the mold for about 5 min — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Hobby tire casters list a vacuum chamber, a pressure pot and a resin syringe as equipment — [Printables tire mold](https://www.printables.com/model/240545-110-26mm-touring-car-tire-mold-square-pin-tread) **[snippet, unverified]**. Several short vacuum pulls, releasing vacuum before cure — [Hackaday comments](https://hackaday.com/2025/12/16/make-your-own-tires-for-rc-cars) (anecdotal)

### Inferences
- The report should state "degas: vacuum / pressure / none" per material. Warn when pot life is shorter than (mix 1–3 min + degas 3–5 min + pour), as with Smooth-Cast 300's 3 min pot life.
- A printed mold that goes in a pressure pot must stay closed under 60 psi external pressure. Air sealed in FDM infill cells may push through thin cavity walls when vacuum is applied to a filled mold. Prefer degassing the mixed material, not the filled FDM mold. This is my reasoning, not sourced; worth a warning.

### Gaps
- No source compared bubble counts for vacuum against pressure in printed molds, or rated printed molds for pressure-pot use.

## 13. Typical hobby products: data for the material table

### Takeaway
Smooth-On product pages and bulletins give everything the generator needs per material: mix ratio by volume and weight, SG and specific volume, pot life, cure time, Shore hardness, shrinkage and viscosity. The fetched values follow. Specific volume in cu in/lb equals 27.68/SG, so storing SG is enough.

### Cited Findings
| Product (type) | Mix by volume | Mix by weight | SG g/cc | Spec. vol. cu in/lb | Pot life | Cure / demold | Hardness | Shrinkage in/in | Viscosity cps | Source |
|---|---|---|---|---|---|---|---|---|---|---|
| Mold Star 15 Slow (Pt silicone) | 1A:1B | 1A:1B | 1.18 | 23.5 | 50 min | 4 h | 15A | <.001 | 12,500 | [Smooth-On](https://www.smooth-on.com/products/mold-star-15-slow/) |
| Dragon Skin 10 Very Fast (Pt) | 1:1 | 1:1 | 1.07 | 25.8 | 4 min | 30 min | 10A | <.001 | 23,000 | [Bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf) |
| Dragon Skin 10 Fast (Pt) | 1:1 | 1:1 | 1.07 | 25.8 | 8 min | 75 min | 10A | <.001 | 23,000 | [Bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf) |
| Dragon Skin 10 Medium (Pt) | 1:1 | 1:1 | 1.07 | 25.8 | 20 min | 5 h | 10A | <.001 | 23,000 | [Bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf) |
| Dragon Skin 10 Slow (Pt) | 1:1 | 1:1 | 1.07 | 25.8 | 45 min | 7 h | 10A | <.001 | 23,000 | [Bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf) |
| Dragon Skin 15 (Pt) | 1:1 | 1:1 | 1.07 | 25.8 | 40 min | 7 h | 15A | <.001 | 21,000 | [Bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf) |
| Dragon Skin 20 (Pt) | 1:1 | 1:1 | 1.08 | 25.6 | 25 min | 4 h | 20A | <.001 | 20,000 | [Bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf) |
| Dragon Skin 30 (Pt) | 1:1 | 1:1 | 1.08 | 25.7 | 45 min | 16 h | 30A | <.001 | 20,000 | [Bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf) |
| OOMOO 30 (tin silicone) | 1A:1B | 100A:130B | 1.34 | 20.6 | 30 min | 6 h | 30A | 0.0025 | 4,250 | [Smooth-On](https://www.smooth-on.com/products/oomoo-30/) |
| VytaFlex 20 (urethane rubber) | 1A:1B | 1A:1B | 1.00 | 27.7 | 30 min | 16 h | 20A | <.001 | 1,000 | [Smooth-On](https://www.smooth-on.com/products/vytaflex-20/) |
| Smooth-Cast 300 (urethane plastic) | 1A:1B | 100A:90B | 1.05 | 26.4 | 3 min | 10 min (7–10) | 70D | 0.01 | 80 | [Smooth-On](https://www.smooth-on.com/products/smooth-cast-300/) |
| Smooth-Cast 305 (urethane plastic) | 1A:1B | 100A:90B | 1.05 | 26.4 | 7 min | 30 min (30–40) | 70D | 0.0065 | 80 | [Smooth-On](https://www.smooth-on.com/products/smooth-cast-305/) |
| Smooth-Cast 325 (urethane plastic, ColorMatch) | 1A:1B | 115A:100B | 1.07 | 25.9 | 2.5 min | 10 min | 72D | 0.01 | 100 | [Smooth-On](https://www.smooth-on.com/products/smooth-cast-325/) |
| EpoxAcast 690 (casting epoxy) | — (weigh only) | 100A:30B | 1.10 | 25 | 5 h | 24 h | 80D | 0.002 | 280 | [Smooth-On](https://www.smooth-on.com/products/epoxacast-690/) |
| XTC-3D (print coating) | 2A:1B | 100A:42B | 1.09 | — | 10 min | 3.5–4 h | 80D | — | — | [Smooth-On](https://www.smooth-on.com/products/xtc-3d/) |

- Further data:
  - Dragon Skin tensile strength: 475 psi (10), 537 psi (15), 550 psi (20), 500 psi (30). Elongation: 1000%, 771%, 620%, 364%. Die B tear: 102, 112, 120, 108 pli. Service temperature −65 to +450°F (−53 to +232 °C). All values after 7 days at 23 °C — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf)
  - Mold Star 15 Slow: tensile 400 psi, elongation 440%, Die B tear 88 pli — [Smooth-On](https://www.smooth-on.com/products/mold-star-15-slow/)
  - OOMOO 30: tensile 240 psi, elongation 250%, Die B tear 40 pli, useful range −65 to 400°F — [Smooth-On](https://www.smooth-on.com/products/oomoo-30/)
  - VytaFlex 20: tensile 200 psi, elongation 1,000%, Die C tear 60 pli. Do not cure below 65°F/18 °C. The series also comes in 10A, 30A, 40A, 45A, 50A and 60A — [Smooth-On](https://www.smooth-on.com/products/vytaflex-20/)
  - Smooth-Cast 300/305/325: HDT 120°F (49 °C) — [300](https://www.smooth-on.com/products/smooth-cast-300/), [305](https://www.smooth-on.com/products/smooth-cast-305/), [325](https://www.smooth-on.com/products/smooth-cast-325/)
  - EpoxAcast 690: HDT 115°F — [Smooth-On](https://www.smooth-on.com/products/epoxacast-690/)
- Handling:
  - Urethanes absorb atmospheric moisture. Store and use at 73°F/23 °C (VytaFlex: below 50% RH). Use clean metal, glass or plastic tools — [Smooth-Cast 300](https://www.smooth-on.com/products/smooth-cast-300/); [VytaFlex 20](https://www.smooth-on.com/products/vytaflex-20/)
  - Smooth-Cast 325 ColorMatch: 0.5–1% pigment by Part B weight for rich color, about 0.1% for translucency — [Smooth-Cast 325](https://www.smooth-on.com/products/smooth-cast-325/)
  - Dragon Skin: do not cure below 65°F/18 °C. Silicone Thinner should not exceed 10% by weight of A+B — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf)
- Mold Max 25 (tin silicone) uses a 100A:5B mix ratio — [Smooth-On tutorial](https://www.smooth-on.com/tutorials/mold-max-25-create-2-silicone-mold/) **[snippet, unverified]**
- Prusa used Lukopren N Super (condensation-cure silicone, about 24 h cure) — [Prusa guide](https://blog.prusa3d.com/the-beginners-guide-to-mold-making-and-casting_31561/)

### Inferences
- Check: 27.68/SG reproduces every listed specific volume (1.18→23.46, 1.07→25.87, 1.34→20.66, 1.05→26.36, 1.00→27.68, 1.10→25.16). The constant is 453.6 g/lb ÷ 16.387 cm³/in³. The plugin can store SG only and derive cu in/lb for users who think in Smooth-On units.
- Store per material: type (Pt silicone / tin silicone / urethane rubber / urethane plastic / epoxy), mix ratios, SG, pot life, demold time, hardness, shrinkage, viscosity, degas method, post-cure temperature, max section thickness (epoxy), inhibition class, and recommended release.

### Gaps
- PMC-121/30: the guessed product URL returned 404, so it has no verified data. Mold Star 16 Fast and Mold Star 30, OOMOO 25, VytaFlex 30/40/60 and Smooth-Cast 320/326/327 were not fetched. Mold Star 30 data I remember (1A:1B, 45 min pot life, 6 h cure, 30A) is **[memory, unverified]**.

## 14. Shore hardness for RC tires, and how hobbyists cast RC tires

### Takeaway
Hobby practice uses urethane rubber of about 30–40A for soft outdoor and crawler tires and about 60A for carpet or high speed. Very soft silicone (down to 0A) with foam inserts is used on crawlers but wears and tears faster. TPU filament is too hard for tires. Molds are 3D-printed negatives (ring and core); urethane tires can bond straight onto PLA hubs.

### Cited Findings
- "40A urethane rubber has a feel fairly similar to outdoor soft tire compounds such as JConcepts green and Proline M3". 40A is too soft for carpet (tread wears in minutes). 60A is firmer and "a great choice … on carpet" — [Printables 1/10 touring car tire mold](https://www.printables.com/model/240545-110-26mm-touring-car-tire-mold-square-pin-tread) **[snippet, unverified; page refused fetch]**
- Smooth-On urethane at 30 or 40A, with a 24 h wait before demolding — [Printables XRP tire](https://www.printables.com/model/924409-xrp-siliconurethane-molded-tire-upgrade) **[snippet, unverified]**
- Hobbyists' material choices (reader comments, anecdotal) — [Hackaday comments](https://hackaday.com/2025/12/16/make-your-own-tires-for-rc-cars):
  - 0A silicone with foam inside for crawlers: wears faster but outperforms the alternatives.
  - Soft silicones grip but can tear on pavement at speed.
  - VytaFlex 60 for 50–60 km/h: bonds to PLA, takes color, workable pot life.
- "TPU … for tires … is actually much too rigid and stiff", giving poor grip — [Make:](https://makezine.com/article/digital-fabrication/3d-printing-workshop/how-to-3d-print-a-mold-to-cast-your-own-r-c-tires-at-home/)
- Printed TPU hub (95A) plus cast tire. Liquid urethane gave "a very grippy tire", and the glassy tire surface from the PVA mold had to be roughened — [Eleccelerator](https://eleccelerator.com/3d-printed-molds-for-small-robot-wheels/)
- Hollow cast silicone tires: lower weight, more flexibility — [Instructables: Grippy, Hollow, Silicone Tires](https://www.instructables.com/Grippy-Hollow-Silicone-Tires-for-Robots-and-RC) **[snippet, unverified]**
- Making consistent foam inserts is hard — [RC Tech forum](https://www.rctech.net/forum/nitro-road/251367-how-make-your-own-foam-wheels-2.html) **[snippet, unverified]**
- The only RCCrawler thread found was a general molding thread. A member's expanding-foam attempt failed, and they moved to a two-piece silicone mold — [RCCrawler](https://www.rccrawler.com/forums/threads/does-anyone-mold-or-cast-their-own-stuff.532964/latest) **[snippet, unverified]**
- Silicone toner-powder pigment: use breathing protection and keep it away from ignition sources — [Hackaday comments](https://hackaday.com/2025/12/16/make-your-own-tires-for-rc-cars) (anecdotal)

### Inferences
- Tire presets:
  - Crawler: VytaFlex 20–30 (20–30A), foam insert, soft tread.
  - Outdoor bash or touring: 40A.
  - Carpet or high speed: 60A.
  - Silicone (Dragon Skin 10–30, Mold Star 15) only for low speed or crawl, with mechanical retention because it does not bond.
- Ring-mold layout:
  - Outer tread ring split radially (2–4 segments, which demold over tread lugs).
  - Inner core forming the bead and inner carcass, or the printed hub itself as the core when bonding urethane to PLA.
  - Bottom plate that locates both concentrically with a spigot.
  - Top plate with a sprue at one side (bottom fill if possible) and vents at the 180° position and at every tread-block top.
- Expose the tread lug depth and the carcass wall thickness as parameters. Check the carcass thickness against a minimum (for example ≥1.5–2 mm for urethane 20–40A; inferred, not sourced).

### Gaps
- No controlled source linked Shore hardness to RC tire performance. Everything here is hobbyist opinion. The RCCrawler tire-casting threads and NickCNC or Build It Better design details were not found in text form.

## 15. Computing and reporting the resin needed (volume × density; mix by weight and by volume)

### Takeaway
Mass = (cavity + sprue + vents + funnel fill + waste) volume × mixed SG. Split by the weight ratio (A share = wA/(wA+wB)) or by the volume ratio. Smooth-On's "specific volume" (cu in/lb) is the same as 27.68/SG. Make's shortcut (cm³ ≈ g; cu in × 17 ≈ g) assumes SG ≈ 1.04 and under-reads dense silicones such as OOMOO 30 (SG 1.34).

### Cited Findings
- Make's silicone quantity rule: volume = L × W × H; in cm³ this equals grams of silicone; multiply cubic inches by 17 to get cm³ (grams) — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Smooth-On publishes SG (g/cc) and specific volume (cu in/lb) for every product (values in §13) — e.g. [Smooth-Cast 300](https://www.smooth-on.com/products/smooth-cast-300/)
- Mix ratios differ by volume and by weight for some products (Smooth-Cast 300/305: 1A:1B by volume, 100A:90B by weight; Smooth-Cast 325: 1A:1B by volume, 115A:100B by weight; OOMOO 30: 1A:1B by volume, 100A:130B by weight) — [300](https://www.smooth-on.com/products/smooth-cast-300/), [325](https://www.smooth-on.com/products/smooth-cast-325/), [OOMOO 30](https://www.smooth-on.com/products/oomoo-30/)
- Some products must be weighed: EpoxAcast 690 needs a digital gram scale ("do not … measure by volume") — [EpoxAcast 690](https://www.smooth-on.com/products/epoxacast-690/). Tin-cure silicones must be mixed by weight on a gram scale — [Smooth-On UV resin guide](https://smooth-on.com/assets/pdf/Molding%20UV%20Cured%20Resin%20Best%20Practices%20Guide.pdf)
- Mixing: Dragon Skin 3 min (60 s for 10 Very Fast), scraping sides and bottom; straight-sided, flat-bottom containers — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf). EpoxAcast 690: 3 min, then pour into a clean container and mix again — [EpoxAcast 690](https://www.smooth-on.com/products/epoxacast-690/)

### Inferences
- Report format per pour:
  - V_cavity, V_sprue+runner, V_vents, V_funnel to the fill line, and V_total.
  - Mass = V_total × SG.
  - Part A and Part B in grams (weight ratio) and in mL (volume ratio).
  - The same in Smooth-On units: lb = in³ / specific volume.
  - A suggested batch with a waste allowance (for example +10–15% for cup and stick losses; not sourced).
- Worked example (my arithmetic): cavity 50 cm³ + sprue and vents 5 cm³ = 55 cm³.
  - VytaFlex 20 (SG 1.00, 1:1 by weight): 55 g, i.e. 27.5 g A + 27.5 g B.
  - Smooth-Cast 300 (SG 1.05, 100:90 by weight): 57.75 g, i.e. 30.4 g A + 27.4 g B, or 27.5 mL + 27.5 mL by volume.
- Silicone box pour: V = inner box volume up to the fill line − master volume − volume of keys, pins and parting board inside the pour. Do it per half for two-part molds; the second pour also subtracts the first half.
- `measure` already gives volumes, so the plugin only needs the SG and ratio table to report grams and mL.

### Gaps
- No source gave a standard waste allowance, or how much material stays in sprue and vents for typical hobby molds.

## 16. Checks a CAD tool can run before printing a mold

### Takeaway
Pre-print checks the sources support:
- undercuts or negative draft along each half's pull direction (stricter for rigid molds and rigid castings)
- air traps: every local high point in the pour orientation needs a vent
- fill from the lowest point
- thin sections (very thin or very thick sections are both a problem: slow cure versus exotherm)
- sharp internal corners and narrow far-reaching features, which trap air and tear silicone
- printability of the mold parts without supports
- shrinkage and material-pair compatibility (inhibition, release)

### Cited Findings
- Undercuts limit the mold type: compression molds need none; injection two/multi-part molds tolerate "minor undercuts"; eggshell molds handle "large undercuts and holes" — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)
- Silicone tolerates 90° walls and light undercuts; for reusable molds, minimise flexing — [Formlabs: How to Make Silicone Molds](https://formlabs.com/blog/how-to-make-silicone-molds/). Orient seams so each half pulls straight back with little flexing; internal channels are not suitable — [MatterHackers](https://matterhackers.com/articles/how-to-use-3d-printing-to-make-two-part-silicone-molds)
- Air traps: vents "over the highest points in the top half of the mold" — [Smooth-On venting tutorial](https://www.smooth-on.com/tutorials/venting-silicone-mold-eliminate-bubbles-finished-casting/). Vents "at any spot where air could trap" — [Prusa guide](https://blog.prusa3d.com/the-beginners-guide-to-mold-making-and-casting_31561/). Vents in bubble-prone folds — [Make: Primer](https://makezine.com/projects/primer-moldmaking/). Add vents where bubbles get trapped — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)
- Fill direction: cavity fills from the bottom while air leaves at the top — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/). Pour at the lowest point — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf)
- Section thickness:
  - Casting epoxy maximum 3/8" (0.95 cm); thin sections (≤1/4") cure slowly — [EpoxAcast 690](https://www.smooth-on.com/products/epoxacast-690/)
  - Thin, low-mass urethane castings take longer to cure — [Smooth-Cast 300](https://www.smooth-on.com/products/smooth-cast-300/)
  - Remove thin far-extending parts and cast them separately — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
  - Silicone walls under ¾" can deform under poured resin — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)
- Keys or features that are too small or deep create suction or tear silicone — [MatterHackers](https://matterhackers.com/articles/how-to-use-3d-printing-to-make-two-part-silicone-molds)
- Staircased printed drafts can catch on demold — [Nexa3D](https://support.nexa3d.com/hc/en-us/articles/15661204453403-Design-for-Freeform-Injection-Molding) **[snippet, unverified]**
- MoldForge (Blender) ships "undercut warnings" — [MoldForge](https://extensions.blender.org/add-ons/moldforge/) **[snippet, unverified; page refused (403)]**

### Inferences
- Proposed `mold.check` list, using SolidCraft's existing tools where possible:
  1. **Draft and undercut** per mold part along its pull direction, with `inspect.draft`. Thresholds from §2 depend on mold and casting rigidity. Report the area of negative-draft faces.
  2. **Air traps.** In pour orientation (gravity −Z), find local maxima of the cavity's top surface: vertices or faces whose neighbours are all lower, or concave-down pockets. Each must be within about a vent radius of a vent; flag any without. Also flag the sprue entry if it is not at or near the global minimum when "bottom fill" is chosen.
  3. **Thin and thick sections.** Sample inscribed-sphere or ray thickness of the casting. Warn below a minimum (for example 1–1.5 mm for urethane plastics; inferred), and above the material's maximum (EpoxAcast 690 9.5 mm; PLA-mold exotherm warning at about 10 mm; inferred).
  4. **Sharp internal corners** of the casting (sharp external edges of the mold) and narrow slots: flag edges with dihedral below about 60° and a fillet radius below about 0.5 mm (inferred thresholds) as air-trap and tear risks.
  5. **Silicone wall**: minimum distance from master to box wall and top ≥10–13 mm (Smooth-On or Formlabs), warn below 19 mm for rigid-resin casting (Make).
  6. **Printability**: each part's downward-facing faces against the overhang limit in its print orientation (parting face up), plus a wall-thickness minimum against nozzle width (0.4 mm, so at least 2–4 lines).
  7. **Keys and fit**: clearance on keys and sockets, and keys not crossing sprue or vents.
  8. **Material pair**: inhibition class (Pt silicone vs SLA, PLA/PETG, tin), release needed, heat-cure and post-cure temperature vs print-material HDT, pot life vs degas time, and shrinkage compensation applied.

### Gaps
- No source gave numeric thresholds for "thin section" in hobby urethane castings, or sharp-corner radii. The values above are proposals to tune.

## 17. Existing tools to learn from

### Takeaway
There are several Blender add-ons: MoldForge (free, GPL, 2–4 part splits, clamp wings, pour funnels, vents, keyed base plate, undercut warnings), plus the paid MouldCast Studio and FormArmor Pro, and MoldMaker. OpenSCAD has the old parametric two-part generator. Fusion 360 has no automatic hobby mold generator; its marketplace mold apps target industrial mold bases. No Meshmixer "make mold" command was found. The feature lists show what users expect: split parts, keys, funnel and vents, clamp tabs, undercut warnings, STL export.

### Cited Findings
- MoldForge: free, GPL-licensed Blender add-on (Blender 5.1+); 2–4 part splits; heals and remeshes non-manifold or heavy scans; adds clamp wings, pour funnels and air vents, a detachable keyed base plate, and undercut warnings; exports STL — [MoldForge](https://extensions.blender.org/add-ons/moldforge/) **[snippet, unverified; page refused (403)]**
- MouldCast Studio (paid Superhive add-on): workflow from generating the mold system to exporting mold parts as STL — [Superhive](https://superhivemarket.com/products/mouldcast) **[snippet, unverified]**
- FormArmor Pro ($49): automatic or manual split planes, registration keys, batch STL export — [Superhive](https://superhivemarket.com/products/formarmorpro) **[snippet, unverified]**
- MoldMaker: a Blender add-on that builds mold systems as named collections; its web app was in private beta — [MoldMaker](https://moldmaker.pages.dev/blender) **[snippet, unverified]**
- OpenSCAD: Jason Webb's parametric two-part mold generator (2012), square (optionally rounded) or circular molds, with OBJECT_* variables set to the STL's size — [STLFinder mirror](https://stlfinder.com/model/parametric-two-part-mold-generator-for-openscad-6lsfxWZe/80639) **[snippet, unverified]**. Imported STLs with degenerate features can break OpenSCAD booleans — [OpenSCAD mailing list](https://lists.openscad.org/empathy/thread/BGWEHL4R7TMEP3X4E5KRL6L2XQ4QR22Q) **[snippet, unverified]**
- A Python script turns an STL into upper and lower halves with sprue, runner, gate, vents and alignment dowels — [Gears of Resistance substack](https://gearsofresistance.substack.com/p/when-pretty-renders-lie) **[snippet, unverified]**
- Fusion 360: search found no automatic two-part generator. Marketplace "mold" add-ins (e.g. AIG Mold Wizard) build catalog mold bases. Purdue publishes manual mold templates for Fusion and Onshape — [Purdue Fusion template PDF](https://purdue.edu/trails/wp-content/uploads/2024/11/6-2_MoldTemplate_Fusion-v1.pdf), [Purdue Onshape PDF](https://purdue.edu/trails/wp-content/uploads/2024/11/7-Creating-a-Mold-in-Onshape.pdf) **[snippet, unverified]**
- Formlabs' 10-step printed-mold design workflow (§1) is the clearest written procedure from a vendor — [Formlabs casting guide](https://formlabs.com/blog/casting-silicone-guide/)

### Inferences
- What hobby users expect from SolidCraft's mold plugin: N-part split with automatic parting surface, key placement, funnel and vents, clamp tabs or bolt flanges, a detachable base, undercut warnings, and per-part STL export. Because SolidCraft works on B-rep solids, it can add what mesh tools lack: exact draft analysis, parametric clearances, shrinkage scaling, and material-aware reports (grams, mix, release, inhibition).

### Gaps
- No Meshmixer mold feature or tutorial was found (searches returned only general silicone-molding guides). No current Fusion add-in for hobby two-part molds was confirmed. MoldForge's defaults (key sizes, wall thickness) could not be read because the page refused fetching.

## 18. Safety (ventilation, gloves, exotherm)

### Takeaway
Work with room-size ventilation, safety glasses, long sleeves and gloves. Use vinyl or nitrile gloves, not latex, with platinum silicone. Use a respirator for epoxy and for sanding. Thick or large epoxy and urethane masses (and XTC-3D left in the cup) can overheat. Mix in suitable containers, pour without delay, and let hot castings cool.

### Cited Findings
- Smooth-Cast 300 and 305: room-size ventilation or a nearby forced-air outlet; safety glasses, long sleeves, rubber gloves; large castings may be hot after cure, so let them cool; dust mask when machining — [Smooth-Cast 300](https://www.smooth-on.com/products/smooth-cast-300/); [305](https://www.smooth-on.com/products/smooth-cast-305/)
- Dragon Skin: "room size" ventilation, glasses, sleeves; "Wear vinyl gloves only. Latex gloves will inhibit the cure"; flush eyes for 15 min if splashed — [Dragon Skin bulletin](https://www.smooth-on.com/tb/files/DRAGON_SKIN_SERIES_TB.pdf)
- EpoxAcast 690: NIOSH-approved respirator recommended; large batches risk high exotherm and curing in the cup; cooler rooms for large pours; pour in layers — [EpoxAcast 690](https://www.smooth-on.com/products/epoxacast-690/)
- XTC-3D: mixed material is highly exothermic; do not mix in glass or foam containers; move it outdoors if it heats; respirator when sanding — [XTC-3D](https://www.smooth-on.com/products/xtc-3d/)
- VytaFlex and Smooth-Cast 325: industrial use only, Prop 65 warning — [VytaFlex 20](https://www.smooth-on.com/products/vytaflex-20/); [Smooth-Cast 325](https://www.smooth-on.com/products/smooth-cast-325/)
- Wear eye protection, gloves and an apron in a ventilated area; some thickening fillers are toxic; a respirator is recommended — [Make: Primer](https://makezine.com/projects/primer-moldmaking/)

### Inferences
- The plugin's report should end with fixed safety lines per material class:
  - urethane: ventilation, gloves, keep moisture out, hot thick castings
  - epoxy: respirator, maximum section thickness, do not leave mixed mass in the cup
  - platinum silicone: vinyl or nitrile gloves, no latex
  - all: demold before any heat post-cure if the mold is PLA

### Gaps
- Safety data sheets (isocyanate exposure for urethanes, sensitisation for epoxies) were not fetched. The product pages did not mention isocyanates.
