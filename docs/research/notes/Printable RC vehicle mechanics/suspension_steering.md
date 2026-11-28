# Vehicle suspension and steering mechanics: from real vehicle dynamics to RC and FDM-printable generators (OmiGears)

Source-quality legend used below: **[fetched]** = page or PDF read in full during this research; **(search summary)** = fact taken from a search-engine summary of the linked page, not read in full, so attribution is less certain. Product titles and part numbers are cited as data points, not as standards. All numeric "worked examples" in the Inferences sections were computed for these notes and are labelled as such.

## 1. Independent suspension types and their geometry rules (camber gain, roll centre, scrub radius, KPI, caster/trail, toe, bump steer, anti-squat/anti-dive); which matter at RC scale and how RC simplifies them

### Takeaway
All independent layouts reduce to a few constructions: the front-view instant centre (IC) sets camber gain and the roll centre; the side-view IC sets anti-squat/anti-dive; the steering axis (caster, KPI) sets trail, scrub radius and steer-induced camber; the tie-rod pickup points set bump steer. RC cars keep the same geometry but build it from a lower arm on two hinge pins, an upper turnbuckle "camber link" with ball ends, hinge-pin inserts that tilt the pin axes (toe, anti-squat, kick-up), and C-hubs or caster blocks. Total caster is the sum kick-up + insert + block, for example 11° + 0.5° + 15° = 26.5°.

