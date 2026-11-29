# OmiLaser: a SolidCraft plugin

Parts cut and engraved from sheet on a laser, a blue diode by default. OmiLaser keeps your laser's
profile in the design, lays out the test pieces that tune it, and makes grid plates that bolt to
the printed Omi parts, decks, gaskets and pads, trim templates for Lexan bodies, and boxes with
finger, tab-and-slot or T-slot joints. Every outline is grown for the kerf, so parts fit straight
off the laser. Its commands sit behind one button, **Laser**, in the Plugins group on the Model
tab, and in the Plugins menu:

| Entry | What it makes |
|---|---|
| `laser` | **Laser profile and test pieces**: your laser, its kerf, the sheet and the power and speed of each role, saved in the design; or the test pieces that measure them: a kerf comb with a vernier, a fit ladder for slots and tabs, a hole gauge, a finger-joint pair and an engraving grid |
| `plate` | **Plates**: grid plates on the Omi grid or the 8 mm toy grid, decks with a servo's cut-out and strap slots, gaskets and pads following a face you pick, and trim templates for Lexan bodies |
| `box` | **Boxes**: finger-jointed, tab-and-slot or T-slot with captive nuts; open, closed, or with a lift-off, sliding or living-hinge lid; mounting holes on the grid. Each panel laid flat for cutting and placed again in the assembled box |

![A finger-jointed box for a battery, assembled, its five panels laid flat in front of it as they are cut](images/omilaser-landscape.png)

Everything OmiLaser makes is ordinary SolidCraft modelling: each part is a component holding a
sheet body as thick as your sheet, extruded from its cut sketch, with its engraving and score
lines cut a fraction of a millimetre into its top so you can see them. A run is a single undo step.
The plugin needs no file, network or settings access. The pictures here are SolidCraft's own
renders of what OmiLaser made.

**Never on a laser:** PVC and vinyl, artificial leather, ABS, polycarbonate (Lexan bodies), HDPE,
PTFE, polystyrene and polypropylene foams, fibreglass (G10, FR4), coated carbon fibre, neoprene,
and self-adhesive or flame-retardant sheet: they give off chlorine, cyanide or other fumes, or
catch fire. **A blue diode won't cut or mark** clear, blue or white acrylic, or white and clear
filament: its beam passes through or bounces off.

## Install

**Requires SolidCraft 0.51.0 or later.** OmiLaser's version follows the SolidCraft release it
targets: 0.51.0 is built for SolidCraft 0.51 and tested on 0.51.2.

