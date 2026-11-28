# Battery cells, battery holders with metal contacts, and mounts for RC electronics (for OmiGears generators)

Scope note: the generator will create original printed geometry. The notes below collect dimensions, tolerances and parameter sets only. **[BOUGHT]** marks purchased hardware (cells, contacts, springs, snaps, motors, servos, ESCs, switches). **[PRINTED]** marks geometry the plugin would generate. "Opened" means I read the primary document (often the drawing image itself). "Search summary" means the number came from a search-engine summary of the listed page and was not re-read on the page, so it carries lower confidence. Research date: 2026-11-28. The web-search budget ran out before every gap could be closed (see each Gaps list).

---

## 1. Cell dimensions and tolerances (AA, AAA, C, D, 9V, Li-ion, coin), button vs flat top, protected cells, chemistry differences

### Takeaway
Design pockets from the **maximum** envelope and design spring travel from the **max-minus-min length range**. Alkaline AA is Ø13.50–14.50 × 49.50–50.50 mm. Alkaline AAA is Ø9.50–10.50 × 43.30–44.50 mm. 9V (6LR61) is 15.5–17.5 × 24.5–26.5 × 46.5–48.5 mm, with terminals 12.45–12.95 mm apart. Li-ion "nominal" sizes hide large length spreads: an 18650 is about 65 mm flat-top, 67 mm unprotected button-top and 69–71 mm protected, and a 21700 can be up to Ø21.7 × 70.2 mm. One holder geometry cannot fit all of these without a long-travel spring, so the generator needs per-variant presets.