### Cited Findings
**Double wishbone / SLA (real vehicles)**
- The front-view IC is found by extending the two wishbone lines. Its distance from the wheel sets the camber-change rate: a short IC gives large camber gain, a long one small gain, and a very distant one (F1-like) a gentle, near-linear curve. The upper arm is usually shorter (SLA) so the wheel gains negative camber in jounce, and double wishbones keep adding negative camber to full jounce, unlike MacPherson struts. In body roll the lightly loaded inside wheel gains positive camber and the loaded outside wheel negative camber — [Wikipedia: Double wishbone suspension](https://en.wikipedia.org/wiki/Double_wishbone_suspension); [GRM forum thread](https://grassrootsmotorsports.com/forum/grm/theoretical-engineering-question-about-front-suspe/4815/page1) (search summary)
- The roll centre is where the lines from the tyre contact patches through the ICs cross the vehicle centre plane — [Wikipedia: Double wishbone suspension](https://en.wikipedia.org/wiki/Double_wishbone_suspension) (search summary)
- Forum opinion: too much camber gain loses braking traction as the suspension compresses — [GRM forum thread](https://grassrootsmotorsports.com/forum/grm/theoretical-engineering-question-about-front-suspe/4815/page1) (search summary)

**Other independent types**
- Swing axle: the roll centre sits very high, giving jacking and camber change in corners — [HandWiki: Swing axle](https://handwiki.org/wiki/Engineering:Swing_axle) (search summary). Camber change is large because the jointed half-shaft has a short radius, and the camber shift can cut rear grip and push the car toward oversteer — [Wikipedia: Swing axle](https://en.wikipedia.org/wiki/Swing_axle) (search summary)
- Pure trailing arm: roll centre at ground level and IC at infinity, so essentially no camber change relative to the body — [SlideShare: Trailing arm](https://www.slideshare.net/slideshow/trailing-arm/47633884) (search summary). Body roll tilts the wheels with the body, which pushes toward understeer, and car makers largely abandoned it — [Autozine: suspension](https://www.autozine.org/technical_school/suspension/tech_suspension21.htm) (search summary)
- Semi-trailing arm: the pivot axis is angled "typically around 50 to 70 degrees" (the summary does not say which reference axis), so the arm is part trailing and part transverse. The transverse part acts like a swing axle, the two effects partly cancel for near-neutral steering, and the cost is camber change through travel — [Autozine](https://www.autozine.org/technical_school/suspension/tech_suspension21.htm) (search summary). The designer can place the roll centre and IC to tune camber curves and roll gradient — [SlideShare: Trailing arm](https://www.slideshare.net/slideshow/trailing-arm/47633884) (search summary)
- MacPherson strut: the strut is a structural locating member, and a lower arm or links locate the bottom of the wheel carrier — [evkx.net: suspension layouts](https://evkx.net/technology/suspension/construction/) (search summary). An analytical comparison of IC, roll centre and camber gain for McPherson, double wishbone and swing axle exists — [Bucchi et al. 2022, Univ. Padua](https://www.research.unipd.it/retrieve/3a7b5d72-20c0-45dc-86e5-3e72ec61923f/Bucchi2022analytical.pdf) (search summary; not read)

**Steering-axis terms**
- Caster is the angle of the steering axis from vertical in side view — [Wikipedia: Caster angle](https://en.wikipedia.org/wiki/Caster_angle) (search summary). KPI is the angle between the steering pivot line and the road-perpendicular in front view — [MVW Autotechniek](https://www.mvwautotechniek.nl/en/wheel-alignment) (search summary)
- Scrub radius is the front-view distance between the kingpin axis's ground intersection and the contact-patch centre — [Wikipedia: Scrub radius](https://en.wikipedia.org/wiki/Scrub_radius); [Suspension Secrets](https://suspensionsecrets.co.uk/tag/kpi) (search summary). Altair defines caster trail as the longitudinal (X) distance between the tyre patch point and the kingpin ground point, with scrub radius positive when the kingpin ground point is inboard of the patch — [Altair MotionView: Scrub radius and caster trail](https://help.altair.com/hwdesktop/hwx/topics/motionview/sdf_scrub_radius_and_caster_trail_r.htm) (search summary)
- KPI and caster both self-centre the steering, and KPI also generates scrub radius — [Low-Offset: King pin inclination](https://low-offset.com/workshop/king-pin-inclination) (search summary). Changing camber mainly changes KPI, with little effect on scrub — [HPAcademy forum](https://www.hpacademy.com/forum/motorsport-wheel-alignment-fundamentals/show/double-wishbone-and-kingpin-angle/) (search summary). An anecdotal pairing is about 5° caster with 10° KPI — [Eng-Tips](https://www.eng-tips.com/viewthread.cfm?qid=113181) (search summary)
- Ideally the kingpin centreline extended to the ground meets the tyre's contact centre (zero scrub) — [Wikipedia: Ackermann steering geometry](https://en.wikipedia.org/wiki/Ackermann_steering_geometry) [fetched]

**Bump steer**
- The linearity of the bump-steer curve "relies on the relationship of the control arms and tie rod pickup points", and arm and rod lengths also matter. Each part follows an arc, so its effective length changes, and the longest parts change least. Corrections are tie-rod length changes "in the range of millimeters", or moving the rack or pitman-arm point. Cars with live axles "tend to not have true bump steer" when both wheels rise equally — [Wikipedia: Bump steer](https://en.wikipedia.org/wiki/Bump_steer) [fetched]

**Anti-squat / anti-dive (link and IC method)**
- Anti-squat comes from the side-view IC (where the extended links meet), measured against a 100% line drawn from the rear contact patch to CG height above the front axle. "100% anti-squat results in no movement under acceleration"; above 100% the rear rises and below 100% it squats. Anti-dive is the mirror construction at the front — [Crawlpedia 4-link guide](https://crawlpedia.com/4_link_suspension.htm) [fetched]

**RC conventions — Tekno RC Vehicle Set Up Guide (1/8 and 1/10 race kits)**
- **Camber link and camber gain:** "A camber link that is shorter than the distance between the hinge pins will produce a negative camber effect as the suspension is compressed. A camber link that is exactly the same length as the distance between the hinge pins will produce no camber change." A shorter link gives more camber gain, more steering entering corners and more traction but less stability; a longer link gives less gain, more stability and slower response — [Tekno Setup Guide p.2](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Roll centre:** set by the camber-link holes on the shock tower. Upper holes give a lower roll centre (more steering entering, more responsive); lower holes give a higher roll centre (less steering, best in high grip). A lower roll centre "will generally produce more grip due to the chassis rolling", and the closer the roll axis is to the CG, the less the chassis rolls — [Tekno p.2](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]. Lowering the whole rear hinge pin lowers the rear roll centre — [RC Tech Xray thread](https://www.rctech.net/forum/nitro-off-road/825560-xray-buggy-setup-guide-printthread.html) (search summary)
- **Caster:** "the angle of the front steering block with respect to a line perpendicular to the ground", whose main purpose is self-centring. "Total caster angle is dependent on the front kick up angle and inner hinge pin inserts... (ie: 11 deg front kick up + .5 deg double dot insert downwards + 15 deg caster blocks = 26.5 deg total caster angle)". More laid-back caster gives more effective camber change when steered, because "the tops of the wheels both lean towards the inside of the corner". Use steeper caster on slippery, rough tracks and shallower caster on smooth, high-grip tracks. Higher caster needs less static negative camber — [Tekno p.1](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Toe:** inboard toe comes from "altering the angle of the suspension arm at the inner hinge pin... changed with various hinge pin inserts" (called "sweep" at the front). Outboard toe comes from steering-rod length at the front, or from rear hub-carrier inserts. "Rear wheels should only have varying degrees of toe in" — [Tekno pp.3, 5](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Anti-squat:** "the angle of the rear lower suspension arm when viewed from the side... the back of the arm is lower than the front." It lets a soft rear spring be used without excessive squat, because part of the weight transfer is absorbed by the arm motion. More anti-squat gives more rear traction on power and suits smooth, high-grip tracks — [Tekno p.5](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]. More anti-squat means more forward traction — [CompetitionX quick setup guide](https://www.competitionx.com/rc-quick-setup-guide/) (search summary)
- **Front kick-up:** adjusts weight transfer to the front under braking or off-throttle, and changes caster. More kick-up makes the front drop more under braking, handles bumps better and reduces steering response — [Tekno p.6](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Wheelbase and arm length via pin spacers:** "1mm spacers and 2mm spacers, along with 5mm of empty space around the rear hub... 6 different settings". Rear arm length is changed by moving the rear outer hinge pin. Front arm sweep angles the driveshafts and changes on/off-power behaviour — [Tekno pp.5–6](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Ride height and droop:** ride height is set with shock preload collars and measured on the flat chassis after dropping the car from about 6 inches. Droop is "measured from the shocks mounting points and is adjusted by turning the droop screw located in the suspension arms" — [Tekno pp.1–2](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]

### Inferences
**Which real-vehicle quantities an RC generator must expose**
- The Tekno guide's adjustment list is a ready list of the geometry an RC generator should parameterise: camber, total caster (kick-up + insert + block), ride height, droop, roll centre/camber gain (camber-link positions), toe (pin inserts, link length), Ackermann, bump steer, steering stops, anti-squat, wheelbase spacers, arm sweep, kick-up and shock positions.
- KPI and scrub radius are not tuning items in that guide. In RC they are fixed by the part design (C-hub/knuckle geometry), so the generator should compute and report them rather than offer them as setup knobs.

**Front-view kinematics (computable in 2D for the generator)**
- **IC:** the intersection of line(U_in, U_out) and line(L_in, L_out), where U and L are the upper and lower arm pivots projected on the y–z plane. FVSA is the horizontal distance from the wheel centre plane to the IC.
- **Camber gain:** the upright rotates about the IC, so dγ/dz ≈ 1/FVSA rad per unit of wheel travel, or 57.3/FVSA °/mm. Example (computed): FVSA = 150 mm gives 0.38°/mm, so 10 mm of bump gives about 3.8°.
  - Parallel, equal-length arms put the IC at infinity, so there is zero camber change relative to the chassis and the wheel camber in roll equals the body roll angle.
  - This is the Tekno "link equals pin spacing" case. A link shorter than the pin spacing (an SLA) moves the IC inboard and adds negative camber in bump.
- **Roll centre height:** with the contact patch at (y_c = track/2, 0) and the IC at (y_IC, z_IC), h_rc = z_IC · y_c / (y_c − y_IC). With parallel arms that are also horizontal, h_rc = 0.

**Steering-axis formulas (derived from the definitions above)**
- Take r as the loaded wheel radius and λ as KPI. Let d be the lateral distance at hub height from the steering axis to the wheel centre plane, positive when the axis is inboard.
  - Scrub radius ≈ d − r·tan λ (Altair sign: positive when the ground point is inboard).
  - Zero scrub needs d = r·tan λ.
  - RC buggy C-hubs usually have the kingpin inside the wheel; with λ ≈ 0 the scrub radius is simply d.
- **Mechanical trail:** t ≈ r·tan ν − e, where ν is caster and e is how far the hub centre sits ahead of the steering axis at hub height. Example (computed): 1/10 wheel r = 55 mm and ν = 25° give t ≈ 25.6 mm before any offset, which is why RC steering self-centres strongly.
- **Steer-induced camber** (rotating the spin axis about the steering axis, from Rodrigues' formula):
  - Caster gives |Δγ| = asin(sin ν · sin δ). The tops of both wheels lean toward the turn centre: the outer wheel goes negative and the inner wheel positive, which matches Tekno's description.
  - KPI gives positive camber on both wheels: Δγ ≈ asin(sin λ cos λ (1 − cos δ)).
  - Example (computed): ν = 25°, δ = 30° gives about 12.2° from caster. λ = 10° adds about 1.3° of positive camber.
  - So high RC caster dominates steered camber.

**Side-view anti-squat / anti-dive**
- **Solid axle** (drive torque reacted through the links): AS% = 100 · (h_IC / x_IC) / (h_cg / L), where x_IC is measured forward from the rear contact patch. This is Crawlpedia's construction written as a formula.
- **Independent suspension with an inboard diff** (RC buggies): the line starts at the wheel centre. RC arms swing about inclined hinge-pin axes, so the side-view IC is at infinity along the pin inclination α. That gives AS% ≈ 100 · tan α · L / h_cg.
  - Example (computed, with assumed L = 280 mm and h_cg = 30 mm): α = 2° gives about 33% and α = 3° about 49%.
  - These CG and wheelbase values are illustrative, not sourced.
- **Front kick-up** is the same tilt reversed (front of the pin higher), so it is pro-dive, matching Tekno's "front end drops more under braking".
  - In a 2WD buggy the front wheels carry no braking force, so kick-up mainly makes the wheel move rearward as it rises over bumps.

**Mapping to OmiGears joints (revolute / slider / gear)**
- A double-wishbone corner whose hinge pins are parallel is a planar four-bar in front view: chassis, lower arm, upright and upper arm (or camber link), all with revolute joints parallel to the hinge pins. It animates heave and camber exactly.
- Steering adds a revolute joint about the kingpin axis between the C-hub and the knuckle.
- Ball-ended links (camber link, tie rod) are spherical–spherical in reality. With only revolute joints they can be represented only in one plane at a time: the front view for suspension, the plan view for steering.
- Inclined pins (anti-squat, kick-up) are simply tilted revolute axes.

### Gaps
- Typical numeric ranges for real-vehicle KPI, caster, scrub radius and camber gain could not be sourced from the pages reached; the search results pointed to textbooks (Milliken RCVD, Gillespie) that were not accessible.
- No RC-specific roll-centre heights, CG heights or camber-gain targets (°/mm) were found. Tekno gives only directional effects.
- Multi-link suspension geometry and MacPherson camber curves were not found in a citable form.
- The classic double-wishbone bump-steer rule (tie-rod line through the IC, inner pivot on the line of the inner arm pivots) is standard textbook material, but no page reached stated it. The Wikipedia bump-steer page does not.

## 2. Wishbone (A-arm) design in RC: hinge-pin diameters, arm sizes per scale, shock holes, outer mounts, print orientation, materials and failure modes

### Takeaway
RC arms are a lower arm on two inner hinge pins plus either an outer hinge pin (to a C-hub or hub carrier) or a ball stud, with a turnbuckle camber link above. They carry rows of shock holes and a droop screw.
- **Hinge pins:** 1/8 kits use 4 mm hardened steel pins (Arrma: 4×40, 4×45, 4×63 mm). Sizes for 1/10 and smaller were not verified (see Gaps).
- **Printed arms:** sources agree on material more than geometry. PETG suits moderate duty, and nylon (PA or reinforced PA) suits repeated impact.
- **Print orientation:** layers must not lie across the main load path, because FDM parts are weakest in Z. Known printed platforms (Tarmo5) ship parts in a fixed print orientation, and the community reinforces the parts that break most often.

### Cited Findings
- **1/8 hinge pins:**
  - Arrma 1/8 (Typhon buggy, Kraton) outer hinge pins are "4x45mm", hardened steel, sold in pairs (ARAC5034) — [Horizon Hobby ARAC5034](https://horizonhobby.com/product/hinge-pin-outer-4x45mm-2/ARAC5034.html); [Hobby ETC AR330194](https://store.hobbyetc.com/parts/view/93865) (search summary)
  - Arrma also sells hinge pins 4×63 mm (ARA-1550) and 4×40 mm (ARAC5026) — [Arrma ARA-1550](https://www.arrma-rc.com/en/product/hinge-pin-4x63mm-2/ARA-1550.html); [Horizon ARAC5026](https://horizonhobby.com/product/hinge-pin-4x40mm-2-4x4/ARAC5026.html) (search summary)
  - Team Associated (RC8B4.1, part 81641) and Tekno (TKR9020) sell 1/8 inner hinge-pin sets, but the summaries give no diameter — [Team Associated 81641 listing](https://www.twinseamsports.com/products/team-associated-rc8b4-1-inner-hinge-pin-set-for-rc8b4-1-rc8b4-1e-81641) (search summary)
  - A search summary also mentioned a 3×19.7 mm HSP 1/8 rear hub-carrier pin, so not every 1/8 pin is 4 mm. The source URL was unclear.
- **Pin-based adjustments:** hinge-pin inserts set toe, anti-squat and kick-up. Spacers on the rear hinge pin move the hub (1 mm and 2 mm spacers within 5 mm of free space), and moving the rear outer hinge pin changes the rear arm length — [Tekno Setup Guide pp.5–6](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Shock holes on the arm (Tekno):**
  - Front arm inner holes give faster steering and better bumps; outer holes give stability, easier driving and a bigger turning radius.
  - Rear arm inner holes are better for bumps and exit traction with less side bite; outer holes give more stability and lateral grip.
  - Shock lean: less lean gives harder, more linear damping; more lean gives softer initial and more progressive damping with more side traction.
  - [Tekno p.8](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Droop screw:** sits in the arm and stops against the chassis — [Tekno p.2](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Layer strength:** FDM prints are strongest in the XY plane and weakest along Z, where layers bond — [DigiKey Maker.io](https://www.digikey.com/en/maker/blogs/2025/how-to-make-3d-prints-stronger) (search summary)
- **Orientation fix example:** one printed RC build had drive shafts snapping in torsion and fixed it by printing them in a longitudinal orientation — [Notebookcheck](https://www.notebookcheck.net/3D-printed-RC-car-chassis-Makers-develop-modular-diy-design.1248100.0.html) (search summary)
- **Orientation depends on material:** a MakerWorld printable-arm project says its orientation "has been heavily dependent on the material" (PETG, ABS, PA) and recommends PETG or PA — MakerWorld arm project, one of [1631152](https://makerworld.com/models/1631152), [637567](https://makerworld.com/models/637567) or [1817490](https://makerworld.com/models/1817490) (search summary; exact page not verified)
- **Material choice:**
  - A filament vendor recommends nylon for suspension arms, steering links and repeated-impact parts, when moisture, orientation and fit are controlled, and PETG as the general-purpose start for lighter duty. It is a commercial source — [GoodPrints3D](https://www.goodprints3d.com/blogs/3d/best-filament-for-3d-printed-rc-car-parts-petg-nylon-tpu-or-asa) (search summary)
  - Nylon absorbs vibration energy without fracturing, but pure nylon is hard to print because of moisture uptake and warping — [QIDI fatigue article](https://qidi3d.com/en-br/blogs/print-lab/fatigue-resistance-filaments-vibrating-mounts) (search summary)
  - Forum experience conflicts: one RC10Talk user found PETG "shatters too easily" and one nylon brand rubbery and unusable — [RC10Talk: 3D printed suspension parts?](https://www.rc10talk.com/viewtopic.php?p=498249) (search summary)
  - Glass-fibre-reinforced PETG and nylon are available — [RC Tech forum](https://www.rctech.net/forum/showthread.php?p=15216789) (search summary)
- **Academic evidence:** a 2023 study of lattice-structured 3D-printed RC suspension arms found the printed parts "were able to work properly" — [Lalegani et al. 2023 (PDF)](https://liuchao-jin.github.io/files/essay/lalegani2023green.pdf) (search summary)
- **Tarmo5 (open-source printed 1/10 car):**
  - Every part is designed to be printed in a specific orientation, and builders are told to print the STLs as exported — [Reddit r/EngineeringNS (mirror)](https://reddit.birdcat.cafe/r/EngineeringNS/comments/zvellk/tarmo5/j5bc69h/?context=3) (search summary)
  - Community mod sets "reinforce all the frequently breaking parts" by adding material where parts broke — [Printables 424220](https://www.printables.com/model/424220-tarmo5-mods-reinforce-all-the-frequently-breaking-/comments); [Printables: Tarmo5 Beefed Up Parts](https://www.printables.com/model/388932-tarmo5-beefed-up-parts) (search summary; the pages returned 403 when fetched)
  - The Tarmo4 build document lists "6 rod ends 3mm for M3 screws, only 2 needed if you use 3D printed parts" — [Tarmo4 build doc](https://docs.google.com/document/d/1hfrpDU1DQm6QKrioJsxxcMdq8ormYTlwAHaiswDuSHI/export?format=pdf) (search summary)

### Inferences
**Arm topology for the generator**
- Lower arm: two coaxial inner bosses for the hinge pin (or a single long boss), an outer boss (hinge pin to the C-hub or hub carrier) or a threaded ball-stud boss, 2–4 shock holes along the arm, and a droop-screw boss near the inner end.
- Upper link: a turnbuckle with ball cups (section 6). A printed fixed-length upper arm is the simpler parallelogram alternative (zero camber gain when its length equals the pin spacing, per Tekno).

**Pin inclinations come from the pin axes, not the arm**
- Toe, anti-squat and kick-up are rotations of the inner hinge-pin axis. The generator can give the inner pin axis yaw (sweep/toe) and pitch (anti-squat or kick-up) and let the arm follow, mirroring how RC inserts work.

**Print orientation (inference from the Z-weakness finding)**
- Print arms flat (arm plan in XY) so bending from wheel loads runs along the perimeters.
- In that orientation the hinge bores are horizontal holes, and the vertical wheel load pushes the pin into a bridged roof of layers. That roof is the predictable weak spot.
- Make bosses thick, give bores a teardrop or flat roof, and use steel pins (RC hinge pins, M3 screw shanks or 3 mm rod) rather than printed pins. Printed pins would be loaded across their layers if printed vertically.

**Starting parameter sets (mixed sourced and estimated; verify before hard-coding)**

| Item | 1/8 | 1/10 | 1/16–1/18 | 1/24–1/28 |
|---|---|---|---|---|
| Hinge pin Ø | 4 mm (Arrma, sourced) | 3 mm (common, **not verified here**) | 2.5 mm (est.) | 2 mm or M2 screw (est.) |
| Camber/steer link thread | M4 or M3 (est.; Tekno uses 6.8 mm balls) | M3 L/R (sourced, section 4) | M3/M2 (est.) | M2 (est.) |
| Pivot ball | 6.8 mm (sourced) | 4.8 mm / 5.8 mm (sourced) | 4.8 mm (est.) | ~3–4 mm (est.) |
| Wheel bearings | 8×16×5 or 10×19×5 at high stress (sourced, section 5) | 5×11×4 / 5×10×4 (sourced) | 5×10×4 / 4×8×3 (est.) | 3×6×2.5 (est.) |

**Failure modes to design out (inference from the sources above)**
- Layer splitting at hinge bosses and shock-mount ears.
- Bores ovalising, giving pin slop.
- Brittle snap in cold or impact with PLA and some PETGs.
- Creep of nylon/TPU under a constant spring preload.
- Generator remedies: wall ≥ 2–3 perimeters around steel pins, fillets at arm-to-boss junctions, ribs in the arm plane, and the option of metal bushings.
- These are rule-of-thumb mitigations, not test data.

### Gaps
- No source confirmed hinge-pin diameters for 1/10, 1/16, 1/18, 1/24 or 1/28 kits (for example Traxxas, Team Associated, Losi mini or Mini-Z). Product pages for those were not reached.
- No per-scale arm lengths or widths, shock-hole spacings or droop-screw sizes were found.
- No quantitative failure data (load to failure versus orientation, material or infill) for printed RC arms was found beyond anecdote and one academic study whose results were not read.

## 3. Solid-axle suspension for crawlers and trucks: 4-link geometry, triangulation, anti-squat, panhard bars, leaf springs, rod ends and link lengths per scale

### Takeaway
RC crawlers use three link families:
- a 3-link (two lowers plus a Y-shaped upper; SCX10 front)
- a triangulated 4-link (two converging uppers; less axle sway, axle steer and torque twist)
- a 3-link plus panhard bar.

Anti-squat comes from the side-view IC of the links. Crawlpedia recommends 70–100% for crawling and trail and 110–150% for technical rock crawling, and rear-axle riser blocks are the RC way to raise it. Where a drag link steers a solid axle, the panhard (track) bar should be nearly parallel to the drag link to avoid bump steer. 1/10 crawler links use M4 (sometimes M3) rod ends. Axial lists SCX10 III links as "M6 x 106mm" stainless (6 mm rod diameter is the likely reading but unconfirmed), and those links use reverse-cut threads.

### Cited Findings
- **Axial link types:**
  - **3-link:** two lower links to the axle tubes and an upper Y-link to a single centre point, "commonly found on the front of the SCX10". It "rotates the axle around the moving vertical pivot during articulation and can result in some axle sway".
  - **4-link:** two upper links "from the inner frame to two pivot points on the top of the axle in the center". It "results in less axle sway, steer and reduces the effects of torque twist".
  - **3-link + panhard:** one upper link omitted and a panhard bar from the frame to a boss on the axle, giving "smooth linear articulation without the axle sway".
  - Anti-squat, roll centre and anti-dive are named as further tuning factors but not explained.
  - [Axial: Suspension Link Types Explained](https://www.axialadventure.com/axi-blog-archive-suspension-link-types-explained.html) [fetched]
- **Crawlpedia anti-squat ranges:** over 100% — 140–180% for drag racing, 110–150% for technical rock crawling, 100–130% for mud drag and hill-and-hole. Under 100% — 10–50% for desert racing, 20–80% for road and rally, 70–100% for rock crawling and trail running. Around 100% (80–120%) is a good default for almost all off-road and street use — [Crawlpedia](https://crawlpedia.com/4_link_suspension.htm) [fetched]
- **Crawlpedia roll axis:** the roll axis is the line between the point where the lower links would meet and the point where the uppers would meet; with parallel links it is parallel to them. "The point along the roll axis that is directly above the axle center line is the roll center." It moves as the suspension cycles, so calculate it at ride height. A sway bar can fix excess roll but not excess squat or dive — [Crawlpedia](https://crawlpedia.com/4_link_suspension.htm) [fetched]
- **Link separation** is the vertical separation of the link mounts at one end — [IRATE4x4 Linked Suspensions Bible](https://irate4x4.com/posts/212817/) (search summary). A builder notes that moving the upper links up reduced anti-squat (the summary does not say which end) — [IRATE4x4 thread](https://irate4x4.com/posts/1967880/) (search summary)
- **Parallel links** have no finite IC; a calculator then uses the shared link slope for the limiting anti-squat — [CalculateQuick IC calculator](https://calculatequick.com/sport/instant-center-calculator/) (search summary). Parallel uppers and lowers give predictable handling, and converging links add anti-squat for steep climbs — [HackMD note (informal)](https://hackmd.io/@Xavier532/By_Ug1C4-x) (search summary)
- **RC practice:** link length is set by where the link meets the chassis, "for the optimal anti-squat levels", and "this is also why you have riser blocks on the rear axle of a crawler" — [RCTalk: Suspension geometry and its effects](https://www.rctalk.com/forum/threads/suspension-geometry-and-its-effects.87904/latest) (search summary). Axial's rear upper link riser for the UTB18 says "increased anti-squat will help prevent the rear of the rig from squatting down and pulling... over backwards" on climbs — [Axial AXI314004](https://www.axialadventure.com/product/axial-upper-rear-link-riser-aluminum-utb18/AXI314004.html) (search summary)
- **Hardware:**
  - Axial sells "M6 x 106mm Links, Stainless Steel (2): SCX10 III" (AXI-3886) — [Axial AXI-3886](https://www.axialadventure.com/product/m6-x-106mm-links-stainless-steel-2-scx10-iii/AXI-3886.html) (search summary)
  - Vanquish M4 machined rod ends are "not for use on links with reverse cut threads (IE SCX10 III & Capra)" — [AMain: Vanquish M4 rod ends](https://amainhobbies.com/vanquish-products-m4-machined-straight-rod-ends-black-4-vps08500/p1223804) (search summary)
  - M3 aluminium rod ends are also sold for TRX-4, TRX-6 and SCX10 II/III — [eBay listing](https://www.ebay.de/itm/395875171577) (search summary)
- **Panhard vs drag link:** a parallel drag link and track bar give zero bump steer — [Dynatrac](https://dynatrac.gorgias.help/en-US/bump-steer-geometry-2053398) (search summary). The two should be "nearly parallel". Because the drag link is usually longer than the track bar, make the track bar slightly more parallel to the ground so it moves the axle laterally less — [Kevin's Offroad](https://kevinsoffroad.com/blogs/frequently-asked-technical-questions-grand-cherokee-wrangler-cherokee-20-years-of-experience-breaking-and-repairing-jeeps/bump-steer-how-to-fix-measure-your-drag-link-and-track-bar-to-make-them-parallel) (search summary)
- **Live-axle bump steer:** live axles "tend to not have true bump steer" when both wheels rise together — [Wikipedia: Bump steer](https://en.wikipedia.org/wiki/Bump_steer) [fetched]
- **Printable crawler chassis:** "MyRCCar Mr. Crawley... 1/10 RC Rock Crawler Chassis with Customizable Wheelbase from 253 to 313mm" — [MyMiniFactory 414150](https://www.myminifactory.com/object/3d-print-414150) (search summary; product title)

### Inferences
**Side-view kinematics for the generator**
- Model each link as a line between its chassis and axle rod-end centres.
- **Side-view IC:** intersect the projected upper and lower link lines. Then AS% = 100 · (h_IC / x_IC) · (L / h_cg), with x_IC measured forward from the rear contact patch (section 1).
- **Parallel links:** AS% = 100 · tan(link slope) · L / h_cg.
- **Raising anti-squat:** raise the axle-end upper mount (a riser), lower the frame-end upper mount, or converge the links more.

**Plan view and roll**
- The two triangulated uppers (and lowers) give lateral location and the roll axis (Crawlpedia).
- A 3-link needs either a Y-upper or a panhard; a 4-link needs none.
- The panhard should be as long and flat as packaging allows (inference from the arc argument in the bump-steer article). Where a drag link exists, mount the panhard parallel to it at ride height, slightly flatter.

**Joint mapping**
- In side view the link-chassis-axle loop is a planar four-bar (revolute joints), enough to animate heave and pitch and to show anti-squat.
- Articulation (axle roll) needs spherical rod ends, which can't be represented exactly with revolute joints alone. A two-plane approximation or a fixed articulation pose is the practical choice.

**1/10 starting values**
- Wheelbase 253–313 mm (MyRCCar range); Axial "M6" links (probably 6 mm rod, unconfirmed); M4 rod ends (some M3).
- Upper links shorter than lowers and converging in plan view.
- Target 70–100% rear anti-squat for trail and crawl, more for steep technical climbing.
- Link lengths and separations: no sourced RC numbers (see Gaps). Use 106 mm (Axial SCX10 III link) as one real data point.

**Reverse threads**
- Reverse-threaded link ends (SCX10 III) let a link be length-adjusted without removal, like a turnbuckle. A generator can offer "L/R threaded link" as an option.
- For printed links, use threaded steel rod with M4/M3 rod ends rather than printed threads (inference).

### Gaps
- No RC-specific link-separation, link-length or angle tables were found (for example typical 1/10 axle-end vertical separation, or upper/lower length ratios). The Triaged/Barcroft 4-link spreadsheet that Crawlpedia mentions was not accessed.
- Leaf-spring designs for RC (for example RC4WD trail-truck leaf packs: leaf count, eye sizes, shackle geometry) were not covered by any source reached.
- Typical RC crawler CG heights and wheelbases for 1/18 and 1/24 (for example SCX24, TRX-4M) were not found, apart from the shock data in section 7.

## 4. Steering geometry (Ackermann condition, steering-arm angle and tie-rod placement, parallel and anti-Ackermann, bump steer, turning radius) and steering mechanisms (direct servo, bellcrank with servo saver, rack and pinion, drag link), servo splines and tie rods

### Takeaway
The Ackermann condition is cot δo − cot δi = w/L, where w is the distance between kingpin axes and L is the wheelbase. Exact turning-radius formulas follow from it.

The textbook rule — steering arms pointing at the rear-axle centre — gives only about **50%** Ackermann at small angles and about 63–76% at 30–35° for a one-piece trapezoid tie rod (computed for these notes). A generator should therefore solve the linkage numerically, or use the small-angle condition tan β ≈ w/L, rather than tan β = w/(2L).

RC adjusts Ackermann by moving the tie-rod inner ball on a bellcrank "Ackermann plate" (further rearward gives more Ackermann) and bump steer with washers under ball studs. Servo savers are spring-preloaded slip couplings. Spline standards are Futaba 25T, Hitec 24T (H24T Ø5.76 mm) or 25T (H25T Ø6.0 mm), and JR/KO/Airtronics 23T. Tie rods and camber links are M3 left/right-hand turnbuckles.

### Cited Findings
**Ackermann formulas**
- Using w = track, l = wheelbase, φi/φo = inner/outer wheel angles and φ = the equivalent "bicycle" angle:
  - Condition: **cot φo − cot φi = w/l**; also cot φi = cot φ − w/(2l) and cot φo = cot φ + w/(2l).
  - Turning radius of the rear-axle centre: **r = l/tan φ**. Wheels: tan φi = l/(r − w/2) and tan φo = l/(r + w/2).
  - Singularity-free forms: φi = atan(2l sin φ / (2l cos φ − w sin φ)) and φo = atan(2l sin φ / (2l cos φ + w sin φ)).
  - [raw.org: Ackermann steering](https://raw.org/book/kinematics/ackerman-steering/) [fetched]
- Worked example: wheelbase 1.95 m, track 1.30 m and 40° inner give an ideal outer angle of about 28.3° — [Firgelli Ackermann article](https://www.firgelliauto.com/blogs/mechanisms/ackermann-steering-linkage) (search summary)
- Notation pitfall: some papers swap the letters for track and wheelbase (for example T = track, w = wheelbase) — [Univ. Padua race-car Ackermann paper](https://www.research.unipd.it/retrieve/e14fb26c-9b7e-3de1-e053-1705fe0ac030/2020%20-%20The%20effect%20of%20Ackermann%20steering%20on%20the%20performance%20of%20race%20cars%20PP%20-%20MM.pdf) (search summary). A Wolfram demonstration models the trapezoidal mechanism — [Wolfram Demonstrations](https://www.wolframcloud.com/objects/demonstrations/CarSteeringWithATrapezoidalMechanism-source.nb) (search summary)

**Linkage rule and practice**
- Classic rule: move the steering-arm pivots inward "so as to lie on a line drawn between the steering kingpins and the centre of the rear axle", join them with a rigid tie rod, and the straight-ahead linkage forms a trapezium.
- Pure Ackermann is not used on modern cars, partly because it ignores dynamic and compliance effects, though it is sound for low speed.
- Some racing cars use reverse Ackermann to "reduce tire temperatures during high-speed cornering" at the cost of low-speed manoeuvres.
- [Wikipedia: Ackermann steering geometry](https://en.wikipedia.org/wiki/Ackermann_steering_geometry) [fetched]

**RC steering tuning (Tekno guide)**
- **Ackermann:** "The further towards the rear of the vehicle you attach the steering link, the more ackermann effect... The further towards the front... the less ackermann (both wheels turn closer to the same amount)". More Ackermann means more corner-entry steering at some cost in traction; further forward gives smoother steering for fast tracks — [Tekno p.3](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Bump steer** is adjusted "by changing the angle of the steering link... adding or removing washers from the ball studs attached to the ackermann plate and steering spindles... you can also flip the ball stud". The target is "the least amount of bump possible (or zero bump)" — [Tekno p.3](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Front toe:** toe-out increases corner-entry steering but reduces stability; toe-in makes the car easier to drive — [Tekno p.3](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Servo saver** protects the servo in a crash and is also a tuning item. Tighter gives faster, sharper steering but is "more abusive to steering servo"; looser protects better — [Tekno p.3](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Steering stops** limit travel "more accurate[ly] than radio adjustments", because cornering forces "can push the servo saver beyond the radio setting" — [Tekno p.4](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]

**Servo savers**
- A servo saver is a spring that yields when the wheels are hit, so the force does not strip servo gears.
- Bellcrank savers use "a cam with a spring on top of it so if it rotates it compresses the spring", or a tension spring inside a disc system.
- Spring tension is adjustable (collet or adjuster nut). Incorrectly adjusted bellcrank savers "have been strong enough to break servo gears".
- Bellcrank steering can add mechanical advantage. Some argue modern metal-gear servos need no saver.
- [RCUniverse: servo saver](https://www.rcuniverse.com/forum/rc-car-general-discussions-179/8414223-servo-saver.html); [RCTalk: bellcrank servo saver](https://www.rctalk.com/forum/threads/new-bellcrank-servo-saver-upgrade.9640/); [RCUniverse: bellcrank problems](https://www.rcuniverse.com/forum/rc-1-8th-scale-buggies-244/10234532-bellcrank-problems.html); [Hot Racing X-Maxx bellcrank listing](https://newsunracing.com/products/hrxmx48m06-bell-crank-xmaxx); [RC Tech: SC10 bellcrank](https://www.rctech.net/forum/rookie-zone/698797-sc10-bellcrank.html) (search summary, attribution spread across these pages)
- Aftermarket aluminium savers are sold for "23/25 spline servos" — [RC Superstore: Hot Racing servo saver](https://rcsuperstore.com/hot-racing-blue-aluminum-servo-saver-for-23-25-spline-servos) (search summary; product title)

**Servo splines**
- Brand mapping: "Futaba: 25T, Hitec: 24T, JR: 23T", and JR, KO and Airtronics/Sanwa use 23 splines. Hitec's 9xxx line is 25T while "the majority are 24t". Futaba micro servos (S3153, S3107, S117) use the "2F" 21-tooth spline — [RC Tech spline guide](https://www.rctech.net/forum/radio-electronics/435027-standard-size-servos-splines-guide.html); [RC Tech: are all 25T splines the same?](https://www.rctech.net/forum/electric-off-road/1072639-am-i-nuts-all-25t-servo-splines-not-same.html) (search summary; the guide returned 403 when fetched)
- **Hitec Horn & Spline Technical Data Sheet v3.0.1** gives serration names and diameters [fetched]:

| Serration | Ø (mm) | Servos (examples) |
|---|---|---|
| F15T | 4.0 | HS-40, HS-55, HS-5055MG |
| F21T | 5.0 | BD10-CAN |
| Micro 25T | 5.0 | HS-65HB/MG, HS-5065MG |
| H24T | 5.76 | HS-645MG, HS-5645MG, HS-7950TH |
| F25T | 6.0 | BD20-CAN |
| H25T | 6.0 | HS-8775MG, HSB-9380TH, D-series |
| 15T | 8.0 | HS-805BB, HS-1100WP |

  The same sheet drafts a feather horn (FS-IL15) with holes at 7.5, 10.5 and 13.5 mm radius — [Hitec datasheet (PDF)](https://shop.multiplex-rc.de/userdata/files/HITEC%20SERVO%20ACTUATOR%20HORN%20%26%20SPLINE%20TECHNICAL%20DATA%20SHEET_v3_0_1_26C.pdf) [fetched]
- Hitec also makes a 25-tooth spline described as the same as the Futaba 25T standard spline — [RobotShop: Hitec H25T horn](https://www.robotshop.com/products/hitec-h25t-25-tooth-spline-horn-hardware-for-heli-car) (search summary; exact equivalence not confirmed by a primary source)
- Low-reliability spline figures: a 23T shaft of about 4.8 mm and a 25T micro inner spline of about 5.8 mm — [KPower](https://www.kpower.com/insight_bldc/7530.html) (search summary; conflicts with other figures)
- 25T aluminium (clamping) steering-servo horns are sold by Axial, Reedy/Team Associated and Power HD — [Horizon: Axial AXIC0836 25T](https://horizonhobby.com/aluminum-servo-horn-25t-axic0836); [Team Associated/Reedy 27122](https://www.teamassociated.com/parts/details/27122); [Pololu: Power HD SR8 25T](https://pololu.com/product/3433/specs) (search summary; product titles)

**Tie rods and turnbuckles**
- Examples:
  - XRAY 50 mm M3 L/R spring-steel turnbuckles "for camber and toe" — [OzRC XY362610](https://ozrc.com.au/products/xy362610)
  - Traxxas camber links 49 mm and 82 mm, one left- and one right-hand thread, pre-assembled with rod ends and hollow balls — [Wheelspin Models 8634](https://wheelspinmodels.co.uk/i/traxxas-turnbuckles-camber-link-49mm-82mm-8634/); [eBay TRA3741A](https://www.ebay.com/itm/373480494897)
  - Arrma 3×48 mm and 3×71 mm turnbuckles — [Arrma ARAC9390](https://www.arrma-rc.com/en/product/turnbuckle-3x48mm-2/ARAC9390.html); [Arrma ARAC9391](https://www.arrma-rc.com/en/product/turnbuckle-3x71mm-2/ARAC9391.html)
  - HPI titanium M3×24 mm — [HPI 102496](https://www.hpiracing.com/en/part/102496)
  - Gator-RC M3 aluminium turnbuckles in right- and left-hand threads — [Gator-RC](https://www.gator-rc.com/products/gator-rc-m3-aluminum-turnbuckle-pushrod)
  - JConcepts titanium turnbuckles with the left-hand side marked — [Horizon JCO2584B](https://horizonhobby.com/product/titanium-turnbuckle-set-mugen-mbx-8-fin-blk-5/JCO2584B.html)
  - (all search summary)

### Inferences
**Steering-arm angle — computed check of the textbook rule**
- Model: a one-piece tie rod; kingpins at ±w/2; arm length a; arm angle β measured from the fore-aft line, pointing toward the wheelbase (rear-steer: arms back and inward; front-steer: arms forward and outward). Solved as a four-bar and compared with ideal Ackermann. %Ack = (δi − δo,linkage) / (δi − δo,ideal) × 100.
- Results (computed):

| Case | β (deg) | %Ack at inner 10° / 20° / 30° / 35° |
|---|---|---|
| 1/10 buggy-like, w = 190, L = 280, a = 20, rear-steer, rule β = atan(w/2L) | 18.7 | 58 / 64 / 72 / 76 |
| same, front-steer, rule β | 18.7 | 51 / 56 / 63 / 66 |
| same, rear-steer, least-squares β (2–30°) | 27.5 | 88 / 95 / 104 / 110 |
| same, front-steer, least-squares β | 33.4 | 90 / 96 / 104 / 108 |
| same, front-steer, β = atan(w/L) | 34.2 | 92 / 98 / 106 / 110 |
| same, rear-steer, β = atan(w/L) | 34.2 | 115 / 121 / 130 / 136 |
| 1/10 crawler-like (w = 200, L = 313, a = 22), rule β | 17.7 | rear 57–76; front 50–66 |
| same, least-squares β | rear 26.1 / front 31.9 | 88–110 / 90–108 |
| 1/24 crawler-like (w = 75, L = 133, a = 10), rule β | 15.8 | rear 58–76; front 50–65 |
| same, least-squares β | rear 23.2 / front 29.1 | 88–110 / 90–108 |

  At 2° inner angle the rule gives 54% (rear-steer) and 47.5% (front-steer).
- **Small-angle analysis** (series expansion, consistent with the numbers above): δi − δo ≈ K·δi².
  - Rear-steer: K = tan β + 2a sin²β / (T cos β) with T = w − 2a sin β.
  - Front-steer: K = tan β − 2a sin²β / (T cos β) with T = w + 2a sin β.
  - Ideal: K = w/L.
  - So 100% Ackermann near centre needs tan β ≈ w/L — slightly less for rear-steer, slightly more for front-steer. The rear-axle-centre rule (tan β = w/2L) gives about half.
- **Generator recommendation:** let the user choose %Ackermann (0 = parallel, 100 = Ackermann, negative = anti-Ackermann) and a steering range. Solve β numerically (least squares over the range), and report the resulting outer-angle curve and the turning radius.
- These results are this research's own computation. They contradict how the rear-axle rule is usually presented, so verify them before relying on them, for example by animating the generated linkage.

**Turning radius**
- Rear-axle-centre radius: R = L/tan δi + w/2.
- Outer front kingpin path radius: L/sin δo. Add the scrub radius for the tyre's path.
- Example (computed): L = 280 mm, w = 190 mm, inner 30° (ideal) gives R = 580 mm at the rear-axle centre and 731 mm at the outer front kingpin.

**Split tie rods (bellcrank pair with drag link, centre servo saver, or rack)**
- Ackermann depends on where the inner tie-rod balls sit on the moving centre link or plate, as Tekno's fore-aft plate holes show. Solve as a six-bar numerically.
- Bump-steer zero (textbook rule, unsourced here): the tie rod should lie in front view on a line through the suspension IC, with its inner ball at the height where it moves on the same arc as the arms. RC sets this empirically with washers under the ball studs at both ends (Tekno).

**Mechanisms to offer**
1. **Direct servo:** horn to two tie rods, or horn to a drag link on a solid axle. The simplest; the servo absorbs all shocks.
2. **Bellcrank pair with drag link and servo saver:** servo to saver/bellcrank, drag link, then tie rods. The Ackermann plate carries the inner balls.
3. **Rack and pinion:** maps to OmiGears' rack generator with a gear joint and a slider joint. Rack travel s = (m·z/2)·θ for pinion module m, z teeth and servo rotation θ (rad). Example: m = 0.8, z = 15, ±40° gives s = ±4.19 mm.
4. **Solid-axle drag link** (crawler): servo on the chassis or the axle, drag link to one knuckle arm, tie rod between knuckles. Keep the drag link parallel to the panhard (section 3).

**Servo-saver generator rules (design inference)**
- A rotary coupling between the horn hub (on the spline) and the output arm, held by a preloaded spring:
  - a coil spring compressing a V-cam detent, or
  - a torsion spring between two tabs.
- The slip torque must exceed the steering torque in normal driving and sit below the servo's gear-strip torque. Use a steel spring; printed springs creep.
- Clamp the printed parts to a metal 25T horn rather than printing the spline. Printing a Ø5.76–6.0 mm, 24–25-tooth serration at 0.4 mm nozzle resolution is marginal. If printed, expose the spline diameter as a calibration parameter.

### Gaps
- Futaba 25T and JR 23T spline outer diameters were not confirmed from a Futaba or JR primary source. Only Hitec's own diameters are primary.
- No servo-saver spring rates, preload torques or cam angles were found.
- No source gave typical RC %Ackermann values or kingpin-track numbers. The computed table uses illustrative dimensions.
- The classic zero-bump-steer construction for split tie rods was not found in a fetched source.

## 5. Steering knuckles, uprights, C-hubs and caster blocks: kingpin axis, caster and KPI, stub axle versus bearings, steering-arm length and position, ball-joint mounts, printed designs and failures

### Takeaway
The kingpin (steering) axis is a line through two pivots: upper and lower ball joints, or the pin through a C-hub. Its side-view tilt is caster and its front-view tilt is KPI. Its ground intersection relative to the contact patch gives trail and scrub radius.

RC buggies put caster into the C-hub or "caster block" (for example 15°) on top of kick-up. Bearings follow scale: 5×11×4 or 5×10×4 for 1/10 wheels, 5×8×2.5 in steering parts, and 8×16×5 or 10×19×5 at high-stress points on 1/8.

Printed knuckles work in PETG or nylon when printed flat with snug finger-press bearing seats. Stub axles and steering-arm roots are the usual weak points, and the community answer is reinforced redesigns.

### Cited Findings
- **Caster blocks in RC:** caster is "the angle of the front steering block", with total caster = kick-up + insert + caster block, for example 11° + 0.5° + 15° = 26.5° — [Tekno p.1](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Ball studs on the spindle:** they carry the steering link, with bump-steer washers or a flipped stud — [Tekno p.3](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Steering stops:** a screw with washers on the steering block — [Tekno p.4](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- **Bearing notation and sizes:** RC bearings are listed as inner × outer × width in mm, so 5×11×4 is a 5 mm bore, 11 mm OD and 4 mm width. 1/10 touring and drift cars usually run 5×10×4 or 5×11×4 in the wheels and smaller 5×8×2.5 in the steering assembly. 1/8 buggies typically use 8×16×5 or even 10×19×5 in high-stress areas — [Fast Eddy Bearings](https://www.fasteddybearings.com/blogs/news/bearing-sizes-explained-understanding-rc-bearing-measurements); [Hearns Hobbies](https://www.hearnshobbies.com/blogs/radio-control/what-those-numbers-on-rc-bearings-mean-and-when-size-matters) (search summary; split between these two blogs not resolved). Traxxas sells 5×11×4 bearings for the Revo (TRA5116) — [eBay TRA5116](https://www.ebay.com/p/1300599289) (search summary)
- **Bearing seats in printed knuckles:** bearings should be "a snug finger-press fit". If the hole is too large, filament strands can wedge the bearing; if far too small, reprint with adjusted settings — [Sawppy rover: Print Steering Knuckle](https://docs.ncnynl.com/en/sawppy/Print%20Steering%20Knuckle/) (search summary)
- **Printed knuckle settings:**
  - A LEGO-compatible RC knuckle used 60% gyroid infill for strength and leaves a 0.25–0.5 mm gap for press-in axles so the wheel spins freely — [Printables 999610](https://www.printables.com/model/999610-lego-5600-radio-control-racer-steering-knuckle) (search summary)
  - A reinforced replacement steering arm was printed in PLA at 100% infill — [Printables 290181](https://www.printables.com/model/290181-rc-petrol-km-x2-steering-arm) (search summary)
  - For an AR60 knuckle, print flat, "preferably with nylon filament. PETG will also be ok if you are gentle" — [MyMiniFactory 169359](https://www.myminifactory.com/object/3d-print-169359) (search summary)
  - An "AR60 8-degree Knuckle" design exists — [MyMiniFactory 190017](https://www.myminifactory.com/object/3d-print-190017) (search summary; the 8° likely refers to a steering-axis or caster angle, not confirmed)
  - Reinforced printed replacement knuckles are offered for WLtoys 144001/124007-family cars — [Printables 1546517](https://www.printables.com/model/1546517-wltoys-1240xx-and-1440xx-series-front-hubknuckle-r) (search summary)
  - One builder's printed steering assembly broke in testing and was reinforced and reprinted in PETG, and "they work good" — either [hackster.io build](https://www.hackster.io/eugene-tkachenko/engineering-a-durable-3d-printed-4wd-rc-platform-f39a3e) or [RC10Talk: Dadio's 3D printing thread](https://rc10talk.com/viewtopic.php?p=544026) (search summary; which of the two is not certain)

### Inferences
**Kingpin axis for the generator**
- Define it by two points P_upper and P_lower in vehicle coordinates (x fwd, y out, z up). Then:
  - caster ν = atan((x_lower − x_upper)/(z_upper − z_lower))
  - KPI λ = atan((y_lower − y_upper)/(z_upper − z_lower)), positive when the top is inboard
- Ground intersection: P_ground = P_lower + (P_upper − P_lower)·(−z_lower/(z_upper − z_lower)).
- Then trail = x_ground − x_patch and scrub = y_patch − y_ground (sign as in section 1).

**Three RC architectures to generate**
1. **Buggy C-hub/caster block plus steering block:**
   - The C-hub rides on the arm's outer hinge pin and the camber link.
   - The steering block pivots in the C-hub on a kingpin pin or two screws, tilted by the block caster.
   - The block carries the stub axle (2WD front: fixed steel axle, wheel bearings in the wheel) or the bearings (4WD: driven axle through the block).
   - The steering arm and ball stud are on the block.
2. **Ball-joint upright:** upper and lower pivot balls on the arms; the kingpin axis is the line between the balls (true double wishbone). This adds KPI freedom.
3. **Crawler knuckle on an axle C:**
   - The C is part of the axle housing (caster set by rotating the housing or links).
   - The knuckle pivots on two kingpin screws and carries the wheel bearings (5×11×4-class at 1/10) around a driven stub axle.
   - The steering-arm ball mount can be "high steer" (above the knuckle) or low.

**Steering arm**
- Length a and angle β come from section 4. The ball-stud height is set relative to the tie-rod/drag-link plane to control bump steer (Tekno's washers). Expose a stud-height parameter.
- A longer arm reduces the tie-rod load but needs more servo travel. Steering angle ≈ asin(s/a) for tie-rod stroke s (geometry).

**Printing knuckles (inference from the Z-weakness and the printed-knuckle notes)**
- Print the bearing bore axis vertical (round bores, layers stacked along the axle) only when the stub axle is steel. A printed stub axle must lie in XY, or it snaps at the root along a layer line.
- Keep at least 2–3 mm of wall around 11 mm bearing bores at 1/10. Fillet steering-arm roots generously.
- Make the bearing-seat diameter and the axle-bore clearance (0.25–0.5 mm for free-spinning press-in axles, per the LEGO knuckle) calibration parameters.

### Gaps
- No RC-specific KPI or kingpin-offset values, kingpin pin diameters or steering-arm lengths per scale were found.
- No measured failure loads for printed knuckles were found. The evidence is anecdotal (reinforced remixes, "print flat, nylon preferred").
- Real-vehicle knuckle and upright design data (for example typical KPI and scrub for SLA versus MacPherson) were not reached.

## 6. Ball joints and rod ends: RC pivot-ball sizes (4.8, 5.8, 6.8 mm) and their cups, M3 studs, snap-fit cup design for printed parts (lip interference, TPU vs PETG), print-in-place clearances, real-vehicle ball joints for comparison

### Takeaway
RC uses three main pivot-ball sizes:
- **4.8 mm (3/16"):** 1/10 suspension and steering.
- **5.8 mm:** servo links, shock ends and some 1/10 links; often hex-cavity or "hollow" balls on an M3 screw.
- **6.8 mm:** 1/8 camber and steering links.

Cups thread onto M3 turnbuckles (1/10). Printed alternatives that work are print-in-place M3 rod ends, PETG links with metal ends, and TPU 95A socket liners inside rigid sockets. Print-in-place clearance is about 0.3 mm (0.2–0.6 mm depending on the printer) and must not scale with the model. Real rod ends (Heim joints) offer about ±12° to 17°+ of misalignment and lock if over-angled.

### Cited Findings
- **4.8 mm:**
  - 3Racing sells a 4.8 mm steel suspension pivot ball (Cero) and 4.8 mm ball studs, L = 6 — [RCJaz: 3Racing SAK-C114](https://www.rcjaz.com/3racing-cero-suspension-pivot-ball-48mmsteel-sakc114-p-30040.html); [RCJaz: 3RAC-BS4806](https://www.rcjaz.co.uk/3racing-48mm-ball-stud-l6-10pcs-3racbs4806gr-p-90013920.html) (search summary)
  - TLR lists a 4.8 mm stud with 4.8 mm diameter and 5 mm length — [Nankin Hobby TLR234028](https://nankinhobby.com/products/tlr234028) (search summary)
  - A forum post prefers 4.8 mm studs with cups over 5.8 mm open-ended balls because "ball cups fit on a lot tighter" and keep out dirt — [RC10Talk](https://www.rc10talk.com/viewtopic.php?p=337757) (search summary)
- **5.8 mm:**
  - Tekno TKR5058A 5.8 mm servo-link pivot balls — [eBay TKR5058A](https://www.ebay.com/itm/401103679678) (search summary)
  - Atrek 5.8 mm shock pivot balls — [JB Hi-Fi listing](https://www.jbhifi.com.au/products/atrek-5-8mm-shock-pivot-balls-4pcs) (search summary)
  - Team Magic 5.8 mm ball studs — [Tradeinn](https://www.tradeinn.com/techinn/en/team-magic-5.8mm-ball-stud-10-units/143442135/p) (search summary)
  - XRAY 5.8 mm balls have a hex cavity for connection to molded composite ball joints (search summary; the specific source URL could not be pinned among the results)
- **6.8 mm:**
  - Tekno TKR8052A 6.8 mm "camber and steering-link pivot ball", fitted to the EB48 2.0, EB48.4, ET48 2.0, NB48 2.0/2.1/.4 and NT48 2.0 (search summary; eBay listing among the results)
  - Kyosho's 6.8 mm hard-ball set lists "Hole Size: H=4.8mm" — [RC Hop-Up Parts: Kyosho W0204B](https://rchopupparts.com/products/kyow0204b.oembed) (search summary)
- **Other ends:**
  - Arrma "Ball End, 4x9x12.5mm" — [Arrma ARA330583](https://www.arrma-rc.com/en/product/ball-end-4x9x12.5mm-4/ARA330583.html) (search summary; product title)
  - RC4WD King shock ends list a ball width of 6.3 mm, a ball lip diameter of 4.8 mm and a ball ID of 3 mm — [RC Parts Exchange shock listings](https://sites.google.com/site/rcpartsexchange/shocks/shocks-sets) [fetched]
  - Traxxas links use rod ends with "hollow balls" — [Wheelspin Models 8634](https://wheelspinmodels.co.uk/i/traxxas-turnbuckles-camber-link-49mm-82mm-8634/) (search summary)
- **Metal M3 rod ends:** one is listed with a 3 mm ID, 11 mm overall width and 4.9 mm thickness — [McMaster: M3 rod ends](https://www.mcmaster.com/products/rod-ends/shank-thread-size~m3/) (search summary; listing attribution uncertain). Bambu Lab sells M3 aluminium rod-end ball joints "ideal for RC car suspensions, steering" — [Bambu Lab store](https://us.store.bambulab.com/products/m3-aluminum-rod-end-ball-joint) (search summary)
- **Printable RC joints:**
  - An M3 rod end with a print-in-place pivot ball ("you don't need to pop them in") — [Printables 1094235](https://www.printables.com/model/1094235-m3-rod-end-with-pivot-ball) (search summary)
  - A PETG RC suspension link whose length depends on the screws and ball joints used — [Printables 1471114](https://www.printables.com/model/1471114-link-for-rc-vehicle-suspension) (search summary)
  - A ball-cup remover tool suggests putting 3 mm O-rings on ball pins before assembling ball joints — [Printables 30323](https://www.printables.com/model/30323-rc-tools-ball-cup-remover) (search summary)
- **Print-in-place clearance and socket design:**
  - Clearance is trial and error; print only the joint region to test fit — [All3DP: 3D printed joints](https://all3dp.com/2/3d-printed-joints-the-basics/) (search summary)
  - A design note puts typical clearance around 0.3 mm (usable 0.2–0.6 mm by printer) and warns that scaling a model scales its gaps (0.3 mm becomes 0.15 mm at 50%) — MakerWorld print-in-place model notes, [1397495](https://makerworld.com/models/1397495) or [2155945](https://makerworld.com/models/2155945) (search summary; exact page not verified)
  - A ball-socket library recommends slight interference so the ball slides in with resistance. It exposes a tolerance parameter (examples 0.05–0.15) and a wall thickness, and prints the ball mount shaft-up without supports — [fb-library: ball_socket](https://fb-library.readthedocs.io/en/latest/ball_socket/) (search summary)
  - TPU 95A socket liners pressed into PLA sockets give friction with an intentionally tight fit, and higher TPU flow adds friction. Another design uses a slotted TPU socket with a locking collar whose position sets friction — [MakerWorld 3028868](https://makerworld.com/models/3028868) (search summary)
- **Real-vehicle rod ends (Heim joints):**
  - Misalignment capability is set by how far the ball swings before hitting the housing; "rod ends can handle misalignment of 17 degrees and more" depending on type — [Assembly Magazine: End of the Rod](https://assemblymag.com/articles/87864-motion-control-end-of-the-rod) (search summary)
  - Another rating shows ±12°. Over-angling makes the ball hit the housing lip and lock the joint, shearing the PTFE liner. Static ratings are about 25,000 lb (Pro-1) and 28,000 lb (4130 chromoly) for large ends — [Speedway Motors rod-end buyer's guide](https://www.speedwaymotors.com/the-toolbox/rod-end-and-heim-joint-buyers-guide/28762) (search summary)
  - Cartridge joints (Uniball) are rebuildable and factory-set; a Johnny Joint gives about 8° more movement than a Heim; high-misalignment spacers step down the bolt so the ball can swing further — [Speedway Motors](https://www.speedwaymotors.com/the-toolbox/rod-end-and-heim-joint-buyers-guide/28762); [The Ranger Station: suspension joints](https://www.therangerstation.com/tech/suspension-joints/) (search summary)

### Inferences
**Standard RC ball-joint parameter set** (sizes sourced, geometry estimated)
- Ball Ø D ∈ {4.8, 5.8, 6.8} mm.
- Through-hole 3 mm (M3 screw) for hollow balls, or an M3 threaded stud for 4.8 mm studs (L ≈ 5–6 mm per 3Racing and TLR).
- Turnbuckle thread M3 L/R at 1/10. 1/8 6.8 mm cups are associated with M4 hardware (Kyosho lists H = 4.8 mm) — thread size not confirmed.

**Snap-fit printed cup (design rule to calibrate, not sourced numbers)**
- Spherical seat Ø D_s = D + c, with c ≈ 0 to +0.1 mm for PETG/PA or −0.05 to −0.15 mm (preload) for TPU, following fb-library's interference approach.
- Entry lip Ø d_lip < D. Diametral interference i = D − d_lip, giving lip hoop strain ≈ i/d_lip.
  - TPU 95A tolerates large strains, so a solid TPU cup can use i ≈ 0.4–0.8 mm on a 4.8 mm ball.
  - PETG/PA need 3–4 slotted fingers and smaller i, otherwise they crack or creep.
- Expose D, c, i, slot count and wall thickness. Ship a test-coupon option (All3DP's "print only the joint" advice).

**Print-in-place ball joint**
- Radial gap 0.3 mm default, with a 0.2–0.6 mm range.
- Keep the gap in absolute mm when the generator scales parts (MakerWorld warning).
- Print with the joint axis vertical and the ball's support-free side up (fb-library's shaft-up advice).

**Material choice**
- TPU cups or liners for retention and dirt sealing.
- PETG/PA for rigid sockets with metal balls.
- Avoid printed balls in high-load links: use steel or aluminium RC balls on M3 screws.

**Joint mapping**
- A ball joint has three rotational DOF, which the OmiGears joint set cannot model.
- In a planar assembly, treat each ball joint as a revolute about the plane normal. Document that out-of-plane motion is not simulated.

### Gaps
- No standard (cross-brand) dimensions for RC ball cups (outer Ø, thread depth, pop-off force) were found. No pull-off-force data for printed cups (TPU vs PETG) was found.
- Real-vehicle ball-joint classes (load-carrying vs follower; tension vs compression loaded) were not covered by any source reached.
- Thread size for 6.8 mm cups and the exact XRAY 5.8 mm source page were not confirmed.

## 7. Shock absorbers: RC oil-shock anatomy, eye-to-eye length and travel per scale and vehicle type, springs, printable shocks, and real damper principles (damping vs velocity, motion ratio, wheel rate)

### Takeaway
An RC oil shock is:
- a 12 mm-class bore body (12 mm "big bore" at 1/10 per HobbyKing and Pro-Line; 12.6–14 mm body OD on crawler shocks)
- a 3–4 mm hardened, chromed steel shaft
- a drilled piston (hole count and diameter set damping)
- O-ring or X-ring shaft seals
- a bladder, vented or emulsion cap
- threaded preload collars and spring cups
- pivot-ball or eyelet ends.

Eye-to-eye lengths cluster at about 48 mm (1/24 crawler), about 85–105 mm (1/10 buggy) and 90–120 mm (1/10 crawler). Stroke is about 30–33% of extended length.

Wheel rate = spring rate × (spring travel/wheel travel)². Ride frequency is f = (1/2π)·√(k/m), and damping ratio guidance is about 0.25 (comfort), 0.45 (road holding) and 0.65–0.70 (race baseline).

Printed shocks work as printed bodies with bought steel shafts and O-rings, or TPU seals with real oil. Printed seals wear faster.

### Cited Findings
**RC shock anatomy and tuning (Tekno)**
- Damping depends on "Viscosity (thickness) of the shock oil", "Restriction of oil flow through the piston (affected by the number of holes in the piston and the hole diameter)" and "Velocity (speed) of the piston". "More holes or larger holes give softer damping." "Pack" is the oil feeling thicker the faster the piston moves, more pronounced with smaller holes. Choose pistons for the track and oil viscosity for the weather — [Tekno p.7](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- Build types:
  - **Standard:** a bladder compensates for shaft volume and the cap is sealed, so pressure forms above the bladder. The most common 1/8 build.
  - **Vented:** the same, plus a small hole in the cap, giving "less rebound effect".
  - **Emulsion:** no bladder; a cap "with an angled bleeder hole with a screw and seal" and an O-ring.
  - [Tekno p.7](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]
- Springs are rated by "spring weight". Softer means more roll and traction but a higher chance of bottoming; stiffer means less roll and more responsive. Ride height is set with preload collars. More shock lean gives softer initial, more progressive damping. Thicker sway bars reduce grip at their end — [Tekno pp.1, 7–8](https://teknoforums.com/misc/Tekno-RC-Setup-Guide.pdf) [fetched]

**Dimension data points [fetched unless noted]**
- **Gmade GM22007:** 103 mm hole to hole; shaft Ø 3.5 mm; 31 mm travel without the rubber bump stop; body Ø 14 mm; spring Ø 19 × 68 mm long; Delrin pistons; "double O-ring seals" — [RC Parts Exchange listings](https://sites.google.com/site/rcpartsexchange/shocks/shocks-sets)
- **RC4WD King 110 mm:** 75 mm compressed / 110 mm extended; 35 mm travel; shaft OD 3.97 mm; body OD 12.6 mm; spring OD 16.98 / ID 14.8 mm. **RC4WD King 120 mm:** 80 / 120 mm; 40 mm travel — [RC Parts Exchange](https://sites.google.com/site/rcpartsexchange/shocks/shocks-sets)
- **Pro-Line Pro-Spec (6308-31 rear):** 100 mm extended, 68.5 mm collapsed with no limiters; "3.5mm thick Shock Shaft"; pistons 1.4, 1.6 and 1.8 plus a blank; "Single Low Friction X-Ring Seal". **Pro-Spec Scaler:** 105 mm extended, about 72 mm collapsed, X-ring seals — [RC Parts Exchange](https://sites.google.com/site/rcpartsexchange/shocks/shocks-sets)
- **Redcat 6004/6002:** "90mm Center to Center" — [RC Parts Exchange](https://sites.google.com/site/rcpartsexchange/shocks/shocks-sets)
- A search summary attributed the 75/110 and 80/120 lengths to Pro-Line; the fetched page shows they belong to RC4WD King shocks (the search summary was wrong).
- **HobbyKing 12 mm alloy shocks:** a 43 mm body gives 100 mm ball to ball; a 35 mm body gives 85 mm — [HobbyKing 12×100](https://hobbyking.com/en_us/alu-shock-absorber-set43mm-12x100mm-2.html); [HobbyKing 12×85](https://hobbyking.com/en_us/alu-shock-absorber-set-35mm-12x85mm-2.html) (search summary)
- **Other product titles (search summary):**
  - 1/10 buggy shocks sold as "92mm Front + 105mm Rear" — [eBay KingVal](https://www.ebay.com/itm/314157020721)
  - 1/24 SCX24 threaded shocks "48MM" — [eBay](https://www.ebay.com/itm/165720452904)
  - 1/10 crawler big-bore shocks "75-115mm" — [eBay](https://ebay.com/itm/335211142768)
  - Hot Racing "105mm HD Big Bore" — [eBay](https://www.ebay.com/itm/389474853372)

**Printable shocks**
- "MyRCCar 1/10 Big Bore Shocks Complete, 55-110mm 12 different sizes". The holders, "seals" and piston should be printed in TPU "if you want to run your shock with real shock oil or silicone". Printed seals wear faster than bought ones — [MyMiniFactory 130109](https://www.myminifactory.com/object/3d-print-130109) (search summary; the page returned 403 when fetched)
- A sizing rule of thumb: shaft length ≈ half the maximum hole-to-hole length, and spring ≈ 25 mm shorter than that maximum. "An 80mm hole-to-hole shock will need a 3x40mm (3mm piano wire) shaft and a spring of 55mm length" (search summary; attributed to a hobbyist guide among the shock results, most likely the MyRCCar listing above; exact page not verified)
- A 1:5-scale printed shock with about 40 mm travel uses mineral (baby) oil, an M6×80 bolt as the piston rod, two 21×2 mm O-rings and one 6×4 mm O-ring per shock, and threads smoothed with scouring agent. Other fluids are fine if print material and O-rings are compatible — [Printables 774629](https://www.printables.com/model/774629-shock-absorber-damper-15-scale-rc) (search summary)
- Fully printed RC shock series exist (no performance data) — [Printables 1508233](https://www.printables.com/model/1508233-rc-car-shock-absorber-fully-printed-4); [Printables 768802](https://www.printables.com/model/768802-rc-car-shock-absorber-fully-printed-3). An article on additively manufactured RC shock springs also exists — [3DEXPERIENCE Makers](https://3dswym.3dexperience.3ds.com/post/makers-made-in-3d/design-for-additive-manufacturing-the-ideal-shock-absorber-spring-for-rc-cars_OpVCpYxcQCuUm4bwoO3udw) (search summary)

**Real damper and spring principles**
- Motion ratio is "the ratio of the displacement of the point of interest to that of another point". The page states wheel rate from spring rate with a squared motion ratio, but its rendered formulas are inconsistent about whether MR = wheel/spring or spring/wheel. It also says "The force in the spring is (roughly) the vertical force at the contact patch divided by the motion ratio", and that suspensions stiffen as the shock's inclination to horizontal approaches 90° (a statement flagged on the page) — [Wikipedia: Motion ratio](https://en.wikipedia.org/wiki/Motion_ratio) [fetched]
- Wheel rate = K × M² with M as the motion ratio, "squared because the mechanical advantage of the A-arm operates both on Force AND displacement of the spring"; the instant-centre ratio is a secondary correction — [GRM/Classic Motorsports forum](https://classicmotorsports.com/forum/grm/wheel-rate-calculation-discussion/241074/page1/) (search summary). Eibach's worksheet applies an angle correction factor for a spring inclined from vertical (formula not visible in the extracted text) — [Eibach suspension worksheet](https://eibach.com/storage/catalogs/suspension-worksheet.pdf) (search summary)
- Ride frequency f = 1/(2π)·√(K/M), with K in N/m and M in kg; front and rear frequencies are usually not equal. Damping ratio = actual damping / critical damping, trading response time against overshoot: "around 0.25" for passenger comfort and "between 0.65 and 0.70" as a race-car baseline — OptimumG Springs & Dampers tech tips, via copies at [LFS forum attachment](https://lfs.net/attachment/32094) and [Scribd](https://www.scribd.com/doc/246048157/Springs-Dampers) (search summary; originals not reached)
- Milliken (1995) gave about 0.45 as an optimum damping ratio for road holding on a compact car — [Eng-Tips thread](https://www.eng-tips.com/viewthread.cfm?qid=471668) (search summary)

### Inferences
**Shock parameter set for the generator, derived from the data points**
- Stroke ≈ 0.30–0.33 × extended eye-to-eye length: 31/103, 35/110, 40/120, 31.5/100 and 33/105 all fall in 0.30–0.33.
- Compressed length ≈ 0.67–0.70 × extended.
- Shaft Ø 3–3.5 mm at 1/10 (3.97 mm on RC4WD); 12 mm bore typical at 1/10 (12.6–14 mm body OD on crawler shocks).
- Spring ID must clear the body OD: for example 14.8 mm ID over a 12.6 mm body.
- Spring free length ≈ extended length − 25 mm (hobby rule), checked against solid height at full compression.

**Suggested presets (extended eye-to-eye; mix of sourced and estimated)**

| Vehicle | Extended | Stroke |
|---|---|---|
| 1/24 crawler | 48 mm | ≈ 15 mm (est.) |
| 1/10 buggy front | 85–92 mm | ≈ 27–30 mm (est.) |
| 1/10 buggy rear | 100–105 mm | ≈ 31–33 mm |
| 1/10 crawler | 90–120 mm | 31–40 mm |
| 1/5 | — | ≈ 40 mm (printed design) |

**Wheel rate (unambiguous convention)**
- Use the installation ratio IR = spring travel / wheel travel, so k_wheel = k_spring · IR².
- For a shock mounted at distance d from the arm pivot, with the wheel at distance A and the shock axis at angle θ to the mount-point path: IR ≈ (d/A)·cos θ, so k_wheel ≈ k·(d/A)²·cos²θ.
- That is the usual form of the angle correction. It agrees with Tekno's observation that leaning the shock softens the initial rate (θ grows), and that the rate becomes progressive when θ shrinks through the stroke. Spring force = wheel force / IR.

**RC ride frequency and damping (illustrative arithmetic, not sourced RC targets)**
- f = (1/2π)·√(k_wheel/m_corner), and c_crit = 2√(k_wheel·m_corner) at the wheel. The shock's damping coefficient at the shock is c_wheel/IR².
- Example: m_corner = 0.4 kg and k_wheel = 140 N/m give f ≈ 3.0 Hz.
- No RC-specific frequency or damping targets were found (see Gaps).

**Spring sizing**
- Helical compression springs follow k = G·d⁴/(8·D³·n). This is a standard textbook formula, not sourced here, with G ≈ 79–81 GPa for music wire.
- The generator should model springs as purchased parts (OD, ID, free length, rate) rather than printing them. Printed springs are only exploratory (3DEXPERIENCE article, no data).

**Printable shock strategy (from the printable-shock findings)**
1. **Oil shock:** printed body and cap (PETG/PA), bought O-rings (or TPU seals at the cost of wear), steel shaft (3 mm piano wire or a bolt shank), drilled or printed piston, silicone shock oil, and a TPU bladder or emulsion vent.
2. **Friction/air shock:** O-ring drag only, sealed air spring — simple but inconsistent (inference; no test data found).
3. **Coil-over with steel spring** plus a TPU bump stop. The bump stop sets the end of stroke, as Gmade's travel figure excludes its rubber stop.

**Joint mapping**
- Shock body to shaft is a slider joint, and the two eyes are revolute joints in the suspension plane. The arm, shock and chassis form a slider-crank, so the generator can animate the stroke and check that full bump stays within the stroke.

### Gaps
- No RC spring-rate tables (lb/in or "spring weight" per colour) were found, nor typical RC ride frequencies or damping ratios.
- Shock-oil viscosity units (wt vs cSt) and piston hole sizes per scale beyond Pro-Line's 1.4/1.6/1.8 were not covered.
- 1/8 shock bore and shaft sizes (for example 16 mm bore) were not confirmed in any source reached.
- Data on 1/28 (Mini-Z-class) suspension and dampers (friction dampers, oil-tube dampers) was not found.
- No test data compares printed oil, air and friction shocks.