Download `omilaser-0.51.0.zip` from the
[latest release](https://github.com/omigamedev/omilaser/releases/latest). In SolidCraft (desktop),
open **Preferences > Plugins > Install plugin…** and pick it. The review lists the SolidCraft
commands it may use (sketches, extrudes, sheet metal recognition and its rules, components and
their placements, the design's parameters and print faces, and the faces, edges and sketches it
reads); it asks for no file or network access. OmiLaser's plugin id is `omilaser`, so its commands
are `omilaser.laser`, `omilaser.plate` and `omilaser.box`.

**Updates.** SolidCraft looks for newer versions itself, at each start and once a day, among the
releases of [omigamedev/omilaser](https://github.com/omigamedev/omilaser). A newer one shows
**Update to …** on the plugin's card in **Preferences > Plugins**.

**Exporting to LightBurn.** OmiLaser makes the parts; its companion
[OmiLaser Export](https://github.com/omigamedev/omilaser-export) writes them as a LightBurn project
or a laser SVG, each role on its own layer with its power and speed (SolidCraft allows one kind of
entry per plugin, so the exporter is a plugin of its own). Every part is sheet metal too, so
SolidCraft's own **Export Flat Pattern as DXF** writes its flat pattern, the score and engrave lines
as pockets.

## The laser profile

**Laser profile** saves your laser's numbers in the design as parameters, `laser_*`, beside the
printer profile's `print_*`: every laser part and OmiLaser Export read them, they show in
SolidCraft's Parameters list, and they are saved with the design. A design without them takes a
10 W blue diode cutting 3 mm birch plywood. The form opens with the design's profile; a number that
follows the material table shows as 0 and goes on following it when you change the material or
the laser's power, and one you set stays as you set it.

| Setting | Default | Range |
|---|---|---|
| Laser | blue diode, 450 nm | diode · CO2 · fibre |
| Optical power | 10 W | 1–200 W; 5–40 for a diode module |
| Material | birch plywood | the table below |
| Thickness | 3 mm (the material's usual) | 0.05–20: measure your sheet, 3 mm plywood is 2.8 to 3.2 |
| Kerf | 0.10 mm (0.20 on CO2) | 0.01–1: the kerf comb measures yours |
| Kerf made up | in the parts' outlines | outlines · LightBurn's layer |
| Power, speed and passes | the material table's | power 1–100 %, speed 0.1–2000 mm/s, passes 1–50 |
| LightBurn layers | C02 cut · C01 score · C00 engrave · T1 notes | any of C00–C29, T1, T2 |

### Kerf

The beam burns away a band a kerf wide, so OmiLaser draws every outline half a kerf outside the
part and every hole half a kerf inside it: the cut edge lands on the drawing. A slot, a finger or a
hole then comes out at its size, which every laser program can cut. Set **Kerf made up** to
LightBurn's layer instead and the outlines are drawn as the parts come out, for LightBurn's own
kerf offset: never both. The kerf comb is always cut as drawn, since it measures the kerf.

### Materials

The sheets a blue diode cuts, each with its usual thickness and xTool's settings for its D1 at 10 W
(the "D1 (10W) Materials parameters for reference" spreadsheet on support.xtool.com):

| Material | Sheet | Cut: mm/s, %, passes | Score | Engrave | Watch |
|---|---|---|---|---|---|
| Birch plywood | 3 | 3, 100, 2 | 30 mm/s, 80 % | 60 mm/s, 90 % | glue layers vary between sheets |
| MDF | 3 | 1, 100, 4 | 50, 70 | 100, 100 | formaldehyde resin: some labs ban it |
| Dark opaque acrylic | 3 | 3, 100, 2 | 50, 50 | 50, 50 | black or dark only on a diode |
| Card or chipboard | 1 | 15, 80, 2 | 80, 70 | 80, 50 | can catch fire: stay with it |
| Wool felt | 3 | 3, 50, 1 | 80, 50 | 100, 20 | wool, not coated or synthetic |
| Cork sheet | 3 | 20, 50, 1 | 60, 30 | 60, 20 | the table's cork has a fabric backing |
| Vegetable-tanned leather | 2 | 10, 100, 3 | 80, 50 | 100, 50 | never chrome-tanned or artificial |
| Paper (100–150 g/m²) | 0.2 | 20, 40, 1 | 60, 40 | 120, 50 | hold it flat |
| PET film (Mylar) | 0.2 | 12, 80, 1 | 80, 50 | 100, 30 | dark film: clear PET lets the beam through |

### Power and speed

Each role, cut, score and engrave, has its power (%) and its speed (mm/s, LightBurn's own unit in
its files; × 60 for mm/min), and the cut its passes. For a laser of another power, cutting speeds
scale with it and scoring and engraving powers against it, so each puts about the same energy into
the sheet: at 20 W plywood cuts at 6 mm/s and engraves at 45 %. Where a mark would want more than
100 %, under 10 W, it runs at 100 % and slower: at 5 W plywood engraves at 100 % and 33.3 mm/s
(and under 5 %, on a powerful laser, at 5 % and faster). Creality's Falcon2 22 W and 40 W
tables agree within about 15 %. They are starting values: the engraving grid and a test cut tell
what your machine wants.

### LightBurn layers

The layer OmiLaser Export puts each role on: cuts on C02 (red), score lines on C01 (blue), filled
regions on C00 (black), guides on the T1 tool layer, which is never sent to the laser. Red cut,
blue score and black fill also suit K40 Whisperer.

## Test pieces

**Laser profile › Make test pieces** lays out the pieces drawn with the design's profile, in rows
no wider than 320 mm so that a set fits a diode laser's bed, each scoring its own numbers. Cut
them on the sheet you will use, read them, and save what you read in the profile.

![The test pieces: the kerf comb, the fit ladder's slots and tabs, the hole gauge, the finger-joint pair and the engraving grid](images/test-pieces.png)

- **Kerf comb.** Ten strips in a frame, cut as drawn. Push the strips to the left: every strip has
  moved by the kerfs of the cuts to its left, so the last has moved ten kerfs. Read the vernier
  between it and the frame: the whole millimetres are the frame's line just right of the strip's
  0, the last its 0 has passed, counted from the frame's 0; the tenths are the strip's line that
  meets a frame line. A reading of 1.2 is a kerf of 0.12 mm.
- **Fit ladder.** Nine slots from 0.20 mm narrower to 0.20 wider than the sheet, in 0.05 steps:
  slide a scrap of your sheet into them; the narrowest it goes into by hand is its fit, the
  thickness to save. Seven tabs from a finger's width to 0.30 less: the widest that goes into the
  slot bar's finger notch by hand is the play boxes want, each finger that much narrower than its
  notch. Type its number in as a box's Play. In sheet under 1 mm the steps are 0.02, and 0.01
  under 0.4 (paper and PET film: slots 0.16 to 0.24); no slot is drawn narrower than the kerf and
  a step, the ladder moving up where it would be.
- **Hole gauge.** Holes for 2, 3 and 4 mm pins from 0.10 under to 0.10 over, M3's three clearance
  holes (3.2, 3.4, 3.6), and seats for 6, 7, 8, 10 and 13 mm bearings.
- **Finger-joint pair.** Two plates whose fingers join at the profile's kerf and the play you give:
  they should press together by hand.
- **Engraving grid.** 25 squares at 20 to 100 % power and half to twice the profile's engraving
  speed, each with settings of its own: the lightest that looks as you want is your setting.

## Grid plates and decks

**Plate › Grid plate** is a plate so many grid pitches each way, a hole in the middle of every
pitch square: 12 × 8 pitches of the Omi grid is 120 × 80 mm with 96 holes. The holes are the
printed Omi parts' (the blocks, beams, mounts and brackets), so laser plates and printed parts bolt
together. Both grids are offered: the Omi grid, 10 mm at 1/10 and following the model's scale
(`omi_scale`), and the 8 mm grid of building-block toys, the same at every scale. The holes take M3
bolts by default, or M2, M4, or printed pins. The corners are rounded as far as you ask, 3 mm by
default, but never so far that the outline comes within 1 mm of a hole (2 of a deck's cut-out):
20 mm on a 12 × 8 plate is rounded to 10.5, and the reply says so.

**Plate › Deck** is a grid plate with a servo's cut-out and slots for a battery strap: a micro
(SG90 class) or standard servo, 0.3 mm clear of its case all round, with clearance holes for the
screws through its ears; one to three pairs of slots for a strap round the battery, either side of
it. Grid holes keep clear of every cut-out, and the label finds room between the holes.

A plate with many holes takes a while: SolidCraft 0.51.2 needs about 0.4 s a hole to make a part
sheet metal, so a 12 × 8 plate takes some 45 s.

![A deck: a micro servo's cut-out and its ear holes, a pair of strap slots for the battery, grid holes round them, its label scored between two rows](images/deck.png)

## Gaskets and pads

**Plate › Gasket or pad** follows a flat face you pick, a motor mount's or a printed part's under a
deck: its outline grown past the face's edge by the offset you give (2 mm by default), with its
holes. The gasket lies on the face, ready to cut in felt, cork, vegetable-tanned leather or dark PET
film (never neoprene, foam rubber or PVC).

![A cork gasket on a motor mount's face, a little larger than the face, its bolt holes lined up](images/gasket.png)

## Trim templates for Lexan bodies

Polycarbonate must never go on a laser: it cuts badly, discolours and can catch fire. **Plate ›
Trim template** makes a template on card or plywood instead: the outline of a closed sketch profile
you pick (draw the trim line, or project the body into a sketch), or of a body seen from above,
from the side or from the front. Make it the shape itself, to trace round, or a frame with the
shape as its window, to trace inside (wheel arches, cut-outs). Lay it on the body, trace it with a
fine marker, then score and snap the Lexan or cut it with curved scissors.

## Boxes

**Box** makes the panels of a box from its inside length, width and height:

- **Finger joints**: fingers at every joint, the floor flush with the walls; press together and
  glue.
- **Tab and slot**: the floor's tabs go through slots in the walls, the floor a sheet off the
  bottom, so the box stands on its walls; fingers at the corners.
- **T-slot**: screws through the floor into T-slots in the walls' bottom edges, each holding a
  captive nut, so the box comes apart; the floor stands a sheet out round the walls, the walls'
  tabs in its slots. The T-slot is the screw's close clearance, its nut's crossbar the nut trap
  rules' (M3: 5.7 × 2.7), and the reply lists the screws and nuts to buy. Each T-slot stops a
  sheet short of what is above it in the wall: the wall's top, a lid's slots or hinge, or a closed
  top's own T-slots, which come down at the same places. A box too low for its screws is refused,
  naming the longest screw that fits, or the height the shortest needs.

Each joint takes an odd number of fingers about the finger width (2 × the sheet by default), so
both its ends belong to one panel; at each corner the cube where three panels meet belongs to one
of them, held by its fingers along an edge. Each finger or tab is narrower than its notch or slot
by the **play**, half of it each side, on top of the kerf: the fit ladder's tab that goes into its
notch by hand reads the play to give. Mounting holes on the Omi or toy grid go through the floor.
Each panel is laid flat in front of the box, as it is cut, and placed again in the assembled box:
the same part twice. Its name is scored on it where there is room clear of its holes, a living
hinge's back on its wall below the hinge; the reply names the panels left without.

![A T-slot box with a closed top, screwed together with captive M3 nuts](images/tslot-box.png)

### Lids

- **Closed top**: joined like the floor.
- **Lift-off**: a plate on the walls, and a smaller one glued under it that locates it.
- **Sliding**: a plate that slides in from the front, over a lowered front wall, in slots near the
  top of the side walls; a tongue between the sides closes it on to the back wall.
- **Living hinge**: the back wall carried on over rows of slits that bend into the lid, in birch
  plywood or MDF of 3 mm or less. It is shown open, straight up from the back.

![A finger-jointed box with a living-hinge lid, open, beside its panels laid flat](images/hinge-box.png)

## Holes and fits

A laser cuts to size, so OmiLaser's holes take no hole compensation:

- **Bolt holes** are ISO 273's normal clearance (M2 2.4, M3 3.4, M4 4.5).
- **Holes for printed pins** are the grid's hole (4.8 mm) and the printer profile's snug fit
  (`print_fit_snug`, 0.15 by default): a printed pin comes out a little fat.
- **A gasket's bolt holes** follow a printed part's holes as they print: drawn less the printer
  profile's hole compensation (`print_hole_comp`), so the gasket's holes line up with the real ones.
  Turn **Its part is printed** off for a bought part's face.
- **T-slots** are sized from the nut trap rules: the nut's width across flats + 0.2, its height +
  0.3.

## Labels

Each part can score a label in OmiLaser's single-stroke font: its name and size, your own text
(capitals, digits and `. , - + / : % ( ) Ø °`), or nothing. Score lines are marked, not cut, before
the cuts; a single stroke is quick to mark and reads the same in every program. A label shrinks
where the part has no room, and is left out where even 2 mm capitals don't fit.

## Role names for OmiLaser Export

Every laser part is a component holding a sheet body named after it, and its role sketches:

| Sketch | Holds | LightBurn layer |
|---|---|---|
| `<part> laser cut` | the closed contours cut through: the outline and its holes | cut, C02 |
| `<part> laser cut lines` | single strokes cut through that take away only the kerf: a comb's strips, a hinge's slits | cut, with no kerf offset |
| `<part> laser score` | lines marked, not cut: labels, scales | score, C01 |
| `<part> laser engrave` | regions filled | engrave, C00 |

A role may end in `as drawn` (cut with no kerf offset: the kerf comb) and in `<power>% <speed> mm/s`
(settings of its own: the engraving grid's squares). The cut and cut lines lie on the part's bottom,
z = 0, the others on its top face, which faces the laser; sketch x and y are the part's own. The
full scheme is in omicore's
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#laser-parts-and-their-role-names).

## Licence

MIT. OmiLaser is built from [omicore](https://github.com/omigamedev/omicore), the shared code of
the Omi plugins.
