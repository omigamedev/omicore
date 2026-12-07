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
| `gear-plate` | **Gears from sheet**: spur gears, internal rings and racks with OmiGears' teeth, cut as a stack of layers on alignment pins: straight, stepped towards a helical or herringbone gear, or a compound gear of two |
| `engrave-jig` | **Engraving jig**: a plate of pockets that holds printed parts at known places on the laser's bed, with registration marks, and the artwork engraved on each: serial numbers, a text or a sketch |
| `layout` | **Lay out on a sheet**: the design's laser parts laid flat on sheets of the size you give, a gap apart, each sheet a component holding a placement of each part laid on it |
| `edit` | **Edit part**: opens the form that made a plate, a box, a gear from sheet, an engraving jig or test pieces you pick, filled in, and changes them where they are, named as a new run names them ([Editing a part](#editing-a-part)) |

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
their placements, the design's parameters and print faces, the faces, edges and sketches it reads,
and for **Edit part** the parts' records in the design and the timeline's edits); it asks for no
file or network access. OmiLaser's plugin id is `omilaser`, so its commands are `omilaser.laser`,
`omilaser.plate`, `omilaser.box`, `omilaser.gear-plate`, `omilaser.engrave-jig`, `omilaser.layout`
and `omilaser.edit`.

**Updates.** SolidCraft looks for newer versions itself, at each start and once a day, among the
releases of [omigamedev/omilaser](https://github.com/omigamedev/omilaser). A newer one shows
**Update to …** on the plugin's card in **Preferences > Plugins**.

**Exporting to LightBurn.** OmiLaser makes the parts; its companion
[OmiLaser Export](https://github.com/omigamedev/omilaser-export) writes them as a LightBurn project
or a laser SVG, each role on its own layer with its power and speed (SolidCraft allows one kind of
entry per plugin, so the exporter is a plugin of its own). Every part is sheet metal too, so
SolidCraft's own **Export Flat Pattern as DXF** writes its flat pattern, the score and engrave lines
as pockets, and the [LightBurn DXF profile](#the-lightburn-dxf-profile) OmiLaser ships puts each
role on its own LightBurn layer.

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
regions on C00 (black), guides on the T1 tool layer, which is never sent to the laser, and an
engraving jig's artwork on C06 (cyan), its output off until you turn it on. Red cut, blue score
and black fill also suit K40 Whisperer.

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

## Gears from sheet

**Gear plate** cuts a gear from sheet as a stack of layers glued on alignment pins: a spur gear on
a bore, an internal ring, or a rack. The teeth are OmiGears' involutes, from the same code, so a
laser-cut gear meshes with a printed OmiGears gear of the same module and pressure angle. Each
layer is a laser part of its own, `Gear z24 m2 layer 1` and so on up the stack, its number scored
on it; the bottom layer turns on a joint and the others ride on it.

![A stepped helical gear of five layers, each turned a step from the one below, its two pin holes, its D bore and its top layer's number](images/laminated-gear.png)

| Setting | Default | Range |
|---|---|---|
| Gear | spur | spur · internal ring · rack |
| Teeth | 24 | 6–150 (a ring 12 or more) |
| Module | 2 mm | 1–6 |
| Pressure angle | 20° | 14.5–25° |
| Backlash | 0.1 mm | 0–0.5 |
| Root fillet | 0.25 × module | 0–0.4, spur gears |
| Rim or bar | 8 mm | 3–50, ring and rack |
| Layers | 3 | 1–12; 16 in all with a second gear |
| Alignment pins | 2 × Ø3 | 0–6, Ø2–5 |
| Bore | D, Ø5 | none · round · D · double D · hex · square · keyway |

**The kerf.** The flanks are cut half a kerf outside the teeth: an involute moved square to itself
is the same involute turned a little about its base circle, so each flank stays a true involute and
the gear meshes as drawn. The tips and roots move out with it, a root fillet keeps its centre, and
the bore and the pins' holes shrink by the same half kerf. With the kerf made up on LightBurn's
layer they are drawn as they come out. Teeth whose tips come out under three kerfs across are
warned about: they burn thin and char.

### Laminated and stepped gears

- **Straight**: every layer the same, a thick spur gear: three layers of 3 mm make a 9 mm face.
- **Stepped helical**: each layer's teeth turned t · tan β / r further than the layer below, t the
  sheet and r the pitch radius (15° on 24 teeth of module 2 in 3 mm sheet: 1.9° a layer). A laser
  cuts square edges, so the stack only steps towards a helix; it meshes with a stack of the other
  hand, the same helix angle and the same sheet. A rack's teeth move along its bar instead, by
  t · tan β a layer.
- **Stepped herringbone**: turned a step a layer up to the middle, then back: it takes no end
  thrust, and two of them mesh.
- **A second gear on top**: a compound gear, a second spur gear of other teeth stacked on the
  first, on the same pins and bore, so the two turn as one: a 40-tooth gear with a 12-tooth one on
  top is a reduction stage in one part.

The teeth turn; the pins and the bore stay put, so every layer lines up on them. Glue the layers in
order, 1 at the bottom.

A tall stack takes a while to apply: SolidCraft reads each layer as sheet metal, some 20 to 40
seconds a layer of a 24-tooth gear, and up to three minutes a layer of a 60-tooth ring (the curved
flanks take longest). The preview leaves that out, so the form follows your changes at once.

### Bores and pins

The bore is omicore's: round, D, double D, hexagon, square or with a keyway, 5 mm D by default (a
NEMA 17 motor's shaft). The pins stand on a circle midway between the bore and the teeth's roots, a
2 mm wall clear of both (on a ring, in its rim; on a rack, along its bar); wooden dowels, steel
pins, or M screws whose nuts clamp the stack. Each hole is cut to its pin's or its shaft's size and
its fit on top, wood and card giving more than rigid plastics:

| Fit | Plywood, MDF, card | Acrylic, PET | For |
|---|---|---|---|
| Press | −0.10 mm | −0.05 mm | pins that hold the layers without glue |
| Snug | 0 | 0 | a D shaft; pins glued in |
| Sliding | +0.15 mm | +0.10 mm | a gear that turns on its shaft |
| Loose | +0.30 mm | +0.20 mm | clearance only |

They are starting values: the hole gauge among the [test pieces](#test-pieces) tells your sheet's.

## Engraving jigs

**Engrave jig** makes a jig for engraving printed parts in batches. Pick the part, or the face it
lies on (the face it printed on): its footprint seen from above, the convex hull of its mesh, is cut
through a plate as a pocket, rows by columns of them, so the parts sit on the laser's bed at known
places, every engraved face at the part's height. The reply gives that height: focus there once.
SolidCraft hands a plugin at most 16384 triangles of a body's mesh, and a request for more ends
the run, so the jig reckons how fine a mesh of the part it can ask for before asking: a detailed
part is read coarser than 0.05 mm and its pockets made that much larger all round (the reply says
so), and one too detailed even at 3.2 mm, a dense imported mesh, is refused.

![An engraving jig of six pockets with its two crosshairs, a printed tag in five of them](images/engrave-jig.png)

| Setting | Default | Range |
|---|---|---|
| Part | a picked body or face | its footprint from the face it lies on |
| Pockets | 2 rows × 3 columns | 1–20 each way |
| Clearance | 0.2 mm | 0–1, on top of the kerf |
| Between pockets | 5 mm | 2–50 |
| Border | 12 mm | 6–50, where the marks go |
| Artwork | serial numbers | serial · text · a sketch · none |
| Registration | two crosshairs | two crosshairs · four camera marks · none |

### The artwork

Beside the jig, its artwork: a component of its own, `Engrave jig 2x3 artwork`, whose score sketch
lies at the parts' height in the jig's own frame and holds what each part gets: **serial numbers**
(A1, A2… its pocket's row letter and column number), the same **text** on every part, or **a
sketch**'s curves (a logo drawn or imported), centred on each part. Its marks are on LightBurn's
tool layer, T1, never cut. A blue diode won't mark white or clear filament: print the parts in a
dark or warm colour.

### Registration

Export with OmiLaser Export, in either placement: the artwork comes over the jig's pockets, on a
layer of its own, **Jig artwork** (C06, cyan), its output off, so the project cuts the jig as it
opens; the crosshairs scored on the jig stay on the score layer.

1. Cut the jig (its pockets, its marks), and leave it where it lies on the bed.
2. Drop a part in each pocket.
3. Turn **Jig artwork**'s output on and the jig's layers off, set its power for the parts'
   material, and engrave the artwork:
   - **Two crosshairs**, scored on the jig at two opposite corners: LightBurn's **Print and Cut**
     (Laser Tools › Print and Cut) on a gantry laser: jog the laser to each crosshair, and it lines
     the artwork up on them wherever the jig lies.
   - **Four camera marks**, 5 mm dots engraved at the jig's corners: LightBurn's **Camera Print and
     Cut** finds them with the head camera.
   - **None**: lay the jig in the bed's origin corner, square to the axes, and use **Absolute
     Coordinates**.

## Laying parts out on a sheet

**Layout** lays the design's laser parts flat on sheets of the size you give (300 × 200 mm by
default, up to your laser's work area), a margin in from the edges and a gap apart (at least the
kerf). Pick parts, or none for every laser part in the design: each component holding a laser cut
sketch, Plate, Box, Gear plate and Engrave jig parts alike. Parts go by their boxes, on shelves,
tallest first, turned a quarter where that lies them flat or makes them fit, on as many sheets as
they take; parts of another sheet thickness (each part's measured across its body) go on sheets of
their own. The reply names the sheets
used, the parts on each, and those that didn't fit: too big for the sheet, or past the most sheets.

![A 300 × 200 sheet holding a laminated gear's three layers, a grid plate and a box's five panels](images/layout.png)

Each sheet is a component, `Layout sheet 1`, its outline and margin a note sketch (never cut),
holding a placement of each part laid on it. The parts' cut, score and engrave sketches are their
own components', so each role is in place on the sheet. Move parts closer by hand where their
shapes allow.

Run Layout again and it lays out only the parts on no layout sheet yet (those made since), on
sheets of their own, `Layout sheet 1 (2)` and on, beside the others' outlines; the reply lists the parts
already laid out. A part picked that is already on a sheet is refused, as is a run with every part
laid out: OmiLaser Export writes every sheet, so a part on two would be cut twice. To lay the
parts out afresh (another sheet size, say), delete the layout sheets' components first.

To cut the sheets, export with OmiLaser Export: it writes each sheet as a group, its outline and
label on the tool layer and its parts where they lie on it, and leaves out the parts where they
were made, so nothing is cut twice. **In rows on the sheet** puts the sheets side by side from
the origin, **Where the design lays them** where they lie in the design; parts on no sheet go
beside them. An engraving jig laid on a sheet takes its artwork with it.

## The LightBurn DXF profile

SolidCraft's own **Export Flat Pattern as DXF** writes a sheet body's flat pattern with a layer for
each kind of line. LightBurn ignores DXF layer names and puts each line on the layer of its colour,
so OmiLaser ships a DXF profile that gives each role an AutoCAD colour landing on one LightBurn layer
only:

| Role | DXF layer | Colour | LightBurn layer |
|---|---|---|---|
| outline and cut-outs | `CUT` | 1, red | C02 |
| etched text | `ETCH` | 5, blue | C01 |
| pockets: score lines and engraving | `ENGRAVE_…` | 3, green | C03 |
| text cut through | `CUT_TEXT` | 6, magenta | C07 |

Bend, roll and form lines and the notes are left out, so a flat part's file holds only what the
laser cuts or marks. Colours 0 and 7 (by block, white or black), 30 (C05 and T1 alike) and 42 (C12
and C13) are avoided. The file is mm, `$INSUNITS` 4.

**Install it.** It comes with the plugin: `dxf/lightburn.json` in OmiLaser's folder,
`%LOCALAPPDATA%\SolidCraft\plugins\omilaser\` on Windows (`~/Library/Application
Support/SolidCraft/plugins/omilaser/` on a Mac), or download
[lightburn.json](https://github.com/omigamedev/omilaser/blob/main/dxf/lightburn.json) and keep it
anywhere.

**Use it.** Select a laser part's sheet body, open **Create Flat Pattern** (Sheet Metal ribbon),
click **Choose profile…** and pick `lightburn.json`: the panel lists the roles it changes. **Export
DXF…** then writes the file with it (the ribbon's Export DXF button always writes the standard
layers). From a script: `{"command": "sheet.export_dxf", "params": {"body": "Gear z24 m2 layer 1",
"path": "gear.dxf", "profile": "lightburn.json"}}`. In LightBurn, **Import** the DXF: each role
lands on its layer; give C02 your cut settings, C03 your engraving's (LightBurn fills score lines
and engraving alike, so OmiLaser Export, which keeps them apart, is the better route for parts with
both), and set the kerf offset as the profile says, 0 when OmiLaser grew the outlines. One file is
one part; Layout and OmiLaser Export put many on a sheet. A gear's flanks are written exactly, as
splines; for a program that reads only lines and arcs, export with `"curves": "arcs"` (tangent arcs
within 0.001 mm).

## Editing a part

Every plate, box, gear from sheet, engraving jig and set of test pieces keeps the inputs it was
made with in the design. **Edit part** (`omilaser.edit`, under **Laser**) asks you to pick a part's
body or one of its faces, and opens the form that made it, filled in: change any input and
**Apply**, and the parts change where they are. Picking any panel of a box, any layer of a gear or
any test piece opens the form of the set it belongs to. Saving the laser profile makes no part, so
there is nothing of it to edit: open **Laser profile** again, which opens with the design's
profile. A layout is not recorded either: its sheets hold placements of other parts, so delete
its `Layout sheet` components and lay the parts out again.

- **In place.** A part whose steps stay of the same kinds keeps its component, its sketches and
  its features, its sheet metal too, which take the new inputs, so features you added to it
  afterwards keep what they refer to. A sketch or feature the new inputs leave as it was is not
  touched, and a part that stays where it was is not moved. A part that now takes other steps (a
  label added or left out, a hinge's slits) keeps its component and is built again in it. A part
  the inputs no longer make (a lid, a gear's layer) goes with its component, and one they add is
  made; a box's panels laid out another way (flat only, or flat and assembled) are made again. The
  reply says `"edited": "in place"` or `"rebuilt"`; `failing` lists any later feature of yours
  that no longer computes.
- **What it reads.** Each part is drawn with the design's laser profile as it is now: tune the
  profile, then edit the test pieces (or any part) to cut them again. The form opens without its
  picks (a gasket's face, a template's outline, a jig's part): leave them empty and the edit keeps
  the ones the part was made from, read as they were when it was made, or pick new ones.
- **Joints.** A gear's layers are joined; the joints go, all in one call, and are made again, and
  a stack you turned or slid on its joint is turned or slid as far again.
- **Where you put it.** The parts stay where you moved them, and each lies on its print face again.
- **Names, and OmiLaser Export.** Names follow the new inputs ("Grid plate 10 x 8", its sketch
  "Grid plate 10 x 8 laser cut") exactly as a new run of the edited inputs names them, so OmiLaser
  Export finds every part and its role sketches after an edit. Names you gave are kept: a part's
  component renamed is not found by its role sketches. A layout sheet keeps a part edited in place
  where it laid it: lay the parts out again when one has grown, or was made again.
- **Scripts** edit a part by running its command with `op`, the record's key that the Edit form
  fills in, and only the inputs that change: `omilaser.plate {"op": "1", "columns": 10}`. The rest
  come from the record. An input the part as made would not read (one shown only for another
  choice) is refused, with the field to give with it. SolidCraft fills what a script leaves out
  before OmiLaser sees it, and drops an input whose field that leaves hidden, so a script gives
  the choice that shows the inputs it changes: `omilaser.laser {"op": "1", "mode": "pieces",
  "play": 0.1}`, `omilaser.plate {"op": "1", "kind": "template", "trace": "window"}`.
- **One run's host calls.** An edit runs within the 256 host calls SolidCraft gives a command. A
  box, a jig or the test pieces take less than half of them. A laminated gear's teeth or module
  rename and redraw every layer, about 22 calls a layer: one input at a time fits up to 11 layers,
  but changing the teeth or module of a stack of 12 layers, or of a compound gear of more than 11
  in all, or several inputs at once on a tall stack, can run out. SolidCraft then stops the edit
  and leaves the gear as it was: change fewer layers first, or make it again.
- The records live in the design: they are there after it is saved and opened again, they follow
  **Undo**, and a design opened without OmiLaser keeps them as they are.

## Role names for OmiLaser Export

Every laser part is a component holding a sheet body named after it, and its role sketches:

| Sketch | Holds | LightBurn layer |
|---|---|---|
| `<part> laser cut` | the closed contours cut through: the outline and its holes | cut, C02 |
| `<part> laser cut lines` | single strokes cut through that take away only the kerf: a comb's strips, a hinge's slits | cut, with no kerf offset |
| `<part> laser score` | lines marked, not cut: labels, scales | score, C01 |
| `<part> laser engrave` | regions filled | engrave, C00 |
| `<part> laser note` | guides never sent to the laser: a layout sheet's outline, a jig's registration targets | note, T1 |

A role may end in `as drawn` (cut with no kerf offset: the kerf comb) and in `<power>% <speed> mm/s`
(settings of its own: the engraving grid's squares). The cut and cut lines lie on the part's bottom,
z = 0, the others on its top face, which faces the laser; sketch x and y are the part's own. The
full scheme is in omicore's
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#laser-parts-and-their-role-names).

## The Omi plugins

OmiLaser is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

| Plugin | What it makes |
| --- | --- |
| [OmiGears](https://github.com/omigamedev/omigears) | Gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives |
| [OmiPrint](https://github.com/omigamedev/omiprint) | The printer profile and its test pieces, a print check, support-free screw holes, and Split |
| [OmiWheels](https://github.com/omigamedev/omiwheels) | Rims, tires, hex hubs and tracks |
| [OmiDrive](https://github.com/omigamedev/omidrive) | Shafts, U-joints, couplings, bearings, differentials, gearboxes and axles |
| [OmiChassis](https://github.com/omigamedev/omichassis) | Ball joints, arms, knuckles, shocks, steering, grid blocks and brackets |
| [OmiPower](https://github.com/omigamedev/omipower) | Battery holders with contacts, motor and servo mounts, and trays |
| [OmiMold](https://github.com/omigamedev/omimold) | Molds for casting resin and rubber, silicone mold boxes and tire ring molds |
| **OmiLaser** | Laser-cut plates, boxes, gears and engraving jigs, the kerf made up |
| [OmiLaser Export](https://github.com/omigamedev/omilaser-export) | LightBurn projects and laser SVGs of OmiLaser's parts |

## Building from source

OmiLaser is built from [omicore](https://github.com/omigamedev/omicore), the code all the Omi
plugins share, held here in `core/` and pinned to the commit each release is built from:
`plugins/omilaser/` there holds its commands, forms, icons, pictures and tests. Changes to the plugin
are made, and issues opened, in omicore.

```bash
git clone --recursive https://github.com/omigamedev/omilaser
cd omilaser
./build.sh          # builds omilaser-<version>.zip from core/
./build.sh --test   # and runs its host tests in SolidCraft
```

`./build.sh` needs Rust with the `wasm32-unknown-unknown` target, `wasm-tools` and Python 3; with
`solidcraft-cli` on the `PATH` (or `SOLIDCRAFT_CLI` set to it) it also checks the package in
SolidCraft. A release is made by `./release.sh` with the GitHub CLI: see the
[plugin guide](https://github.com/omigamedev/omicore/blob/main/docs/plugin-guide.md#publishing-in-the-plugins-own-repository).

## License

[MIT](LICENSE).
