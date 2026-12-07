OmiLaser makes parts to cut from sheet on a laser, a blue diode by default: grid plates and decks
that bolt to the printed Omi parts, gaskets and pads, trim templates for Lexan bodies, boxes with
finger, tab-and-slot or T-slot joints, gears cut as glued stacks of layers, jigs for engraving
printed parts in batches, and layouts of parts on a sheet. It keeps your laser's profile in the
design and lays out the test pieces that tune it. Every outline is grown for the kerf, so parts fit
straight off the laser. Its commands sit behind one button in the Model tab's Plugins group:
**Laser**.

![A finger-jointed box, assembled, its five panels laid flat in front of it as they are cut](images/omilaser-landscape.png)

## Your laser in the design

**Laser profile** saves the laser, its kerf, the sheet and the power, speed and passes for
cutting, scoring and engraving as the design's `laser_*` parameters. Nine materials a blue diode
cuts, with xTool's settings for a 10 W diode, scaled for 5 to 40 W; PVC, Lexan, ABS and the
other sheets that give off chlorine or catch fire are refused by name.

**The test pieces** measure it: a kerf comb with a vernier, a fit ladder of slots and tabs, a hole
gauge for pins, M3 and bearings, a finger-joint pair, and a power and speed grid. Each scores its
own numbers.

![The test pieces: the kerf comb, the fit ladder, the hole gauge, the joint pair and the engraving grid](images/test-pieces.png)

## Plates, decks and gaskets

Grid plates on the Omi grid or the 8 mm toy grid, for M2, M3, M4 or printed pins. Decks with a
servo's cut-out and strap slots for a battery. Gaskets and pads that follow a face you pick, past
its edge, their holes lined up with a printed part's. Trim templates on card to trace on a Lexan
body, which must never go on a laser.

![A deck: a micro servo's cut-out, strap slots for the battery, grid holes round them](images/deck.png)

## Boxes

From the inside sizes: fingers at every joint, the floor's tabs through slotted walls, or T-slots
with captive nuts and the screws to buy. Open, closed, or a lift-off, sliding or living-hinge lid,
with mounting holes on the grid. Each panel is laid flat for cutting and placed again in the
assembled box.

![A T-slot box with a closed top, screwed together with captive M3 nuts](images/tslot-box.png)

## Gears from sheet

Spur gears, internal rings and racks with OmiGears' involute teeth, cut as a stack of layers glued
on alignment pins. The flanks are grown half a kerf as true involutes, so a laser-cut gear meshes
with a printed one of the same module. Stack the layers straight, step them towards a helical or a
herringbone gear (each layer turned t · tan β / r), or put a second gear of other teeth on top: a
compound gear. Bores round, D, hex or keyed, and pins, each with a press, snug or sliding fit.

![A stepped helical gear of five layers, each turned a step from the one below](images/laminated-gear.png)

## Engraving jigs

Pick a printed part, or the face it lies on: its footprint is cut as rows by columns of pockets, so
the parts sit on the bed at known places, every engraved face at one height. Beside the jig, its
artwork: serial numbers A1, A2…, a text, or a sketch's curves on each part, with two crosshairs for
LightBurn's Print and Cut or four dots for its camera.

![An engraving jig of six pockets with its crosshairs, a printed tag in five of them](images/engrave-jig.png)

## Layouts and LightBurn

Lay the design's laser parts flat on sheets of your size, a gap apart, on as many sheets as they
take: the reply lists what didn't fit. SolidCraft's own Export Flat Pattern as DXF takes OmiLaser's
LightBurn DXF profile, each role on a LightBurn layer of its own.

![A 300 x 200 sheet holding a gear stack's layers, a grid plate and a box's panels](images/layout.png)

## Edit part

Pick any part OmiLaser made, a panel of a box, a layer of a gear or a test piece too, and **Edit
part** reopens the form that made it, filled in with the inputs it was made with. Change them and
the parts change where they are, drawn with the design's laser profile as it is now: features you
added to them keep what they refer to, a gear's joints are made again, and every part and sketch
is named as a new run names it, so OmiLaser Export still finds them.

Every part is a sheet body with its cut, score and engrave lines in named sketches, which
**OmiLaser Export** writes as a LightBurn project or a laser SVG.

## Install

Needs SolidCraft 0.51.0 or later. Use **Open in SolidCraft** on this page, or download the zip from
the [GitHub release](https://github.com/omigamedev/omilaser/releases/latest) and pick it in
**Preferences › Plugins › Install plugin…**. OmiLaser only runs modelling commands on the open
design: it asks for no file or network access. Later versions are offered on the
plugin's card in Preferences › Plugins.

## The Omi plugins

OmiLaser is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

- [OmiGears](https://github.com/omigamedev/omigears): gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives
- [OmiPrint](https://github.com/omigamedev/omiprint): the printer profile and its test pieces, a print check, support-free screw holes, and Split
- [OmiWheels](https://github.com/omigamedev/omiwheels): rims, tires, hex hubs and tracks
- [OmiDrive](https://github.com/omigamedev/omidrive): shafts, U-joints, couplings, bearings, differentials, gearboxes and axles
- [OmiChassis](https://github.com/omigamedev/omichassis): ball joints, arms, knuckles, shocks, steering, grid blocks and brackets
- [OmiPower](https://github.com/omigamedev/omipower): battery holders with contacts, motor and servo mounts, and trays
- [OmiMold](https://github.com/omigamedev/omimold): molds for casting resin and rubber, silicone mold boxes and tire ring molds
- **OmiLaser**: laser-cut plates, boxes, gears and engraving jigs, the kerf made up
- [OmiLaser Export](https://github.com/omigamedev/omilaser-export): LightBurn projects and laser SVGs of OmiLaser's parts

The full manual, with every input and the rules behind it, is the
[README on GitHub](https://github.com/omigamedev/omilaser#readme). MIT licensed.
