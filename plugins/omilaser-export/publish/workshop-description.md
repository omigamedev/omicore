OmiLaser Export takes the design's laser parts out of SolidCraft and into your laser software. It
adds two entries to **File › Export**: a **LightBurn project (.lbrn2)** with every part in one file,
each role on its own layer with your laser profile's power, speed and passes already set, and a
**Laser SVG (.svg)** in millimetres for any laser software.

![The laser parts of an RC rover exported: red cuts, blue scores, black engraving](images/omilaser-export-landscape.png)

## Every role on its layer

- **Cut** on C02, red: outlines and holes, then cut lines (a living hinge's slits) that are never
  offset for the kerf.
- **Score** on C01, blue: labels, scales, fold and centre lines.
- **Engrave** on C00, black, as a fill: holes in an engraved region stay unburnt.
- **Notes** on the tool layer T1, which LightBurn shows and never cuts, with each sheet's outline.
- **Jig artwork** on C06, cyan, its output off: what an engraving jig engraves on the parts it
  holds, over the jig. Cut the jig, drop the parts in, then turn it on and the jig's layers off.

The layers run engraving first and the outlines last, so parts don't drop out of the sheet before
their holes are cut. A sketch with settings of its own (an engraving test grid's cells) gets a
layer of its own with them.

## Made for OmiLaser

OmiLaser's commands make the laser parts (plates, finger-jointed boxes, gear plates, test pieces)
and keep the laser profile in the design: a 10 W blue diode cutting 3 mm birch plywood to start
with. The exporter finds the parts by their sketches' names (`Deck laser cut`, `Deck laser score`…),
so any part drawn that way exports too. The **kerf** is made up once: in the parts' outlines, or by
LightBurn's kerf offset on the cut layer, never both.

![The same parts in SolidCraft, laid flat](images/laser-parts-in-solidcraft.png)

## Placed for your sheet

In rows on a sheet of your size, 3 mm apart, from the corner where a diode laser's origin is; or
exactly where the design lays the parts flat. A design laid out with OmiLaser's **Layout** is cut
from its sheets: each sheet a group, side by side, and its parts not also where they were made,
so nothing is cut twice. The SVG's width and height are in millimetres and
match its viewBox, so it imports at size anywhere, and its red, blue and black suit K40 Whisperer
as well as LightBurn. Anything it can't place is listed in the file's notes, which LightBurn shows
as the project opens.

## Install

Needs SolidCraft 0.51.0 or later. Use **Open in SolidCraft** on this page, or download the zip from
the [GitHub release](https://github.com/omigamedev/omilaser-export/releases/latest) and pick it in
**Preferences › Plugins › Install plugin…**. OmiLaser Export reads the design and changes nothing in it: it asks for no file or network
access. Later versions are offered on the
plugin's card in Preferences › Plugins.

## The Omi plugins

OmiLaser Export is one of the Omi plugins: parts and tools for SolidCraft, built on one shared library,
[omicore](https://github.com/omigamedev/omicore), and made to be used together.

- [OmiGears](https://github.com/omigamedev/omigears): gears, gear pairs and gearboxes, pulleys, sprockets, ratchets and Geneva drives
- [OmiPrint](https://github.com/omigamedev/omiprint): the printer profile and its test pieces, a print check, support-free screw holes, and Split
- [OmiWheels](https://github.com/omigamedev/omiwheels): rims, tires, hex hubs and tracks
- [OmiDrive](https://github.com/omigamedev/omidrive): shafts, U-joints, couplings, bearings, differentials, gearboxes and axles
- [OmiChassis](https://github.com/omigamedev/omichassis): ball joints, arms, knuckles, shocks, steering, grid blocks and brackets
- [OmiPower](https://github.com/omigamedev/omipower): battery holders with contacts, motor and servo mounts, and trays
- [OmiMold](https://github.com/omigamedev/omimold): molds for casting resin and rubber, silicone mold boxes and tire ring molds
- [OmiLaser](https://github.com/omigamedev/omilaser): laser-cut plates, boxes, gears and engraving jigs, the kerf made up
- **OmiLaser Export**: LightBurn projects and laser SVGs of OmiLaser's parts

The full manual, with every input and the rules behind it, is the
[README on GitHub](https://github.com/omigamedev/omilaser-export#readme). MIT licensed.