### Cited Findings
**AA (LR6 / ANSI 15A), bought cell**
- Energizer E91 (ANSI-15A, IEC-LR6) drawing: diameter **14.50 max / 13.50 min**, overall height **50.50 max / 49.50 min**, positive button diameter **5.50 max**, button height **1.00 min**, negative flat contact diameter **7.00 min**, step at the negative end **0.10 typical**. Typical weight 23.0 g, volume 8.1 cm³. The sheet notes "Physical values are for reference purposes and not intended for specific calculations" (opened) — [Energizer E91 datasheet, form EBC-1102-R (copy hosted by Connectec)](https://cdn.connectec.uk/Files/Products/Batteries/energizer_batteries/e91_aa_battery_datasheet.pdf)
- Wikipedia (citing IEC 60086-2 and Energizer): AA is 49.5–50.5 mm long including the button and 13.7–14.5 mm in diameter. The button is at least 1 mm high and at most 5.5 mm in diameter. The negative flat is at least 7 mm in diameter with at most 0.5 mm indent. Weight is about 23 g alkaline, 15 g lithium and 31 g NiMH — [Wikipedia: AA battery](https://en.wikipedia.org/wiki/AA_battery)
- NiMH AA (Panasonic eneloop): marketing spec 50.5 mm high, φ14.5 mm, 27 g (search summary) — [Panasonic eneloop lineup](https://panasonic.com/global/energy/products/eneloop/en/lineup/eneloop.html). The BK-3MCDE technical datasheet gives IEC dimensions of about 50.4 mm height and 14.35 mm diameter (search summary) — [RS-hosted eneloop datasheet](https://docs.rs-online.com/bfdc/A700000015963728.pdf)
- 14500 Li-ion is AA-sized but 3.6–3.7 V. Protected versions are slightly longer. Li-ion and primary lithium cells are "generally not interchangeable" — [Wikipedia: List of battery sizes](https://en.wikipedia.org/wiki/List_of_battery_sizes)

**AAA (LR03 / 24A), bought cell**
- Energizer E92: diameter **10.50 max / 9.50 min**, height **44.50 max / 43.30 min**. Terminal values were quoted as "3.80 max", "4.30 min" and "0.80 min" (search summary of E92 datasheet copies; the terminal labels were garbled). The most plausible reading, by analogy with the E91 layout, is button Ø3.80 max, negative flat Ø4.30 min and button height 0.80 min — [Energizer E92 datasheet copy (Battery Junction)](https://files.batteryjunction.com/frontend/files/energizer-e92bp-24.pdf); [Farnell copy](https://www.farnell.com/datasheets/2006028.pdf)
- NopSCADlib's AAA model uses a positive terminal of Ø3.8 × 0.8 mm, which matches that reading (opened) — [NopSCADlib vitamins/batteries.scad](https://raw.githubusercontent.com/nophead/NopSCADlib/master/vitamins/batteries.scad)

**C, D, N, sub-C, A23, 4.5 V, bought cells**
- Maximum envelopes: C (LR14) 26.2 × 50 mm, D (LR20) 34.2 × 61.5 mm, N (LR1) 12 × 30.2 mm, sub-C (NiMH/NiCd) 22.2 × 42.9 mm, A23 (8LR932, 12 V) 10.3 × 28.5 mm. The 4.5 V 3LR12 is 67 H × 62 L × 22 W mm, with 6–7 mm wide strip terminals (+ is the shorter strip) — [Wikipedia: List of battery sizes](https://en.wikipedia.org/wiki/List_of_battery_sizes)
- C (LR14): diameter 26.2 max / 24.9 min, height 50.0 max / 48.5 min (search summary of a datasheet) — [eeworld LR14 datasheet](https://datasheet.eeworld.com.cn/view/5946826.html)
- D (LR20): 34.2 mm diameter × 61.5 mm height (search summary) — [Panasonic LR20XW](https://energy.panasonic.com/ap/business/products/dry/models/LR20XW)

**9V (PP3, 6LR61 / ANSI 1604A), bought cell**
- Energizer 522 drawing: depth **17.50 max / 15.50 min**, width **26.50 max / 24.50 min**, overall height including terminals **48.50 max / 46.50 min**, body height to the shoulder **46.40 max**, terminal centre spacing **12.95 max / 12.45 min** (nominal 12.7 = 0.5 in). Terminal type "Miniature Snap". Typical weight 45 g, volume 21 cm³ (opened) — [Energizer 522 datasheet](https://data.energizer.com/pdfs/522.pdf)
- The smaller circular (male) terminal is **positive** and the larger hexagonal or octagonal (female) terminal is **negative** — [Wikipedia: List of battery sizes](https://en.wikipedia.org/wiki/List_of_battery_sizes)

**18650 / 21700 / other Li-ion, bought cells**
- Samsung INR18650-25R: diameter **18.33 ± 0.07 mm**, height **64.85 ± 0.15 mm**, weight 43.8 g typical / 45.0 g max (Samsung spec via secondary copies, search summary) — [INR18650-25R datasheet copy](https://www.kiwiquads.co.nz/wp-content/uploads/INR18650-25R-datasheet.pdf). A distributor gives a maximum envelope of 18.40 × 65.00 mm. lygte-info measured 65.0 ± 0.2 × 18.3 ± 0.2 mm — [lygte-info 25R review](https://lygte-info.dk/review/batteries2012/Samsung%20INR18650-25R%202500mAh%20(Green)%20UK.html)
- Molicel INR-21700-P42A official sheet: **Ø21.7 mm max, height 70.2 mm max, 70 g max**, steel can, 45 A continuous discharge, 4.2 A standard charge, impedance 10 mΩ AC (1 kHz) and 16 mΩ DC (10 A/1 s) (opened) — [Molicel P42A datasheet](https://www.rcscomponents.kiev.ua/datasheets/INR21700P42A-V4-80092.pdf). Other sources cite 21.55/70.15 mm max or 21.40 ± 0.15 / 70.00 ± 0.15 mm nominal, which conflicts (search summary) — [18650BatteryStore P42A](https://www.18650batterystore.com/products/molicel-p42a); [NKON P42A](https://www.nkon.nl/en/molicel-inr21700-p42a-4200mah-45a-malaysia.html)
- Nominal names: 18650 = 18 × 65 mm (about 68 mm with a protection circuit; "some circuits increase diameter instead"), 21700 = 21 × 70, 14500 = 14 × 50, 16340 = 16 × 34 (some protected cells are 16 × 36), 26650 = 26 × 65, 10440 = 10 × 44 (AAA size). Primary lithium CR123A (CR17345) is Ø17 × 34.5 mm, 3 V — [Wikipedia: List of battery sizes](https://en.wikipedia.org/wiki/List_of_battery_sizes)
- **Button vs flat, protected:** typical lengths are flat-top 65 mm, unprotected button-top 67 mm and protected button-top 69 mm. Panasonic NCR18650GA measures about 65.08 mm flat-top and about 69.5 mm as a protected button-top — [18650BatteryStore: protected vs unprotected](https://www.18650batterystore.com/pages/protected-vs-unprotected-18650); [NCR18650GA protected listing](https://www.18650batterystore.com/products/panasonic-ncr18650ga-3450mah-battery-protected-button-top). Forum users report that protection "added slightly more than 3 mm" and measure protected button-tops at 70–71 mm — [element14 thread "18650 battery length variation"](https://community.element14.com/technologies/power-management/f/forum/11564/18650-battery-length-variation)
- Series holders and many torches need a button top to make contact. Some holders put a rim around the positive contact so that only a button top reaches it, which prevents reverse insertion — [lygte-info: button or flat top](https://lygte-info.dk/info/Battery%20button%20or%20flat%20UK.html)
- NopSCADlib CAD cell table, as `[length, diameter, neg-terminal Ø, pos-terminal Ø, pos-terminal height]` (field meanings inferred from the column labels; GPL-3 library, so use the numbers only) (opened) — [NopSCADlib batteries.scad](https://raw.githubusercontent.com/nophead/NopSCADlib/master/vitamins/batteries.scad):
  - AA `50.5, 14.5, 11, 5.5, 1`; AAA `44.5, 10.5, 8, 3.8, 0.8`; C `50, 26.2, 20, 7.5, 1.5`; D `61.5, 34.2, 22, 8.2, 2.4`; A23 `28.5, 10.3, 5.2, 5.2, 1.0`
  - Samsung 25R 18650 `65, 18.3, 13, 10, 0` (flat top); "LUMINTOP 18650 with charger" `70.7, 18.4, 13, 5, 1`; 16340 `35.2, 16.4, 14, 6, 1.0`; 32700 `70.2, 32.4, 25, 13, 0`; 4680 `80.2, 46.2, 35, 35, 0`

**Coin cells, bought cells**
- Nominal sizes (Ø × thickness): CR2032 20 × 3.2, CR2025 20 × 2.5, CR2016 20 × 1.6, CR1220 12.5 × 2.0, CR1632 16 × 3.2, CR2450 24.5 × 5.0, CR2477 24.5 × 7.7, LR44/SR44 11.6 × 5.4 — [Wikipedia: List of battery sizes](https://en.wikipedia.org/wiki/List_of_battery_sizes)
- Panasonic CR2032: maximum diameter 20.0 mm, maximum height 3.2 mm, about 2.8 g (search summary) — [Panasonic CR2032 datasheet](https://energy.panasonic.com/dam/master/pdf/en/datasheet/lithium/CR2032_Datasheet_EN.pdf)

### Inferences
- **[PRINTED] Pocket sizing rule:** pocket Ø = D_max + radial clearance. Free length between contact faces = L_max + plate thickness + spring solid height + small margin. Spring preload at L_min must stay above zero. The required spring travel is therefore at least (L_max − L_min) plus preload. AA (E91) needs 1.0 mm of tolerance travel, AAA 1.2 mm, C about 1.5 mm. An 18650 slot meant to take flat-top through protected button-top cells needs about 5–6 mm. That is beyond any printed flexure (1–2 mm, see section 4), so the generator should offer separate "flat/unprotected" and "protected" presets or require a long coil spring.
- Model the positive button as a parameter (Ø ≤ 5.5 × ≥ 1.0 mm for AA, about Ø3.8 × 0.8 for AAA). A recess or rim around the positive contact, sized just above the button Ø and just below the button height, gives mechanical reverse-polarity protection for button-top cells. It cannot work for flat-top Li-ion (pos height 0 in the NopSCADlib table).
- NiMH AA (about 14.35–14.5 × 50.4–50.5) and alkaline share the same maximum envelope, so one AA preset with a 14.5 mm maximum diameter serves both. NiMH cells are heavier (27–31 g vs 23 g), which matters for clip retention under vibration.
- For 9V pockets, use 26.5 × 17.5 × 48.5 mm (maximum) plus clearance. The snap centre distance is 12.7 nominal (12.45–12.95 range).

### Gaps
- The IEC 60086-2 / ANSI C18 tables themselves are paywalled and were not read. Min/max values come from manufacturer sheets (Energizer) or summaries. One other E91 revision reportedly gives 49.20 mm minimum length, and an eneloop search summary attributed a 49.2–50.5 / 13.5–14.5 range to Wikipedia. Neither was verified.
- Energizer L91 (lithium AA), E93 (C), E95 (D) and CR2032 datasheets returned 404 at data.energizer.com, so lithium-AA dimensions and coin-cell minimums are missing.
- No datasheet tolerances were found for 14500, 16340, 26650 or protected 21700 cells, nor for button-top 21700 lengths.

---

## 2. Common RC battery packs and their sizes; trays and straps

### Takeaway
The 1/10 "standard" 2S hard case is held by racing rules to **139 mm × 47 mm × 25.1 mm maximum** (ROAR, with −3/−2/−3 mm tolerance; IFMAR 2S 139 × 47 including plugs). Real packs are 138–139 × 46–47.5 × 25–25.5 mm, with low-profile versions about 18.5 mm high. "Shorty" 2S packs are about 93–97 × 47 × 24.8–25.1 mm. Six-cell NiMH sub-C stick packs are about 130–140 × 45–48 × 23–25 mm. A tray generator should default to the rule envelope plus clearance and make L/W/H parameters.

### Cited Findings
- ROAR rule 8.3.2.2.1 (as quoted on a forum): LiPo maximum case 139 mm long (+0/−3 mm), 47 mm wide (+0/−2 mm), 25.1 mm high (+0/−3.0 mm), and a hard protective case is required (search summary) — [RCTech "ROAR approves LiPo"](https://www.rctech.net/forum/electric-road/201097-roar-approves-lipo-post4082503.html)
- IFMAR 2023 battery rules: 2S packs are limited to 139.0 × 47.0 mm "including plugs and connections". 1S packs are limited to 93.0 mm length. The height clause was cut off in the excerpt (search summary) — [IFMAR 2023 WC Electric Batteries and Motors](https://www.ifmar.org/wp-content/uploads/2023/05/2023%20IFMAR-WC-Electric%20BATTERIESandMOTORS%20VMar23.pdf)
- ROAR chassis rule 8.2.3: a chassis must accept batteries at the maximum allowed dimensions, and needing modification to fit them makes it illegal (search summary; rulebook revision not confirmed) — [ROAR rulebook (2013 PDF)](https://www.roarracing.com/downloads/2013_ROAR_Rule_Book.pdf)
- Shorty 2S examples: Reedy 5300 mAh 70C shorty is 93 × 47 × 24.8 mm — [Associated/Reedy](https://60years.associatedelectrics.com/reedy-lipo-5300mah-70c-7-4v-shorty/). LRP 6200 mAh HV shorty is 97 × 47 × 25.1 mm and ROAR approved — [Hobbies Direct LRP listing](https://hobbiesdirect.com.au/products/lrp-76v-6200mah-135c-hv-shorty-hard-case-lipo-battery-432285-50348)
- Standard 2S 5000 mAh hard cases: Voltz 138 × 46 × 25 mm — [Wheelspin Models](https://wheelspinmodels.co.uk/i/voltz-5000mah-hard-case-lipo-7.4v-2s-50c-deans-110895/). Turnigy 60C 139 (L) × 46 (W) × 25 (H) mm — [HobbyKing](https://hobbyking.com/en_us/turnigy-5000mah-2s-7-4v-60c-hardcase-pack.html). Gens Ace 2S stick 139 × 47.5 × 25.5 mm — [AMain](https://www.amainhobbies.com/gens-ace-2s-stick-50c-lipo-battery-w-tstyle-connector-7.4v-5000mah-type-2-ga-b1145/p1220724). Gens Ace Redline 2.0 low profile 139 × 47 × 18.5 mm — [gensace.de](https://www.gensace.de/gens-ace-redline-series-5000mah-7-4v-140c-2s1p-hardcase-hv-lipo-battery-pack-with-hardcase-56.html) (all search summaries)
- NiMH 7.2 V six-cell sub-C sticks: Reely 4200 mAh 137 × 48 × 25 mm, 467 g — [Conrad](https://www.conrad.com/en/p/reely-scale-model-battery-pack-nimh-7-2-v-4200-mah-no-of-cells-6-stick-tamiya-2618943.html). Gens Ace 5000 mAh 139 × 48 × 25 mm, 424 g — [Adrenaline RC](https://www.adrenalinercracing.com/products/gens-ace-6-cell-7-2v-5000mah-nimh-battery-w-tamiya-connector). Onyx 3000 mAh 134 × 45 × 24 mm — [Adrenaline RC](https://www.adrenalinercracing.com/products/onyx-7-2v-3000mah-6-cell-sub-c-stick-nimh-battery-star-plug). Turnigy 2000 mAh 130 × 45 × 23 mm, 269 g — [HobbyKing](https://hobbyking.com/turnigy-stick-pack-7-2v-2000mah-high-power-series-nimh.html). Onyx 5000 mAh 140 × 48 × 25 mm — [Big Boys With Cool Toys](https://www.bigboyswithcooltoys.ca/products/onxp5510-7-2v-5000mah-6-cell-sub-c-stick-nimh-battery-tamiya-connector) (search summaries)
- Sub-C cell nominal 22.2 × 42.9 mm — [Wikipedia: List of battery sizes](https://en.wikipedia.org/wiki/List_of_battery_sizes)

### Inferences
- **[PRINTED] Tray presets:** "2S standard hard case" 139 × 47 × 25.1 (the rule maximum, so every legal pack fits), "2S shorty" 97 × 47 × 25.1 (largest shorty found), "2S low profile" 139 × 47 × 18.5, and "6-cell NiMH stick" 140 × 48 × 25. Lead and plug exit is part of the IFMAR length limit, so leave a cable notch at one end.
- A six-cell sub-C stick is 3 cells long × 2 wide (3 × 42.9 = 128.7 mm plus wrap and leads; 2 × 22.2 = 44.4 mm plus wrap), which agrees with the 130–140 × 45–48 listings.
- An 18650 2S pack built side by side is about 2 × 18.4 = 36.8 mm wide × 65–70 mm long × 18.4 mm high before holder walls and nickel strip. A 2S2P hex/brick about doubles one footprint dimension (derived from section 1 cell sizes).

### Gaps
- No 3S hard-case dimensions were retrieved (the search budget ran out). 3S packs are typically taller or wider than 2S, but no figures are sourced here.
- No source was found for strap or tray conventions (strap width, hook-and-loop slot sizes, post-and-clip spacing). Treat these as user parameters.
- The current ROAR and EFRA 2026 rule texts were not opened ([EFRA Handbook 2026 Appendix 4](https://www.efra.ws/wp-content/uploads/2026/03/EFRA%20Handbook%202026%20Appendix%204.pdf) exists but was not read).

---

## 3. Contact hardware for holders (bought and DIY), how printed holders retain it, and the parameters a generator needs

### Takeaway
Contacts are either bought (Keystone-style stamped plates, leaf springs and coil springs; spring/plate combos about 9.3–10.4 mm square × 0.4–0.51 mm thick) or improvised: nickel strip (0.15 × 8 mm common), wire, paper clips, screws or pins, and printed flexures. A generic generator should model a contact as **plate (W × H × T) + optional tab + optional spring (OD, free length, solid length)** and retain it in a slot whose width is T plus a small clearance (one designer reserves about 0.1 mm), with an exit for the solder tab or wire.

### Cited Findings
**[BOUGHT] Keystone stamped contacts ("battery contacts for molded cases / snap-on AA and AAA")**
- Catalog list. AA: 209 (leaf spring, multiple), 290 and 291 (leaf spring, 2-cell), 210 (leaf spring, 2-cell), 288 (leaf spring), 228 (button "solid", multiple), 292 (button, 2-cell), 289, 293 and 297 (coil spring). AAA: 204, 295, 296 and 202 (leaf spring), 238 and 294 (button). The series is "for use in mounting in molded cases or self-contained battery compartments". Coil-spring contacts "are fabricated of durable 0.010" (0.25 mm) nickel-plated spring steel". Leaf and button types have a "solder-ear" for wire attachment. No dimensions are on the page (opened) — [DigiKey: Keystone Snap-On AA and AAA Battery Contacts](https://www.digikey.com.au/en/product-highlight/k/keystone/snap-on-aa-and-aaa-battery-contacts)
- 290 and 291 are left-side and right-side button-type positive/negative leaf contacts for A/AA, in .012" (0.30 mm) nickel-plated spring steel. 210 is a dual leaf spring in .012" spring steel joined by a web for rigidity (search summary) — [Keystone "Battery Contacts for Molded Cases" (DigiKey HTML copy, now HTTP 410)](https://www.digikey.at/htmldatasheets/production/1298908/0/0/1/battery-contacts-for-molded-cases.html); [Future Electronics 210](https://www.futureelectronics.com/p/7880578)
- 211, a single coil spring for A/AA, is wound from 0.025" (0.64 mm) spring-steel wire, nickel plated. Rapid lists it as 3.6 mm height and 7.4 mm length. A garbled table suggested length 17.4, OD 8.5, contact Ø3.6 and wire 0.64 mm, which is unverified (search summary) — [Rapid Online](https://rapidonline.com/keystone-battery-spring-contact-62294)
- 5205 single leaf contact (AA): H 12.7 × L 7.62 × W 5.08 mm (search summary) — [Future Electronics 5205](https://www.futureelectronics.com/fr/p/electromechanical--battery-holders-accessories/5205-keystone-6068234)
- 5226 (AAA/AAAA/N positive button plate with solder tab): height 0.409" (10.4 mm) × width 0.362" (9.2 mm) × thickness 0.020" (0.51 mm). The matching negative spring, 5204, is 0.362" wide and 0.020" thick. Family material is "Plate: .020 (.51) Steel, Nickel Plate; Spring: Spring Steel, Nickel Plate" (search summary) — [Octopart 5226](https://octopart.com/part/keystone/5226); [datasheets.com 5204](https://www.datasheets.com/keystone-electronics/5204)
- Coil spring wire or flat tabs pressing on the terminals are the two most common contact methods. Nickel plating is suggested to avoid galvanic corrosion between dissimilar metals — [Wikipedia: Battery holder](https://en.wikipedia.org/wiki/Battery_holder)

**[BOUGHT] Typical spring/plate geometry as modelled in a CAD library**
- NopSCADlib's `bcontact` (a generic AA-class spring/plate): plate **9.33 W × 9.75 H × 0.4 T mm**, tab fields **2.86** and **6** (probably tab width × length), a `[1.6, 3, 5]` field under the d1/d2 labels (probably the positive dimple or hole sizes), and spring `[4.5, batt_spring]`, where 4.5 mm is a spring dimension that the header does not clearly label (opened) — [NopSCADlib batteries.scad](https://raw.githubusercontent.com/nophead/NopSCADlib/master/vitamins/batteries.scad)

**[BOUGHT] 9V snap hardware** (dimensions in section 5)

**DIY contacts in printed holders**
- **Nickel strip:** a printed 18500 holder uses "2x Nickel strips, 8mm width soldered to header pins" and recommends 2 walls for strength in the thin parts — [Printables 18500 1S Battery Holder](https://www.printables.com/model/354040-18500-1s-battery-holder)
- **Wire contacts, no springs:** a 2 × AA holder uses separate contact pieces wired with 24 AWG. It is printed in PETG because PETG "tends to be a bit 'springier' than PLA" — [Printables 2 X AA Battery Holder – No Springs Required](https://www.printables.com/model/1027565-2-x-aa-battery-holder-no-springs-required-two-vers)
- **Paper clip + spring:** a build keeps a bent paper clip in place by making the parts' outer diameter match the tube's inner diameter, with a separate spring providing contact force (search summary) — [Maker Forums 18650 enclosure thread](https://forum.makerforums.info/t/these-are-the-3d-printed-enclosures-for-the-18650-batteries/66137)
- **Printed flexure spring:** the "flexing battery holder with integrated spring" (Thingiverse thing:456900) replaces the negative coil spring with "a flexible printed curled structure" that "flexes about 1 - 2mm" (opened) — [jpralves summary of thing:456900](https://jpralves.net/post/2015/06/02/flexing-battery-holders-with-integrated-spring.html)
- **Slot retention for bought contacts:** a MakerWorld modular AA holder has "reserved spring metal contact slots" for snap-in fitting "without glue or screws". The designer recommends "approximately 0.1mm assembly tolerance in the mounting position", and another shell set is "compatible with standard battery contact sets" (search summary of MakerWorld listings; claims were not mapped to individual pages) — [MakerWorld 2944018](https://makerworld.com/models/2944018), [MakerWorld 1643040](https://makerworld.com/models/1643040), [MakerWorld 2431567](https://www.makerworld.com/en/models/2431567)
- **Nickel strip current:** for 0.15 × 8 mm pure nickel, a vendor claims 20 A continuous for 60 min, with overload starting at 25 A. This is a low-quality reseller page and the claim is unverified — [reseller listing of SUIDI 0.15×8 strip](https://hamburgbrainschool.de/products/suidi-pure-nickel-strip-015x8mm-nickel-strip-tape-for-li-186/233602129/). A rule-of-thumb table gives 1P 0.15 × 8 mm (1.2 mm²) as **8–10 A max continuous** and assigns it about 5–7 A per cell in parallel links — [Zbotic nickel strip selection](https://zbotic.in/battery-tab-nickel-strip-width-and-thickness-selection/)

### Inferences
- **[PRINTED] Generic contact descriptor the generator should expose:**
  - `contact_type` ∈ {plate, coil spring, spring+plate combo, leaf, strip, screw+nut, pin/nail, wire loop, printed flexure}
  - `plate_w`, `plate_h`, `plate_t` (defaults about 9.3–10.4 × 9.2–9.75 × 0.4–0.51 for AA/AAA-class stamped plates)
  - `tab_w`, `tab_len`, `tab_side` (exit up/down/side)
  - `spring_od`, `spring_free_len`, `spring_solid_len`, `wire_d` (0.64 mm for Keystone 211-class)
  - `slot_clearance` (≈0.1 mm per the MakerWorld designer; expose a range)
  - `slot_depth`, `retention` ∈ {slide-in slot with end stop, side rails, snap latch, heat-set insert/screw, glue}
  - `strip_t` and `strip_w` (0.15 × 8 default), `screw_d` and `nut_af` for screw contacts
- **Length budget per contact stack:** plate side uses `plate_t`. Spring side uses `spring_solid_len` at the maximum cell plus `spring_free_len − travel` at the minimum. With a combined spring/plate, add both.
- A slot for a 0.4–0.51 mm plate is roughly 0.5–0.6 mm wide by this logic. A 0.15 mm nickel strip needs a slit rather than a slot, plus a backing wall, because the strip itself cannot hold preload.
- Printed-flexure travel (1–2 mm) covers AA/AAA length tolerance (1.0–1.2 mm) but not Li-ion button-top or protected spread (section 1), so restrict flexure contacts to alkaline/NiMH presets.

### Gaps
- No dimensioned datasheet was retrieved for Keystone 209, 228, 289, 290, 291, 292 or 293. Keystone's site and the DigiKey HTML datasheet (HTTP 410) were not accessible. Free and compressed spring lengths for any bought AA spring remain unsourced.
- MPD (Memory Protection Devices) contact or holder data was not retrieved.
- No sources were found for screw-, nail-, brass-pin- or pen-spring-based contacts (retention dimensions, preload, failure reports). The search budget ran out before these were covered.
- No measured contact-resistance figures were found for printed holders.

---

## 4. Popular parametric battery holder designs: their parameters and common problems

### Takeaway
Most "parametric battery" models online are **organizers** (no contacts). The real holder generators are the Thingiverse "flexing holder with integrated spring" (cells of arbitrary size and count, series or parallel, Li-ion balance leads), Addy771's OpenSCAD **Hex-Cell-Holder** for packs (rows × columns, rectangular or parallelogram, strip or bus, boxes, caps, insulators, wire clamp), and a few CadQuery or OpenSCAD AA/AAA holders. Reported problems are fit (too tight, or loose when printed with shrinkage), weak printed springs, misaligned cell-to-cell contact, and PLA creep (designers move to PETG).

### Cited Findings
- **Thingiverse thing:456900 (flexing holder):** built for "cylindrical cells of arbitrary size and number". It supports single cells, multiple cells in parallel or series, and serial Li-ion packs "with connectors for balanced charging". The printed curled spring flexes about 1–2 mm (opened summary; the Thingiverse page itself returned 403) — [jpralves summary](https://jpralves.net/post/2015/06/02/flexing-battery-holders-with-integrated-spring.html)
- **Addy771 Hex-Cell-Holder (OpenSCAD, GitHub):** generates "any number of rows, columns, rectangular or parallelogram, and strip or bus" holders for "any size cylindrical lithium cell". It tests the cell diameter (`cell_dia`) with `fit_test.scad`, can print the support as an insulator that goes over the strips, and offers a box (with a wire clamp for strain relief), caps over the terminals, experimental stacking pins and bolts, and batch STL scripts. The console reports whether a mirrored holder is needed and the total widths and lengths (opened) — [GitHub Addy771/Hex-Cell-Holder](https://github.com/Addy771/Hex-Cell-Holder)
- **Printables "Parametric battery holder" (CadQuery):** AAA, AA, C, D and 18650 "in custom layouts" (search summary) — [Printables 247577](https://www.printables.com/model/247577-parametric-battery-holder)
- **Printables "Simple Battery Holder (AA and AAA)":** ships a parameterized Fusion model and an OpenSCAD file (title only) — [Printables 1522509](https://www.printables.com/model/1522509-simple-battery-holder-aa-and-aaa-w-parameterized-f)
- **Ed Nisley OpenSCAD gists:** an AA alkaline case with lid and cell presets for AA, C, D and 18650 (search summary) — [gist 9d88e003…](https://gist.github.com/ednisley/9d88e003637e9f938d63239b62e598eb); [gist ee7c4519…](https://gist.github.com/ednisley/ee7c4519d73796762e65a766f455babd)
- **Organizers without contacts** (useful only for cell-preset lists): Printables 667088 presets AAAA, AAA, AA, C, D, 14500, 18650, 21700, 26650, coin cell, 4LR44, LR1, CR123A and Manual — [Printables 667088](https://www.printables.com/model/667088-customisable-battery-organizer-for-aaaa-aaa-aa-c-d). MakerWorld "Small-Battery Cases (Parametric) v3" lets the user set rows and columns, with or without a sheath — [MakerWorld 139151](https://makerworld.com/en/models/139151)
- **Reported problems:**
  - A print-in-place AA holder "seems maybe just a tad tight" for AA. The designer reduced the tightness in a January 2026 update, and another commenter used shrinkage compensation in PLA (search summary; listing not individually confirmed) — [MakerWorld 1374728](https://www.makerworld.com/en/models/1374728)
  - On a printed-spring holder, "the contacts still seem a weak point", so the user switched to commercial contacts (search summary) — same MakerWorld search set as above
  - "The positive end does not connect to the negative of the other battery" on a later print, pointing to contact alignment and spacing — [hackaday.io log](https://hackaday.io/project/188444/log/213908)
  - PETG is preferred for springy parts — [Printables 1027565](https://www.printables.com/model/1027565-2-x-aa-battery-holder-no-springs-required-two-vers)
  - Thin holder walls need at least 2 perimeters — [Printables 354040](https://www.printables.com/model/354040-18500-1s-battery-holder)

### Inferences
- **[PRINTED] Parameter set for an OmiGears battery-holder component** (union of the designs above plus sections 1 and 3):
  - Cell: `cell_preset` (AAA, AA, C, D, 9V, 14500, 16340/CR123A, 18650 flat, 18650 protected, 21700, 26650, coin), or manual `D_max/L_max/L_min/button_d/button_h`
  - Layout: `n_series`, `n_parallel`, `arrangement` (in-line end-to-end, side-by-side alternating polarity, grid, hex/parallelogram)
  - Contacts: contact descriptor (section 3) for end contacts and inter-cell bridges (dual contact or strip)
  - Clearances: `radial_clear`, `length_clear`, `slot_clear`
  - Body: `wall`, `floor`, `rib`/`retention_lip` (C-clip overlap that snaps over the cell)
  - Lid: `lid` (none / slide / snap / screw), `insulator` cover
  - Wiring: `wire_exit` (end / side / bottom), `wire_channel_d`, `strain_relief` (clamp or zig-zag)
  - Polarity: embossed +/− marks, rim-style polarity protection
  - Mounting: tabs, screw holes, strap slots
  - Fit test: an automatic `fit_test` coupon, as Addy771 does
- Series holders with alternating side-by-side cells need a bridging contact at every other end. Its plate must reach across 1 × cell pitch (cell D_max + rib), which is where "positive does not reach negative" alignment errors come from.
- Polarity mistakes are best handled by a rim or recess at the + end and by asymmetric bridges (sections 1 and 5).

### Gaps
- The Thingiverse page (403), the Printables "Ultimate Parametric Battery Box" 541519 (403) and the Hex-Cell-Holder `.scad` config (not reproduced on the GitHub page) were not readable, so exact parameter names and defaults are missing.
- No quantitative tolerance survey was found. The only numeric fit advice is the ≈0.1 mm contact-slot allowance.

---

## 5. 9V holders and snap clips; 18650 holders for 2S/3S RC packs vs spot-welded packs; safety

### Takeaway
A 9V holder must locate a 26.5 × 17.5 × 48.5 mm maximum body and snap terminals 12.45–12.95 mm apart. Bought snap studs (Keystone 261 class, Ø5.7 mm body) or T-style straps are the hardware. Spring-contact 18650 holders are only good for about 2–3 A per cell (springs heat up and lose temper). High-current RC packs should be spot-welded or bus-barred (0.15 × 8 mm nickel strip is about 8–10 A by rule of thumb) and protected by a BMS. LiPo storage is 3.80 V ± 0.05 V/cell, charging stops at 4.20 V/cell (4.35 V for HV packs), and charging and storage belong in a non-conductive, fireproof container.

### Cited Findings
**9V**
- Body and terminal envelope: see section 1 — [Energizer 522](https://data.energizer.com/pdfs/522.pdf)
- [BOUGHT] Keystone 261 snap stud (PC mount) fits a 0.093" (2.36 mm) hole and measures H 3.4 × L 7.9 × D 5.7 mm (search summary) — [Future Electronics 261](https://www.futureelectronics.com/p/electromechanical--battery-holders-accessories/261-keystone-3022590). Keystone also lists 262 (negative snap contact), 271 (positive snap, crimp) and 594 (positive snap, PC pin) — [DigiKey 262](https://www.digikey.com/en/products/detail/keystone-electronics/262/315817); [DigiKey 271](https://www.digikey.com/en/products/detail/keystone-electronics/271/315824); [DigiKey 594](https://www.digikey.com/en/products/detail/keystone-electronics/594/96741)
- [BOUGHT] Keystone T-style 9V straps have 4.00" (101.6 mm) leads (232, 235), 6.00" (152.4 mm) leads (233, 236) and 8.00" (203.2 mm) leads (234, 237). One RS listing gives a Keystone strap body as 13 × 8.5 × 25 mm (search summary) — [Keystone datasheet via Sierra IC](https://sierraic.com/buy_online/download/datasheet/373450/838); [DigiKey 235](https://www.digikey.ca/en/products/detail/keystone-electronics/235/303806)

**18650 holders vs welded packs**
- Spring holders are practical to about 2–3 A, and loads above about 3 A expose the springs and thin leads as the weak point. Welded packs are recommended for heavy loads, and unprotected high-drain cells such as the Samsung 25R (20 A continuous) need a BMS (search summary) — [Microcontrollerslab 18650 buying guide](https://microcontrollerslab.com/best-18650-batteries-holders-for-arduino-esp32-diy-battery-packs-buying-guide/)
- One vendor rates its holder contacts at 2 A. A Core Electronics 3 A-total holder adds that 3 A is "not recommended". Forum users report springs that "heat up due to the current and lose their spring" and "quite high internal resistance", and suggest reinforcing with copper braid or thicker wire. An anecdotal claim of Keystone 18650 holders at 20 A+ in e-cig mods is unverified (search summary) — [BudgetLightForum: 18650 holder max current](https://budgetlightforum.com/t/18650-holder-max-current/28271); [Core Electronics 2-way 18650 holder](https://core-electronics.com.au/2-way-18650-battery-holder-1.html.plain.md)
- A high-drain cell's own resistance is only 10 mΩ AC / 16 mΩ DC (Molicel P42A, 45 A continuous), so any holder contact resistance is comparable to or larger than the cell's — [Molicel P42A datasheet](https://www.rcscomponents.kiev.ua/datasheets/INR21700P42A-V4-80092.pdf)
- Nickel strip capacity: 0.15 × 8 mm is about 8–10 A continuous (rule of thumb) versus a 20 A vendor claim (section 3) — [Zbotic](https://zbotic.in/battery-tab-nickel-strip-width-and-thickness-selection/)
- Racing rules require a hard protective case for LiPo packs — [RCTech ROAR thread](https://www.rctech.net/forum/electric-road/201097-roar-approves-lipo-post4082503.html)

**LiPo charging and storage**
- Storage at "3.80 volts +/- .05 volts per cell" for standard LiPo, and the manufacturer's value for non-standard chemistries. Charge and store in "a non-conductive, fireproof container or bag" — [HobbyKing battery safety guidelines](https://hobbyking.com/en_us/battery-safety-guidelines); [HobbyKing: storing LiPos](https://hobbyking.com/pt_pt/blog/storing-lipos-for-beginners)
- Maximum charge 4.2 V/cell (4.35 V for LiHV). Do not store fully charged or fully discharged. Below 3.0 V/cell risks deep discharge. One guide suggests 4–27 °C storage (search summaries; vendor guidance, not a standard) — [GetFPV drone battery safety](https://www.getfpv.com/learn/fpv-essentials/drone-battery-safety/); [Unmanned Tech storage guide](https://www.unmannedtechshop.co.uk/blogs/knowledge-base/how-to-store-lipo-batteries-safely-long-term-storage-guide)

### Inferences
- **[PRINTED] 9V holder:** a pocket of 26.5 × 17.5 mm (+ clearance) with a retention lip or strap slot, and a terminal window at least 12.95 + snap size wide. If the generator embeds a snap stud pair instead of a strap, the stud mounting holes are about Ø2.36 mm at 12.7 mm centres (Keystone 261 class), with + (smaller stud) and − (larger socket) positions keyed so the battery can only go in one way.
- **Holder current class:** for loads above about 2–3 A per cell (RC drive motors), the generator should switch from "spring holder" mode to "pack frame" mode. That mode holds cells by their sides, leaves the ends open for welded or bolted strip or bus bars, adds an insulator cover and BMS bay, and needs a wire-clamp strain relief (Hex-Cell-Holder pattern, section 4).
- Low-current RC uses that suit spring holders: receiver or servo power from 4 × AA NiMH (4.8 V), lighting, and transmitter-style packs.

### Gaps
- No dimensioned drawing was obtained for the 9V snap stud and socket diameters. The Farnell PP3 snap datasheet timed out and no IEC terminal drawing was accessible.
- No source was found on per-cell fuse links or fuse wire for DIY 18650 packs, on BMS physical sizes, or on measured voltage drop for spring holders.

---

## 6. Mounting RC electronics: servos and splines, brushed motors (130–775, N20, TT), brushless inrunners and outrunners, ESCs, receivers, switches

### Takeaway
- **Standard servo:** body about 40 × 20 × 36–38 mm with ear holes at **49.5 × 10 mm** (Power HD drawing; some brands 48 mm).
- **9 g micro servo:** body about 22.2–23.1 × 11.8–11.9 mm with ear holes about **27.9 mm** apart (31.8–32.2 mm over the ears) and the ear underside about 15.8–16 mm above the base.
- **Splines (Hitec 2026 sheet):** 15T Ø4.0, 21T Ø5.0, micro 25T Ø5.0, 24T Ø5.76, 25T Ø6.0, 15T "mega" Ø8.0. By brand: Futaba 25T, Hitec 24T, JR 23T.
- **540 brushed and brushless:** Ø35.8 can, 2× M3 at **25.0 mm**, screw engagement ≤ 5 mm, Ø13 boss, Ø3.17 shaft.
- **N20:** 12 × 10 mm face, 2× M1.6 at **9.0 mm**, Ø3 D-shaft.
- **Outrunners:** 16 × 19 mm M3 X-pattern for 22xx–24xx, 19 × 25 for larger, 25 mm for 540 class.
- **2845 inrunner:** 16/19 mm M3.

### Cited Findings
**Servos [BOUGHT], body and mounting**
- Standard servo (Power HD drawing, as reported on the Pololu forum): "the mounting holes are separated by 49.5 mm and 10 mm". The shaft is "about 15 mm in the lengthwise direction from the closer pair of mounting holes" (user measurement) — [Pololu forum: Power HD 1501MG dimensions](https://forum.pololu.com/t/power-hd-high-torque-servo-1501mg-dimensions/4148)
- A vendor guide gives 49.5 mm ± 0.3 mm horizontal hole spacing, 3.2 mm holes and a 40 × 20 mm body class. It also gives conflicting other spacings, so it is low confidence — [KPower guide](https://www.kpower.com/insight_gearbox/7396.html). A ServoCity standard-servo bracket lists holes 48 mm apart (search summary) — [ServoCity steel 90° bracket](https://uk.robotshop.com/products/servocity-steel-90-servo-mounting-bracket-for-standard-size-servo)
- Futaba S3003 body: about 40 × 20 × 36 mm. Hubtronics gives 39.9 × 20.1 × 36.1 mm (search summary) — [Hubtronics S3003](https://hubtronics.in/1325); [Motion RC S3004](https://www.motionrc.com/collections/futaba-rc-electronics/products/futaba-s3004-ball-bearing-nylon-gear-servo-futm0004)
- Pololu's ABS bracket for standard servos (a printable reference) has **40.7 mm** clear length between the walls the servo body sits in, 22.5 mm wall height, 2.2 mm walls and flanges, and its own base holes 2× Ø3.3 at 51.0 mm "for #4 or M3 screws" (opened drawing) — [Pololu bracket 3435 drawing](https://www.pololu.com/file/0J1580/mounting-bracket-for-standard-size-servos-dimensions.pdf)
- TowerPro SG90 drawing: body **22.2 × 11.8 mm**, **32.2 mm** over the ears, overall height **31 mm**, **16 mm** from base to ear underside, 9 g. Wires are orange (signal), red (+) and brown (−). Pulse 0.5–2.4 ms, 1.45 ms centre, 20 ms period (opened) — [TowerPro SG90 sheet (U-Tokyo copy)](https://www.brain.rcast.u-tokyo.ac.jp/aad/wp-content/uploads/2024/12/SG90_a.pdf)
- Generic 9 g RM001-S drawing: body **23.10 × 11.90 mm**, case height 26.00 mm, ear underside at **15.80 mm**, overall height 30.60 mm, ear holes **27.90 mm** centre-to-centre, **31.80 mm** over the ears (opened) — [SparkFun RM001-S 9 g servo drawing](https://cdn.sparkfun.com/assets/4/4/a/5/8/RM001-S__9g__servo_a.pdf)
- A SparkFun sub-micro servo (smaller class) has holes 23.5 mm apart. A KPower article claiming about 23 mm for SG90-class servos is contradicted by the drawings above (search summaries) — [SparkFun sub-micro servo](https://www.sparkfun.com/servo-generic-sub-micro-size.html); [KPower 9 g article](https://www.kpower.com/insight_servo/2399.html)

**Servo output splines (horn interface)**
- Hitec "Horn & Spline Technical Data Sheet" V3.0.1 (© 2026) gives these serrations and nominal diameters (opened) — [Hitec horn & spline data sheet (Multiplex copy)](https://shop.multiplex-rc.de/userdata/files/HITEC%20SERVO%20ACTUATOR%20HORN%20%26%20SPLINE%20TECHNICAL%20DATA%20SHEET_v3_0_1_26C.pdf):
  - **F15T Ø4.0** for feather servos HS-40, HS-45HB, HS-53, HS-55, HS-5055MG and HS-7115TH
  - **F21T Ø5.0** for BD10-CAN
  - **Micro 25T Ø5.0** for HS-65HB/MG, HS-70MG, HS-125MG, HS-5065MG, HS-5070MH, HS-5125MG and D/MD micro models
  - **H24T Ø5.76** for most classic Hitec standard, mini and micro servos, e.g. HS-75BB, HS-81, HS-82MG, HS-85BB/MG, HS-225, HS-311, HS-322HD, HS-325HB, HS-422, HS-425BB, HS-485HB, HS-625MG, HS-645MG, HS-5245MG, HS-5645MG, HS-7950TH
  - **F25T Ø6.0** for BD20-CAN
  - **H25T Ø6.0** for HS-318, HS-488HB, HS-788HB, HS-8775MG and the newer D-series (D485HW, D625MW, D645MW, D646WP, D950TW, D951TW, …)
  - **15T Ø8.0** for large-scale servos HS-805BB/MG, HS-5765MH, HS-1005SGT, HS-1100WP, D840WP, D845WP
  - **Square 4 / 5 / 6.5 / 8 / 10 / 12 mm** output drives for the SG/SU/SR brushless CAN series
  - Example horn FS-IL15: hub Ø6.0, screw hole Ø1.8, arm holes Ø1.0 at 7.5, 10.5 and 13.5 mm radius, arm 2.0 mm and hub 3.5 mm thick. Drawing tolerance is 0.5–8.99 ±0.05 and 9.0–119.9 ±0.1 mm.
- Tooth counts by brand: Futaba 25T, Hitec 24T, JR 23T (forum chart). Hitec moved newer models to 25T (search summaries) — [RCTech standard-size servo spline guide](https://www.rctech.net/forum/radio-electronics/435027-standard-size-servos-splines-guide.html); [RCTech "not all 25T splines the same"](https://www.rctech.net/forum/electric-off-road/1072639-am-i-nuts-all-25t-servo-splines-not-same.html)

**Brushed motors [BOUGHT]**
- Mabuchi RS-540RH/SH drawing:
  - Can Ø**35.8**, can length **50.0**, overall **67.0**; shaft and boss protrude **13.0** ahead of the mounting face
  - Front bearing boss Ø**13.0**, shaft Ø**3.17**, rear boss Ø10.2 (27.4 REF)
  - **2× ISO M3.0×0.5 tapped holes at 25.0 mm**; "Usable machine screw length 5.0 max. from motor mounting surface"
  - Vent holes in the front face; terminals 25.6 mm apart; weight about 160 g
  - (opened) — [Mabuchi RS-540RH/SH datasheet](https://www.mikrocontroller.net/attachment/228490/rs_540rhsh.pdf)
- RS-380 family: Ø27.7 can, 37.8 mm length, 2× M2.6×0.45 tapped holes, usable screw length 4.0 mm max, RS-380PH about 80 g. The hole spacing could not be isolated: the values 20.0 and 16.0 appear in the drawing text unlabeled (search summary of the Mabuchi drawing and Pelonis 380 clone sheets) — [Mabuchi RS-380PH PDF (now 404)](https://www.electro-tech-online.com/custompdfs/2011/01/rs_380ph.pdf); [Pelonis brushed DC catalog p.43](https://catalog.pelonistechnologies.com/Asset/Brushed-DC-Series-Micro-Motors-43.pdf)
- FA-130 (Tamiya/Mabuchi): Ø2 mm shaft protruding 7.3 mm beyond the front bearing, can 15 mm over the flats and 20 mm over the round, 1.5–3 V (search summary) — [Pololu FA-130](https://www.pololu.com/product/77); [Hobby Engineering](https://hobbyengineering.com/products/h2242)
- 550/555 class: "RS-555SH … 57mm x 36mm" — [Parts Express](https://www.parts-express.com/Mabuchi-Type-Motor-RS-555SH-12V-DC-Motor-9-15V-57mm-x-36mm-125-566). One RS-550 listing gives 57 mm × 37.5 mm with a Ø3.175 mm D-shaft about 9 mm long (search summary; individual listing not confirmed) — [AndyMark RS-550](https://andymark.com/products/550-dc-motor-rs-550vc-7527f)
- 775 class: Ø42 mm (Ø45 with magnetic shield), 66–66.5 mm long, Ø5 × 19.5 mm shaft, M4 mounting screws. The hole spacing was not found (search summary) — [RobotShop 775](https://ca.robotshop.com/products/e-s-motor-775-dc-motor-high-speed-big-torque-24v-8300-rpm); [Mantech 775 datasheet](https://www.mantech.co.za/datasheets/products/240272.pdf)

**Small geared motors [BOUGHT]**
- Pololu micro metal gearmotor (N20 class) drawing, 2024 (opened) — [Pololu micro metal gearmotor dimensions](https://pololu.com/file/0J949/micro-metal-gearmotor-dimensions.pdf):
  - Gearbox face **12.0 × 10.0 mm**; **2× M1.6** holes 4.5 mm either side of the shaft (**9.0 mm** centres)
  - Output **Ø3.0 D-shaft (2.5 mm across the flat), 10 mm long**; Ø4.0 bushing boss 0.7 mm high
  - Gearbox length **9 mm** (12.5 mm for 1000:1); motor can 15 mm (15.4 mm HPCB)
  - Overall length 25.6 mm max without encoder (29.1 mm at 1000:1); 32.5 mm with the 12 CPR encoder (+8 mm; encoder envelope 13.6 × 12.5 mm, 13–14 mm high); extended rear shaft Ø1.0
- A clone (CHF-GM12-N20) lists 2× M1.6 at **7.7 mm** centres, so the spacing differs by maker (search summary) — [CHF-GM12-N20 listing](https://rcdrone.top/products/chf-gm12-n20-micro-dc-gear-motor)
- TT "yellow" gearmotor (Adafruit 3777, 1:48, 3–6 V, about 200 RPM): body 70 × 22 × 18 mm, 30.6 g. Adafruit's L-bracket uses "2 x 25mm long M3 Pan heads (These go through the motor body)". The metal-gear version (3802) is 69.5 × 22 × 20.7 mm with an M2.5 × 12.5 mm shaft screw. Adafruit's snap-on hub (3769) has mounting holes about 26 mm apart, Ø4.2 mm (search summaries) — [Adafruit 3777 sheet copy](https://static.chipdip.ru/lib/350/DOC011350884.pdf); [Adafruit 3802](https://www.adafruit.com/products/3802); [Adafruit 3769 hub](https://www.adafruit.com/product/3769); [L-bracket listing](https://littlebirdelectronics.com.au/products/motor-mount-for-tt-gearbox-dc-motors-l-bracket-type.md). SunFounder lists the 1:48 TT body as 70 × 22.3 × 36.9 mm — [SunFounder TT motor](https://docs.sunfounder.com/projects/3in1-kit-v2/en/latest/components/component_tt_motor.html)

**Brushless [BOUGHT]**
- 3650 inrunner (1/10): housing Ø36 × 50 mm — [SkyRC FuriaX Supa 3650](https://www.lindinger.at/en/CARS-BOATS/CAR-TRUCK-POWERPLANTS/Electric-Motors/SKYRC-FuriaX-Supa-3650-2300kV-Brushless-Motor/9814203); [Vishan BD3650](https://www.directindustry.com/prod/vishan-motor/product-190241-2842264.html)
  - Shaft 3.175 mm — [Rocket Surpass 3650](https://hobbyking.com/de_de/rocket-surpass-3650-5400kv-1-10th-scale-rc-car-truck-sensorless-brushless-motor.html); [Hobbywing EZRUN 3650](https://www.hobbywing.com/en/products/ezrun-3650s251). Some industrial 3650s use 3 mm — [E-S Motor 36 mm BLDC](https://www.robotshop.com/products/e-s-motor-24v-36mm-diameter-brushless-dc-motor-8000-rpm)
  - The 540-class standard pattern is "25mm for M3 screws (standard 540)" (search summaries) — [Revolver 540 outrunner](https://store.hobbyetc.com/parts/view/165739)
- 2845 (1/12–1/14): Rocket Surpass KK2845 is Ø28 × 47 mm can, M3 at **16/19 mm**. Hobbywing's 1/12–1/14 motor documentation lists M2.5 and M3 screws and hole-spacing groups of **14, 16 and 17 mm** (search summaries) — [HobbyKing KK2845](https://hobbyking.com/rocket-surpass-kk2845-5900kv-1-12-14th-scale-waterproof-car-truck-sensorless-brushless-motor.html); [Hobbywing doc](https://www.hobbywing.com/en/uploads/file/20240229/820c9c132d74810656559529b808d501.pdf)
- Outrunners: 220X–240X motors "most often" use a 16 × 19 mm pattern with M3 threads and an M5 shaft, and 16 × 16 is increasingly common — [IntoFPV thread citing GetFPV](https://intofpv.com/archive/index.php/thread-9457.html)
  - EMax 2215/25: 4× M3, 19.0 ± 0.1 mm and 16.0 ± 0.1 mm diagonals — [EMax 2215 listing](https://rcdrone.top/products/budget-2215-25-outrunner-brushless-motor)
  - HobbyKing D2205: "M3 x 16/19mm" — [HobbyKing D2205](https://hobbyking.com/brushless-motor-d2205-2300kv-ccw.html)
  - A mount with offset 16 × 19 and 19 × 25 X patterns warns that screws that are too long damage the windings (search summary) — [Horizon Park 400 listing](https://horizonhobby.com/product/park-400-brushless-outrunner-motor-740kv-3.5mm-bullet/EFLM1300.html)

**ESC, receiver, switches [BOUGHT]**
- Hobbywing QuicRun WP 1060 brushed ESC: 36.5 × 32.0 × 18.0 mm, 39 g (Hobbywing page). AMain gives 35.5 × 32.18 × 18 mm (search summary) — [Hobbywing QuicRun WP 1060](https://www.hobbywing.com/en/products/quicrun-wp-1060-brushed55); [AMain](https://www.amainhobbies.com/hobbywing-quicrun-1060-1-10-brushed-esc-hwa30120201/p713266)
- FlySky FS-GR3E 3-channel receiver: 35 × 22 × 12 mm, 5 g — [Galaxus](https://www.galaxus.fr/en/s5/product/fly-sky-receiver-flysky-fs-gr3e-rc-receivers-33398518); [Evelta](https://evelta.com/fs-gr3e-0b01-2-4g-3channel-receiver-afhds-200m-pwm-flysky/). Other listings give 37.6 × 22.3 × 13 mm, 6.5 g (search summary) — [OZRC](https://ozrc.com.au/products/flysky-gr3e-receiver)
- Switches:
  - Futaba ESW-2J electronic switch: 23.6 × 19.6 × 7.6 mm — [ESW-2J manual](https://manualedistruzioni.it/futaba/switch/esw-2j/user-manual/zags)
  - Futaba mechanical switch: "use the mounting plate … as a template for the cutout and screw holes" — [Futaba T18SZ manual p.41](https://www.manualslib.com/manual/972049/Futaba-T18sz.html?page=41)
  - RC4WD mini switch: 27 mm hole-to-hole, M1.6 tabs — [Wheelspin RC4WD switch](https://wheelspinmodels.co.uk/i/292821/)
  - EMCOTEC MPS: Ø15.2 mm hole, 6 screw holes on a Ø21 mm circle, 2.4 mm (or 1.6 mm) drill — [EMCOTEC MPS manual](https://www.lindinger.at/media/87/0e/11/1604926813/90030_EN_Manual_-.pdf)
  - EMCOTEC DPSI Micro: Ø5 mm LED hole and two Ø3 mm screw holes — [DPSI Micro manual](https://www.hacker-motor.com/daten/anleitungen/emcotec/Anleitung_DPSI_Micro_MPS_EN.pdf)
  - (all search summaries)

### Inferences
- **[PRINTED] Servo mount parameters:**
  - `body_l`, `body_w` (+ clearance), `ear_hole_pitch_l` (49.5 standard / 27.9 micro), `ear_hole_pitch_w` (10 standard / single hole micro)
  - `ear_underside_h` (15.8–16 micro), `screw` (M2/M2.5/M3 or #2/#4 self-tapper), `shaft_offset` (about 15 mm from the near hole pair, standard)
  - Presets "standard", "9 g micro", and a user preset for mini, low-profile and 1/24
- **[PRINTED] Horn/spline bores:** a printed horn needs `spline_teeth` + `spline_od` (15T/4.0, 21T/5.0, 25T/5.0 micro, 24T/5.76, 25T/6.0, 23T JR) and a screw hole (Ø1.8 clearance in Hitec's feather horn). Printed splines are fragile, so offering "clamp a bought horn" as an alternative is sensible.
- **[PRINTED] Motor plate parameters:**
  - `hole_pitch` (25.0 for 540/550 class, 9.0 N20), `thread` (M3 / M2.6 / M1.6), `boss_d` (13.0 for 540) + clearance
  - Slotted holes for gear-mesh adjustment
  - **Plate thickness must keep screw engagement within the motor's limit** (≤ 5.0 mm into a 540, ≤ 4.0 mm into a 380, per Mabuchi), and too-long screws also wreck brushless windings
  - Outrunner X-mount: diagonal pairs 16/19 (22xx) or 19/25 (28–35xx), centre clearance for the shaft and circlip
- **[PRINTED] Boxes:** ESC box about 37 × 33 × 19 mm inside (QuicRun 1060 + clearance), receiver box about 38 × 23 × 13 mm (largest FS-GR3E figure), with antenna-tube and wire exits. Switch-mount presets should be built from the bought switch's own template or plate.

### Gaps
- No manufacturer drawing was found for the standard-servo hole pattern (only a forum report of a Power HD drawing, 49.5 × 10, versus a 48 mm bracket) or for mini, low-profile or 1/24 (SCX24-class) micro servos. SG90 spline tooth count and diameter were not sourced.
- Motor patterns not sourced: 130/FA-130 holes, 180, 260, 280, 370, 390, 550 holes, 775 hole spacing (M4 only), the 380 hole spacing, TT body hole spacing, and 2430 inrunner dimensions.
- ESC sizes beyond the QuicRun 1060 (e.g. 10BL60), more receivers, strap and tray conventions, and wire-routing practice (grommets, cable-tie anchor sizes) were not researched before the search budget ran out.
